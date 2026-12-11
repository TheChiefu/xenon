//! Shows errors in the window's alert

use slint::{ComponentHandle, SharedString};

use client::errors::Error;
use crate::gui;
use crate::gui::labels;
use crate::gui::subscriptions::{Subscribe, SubscribeWith};
use crate::gui::window::{App, LabelsError, Status};

// PUBLIC METHODS //

pub fn subscribe(app: &App) {
    let ctx = gui::context();
    ctx.error.subscribe_window(app, show);
    ctx.working.subscribe_window(app, clear);
}

// HELPER METHODS //

fn show(app: &App, error: Error) {
    let text = labels::error(&app.global::<LabelsError>(), error);
    app.global::<Status>().set_error(text.into());
}

fn clear(app: &App) {
    app.global::<Status>().set_error(SharedString::new());
}
