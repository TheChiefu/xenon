//! Shows who is signed in on the toolbar's identity card

use slint::{ComponentHandle, SharedString};
use types::users::UserProfile;

use crate::gui;
use crate::gui::subscriptions::SubscribeWith;
use crate::gui::window::{App, Profile};

// PUBLIC METHODS //

pub fn subscribe(app: &App) {
    let ctx = gui::context();
    ctx.profile.changed.subscribe_window(app, refresh);
}

// HELPER METHODS //

fn refresh(app: &App, profile: Option<UserProfile>) {
    let displayed_profile = app.global::<Profile>();

    match profile {
        Some(loaded) => {
            displayed_profile.set_username(loaded.username.into());
            displayed_profile.set_display_name(loaded.display_name.into());
        }
        None => {
            displayed_profile.set_username(SharedString::new());
            displayed_profile.set_display_name(SharedString::new());
        }
    }
}
