pub mod rtc;
pub mod session;

use std::env;

use tokio_tungstenite::tungstenite::http::Uri;

use crate::errors::Error;

/// Given an server, construct websocket URL based on it
/// by adding relevant client parameters
fn construct_websocket(server: &str) -> Result<Uri, Error> {
    let device = env::consts::OS;
    let appearance = "online";
    let ws_url = format!(
        "{}/ws?appearance={}&device={}",
        upgrade_url_to_ws(server)?,
        appearance,
        device
    );

    match ws_url.parse() {
        Ok(uri) => Ok(uri),
        Err(err) => Err(Error::InvalidServerUrl(format!("{server}: {err}"))),
    }
}

// Convert URL to Websocket URI
fn upgrade_url_to_ws(url: &str) -> Result<String, Error> {

    let Some((scheme, rest)) = url.split_once("://") else {
        return Err(Error::InvalidServerUrl(url.to_string()));
    };

    // Convert prefix to websocket equivalent
    let ws_scheme = match scheme {
        "http" => "ws",
        "https" => "wss",
        _ => return Err(Error::UnsupportedScheme(scheme.to_string())),
    };

    // Reconstruct URL with upgraded websocket prefix
    Ok(format!("{ws_scheme}://{rest}"))
}


// TESTS //

#[cfg(test)]
mod tests {

    #[test]
    fn test_construct_websocket() {
        let server = "https://example.com";
        let expected = format!("wss://example.com/ws?appearance=online&device={}", std::env::consts::OS);
        match super::construct_websocket(server) {
            Ok(url) => assert_eq!(url.to_string(), expected),
            Err(_) => panic!("Test failed")
        }
    }
}
