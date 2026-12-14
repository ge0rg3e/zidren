# Storage

Use `ctx.storage()` in Rust to save files for the signed-in user. Start with a local directory and switch to Amazon S3, Cloudflare R2 or MinIO through server settings. Zidren bundles the Rust dependencies and browser controls.

## Try the demo

From the framework checkout, run the [file library](https://github.com/zidren-lab/zidren/tree/main/examples/storage).

```sh
cd examples/storage
zidren db migrate
zidren dev
```

Open [localhost:3017](http://127.0.0.1:3017/), create an account and drop a file. Choose **Keep original** for a download or convert an image for an inline preview. Use **Share 15 min** and open the link in a private window. Choose **Revoke** and try the same link again.

## Upload a file

Add a multipart form to a page with authentication. The compiler supplies the POST method, encoding, action name and CSRF token. Use a distinct action name for uploads.

```zidren
{#if auth.signed_in}
  <form action={actions.upload} multipart>
    <label data-dropzone>
      Choose or drop a file
      <input type="file" name="file" required />
      <img data-preview hidden alt="Selected image" />
      <span data-filename></span>
    </label>
    <progress data-progress hidden aria-label="Upload progress"></progress>
    <button>Upload</button>
  </form>
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
  {#each data.files as file (file.id)}
    <a href={file.url} download>{file.name}</a>
  {/each}
{/if}
```

In the adjacent `server.rs`, read the file and save it under a logical folder. A folder name can contain 1 to 64 ASCII letters, digits, underscores or hyphens. Ownership applies across folders.

```rust
use zidren_actions::{Context, Data, Error, Form, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    if ctx.user.is_none() {
        return Ok(json!({"files": []}));
    }
    Ok(json!({"files": ctx.storage().list("documents")?}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    ctx.storage().upload("documents", form.file("file")?)?;
    Ok(())
}
```

`form.file("file")?` requires exactly one file. For a multiple input, iterate over `form.files("file")`. Each `Upload` exposes `name()`, `size()` and `bytes()`. Validate application-specific requirements before saving. Each save is independent.

## Browser controls

The controls are optional. Hybrid and client pages submit in place. Server-only pages use native multipart forms and full navigation.

- `data-dropzone` wraps a file input. A drop selects the first file or the entire selection for a multiple input.
- `data-filename` shows the selected names. An `img` with `data-preview` shows the first PNG, JPEG or WebP selection locally.
- `progress` with `data-progress` tracks bytes sent to Zidren. Processing and storage can continue after 100 percent. The form has `aria-busy="true"` until the action finishes.

## Resize images

Use `upload_image` to decode PNG, JPEG or WebP, apply image orientation and scale down proportionally. The maximum side is 1 to 1600 pixels. Small images keep their dimensions. Choose `ImageFormat::WebP` or `ImageFormat::Avif` for the output.

```rust
use zidren_actions::ImageFormat;

let avatar = ctx.storage().upload_image(
    "avatars", form.file("photo")?, 512, ImageFormat::WebP,
)?;
```

Only re-encoded images can display inline through `<img src={file.url} alt={file.name} />`. Originals download as binary attachments regardless of the filename or browser-supplied type. The decoder rejects inputs over 8192 pixels on either side, 12 million pixels or 48 MiB of decoded pixel data.

## Manage private files

`upload`, `upload_image` and `get(id)` return a serializable `StoredFile` with `id`, `name`, `mime`, `size` in bytes, `url`, `created` in Unix seconds and `shared`. Use `list(folder)` for the current user's files, newest first. The private URL accepts GET and HEAD at `/_zidren/files/{id}`. Another account receives 404.

```rust
let storage = ctx.storage();
let document = storage.get(id)?;
let link = storage.temporary_url(&document.id, 900)?;
```

`temporary_url` returns a root-relative link for anyone who has the token. Use a lifetime of 1 to 86400 seconds. Prefix the link with your trusted application origin when sharing outside the app. Generating a new link invalidates the previous one. Avoid logging query strings or exposing links to analytics.

- Call `ctx.storage().revoke(id)?` to disable the current link and keep the file.
- Call `ctx.storage().delete(id)?` to remove the object and metadata. Previously downloaded copies remain with their recipients.

## Local disk

Zidren uses `.zidren/storage` relative to the server's working directory. To persist files across releases, set `ZIDREN_STORAGE_DIR` to a stable, private directory outside the web root and deployment artifacts. Grant access only to the server account.

```sh
export ZIDREN_STORAGE_DRIVER=local
export ZIDREN_STORAGE_DIR=/srv/myapp/files
```

## Amazon S3

Create a private bucket. Set these server environment variables before starting the process. Supply the actual bucket, region and credentials through your deployment environment. Temporary credentials also need `ZIDREN_STORAGE_SESSION_TOKEN`.

```sh
export ZIDREN_STORAGE_DRIVER=s3
export ZIDREN_STORAGE_BUCKET=myapp-private
export ZIDREN_STORAGE_REGION=eu-central-1
export ZIDREN_STORAGE_ACCESS_KEY_ID='YOUR_ACCESS_KEY_ID'
export ZIDREN_STORAGE_SECRET_ACCESS_KEY='YOUR_SECRET_ACCESS_KEY'
```

The driver uses the regional S3 endpoint by default. Allow object reads, writes and deletes under `zidren/`. Keep public access disabled. The server signs path-style requests and sends file bytes through the app.

## Cloudflare R2

Use the same bucket and credential variables with R2 S3 API credentials. Supply your account endpoint without the bucket name. The default region for this driver is `auto`.

```sh
export ZIDREN_STORAGE_DRIVER=r2
export ZIDREN_STORAGE_REGION=auto
export ZIDREN_STORAGE_ENDPOINT=https://ACCOUNT_ID.r2.cloudflarestorage.com
```

## MinIO

Supply the bucket and access keys as above. Point the endpoint at the S3 API. Use the region configured on your server.

```sh
export ZIDREN_STORAGE_DRIVER=minio
export ZIDREN_STORAGE_REGION=us-east-1
export ZIDREN_STORAGE_ENDPOINT=http://127.0.0.1:9000
```

Remote endpoints require HTTPS. Loopback development endpoints also accept HTTP. Configure the origin only, without credentials, object paths, query strings or fragments. Redirects fail the operation.

## Limits and deployment

- Multipart actions require an active, non-guest account and session CSRF token. Built-in auth and payment forms do not accept files. Regular URL-encoded and JSON requests retain their 64 KiB limit.
- Each multipart request allows 128 parts, 8 MiB total file data and 64 KiB of extra space for text and framing. Files must be nonempty to save. The server buffers requests with a 60-second read timeout and four concurrent upload slots. Oversized files return HTTP 413.
- Each account can store 100 files and 100 MiB across all folders. Image outputs also have an 8 MiB limit. Add rate limits and content scanning as needed for your application.
- Metadata and SHA-256 checksums live in the identity database. SQLite is the default. With `ZIDREN_AUTH_STORAGE=orm`, metadata follows the configured PostgreSQL, MySQL or MariaDB database. Rebuild existing apps and run the new binary's `migrate` command before serving requests.
- Back up both the identity database and objects. Changing the directory, driver, endpoint or bucket does not move files. Zidren checks the original storage location before reading or deleting. Object writes and database commits are separate operations. Reconcile orphaned objects after interrupted writes or direct database changes.
