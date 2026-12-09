//! The window's side of the client

pub mod activity;
pub mod connection;
pub mod errors;
pub mod subscriptions;
pub mod identity;
pub mod server;
pub mod session;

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

    activity::subscribe(&app);
    connection::subscribe(&app);
    errors::subscribe(&app);
    identity::subscribe(&app);
    server::subscribe(&app);
    session::connect(&app);

    app.run()
}
