# Background jobs

Use `ctx.jobs()` to queue work that can finish after a response. An application worker runs your Rust handler and saves its result. Choose [memory, Redis or SQL](cache.md#choose-a-driver) in `zidren.toml`. A project with only `HttpContext` handlers can run jobs entirely in RAM.

For recurring tasks, [define a schedule](scheduler.md) using intervals or UTC calendar times.

## Try the demo

From the framework checkout, run the [text analyzer](https://github.com/zidren-lab/zidren/tree/main/examples/jobs).

```sh
cd examples/jobs
zidren dev
```

Open [localhost:3018](http://127.0.0.1:3018/) and create an account. Enter a paragraph, select **Simulate a failed first attempt** and click **Queue analysis**. The report should complete on attempt two. Type a new draft while it runs. The job list updates in place. Choose **In 30 seconds** to try cancelling a queued report.

## Create a handler

Run this command once from an existing Zidren project.

```sh
zidren make jobs
```

It creates `app/jobs.rs` with a `count_words` handler. Add more job names in the same match. Restart development after changing Rust code.

```rust
use zidren_actions::{Data, HttpContext, Job, Result, invalid, json};

pub fn handle(_ctx: &HttpContext, job: &Job) -> Result<Data> {
    match job.name.as_str() {
        "count_words" => {
            let text = job.payload["text"].as_str()
                .ok_or_else(|| invalid("Missing text."))?;
            Ok(json!({"words": text.split_whitespace().count()}))
        }
        _ => Err(invalid("Unknown job.")),
    }
}
```

Workers receive a fresh context without a browser session. Use `ctx.cache()` for expiring values. Database builds also provide `ctx.orm` for application data. The job carries `id`, `name`, `user_id`, `payload`, `attempt` and `max_attempts`. Recheck the submitting user's access to protected records before processing them.

## Dispatch a job

Add this form to an authenticated page and the Rust code to its adjacent `server.rs`. Choose the job name and settings on the server. Validate inputs and apply request limits before dispatching.

**Client**

```zidren
{#if auth.signed_in}
  <form action={actions.analyze}>
    <label>Text <textarea name="text" required></textarea></label>
    <button>Count words</button>
  </form>
  <p>{form.success}</p>
  <p role="alert">{form.error}</p>
{/if}
```

**Server**

```rust
use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    ctx.require_user()?;
    if name != "analyze" {
        return Err(Error::Forbidden);
    }
    let text = form.get("text")?.unwrap_or_default().trim();
    if text.is_empty() || text.len() > 2000 {
        return Err(invalid("Enter up to 2000 bytes of text."));
    }
    let id = ctx.jobs().dispatch("count_words", json!({"text": text}))?;
    ctx.success(format!("Queued {id}"));
    Ok(())
}
```

Each call creates a new job. The returned ID confirms that Zidren has queued the work. Use the job status to check for completion.

## Delay and retry

```rust
let id = ctx.jobs()
    .delay(30)
    .attempts(4)
    .dispatch("count_words", json!({"text": text}))?;
```

- `delay(seconds)` sets the earliest start time, from 0 to 2592000 seconds (30 days). The default is immediate.
- `attempts(total)` includes the first run. The default is 3 and the allowed range is 1 to 10.
- Returning an error queues another attempt after 2 seconds, then 4, then 8 and so on. The last unsuccessful attempt marks the job as failed.
- Names accept 1 to 80 ASCII letters, digits, dots, underscores or hyphens. JSON input and output each have a 16 KiB limit. Oversized input fails at dispatch. Invalid or oversized output counts as a failed attempt.

## Read and control jobs

HTTP-only apps scope job history to a browser cookie that expires in one hour. The worker receives `user_id: None`. Keep sensitive work behind authentication.

In database builds, a caller can only see or change jobs owned by their account, including when using RAM or Redis for jobs. Guest identities are rejected. Calls to `dispatch` with no signed-in identity create unowned jobs for server workflows. Guard user-facing actions with `ctx.require_user()?` to prevent anonymous submissions.

| Rust call | Behavior |
| --- | --- |
| `ctx.jobs().recent()?` | Return the 25 most recent jobs for the current browser or account |
| `ctx.jobs().get(id)?` | Read a single job, including its JSON output |
| `ctx.jobs().cancel(id)?` | Cancel a queued job, including one waiting for a retry |
| `ctx.jobs().retry(id)?` | Requeue a failed job with the same ID and reset its attempt count |

Each `JobStatus` contains `id`, `name`, `status`, `attempts`, `max_attempts`, `created` in Unix seconds and `output`. The status is `queued`, `running`, `completed`, `failed` or `cancelled`. Input payloads and handler errors stay out of status responses. Return only output safe for the owner to read.

## Live status

Put this component inside the signed-in branch of a hybrid or client page. Add the GET handler to `app/routes/api/jobs/api.rs`. The browser polls once per second while visible, skips overlapping requests and stops when the page unmounts.

**Client**

```zidren
<script>
  let jobs = resource("/api/jobs", { poll: 1000 })
</script>

{#await jobs}
  <p>Loading jobs...</p>
{:then rows}
  {#each rows as job (job.id)}
    <p>{job.name} / {job.status}</p>
  {:else}
    <p>No jobs yet.</p>
  {/each}
{:catch problem}
  <p role="alert">{problem.message}</p>
{/await}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    Ok(json!(ctx.jobs().recent()?))
}
```

## Run workers

When `app/jobs.rs` exists, `zidren dev` starts a worker automatically. With memory, the worker stays inside the web server in both development and production. Stopping the process discards its queue.

With Redis or SQL, set `ZIDREN_WORKER=0` to run a separate development worker. These commands require shared storage.

- `zidren worker` compiles the project and processes jobs continuously.
- `zidren worker --once` handles at most one due job and exits, including when nothing is due. A recorded failure or scheduled retry counts as a processed attempt. Inspect job status for its result.

## Production

Run `zidren build`. Apply migrations only if the application uses SQL. Start the web server. For a memory queue, this also starts the worker. For a Redis or SQL queue, supervise a separate worker alongside the web server.

Here is the complete sequence for the SQL demo. Run the server and worker in separate terminals.

```sh
zidren build
./dist/zidren-app migrate
```

```sh
./dist/zidren-app
```

```sh
./dist/zidren-app worker
```

Use `zidren-app.exe` on Windows. The standalone worker also accepts `--once`. Every process must use the same [driver settings](cache.md#choose-a-driver). The database driver uses the SQLite database selected by `ZIDREN_DB`. With `ZIDREN_AUTH_STORAGE=orm`, the queue shares PostgreSQL, MySQL or MariaDB with the identity tables.

> **Delivery guarantees** A worker claims one job at a time for five minutes. A crash or a longer execution can cause a second worker to run the job again. The old attempt cannot overwrite the new claim. Design side effects to be idempotent using the job ID and split longer work into shorter steps.

Workers clean up finished records after seven days. [Memory and Redis queues](cache.md#worker-behavior-and-limits) can drop finished records earlier to stay within the 256-record limit. Completion and cancellation clear the input immediately. Failed jobs retain input for manual retries. Keep secrets, session tokens and large files out of the payload. Pass record IDs and look up current data in the handler.

### Shutdown behavior

The web server and standalone worker handle Ctrl+C and SIGTERM gracefully. A job that is already running is allowed to finish before the process exits. The worker also interrupts its idle polling delay when a signal arrives. With Redis or SQL, unclaimed jobs remain available for the next worker. Memory queues are in-process and are therefore lost when the process exits.
