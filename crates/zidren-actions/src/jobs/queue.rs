//! Bounded application queues for memory and Redis. Ownership is checked by the request context.
use super::*;
use crate::{State, transient::random_token};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
#[cfg(not(feature = "database"))]
use std::sync::Arc;
#[cfg(not(feature = "database"))]
use std::time::Duration;

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Queue {
    records: VecDeque<Record>,
    schedules: BTreeMap<String, Cursor>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
enum Owner {
    Account(i64, String),
    Browser(String),
}

#[derive(Serialize, Deserialize)]
struct Record {
    info: JobStatus,
    owner: Option<Owner>,
    input: Data,
    due: i64,
    claim: Option<String>,
    finished: Option<i64>,
}

impl Record {
    fn cancel(&mut self, now: i64) {
        self.info.status = "cancelled".into();
        self.input = Data::Null;
        self.claim = None;
        self.finished = Some(now);
    }
}

#[derive(Serialize, Deserialize)]
struct Cursor {
    period: i64,
    phase: i64,
    next: i64,
    last: Option<String>,
    dispatches: i64,
}

impl Queue {
    fn insert(
        &mut self,
        now: i64,
        owner: Option<Owner>,
        name: &str,
        input: Data,
        delay: i64,
        attempts: i64,
    ) -> Result<String> {
        self.records
            .retain(|r| r.finished.is_none_or(|t| t + 604800 > now));
        if self.records.len() >= 256 {
            let index = self
                .records
                .iter()
                .rposition(|r| r.finished.is_some())
                .ok_or(Error::RateLimited)?;
            self.records.remove(index);
        }
        let id = random_token();
        self.records.push_front(Record {
            info: JobStatus {
                id: id.clone(),
                name: name.into(),
                attempts: 0,
                max_attempts: attempts,
                status: "queued".into(),
                output: Data::Null,
                created: now,
            },
            input,
            owner,
            due: now + delay,
            claim: None,
            finished: None,
        });
        Ok(id)
    }

    fn tick(&mut self, plan: &Schedule, now: i64) -> Result<usize> {
        let mut count = 0;
        // Keep old cursors across rolling deployments to avoid resetting their timing.
        for e in &plan.entries {
            let cursor = self
                .schedules
                .entry(e.key.clone())
                .or_insert_with(|| Cursor {
                    period: e.period,
                    phase: e.phase,
                    next: e.first_after(now),
                    last: None,
                    dispatches: 0,
                });
            if (cursor.period, cursor.phase) != (e.period, e.phase) {
                cursor.period = e.period;
                cursor.phase = e.phase;
                cursor.next = e.first_after(now);
            }
            if cursor.next > now {
                continue;
            }
            let next = now + e.period - (now - cursor.next).rem_euclid(e.period);
            if self
                .records
                .iter()
                .any(|r| Some(&r.info.id) == cursor.last.as_ref() && r.finished.is_none())
            {
                cursor.next = next;
                continue;
            }
            let input = serde_json::from_str(&e.input).map_err(|_| Error::BadJson)?;
            let id = match self.insert(now, None, &e.name, input, 0, e.attempts) {
                Ok(id) => id,
                Err(Error::RateLimited) => break,
                Err(err) => return Err(err),
            };
            let cursor = self.schedules.get_mut(&e.key).unwrap();
            cursor.next = next;
            cursor.last = Some(id);
            cursor.dispatches += 1;
            count += 1;
        }
        Ok(count)
    }

    fn claim(&mut self, now: i64) -> Option<(Job, String, Option<Owner>)> {
        self.records
            .retain(|r| r.finished.is_none_or(|t| t + 604800 > now));
        for r in &mut self.records {
            if r.claim.is_some() && r.due <= now && r.info.attempts >= r.info.max_attempts {
                r.info.status = "failed".into();
                r.claim = None;
                r.finished = Some(now);
            }
        }
        let r = self
            .records
            .iter_mut()
            .rev()
            .filter(|r| r.finished.is_none() && r.due <= now)
            .min_by_key(|r| r.due)?;
        let token = random_token();
        r.claim = Some(token.clone());
        r.info.status = "running".into();
        r.info.attempts += 1;
        r.due = now + LEASE_SECONDS;
        Some((
            Job {
                id: r.info.id.clone(),
                name: r.info.name.clone(),
                user_id: match &r.owner {
                    Some(Owner::Account(id, _)) => Some(*id),
                    _ => None,
                },
                payload: r.input.clone(),
                attempt: r.info.attempts,
                max_attempts: r.info.max_attempts,
            },
            token,
            r.owner.clone(),
        ))
    }

    fn finish(&mut self, id: &str, token: &str, output: Option<&Data>, now: i64) {
        let Some(r) = self
            .records
            .iter_mut()
            .find(|r| r.info.id == id && r.claim.as_deref() == Some(token))
        else {
            return;
        };
        r.claim = None;
        if let Some(data) = output {
            r.info.status = "completed".into();
            r.info.output = data.clone();
            r.input = Data::Null;
            r.finished = Some(now);
        } else if r.info.attempts < r.info.max_attempts {
            r.info.status = "queued".into();
            r.due = now + (1_i64 << r.info.attempts);
        } else {
            r.info.status = "failed".into();
            r.finished = Some(now);
        }
    }
}

impl Jobs<'_> {
    fn queue_owner(&self) -> Result<Option<Owner>> {
        #[cfg(feature = "database")]
        {
            self.ctx
                .user
                .as_ref()
                .map(|user| {
                    self.owner()
                        .map(|id| Owner::Account(id, digest(&user.email)))
                })
                .transpose()
        }
        #[cfg(not(feature = "database"))]
        {
            Ok(self.ctx.owner().map(Owner::Browser))
        }
    }
    fn store(&self) -> Result<&State> {
        self.ctx
            .state()
            .ok_or_else(|| Error::Internal("Missing queue store.".into()))
    }
    pub fn dispatch(&self, name: &str, payload: Data) -> Result<String> {
        #[cfg(feature = "database")]
        if self.ctx.state().is_none() {
            return self.sql_dispatch(name, payload);
        }
        validate(name, &payload, self.attempts, self.delay)?;
        let owner = self.queue_owner()?;
        self.store()?.queue(|q, now| {
            q.insert(
                now,
                owner.clone(),
                name,
                payload.clone(),
                self.delay,
                self.attempts,
            )
        })
    }
    fn owned<T>(&self, id: &str, f: impl Fn(&mut Record, i64) -> Result<T>) -> Result<T> {
        let owner = self.queue_owner()?.ok_or(Error::Forbidden)?;
        self.store()?.queue(|q, now| {
            let record = q
                .records
                .iter_mut()
                .find(|r| r.info.id == id && r.owner.as_ref() == Some(&owner))
                .ok_or(Error::NotFound)?;
            f(record, now)
        })
    }
    pub fn get(&self, id: &str) -> Result<JobStatus> {
        #[cfg(feature = "database")]
        if self.ctx.state().is_none() {
            return self.sql_get(id);
        }
        self.owned(id, |r, _| Ok(r.info.clone()))
    }
    pub fn recent(&self) -> Result<Vec<JobStatus>> {
        #[cfg(feature = "database")]
        if self.ctx.state().is_none() {
            return self.sql_recent();
        }
        let owner = self.queue_owner()?.ok_or(Error::Forbidden)?;
        self.store()?.queue(|q, _| {
            Ok(q.records
                .iter()
                .filter(|r| r.owner.as_ref() == Some(&owner))
                .take(25)
                .map(|r| r.info.clone())
                .collect())
        })
    }
    pub fn cancel(&self, id: &str) -> Result<()> {
        #[cfg(feature = "database")]
        if self.ctx.state().is_none() {
            return self.sql_cancel(id);
        }
        self.owned(id, |r, now| {
            if r.info.status != "queued" {
                return Err(Error::NotFound);
            }
            r.cancel(now);
            Ok(())
        })
    }
    pub fn retry(&self, id: &str) -> Result<()> {
        #[cfg(feature = "database")]
        if self.ctx.state().is_none() {
            return self.sql_retry(id);
        }
        self.owned(id, |r, now| {
            if r.info.status != "failed" {
                return Err(Error::NotFound);
            }
            r.info.status = "queued".into();
            r.info.attempts = 0;
            r.finished = None;
            r.due = now;
            Ok(())
        })
    }
    pub fn schedule_status(&self, key: &str) -> Result<Option<ScheduleStatus>> {
        #[cfg(feature = "database")]
        if self.ctx.state().is_none() {
            return self.sql_schedule_status(key);
        }
        self.store()?.queue(|q, now| {
            let Some(cursor) = q.schedules.get(key) else {
                return Ok(None);
            };
            let last = q
                .records
                .iter()
                .find(|r| Some(&r.info.id) == cursor.last.as_ref());
            Ok(Some(ScheduleStatus {
                next_at: cursor.next,
                dispatches: cursor.dispatches,
                now,
                last_status: last.map(|r| r.info.status.clone()),
                last_at: last.map(|r| r.info.created),
            }))
        })
    }
}

impl Schedule {
    pub fn enqueue_due(&self, state: &State) -> Result<usize> {
        state.queue(|q, now| q.tick(self, now))
    }
}

pub(super) fn process(
    ctx: &Context,
    state: &State,
    handler: Handler,
    plan: &Schedule,
) -> Result<bool> {
    let claimed = state.queue(|q, now| {
        if !plan.is_empty() {
            q.tick(plan, now)?;
        }
        Ok(q.claim(now))
    })?;
    let Some((job, token, owner)) = claimed else {
        return Ok(false);
    };
    // A queue outside SQL has no foreign keys. A deleted account's numeric ID
    // may be reused, so validate the submitting identity again before delivery.
    let valid = match owner {
        #[cfg(feature = "database")]
        Some(Owner::Account(id, hash)) => {
            let email: Option<String> = ctx
                .identity()
                .query_row("SELECT email FROM zidren_users WHERE id=?1", [id], |r| {
                    r.get(0)
                })
                .optional()?;
            email.is_some_and(|email| digest(&email) == hash)
        }
        #[cfg(not(feature = "database"))]
        Some(Owner::Account(..)) => false,
        _ => true,
    };
    if !valid {
        state.queue(|q, now| {
            if let Some(record) = q
                .records
                .iter_mut()
                .find(|r| r.claim.as_ref() == Some(&token))
            {
                record.cancel(now);
            }
            Ok(())
        })?;
        return Ok(true);
    }
    let output = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(ctx, &job)))
        .ok()
        .and_then(Result::ok)
        .filter(|v| validate(&job.name, v, 1, 0).is_ok());
    if output.is_none() {
        eprintln!("Job {} attempt {} failed", job.id, job.attempt)
    }
    state.queue(|q, now| {
        q.finish(&job.id, &token, output.as_ref(), now);
        Ok(())
    })?;
    Ok(true)
}

#[cfg(not(feature = "database"))]
pub async fn run_worker(state: State, handler: Handler, plan: Schedule, once: bool) -> Result<()> {
    worker_loop(state, handler, plan, once, crate::mail::Mailer::Off).await
}

#[cfg(not(feature = "database"))]
pub async fn run_worker_with_mail(
    state: State,
    handler: Handler,
    plan: Schedule,
    once: bool,
    dev: bool,
) -> Result<()> {
    worker_loop(
        state,
        handler,
        plan,
        once,
        crate::mail::Mailer::worker(dev)?,
    )
    .await
}

#[cfg(not(feature = "database"))]
async fn worker_loop(
    state: State,
    handler: Handler,
    plan: Schedule,
    once: bool,
    mailer: crate::mail::Mailer,
) -> Result<()> {
    let plan = Arc::new(plan);
    let mut stopping = Box::pin(zidren_server::shutdown_signal());
    loop {
        let store = state.clone();
        let schedule = plan.clone();
        let worker_mailer = mailer.clone();
        let mut task = tokio::task::spawn_blocking(move || {
            let mut ctx = Context::worker(store.clone());
            ctx.mailer = worker_mailer;
            process(&ctx, &store, handler, &schedule)
        });
        let worked = tokio::select! {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[test]
    fn bounded_lease_retries_and_schedule() {
        let mut plan = Schedule::default();
        plan.job("tick", json!({})).every(5).unwrap();
        let mut q = Queue::default();
        assert_eq!(q.tick(&plan, 100).unwrap(), 0);
        assert_eq!(q.tick(&plan, 120).unwrap(), 1);
        let (first, a, _) = q.claim(121).unwrap();
        assert_eq!(q.tick(&plan, 130).unwrap(), 0);
        assert!(q.claim(130).is_none());
        let (second, b, _) = q.claim(421).unwrap();
        assert_eq!(first.id, second.id);
        q.finish(&first.id, &a, Some(&json!("stale")), 422);
        q.finish(&first.id, &b, None, 423);
        assert!(q.claim(426).is_none());
        let (last, c, _) = q.claim(427).unwrap();
        assert_eq!(last.attempt, 3);
        q.finish(&last.id, &c, Some(&json!("fresh")), 428);
        assert_eq!(q.records[0].info.output, "fresh");
        assert_eq!(q.tick(&plan, 430).unwrap(), 1);
        for _ in 0..255 {
            q.insert(431, None, "sample", Data::Null, 0, 1).unwrap();
        }
        assert!(matches!(
            q.insert(431, None, "sample", Data::Null, 0, 1),
            Err(Error::RateLimited)
        ));
    }

    #[cfg(not(feature = "database"))]
    #[test]
    fn one_worker_claims_each_job() {
        check_contention(State::memory());
    }

    #[cfg(all(feature = "redis", not(feature = "database")))]
    #[test]
    #[ignore = "requires a disposable Redis and a fresh test_ prefix"]
    fn redis_contention() {
        let prefix = std::env::var("ZIDREN_REDIS_PREFIX").unwrap();
        assert!(prefix.starts_with("test_") && prefix.len() >= 20);
        check_contention(State::redis().unwrap());
    }

    #[cfg(not(feature = "database"))]
    fn check_contention(state: State) {
        let barrier = Arc::new(std::sync::Barrier::new(4));
        state
            .queue(|q, now| q.insert(now, None, "sample", Data::Null, 0, 1))
            .unwrap();
        let threads = (0..4)
            .map(|_| {
                let state = state.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    process(
                        &Context::worker(state.clone()),
                        &state,
                        |_, _| Ok(json!("ok")),
                        &Schedule::default(),
                    )
                    .unwrap()
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            threads
                .into_iter()
                .map(|t| t.join().unwrap() as usize)
                .sum::<usize>(),
            1
        );
    }
}
