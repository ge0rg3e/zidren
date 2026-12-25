# Docker

`zidren deploy --docker` generates `dist/docker/` with a Dockerfile, a locked Cargo workspace, Rust source from `app/` and embedded application assets. Cargo resolves dependencies during export. The build context contains private source code. Review it before sharing and supply secrets at runtime. If your Rust code uses `include_str!` or `include_bytes!` with extra files, add them to the context before building.

## Build and run

Build from the generated directory even if an older Dockerfile exists at the project root. For a static app configured on port 3000 run

```sh
zidren deploy --docker
docker build -t my-app:v1 dist/docker
docker run --rm -p 127.0.0.1:3000:3000 my-app:v1
```

Alternatively, `zidren deploy --image my-app:v1` exports and builds the image using the local Docker daemon. The Linux builder compiles the app inside Docker even when you export from Windows.

## Persistent storage and migrations

The runtime uses UID 10001 and works in `/data`. Mount writable persistent storage there for local SQLite and uploads. For a full-stack SQLite app behind a trusted HTTPS reverse proxy use the same volume for migrations and the server

```sh
docker run --rm -v my-data:/data my-app:v1 migrate
docker run --rm -v my-data:/data -e ZIDREN_HTTPS=1 -p 127.0.0.1:3000:3000 my-app:v1
```

Configure TLS at your proxy before setting `ZIDREN_HTTPS=1`. Adjust the container port to match `zidren.toml` or set `PORT` at runtime.

## Rollback

`zidren deploy --docker --rollback` restores the previous build context. Rebuild or run the previous image tag separately. Publishing images, transferring releases and restarting services remain separate steps.
