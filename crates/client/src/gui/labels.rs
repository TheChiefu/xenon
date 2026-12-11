//! Turns lib values into the text a window shows

use client::errors::Error;
use crate::gui::window::LabelsError;

// PUBLIC METHODS //

/// Get the text to show for an error
pub fn error(labels: &LabelsError, error: Error) -> String {
    match error {
        Error::NotSignedIn => labels.get_not_signed_in().to_string(),
        Error::InvalidServerUrl(detail) => format!("{}: {detail}", labels.get_invalid_server_url()),
        Error::UnsupportedScheme(detail) => format!("{}: {detail}", labels.get_unsupported_scheme()),
        Error::Request(detail) => detail,
        Error::Server(detail) => detail,
        Error::Storage(detail) => detail,
    }
}
