#![cfg(not(target_arch = "wasm32"))]

use std::{
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
};
use zidren_auth_client::{AuthClient, Error};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn rejects_ambiguous_origins_and_remote_plaintext() {
    for origin in [
        "http://example.org",
        "https://a@b",
        "https://a/path",
        "https://a?query",
    ] {
        assert!(matches!(AuthClient::new(origin), Err(Error::InvalidOrigin)));
    }
}

#[tokio::test]
#[ignore = "build examples/studio first with the current CLI"]
async fn separate_clients_keep_independent_sessions() {
    let dir = tempfile::tempdir().unwrap();
    let binary = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/studio/dist")
        .join(format!("zidren-app{}", std::env::consts::EXE_SUFFIX));
    let launch = || {
        let mut cmd = Command::new(&binary);
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("ZIDREN_") {
                cmd.env_remove(key);
            }
        }
        cmd.current_dir(dir.path())
            .env("ZIDREN_DB", dir.path().join("test.sqlite3"))
            .env("ZIDREN_AUTH_API", "email,register")
            .env("ZIDREN_AUTH_PROVIDERS", "google")
            .env("ZIDREN_AUTH_URL", "http://127.0.0.1:3000")
            .env("ZIDREN_GOOGLE_CLIENT_ID", "test-client")
            .env("ZIDREN_GOOGLE_CLIENT_SECRET", "test-secret")
            .env("HOST", "127.0.0.1")
            .env("PORT", "0");
        cmd
    };
    assert!(launch().arg("migrate").status().unwrap().success());
    let mut server = Server(launch().stdout(Stdio::piped()).spawn().unwrap());
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let url = line.trim().strip_prefix("Zidren listening on ").unwrap();
    let mut first = AuthClient::new(url).unwrap();
    let mut second = AuthClient::new(url).unwrap();
    let email = "test@example.org";
    let password = "only-for-local-tests";
    let account = first.sign_up_email(email, password).await.unwrap();
    assert_eq!(account.user.email, email);
    assert!(!account.guest && !account.email_verified);
    assert_eq!(first.get_session().await.unwrap().as_ref(), Some(&account));
    assert!(second.get_session().await.unwrap().is_none());
    assert_eq!(
        second.social_url("google").await.unwrap(),
        format!("{url}/_zidren/auth/google")
    );
    assert!(second.social_url("github").await.is_err());
    assert!(matches!(
        second.sign_in_email(email, "wrong").await,
        Err(Error::Rejected { status: 422, .. })
    ));
    assert_eq!(
        second.sign_in_email(email, password).await.unwrap(),
        account
    );
    first.sign_out().await.unwrap();
    assert!(first.get_session().await.unwrap().is_none());
    assert_eq!(second.get_session().await.unwrap(), Some(account));
}
