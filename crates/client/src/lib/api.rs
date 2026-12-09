//! Requests to a Xenon server

use reqwest::{Client, RequestBuilder, Response};
use serde::de::DeserializeOwned;
use types::auth::Registration;
use types::error::ErrorResponse;
use types::routes::auth::{RequestLogin, RespondLogin, RespondRegistration};
use types::routes::server::ServerInfo;
use types::users::UserProfile;

use crate::errors::Error;
use crate::logs::LOGS;

// PUBLIC METHODS //

/// Sign in given credentials
/// Returns: Session string or failure string
pub async fn login(
    server: &str,
    username: &str,
    password: &str
) -> Result<String, Error> {

    // Construct URL and request body
    let url = format!("{server}/login");
    let request = RequestLogin {
        username: username.to_string(),
        password: password.to_string(),
    };

    let sent = send(Client::new()
        .post(url)
        .json(&request)
    ).await;

    let login: RespondLogin = read(sent).await?;
    Ok(login.session_token)
}

/// Create an account
/// Returns: Session string or failure string
pub async fn register(server: &str, registration: &Registration) -> Result<String, Error> {
    let url = format!("{server}/users");

    let sent = send(Client::new()
        .post(url)
        .json(registration)
    ).await;

    let registered: RespondRegistration = read(sent).await?;
    Ok(registered.session_token)
}

/// Get the signed-in user's profile
pub async fn me(server: &str, session: &str) -> Result<UserProfile, Error> {
    let url = format!("{server}/me");

    let sent = send(Client::new()
        .get(url)
        .bearer_auth(session)
    ).await;

    read(sent).await
}

/// Get the server's information
pub async fn server_info(server: &str) -> Result<ServerInfo, Error> {
    let url = format!("{server}/server");

    let sent = send(Client::new()
        .get(url)
    ).await;

    read(sent).await
}

/// End a session on the server
pub async fn sign_out(server: &str, session: &str) -> Result<(), Error> {
    let url = format!("{server}/me/session");

    let sent = send(Client::new()
        .delete(url)
        .bearer_auth(session)
    ).await;

    match sent {
        Ok(_) => Ok(()),
        Err(e) => Err(Error::Request(e.to_string())),
    }
}

// HELPER METHODS //

/// Send a request and trace its method, URL and status in the logs
async fn send(request: RequestBuilder) -> reqwest::Result<Response> {

    // Build the request to read its method and URL
    let (client, request) = request.build_split();
    let request = request?;
    let http_call = format!("{} {}", request.method(), request.url());

    // Send it, then trace the call with its status if a response arrived
    match client.execute(request).await {
        Ok(response) => {
            LOGS.info(format!("{http_call} {}", response.status()));
            Ok(response)
        }
        Err(e) => {
            LOGS.error(format!("{http_call} {e}"));
            Err(e)
        }
    }
}

/// Read a response body as `T`, or the server's error message when the request failed
async fn read<T: DeserializeOwned>(
    sent: reqwest::Result<Response>
) -> Result<T, Error> {
    let response = match sent {
        Ok(response) => response,
        Err(e) => return Err(Error::Request(e.to_string())),
    };

    if !response.status().is_success() {
        return match response.json::<ErrorResponse>().await {
            Ok(body) => Err(Error::Server(body.error)),
            Err(e) => Err(Error::Request(e.to_string())),
        };
    }

    match response.json::<T>().await {
        Ok(body) => Ok(body),
        Err(e) => Err(Error::Request(e.to_string())),
    }
}
