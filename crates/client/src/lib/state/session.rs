//! The signed-in session

use std::sync::Mutex;

use crate::accounts::Account;
use crate::events::Event;

const LOCK_FAILED: &str = "session should not be left locked by a crash";

#[derive(Default)]
pub struct Session {
    pub signed_in: Event,
    pub signed_out: Event,
    pub accounts_changed: Event,
    active: Mutex<Option<Account>>,
}

impl Session {

    /// Start a session with the account
    pub fn start(&self, account: Account) {
        *self.active.lock().expect(LOCK_FAILED) = Some(account);
        self.signed_in.publish();
    }

    /// End the session
    pub fn end(&self) {
        self.active.lock().expect(LOCK_FAILED).take();
        self.signed_out.publish();
    }

    /// Get the signed-in account, if any
    pub fn active_account(&self) -> Option<Account> {
        self.active.lock().expect(LOCK_FAILED).clone()
    }
}
