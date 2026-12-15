//! Background jobs, scheduled tasks and retry limits.
use crate::{Context, Data, Error, Result, invalid};
#[cfg(feature = "database")]
use crate::{Orm, Params, Query, auth::random_token, db, digest, mail::Mailer};
#[cfg(feature = "database")]
use rusqlite::{OptionalExtension, Row, params};
#[cfg(feature = "database")]
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub(crate) mod queue;
#[cfg(not(feature = "database"))]
pub use queue::{run_worker, run_worker_with_mail};
pub mod schedule;
pub use schedule::{Schedule, ScheduleStatus};

const MAX_JSON: usize = 16 * 1024;
const LEASE_SECONDS: i64 = 300;
#[cfg(feature = "database")]
const DUE: &str = "SELECT job_id FROM zidren_jobs
    WHERE status IN ('queued','running') AND run_at<=unixepoch()
    ORDER BY run_at,created,job_id LIMIT 1";

/// Only the worker gets the submitted payload. No browser session is replayed.
pub struct Job {
    pub id: String,
    pub name: String,
    pub user_id: Option<i64>,
    pub payload: Data,
    pub attempt: i64,
    pub max_attempts: i64,
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Debug)]
pub struct JobStatus {
    pub id: String,
    pub name: String,
    pub status: String,
    pub attempts: i64,
    pub max_attempts: i64,
    pub created: i64,
    pub output: Data,
}

#[cfg(feature = "database")]
fn status(row: &Row<'_>) -> rusqlite::Result<JobStatus> {
    let output: Option<String> = row.get(6)?;
    Ok(JobStatus {
        id: row.get(0)?,
        name: row.get(1)?,
        status: row.get(2)?,
        attempts: row.get(3)?,
        max_attempts: row.get(4)?,
        created: row.get(5)?,
        output: output
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(Data::Null),
    })
}

pub struct Jobs<'a> {
    ctx: &'a Context,
    delay: i64,
    attempts: i64,
}

impl Context {
    pub fn jobs(&self) -> Jobs<'_> {
        Jobs {
            ctx: self,
            delay: 0,
            attempts: 3,
        }
    }
}

impl Jobs<'_> {
    pub fn delay(mut self, seconds: i64) -> Self {
        self.delay = seconds;
        self
    }
    pub fn attempts(mut self, total: i64) -> Self {
        self.attempts = total;
        self
    }

    #[cfg(feature = "database")]
    fn owner(&self) -> Result<i64> {
        let user = self.ctx.require_user()?.id;
        let active = self.ctx.identity().query_row(
            "SELECT EXISTS(SELECT 1 FROM zidren_sessions WHERE token_hash=?1 AND user_id=?2 AND expires>unixepoch())",
            (digest(&self.ctx.token),user),|r|r.get::<_,bool>(0),
        )?;
        if !active || self.ctx.is_guest()? {
            return Err(Error::Forbidden);
        }
        Ok(user)
    }

    #[cfg(feature = "database")]
    /// Enqueue a server-selected job. Unauthenticated server calls create unowned jobs.
    fn sql_dispatch(&self, name: &str, payload: Data) -> Result<String> {
        let input = validate(name, &payload, self.attempts, self.delay)?;
        let user = self.ctx.user.as_ref().map(|_| self.owner()).transpose()?;
        enqueue(
            self.ctx.identity(),
            user,
            name,
            &input,
            self.attempts,
            self.delay,
        )
    }

    #[cfg(feature = "database")]
    fn sql_get(&self, id: &str) -> Result<JobStatus> {
        self.ctx
            .identity()
            .query_row(
                "SELECT job_id,job_name,status,attempts,max_attempts,created,result_json
             FROM zidren_jobs WHERE job_id=?1 AND user_id=?2",
                (id, self.owner()?),
                status,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    #[cfg(feature = "database")]
    fn sql_recent(&self) -> Result<Vec<JobStatus>> {
        let user = self.owner()?;
        let mut stmt = self.ctx.identity().prepare(
            "SELECT job_id,job_name,status,attempts,max_attempts,created,result_json
             FROM zidren_jobs WHERE user_id=?1 ORDER BY created DESC,job_id DESC LIMIT 25",
        )?;
        Ok(stmt
            .query_map([user], status)?
            .collect::<rusqlite::Result<_>>()?)
    }

    #[cfg(feature = "database")]
    fn sql_cancel(&self, id: &str) -> Result<()> {
        self.change(
            id,
            "UPDATE zidren_jobs SET status='cancelled',payload='null',finished=unixepoch()
             WHERE job_id=?1 AND user_id=?2 AND status='queued'",
        )
    }

    #[cfg(feature = "database")]
    fn sql_retry(&self, id: &str) -> Result<()> {
        self.change(
            id,
            "UPDATE zidren_jobs SET status='queued',attempts=0,run_at=unixepoch(),finished=NULL
             WHERE job_id=?1 AND user_id=?2 AND status='failed'",
        )
    }

    #[cfg(feature = "database")]
    fn change(&self, id: &str, sql: &'static str) -> Result<()> {
        if self.ctx.identity().execute(sql, (id, self.owner()?))? != 1 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}

fn valid_name(name: &str) -> bool {
    (1..=80).contains(&name.len())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
}

fn validate(name: &str, payload: &Data, attempts: i64, delay: i64) -> Result<String> {
    if !valid_name(name) {
        return Err(invalid("Invalid job name."));
    }
    if !(0..=2_592_000).contains(&delay) || !(1..=10).contains(&attempts) {
        return Err(invalid(
            "Choose 1 to 10 attempts and a delay of up to 30 days.",
        ));
    }
    let input = payload.to_string();
    if input.len() > MAX_JSON || serde_json::from_str::<Data>(&input).is_err() {
        return Err(invalid("Invalid job payload or JSON exceeds 16 KiB."));
    }
    Ok(input)
}

#[cfg(feature = "database")]
fn enqueue(
    db: crate::identity::Identity<'_>,
    user: Option<i64>,
    name: &str,
    input: &str,
    attempts: i64,
    delay: i64,
) -> Result<String> {
    let id = random_token();
    db.execute(
            "INSERT INTO zidren_jobs(job_id,user_id,job_name,payload,status,attempts,max_attempts,created,run_at)
             VALUES(?1,?2,?3,?4,'queued',0,?5,unixepoch(),unixepoch()+?6)",
            params![id,user,name,input,attempts,delay],
        )?;
    Ok(id)
}

#[cfg(feature = "database")]
struct Claim {
    job: Job,
    token: String,
}

#[cfg(feature = "database")]
fn claim(ctx: &Context) -> Result<Option<Claim>> {
    let identity = ctx.identity();
    // Avoid acquiring the shared write lock when the queue is idle.
    if identity
        .query_row(DUE, [], |_| Ok(()))
        .optional()?
        .is_none()
    {
        return Ok(None);
    }
    let tx = identity.transaction()?;
    // A worker can disappear during the final attempt. Do not retry it forever.
    tx.execute(
        "UPDATE zidren_jobs SET status='failed',finished=unixepoch(),claim=NULL
         WHERE status='running' AND run_at<=unixepoch() AND attempts>=max_attempts",
        [],
    )?;
    let Some(id) = tx
        .query_row(DUE, [], |r| r.get::<_, String>(0))
        .optional()?
    else {
        tx.commit()?;
        return Ok(None);
    };
    let token = random_token();
    tx.execute(
        "UPDATE zidren_jobs SET status='running',attempts=attempts+1,claim=?2,run_at=unixepoch()+?3 WHERE job_id=?1",
        (&id,&token,LEASE_SECONDS),
    )?;
    let job = tx.query_row(
        "SELECT job_name,user_id,payload,attempts,max_attempts FROM zidren_jobs WHERE job_id=?1",
        [&id],
        |row| {
            let input: String = row.get(2)?;
            Ok(Job {
                id: id.clone(),
                name: row.get(0)?,
                user_id: row.get(1)?,
                payload: serde_json::from_str(&input).map_err(|_| rusqlite::Error::InvalidQuery)?,
                attempt: row.get(3)?,
                max_attempts: row.get(4)?,
            })
        },
    )?;
    tx.commit()?;
    Ok(Some(Claim { job, token }))
}

#[cfg(feature = "database")]
fn finish(ctx: &Context, claim: &Claim, result: Result<Data>) -> Result<()> {
    let job = &claim.job;
    let db = ctx.identity();
    let output = result
        .ok()
        .map(|v| v.to_string())
        .filter(|s| s.len() <= MAX_JSON && serde_json::from_str::<Data>(s).is_ok());
    // Each attempt has its own token. A late worker cannot overwrite a newer claim.
    if let Some(output) = output {
        db.execute(
            "UPDATE zidren_jobs SET status='completed',result_json=?3,payload='null',finished=unixepoch(),claim=NULL
             WHERE job_id=?1 AND claim=?2",
            (&job.id,&claim.token,output),
        )?;
    } else if job.attempt < job.max_attempts {
        db.execute(
            "UPDATE zidren_jobs SET status='queued',run_at=unixepoch()+?3,claim=NULL
             WHERE job_id=?1 AND claim=?2",
            (&job.id, &claim.token, 1_i64 << job.attempt),
        )?;
    } else {
        db.execute(
            "UPDATE zidren_jobs SET status='failed',finished=unixepoch(),claim=NULL WHERE job_id=?1 AND claim=?2",
            (&job.id,&claim.token),
        )?;
    }
    Ok(())
}

pub type Handler = fn(&Context, &Job) -> Result<Data>;

#[cfg(feature = "database")]
pub(crate) fn process(ctx: &Context, handler: Handler) -> Result<bool> {
    let Some(claim) = claim(ctx)? else {
        return Ok(false);
    };
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(ctx, &claim.job)))
            .unwrap_or_else(|_| Err(Error::Internal("Job handler panicked".into())));
    if result.is_err() {
        eprintln!("Job {} attempt {} failed", claim.job.id, claim.job.attempt);
    }
    finish(ctx, &claim, result)?;
    Ok(true)
}

#[cfg(feature = "database")]
fn context(path: &Path, orm: Orm) -> Result<Context> {
    let db = if orm.unified()? {
        rusqlite::Connection::open_in_memory()?
    } else {
        db::open(path)?
    };
    Context::without_session(
        db,
        orm,
        Params::new(),
        Query::default(),
        Mailer::Off,
        Arc::from([]),
    )
}

#[cfg(feature = "database")]
/// Run the application's handler outside the request and without a signed-in session.
pub async fn worker(path: PathBuf, orm: Orm, handler: Handler, once: bool) -> Result<()> {
    scheduled_worker(path, orm, handler, once, Schedule::default()).await
}

#[cfg(feature = "database")]
/// Check recurring jobs before claiming work. Handlers never run inside the schedule transaction.
pub async fn scheduled_worker(
    path: PathBuf,
    orm: Orm,
    handler: Handler,
    once: bool,
    schedule: Schedule,
) -> Result<()> {
    worker_loop(path, orm, handler, once, schedule, Mailer::Off).await
}

#[cfg(feature = "database")]
pub async fn scheduled_worker_with_mail(
    path: PathBuf,
    orm: Orm,
    handler: Handler,
    once: bool,
    schedule: Schedule,
    dev: bool,
) -> Result<()> {
    worker_loop(path, orm, handler, once, schedule, Mailer::worker(dev)?).await
}

#[cfg(feature = "database")]
async fn worker_loop(
    path: PathBuf,
    orm: Orm,
    handler: Handler,
    once: bool,
    schedule: Schedule,
    mailer: Mailer,
) -> Result<()> {
    let schedule = Arc::new(schedule);
    let mut stopping = Box::pin(zidren_server::shutdown_signal());
    let mut cleanup = std::time::Instant::now();
    let mut check = cleanup;
    loop {
        let db = path.clone();
        let pool = orm.clone();
        let prune = std::time::Instant::now() >= cleanup;
        let due =
            (!schedule.is_empty() && std::time::Instant::now() >= check).then(|| schedule.clone());
        let shared = schedule.clone();
        let worker_mailer = mailer.clone();
        let mut task = tokio::task::spawn_blocking(move || {
            let mut ctx = context(&db, pool)?;
            ctx.mailer = worker_mailer;
            if let Some(store) = ctx.state() {
                return Ok((queue::process(&ctx, store, handler, shared.as_ref())?, None));
            }
            if prune {
                ctx.identity().execute(
                    "DELETE FROM zidren_jobs WHERE finished<unixepoch()-604800",
                    [],
                )?;
            }
            let next = due.map(|s| s.tick(&ctx)).transpose()?;
            Ok::<_, Error>((process(&ctx, handler)?, next))
        });
        let (worked, next) = tokio::select! {
            result = &mut task => result
                .map_err(|_| Error::Internal("Worker stopped.".into()))??,
            _ = &mut stopping => {
                task.await
                    .map_err(|_| Error::Internal("Worker stopped.".into()))??;
                mailer.shutdown();
                return Ok(());
            }
        };
        if once {
            mailer.shutdown();
            return Ok(());
        }
        if prune {
            cleanup = std::time::Instant::now() + Duration::from_secs(3600);
        }
        if let Some((deadline, _)) = next {
            check = deadline;
        }
        if !worked {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(750)) => {}
                _ = &mut stopping => {
                    mailer.shutdown();
                    return Ok(());
                }
            }
        }
    }
}

#[cfg(feature = "database")]
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::json;

    pub(crate) fn setup() -> (tempfile::NamedTempFile, Context) {
        let file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let ctx = context(file.path(), Orm::test_pool()).unwrap();
        (file, ctx)
    }

    fn expire(ctx: &Context) {
        ctx.db
            .execute("UPDATE zidren_jobs SET run_at=unixepoch()-1", [])
            .unwrap();
    }

    #[tokio::test]
    async fn account_ownership_with_memory_state() {
        let (file, mut ctx) = setup();
        let state = crate::State::memory();
        ctx.orm = ctx.orm.clone().with_state(state.clone());
        ctx.register("owner@example.org", "another test password")
            .unwrap();
        let owner = ctx.jobs().owner().unwrap();
        let id = ctx.jobs().dispatch("count", Data::Null).unwrap();
        let worker = context(file.path(), ctx.orm.clone()).unwrap();
        assert!(worker.jobs().get(&id).is_err());
        queue::process(
            &worker,
            &state,
            |ctx, job| {
                ctx.cache().put("result", json!(job.user_id), 30)?;
                Ok(json!(job.user_id))
            },
            &Schedule::default(),
        )
        .unwrap();
        assert_eq!(ctx.cache().get("result").unwrap(), Some(json!(owner)));
        assert_eq!(ctx.jobs().get(&id).unwrap().output, json!(owner));
        let stored: i64 = ctx
            .db
            .query_row(
                "SELECT (SELECT COUNT(*) FROM zidren_jobs) + (SELECT COUNT(*) FROM zidren_cache)",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(stored, 0);
        let pending = ctx.jobs().dispatch("count", Data::Null).unwrap();
        ctx.db
            .execute(
                "UPDATE zidren_users SET email='replacement@example.org' WHERE id=?1",
                [owner],
            )
            .unwrap();
        queue::process(
            &worker,
            &state,
            |_, _| Ok(json!("unexpected")),
            &Schedule::default(),
        )
        .unwrap();
        assert_eq!(ctx.jobs().get(&pending).unwrap().status, "cancelled");
        ctx.user.as_mut().unwrap().email = "replacement@example.org".into();
        assert!(ctx.jobs().get(&id).is_err());
        ctx.db.execute("DELETE FROM zidren_sessions", []).unwrap();
        assert!(ctx.jobs().get(&id).is_err());
        assert!(ctx.jobs().dispatch("count", Data::Null).is_err());
    }

    #[tokio::test]
    async fn concurrent_workers_and_stale_acknowledgements() {
        let (file, ctx) = setup();
        let id = ctx.jobs().dispatch("analyze", json!({"n":1})).unwrap();
        let barrier = Arc::new(std::sync::Barrier::new(4));
        let workers = (0..4)
            .map(|_| {
                let other = context(file.path(), ctx.orm.clone()).unwrap();
                let start = barrier.clone();
                std::thread::spawn(move || {
                    start.wait();
                    claim(&other).unwrap()
                })
            })
            .collect::<Vec<_>>();
        let mut claimed = workers
            .into_iter()
            .filter_map(|w| w.join().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(claimed.len(), 1);
        let first = claimed.pop().unwrap();
        assert_eq!(first.job.id, id);
        assert!(first.job.user_id.is_none());
        assert!(ctx.jobs().get(&id).is_err());
        assert!(claim(&ctx).unwrap().is_none());
        expire(&ctx);
        let replacement = claim(&ctx).unwrap().unwrap();
        assert_eq!(replacement.job.attempt, 2);
        finish(&ctx, &first, Ok(json!("stale"))).unwrap();
        finish(&ctx, &replacement, Ok(json!("fresh"))).unwrap();
        finish(&ctx, &first, Err(Error::Forbidden)).unwrap();
        let (state, input, result): (String, String, String) = ctx
            .db
            .query_row(
                "SELECT status,payload,result_json FROM zidren_jobs",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(state, "completed");
        assert_eq!(input, "null");
        assert_eq!(result, json!("fresh").to_string());
    }

    #[tokio::test]
    async fn scheduled_jobs_retry_and_stop_at_the_limit() {
        let (_file, mut ctx) = setup();
        ctx.register("jobs@example.org", "jobs test password")
            .unwrap();
        let id = ctx
            .jobs()
            .delay(60)
            .attempts(2)
            .dispatch("count", json!({}))
            .unwrap();
        assert!(claim(&ctx).unwrap().is_none());
        expire(&ctx);
        let first = claim(&ctx).unwrap().unwrap();
        assert!(ctx.jobs().cancel(&id).is_err());
        let before: i64 = ctx
            .db
            .query_row("SELECT unixepoch()", [], |r| r.get(0))
            .unwrap();
        finish(&ctx, &first, Err(Error::Forbidden)).unwrap();
        assert_eq!(ctx.jobs().get(&id).unwrap().status, "queued");
        // A slow disk commit may outlast the first two-second retry interval.
        let retry_at: i64 = ctx
            .db
            .query_row("SELECT run_at FROM zidren_jobs", [], |r| r.get(0))
            .unwrap();
        assert!(retry_at >= before + 2);
        expire(&ctx);
        let second = claim(&ctx).unwrap().unwrap();
        assert_eq!(second.job.attempt, 2);
        expire(&ctx);
        assert!(claim(&ctx).unwrap().is_none());
        assert_eq!(ctx.jobs().get(&id).unwrap().status, "failed");
        ctx.jobs().retry(&id).unwrap();
        assert!(ctx.jobs().retry(&id).is_err());
        assert_eq!(ctx.jobs().get(&id).unwrap().attempts, 0);
        ctx.jobs().cancel(&id).unwrap();
        assert!(claim(&ctx).unwrap().is_none());
        assert_eq!(ctx.jobs().recent().unwrap()[0].status, "cancelled");
    }

    #[tokio::test]
    async fn limits_and_sessions_are_checked_before_dispatch() {
        let (_file, mut ctx) = setup();
        assert!(ctx.jobs().attempts(0).dispatch("x", Data::Null).is_err());
        assert!(ctx.jobs().attempts(11).dispatch("x", Data::Null).is_err());
        assert!(ctx.jobs().delay(-1).dispatch("x", Data::Null).is_err());
        assert!(ctx.jobs().dispatch("", Data::Null).is_err());
        assert!(
            ctx.jobs()
                .dispatch("x", json!("a".repeat(MAX_JSON)))
                .is_err()
        );
        ctx.guest().unwrap();
        assert!(ctx.jobs().dispatch("x", Data::Null).is_err());
        ctx.logout().unwrap();
        ctx.register("queue@example.org", "another test password")
            .unwrap();
        let id = ctx.jobs().attempts(1).dispatch("x", Data::Null).unwrap();
        process(&ctx, |_, _| Ok(json!("x".repeat(MAX_JSON)))).unwrap();
        let job = ctx.jobs().get(&id).unwrap();
        assert_eq!(job.status, "failed");
        assert!(job.output.is_null());
        ctx.db.execute("DELETE FROM zidren_sessions", []).unwrap();
        assert!(ctx.jobs().get(&id).is_err());
        assert!(ctx.jobs().retry(&id).is_err());
        assert!(ctx.jobs().dispatch("x", Data::Null).is_err());
    }
}
