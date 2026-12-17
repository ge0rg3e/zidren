// Compiled as the root of the generated Cargo integration test target.
use reqwest::blocking::Client;
use reqwest::header::{COOKIE, HeaderMap, LOCATION, SET_COOKIE};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

pub struct TestApp {
    server: Child,
    dir: tempfile::TempDir,
    client: Client,
    cookies: BTreeMap<String, String>,
    origin: String,
}

impl Drop for TestApp {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

impl TestApp {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().expect("create test workspace");
        let project = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        for folder in ["zidren.toml", "app", "public", "database"] {
            let from = project.join(folder);
            if !from.exists() {
                continue;
            }
            for entry in walkdir::WalkDir::new(from).follow_root_links(false) {
                let entry = entry.expect("read project");
                let dest = dir.path().join(entry.path().strip_prefix(project).unwrap());
                if entry.file_type().is_dir() {
                    fs::create_dir_all(dest).expect("create test directory");
                } else if entry.file_type().is_file() {
                    fs::copy(entry.path(), dest).expect("copy test input");
                }
            }
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_zidren-app"));
        cmd.current_dir(dir.path())
            .env_clear()
            .env("HOST", "127.0.0.1")
            .env("PORT", "0")
            .env("ZIDREN_HTTPS", "0")
            .env("ZIDREN_WORKER", "0")
            .env("ZIDREN_DB", dir.path().join("test.sqlite3"))
            // The dev server also exits on pipe EOF if the test runner is interrupted.
            .env("ZIDREN_DEV_CHILD", dir.path().join("diagnostic.txt"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        for key in ["PATH", "SystemRoot", "TEMP", "TMP", "TMPDIR", "LANG"] {
            if let Some(value) = std::env::var_os(key) {
                cmd.env(key, value);
            }
        }
        let mut app = Self {
            server: cmd.spawn().expect("start test server"),
            dir,
            client,
            cookies: BTreeMap::new(),
            origin: String::new(),
        };
        let output = app.server.stdout.take().unwrap();
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if let Some(port) = line.strip_prefix("Zidren listening on http://127.0.0.1:")
                    && let Ok(port) = port.parse::<u16>()
                {
                    let _ = tx.try_send(port);
                }
            }
        });
        let port = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("test server failed to start, see stderr");
        app.origin = format!("http://127.0.0.1:{port}");
        app
    }

    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    /// Messages captured by Zidren's local mail preview for this app only.
    pub fn mail(&self) -> Vec<String> {
        let inbox = self.root().join(".zidren/mail");
        if !inbox.exists() {
            return Vec::new();
        }
        fs::read_dir(inbox)
            .expect("open test inbox")
            .map(|entry| entry.expect("read test inbox").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
            .map(|path| fs::read_to_string(path).expect("read test email"))
            .collect()
    }

    pub fn clear_session(&mut self) {
        self.cookies.clear();
    }

    pub fn get(&mut self, path: &str) -> Response {
        self.request("GET", path, &[], "")
    }

    pub fn request(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        assert!(
            path.starts_with('/') && !path.starts_with("//"),
            "Expected a local application path"
        );
        let mut request = self
            .client
            .request(method.parse().unwrap(), format!("{}{path}", self.origin));
        if !self.cookies.is_empty() {
            let cookie = self
                .cookies
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("; ");
            request = request.header(COOKIE, cookie);
        }
        for &(name, value) in headers {
            request = request.header(name, value);
        }
        let response = request
            .body(body.to_owned())
            .send()
            .expect("send test request");
        for header in response.headers().get_all(SET_COOKIE) {
            let pair = header.to_str().unwrap().split(';').next().unwrap();
            if let Some((key, value)) = pair.split_once('=') {
                if value.is_empty() {
                    self.cookies.remove(key);
                } else {
                    self.cookies.insert(key.to_owned(), value.to_owned());
                }
            }
        }
        Response {
            status: response.status().as_u16(),
            headers: response.headers().clone(),
            body: response.text().expect("read test response"),
            target: format!("{method} {path}"),
        }
    }

    fn csrf(&mut self) -> String {
        self.request("GET", "/_zidren/csrf", &[("X-Zidren-Request", "1")], "")
            .assert_status(200)
            .json()["csrf"]
            .as_str()
            .expect("missing csrf token")
            .to_owned()
    }

    pub fn action(&mut self, path: &str, name: &str, fields: &[(&str, &str)]) -> Response {
        let token = self.csrf();
        let body = reqwest::Url::parse("http://localhost/")
            .unwrap()
            .query_pairs_mut()
            .append_pair("_csrf", &token)
            .append_pair("_action", name)
            .extend_pairs(fields.iter().copied())
            .finish()
            .query()
            .unwrap()
            .to_owned();
        self.request(
            "POST",
            path,
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &body,
        )
    }

    pub fn post_json(&mut self, path: &str, data: &Value) -> Response {
        self.send_json("POST", path, data)
    }

    pub fn send_json(&mut self, method: &str, path: &str, data: &Value) -> Response {
        let token = self.csrf();
        self.request(
            method,
            path,
            &[
                ("Content-Type", "application/json"),
                ("X-Zidren-CSRF", &token),
            ],
            &data.to_string(),
        )
    }
}

pub struct Response {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: String,
    target: String,
}

impl Response {
    #[track_caller]
    pub fn assert_status(&self, expected: u16) -> &Self {
        assert_eq!(
            self.status, expected,
            "{} returned {}, expected {expected}",
            self.target, self.status
        );
        self
    }
    #[track_caller]
    pub fn assert_contains(&self, text: &str) -> &Self {
        assert!(
            self.body.contains(text),
            "{}: missing {text:?} in response ({})",
            self.target,
            self.status
        );
        self
    }
    #[track_caller]
    pub fn assert_redirect(&self, path: &str) -> &Self {
        assert!(
            matches!(self.status, 301 | 302 | 303 | 307 | 308),
            "{}: expected redirect, got {}",
            self.target,
            self.status
        );
        assert_eq!(
            self.headers.get(LOCATION).and_then(|v| v.to_str().ok()),
            Some(path),
            "{}",
            self.target
        );
        self
    }
    #[track_caller]
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).expect("expected JSON response")
    }
}
