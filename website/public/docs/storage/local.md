# Local disk

The [file library demo](/docs/storage.md#try-the-demo) stores uploads locally by default. No credentials required.

## 1. Choose a directory

Default storage is `.zidren/storage` under the working directory. Mount persistent storage outside public and build directories. Allow the app to read, write and delete files.

## 2. Configure Zidren

Skip this step to keep the default. For a custom location, set these values in the server environment and restart Zidren.

```sh
ZIDREN_STORAGE_DRIVER=local
ZIDREN_STORAGE_DIR=/srv/myapp/files
```

> **Persistent storage** Keep the same absolute path across releases. Changing it leaves old objects at their original location. Back up the directory together with the identity database.

## Save an attachment

Use this form in a signed-in page and add the Server example to its adjacent `server.rs`. See the [complete loader and action](/docs/storage.md#upload-a-file) to list saved files.

**Client**

```zidren
<form action={actions.upload} multipart>
  <label>Attachment <input type="file" name="file" required /></label>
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
    ctx.storage().upload("documents", form.file("file")?)?;
    Ok(())
}
```

## Verify the setup

Upload a small file in the [demo](/docs/storage.md#try-the-demo), then inspect the directory. Zidren uses the file ID as the disk name. Logical folders such as `documents` live in the database. Restart the server and download the file with the same account.

If a download fails after a restart, check the working directory, the configured storage path and the identity database. A directory inside `public` or `dist/public` is rejected.
