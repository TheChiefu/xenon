//! The connected server's information

use std::sync::Mutex;

use types::routes::server::ServerInfo;

use crate::api::{self, ErrorMessage};
use crate::events::EventWith;
use crate::state::session::Session;

const NOT_SIGNED_IN: &str = "Not signed in";
const LOCK_FAILED: &str = "server info should not be left locked by a crash";

#[derive(Default)]
pub struct Server {
    pub changed: EventWith<Option<ServerInfo>>,
    info: Mutex<Option<ServerInfo>>,
}

impl Server {

    /// Load the session's server information
    pub async fn load(&self, session: &Session) -> Result<(), ErrorMessage> {
        let Some(account) = session.active_account() else {
            return Err(NOT_SIGNED_IN.to_string());
        };

        let info = api::server_info(&account.server).await?;
        self.set_info(Some(info));
        Ok(())
    }

    /// Get the server's information, if loaded
    pub fn get_info(&self) -> Option<ServerInfo> {
        self.info.lock().expect(LOCK_FAILED).clone()
    }

    /// Replace the server's information
    pub fn set_info(&self, info: Option<ServerInfo>) {
        *self.info.lock().expect(LOCK_FAILED) = info.clone();
        self.changed.publish(info);
    }

    pub fn clear(&self) {
        self.set_info(None);
    }
}
