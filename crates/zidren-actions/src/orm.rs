//! Pooled, typed application data for synchronous Zidren handlers.
use super::{Error, Result};
use sqlx::{
    FromRow, MySql, MySqlPool, PgPool, Postgres, QueryBuilder, SqlSafeStr, Sqlite, SqlitePool,
    migrate::{Migration, MigrationType, Migrator},
    mysql::{MySqlConnectOptions, MySqlRow, MySqlSslMode},
    pool::PoolOptions,
    postgres::{PgConnectOptions, PgRow, PgSslMode},
    sqlite::{SqliteConnectOptions, SqliteRow},
};
use std::{marker::PhantomData, path::Path, time::Duration};
use url::Url;

#[derive(Clone)]
pub struct Orm(Pool);

#[derive(Clone)]
enum Pool {
    Sqlite(SqlitePool),
    Postgres(PgPool),
    Mysql(MySqlPool),
    MariaDb(MySqlPool),
}

fn fail(message: &str) -> Error {
    Error::Internal(message.into())
}

fn remote_url(raw: &str) -> Result<(Url, bool)> {
    let invalid = || {
        fail("Expected ZIDREN_DATABASE_URL with a PostgreSQL, MySQL or MariaDB host and database.")
    };
    let url = Url::parse(raw).map_err(|_| invalid())?;
    let host = url.host_str().ok_or_else(invalid)?;
    if !matches!(
        url.scheme(),
        "postgres" | "postgresql" | "mysql" | "mariadb"
    ) || url.path().trim_matches('/').is_empty()
        || url.path().trim_start_matches('/').contains('/')
        || url.fragment().is_some()
        || host.contains('%')
    {
        return Err(invalid());
    }
    let mut plain = false;
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "ssl-mode" | "sslmode" => match value.to_ascii_lowercase().as_str() {
                "disable" | "disabled" if matches!(host, "localhost" | "127.0.0.1" | "[::1]") => {
                    plain = true
                }
                "require" | "required" | "verify-full" | "verify_identity" => {}
                _ => return Err(fail("Remote connections require verified TLS.")),
            },
            "sslrootcert"
            | "ssl-root-cert"
            | "ssl-ca"
            | "sslca"
            | "sslcert"
            | "ssl-cert"
            | "sslkey"
            | "ssl-key"
            | "application_name"
            | "statement-cache-capacity"
            | "charset"
            | "collation"
            | "timezone"
            | "time-zone" => {}
            _ => return Err(fail("Unsupported ZIDREN_DATABASE_URL option.")),
        }
    }
    Ok((url, plain))
}

fn pool<DB: sqlx::Database>() -> PoolOptions<DB> {
    PoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(10))
}

impl Orm {
    pub async fn from_env(sqlite: &Path) -> Result<Self> {
        match std::env::var("ZIDREN_DATABASE_URL") {
            Ok(url) => Self::connect(&url).await,
            Err(std::env::VarError::NotPresent) => {
                let options = SqliteConnectOptions::new()
                    .filename(sqlite)
                    .foreign_keys(true)
                    .busy_timeout(Duration::from_secs(5));
                Ok(Self(Pool::Sqlite(pool().connect_lazy_with(options))))
            }
            Err(_) => Err(fail("Invalid ZIDREN_DATABASE_URL encoding.")),
        }
    }

    pub async fn connect(raw: &str) -> Result<Self> {
        let (mut url, plain) = remote_url(raw)?;
        let invalid = |_| fail("Invalid database connection options.");
        let failed = |e: sqlx::Error| match e {
            sqlx::Error::Tls(_) => {
                fail("Database TLS verification failed. Check the hostname and CA.")
            }
            sqlx::Error::PoolTimedOut => fail("Database connection timed out."),
            _ => fail(
                "Database connection failed. Check the host, credentials, database and TLS settings.",
            ),
        };
        // The driver accepts weaker TLS modes. Set the final mode here after parsing.
        let options: Vec<_> = url
            .query_pairs()
            .into_owned()
            .filter(|(k, _)| k != "sslmode" && k != "ssl-mode")
            .collect();
        url.query_pairs_mut().clear().extend_pairs(options);
        Ok(Self(match url.scheme() {
            "postgres" | "postgresql" => {
                let opts = url
                    .as_str()
                    .parse::<PgConnectOptions>()
                    .map_err(invalid)?
                    .ssl_mode(if plain {
                        PgSslMode::Disable
                    } else {
                        PgSslMode::VerifyFull
                    });
                Pool::Postgres(pool().connect_with(opts).await.map_err(failed)?)
            }
            _ => {
                let maria = url.scheme() == "mariadb";
                url.set_scheme("mysql")
                    .map_err(|_| fail("Invalid MySQL URL."))?;
                let opts = url
                    .as_str()
                    .parse::<MySqlConnectOptions>()
                    .map_err(invalid)?
                    .ssl_mode(if plain {
                        MySqlSslMode::Disabled
                    } else {
                        MySqlSslMode::VerifyIdentity
                    });
                let pool = pool().connect_with(opts).await.map_err(failed)?;
                if maria {
                    Pool::MariaDb(pool)
                } else {
                    Pool::Mysql(pool)
                }
            }
        }))
    }

    pub fn driver(&self) -> &'static str {
        match self.0 {
            Pool::Sqlite(_) => "sqlite",
            Pool::Postgres(_) => "postgres",
            Pool::Mysql(_) => "mysql",
            Pool::MariaDb(_) => "mariadb",
        }
    }

    pub async fn check(&self) -> Result<()> {
        let result = match &self.0 {
            Pool::Sqlite(p) => sqlx::query("SELECT 1").execute(p).await.map(|_| ()),
            Pool::Postgres(p) => sqlx::query("SELECT 1").execute(p).await.map(|_| ()),
            Pool::Mysql(p) | Pool::MariaDb(p) => {
                sqlx::query("SELECT 1").execute(p).await.map(|_| ())
            }
        };
        result.map_err(|_| fail("Database check failed."))
    }

    /// Only trusted, embedded application migrations reach this entry point.
    pub async fn migrate(&self, files: &[(&str, &'static str)]) -> Result<()> {
        let mut migrations = Vec::new();
        for &(name, sql) in files {
            let file = match name.split_once('/') {
                None => name,
                Some((driver, file)) if driver == self.driver() => file,
                _ => continue,
            };
            let bad = || fail("Use numbered ORM migrations such as 001_products.sql.");
            let (number, description) = file.split_once('_').ok_or_else(bad)?;
            let version = number.parse::<i64>().map_err(|_| bad())?;
            if version <= 0 || migrations.iter().any(|m: &Migration| m.version == version) {
                return Err(fail(
                    "ORM migration numbers must be positive and unique per driver.",
                ));
            }
            migrations.push(Migration::new(
                version,
                description.to_owned().into(),
                MigrationType::Simple,
                sql.into_sql_str(),
                false,
            ));
        }
        if migrations.is_empty() {
            return Ok(());
        }
        let mut migrator = Migrator::with_migrations(migrations);
        migrator.dangerous_set_table_name("zidren_orm_migrations");
        match &self.0 {
            Pool::Sqlite(p) => migrator.run(p).await,
            Pool::Postgres(p) => migrator.run(p).await,
            Pool::Mysql(p) | Pool::MariaDb(p) => migrator.run(p).await,
        }
        .map_err(|e| Error::Internal(format!("{} ORM migration failed: {e}", self.driver())))
    }

    pub fn model<T: Model>(&self) -> Query<'_, T> {
        Query {
            orm: self,
            filters: vec![],
            fields: vec![],
            model: PhantomData,
        }
    }
}

pub trait Model:
    Send
    + Unpin
    + for<'r> FromRow<'r, PgRow>
    + for<'r> FromRow<'r, MySqlRow>
    + for<'r> FromRow<'r, SqliteRow>
{
    const TABLE: &'static str;
}

pub enum Value {
    Text(String),
    Integer(i64),
    Bool(bool),
}

impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Self::Text(v.into())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Self::Integer(v)
    }
}
impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

pub struct Query<'a, T> {
    orm: &'a Orm,
    filters: Vec<(&'static str, Value)>,
    fields: Vec<(&'static str, Value)>,
    model: PhantomData<T>,
}

#[derive(Clone, Copy)]
enum Op {
    Select,
    First,
    Insert,
    Update,
    Delete,
}

impl<T: Model> Query<'_, T> {
    pub fn filter(mut self, field: &'static str, value: impl Into<Value>) -> Self {
        self.filters.push((field, value.into()));
        self
    }

    pub fn set(mut self, field: &'static str, value: impl Into<Value>) -> Self {
        self.fields.push((field, value.into()));
        self
    }

    fn build<DB: sqlx::Database>(&self, op: Op) -> Result<QueryBuilder<DB>>
    where
        String: sqlx::Type<DB> + sqlx::Encode<'static, DB>,
        i64: sqlx::Type<DB> + sqlx::Encode<'static, DB>,
        bool: sqlx::Type<DB> + sqlx::Encode<'static, DB>,
    {
        let ident = |name: &str| {
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err(fail("Invalid ORM identifier."));
            }
            let q = if matches!(self.orm.0, Pool::Mysql(_) | Pool::MariaDb(_)) {
                '`'
            } else {
                '"'
            };
            Ok(format!("{q}{name}{q}"))
        };
        let bind = |query: &mut QueryBuilder<DB>, value: &Value| {
            match value {
                Value::Text(s) => query.push_bind(s.clone()),
                Value::Integer(i) => query.push_bind(*i),
                Value::Bool(b) => query.push_bind(*b),
            };
        };
        let table = ident(T::TABLE)?;
        if matches!(op, Op::Insert | Op::Update) == self.fields.is_empty() {
            return Err(fail("Only insert and update require set() fields."));
        }
        if matches!(op, Op::Update | Op::Delete) && self.filters.is_empty() {
            return Err(fail("Update and delete require a filter."));
        }
        let mut query = QueryBuilder::default();
        match op {
            Op::Select | Op::First => {
                query.push("SELECT * FROM ").push(table);
            }
            Op::Delete => {
                query.push("DELETE FROM ").push(table);
            }
            Op::Insert => {
                if !self.filters.is_empty() {
                    return Err(fail("Insert cannot use filters."));
                }
                query.push("INSERT INTO ").push(table).push(" (");
                for (i, (name, _)) in self.fields.iter().enumerate() {
                    if i > 0 {
                        query.push(", ");
                    }
                    query.push(ident(name)?);
                }
                query.push(") VALUES (");
                for (i, (_, value)) in self.fields.iter().enumerate() {
                    if i > 0 {
                        query.push(", ");
                    }
                    bind(&mut query, value);
                }
                query.push(")");
            }
            Op::Update => {
                query.push("UPDATE ").push(table).push(" SET ");
                for (i, (name, value)) in self.fields.iter().enumerate() {
                    if i > 0 {
                        query.push(", ");
                    }
                    query.push(ident(name)?).push(" = ");
                    bind(&mut query, value);
                }
            }
        }
        for (i, (name, value)) in self.filters.iter().enumerate() {
            query
                .push(if i == 0 { " WHERE " } else { " AND " })
                .push(ident(name)?)
                .push(" = ");
            bind(&mut query, value);
        }
        if matches!(op, Op::First) {
            query.push(" LIMIT 1");
        }
        Ok(query)
    }

    pub fn all(self) -> Result<Vec<T>> {
        self.read(Op::Select)
    }
    pub fn first(self) -> Result<Option<T>> {
        Ok(self.read(Op::First)?.pop())
    }
    pub fn insert(self) -> Result<u64> {
        self.write(Op::Insert)
    }
    pub fn update(self) -> Result<u64> {
        self.write(Op::Update)
    }
    pub fn delete(self) -> Result<u64> {
        self.write(Op::Delete)
    }

    fn read(self, op: Op) -> Result<Vec<T>> {
        let runtime = tokio::runtime::Handle::current();
        match &self.orm.0 {
            Pool::Sqlite(p) => {
                runtime.block_on(self.build::<Sqlite>(op)?.build_query_as().fetch_all(p))
            }
            Pool::Postgres(p) => {
                runtime.block_on(self.build::<Postgres>(op)?.build_query_as().fetch_all(p))
            }
            Pool::Mysql(p) | Pool::MariaDb(p) => {
                runtime.block_on(self.build::<MySql>(op)?.build_query_as().fetch_all(p))
            }
        }
        .map_err(|e| Error::Internal(format!("ORM read failed: {e}")))
    }

    fn write(self, op: Op) -> Result<u64> {
        let runtime = tokio::runtime::Handle::current();
        match &self.orm.0 {
            Pool::Sqlite(p) => runtime
                .block_on(self.build::<Sqlite>(op)?.build().execute(p))
                .map(|r| r.rows_affected()),
            Pool::Postgres(p) => runtime
                .block_on(self.build::<Postgres>(op)?.build().execute(p))
                .map(|r| r.rows_affected()),
            Pool::Mysql(p) | Pool::MariaDb(p) => runtime
                .block_on(self.build::<MySql>(op)?.build().execute(p))
                .map(|r| r.rows_affected()),
        }
        .map_err(|e| Error::Internal(format!("ORM write failed: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, sqlx::FromRow, PartialEq)]
    struct Item {
        id: i64,
        title: String,
        done: bool,
    }

    impl Model for Item {
        const TABLE: &'static str = "orm_test_items";
    }

    #[test]
    fn remote_urls_require_a_host_database_and_verified_tls() {
        for driver in ["postgres", "postgresql", "mysql", "mariadb"] {
            let (_, plain) =
                remote_url(&format!("{driver}://app:pass@db.example.org/test")).unwrap();
            assert!(!plain);
        }
        for url in [
            "postgresql://user:secret@db.example.org",
            "postgres://user:secret@db.example.org/db?sslmode=disable",
            "mysql://user:secret@db.example.org/db?ssl-mode=preferred",
            "mariadb://user:secret@localhost/db?socket=somewhere",
            "postgresql://user:secret@localhost/db?sslmode=disable&host=remote",
            "invalid://user:secret@db.example.org/db",
            "",
        ] {
            assert!(!remote_url(url).unwrap_err().to_string().contains("secret"));
        }
    }

    async fn exercise(orm: Orm) {
        orm.check().await.unwrap();
        let files = [
            (
                "001_items.sql",
                "CREATE TABLE orm_test_items (id BIGINT PRIMARY KEY, title VARCHAR(120) NOT NULL, done BOOLEAN NOT NULL)",
            ),
            (
                "sqlite/002_index.sql",
                "CREATE INDEX orm_test_index ON orm_test_items(title)",
            ),
            (
                "postgres/002_index.sql",
                "CREATE INDEX orm_test_index ON orm_test_items(title)",
            ),
            (
                "mysql/002_index.sql",
                "CREATE INDEX orm_test_index ON orm_test_items(title)",
            ),
            (
                "mariadb/002_index.sql",
                "CREATE INDEX orm_test_index ON orm_test_items(title)",
            ),
        ];
        orm.migrate(&files).await.unwrap();
        orm.migrate(&files).await.unwrap();
        assert!(orm.migrate(&[files[0], files[0]]).await.is_err());
        let mut changed = files;
        changed[0].1 = "SELECT 1";
        assert!(orm.migrate(&changed).await.is_err());
        tokio::task::spawn_blocking(move || {
            let items = || orm.model::<Item>();
            let title = "O'Brien 待辦 ?";
            assert_eq!(
                items()
                    .set("id", 1)
                    .set("title", title)
                    .set("done", false)
                    .insert()
                    .unwrap(),
                1
            );
            assert_eq!(
                items()
                    .filter("title", title)
                    .filter("done", false)
                    .first()
                    .unwrap(),
                Some(Item {
                    id: 1,
                    title: title.into(),
                    done: false
                })
            );
            assert!(items().set("done", true).update().is_err());
            assert!(items().delete().is_err());
            assert!(items().filter("unknown field", false).first().is_err());
            assert_eq!(
                items().filter("id", 1).set("done", true).update().unwrap(),
                1
            );
            assert_eq!(items().filter("done", true).all().unwrap().len(), 1);
            assert_eq!(items().filter("id", 1).delete().unwrap(), 1);
            assert!(items().first().unwrap().is_none());
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn sqlite_models_and_migrations() {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        exercise(Orm(Pool::Sqlite(db))).await;
    }

    #[tokio::test]
    #[ignore = "requires an empty, disposable database at ZIDREN_ORM_TEST_URL"]
    async fn remote_models_and_migrations() {
        let url = std::env::var("ZIDREN_ORM_TEST_URL").unwrap();
        let orm = Orm::connect(&url).await.unwrap();
        println!("Testing {}", orm.driver());
        exercise(orm).await;
    }
}
