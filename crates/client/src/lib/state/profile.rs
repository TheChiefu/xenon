//! The signed-in user's profile

use std::sync::Mutex;

use types::users::UserProfile;

use crate::api::{self, ErrorMessage};
use crate::events::EventWith;
use crate::state::session::Session;

const NOT_SIGNED_IN: &str = "Not signed in";
const LOCK_FAILED: &str = "profile should not be left locked by a crash";

#[derive(Default)]
pub struct Profile {
    pub changed: EventWith<Option<UserProfile>>,
    loaded: Mutex<Option<UserProfile>>,
}

impl Profile {

    /// Load the signed-in account's profile from its server
    pub async fn load(&self, session: &Session) -> Result<(), ErrorMessage> {
        let account = match session.active_account() {
            Some(account) => account,
            None => return Err(NOT_SIGNED_IN.to_string()),
        };

        let loaded = api::me(&account.server, &account.session).await?;
        self.set(Some(loaded));
        Ok(())
    }

    /// Get the loaded profile, if any
    pub fn get(&self) -> Option<UserProfile> {
        self.loaded.lock().expect(LOCK_FAILED).clone()
    }

    pub fn clear(&self) {
        self.set(None);
    }

    fn set(&self, profile: Option<UserProfile>) {
        *self.loaded.lock().expect(LOCK_FAILED) = profile.clone();
        self.changed.publish(profile);
    }
}
