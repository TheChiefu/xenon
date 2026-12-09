use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::{ClientRequestBuilder, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
use types::events::{ClientEvent, ServerEvent};

use crate::accounts::Account;
use crate::errors::Error;
use crate::events::EventWith;
use crate::logs::LOGS;
use crate::socket::construct_websocket;

const LOCK_FAILED: &str = "socket should not be left locked by a crash";

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Default)]
pub struct SessionSocket {
    pub connection_changed: EventWith<bool>,
    pub event_received: EventWith<ServerEvent>,
    pub reconnecting: EventWith<Duration>,
    reader: Mutex<Option<SplitStream<Socket>>>,
    writer: Mutex<Option<SplitSink<Socket, Message>>>,
    connection: std::sync::Mutex<Option<JoinHandle<()>>>,
    connected: AtomicBool,
}

impl SessionSocket {

    pub async fn connect(&self, account: Account) -> Result<(), Error> {

        // Construct WebSocket URL
        let uri = construct_websocket(&account.server)?;

        // Request WebSocket
        let request = ClientRequestBuilder::new(uri)
            .with_header("Authorization", format!("Bearer {}", &account.session));

        let stream = match tokio_tungstenite::connect_async(request).await {
            Ok((stream, _)) => stream,
            Err(e) => return Err(Error::Request(e.to_string())),
        };

        // Split socket stream
        let (write, read) = stream.split();
        *self.reader.lock().await = Some(read);
        *self.writer.lock().await = Some(write);
        self.set_connected(true);

        self.read().await;
        Ok(())
    }

    pub async fn send(&self, event: ClientEvent) {
        let text = serde_json::to_string(&event).expect("client events should serialize");
        self.write(Message::text(text)).await;
    }

    pub fn set_connection(&self, connection: JoinHandle<()>) {
        *self.connection.lock().expect(LOCK_FAILED) = Some(connection);
    }

    pub async fn close(&self) {

        // Kill the connection
        if let Some(connection) = self.connection.lock().expect(LOCK_FAILED).take() {
            connection.abort();
        }

        // Close the socket
        if let Some(mut write) = self.writer.lock().await.take() {
            let _ = write.close().await;
        }

        if self.get_connected() {
            self.set_connected(false);
        }
    }

    pub fn get_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    fn set_connected(&self, val: bool) {
        self.connected.store(val, Ordering::Relaxed);
        self.connection_changed.publish(val);
    }

    async fn read(&self) {
        let mut reader = self.reader.lock().await;
        let Some(read) = reader.as_mut() else {
            return;
        };

        while let Some(Ok(message)) = read.next().await {
            match message {
                Message::Text(text) => receive(self, text.as_str()),
                Message::Close(_) => break,
                _ => continue,
            }
        }

        // When loop is done, socket is disconnected
        reader.take();
        self.set_connected(false);
    }

    async fn write(&self, message: Message) {
        let mut writer = self.writer.lock().await;
        if let Some(write) = writer.as_mut() {
            write.send(message).await.ok();
        }
    }
}

// HELPER METHODS //

fn receive(socket: &SessionSocket, text: &str) {
    match serde_json::from_str::<ServerEvent>(text) {
        Ok(event) => socket.event_received.publish(event),
        Err(e) => LOGS.error(e.to_string()),
    }
}
