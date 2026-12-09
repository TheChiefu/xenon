//! Starts the desktop client
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gui;

fn main() -> Result<(), slint::PlatformError> {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime should start");

    // Lets tokio::spawn be called from the UI thread while this is in scope
    let _runtime_context = runtime.enter();

    let ctx = client::context::start();
    gui::run(ctx)
}
