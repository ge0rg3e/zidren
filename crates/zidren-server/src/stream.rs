//! Optional application endpoints share the main listener and shutdown.
use axum::{
    Router,
    body::Body,
    response::{
        IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
};
use futures_util::stream;
use std::{convert::Infallible, sync::OnceLock};
use tokio::sync::{broadcast, mpsc};

static ROUTES: OnceLock<fn(Router) -> Router> = OnceLock::new();
pub fn install_routes(routes: fn(Router) -> Router) {
    ROUTES.set(routes).expect("only one application router");
}
pub fn extend_router(router: Router) -> Router {
    match ROUTES.get() {
        Some(configure) => configure(router),
        None => router,
    }
}

/// Send one event per message. Slow receivers skip missed messages.
pub fn events(rx: broadcast::Receiver<String>) -> Response {
    let events = stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(data) => return Some((Ok::<_, Infallible>(Event::default().data(data)), rx)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => return None,
            }
        }
    });
    let mut response = Sse::new(events)
        .keep_alive(KeepAlive::default())
        .into_response();
    response
        .headers_mut()
        .insert("x-accel-buffering", "no".parse().unwrap());
    response
}

/// Send the HTML shell immediately. Render remaining sections asynchronously.
/// Only pass trusted markup. Escape interpolated text with html_text.
pub fn stream_html<F, Fut>(shell: impl Into<String>, render: F) -> Response
where
    F: FnOnce(mpsc::Sender<String>) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let (tx, rx) = mpsc::channel(4);
    tx.try_send(shell.into()).expect("fresh channel");
    tokio::spawn(async move {
        tokio::select! { _=tx.closed()=>{}, _=render(tx.clone())=>{} }
    });
    let chunks = stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|s| (Ok::<_, Infallible>(s), rx))
    });
    (
        [
            ("content-type", "text/html; charset=utf-8"),
            ("cache-control", "no-store"),
            ("x-accel-buffering", "no"),
        ],
        Body::from_stream(chunks),
    )
        .into_response()
}
