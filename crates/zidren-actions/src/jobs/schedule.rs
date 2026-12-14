//! Recurring, server-owned jobs. Only compiled schedules can create new runs.
#[cfg(feature = "database")]
use super::{Context, Error, Jobs, Orm, context, enqueue};
use super::{Data, Result, invalid, validate};
#[cfg(feature = "database")]
use rusqlite::{OptionalExtension, params};
#[cfg(feature = "database")]
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

const DAY: i64 = 86400;

#[derive(Clone, Default)]
pub struct Schedule {
    pub(super) entries: Vec<Entry>,
}

#[derive(Clone)]
pub(super) struct Entry {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) input: String,
    pub(super) attempts: i64,
    pub(super) period: i64,
    pub(super) phase: i64,
    description: String,
}

#[must_use = "finish the schedule with every, daily_at or weekly_at"]
pub struct Recurring<'a> {
    plan: &'a mut Schedule,
    key: String,
    name: String,
    payload: Data,
    attempts: i64,
}

fn time_of_day(time: &str) -> Result<i64> {
    let bad = || invalid("Use HH:MM in UTC.");
    let [a, b, b':', c, d] = *time.as_bytes() else {
        return Err(bad());
    };
    if ![a, b, c, d].iter().all(u8::is_ascii_digit) {
        return Err(bad());
    }
    let hour = (a - b'0') * 10 + (b - b'0');
    let minute = (c - b'0') * 10 + (d - b'0');
    if hour > 23 || minute > 59 {
        return Err(bad());
    }
    Ok(i64::from(hour) * 3600 + i64::from(minute) * 60)
}

impl Recurring<'_> {
    /// Distinguish multiple schedules for the same handler. Defaults to its job name.
    pub fn key(mut self, key: &str) -> Self {
        self.key = key.to_owned();
        self
    }

    pub fn attempts(mut self, total: i64) -> Self {
        self.attempts = total;
        self
    }

    /// The first occurrence is one interval after registration.
    pub fn every(self, seconds: i64) -> Result<()> {
        if !(1..=30 * DAY).contains(&seconds) {
            return Err(invalid("Choose an interval of 1 second to 30 days."));
        }
        self.add(seconds, -1, format!("every {seconds}s"))
    }

    pub fn daily_at(self, time: &str) -> Result<()> {
        self.add(DAY, time_of_day(time)?, format!("daily {time} UTC"))
    }

    /// ISO weekday, Monday = 1 through Sunday = 7.
    pub fn weekly_at(self, weekday: u8, time: &str) -> Result<()> {
        if !(1..=7).contains(&weekday) {
            return Err(invalid("Use a weekday from 1 (Monday) to 7 (Sunday)."));
        }
        // The Unix epoch began on a Thursday.
        let phase = (i64::from(weekday) - 4).rem_euclid(7) * DAY + time_of_day(time)?;
        self.add(7 * DAY, phase, format!("weekday {weekday} at {time} UTC"))
    }

    fn add(self, period: i64, phase: i64, description: String) -> Result<()> {
        let input = validate(&self.name, &self.payload, self.attempts, 0)?;
        if !super::valid_name(&self.key) {
            return Err(invalid("Invalid schedule key."));
        }
        if self.plan.entries.iter().any(|e| e.key == self.key) {
            return Err(invalid(format!("Duplicate schedule key '{}'.", self.key)));
        }
        self.plan.entries.push(Entry {
            key: self.key,
            name: self.name,
            input,
            attempts: self.attempts,
            period,
            phase,
            description,
        });
        Ok(())
    }
}

impl Entry {
    pub(super) fn first_after(&self, now: i64) -> i64 {
        if self.phase < 0 {
            now + self.period
        } else {
            now + self.period - (now - self.phase).rem_euclid(self.period)
        }
    }
}

impl Schedule {
    pub fn job(&mut self, name: &str, payload: Data) -> Recurring<'_> {
        Recurring {
            plan: self,
            key: name.to_owned(),
            name: name.to_owned(),
            payload,
            attempts: 3,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Include only configuration safe for the local CLI. Never print job inputs.
    pub fn list(&self) -> String {
        self.entries
            .iter()
            .map(|e| {
                format!(
                    "{}  {}  {}  attempts={}\n",
                    e.key, e.name, e.description, e.attempts
                )
            })
            .collect()
    }

    #[cfg(feature = "database")]
    pub async fn run(self, path: PathBuf, orm: Orm) -> Result<usize> {
        tokio::task::spawn_blocking(move || {
            if let Some(state) = &orm.1 {
                return self.enqueue_due(state);
            }
            let ctx = context(&path, orm)?;
            self.tick(&ctx).map(|(_, count)| count)
        })
        .await
        .map_err(|_| Error::Internal("Scheduler stopped.".into()))?
    }

    #[cfg(feature = "database")]
    // Acquire the identity write lock before reading any cursor. The insert and
    // cursor update commit together, including on remote identity databases.
    pub(crate) fn tick(&self, ctx: &Context) -> Result<(Instant, usize)> {
        let tx = ctx.identity().transaction()?;
        let start = Instant::now();
        let now: i64 = tx.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
        let mut wake = now + 60;
        let mut count = 0;
        for entry in &self.entries {
            let row = tx
                .query_row(
                    "SELECT s.period_secs,s.phase_secs,s.next_at,j.status
                 FROM zidren_schedules s LEFT JOIN zidren_jobs j ON j.job_id=s.last_job
                 WHERE s.schedule_key=?1",
                    [&entry.key],
                    |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, i64>(1)?,
                            r.get::<_, i64>(2)?,
                            r.get::<_, Option<String>>(3)?,
                        ))
                    },
                )
                .optional()?;
            let first = entry.first_after(now);
            let next = match row {
                None => {
                    tx.execute(
                        "INSERT INTO zidren_schedules(schedule_key,period_secs,phase_secs,next_at,dispatches)
                         VALUES(?1,?2,?3,?4,0)",
                        params![entry.key,entry.period,entry.phase,first],
                    )?;
                    first
                }
                Some((period, phase, _, _)) if (period, phase) != (entry.period, entry.phase) => {
                    tx.execute(
                        "UPDATE zidren_schedules SET period_secs=?2,phase_secs=?3,next_at=?4 WHERE schedule_key=?1",
                        params![entry.key,entry.period,entry.phase,first],
                    )?;
                    first
                }
                Some((_, _, due, _)) if due > now => due,
                Some((_, _, due, status)) => {
                    // Advance on the original timeline. Missed intervals collapse into
                    // one occurrence, or none if the previous job is still active.
                    let next = now + entry.period - (now - due).rem_euclid(entry.period);
                    if matches!(status.as_deref(), Some("queued" | "running")) {
                        tx.execute(
                            "UPDATE zidren_schedules SET next_at=?2 WHERE schedule_key=?1",
                            (&entry.key, next),
                        )?;
                    } else {
                        let id = enqueue(*tx, None, &entry.name, &entry.input, entry.attempts, 0)?;
                        tx.execute(
                            "UPDATE zidren_schedules SET next_at=?2,last_job=?3,dispatches=dispatches+1 WHERE schedule_key=?1",
                            (&entry.key,next,&id),
                        )?;
                        count += 1;
                    }
                    next
                }
            };
            wake = wake.min(next);
        }
        tx.commit()?;
        Ok((start + Duration::from_secs((wake - now) as u64), count))
    }
}

/// Operational metadata only. Never includes a payload, result or job ID.
#[derive(serde::Serialize, Debug)]
pub struct ScheduleStatus {
    pub next_at: i64,
    pub dispatches: i64,
    pub last_status: Option<String>,
    pub last_at: Option<i64>,
    pub now: i64,
}

#[cfg(feature = "database")]
impl Jobs<'_> {
    /// Read a server-selected schedule. Authorize the caller before exposing metadata.
    pub(super) fn sql_schedule_status(&self, key: &str) -> Result<Option<ScheduleStatus>> {
        Ok(self
            .ctx
            .identity()
            .query_row(
                "SELECT s.next_at,s.dispatches,j.status,j.created,unixepoch()
             FROM zidren_schedules s LEFT JOIN zidren_jobs j ON j.job_id=s.last_job
             WHERE s.schedule_key=?1",
                [key],
                |r| {
                    Ok(ScheduleStatus {
                        next_at: r.get(0)?,
                        dispatches: r.get(1)?,
                        last_status: r.get(2)?,
                        last_at: r.get(3)?,
                        now: r.get(4)?,
                    })
                },
            )
            .optional()?)
    }
}

#[cfg(feature = "database")]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        jobs::{claim, finish, tests::setup},
        json,
    };
    use std::sync::{Arc, Barrier};

    #[test]
    fn calendar_boundaries_and_validation() {
        let mut plan = Schedule::default();
        for bad in [
            "12:60", "24:00", "7:00", "07:0x", "-1:00", "07+00", "01:00Z",
        ] {
            assert!(plan.job("sync", Data::Null).daily_at(bad).is_err());
        }
        for bad in [0, 8] {
            assert!(
                plan.job("sync", Data::Null)
                    .weekly_at(bad, "10:00")
                    .is_err()
            );
        }
        for bad in [0, -1, 30 * DAY + 1] {
            assert!(plan.job("sync", Data::Null).every(bad).is_err());
        }
        assert!(
            plan.job("sync", Data::Null)
                .key("bad key")
                .every(1)
                .is_err()
        );
        assert!(plan.job("sync", Data::Null).attempts(11).every(1).is_err());
        assert!(plan.job("sync", json!("a".repeat(16384))).every(1).is_err());
        assert!(plan.is_empty());
        plan.job("sync", json!("private"))
            .daily_at("23:59")
            .unwrap();
        assert!(plan.job("sync", Data::Null).every(1).is_err());
        plan.job("sync", Data::Null)
            .key("monday")
            .weekly_at(1, "00:00")
            .unwrap();
        plan.job("sync", Data::Null)
            .key("sunday")
            .weekly_at(7, "06:30")
            .unwrap();
        assert!(!plan.list().contains("private"));
        assert_eq!(plan.entries[0].first_after(DAY - 61), DAY - 60);
        assert_eq!(plan.entries[0].first_after(DAY - 60), 2 * DAY - 60);
        assert_eq!(plan.entries[1].first_after(0), 4 * DAY);
        assert_eq!(plan.entries[1].first_after(4 * DAY), 11 * DAY);
        assert_eq!(plan.entries[2].first_after(0), 3 * DAY + 6 * 3600 + 1800);
    }

    fn overdue(ctx: &Context) {
        ctx.db
            .execute("UPDATE zidren_schedules SET next_at=unixepoch()-7201", [])
            .unwrap();
    }

    #[tokio::test]
    async fn concurrent_ticks_collapse_missed_runs_and_skip_active_jobs() {
        let (file, ctx) = setup();
        let mut plan = Schedule::default();
        plan.job("sync", json!({"n":1}))
            .attempts(2)
            .every(600)
            .unwrap();
        assert!(ctx.jobs().schedule_status("sync").unwrap().is_none());
        assert_eq!(plan.tick(&ctx).unwrap().1, 0);
        let first = ctx.jobs().schedule_status("sync").unwrap().unwrap();
        assert_eq!(first.dispatches, 0);
        assert!(first.last_status.is_none());
        assert!(first.next_at > first.now);
        overdue(&ctx);
        let start = Arc::new(Barrier::new(4));
        let threads = (0..4)
            .map(|_| {
                let other = context(file.path(), ctx.orm.clone()).unwrap();
                let start = start.clone();
                let plan = plan.clone();
                std::thread::spawn(move || {
                    start.wait();
                    plan.tick(&other).unwrap().1
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            threads
                .into_iter()
                .map(|t| t.join().unwrap())
                .sum::<usize>(),
            1
        );
        let status = ctx.jobs().schedule_status("sync").unwrap().unwrap();
        assert_eq!(status.dispatches, 1);
        assert_eq!(status.last_status.as_deref(), Some("queued"));
        assert!(status.next_at > status.now && status.next_at <= status.now + 600);
        overdue(&ctx);
        assert_eq!(plan.tick(&ctx).unwrap().1, 0);
        let active = claim(&ctx).unwrap().unwrap();
        assert_eq!(active.job.max_attempts, 2);
        assert!(active.job.user_id.is_none());
        assert_eq!(active.job.payload, json!({"n":1}));
        overdue(&ctx);
        assert_eq!(plan.tick(&ctx).unwrap().1, 0);
        finish(&ctx, &active, Err(Error::Forbidden)).unwrap();
        overdue(&ctx);
        assert_eq!(plan.tick(&ctx).unwrap().1, 0);
        ctx.db
            .execute("UPDATE zidren_jobs SET run_at=0", [])
            .unwrap();
        let retry = claim(&ctx).unwrap().unwrap();
        finish(&ctx, &retry, Err(Error::Forbidden)).unwrap();
        overdue(&ctx);
        assert_eq!(plan.tick(&ctx).unwrap().1, 1);
        assert_eq!(
            ctx.jobs()
                .schedule_status("sync")
                .unwrap()
                .unwrap()
                .dispatches,
            2
        );
        assert_eq!(
            ctx.db
                .query_row("SELECT COUNT(*) FROM zidren_jobs", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
    }

    #[tokio::test]
    async fn cursor_and_job_commit_together_and_changed_rules_restart() {
        let (_file, ctx) = setup();
        let mut plan = Schedule::default();
        plan.job("sync", Data::Null).every(60).unwrap();
        plan.tick(&ctx).unwrap();
        overdue(&ctx);
        ctx.db.execute_batch("CREATE TRIGGER reject_update BEFORE UPDATE ON zidren_schedules BEGIN SELECT RAISE(ABORT,'rollback'); END;").unwrap();
        assert!(plan.tick(&ctx).is_err());
        ctx.db.execute_batch("DROP TRIGGER reject_update;").unwrap();
        assert!(claim(&ctx).unwrap().is_none());
        let mut changed = Schedule::default();
        changed.job("sync", Data::Null).every(3600).unwrap();
        assert_eq!(changed.tick(&ctx).unwrap().1, 0);
        let next = ctx.jobs().schedule_status("sync").unwrap().unwrap();
        assert!(next.next_at > next.now + 3500);
        overdue(&ctx);
        assert_eq!(Schedule::default().tick(&ctx).unwrap().1, 0);
        assert_eq!(changed.tick(&ctx).unwrap().1, 1);
    }
}
