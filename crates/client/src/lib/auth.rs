use std::time::Duration;

use types::auth::Registration;

use crate::accounts::{self, Account};
use crate::api;
use crate::context::Context;
use crate::logs::LOGS;

// PUBLIC METHODS //

/// Log in on the server and make the account the active one
pub async fn sign_in(
    ctx: &Context,
    username: String,
    password: String,
    server: String
) {
    ctx.working.publish();

    let server = server.trim_end_matches('/').to_string();
    match api::login(&server, &username, &password).await {
        Ok(token) => {
            let account = Account { server, username, session: token, active: true };
            match accounts::add(account.clone()) {
                Ok(_) => ctx.session.accounts_changed.publish(),
                Err(reason) => ctx.error.publish(reason),
            }
            ctx.session.start(account);
            ctx.done.publish();
        }
        Err(reason) => ctx.error.publish(reason),
    }
}

/// Create an account on the server and make it the active one
pub async fn register(
    ctx: &Context,
    username: String,
    password: String,
    display_name: String,
    code: String,
    server: String
) {
    ctx.working.publish();

    let server = server.trim_end_matches('/').to_string();
    let registration = Registration {
        registration_code: Some(code),
        username: username.clone(),
        password,
        display_name,
    };
    match api::register(&server, &registration).await {
        Ok(token) => {
            let account = Account { server, username, session: token, active: true };
            match accounts::add(account.clone()) {
                Ok(_) => ctx.session.accounts_changed.publish(),
                Err(reason) => ctx.error.publish(reason),
            }
            ctx.session.start(account);
            ctx.done.publish();
        }
        Err(reason) => ctx.error.publish(reason),
    }
}

/// Sign in with a saved account's existing session
pub fn select(ctx: &Context, key: &str) {
    match accounts::activate(key) {
        Ok(Some(account)) => ctx.session.start(account),
        Ok(None) => {}
        Err(reason) => ctx.error.publish(reason),
    }
}

/// Restore the last active account
pub fn restore(ctx: &Context) {
    if let Some(account) = accounts::active() {
        ctx.session.start(account);
    }
}

/// Stop using the active account, keeping it saved
pub fn switch_account(ctx: &Context) {
    if let Some(account) = ctx.session.active_account() {
        if let Err(reason) = accounts::deactivate(&account.key()) {
            ctx.error.publish(reason);
        }
    }
    ctx.session.end();
}

/// Remove the active account and end its session on the server
pub async fn sign_out(ctx: &Context) {
    let account = ctx.session.active_account();
    ctx.session.end();

    let Some(account) = account else {
        return;
    };
    match accounts::remove(&account.key()) {
        Ok(_) => ctx.session.accounts_changed.publish(),
        Err(reason) => ctx.error.publish(reason),
    }
    api::sign_out(&account.server, &account.session).await.ok();
}

/// Remove a saved account
pub fn remove(ctx: &Context, key: &str) {
    match accounts::remove(key) {
        Ok(_) => ctx.session.accounts_changed.publish(),
        Err(reason) => ctx.error.publish(reason),
    }
}

/// Load the signed-in session's data
pub async fn load_session(ctx: &Context) {
    ctx.working.publish();

    let loaded = tokio::try_join!(
        ctx.server.load(&ctx.session),
        ctx.profile.load(&ctx.session),
    );

    match loaded {
        Ok(_) => ctx.done.publish(),
        Err(reason) => ctx.error.publish(reason),
    }
}

/// Open the session's socket
pub async fn open_socket(ctx: &Context) {
    let Some(account) = ctx.session.active_account() else {
        return;
    };

    // First connection, failure is reported
    if let Err(reason) = ctx.socket.connect(account).await {
        ctx.error.publish(reason);
        return;
    }

    reconnect(ctx).await;
}

/// Reconnect after the server drops the socket
async fn reconnect(ctx: &Context) {
    const MIN_HOLDOFF: Duration = Duration::from_secs(5);
    const MAX_HOLDOFF: Duration = Duration::from_secs(30);
    const MAX_ATTEMPTS: u32 = 10;

    let mut holdoff = Duration::ZERO;
    let mut attempts = 0;

    while attempts < MAX_ATTEMPTS {
        if !holdoff.is_zero() {
            ctx.socket.reconnecting.publish(holdoff);
        }
        tokio::time::sleep(holdoff).await;

        let Some(account) = ctx.session.active_account() else {
            return;
        };

        // Retry immediately after a connection, back off after a failure
        match ctx.socket.connect(account).await {
            Ok(()) => {
                holdoff = Duration::ZERO;
                attempts = 0;
            }
            Err(reason) => {
                LOGS.error(format!("{reason:?}"));
                holdoff = holdoff.saturating_mul(2).clamp(MIN_HOLDOFF, MAX_HOLDOFF);
                attempts += 1;
            }
        }
    }
}