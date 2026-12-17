# Deployment

## Build and run

Run `zidren deploy` inside the project to compile a release for the current machine and retain the previous executable in `dist/`. On Windows the new file is `dist/zidren-app.exe`. Stop any process locking the executable before replacement. Keep secrets and database files outside `public/`.

```sh
zidren check
zidren deploy
./dist/zidren-app migrate
./dist/zidren-app
```

Static projects and HTTP-only projects using memory or Redis do not need the database migration commands. Use the same storage settings for the web process and any standalone worker.

For a database app you can use `zidren deploy --migrate` to run migrations from the project directory before replacing the executable. Back up your database first. If compilation or migration fails, the current executable stays in place. Use `zidren deploy --rollback` to swap the current and previous executables. Check schema compatibility before rolling back. Rollback leaves the database unchanged. The separate `zidren build` command overwrites the current executable without saving a backup.

## Docker

`zidren deploy --docker` generates `dist/docker/` with a Dockerfile, a locked Cargo workspace, Rust source from `app/` and embedded application assets. Cargo resolves dependencies during export. The build context contains private source code. Review it before sharing and supply secrets at runtime. If your Rust code uses `include_str!` or `include_bytes!` with extra files, add them to the context before building.

Build from the generated directory even if an older Dockerfile exists at the project root. For a static app configured on port 3000 run

```sh
zidren deploy --docker
docker build -t my-app:v1 dist/docker
docker run --rm -p 127.0.0.1:3000:3000 my-app:v1
```

Alternatively, `zidren deploy --image my-app:v1` exports and builds the image using the local Docker daemon. The Linux builder compiles the app inside Docker even when you export from Windows. The runtime uses UID 10001 and works in `/data`. Mount writable persistent storage there for local SQLite and uploads. For a full-stack SQLite app behind a trusted HTTPS reverse proxy use the same volume for migrations and the server

```sh
docker run --rm -v my-data:/data my-app:v1 migrate
docker run --rm -v my-data:/data -e ZIDREN_HTTPS=1 -p 127.0.0.1:3000:3000 my-app:v1
```

Configure TLS at your proxy before setting `ZIDREN_HTTPS=1`. Adjust the container port to match `zidren.toml` or set `PORT` at runtime. `zidren deploy --docker --rollback` restores the previous build context. Rebuild or run the previous image tag separately. Publishing images, transferring releases and restarting services remain separate steps.

## Graceful shutdown

Zidren listens for Ctrl+C on Windows and for Ctrl+C or SIGTERM on Unix. The HTTP server stops accepting new connections, lets active requests finish and then closes the listener. This makes `docker stop`, systemd restarts and process supervisors safe for normal deployments.

Workers use the same signal handling. A job already being processed is allowed to finish before the worker exits. The wait between polls is interruptible, so an idle worker does not add an extra delay. Jobs that were not claimed remain queued in Redis or SQL and are available after the next worker starts. Memory queues are discarded when their process exits.

Account emails accepted before shutdown are drained before the process exits. New account emails are rejected once shutdown begins. SMTP messages sent by an application handler are synchronous and finish with their active request.

Do not use force-kill signals for routine deploys. If a supervisor has a hard timeout, set it longer than the longest expected request or job so the process can complete its work.

## Workers

For Redis or SQL queues, run `./dist/zidren-app worker` beside the web server. With memory state, the worker runs in the web process and all queued work is lost when that process exits. See [jobs](jobs.md) and [cache](cache.md) for driver configuration and delivery guarantees.
