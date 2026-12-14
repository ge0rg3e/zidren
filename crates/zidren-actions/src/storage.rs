//! Private user files. Storage credentials never leave the server.
mod backend;
mod images;

use crate::{Context, Error, Result, Upload, auth::random_token, digest, form::MAX_FILE, invalid};
use axum::{
    http::{Method, header},
    response::{IntoResponse, Response},
};
use backend::Backend;
pub use images::ImageFormat;
use rusqlite::{OptionalExtension, Row, params};
use sha2::{Digest, Sha256};

pub struct Storage<'a>(&'a Context);

#[derive(Debug, serde::Serialize)]
pub struct StoredFile {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: i64,
    pub url: String,
    pub created: i64,
    pub shared: bool,
}
impl StoredFile {
    fn row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let id: String = row.get(0)?;
        Ok(Self {
            url: format!("/_zidren/files/{id}"),
            id,
            name: row.get(1)?,
            mime: row.get(2)?,
            size: row.get(3)?,
            created: row.get(4)?,
            shared: row.get::<_, i64>(5)? > 0,
        })
    }
}
impl Context {
    pub fn storage(&self) -> Storage<'_> {
        Storage(self)
    }
}

pub(super) fn validate(id: &str) -> Result<()> {
    if id.len() != 64
        || !id
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
    {
        return Err(Error::NotFound);
    }
    Ok(())
}

fn check_folder(folder: &str) -> Result<()> {
    if !(1..=64).contains(&folder.len())
        || !folder
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(invalid("Invalid storage folder."));
    }
    Ok(())
}

impl Storage<'_> {
    fn owner(&self) -> Result<i64> {
        let user = self.0.require_user()?.id;
        let active = self.0.identity().query_row(
            "SELECT EXISTS(SELECT 1 FROM zidren_sessions WHERE token_hash=?1 AND user_id=?2 AND expires>unixepoch())",
            (digest(&self.0.token), user),
            |r| r.get::<_, bool>(0),
        )?;
        if !active || self.0.is_guest()? {
            return Err(Error::Forbidden);
        }
        Ok(user)
    }

    pub fn upload(&self, folder: &str, file: &Upload) -> Result<StoredFile> {
        self.store(
            self.owner()?,
            folder,
            file.name(),
            "application/octet-stream",
            file.bytes(),
        )
    }

    pub fn upload_image(
        &self,
        folder: &str,
        file: &Upload,
        max_side: u32,
        format: ImageFormat,
    ) -> Result<StoredFile> {
        let user = self.owner()?;
        let (name, mime, bytes) = images::convert(file, max_side, format)?;
        self.store(user, folder, &name, mime, &bytes)
    }

    fn store(
        &self,
        user: i64,
        folder: &str,
        name: &str,
        mime: &str,
        bytes: &[u8],
    ) -> Result<StoredFile> {
        check_folder(folder)?;
        if bytes.is_empty() || bytes.len() > MAX_FILE {
            return Err(invalid("Files must be nonempty and at most 8 MiB."));
        }
        let backend = Backend::open()?;
        let id = random_token();
        let size = bytes.len() as i64;
        let checksum = format!("{:x}", Sha256::digest(bytes));
        backend.put(&id, bytes)?;
        // Keep network IO outside the write transaction. Serialize quota checks with inserts.
        let insert = || -> Result<StoredFile> {
            let tx = self.0.identity().transaction()?;
            let sizes = tx
                .prepare("SELECT size_bytes FROM zidren_files WHERE user_id=?1")?
                .query_map([user], |r| r.get::<_, i64>(0))?;
            if sizes.len() >= 100
                || sizes.sum::<rusqlite::Result<i64>>()? + size > 100 * 1024 * 1024
            {
                return Err(invalid(
                    "Storage limit reached. Delete a file and try again.",
                ));
            }
            tx.execute(
                "INSERT INTO zidren_files(file_id,user_id,folder,file_name,mime,size_bytes,created,backend,checksum)
                 VALUES(?1,?2,?3,?4,?5,?6,unixepoch(),?7,?8)",
                params![id,user,folder,name,mime,size,backend.key,checksum],
            )?;
            let file = self.lookup(&id, user)?;
            tx.commit()?;
            Ok(file)
        };
        let result = insert();
        if result.is_err() {
            let _ = backend.delete(&id);
        }
        result
    }

    pub fn list(&self, folder: &str) -> Result<Vec<StoredFile>> {
        check_folder(folder)?;
        let user = self.owner()?;
        let mut statement = self.0.identity().prepare(
            "SELECT file_id,file_name,mime,size_bytes,created,CASE WHEN share_until>unixepoch() THEN 1 ELSE 0 END
             FROM zidren_files WHERE user_id=?1 AND folder=?2 ORDER BY created DESC,file_id DESC",
        )?;
        let rows = statement.query_map((user, folder), StoredFile::row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn lookup(&self, id: &str, user: i64) -> Result<StoredFile> {
        validate(id)?;
        self.0
            .identity()
            .query_row(
                "SELECT file_id,file_name,mime,size_bytes,created,CASE WHEN share_until>unixepoch() THEN 1 ELSE 0 END
            FROM zidren_files WHERE file_id=?1 AND user_id=?2",
                (id, user),
                StoredFile::row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    pub fn get(&self, id: &str) -> Result<StoredFile> {
        self.lookup(id, self.owner()?)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        validate(id)?;
        let user = self.owner()?;
        let db = self.0.identity();
        let key: String = db
            .query_row(
                "SELECT backend FROM zidren_files WHERE file_id=?1 AND user_id=?2",
                (id, user),
                |r| r.get(0),
            )
            .optional()?
            .ok_or(Error::NotFound)?;
        let backend = Backend::open()?;
        if backend.key != key {
            return Err(backend::failure());
        }
        backend.delete(id)?;
        db.execute(
            "DELETE FROM zidren_files WHERE file_id=?1 AND user_id=?2",
            (id, user),
        )?;
        Ok(())
    }

    /// Issue a bearer link and invalidate the previous one.
    pub fn temporary_url(&self, id: &str, seconds: i64) -> Result<String> {
        if !(1..=86400).contains(&seconds) {
            return Err(invalid(
                "Link duration must be between 1 second and 24 hours.",
            ));
        }
        let user = self.owner()?;
        validate(id)?;
        let token = random_token();
        let updated = self.0.identity().execute(
            "UPDATE zidren_files SET share_hash=?3,share_until=unixepoch()+?4 WHERE file_id=?1 AND user_id=?2",
            (id, user, digest(&token), seconds),
        )?;
        if updated != 1 {
            return Err(Error::NotFound);
        }
        Ok(format!("/_zidren/files/{id}?token={token}"))
    }

    pub fn revoke(&self, id: &str) -> Result<()> {
        let user = self.owner()?;
        self.lookup(id, user)?;
        self.0.identity().execute(
            "UPDATE zidren_files SET share_hash=NULL,share_until=NULL WHERE file_id=?1 AND user_id=?2",
            (id,user),
        )?;
        Ok(())
    }
}

pub(super) fn download(ctx: &Context, id: &str, method: &Method) -> Result<Response> {
    let (owner, hash) = match ctx.query.all("token") {
        [] => (
            ctx.storage().owner().map_err(|_| Error::NotFound)?,
            String::new(),
        ),
        [token] => {
            validate(token)?;
            (-1, digest(token))
        }
        _ => return Err(Error::NotFound),
    };
    let (file,key,checksum) = ctx.identity().query_row(
        "SELECT file_id,file_name,mime,size_bytes,created,CASE WHEN share_until>unixepoch() THEN 1 ELSE 0 END,backend,checksum
         FROM zidren_files WHERE file_id=?1 AND (user_id=?2 OR (share_hash=?3 AND share_until>unixepoch()))",
        (id,owner,hash),
        |r| Ok((StoredFile::row(r)?,r.get::<_,String>(6)?,r.get::<_,String>(7)?)),
    ).optional()?.ok_or(Error::NotFound)?;
    let backend = Backend::open()?;
    if key != backend.key || !(1..=MAX_FILE as i64).contains(&file.size) {
        return Err(backend::failure());
    }
    let bytes = if method == Method::HEAD {
        Vec::new()
    } else {
        let bytes = backend.read(id, file.size as usize)?;
        if format!("{:x}", Sha256::digest(&bytes)) != checksum {
            return Err(backend::failure());
        }
        bytes
    };
    let (mode, mime) = match file.mime.as_str() {
        "image/webp" | "image/avif" => ("inline", file.mime.as_str()),
        _ => ("attachment", "application/octet-stream"),
    };
    let name = url::form_urlencoded::byte_serialize(file.name.as_bytes())
        .collect::<String>()
        .replace('+', "%20");
    let disposition = format!("{mode}; filename*=UTF-8''{name}");
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::CONTENT_LENGTH, &file.size.to_string()),
            (header::CONTENT_DISPOSITION, &disposition),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; sandbox",
            ),
            (header::REFERRER_POLICY, "no-referrer"),
        ],
        bytes,
    )
        .into_response())
}
