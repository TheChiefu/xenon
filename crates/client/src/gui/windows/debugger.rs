//! The debugger window, opened from the app with F12

use std::cell::RefCell;

use slint::{ComponentHandle, ModelRc, VecModel};

use client::logs::{Entry, Level, LOGS};
use crate::gui::subscriptions::SubscribeWith;
use crate::gui::window::{App, Debugger, LogLevel, LogRow};

const TIME_FORMAT: &str = "%H:%M:%S%.f";

// PUBLIC METHODS //

/// Open the debugger when the app asks for it
pub fn connect(app: &App) {

    // Created on first open, then kept for the app's lifetime
    let window: RefCell<Option<Debugger>> = RefCell::new(None);

    app.on_open_debugger(move || {
        let mut window = window.borrow_mut();
        if window.is_none() {
            *window = create();
        }
        if let Some(debugger) = window.as_ref() {
            let _ = debugger.show();
        }
    });
}

// HELPER METHODS //

/// Create the window, filled with every log since startup
fn create() -> Option<Debugger> {
    let debugger = match Debugger::new() {
        Ok(debugger) => debugger,
        Err(e) => {
            LOGS.error(e.to_string());
            return None;
        }
    };

    refresh(&debugger);

    // Show new logs as they're added
    LOGS.added.subscribe_window(
        &debugger, 
        |debugger, _| refresh(debugger)
    );
    Some(debugger)
}

/// Replace the window's rows with every log so far
fn refresh(debugger: &Debugger) {
    let mut rows = Vec::new();
    for entry in LOGS.entries() {
        rows.push(row(entry));
    }
    debugger.set_log_rows(ModelRc::new(VecModel::from(rows)));
}

/// Convert a log into a row the window can show
fn row(entry: Entry) -> LogRow {
    LogRow {
        timestamp: entry.timestamp.format(TIME_FORMAT).to_string().into(),
        level: match entry.level {
            Level::Error => LogLevel::Error,
            Level::Warning => LogLevel::Warning,
            Level::Info => LogLevel::Info,
        },
        message: entry.message.into(),
    }
}
