use std::sync::{LazyLock, Mutex};
use chrono::{DateTime, Local};

use crate::events::EventWith;

const LOCK_FAILED: &str = "logs should not be left locked by a crash";

pub static LOGS: LazyLock<Logs> = LazyLock::new(Logs::default);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Error,
    Warning,
    Info,
}

#[derive(Clone)]
pub struct Entry {
    pub timestamp: DateTime<Local>,
    pub level: Level,
    pub message: String,
}

#[derive(Default)]
pub struct Logs {
    entries: Mutex<Vec<Entry>>,
    pub added: EventWith<Entry>,
}

impl Logs {
    pub fn entries(&self) -> Vec<Entry> {
        self.entries.lock().expect(LOCK_FAILED).clone()
    }

    pub fn error(&self, message: String) {
        self.record(Level::Error, message);
    }

    pub fn warning(&self, message: String) {
        self.record(Level::Warning, message);
    }

    pub fn info(&self, message: String) {
        self.record(Level::Info, message);
    }

    fn record(&self, level: Level, message: String) {

        let entry = Entry {
            timestamp: Local::now(),
            level,
            message
        };

        self.entries.lock().expect(LOCK_FAILED).push(entry.clone());
        self.added.publish(entry);
    }
}
