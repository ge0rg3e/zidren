//! Shared process-local text channels. Keep one static channel per public feed.
use super::Stream;
use std::sync::OnceLock;
use tokio::sync::broadcast;

#[derive(Default)]
pub struct Channel(OnceLock<broadcast::Sender<String>>);

impl Channel {
    pub const fn new() -> Self {
        Self(OnceLock::new())
    }

    fn sender(&self) -> &broadcast::Sender<String> {
        self.0.get_or_init(|| broadcast::channel(64).0)
    }

    /// Publish to current listeners. Messages are not retained for future clients.
    pub fn publish(&self, message: impl Into<String>) {
        let _ = self.sender().send(message.into());
    }

    pub fn events(&self) -> Stream {
        zidren_server::events(self.sender().subscribe())
    }

    /// Authorize in api.rs before returning a socket. Return None to drop a message.
    #[cfg(feature = "websocket")]
    pub fn socket(&self, filter: impl FnMut(&str) -> Option<String> + Send + 'static) -> Socket {
        Socket {
            sender: self.sender().clone(),
            filter: Box::new(filter),
        }
    }
}

#[cfg(feature = "websocket")]
pub struct Socket {
    sender: broadcast::Sender<String>,
    filter: Box<dyn FnMut(&str) -> Option<String> + Send>,
}

#[cfg(feature = "websocket")]
impl Socket {
    pub(super) fn upgrade(mut self, ws: axum::extract::ws::WebSocketUpgrade) -> Stream {
        use axum::extract::ws::Message;
        let mut rx = self.sender.subscribe();
        ws.max_frame_size(65536)
            .max_message_size(65536)
            .on_upgrade(move |mut socket| async move {
                loop {
                    tokio::select! {
                        frame = socket.recv() => match frame {
                            Some(Ok(Message::Text(text))) => {
                                if let Some(message) = (self.filter)(&text) {
                                    let _ = self.sender.send(message);
                                }
                            }
                            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                            _ => break,
                        },
                        event = rx.recv() => match event {
                            Ok(text) => {
                                if socket.send(Message::Text(text.into())).await.is_err() { break; }
                            }
                            Err(broadcast::error::RecvError::Lagged(_)) => continue,
                            Err(_) => break,
                        }
                    }
                }
            })
    }
}
