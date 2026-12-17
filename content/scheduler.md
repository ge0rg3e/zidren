# Task scheduling

Use `app/schedule.rs` to queue recurring [background jobs](/docs/jobs.md) in Rust. Workers keep the next due time in [memory, Redis or SQL](/docs/cache.md#choose-a-driver) and check it between jobs. No external scheduler is required.

## Try the demo

Run the [scheduler example](https://github.com/zidren-lab/zidren/tree/main/examples/scheduler) from the framework checkout.

```sh
cd examples/scheduler
zidren schedule list
zidren dev
```

This demo runs in RAM. Restarting resets its counts. Open [the dashboard](http://127.0.0.1:3019/). Watch the heartbeat count increase every ten seconds. Close the tab, wait a few seconds and reopen it. The worker keeps running while the server is up. The example also schedules a daily report and a Monday report.

## Create a schedule

Start in an existing Zidren project. Skip the first command if you have a job handler.

```sh
zidren make jobs
zidren make schedule
zidren dev
```

The generators preserve existing files. The generated handler in `app/jobs.rs` handles `count_words`. Each entry in `app/schedule.rs` calls the handler by name and passes JSON input. This example uses the same handler for three schedules.

```rust
use zidren_actions::{Result, Schedule, json};

pub fn schedule(plan: &mut Schedule) -> Result<()> {
    plan.job("count_words", json!({"text": "Hello Zidren"}))
        .key("sample")
        .every(60)?;

    plan.job("count_words", json!({"text": "Daily example"}))
        .key("daily")
        .attempts(4)
        .daily_at("09:00")?;

    plan.job("count_words", json!({"text": "Monday example"}))
        .key("weekly")
        .weekly_at(1, "09:00")
}
```

Keep the registration function free of side effects. It also runs when the binary lists schedules or runs migrations. Restart the development server after editing Rust. For production, rebuild the executable and restart every worker with the same configuration.

## Timing rules

| Method | First due time |
| --- | --- |
| `.every(60)` | 60 seconds after the first scheduler check. Accepts 1 to 2592000 seconds |
| `.daily_at("09:00")` | The next 09:00 UTC |
| `.weekly_at(1, "09:00")` | The next Monday at 09:00 UTC. Use 1 for Monday through 7 for Sunday |

Calendar times use a 24-hour `HH:MM` clock in UTC throughout the year. Registration selects the next strictly future time. A busy worker can dispatch late. Further runs stay aligned with the original schedule.

The key defaults to the job name. Give each schedule a stable, unique key with `.key("daily")`. Use 1 to 80 ASCII letters, digits, dots, underscores or hyphens. The same rules apply to names. Duplicate keys, invalid times, invalid attempt limits and oversized payloads fail registration. The default is three attempts per job. Use `.attempts(1)` to disable retries.

## Run and inspect

Use `zidren schedule list` with any driver. In memory mode, the web server runs the schedule itself. Each replica has a separate timer. The other three commands require Redis or SQL.

| Command | Behavior |
| --- | --- |
| `zidren schedule list` | Validate definitions and print keys, job names, timing and attempt limits without opening the database or printing inputs |
| `zidren schedule run` | Register new schedules, enqueue due jobs and exit. The first call can report zero |
| `zidren worker --once` | Check schedules and process at most one due job from the queue |
| `zidren worker` | Check schedules and process jobs continuously |

In development, `zidren dev` starts the worker automatically. For Redis or SQL, set `ZIDREN_WORKER=0` to run a separate development worker. In production, these shared drivers require a separate worker. The following example uses SQL. Skip the migration for Redis apps without a database.

```sh
zidren build
./dist/zidren-app migrate
./dist/zidren-app schedule list
./dist/zidren-app worker
```

On Windows use `zidren-app.exe`. To enqueue due work from an external timer use `./dist/zidren-app schedule run`. Keep a worker running to process the queue. All processes must share the [same storage settings](/docs/jobs.md#production).

## Restarts and overlap

- Memory restarts from the next future occurrence after startup. For shared scheduling across replicas, configure Redis or SQL.
- Redis and SQL workers save the job and advance its next due time in one transaction. Multiple workers can check the same schedule concurrently when they share the store and definitions.
- When schedule state survives downtime, the worker enqueues at most one job per overdue key. When the previous job is still queued, running or waiting for retry, it skips the missed occurrences.
- If the queue survives a crash, another worker can retry the same job after a five-minute lease expires. Use the job ID to make external effects idempotent.
- Changing the interval or calendar time recalculates the next occurrence. Changing input or attempts applies to future jobs. Existing jobs keep their original values.
- Removing a definition stops future dispatches once all workers use the new build. Its next due time stays in the selected store until the state is cleared. Reusing the same key and timing resumes that schedule. Choose a new key for an independent schedule.

## Read schedule status

```rust
let state = ctx.jobs().schedule_status("daily")?;
if let Some(row) = state {
    println!("Next UTC timestamp {} / queued {}", row.next_at, row.dispatches);
}
```

The result is `None` before the first check. `ScheduleStatus` includes the current time from the selected store `now`, the next due time `next_at`, the number of jobs queued `dispatches`, the previous job's creation time `last_at` and its `last_status`. Times are Unix seconds. The two optional fields are empty before the first run and after the last job record expires.

Scheduled jobs run without a user session. They stay out of per-account job history. Schedule metadata is application-wide. Authorize access in your Rust handler and choose keys on the server before sharing any fields with a browser. The demo exposes only three public example schedules and uses [polling](/docs/requests.md#poll-for-updates) to update their status.
