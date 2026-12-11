//! The window's side of the client

pub mod activity;
pub mod connection;
pub mod alert;
pub mod labels;
pub mod subscriptions;
pub mod identity;
pub mod server;
pub mod session;
pub mod windows;

// Private, so only the window's side can reach the generated Slint types
mod window {
    slint::include_modules!();
}

use std::sync::OnceLock;

use slint::ComponentHandle;

use client::context::Context;
use crate::gui::window::App;

static CONTEXT: OnceLock<&'static Context> = OnceLock::new();

pub fn context() -> &'static Context {
    CONTEXT.get().expect("the window should be running")
}

/// Open the window and run it until it closes
pub fn run(ctx: &'static Context) -> Result<(), slint::PlatformError> {
    let _ = CONTEXT.set(ctx);
    let app = App::new()?;
    if let Ok(language) = std::env::var("XENON_LANG") {
        let _ = slint::select_bundled_translation(&language);
    }

    activity::subscribe(&app);
    connection::subscribe(&app);
    alert::subscribe(&app);
    identity::subscribe(&app);
    server::subscribe(&app);
    session::connect(&app);

    // Pop-up windows
    windows::debugger::connect(&app);

    // Main window, closing it ends the program
    app.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });

    app.run()
}
