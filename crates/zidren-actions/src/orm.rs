//! Pooled, typed application data for synchronous Zidren handlers.
use super::{Error, Result};
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbBackend, Statement,
    TransactionTrait,
    sea_query::{self as sq, Alias, Expr, ExprTrait, JoinType, Order},
};
use sqlx::{
    FromRow, MySqlPool, PgPool, SqlSafeStr, SqlitePool,
    migrate::{Migration, MigrationType, Migrator},
    mysql::{MySqlConnectOptions, MySqlRow, MySqlSslMode},
    pool::PoolOptions,
    postgres::{PgConnectOptions, PgRow, PgSslMode},
    sqlite::{SqliteConnectOptions, SqliteRow},
};
use std::{marker::PhantomData, path::Path, time::Duration};
use url::Url;

#[derive(Clone)]
pub struct Orm(pub(crate) Pool, pub(crate) Option<crate::State>);

#[derive(Clone)]
pub(crate) enum Pool {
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
    let mut binding_seen = false;
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "ssl-mode" | "sslmode" => match value.to_ascii_lowercase().as_str() {
                "disable" | "disabled" if matches!(host, "localhost" | "127.0.0.1" | "[::1]") => {
                    plain = true
                }
                "require" | "required" | "verify-full" | "verify_identity" => {}
                _ => return Err(fail("Remote connections require verified TLS.")),
            },
            "channel_binding" if matches!(url.scheme(), "postgres" | "postgresql") => {
                if binding_seen {
                    return Err(fail("Duplicate PostgreSQL channel_binding option."));
                }
                binding_seen = true;
                match value.as_ref() {
                    "prefer" | "disable" => {}
                    "require" => {
                        return Err(fail(
                            "PostgreSQL channel_binding=require needs SCRAM-SHA-256-PLUS, which the current SQLx driver cannot negotiate. Connection refused.",
                        ));
                    }
                    _ => return Err(fail("Invalid PostgreSQL channel_binding option.")),
                }
            }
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

fn remote_pool<DB: sqlx::Database>() -> PoolOptions<DB> {
    use sqlx::Connection;
    // SQLx pings on release. Avoid repeating that round trip immediately
    // when the next request reuses the connection.
    pool::<DB>()
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(async move {
                if meta.idle_for >= Duration::from_secs(5) {
                    conn.ping().await?;
                }
                Ok(true)
            })
        })
}

impl Orm {
    /// Keep SQL models and identity storage while routing cache and jobs elsewhere.
    pub fn with_state(mut self, state: crate::State) -> Self {
        self.1 = Some(state);
        self
    }
    #[cfg(test)]
    pub(crate) fn test_pool() -> Self {
        Self(
            Pool::Sqlite(SqlitePool::connect_lazy("sqlite::memory:").unwrap()),
            None,
        )
    }

    pub async fn from_env(sqlite: &Path) -> Result<Self> {
        match std::env::var("ZIDREN_DATABASE_URL") {
            Ok(url) => Self::connect(&url).await,
            Err(std::env::VarError::NotPresent) => {
                let options = SqliteConnectOptions::new()
                    .filename(sqlite)
                    .foreign_keys(true)
                    .busy_timeout(Duration::from_secs(5));
                Ok(Self(Pool::Sqlite(pool().connect_lazy_with(options)), None))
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
            .filter(|(k, _)| !matches!(k.as_str(), "sslmode" | "ssl-mode" | "channel_binding"))
            .collect();
        url.query_pairs_mut().clear().extend_pairs(options);
        Ok(Self(
            match url.scheme() {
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
                    Pool::Postgres(remote_pool().connect_with(opts).await.map_err(failed)?)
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
                    let pool = remote_pool().connect_with(opts).await.map_err(failed)?;
                    if maria {
                        Pool::MariaDb(pool)
                    } else {
                        Pool::Mysql(pool)
                    }
                }
            },
            None,
        ))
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

    /// Execute a trusted seed script separately from the migration ledger.
    pub async fn seed(&self, script: &'static str) -> Result<()> {
        macro_rules! apply {
            ($pool:expr) => {{
                let mut tx = $pool.begin().await.map_err(db_error)?;
                sqlx::raw_sql(script)
                    .execute(&mut *tx)
                    .await
                    .map_err(db_error)?;
                tx.commit().await.map_err(db_error)
            }};
        }
        match &self.0 {
            Pool::Sqlite(p) => apply!(p),
            Pool::Postgres(p) => apply!(p),
            Pool::Mysql(p) | Pool::MariaDb(p) => apply!(p),
        }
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
            tx: None,
            joins: vec![],
            membership: vec![],
            filters: vec![],
            fields: vec![],
            ordering: vec![],
            model: PhantomData,
        }
    }

    // SeaORM wraps the existing pool, including its TLS and connection limits.
    fn connection(&self) -> DatabaseConnection {
        match &self.0 {
            Pool::Sqlite(p) => p.clone().into(),
            Pool::Postgres(p) => p.clone().into(),
            Pool::Mysql(p) | Pool::MariaDb(p) => p.clone().into(),
        }
    }

    /// Run all queries through the supplied handle on one checked-out connection.
    pub fn transaction<R>(&self, work: impl FnOnce(&Transaction<'_>) -> Result<R>) -> Result<R> {
        let rt = tokio::runtime::Handle::current();
        let conn = rt.block_on(self.connection().begin()).map_err(db_error)?;
        let tx = Transaction { orm: self, conn };
        let result = work(&tx);
        if result.is_ok() {
            rt.block_on(tx.conn.commit())
        } else {
            rt.block_on(tx.conn.rollback())
        }
        .map_err(db_error)?;
        result
    }
}

fn db_error(e: impl std::fmt::Display) -> Error {
    Error::Internal(format!("ORM operation failed: {e}"))
}

pub struct Transaction<'a> {
    orm: &'a Orm,
    conn: DatabaseTransaction,
}

impl Transaction<'_> {
    pub fn model<T: Model>(&self) -> Query<'_, T> {
        let mut query = self.orm.model();
        query.tx = Some(&self.conn);
        query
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
    tx: Option<&'a DatabaseTransaction>,
    joins: Vec<(&'static str, &'static str, &'static str)>,
    membership: Vec<(&'static str, Vec<Value>)>,
    filters: Vec<(&'static str, Value)>,
    fields: Vec<(&'static str, Value)>,
    ordering: Vec<(&'static str, Direction)>,
    model: PhantomData<T>,
}

enum Direction {
    Asc,
    Desc,
}

/// One page of matching rows. An empty result has zero pages.
#[derive(Debug, serde::Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: u64,
    pub last_page: u64,
}

#[derive(Clone, Copy)]
enum Op {
    Select,
    First,
    Count,
    Aggregate(&'static str, &'static str),
    Page { limit: i64, offset: i64 },
    Insert,
    Update,
    Delete,
}

impl Value {
    fn bind(&self) -> sq::Value {
        match self {
            Self::Text(v) => v.clone().into(),
            Self::Integer(v) => (*v).into(),
            Self::Bool(v) => (*v).into(),
        }
    }
}

fn ident(name: &'static str) -> Result<&'static str> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(fail("Invalid ORM identifier."));
    }
    Ok(name)
}

impl<T: Model> Query<'_, T> {
    pub fn filter_in<V: Into<Value>>(
        mut self,
        field: &'static str,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        self.membership
            .push((field, values.into_iter().map(Into::into).collect()));
        self
    }

    pub fn join<U: Model>(mut self, local: &'static str, foreign: &'static str) -> Self {
        self.joins.push((U::TABLE, local, foreign));
        self
    }

    /// Fetch children for all parents in one additional filtered query.
    pub fn with_many<U: Model>(
        self,
        foreign: &'static str,
        parent_id: impl Fn(&T) -> i64,
        child_parent: impl Fn(&U) -> i64,
    ) -> Result<Vec<(T, Vec<U>)>> {
        let mut children = self.orm.model::<U>();
        children.tx = self.tx;
        let rows = self.all()?;
        if rows.is_empty() {
            return Ok(vec![]);
        }
        let mut groups = std::collections::BTreeMap::<i64, Vec<U>>::new();
        for row in children
            .filter_in(foreign, rows.iter().map(&parent_id))
            .all()?
        {
            groups.entry(child_parent(&row)).or_default().push(row);
        }
        Ok(rows
            .into_iter()
            .map(|row| {
                let children = groups.remove(&parent_id(&row)).unwrap_or_default();
                (row, children)
            })
            .collect())
    }
    pub fn filter(mut self, field: &'static str, value: impl Into<Value>) -> Self {
        self.filters.push((field, value.into()));
        self
    }

    pub fn set(mut self, field: &'static str, value: impl Into<Value>) -> Self {
        self.fields.push((field, value.into()));
        self
    }

    /// Append an ascending sort key. Use a unique final key for stable pagination.
    pub fn order_by(mut self, field: &'static str) -> Self {
        self.ordering.push((field, Direction::Asc));
        self
    }

    /// Append a descending sort key.
    pub fn order_by_desc(mut self, field: &'static str) -> Self {
        self.ordering.push((field, Direction::Desc));
        self
    }

    fn build(&self, op: Op, backend: DbBackend) -> Result<Statement> {
        let table = ident(T::TABLE)?;
        if matches!(op, Op::Insert | Op::Update) == self.fields.is_empty() {
            return Err(fail("Only insert and update require set() fields."));
        }
        if matches!(op, Op::Update | Op::Delete)
            && self.filters.is_empty()
            && self.membership.is_empty()
        {
            return Err(fail("Update and delete require a filter."));
        }
        if matches!(op, Op::Insert | Op::Update | Op::Delete)
            && (!self.ordering.is_empty() || !self.joins.is_empty())
        {
            return Err(fail("Ordering is only supported for reads."));
        }
        let mut condition = sq::Cond::all();
        for (field, value) in &self.filters {
            condition = condition.add(Expr::col((table, ident(field)?)).eq(value.bind()));
        }
        for (field, values) in &self.membership {
            condition = condition
                .add(Expr::col((table, ident(field)?)).is_in(values.iter().map(Value::bind)));
        }
        match op {
            Op::Insert => {
                if !self.filters.is_empty() || !self.membership.is_empty() {
                    return Err(fail("Insert cannot use filters."));
                }
                let mut insert = sq::Query::insert();
                insert
                    .into_table(table)
                    .columns(
                        self.fields
                            .iter()
                            .map(|(k, _)| ident(k))
                            .collect::<Result<Vec<_>>>()?,
                    )
                    .values(self.fields.iter().map(|(_, v)| Expr::val(v.bind())))
                    .map_err(db_error)?;
                return Ok(backend.build(&insert));
            }
            Op::Update => {
                let mut update = sq::Query::update();
                update.table(table).cond_where(condition);
                for (field, value) in &self.fields {
                    update.value(ident(field)?, value.bind());
                }
                return Ok(backend.build(&update));
            }
            Op::Delete => {
                let mut delete = sq::Query::delete();
                delete.from_table(table).cond_where(condition);
                return Ok(backend.build(&delete));
            }
            _ => {}
        }
        let mut select = sq::Query::select();
        select.from(table).cond_where(condition);
        for (i, (other, local, foreign)) in self.joins.iter().enumerate() {
            let alias = Alias::new(format!("z{i}"));
            select.join_as(
                JoinType::InnerJoin,
                ident(other)?,
                alias.clone(),
                Expr::col((table, ident(local)?)).equals((alias, ident(foreign)?)),
            );
        }
        match op {
            Op::Count => {
                select.expr(Expr::col(sq::Asterisk).count());
            }
            Op::Aggregate(function, field) => {
                let col = Expr::col((table, ident(field)?));
                let aggregate = match function {
                    "SUM" => col.sum(),
                    "MIN" => col.min(),
                    "MAX" => col.max(),
                    _ => return Err(fail("Unknown aggregate.")),
                };
                select.expr(aggregate.cast_as(if backend == DbBackend::MySql {
                    "SIGNED"
                } else {
                    "BIGINT"
                }));
            }
            _ => {
                select.column((table, sq::Asterisk));
                for (field, direction) in &self.ordering {
                    select.order_by(
                        (table, ident(field)?),
                        match direction {
                            Direction::Asc => Order::Asc,
                            Direction::Desc => Order::Desc,
                        },
                    );
                }
                if let Op::Page { limit, offset } = op {
                    select.limit(limit as u64).offset(offset as u64);
                } else if matches!(op, Op::First) {
                    select.limit(1);
                }
            }
        }
        Ok(backend.build(&select))
    }

    pub fn all(self) -> Result<Vec<T>> {
        self.read(Op::Select)
    }
    pub fn first(self) -> Result<Option<T>> {
        Ok(self.read(Op::First)?.pop())
    }

    /// Count all matching rows without fetching models or sorting them.
    pub fn count(&self) -> Result<u64> {
        let total: i64 = self.scalar(Op::Count)?;
        u64::try_from(total).map_err(|_| fail("Invalid ORM row count."))
    }

    /// Fetch a one-based page in the specified order. Count and rows use separate queries.
    pub fn paginate(self, page: u32, per_page: u32) -> Result<Page<T>> {
        if self.ordering.is_empty() {
            return Err(fail("Pagination requires order_by() or order_by_desc()."));
        }
        if page == 0 || per_page == 0 {
            return Err(super::invalid("Page and page size must be positive."));
        }
        let limit = i64::from(per_page);
        let offset = i64::from(page - 1)
            .checked_mul(limit)
            .ok_or_else(|| super::invalid("Page offset is too large."))?;
        let total = self.count()?;
        Ok(Page {
            items: self.read(Op::Page { limit, offset })?,
            page,
            per_page,
            total,
            last_page: total.div_ceil(u64::from(per_page)),
        })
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

    pub fn sum(&self, field: &'static str) -> Result<Option<i64>> {
        self.aggregate("SUM", field)
    }
    pub fn min(&self, field: &'static str) -> Result<Option<i64>> {
        self.aggregate("MIN", field)
    }
    pub fn max(&self, field: &'static str) -> Result<Option<i64>> {
        self.aggregate("MAX", field)
    }

    fn aggregate(&self, func: &'static str, field: &'static str) -> Result<Option<i64>> {
        self.scalar(Op::Aggregate(func, field))
    }

    fn scalar<V: sea_orm::TryGetable>(&self, op: Op) -> Result<V> {
        let db = self.orm.connection();
        let stmt = self.build(op, db.get_database_backend())?;
        let rt = tokio::runtime::Handle::current();
        let row = match self.tx {
            Some(tx) => rt.block_on(tx.query_one_raw(stmt)),
            None => rt.block_on(db.query_one_raw(stmt)),
        }
        .map_err(db_error)?
        .ok_or_else(|| fail("Missing aggregate row."))?;
        row.try_get_by_index(0).map_err(db_error)
    }

    fn read(self, op: Op) -> Result<Vec<T>> {
        let db = self.orm.connection();
        let stmt = self.build(op, db.get_database_backend())?;
        let rt = tokio::runtime::Handle::current();
        let rows = match self.tx {
            Some(tx) => rt.block_on(tx.query_all_raw(stmt)),
            None => rt.block_on(db.query_all_raw(stmt)),
        }
        .map_err(db_error)?;
        // Keep user models source-compatible with #[derive(sqlx::FromRow)].
        rows.iter()
            .map(|row| {
                if let Some(r) = row.try_as_pg_row() {
                    T::from_row(r)
                } else if let Some(r) = row.try_as_mysql_row() {
                    T::from_row(r)
                } else if let Some(r) = row.try_as_sqlite_row() {
                    T::from_row(r)
                } else {
                    return Err(fail("Unsupported ORM row."));
                }
                .map_err(db_error)
            })
            .collect()
    }

    fn write(self, op: Op) -> Result<u64> {
        let db = self.orm.connection();
        let stmt = self.build(op, db.get_database_backend())?;
        let rt = tokio::runtime::Handle::current();
        let result = match self.tx {
            Some(tx) => rt.block_on(tx.execute_raw(stmt)),
            None => rt.block_on(db.execute_raw(stmt)),
        }
        .map_err(db_error)?;
        Ok(result.rows_affected())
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

    #[tokio::test]
    async fn seed_rolls_back_invalid_batches() {
        let pool = PoolOptions::<sqlx::Sqlite>::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        let orm = Orm(Pool::Sqlite(pool.clone()), None);
        orm.seed("CREATE TABLE sample(id INTEGER PRIMARY KEY); INSERT INTO sample VALUES (1);")
            .await
            .unwrap();
        assert!(
            orm.seed("INSERT INTO sample VALUES (2); INSERT INTO sample VALUES (1);")
                .await
                .is_err()
        );
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM sample")
                .fetch_one(&pool)
                .await
                .unwrap(),
            1
        );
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

    #[test]
    fn postgres_channel_binding_never_downgrades_required_authentication() {
        let base = "postgresql://app:secret@db.example.org/test?sslmode=require";
        for mode in ["prefer", "disable"] {
            let (_, plain) = remote_url(&format!("{base}&channel_binding={mode}")).unwrap();
            assert!(!plain);
        }
        for mode in ["require", "%72equire", "require&channel_binding=disable"] {
            let err = remote_url(&format!("{base}&channel_binding={mode}"))
                .unwrap_err()
                .to_string();
            assert!(err.contains("SCRAM-SHA-256-PLUS"));
            assert!(!err.contains("secret"));
        }
        for mode in ["", "invalid", "prefer&channel_binding=require"] {
            assert!(remote_url(&format!("{base}&channel_binding={mode}")).is_err());
        }
        assert!(remote_url("mysql://localhost/test?channel_binding=prefer").is_err());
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
            check_pagination(&orm);
        })
        .await
        .unwrap();
    }

    fn check_pagination(orm: &Orm) {
        let items = || orm.model::<Item>();
        let ordered = || {
            items()
                .filter("done", false)
                .order_by("title")
                .order_by_desc("id")
        };
        let empty = ordered().paginate(1, 2).unwrap();
        assert_eq!((empty.total, empty.last_page, empty.items.len()), (0, 0, 0));
        for (id, title, done) in [
            (1, "B", false),
            (2, "A", false),
            (3, "A", false),
            (4, "A", true),
        ] {
            items()
                .set("id", id)
                .set("title", title)
                .set("done", done)
                .insert()
                .unwrap();
        }
        assert_eq!(
            items().filter_in("id", Vec::<i64>::new()).delete().unwrap(),
            0
        );
        assert_eq!(items().count().unwrap(), 4);
        assert_eq!(items().sum("id").unwrap(), Some(10));
        assert_eq!(items().filter_in("id", [3, 4]).min("id").unwrap(), Some(3));
        assert_eq!(
            items()
                .filter_in("id", Vec::<i64>::new())
                .max("id")
                .unwrap(),
            None
        );
        assert_eq!(
            items()
                .join::<Item>("id", "id")
                .filter("id", 2)
                .all()
                .unwrap()
                .len(),
            1
        );
        let rows = ordered()
            .with_many::<Item>("id", |x| x.id, |y| y.id)
            .unwrap();
        assert_eq!(rows.len(), 3);
        assert!(
            rows.iter()
                .all(|(item, children)| children.len() == 1 && &children[0] == item)
        );
        let aborted: Result<()> = orm.transaction(|tx| {
            tx.model::<Item>().filter("id", 2).delete()?;
            assert_eq!(tx.model::<Item>().count()?, 3);
            Err(Error::Forbidden)
        });
        assert!(matches!(aborted, Err(Error::Forbidden)));
        assert_eq!(items().count().unwrap(), 4);
        orm.transaction(|tx| {
            tx.model::<Item>()
                .filter("id", 4)
                .set("title", "updated")
                .update()?;
            Ok(())
        })
        .unwrap();
        assert_eq!(
            items().filter("id", 4).first().unwrap().unwrap().title,
            "updated"
        );
        assert_eq!(ordered().count().unwrap(), 3);
        assert_eq!(ordered().first().unwrap().unwrap().id, 3);
        let ids = |rows: Vec<Item>| rows.into_iter().map(|row| row.id).collect::<Vec<_>>();
        assert_eq!(ids(ordered().all().unwrap()), [3, 2, 1]);
        let first = ordered().paginate(1, 2).unwrap();
        assert_eq!(
            (first.page, first.per_page, first.total, first.last_page),
            (1, 2, 3, 2)
        );
        assert_eq!(ids(first.items), [3, 2]);
        assert_eq!(ids(ordered().paginate(2, 2).unwrap().items), [1]);
        let past = ordered().paginate(3, 2).unwrap();
        assert!(past.items.is_empty());
        assert_eq!(past.total, 3);
        assert!(items().paginate(1, 2).is_err());
        for (page, size) in [(0, 2), (1, 0), (u32::MAX, u32::MAX)] {
            assert!(matches!(
                ordered().paginate(page, size),
                Err(Error::Invalid(_))
            ));
        }
        assert!(items().order_by("id DESC").all().is_err());
        assert!(ordered().delete().is_err());
        assert!(ordered().set("done", true).update().is_err());
        assert_eq!(items().filter("done", false).delete().unwrap(), 3);
        assert_eq!(items().filter("done", true).delete().unwrap(), 1);
    }

    #[tokio::test]
    async fn sqlite_models_and_migrations() {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        exercise(Orm(Pool::Sqlite(db), None)).await;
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
