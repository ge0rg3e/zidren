use super::{Cell, Handle, Pool, Result, Value, dialect};
use rusqlite::Error;
use sqlx::{Column, MySql, Postgres, QueryBuilder, Row, TypeInfo, ValueRef};

pub(super) enum Tx {
    Pg(sqlx::Transaction<'static, Postgres>),
    My(sqlx::Transaction<'static, MySql>),
}
type Rows = Vec<Vec<Value>>;
type Output = (usize, Rows);

fn failed(e: sqlx::Error) -> Error {
    Error::ToSqlConversionFailure(Box::new(e))
}

impl super::Remote {
    /// Only for a fresh anonymous session. Login, logout and rotation must
    /// invalidate the previous token inside their existing transaction.
    pub(crate) fn create_anonymous(&self) -> Result<Option<String>> {
        let Pool::Postgres(pool) = &self.pool else {
            return Ok(None);
        };
        let token = crate::auth::random_token();
        // Keep the identity writer lock, expiry cleanup and insert atomic in
        // one PostgreSQL statement. No token is issued if the guard is absent.
        let result = Handle::current()
            .block_on(
                sqlx::query(
                    "WITH locked AS (
                    SELECT id FROM zidren_identity_guard WHERE id=1 FOR UPDATE
                 ), expired AS (
                    DELETE FROM zidren_sessions USING locked
                    WHERE expires <= floor(extract(epoch from clock_timestamp()))::bigint
                 )
                 INSERT INTO zidren_sessions(token_hash, user_id, expires)
                 SELECT $1, NULL, floor(extract(epoch from clock_timestamp()))::bigint + 3600
                 FROM locked",
                )
                .bind(crate::digest(&token))
                .execute(pool),
            )
            .map_err(failed)?;
        if result.rows_affected() != 1 {
            return Err(Error::QueryReturnedNoRows);
        }
        Ok(Some(token))
    }
}

fn build<DB: sqlx::Database>(sql: &str, args: &[Value]) -> Result<QueryBuilder<DB>>
where
    String: sqlx::Type<DB> + sqlx::Encode<'static, DB>,
    i64: sqlx::Type<DB> + sqlx::Encode<'static, DB>,
    Vec<u8>: sqlx::Type<DB> + sqlx::Encode<'static, DB>,
{
    let mut parts = sql.split('?');
    let mut q = QueryBuilder::default();
    q.push(parts.next().unwrap_or_default().to_owned());
    for part in parts {
        let (n, tail) = dialect::number(part)?;
        match args.get(n - 1).ok_or(Error::InvalidQuery)? {
            Value::Text(s) => q.push_bind(s.clone()),
            Value::Integer(i) => q.push_bind(*i),
            Value::Blob(b) => q.push_bind(b.clone()),
            Value::Null => q.push("NULL"),
            _ => return Err(Error::InvalidQuery),
        };
        q.push(tail.to_owned());
    }
    Ok(q)
}

fn pg_row(row: sqlx::postgres::PgRow) -> std::result::Result<Vec<Value>, sqlx::Error> {
    row.columns()
        .iter()
        .enumerate()
        .map(|(i, col)| {
            if row.try_get_raw(i)?.is_null() {
                return Ok(Value::Null);
            }
            Ok(match col.type_info().name() {
                "BOOL" => Value::Integer(i64::from(row.try_get::<bool, _>(i)?)),
                "INT8" => Value::Integer(row.try_get(i)?),
                "INT4" => Value::Integer(i64::from(row.try_get::<i32, _>(i)?)),
                "BYTEA" => Value::Blob(row.try_get(i)?),
                _ => Value::Text(row.try_get(i)?),
            })
        })
        .collect()
}
fn my_row(row: sqlx::mysql::MySqlRow) -> std::result::Result<Vec<Value>, sqlx::Error> {
    row.columns()
        .iter()
        .enumerate()
        .map(|(i, col)| {
            if row.try_get_raw(i)?.is_null() {
                return Ok(Value::Null);
            }
            let kind = col.type_info().name();
            Ok(if kind.contains("INT") || kind == "BOOLEAN" {
                Value::Integer(row.try_get_unchecked::<i64, _>(i)?)
            } else if matches!(col.name(), "secret" | "credential_id") {
                Value::Blob(row.try_get(i)?)
            } else {
                // Binary collations also set the BINARY flag on UTF-8 text.
                Value::Text(row.try_get_unchecked::<String, _>(i)?)
            })
        })
        .collect()
}

pub(super) fn read(pool: &Pool, source: &str, args: &[Value]) -> Result<Output> {
    let sql = dialect::adapt(source, matches!(pool, Pool::Postgres(_)))?;
    let rt = Handle::current();
    let rows = match pool {
        Pool::Postgres(pool) => {
            let mut query = build::<Postgres>(&sql, args)?;
            rt.block_on(query.build().fetch_all(pool))
                .map_err(failed)?
                .into_iter()
                .map(pg_row)
                .collect::<std::result::Result<Rows, _>>()
        }
        Pool::Mysql(pool) | Pool::MariaDb(pool) => {
            let mut query = build::<MySql>(&sql, args)?;
            rt.block_on(query.build().fetch_all(pool))
                .map_err(failed)?
                .into_iter()
                .map(my_row)
                .collect::<std::result::Result<Rows, _>>()
        }
        Pool::Sqlite(_) => return Err(Error::InvalidQuery),
    }
    .map_err(failed)?;
    Ok((rows.len(), rows))
}

impl Tx {
    pub fn begin(pool: &Pool, write: bool) -> Result<Self> {
        let rt = Handle::current();
        // Keep the existing single-writer invariants for rotating sessions,
        // consuming challenges, changing roles and allocating audit numbers.
        let lock = "SELECT id FROM zidren_identity_guard WHERE id=1 FOR UPDATE";
        match pool {
            Pool::Postgres(pool) => {
                if !write {
                    // Membership checks and directory reads need the same snapshot.
                    return rt
                        .block_on(
                            pool.begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ, READ ONLY"),
                        )
                        .map(Self::Pg)
                        .map_err(failed);
                }
                let mut tx = rt.block_on(pool.begin()).map_err(failed)?;
                rt.block_on(sqlx::query(lock).fetch_one(&mut *tx))
                    .map_err(failed)?;
                Ok(Self::Pg(tx))
            }
            Pool::Mysql(pool) | Pool::MariaDb(pool) => {
                let mut tx = rt.block_on(pool.begin()).map_err(failed)?;
                if write {
                    rt.block_on(sqlx::query(lock).fetch_one(&mut *tx))
                        .map_err(failed)?;
                }
                Ok(Self::My(tx))
            }
            _ => Err(Error::InvalidQuery),
        }
    }
    pub fn commit(self) -> Result<()> {
        let rt = Handle::current();
        match self {
            Self::Pg(tx) => rt.block_on(tx.commit()),
            Self::My(tx) => rt.block_on(tx.commit()),
        }
        .map_err(failed)
    }
    pub fn run(&mut self, source: &str, args: &[Value], inserted: &Cell<i64>) -> Result<Output> {
        let sql = dialect::adapt(source, matches!(self, Self::Pg(_)))?;
        let rt = Handle::current();
        let read = sql.starts_with("SELECT ");
        let create_user = sql.starts_with("INSERT INTO zidren_users(");
        let ignore = source.contains("DO NOTHING") || source.contains("OR IGNORE");
        let out: std::result::Result<Output, sqlx::Error> = match self {
            Self::Pg(tx) => {
                let mut builder = build::<Postgres>(&sql, args)?;
                if read || sql.contains("RETURNING ") {
                    rt.block_on(builder.build().fetch_all(&mut **tx))
                        .and_then(|rows| {
                            let values = rows
                                .into_iter()
                                .map(pg_row)
                                .collect::<std::result::Result<Rows, _>>()?;
                            if create_user
                                && let Some(Value::Integer(id)) =
                                    values.first().and_then(|r| r.first())
                            {
                                inserted.set(*id);
                            }
                            Ok((values.len(), values))
                        })
                } else {
                    rt.block_on(builder.build().execute(&mut **tx))
                        .map(|r| (r.rows_affected() as usize, vec![]))
                }
            }
            Self::My(tx) => {
                if let Some((delete, cols)) = sql.split_once("RETURNING ") {
                    let from = delete.strip_prefix("DELETE ").ok_or(Error::InvalidQuery)?;
                    let select = format!("SELECT {cols} {from} FOR UPDATE");
                    let mut q = build::<MySql>(&select, args)?;
                    let rows = rt
                        .block_on(q.build().fetch_all(&mut **tx))
                        .map_err(failed)?;
                    if rows.is_empty() {
                        return Ok((0, vec![]));
                    }
                    if rows.len() != 1 {
                        return Err(Error::InvalidQuery);
                    }
                    let mut q = build::<MySql>(delete, args)?;
                    if rt
                        .block_on(q.build().execute(&mut **tx))
                        .map_err(failed)?
                        .rows_affected()
                        != 1
                    {
                        return Err(Error::QueryReturnedNoRows);
                    }
                    return Ok((
                        1,
                        vec![my_row(rows.into_iter().next().unwrap()).map_err(failed)?],
                    ));
                }
                let mut builder = build::<MySql>(&sql, args)?;
                if read {
                    rt.block_on(builder.build().fetch_all(&mut **tx))
                        .and_then(|rows| {
                            Ok((
                                rows.len(),
                                rows.into_iter()
                                    .map(my_row)
                                    .collect::<std::result::Result<Rows, _>>()?,
                            ))
                        })
                } else {
                    let result = rt.block_on(builder.build().execute(&mut **tx));
                    if result.is_ok() && sql.starts_with("INSERT INTO zidren_attempts") {
                        let mut q = build::<MySql>(
                            "SELECT attempts FROM zidren_attempts WHERE account=?1",
                            args,
                        )?;
                        let count = rt
                            .block_on(q.build_query_scalar::<i64>().fetch_one(&mut **tx))
                            .map_err(failed)?;
                        return Ok((usize::from(count <= 8), vec![]));
                    }
                    result.map(|r| {
                        if create_user {
                            inserted.set(r.last_insert_id() as i64);
                        }
                        let n = r.rows_affected() as usize;
                        (
                            if sql.starts_with("REPLACE INTO") {
                                n.min(1)
                            } else {
                                n
                            },
                            vec![],
                        )
                    })
                }
            }
        };
        match out {
            Err(sqlx::Error::Database(ref err)) if ignore && err.is_unique_violation() => {
                Ok((0, vec![]))
            }
            other => other.map_err(failed),
        }
    }
}
