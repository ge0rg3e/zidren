//! Request-scoped identity storage. Local mode uses the original connection.
//! Remote mode sends prepared statements to the configured native database.
use crate::{Context, Orm, orm::Pool};
use rusqlite::{Connection, Params, Result, Row, TransactionBehavior, types::Value};
use std::cell::{Cell, RefCell};
use tokio::runtime::Handle;
mod dialect;
mod remote;
#[cfg(test)]
mod tests;
use remote::Tx;

pub(crate) struct Remote {
    pool: Pool,
    tx: RefCell<Option<Tx>>,
    inserted: Cell<i64>,
}

#[derive(Clone, Copy)]
pub struct Identity<'a> {
    local: &'a Connection,
    remote: Option<&'a Remote>,
}

pub struct Transaction<'a> {
    db: Identity<'a>,
    local: Option<rusqlite::Transaction<'a>>,
    finished: bool,
}

impl<'a> std::ops::Deref for Transaction<'a> {
    type Target = Identity<'a>;
    fn deref(&self) -> &Self::Target {
        &self.db
    }
}

impl Transaction<'_> {
    pub fn commit(mut self) -> Result<()> {
        self.finished = true;
        if let Some(tx) = self.local.take() {
            return tx.commit();
        }
        let remote = self.db.remote.ok_or(rusqlite::Error::InvalidQuery)?;
        let tx = remote.tx.take().ok_or(rusqlite::Error::InvalidQuery)?;
        tx.commit()
    }
}
impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.finished
            && let Some(remote) = self.db.remote
        {
            // Dropping a SQLx transaction queues rollback before the connection is reused.
            remote.tx.take();
        }
    }
}

impl Context {
    pub(crate) fn identity(&self) -> Identity<'_> {
        Identity {
            local: &self.db,
            remote: self.remote.as_ref(),
        }
    }
}

impl Orm {
    pub fn unified(&self) -> crate::Result<bool> {
        match std::env::var("ZIDREN_AUTH_STORAGE") {
            Err(std::env::VarError::NotPresent) => Ok(false),
            Ok(mode) if mode == "sqlite" => Ok(false),
            Ok(mode) if mode == "orm" && self.driver() != "sqlite" => Ok(true),
            _ => Err(crate::Error::Internal(
                "Use ZIDREN_AUTH_STORAGE=sqlite or configure a remote ZIDREN_DATABASE_URL with ZIDREN_AUTH_STORAGE=orm.".into(),
            )),
        }
    }
    pub async fn migrate_identity(&self) -> crate::Result<()> {
        let migrate = match &self.0 {
            Pool::Sqlite(_) => return Ok(()),
            Pool::Postgres(pool) => sqlx::raw_sql(include_str!("postgres.sql"))
                .execute(pool)
                .await
                .map(|_| ()),
            Pool::Mysql(pool) | Pool::MariaDb(pool) => sqlx::raw_sql(include_str!("mysql.sql"))
                .execute(pool)
                .await
                .map(|_| ()),
        };
        migrate.map_err(|e| crate::Error::Internal(format!("Identity migration failed: {e}")))
    }
}

impl Remote {
    pub(crate) fn from_orm(orm: &Orm) -> crate::Result<Option<Self>> {
        Ok(orm.unified()?.then(|| Self {
            pool: orm.0.clone(),
            tx: RefCell::new(None),
            inserted: Cell::new(0),
        }))
    }
}

pub(super) fn factor_sample(
    orm: &Orm,
    path: &std::path::Path,
) -> crate::Result<Option<(i64, Vec<u8>)>> {
    use rusqlite::OptionalExtension;
    let remote = Remote::from_orm(orm)?;
    let local = if remote.is_some() {
        Connection::open_in_memory()?
    } else {
        crate::db::open(path)?
    };
    let identity = Identity {
        local: &local,
        remote: remote.as_ref(),
    };
    Ok(identity
        .query_row(
            "SELECT user_id,secret FROM zidren_totp LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

impl<'a> Identity<'a> {
    pub fn transaction(self) -> Result<Transaction<'a>> {
        self.transaction_with_behavior(TransactionBehavior::Immediate)
    }
    pub fn unchecked_transaction(self) -> Result<Transaction<'a>> {
        self.transaction_with_behavior(TransactionBehavior::Deferred)
    }
    pub fn transaction_with_behavior(
        self,
        behavior: TransactionBehavior,
    ) -> Result<Transaction<'a>> {
        let local = if let Some(remote) = self.remote {
            if remote.tx.borrow().is_some() {
                return Err(rusqlite::Error::InvalidQuery);
            }
            remote.tx.replace(Some(Tx::begin(
                &remote.pool,
                !matches!(behavior, TransactionBehavior::Deferred),
            )?));
            None
        } else {
            Some(rusqlite::Transaction::new_unchecked(self.local, behavior)?)
        };
        Ok(Transaction {
            db: self,
            local,
            finished: false,
        })
    }

    pub fn last_insert_rowid(self) -> i64 {
        self.remote
            .map_or_else(|| self.local.last_insert_rowid(), |r| r.inserted.get())
    }

    pub fn execute(self, sql: &'static str, params: impl Params) -> Result<usize> {
        if self.remote.is_none() {
            return self.local.execute(sql, params);
        }
        Ok(self.run(sql, params)?.0)
    }

    pub fn query_row<T>(
        self,
        sql: &'static str,
        params: impl Params,
        read: impl FnOnce(&Row<'_>) -> Result<T>,
    ) -> Result<T> {
        if self.remote.is_none() {
            return self.local.query_row(sql, params, read);
        }
        let (_, rows) = self.run(sql, params)?;
        let row = rows.first().ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        self.decode(row, read)
    }

    fn decode<T>(self, row: &[Value], read: impl FnOnce(&Row<'_>) -> Result<T>) -> Result<T> {
        self.local.query_row(
            &projection(row.len()),
            rusqlite::params_from_iter(row),
            read,
        )
    }

    pub fn prepare(self, sql: &'static str) -> Result<Statement<'a>> {
        Ok(Statement { db: self, sql })
    }

    fn run(self, sql: &'static str, params: impl Params) -> Result<(usize, Vec<Vec<Value>>)> {
        let remote = self.remote.ok_or(rusqlite::Error::InvalidQuery)?;
        // Reuse rusqlite's public Params/Row codecs for the existing handlers.
        // Only placeholder projections run locally. No identity data is persisted here.
        let count = dialect::parameter_count(sql)?;
        let args = if count == 0 {
            self.local.query_row("SELECT 1", params, |_| Ok(vec![]))?
        } else {
            self.local.query_row(&projection(count), params, |row| {
                (0..count)
                    .map(|i| row.get(i))
                    .collect::<Result<Vec<Value>>>()
            })?
        };
        if let Some(tx) = remote.tx.borrow_mut().as_mut() {
            return tx.run(sql, &args, &remote.inserted);
        }
        // A single framework SELECT already observes a statement snapshot.
        // Explicit transactions above must keep using their own connection.
        if sql.trim_start().starts_with("SELECT ") {
            return remote::read(&remote.pool, sql, &args);
        }
        let mut tx = Tx::begin(&remote.pool, true)?;
        let out = tx.run(sql, &args, &remote.inserted)?;
        tx.commit()?;
        Ok(out)
    }
}

fn projection(n: usize) -> String {
    format!("SELECT {}", vec!["?"; n].join(","))
}

pub struct Statement<'a> {
    db: Identity<'a>,
    sql: &'static str,
}
impl Statement<'_> {
    pub fn query_map<T>(
        &mut self,
        params: impl Params,
        mut read: impl FnMut(&Row<'_>) -> Result<T>,
    ) -> Result<std::vec::IntoIter<Result<T>>> {
        if self.db.remote.is_none() {
            return Ok(self
                .db
                .local
                .prepare(self.sql)?
                .query_map(params, read)?
                .collect::<Vec<_>>()
                .into_iter());
        }
        Ok(self
            .db
            .run(self.sql, params)?
            .1
            .iter()
            .map(|row| self.db.decode(row, &mut read))
            .collect::<Vec<_>>()
            .into_iter())
    }
}
