//! Application-wide, explicitly expiring JSON values.
use crate::{Context, Data, Error, Result, digest, invalid};
#[cfg(feature = "database")]
use rusqlite::OptionalExtension;

pub struct Cache<'a>(&'a Context);

impl Context {
    pub fn cache(&self) -> Cache<'_> {
        Cache(self)
    }
}

fn key(name: &str) -> Result<String> {
    if name.is_empty() || name.len() > 256 {
        return Err(invalid("Use a cache key of 1 to 256 bytes."));
    }
    Ok(digest(&format!("cache:{name}")))
}

impl Cache<'_> {
    pub fn driver(&self) -> &'static str {
        self.0.state().map_or("database", crate::State::driver)
    }

    /// Replace a value atomically. TTL is in seconds.
    pub fn put(&self, name: &str, value: Data, seconds: i64) -> Result<()> {
        let k = key(name)?;
        if !(1..=2592000).contains(&seconds) {
            return Err(invalid("Cache TTL must be 1 second to 30 days."));
        }
        let text = value.to_string();
        if text.len() > 16384 || serde_json::from_str::<Data>(&text).is_err() {
            return Err(invalid("Invalid cache value or JSON exceeds 16 KiB."));
        }
        if let Some(state) = self.0.state() {
            return state.put(&k, &text, seconds);
        }
        #[cfg(feature = "database")]
        {
            let tx = self.0.identity().transaction()?;
            tx.execute(
                "DELETE FROM zidren_cache WHERE expires<=unixepoch() OR cache_key=?1",
                [&k],
            )?;
            tx.execute(
                "INSERT INTO zidren_cache(cache_key,content,expires) VALUES(?1,?2,unixepoch()+?3)",
                (&k, text, seconds),
            )?;
            tx.commit()?;
            Ok(())
        }
        #[cfg(not(feature = "database"))]
        unreachable!("HTTP contexts always have state")
    }

    pub fn get(&self, name: &str) -> Result<Option<Data>> {
        let k = key(name)?;
        let text: Option<String> = if let Some(state) = self.0.state() {
            state.read(&k, false)?
        } else {
            #[cfg(feature = "database")]
            {
                self.0.identity().query_row("SELECT content FROM zidren_cache WHERE cache_key=?1 AND expires>unixepoch()",[k],|r|r.get(0)).optional()?
            }
            #[cfg(not(feature = "database"))]
            unreachable!("HTTP contexts always have state")
        };
        text.map(|s| {
            serde_json::from_str(&s).map_err(|_| Error::Internal("Invalid cached JSON.".into()))
        })
        .transpose()
    }

    pub fn forget(&self, name: &str) -> Result<()> {
        let k = key(name)?;
        if let Some(state) = self.0.state() {
            state.read(&k, true)?;
            return Ok(());
        }
        #[cfg(feature = "database")]
        self.0
            .identity()
            .execute("DELETE FROM zidren_cache WHERE cache_key=?1", [k])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[tokio::test]
    async fn cache_validation_and_replacement() {
        #[cfg(feature = "database")]
        let (_file, ctx) = crate::jobs::tests::setup();
        #[cfg(not(feature = "database"))]
        let ctx = Context::worker(crate::State::memory());
        let cache = ctx.cache();
        assert!(cache.put("", Data::Null, 1).is_err());
        assert!(cache.put("x", Data::Null, 0).is_err());
        assert!(cache.put("x", json!("a".repeat(16384)), 1).is_err());
        cache.put("sample", Data::Null, 300).unwrap();
        assert_eq!(cache.get("sample").unwrap(), Some(Data::Null));
        cache.put("sample", json!({"n":1}), 10).unwrap();
        assert_eq!(cache.get("sample").unwrap(), Some(json!({"n":1})));
        cache.forget("sample").unwrap();
        assert!(cache.get("sample").unwrap().is_none());
        cache.put("expire", json!(true), 1).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
        assert!(cache.get("expire").unwrap().is_none());
    }
}
