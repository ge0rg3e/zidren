//! Shared SQL-over-HTTP adapter for native, Docker and Vercel handlers.
use super::{Context, Data, Error, Result};
use reqwest::{Client, Url, redirect::Policy};
use std::{sync::OnceLock, time::Duration};

fn failure() -> Error {
    Error::Internal("Database query failed".into())
}

fn endpoint(connection: &str) -> Result<String> {
    let url = Url::parse(connection).map_err(|_| failure())?;
    let host = url.host_str().ok_or_else(failure)?;
    let (endpoint, region) = host.split_once('.').ok_or_else(failure)?;
    if !matches!(url.scheme(), "postgres" | "postgresql")
        || !endpoint.starts_with("ep-")
        || endpoint.len() == 3
        || !region.ends_with(".neon.tech")
        || !host.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return Err(failure());
    }
    Ok(format!("https://api.{region}/sql"))
}

impl Context {
    /// Execute parameterized PostgreSQL against the configured Neon database.
    pub async fn sql(&self, query: &'static str, params: &[&str]) -> Result<Vec<Data>> {
        static CLIENT: OnceLock<reqwest::Result<Client>> = OnceLock::new();
        let connection = std::env::var("ZIDREN_DATABASE_URL").map_err(|_| failure())?;
        let url = endpoint(&connection)?;
        let client = CLIENT
            .get_or_init(|| {
                Client::builder()
                    .redirect(Policy::none())
                    .timeout(Duration::from_secs(30))
                    .build()
            })
            .as_ref()
            .map_err(|_| failure())?;
        execute(client, &url, &connection, query, params).await
    }
}

async fn execute(
    client: &Client,
    url: &str,
    connection: &str,
    query: &str,
    params: &[&str],
) -> Result<Vec<Data>> {
    let mut secret = reqwest::header::HeaderValue::from_str(connection).map_err(|_| failure())?;
    secret.set_sensitive(true);
    let response = client
        .post(url)
        .header("Neon-Connection-String", secret)
        .header("Content-Type", "application/json")
        .body(serde_json::json!({"query":query,"params":params}).to_string())
        .send()
        .await
        .map_err(|_| failure())?;
    if !response.status().is_success() {
        return Err(failure());
    }
    let bytes = response.bytes().await.map_err(|_| failure())?;
    let mut response: Data = serde_json::from_slice(&bytes).map_err(|_| failure())?;
    match response.get_mut("rows").map(Data::take) {
        Some(Data::Array(rows)) => Ok(rows),
        _ => Err(failure()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn binds_parameters_and_reads_rows() {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/sql", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&stream);
            let mut headers = String::new();
            while !headers.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut headers).unwrap(), 0);
            }
            assert!(headers.starts_with("POST /sql "));
            assert!(
                headers
                    .to_ascii_lowercase()
                    .contains("neon-connection-string: test")
            );
            let body =
                serde_json::json!({"query":"SELECT $1", "params":["Sam's café"]}).to_string();
            let mut bytes = vec![0; body.len()];
            reader.read_exact(&mut bytes).unwrap();
            assert_eq!(bytes, body.as_bytes());
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{\"rows\":[{\"id\":1}]}")
                .unwrap();
        });
        let client = Client::builder().no_proxy().build().unwrap();
        let rows = execute(&client, &url, "test", "SELECT $1", &["Sam's café"])
            .await
            .unwrap();
        assert_eq!(rows, [serde_json::json!({"id":1})]);
        server.join().unwrap();
    }

    #[test]
    fn restrict_sql_requests_to_neon() {
        assert_eq!(
            endpoint("postgresql://user:pass@ep-test-pooler.us-east-2.aws.neon.tech/demo").unwrap(),
            "https://api.us-east-2.aws.neon.tech/sql"
        );
        for bad in [
            "postgres://ep-test.aws.neon.tech.example.com/demo",
            "https://ep-test.aws.neon.tech/demo",
            "postgres://localhost/demo",
        ] {
            assert!(endpoint(bad).is_err());
        }
    }
}
