use crate::auth;
use crate::errors::Error;
use crate::events::{Event, EventWith};
use crate::socket::session::SessionSocket;
use crate::state::profile::Profile;
use crate::state::server::Server;
use crate::state::session::Session;
use crate::logs::LOGS;

#[derive(Default)]
pub struct Context {
    pub session: Session,
    pub server: Server,
    pub profile: Profile,
    pub socket: SessionSocket,
    pub working: Event,
    pub done: Event,
    pub error: EventWith<Error>,
}

pub fn start() -> &'static Context {
    let ctx: &'static Context = Box::leak(Box::default());
    ctx.error.subscribe(|reason| LOGS.error(format!("{reason:?}")));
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
