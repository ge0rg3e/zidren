# Realtime and streaming

Use `websocket()` for two-way messages and `sse()` for a read-only feed. Declare them in a `.zidren` page and handle connections in `api.rs`. Zidren generates the browser code and manages each connection.

**Development build required.** These bindings and Rust handlers were added after 0.4.0. Install the [development CLI](/docs/installation.md#development-build) from a checkout containing the native realtime example. If you use the published 0.4.0 CLI, follow the [0.4.0 example](https://github.com/zidren-lab/zidren/tree/v0.4.0/examples/realtime) instead.

## WebSockets and server-sent events

From the framework repository, run the example.

```sh
cd examples/realtime
zidren dev
```

Open the printed URL in two tabs. Send a message in one tab. Both tabs should display the same text twice, once from the socket and once from the event stream. The example uses both transports so you can compare them. A chat can use the socket alone. A notifications page can use SSE alone and publish updates from a Rust action.

## Connect the browser

Use [hybrid or client rendering](/docs/pages.md#rendering-modes). Each binding takes a fixed, root-relative path on the current origin. The form waits for both connections before enabling **Send**.

**app/routes/page.zidren**

```zidren
<script>
  let chat = websocket("/socket")
  let feed = sse("/feed")
  let mut message = ""
  fn send() {
    chat.send(message)
    message = ""
  }
</script>

<main>
  <h1>Live announcements</h1>
  <p>Open two tabs and send a message. Everyone on this server can read the feed.</p>
  <form onsubmit|preventDefault={send}>
    <input required maxlength="200" aria-label="Message" bind:value={message} />
    <button disabled={!chat.connected || !feed.connected}>Send</button>
  </form>
  <p role="status">{chat.error} {feed.error}</p>
  <p>WebSocket <output>{chat.data}</output></p>
  <p>Server events <output>{feed.data}</output></p>
  <a href="/progress" data-reload>Stream a report</a>
</main>
```

## Connection state

| Binding | Meaning |
| --- | --- |
| `.connected` | True while the connection is open |
| `.loading` | True while connecting or reconnecting |
| `.data` | Latest text message, initially an empty string |
| `.error` | Current error message, initially an empty string |
| `.send(value)` | Send a text message over a WebSocket |

Sending while disconnected sets an error. Zidren does not queue messages for replay. A closed socket retries after 500 ms, doubling the delay up to 30 seconds. SSE uses the browser's EventSource retry behavior. Leaving the page closes both connections.

Use `zidren build` for deployment. Pages with realtime bindings require a running server and cannot be exported with `zidren build --static`.

## Share a channel

Declare a channel in `app/lib.rs` so both endpoints can use it. A Rust action in the same process can call `crate::app::NEWS.publish("Report ready")` to notify current subscribers.

**app/lib.rs**

```rust
use zidren_actions::Channel;

pub static NEWS: Channel = Channel::new();
```

The channel holds up to 64 messages for active subscribers. Slow readers can miss messages. New subscribers receive future updates only. Each server process has its own channel.

## WebSocket handler

The file path defines `/socket`. Zidren checks the browser origin and limits incoming messages to 64 KiB. The example trims each text message and rejects empty messages and messages longer than 200 characters. Return `Some(text)` to broadcast to every subscriber, including the sender, or `None` to discard the message.

**app/routes/socket/api.rs**

```rust
use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Socket};

pub fn websocket(_ctx: &HttpContext) -> Result<Socket> {
    Ok(NEWS.socket(|text| {
        let message = text.trim();
        if message.is_empty() || message.chars().count() > 200 {
            return None;
        }
        Some(message.to_owned())
    }))
}
```

## SSE handler

The `/feed` endpoint subscribes to the same channel. Each accepted message updates `feed.data`. A page that only reads announcements can omit the socket and the form.

**app/routes/feed/api.rs**

```rust
use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Stream};

pub fn sse(_ctx: &HttpContext) -> Result<Stream> {
    Ok(NEWS.events())
}
```

## Middleware and access checks

Zidren resolves route parameters and runs [middleware](/docs/middleware.md) when a client connects. This example allows 30 connection attempts per peer over 60 seconds, shared across both endpoints. Opening one tab uses two attempts.

**app/middleware.rs**

```rust
use zidren_actions::{HttpContext, Request, Result};

pub fn handle(_ctx: &HttpContext, request: &Request) -> Result<()> {
    if matches!(request.route, "/socket" | "/feed") {
        request.limit("connections", 30, 60)?;
    }
    Ok(())
}
```

Use `&HttpContext` for lightweight handlers or `&Context` for sessions and database access. For a private feed, authorize each subscriber before returning a socket or stream. Middleware runs at connection time. Validate each incoming message in the socket closure and keep blocking work out of it. The example uses a single public channel, so every subscriber sees every accepted message.

## Streaming HTML

For a report that takes time to generate, return the heading immediately and send the rest when it is ready. Click **Stream a report** in the example. The `data-reload` link opens `/progress` as a document. Escape user text with `zidren_actions::escape_html` before inserting it into HTML.

**app/routes/progress/api.rs**

```rust
use zidren_actions::{HttpContext, Result, Stream, stream_html};

pub fn stream(_ctx: &HttpContext) -> Result<Stream> {
    Ok(stream_html(
        "<!doctype html><title>Report</title><main><h1>Report</h1>",
        |out| async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let _ = out.send("<p>Finished</p></main>".into()).await;
        },
    ))
}
```

To inspect both chunks from a terminal, use the port printed by the server.

```sh
curl -N http://127.0.0.1:3000/progress
```

## Migrating from 0.4.0

Move each endpoint from `app/realtime.rs` into its own route directory. Choose one GET handler per `api.rs` file from `get`, `websocket`, `sse` and `stream`. Replace the browser connection script with page bindings and remove its script tag to avoid duplicate subscriptions. Switch pages using `render = "server"` to hybrid or client rendering.

The low-level Axum router in `app/realtime.rs` remains available for custom endpoints. Those routes run outside the usual Zidren middleware and session pipeline and need their own access checks.
