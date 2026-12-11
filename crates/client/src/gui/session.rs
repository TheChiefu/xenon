//! Signing in and out from the window

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use client::accounts;
use client::auth;
use crate::gui;
use crate::gui::subscriptions::Subscribe;
use crate::gui::window::{App, Entry, RemoveAccountConfirm, Session, SignOutConfirm};

/// Restore the session
pub fn connect(app: &App) {
    let ctx = gui::context();
    auth::restore(ctx);

    ctx.session.signed_in.subscribe_window(app, show_signed_in);
    ctx.session.signed_out.subscribe_window(app, show_signed_out);
    ctx.session.accounts_changed.subscribe_window(app, show_accounts);

    let actions = app.global::<Session>();
    actions.set_signed_in(ctx.session.active_account().is_some());
    actions.set_accounts(accounts());
    actions.on_sign_in(sign_in);
    actions.on_register(register);
    actions.on_switch_account(switch_account);
    actions.on_sign_out(sign_out);
    actions.on_select(select);
    actions.on_remove(remove);
}

// ACTIONS //

/// Start signing in on a background thread
fn sign_in(
    username: SharedString,
    password: SharedString,
    server: SharedString
) {
    let ctx = gui::context();
    tokio::spawn(auth::sign_in(
        ctx,
        username.to_string(),
        password.to_string(),
        server.to_string()
    ));
}

/// Start creating an account on a background thread
fn register(
    username: SharedString,
    password: SharedString,
    display_name: SharedString,
    code: SharedString,
    server: SharedString
) {
    let ctx = gui::context();
    tokio::spawn(auth::register(
        ctx,
        username.to_string(),
        password.to_string(),
        display_name.to_string(),
        code.to_string(),
        server.to_string(),
    ));
}

fn switch_account() {
    let ctx = gui::context();
    auth::switch_account(ctx);
}

/// Ask to confirm before signing out
fn sign_out() {
    let Ok(dialog) = SignOutConfirm::new() else {
        return;
    };

    let sign_out_account = || {
        tokio::spawn(auth::sign_out(gui::context()));
    };
    dialog.on_yes_clicked(sign_out_account);
    let _ = dialog.show();
}

/// Get the saved accounts as rows for the login screen
fn accounts() -> ModelRc<Entry> {
    let mut entries = Vec::new();
    for (key, account) in accounts::list() {
        entries.push(Entry {
            key: key.into(),
            username: account.username.into(),
            server: account.server.into(),
        });
    }

    ModelRc::new(VecModel::from(entries))
}

fn select(key: SharedString) {
    let ctx = gui::context();
    auth::select(ctx, &key);
}

/// Ask to confirm before removing a saved account
fn remove(key: SharedString) {
    let Ok(dialog) = RemoveAccountConfirm::new() else {
        return;
    };

    let remove_account = move || {
        auth::remove(gui::context(), &key);
    };
    dialog.on_yes_clicked(remove_account);
    let _ = dialog.show();
}

// HELPERS //

fn show_signed_in(app: &App) {
    app.global::<Session>().set_signed_in(true);
}

fn show_signed_out(app: &App) {
    app.global::<Session>().set_signed_in(false);
}

fn show_accounts(app: &App) {
    app.global::<Session>().set_accounts(accounts());
}
