# Deployment

## Build and run

Run `zidren build` inside the project and deploy the executable from `dist/`. On Windows the file is `dist/zidren-app.exe`. Run migrations before starting a new database and keep secrets and database files outside `public/`.

```sh
zidren check
zidren build
./dist/zidren-app migrate
./dist/zidren-app
```

Static projects and HTTP-only projects using memory or Redis do not need the database migration commands. Use the same storage settings for the web process and any standalone worker.

## Graceful shutdown

Zidren listens for Ctrl+C on Windows and for Ctrl+C or SIGTERM on Unix. The HTTP server stops accepting new connections, lets active requests finish and then closes the listener. This makes `docker stop`, systemd restarts and process supervisors safe for normal deployments.

Workers use the same signal handling. A job already being processed is allowed to finish before the worker exits. The wait between polls is interruptible, so an idle worker does not add an extra delay. Jobs that were not claimed remain queued in Redis or SQL and are available after the next worker starts. Memory queues are discarded when their process exits.

Account emails accepted before shutdown are drained before the process exits. New account emails are rejected once shutdown begins. SMTP messages sent by an application handler are synchronous and finish with their active request.

Do not use force-kill signals for routine deploys. If a supervisor has a hard timeout, set it longer than the longest expected request or job so the process can complete its work.

## Workers

For Redis or SQL queues, run `./dist/zidren-app worker` beside the web server. With memory state, the worker runs in the web process and all queued work is lost when that process exits. See [jobs](jobs.md) and [cache](cache.md) for driver configuration and delivery guarantees.
