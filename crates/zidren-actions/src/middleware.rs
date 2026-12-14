#[cfg(feature = "database")]
use super::organizations::Role;
use super::{Context, Error, HeaderMap, Method, Result};
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

pub type Middleware = fn(&Context, &Request<'_>) -> Result<()>;

pub struct Request<'a> {
    pub method: &'a Method,
    pub path: &'a str,
    pub route: &'a str,
    pub headers: &'a HeaderMap,
    pub peer: IpAddr,
    pub(super) limits: &'a Limits,
}

type Windows = HashMap<(&'static str, IpAddr), (Instant, u32)>;

#[derive(Default)]
pub(super) struct Limits(Mutex<Windows>);

impl Request<'_> {
    /// A process-local, fixed window per bucket and socket peer.
    pub fn limit(&self, bucket: &'static str, maximum: u32, seconds: u32) -> Result<()> {
        let mut counters = self
            .limits
            .0
            .lock()
            .map_err(|_| Error::Internal("Limiter unavailable".into()))?;
        let now = Instant::now();
        let key = (bucket, self.peer);
        if counters.len() >= 16384 && !counters.contains_key(&key) {
            counters.retain(|_, (end, _)| *end > now);
            if counters.len() >= 16384 {
                return Err(Error::RateLimited);
            }
        }
        let (end, count) = counters.entry(key).or_insert((now, 0));
        if *end <= now {
            *end = now + Duration::from_secs(u64::from(seconds.max(1)));
            *count = 0;
        }
        if *count >= maximum {
            return Err(Error::RateLimited);
        }
        *count += 1;
        Ok(())
    }
}

#[cfg(feature = "database")]
impl Context {
    pub fn require_role(&self, minimum: Role) -> Result<()> {
        self.auth()
            .active_organization()?
            .filter(|org| org.role >= minimum)
            .map(|_| ())
            .ok_or(Error::Forbidden)
    }
}
