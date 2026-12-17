# Realtime and streaming

Use a WebSocket to send announcements to the server and server-sent events (SSE) to deliver each announcement to every open tab. A separate route sends an HTML report in two chunks.

For these development features, use the [CLI from a source checkout](/docs/installation.md#development-build). From the framework checkout, run the example.

```sh
cd examples/realtime
zidren dev
```

Open the printed URL in two tabs. Send a message in one tab and watch both outputs update. Select **Stream a report** to see the heading before the result arrives.

## WebSockets and server-sent events

These custom routes run directly on the HTTP router, outside the standard page middleware and session pipeline. Apply your own access checks and limits. The example is a public in-memory feed for one process. It validates browser origins and limits incoming messages. Static exports cannot run realtime endpoints.

To build the example in a minimal project, set `render = "server"` at the top level of `zidren.toml`. Register the three public routes in one module. The WebSocket handler accepts text and publishes it to a Tokio broadcast channel. Each connection to `/feed` subscribes to future messages.

**app/realtime.rs**

```rust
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
```

## Connect the browser

Load the browser script from the layout. The button stays disabled until the socket opens. The event listener writes plain text into the output element.

**app/routes/layout.zidren**

```zidren
<slot /><script src="/feed.js" defer></script>
```

**app/routes/page.zidren**

```zidren
<main>
<h1>Live announcements</h1>
<p>Open two tabs and send a message. The public feed is shared by everyone on this server.</p>
<form><input required maxlength="200" aria-label="Message" /><button disabled>Send</button></form>
<output aria-live="polite"></output>
<a href="/progress" data-reload>Stream a report</a>
</main>
```

**public/feed.js**

```js
const events = new EventSource("/feed");
events.onmessage = event => document.querySelector("output").textContent = event.data;
const socket = new WebSocket("/socket");
const button = document.querySelector("button");
socket.onopen = () => button.disabled = false;
socket.onclose = () => button.disabled = true;
document.querySelector("form").onsubmit = event => {
  event.preventDefault();
  socket.send(document.querySelector("input").value);
};
```

## Streaming HTML

Define `pub fn routes(router: axum::Router) -> axum::Router` in `app/realtime.rs`. Zidren enables Axum WebSockets for this module. Use `zidren_server::events` with a Tokio broadcast receiver and `zidren_server::stream_html` with a shell and an asynchronous producer. The producer receives a bounded sender. Escape text with `zidren_server::html_text` before including it in markup. Streaming is explicit in these endpoints. Ordinary page templates render in one pass.

Use `data-reload` on links to streamed documents. To inspect the response without browser buffering, run this command while the development server is listening on port 3000.

```sh
curl -N http://127.0.0.1:3000/progress
```
