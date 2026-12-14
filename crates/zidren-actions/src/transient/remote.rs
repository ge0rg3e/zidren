use super::*;
use redis::{Client, Connection, ConnectionAddr, cmd};
use std::time::Duration;

pub(super) struct Store {
    client: Client,
    prefix: String,
}

fn unavailable(_: redis::RedisError) -> Error {
    Error::Internal("Redis unavailable. Check connection settings and access.".into())
}
fn corrupt(_: serde_json::Error) -> Error {
    Error::Internal("Invalid Redis queue record.".into())
}

impl Store {
    pub(super) fn connect() -> Result<Self> {
        let url =
            std::env::var("ZIDREN_REDIS_URL").map_err(|_| invalid("Set ZIDREN_REDIS_URL."))?;
        let prefix = std::env::var("ZIDREN_REDIS_PREFIX")
            .map_err(|_| invalid("Set a unique ZIDREN_REDIS_PREFIX."))?;
        if !(1..=64).contains(&prefix.len())
            || !prefix
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return Err(invalid("Invalid ZIDREN_REDIS_PREFIX."));
        }
        let client =
            Client::open(url.as_str()).map_err(|_| invalid("Invalid ZIDREN_REDIS_URL."))?;
        match client.get_connection_info().addr() {
            ConnectionAddr::Tcp(host, _)
                if matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1") => {}
            ConnectionAddr::TcpTls {
                insecure: false, ..
            } => (),
            _ => {
                return Err(invalid(
                    "Use rediss:// with certificate verification for remote Redis.",
                ));
            }
        }
        let store = Self {
            client,
            prefix: format!("zidren:{prefix}:v1:"),
        };
        let _: String = cmd("PING")
            .query(&mut store.connection()?)
            .map_err(unavailable)?;
        Ok(store)
    }

    fn connection(&self) -> Result<Connection> {
        let limit = Duration::from_secs(5);
        let c = self
            .client
            .get_connection_with_timeout(limit)
            .map_err(unavailable)?;
        c.set_read_timeout(Some(limit)).map_err(unavailable)?;
        c.set_write_timeout(Some(limit)).map_err(unavailable)?;
        Ok(c)
    }

    pub(super) fn put(&self, key: &str, value: &str, ttl: i64) -> Result<()> {
        cmd("SET")
            .arg(format!("{}{key}", self.prefix))
            .arg(value)
            .arg("EX")
            .arg(ttl)
            .query(&mut self.connection()?)
            .map_err(unavailable)
    }

    pub(super) fn read(&self, key: &str, remove: bool) -> Result<Option<String>> {
        cmd(if remove { "GETDEL" } else { "GET" })
            .arg(format!("{}{key}", self.prefix))
            .query(&mut self.connection()?)
            .map_err(unavailable)
    }

    // One bounded snapshot keeps a claim, its schedule cursor and retry state atomic.
    // Retry only confirmed WATCH conflicts, never an ambiguous network failure.
    pub(super) fn queue<T>(
        &self,
        f: impl Fn(&mut jobs::queue::Queue, i64) -> Result<T>,
    ) -> Result<T> {
        let key = format!("{}queue", self.prefix);
        let mut c = self.connection()?;
        for _ in 0..16 {
            let (raw, (now, _)): (Option<Vec<u8>>, (i64, i64)) = redis::pipe()
                .cmd("WATCH")
                .arg(&key)
                .ignore()
                .cmd("GET")
                .arg(&key)
                .cmd("TIME")
                .query(&mut c)
                .map_err(unavailable)?;
            let mut queue = match &raw {
                Some(bytes) => serde_json::from_slice(bytes).map_err(corrupt)?,
                None => jobs::queue::Queue::default(),
            };
            let result = f(&mut queue, now)?;
            let data = serde_json::to_vec(&queue).map_err(corrupt)?;
            if raw.as_ref() == Some(&data) {
                return Ok(result);
            }
            let committed: Option<()> = redis::pipe()
                .atomic()
                .cmd("SET")
                .arg(&key)
                .arg(data)
                .ignore()
                .query(&mut c)
                .map_err(unavailable)?;
            if committed.is_some() {
                return Ok(result);
            }
        }
        Err(Error::RateLimited)
    }
}
