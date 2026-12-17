# Local disk

Zidren saves uploads on the application server by default. You can run the [file library demo](/docs/storage.md#try-the-demo) without credentials or a separate storage service.

## 1. Choose a directory

The default path is `.zidren/storage` under the server's working directory. For deployment, choose a persistent volume outside the public directory and build artifacts. Give the app account permission to read, write and delete files there.

## 2. Configure Zidren

Skip this step to keep the default. To set a custom location, choose the example for your shell and restart the server from that shell.

```powershell
$env:ZIDREN_STORAGE_DRIVER = "local"
$env:ZIDREN_STORAGE_DIR = "C:\ZidrenData\myapp\files"
```

```sh
export ZIDREN_STORAGE_DRIVER=local
export ZIDREN_STORAGE_DIR=/srv/myapp/files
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
