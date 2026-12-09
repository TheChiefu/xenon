//! Shows when the window is reconnecting to the server

use std::time::Duration;

use slint::ComponentHandle;

use crate::gui;
use crate::gui::subscriptions::SubscribeWith;
use crate::gui::window::{App, Connection};

// PUBLIC METHODS //

pub fn subscribe(app: &App) {
    let ctx = gui::context();
    ctx.socket.reconnecting.subscribe_window(app, show_reconnecting);
    ctx.socket.connection_changed.subscribe_window(app, hide_reconnecting);
}

// HELPER METHODS //

fn show_reconnecting(app: &App, holdoff: Duration) {
    app.global::<Connection>().set_reconnect_seconds(holdoff.as_secs() as i32);
}

fn hide_reconnecting(app: &App, _: bool) {
    app.global::<Connection>().set_reconnect_seconds(0);
}
