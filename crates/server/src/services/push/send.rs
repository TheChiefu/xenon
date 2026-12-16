//! Building and sending web push notifications

use std::time::Duration;

use reqwest::StatusCode;
use serde::Serialize;
use sqlx::SqlitePool;
use types::services::push::Subscription;
use uuid::Uuid;
use web_push_native::jwt_simple::algorithms::ES256KeyPair;
use web_push_native::p256::elliptic_curve::sec1::ToEncodedPoint;
use web_push_native::p256::{PublicKey, SecretKey};
use web_push_native::{Auth, WebPushBuilder};

use crate::config;
use crate::error::Result;
use crate::services::client::CLIENT;
use crate::services::push::store;
use crate::sockets::session::registry;
use crate::state::AppState;

// DATA STRUCTS //

/// Notification contents as JSON, read by a service worker
#[derive(Serialize)]
pub struct Payload {
    pub room_id: Uuid,
    pub room: String,
    pub author: String,
    pub body: String,

    /// Alerts again rather than replacing quietly
    pub renotify: bool
}

// PUBLIC METHODS //

/// Generates a keypair if there is none yet
pub async fn ensure_keypair(pool: &SqlitePool) -> Result<()> {
    if store::keypair(pool).await?.is_some() {
        return Ok(());
    }

    let secret = SecretKey::random(&mut rand_core::OsRng);
    let public_key = secret.public_key().to_encoded_point(false);

    store::set_keypair(pool, public_key.as_bytes(), secret.to_bytes().as_slice()).await
}

/// Cuts a message body to fit in a push payload
pub fn shorten(body: &str) -> String {

    // Keeps the encrypted payload under 3800 bytes
    let max_chars = 500;

    match body.char_indices().nth(max_chars) {
        Some((index, _)) => format!("{}...", &body[..index]),
        None => body.to_string()
    }
}

/// Spawns a task notifying the given users who hold no socket
pub fn notify_offline(app_state: &AppState, payload: Payload, user_ids: &[Uuid]) {
    let offline = registry::offline_users(&app_state.registry, user_ids);
    if offline.is_empty() {
        return;
    }

    let push = match &config::get().push {
        Some(push) => push,
        None => return
    };

    let pool = app_state.pool.clone();

    tokio::spawn(async move {
        if let Err(e) = notify(&pool, push, &payload, &offline).await {
            tracing::error!("could not send notifications: {e}");
        }
    });
}

// HELPER METHODS //

/// Posts one payload per subscription
async fn notify(
    pool: &SqlitePool,
    push: &config::Push,
    payload: &Payload,
    user_ids: &[Uuid],
) -> Result<()> {
    let subscriptions = store::for_users(pool, user_ids).await?;
    if subscriptions.is_empty() {
        return Ok(());
    }

    let Some(keys) = store::keypair(pool).await? else {
        return Ok(());
    };

    let key = match ES256KeyPair::from_bytes(&keys.private_key) {
        Ok(key) => key,
        Err(e) => {
            tracing::error!("stored VAPID key is unusable: {e}");
            return Ok(());
        }
    };

    let encoded = serde_json::to_vec(payload).unwrap_or_default();

    for subscription in subscriptions {

        let Some(request) = encrypt(&subscription, &encoded, &key, push) else {
            continue;
        };

        // Post to a push service
        let response = match CLIENT.execute(request).await {
            Ok(response) => response,
            Err(e) => {
                tracing::warn!("could not POST to service: {e}");
                continue;
            }
        };

        // Check if response was successful
        let status = response.status();
        if status.is_success() {
            continue;
        }

        // Delete subscriptions if response back indicates it is no longer usable
        let deletable = matches!(status, StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND | StatusCode::GONE); 
        if deletable {
            store::remove_unreachable(pool, &subscription.endpoint).await?;
        }

        // Log invalid responses
        let host = response.url().host_str().unwrap_or_default().to_string();
        let body = response.text().await.unwrap_or_default();
        tracing::warn!("{host} - {status}: {body}");
    }

    Ok(())
}

/// Encrypted request (signed with the VAPID key)
fn encrypt(
    subscription: &Subscription,
    payload: &[u8],
    key: &ES256KeyPair,
    push: &config::Push,
) -> Option<reqwest::Request> {

    // Read subscription's endpoint and keys
    let endpoint = subscription.endpoint.parse().ok()?;
    let public_key = PublicKey::from_sec1_bytes(&subscription.p256dh).ok()?;

    if subscription.auth.len() != Auth::default().len() {
        return None;
    }

    // Encrypts and signs a payload into a request
    let builder =  WebPushBuilder::new(
        endpoint,
        public_key,
        Auth::clone_from_slice(&subscription.auth)
    );

    let request = builder
        .with_valid_duration(Duration::from_secs(push.ttl.into()))
        .with_vapid(key, &push.subject)
        .build(payload.to_vec())
        .ok()?;

    reqwest::Request::try_from(request).ok()
}
