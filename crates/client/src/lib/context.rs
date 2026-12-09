use crate::api::ErrorMessage;
use crate::auth;
use crate::events::{Event, EventWith};
use crate::socket::session::SessionSocket;
use crate::state::profile::Profile;
use crate::state::server::Server;
use crate::state::session::Session;

#[derive(Default)]
pub struct Context {
    pub session: Session,
    pub server: Server,
    pub profile: Profile,
    pub socket: SessionSocket,
    pub working: Event,
    pub done: Event,
    pub error: EventWith<ErrorMessage>,
}

pub fn start() -> &'static Context {
    let ctx: &'static Context = Box::leak(Box::default());
    ctx.session.signed_in.subscribe(move || {
        tokio::spawn(auth::load_session(ctx));
    });
    ctx.session.signed_in.subscribe(move || {
        ctx.socket.set_connection(tokio::spawn(auth::open_socket(ctx)));
    });
    ctx.session.signed_out.subscribe(move || ctx.profile.clear());
    ctx.session.signed_out.subscribe(move || ctx.server.clear());
    ctx.session.signed_out.subscribe(move || {
        tokio::spawn(ctx.socket.close());
    });
    ctx
}
