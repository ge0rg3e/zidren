use axum::{
    Router,
    extract::ws::{Message, WebSocketUpgrade},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::get,
};
use tokio::sync::broadcast;
use zidren_server::{events, stream_html};

pub fn routes(router: Router) -> Router {
    let (tx, _) = broadcast::channel::<String>(64);
    let feed = tx.clone();
    router
        .route(
            "/feed",
            get(move || async move { events(feed.subscribe()) }),
        )
        .route(
            "/socket",
            get(move |headers: HeaderMap, ws: WebSocketUpgrade| async move {
                let origin = headers.get("origin").and_then(|h| h.to_str().ok());
                let host = headers
                    .get("host")
                    .and_then(|h| h.to_str().ok())
                    .unwrap_or("");
                if host.is_empty()
                    || !origin.is_some_and(|o| {
                        o == format!("http://{host}") || o == format!("https://{host}")
                    })
                {
                    return StatusCode::FORBIDDEN.into_response();
                }
                ws.max_message_size(1024)
                    .on_upgrade(move |mut socket| async move {
                        while let Some(Ok(message)) = socket.recv().await {
                            if let Message::Text(text) = message
                                && text.chars().count() <= 200
                            {
                                let _ = tx.send(text.to_string());
                            }
                        }
                    })
            }),
        )
        .route(
            "/progress",
            get(|| async {
                stream_html(
                    "<!doctype html><title>Report</title><main><h1>Report</h1>",
                    |out| async move {
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                        let _ = out.send("<p>Finished</p></main>".into()).await;
                    },
                )
            }),
        )
}
