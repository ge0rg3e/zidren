# MinIO

Connect Zidren to an S3-compatible MinIO server you operate. The example uses a loopback endpoint for development.

## 1. Prepare MinIO

1. Confirm the application server can reach the MinIO S3 API. Use the API port for object requests and reserve the web console for administration.
2. Create a private bucket. If your MinIO client already has a `dev` alias, use [mc mb](https://docs.min.io/aistor/reference/cli/mc-mb/) to create it.
3. Issue a dedicated application key pair with permission to read, write and delete objects under `zidren/` in that bucket.

```sh
mc mb dev/myapp-private
```

## 2. Configure Zidren

Set these variables in the server environment and restart the app. Use the region configured on MinIO and replace both key placeholders with the application credentials.

```sh
ZIDREN_STORAGE_DRIVER=minio
ZIDREN_STORAGE_BUCKET=myapp-private
ZIDREN_STORAGE_REGION=us-east-1
ZIDREN_STORAGE_ENDPOINT=http://127.0.0.1:9000
ZIDREN_STORAGE_ACCESS_KEY_ID="<minio-access-key>"
ZIDREN_STORAGE_SECRET_ACCESS_KEY="<minio-secret-key>"
```

> **Remote access** Zidren accepts HTTP on loopback only. For a remote server use an HTTPS origin such as `https://objects.example.com` without a bucket path, query or credentials. Zidren uses path-style requests and rejects redirects.

## Upload multiple files

Use this form in a signed-in page and add the Server example to its adjacent `server.rs`. See the [complete loader and action](/docs/storage.md#upload-a-file) to list saved files.

**Client**

```zidren
<form action={actions.upload} multipart>
  <label data-dropzone>
    Choose files
    <input type="file" name="files" multiple required />
    <span data-filename></span>
  </label>
  <button>Upload</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
use zidren_actions::{Context, Error, Form, Result};

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    let files = form.files("files");
    if files.is_empty() {
        return Err(zidren_actions::invalid("Choose at least one file."));
    }
    for file in files {
        ctx.storage().upload("documents", file)?;
    }
    Ok(())
}
```

## Verify the setup

First upload a single file through the [file library demo](/docs/storage.md#try-the-demo). Check the bucket with `mc ls dev/myapp-private/zidren/`, download the file, then delete it from the library.

The example above accepts multiple files within the [combined 8 MiB limit](/docs/storage.md#limits-and-deployment). Each save commits separately. If a later upload fails, earlier files remain available.

For connection errors inside a container, remember that `127.0.0.1` points to the container running Zidren. Configure an HTTPS endpoint reachable from that container.
