use crate::{Error, Result, digest};
use reqwest::blocking::Client;
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle};
use std::{
    env, fs,
    io::{Read, Write},
    path::PathBuf,
    time::Duration,
};
use url::Url;

pub(super) struct Backend {
    pub key: String,
    driver: Driver,
}
enum Driver {
    Disk(PathBuf),
    Remote(Box<(Bucket, Credentials, Client)>),
}

fn config() -> Error {
    Error::Internal("Invalid private storage configuration.".into())
}
pub(super) fn failure() -> Error {
    Error::Internal("Storage operation failed.".into())
}
fn required(name: &str) -> Result<String> {
    env::var(format!("ZIDREN_STORAGE_{name}"))
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(config)
}
fn endpoint(raw: &str) -> Result<Url> {
    let url = Url::parse(raw).map_err(|_| config())?;
    let local = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
    if !(url.scheme() == "https" || (local && url.scheme() == "http"))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path() != "/"
    {
        return Err(config());
    }
    Ok(url)
}

impl Backend {
    pub fn open() -> Result<Self> {
        let driver = match env::var("ZIDREN_STORAGE_DRIVER") {
            Ok(name) => name,
            Err(env::VarError::NotPresent) => "local".into(),
            Err(_) => return Err(config()),
        };
        if driver == "local" {
            let path = env::var_os("ZIDREN_STORAGE_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| ".zidren/storage".into());
            if path.as_os_str().is_empty() {
                return Err(config());
            }
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(&path).map_err(|_| failure())?;
            let root = path.canonicalize().map_err(|_| failure())?;
            if ["public", "dist/public"]
                .iter()
                .filter_map(|path| fs::canonicalize(path).ok())
                .any(|p| root.starts_with(p))
            {
                return Err(config());
            }
            return Ok(Self {
                key: digest(&format!("local:{}", root.display())),
                driver: Driver::Disk(root),
            });
        }
        let default_region = match driver.as_str() {
            "s3" | "minio" => "us-east-1",
            "r2" => "auto",
            _ => return Err(config()),
        };
        let region = env::var("ZIDREN_STORAGE_REGION").unwrap_or_else(|_| default_region.into());
        let name = required("BUCKET")?;
        if region.is_empty()
            || !region
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-')
            || !(3..=63).contains(&name.len())
            || name.contains("..")
            || !name
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'-'))
        {
            return Err(config());
        }
        let url = match env::var("ZIDREN_STORAGE_ENDPOINT") {
            Ok(raw) => endpoint(&raw)?,
            Err(env::VarError::NotPresent) if driver == "s3" => {
                endpoint(&format!("https://s3.{region}.amazonaws.com"))?
            }
            _ => return Err(config()),
        };
        let key = digest(&format!("{driver}:{url}:{name}"));
        let bucket = Bucket::new(url, UrlStyle::Path, name, region).map_err(|_| config())?;
        let access = required("ACCESS_KEY_ID")?;
        let secret = required("SECRET_ACCESS_KEY")?;
        let creds = match env::var("ZIDREN_STORAGE_SESSION_TOKEN") {
            Ok(token) => Credentials::new_with_token(access, secret, token),
            Err(_) => Credentials::new(access, secret),
        };
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| failure())?;
        Ok(Self {
            key,
            driver: Driver::Remote(Box::new((bucket, creds, client))),
        })
    }

    pub fn put(&self, id: &str, bytes: &[u8]) -> Result<()> {
        match &self.driver {
            Driver::Disk(root) => {
                let path = root.join(id);
                let mut options = fs::OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options.open(&path).map_err(|_| failure())?;
                if file.write_all(bytes).and_then(|_| file.sync_all()).is_err() {
                    drop(file);
                    let _ = fs::remove_file(path);
                    return Err(failure());
                }
            }
            Driver::Remote(remote) => {
                let (bucket, credentials, client) = remote.as_ref();
                let url = bucket
                    .put_object(Some(credentials), &format!("zidren/{id}"))
                    .sign(Duration::from_secs(60));
                let response = client
                    .put(url)
                    .body(bytes.to_vec())
                    .send()
                    .map_err(|_| failure())?;
                if !response.status().is_success() {
                    return Err(failure());
                }
            }
        }
        Ok(())
    }

    pub fn read(&self, id: &str, size: usize) -> Result<Vec<u8>> {
        let reader: Box<dyn Read> = match &self.driver {
            Driver::Disk(root) => {
                let path = root.join(id);
                if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
                    return Err(Error::NotFound);
                }
                Box::new(fs::File::open(path).map_err(|_| failure())?)
            }
            Driver::Remote(remote) => {
                let (bucket, credentials, client) = remote.as_ref();
                let url = bucket
                    .get_object(Some(credentials), &format!("zidren/{id}"))
                    .sign(Duration::from_secs(60));
                let response = client.get(url).send().map_err(|_| failure())?;
                if !response.status().is_success() {
                    return Err(failure());
                }
                Box::new(response)
            }
        };
        let mut bytes = Vec::new();
        reader
            .take(size as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| failure())?;
        if bytes.len() != size {
            return Err(failure());
        }
        Ok(bytes)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        match &self.driver {
            Driver::Disk(root) => {
                if let Err(e) = fs::remove_file(root.join(id))
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(failure());
                }
            }
            Driver::Remote(remote) => {
                let (bucket, credentials, client) = remote.as_ref();
                let url = bucket
                    .delete_object(Some(credentials), &format!("zidren/{id}"))
                    .sign(Duration::from_secs(60));
                let response = client.delete(url).send().map_err(|_| failure())?;
                if !response.status().is_success() {
                    return Err(failure());
                }
            }
        }
        Ok(())
    }
}
