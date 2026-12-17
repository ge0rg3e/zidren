# Testing a Zidren application

Run `zidren test` from the directory containing `zidren.toml`. No running dev server or application Cargo manifest is required. New projects include a test. In an existing project, run `zidren make test home` to create `tests/home.rs`. The generator preserves existing files.

```rust
use crate::TestApp;

#[test]
fn home_loads() {
    let mut app = TestApp::new();
    app.get("/").assert_status(200).assert_contains("Hello, Zidren");
    app.get("/missing").assert_status(404);
}
```

Use ordinary Rust `#[test]` functions in files directly under `tests/`. Filenames accept ASCII letters, digits and underscores. Each file becomes a module named `test_<filename>` without the extension. Rust's test harness runs tests in parallel by default. A compilation error or failed test exits with a nonzero status.

| Command | Behavior |
| --- | --- |
| `zidren test` | Compile and run the suite |
| `zidren test --list` | Compile and list tests without executing them |
| `zidren test home` | Match a substring of the full Rust test name |
| `zidren test home --watch` | Rerun matching tests on changes until Ctrl+C |

Watch mode monitors `tests/`, `app/`, `public/`, `database/` and `zidren.toml`. It keeps watching after failures. An unmatched filter runs zero tests, as in Cargo. The first run builds dependencies into `.zidren/test/`. Later runs reuse the build cache.

## Forms, sessions and JSON

Try this in [Studio](../examples/studio/tests/tasks.rs) with `zidren test guest_tasks`.

```rust
use crate::TestApp;
use serde_json::json;

#[test]
fn guest_tasks() {
    let mut app = TestApp::new();
    app.action("/", "demo", &[]).assert_redirect("/");
    let task = json!({"title": "Draft", "category": "Design"});
    let created = app.post_json("/api/tasks", &task);
    created.assert_status(201);
    assert!(created.json()["id"].is_number());
    app.clear_session();
    app.get("/api/tasks").assert_status(403);
}
```

Each client keeps the application's cookies by name. `clear_session()` drops them locally. Redirects are returned to the test. The `action`, `post_json` and `send_json` helpers fetch a CSRF token from the local application before submitting. Use `app.action("/", "add", &[("title", "Draft"), ("category", "Design")])` for a form. For a JSON update, use `app.send_json("PATCH", "/api/tasks/1", &json!({"done": true}))`.

Use `app.request("POST", "/api/tasks", &[("Content-Type", "application/json")], "{}")` for custom requests without automatic CSRF. Responses expose `status`, `headers`, `body` and `json()`. These tests use HTTP and do not execute browser JavaScript.

## Isolation

Each `TestApp::new()` starts a separate server on a temporary loopback port. It copies project sources and public files into a temporary working directory. Database applications run migrations against local SQLite. Redis state uses memory during tests. Persistent workers stay off. Memory jobs can still run in the server. Zidren mail goes to a private preview inbox accessible with `app.mail()`. Use `app.root()` for temporary fixtures. Dropping the client stops its server and removes its workspace, including on panic with standard unwinding.

The runner removes inherited `ZIDREN_*` settings from Cargo's environment and starts the application with a small environment. Rust tests and custom handlers still run as ordinary local code with access to the filesystem and network. Replace external integrations in your own application code where needed.

## Browser tests

Install Chromium with Python Playwright. Set `PYTHON` to an interpreter path if needed.

```sh
python -m pip install playwright
python -m playwright install chromium
zidren test --browser
```

Save a script in `tests/browser/home.py`. Each Python file runs once in its own headless Chromium and isolated test server. Zidren supplies `page`, `base_url` and Playwright's `expect`. Assertions and uncaught page errors fail the test.

```python
page.goto("/")
expect(page.locator("h1")).to_contain_text("Hello")
```

Use `zidren test --browser home` to filter by filename, `--list` for discovery, or `--watch` to rerun on edits. Keep shared helpers in files starting with an underscore. Browser tests run trusted project code and can access the network.
