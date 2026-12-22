use super::{Site, StateDriver, project::files};
use anyhow::{Context, Result, ensure};
use std::fmt::Write;
use std::process::Command;
use std::{
    fs,
    path::{Path, PathBuf},
};
use zidren_compiler::codegen::emit;

pub(super) const WORKSPACE: &str = r#"
[workspace]
resolver = "3"

[workspace.package]
version = "{zidren_version}"
edition = "2024"
license = "MIT"
repository = "https://github.com/zidren-lab/zidren"

[workspace.dependencies]
zidren-router = { path = "zidren-router" }
zidren-runtime = { path = "zidren-runtime" }
axum = { version = "0.8", default-features = false, features = ["http1","tokio"] }
tokio = { version = "1", features = ["rt-multi-thread","macros","net","signal"] }
percent-encoding = "2.3"
serde_json = "1"
"#;

const MANIFEST: &str = r#"
[package]
name = "zidren-app"
version = "0.1.0"
edition = "2024"

[dependencies]
dotenvy = "0.15"
tokio.workspace = true
zidren-runtime.workspace = true
zidren-server = {path="zidren-server"}

[profile.release]
strip = true
"#;

// Bundle sources at CLI compile time. Installed binaries never reference
// the original checkout or depend on unpublished packages on crates.io.
macro_rules! bundle {
    ($dir:expr, $name:literal) => {
        for (file, src) in [
            (
                "Cargo.toml",
                include_str!(concat!("../../", $name, "/Cargo.toml")),
            ),
            (
                "src/lib.rs",
                include_str!(concat!("../../", $name, "/src/lib.rs")),
            ),
        ] {
            write(&$dir.join($name).join(file), src)?;
        }
    };
}
pub(super) fn bundle_runtime(dir: &Path, dev: bool, server: bool) -> Result<()> {
    if server {
        bundle!(dir, "zidren-server");
        write(
            &dir.join("zidren-server/src/native.rs"),
            include_str!("../../zidren-server/src/native.rs"),
        )?;
        write(
            &dir.join("zidren-server/src/prerender.rs"),
            include_str!("../../zidren-server/src/prerender.rs"),
        )?;
        write(
            &dir.join("zidren-server/src/stream.rs"),
            include_str!("../../zidren-server/src/stream.rs"),
        )?;
    }
    bundle!(dir, "zidren-router");
    bundle!(dir, "zidren-runtime");
    write(
        &dir.join("zidren-runtime/src/calendar.rs"),
        include_str!("../../zidren-runtime/src/calendar.rs"),
    )?;
    write(
        &dir.join("zidren-runtime/src/rows.rs"),
        include_str!("../../zidren-runtime/src/rows.rs"),
    )?;
    write(
        &dir.join("zidren-runtime/src/islands.js"),
        include_str!("../../zidren-runtime/src/islands.js"),
    )?;
    write(
        &dir.join("zidren-runtime/src/hints.js"),
        include_str!("../../zidren-runtime/src/hints.js"),
    )?;
    write(
        &dir.join("zidren-runtime/src/seo.rs"),
        include_str!("../../zidren-runtime/src/seo.rs"),
    )?;
    write(
        &dir.join("zidren-runtime/src/mail.rs"),
        include_str!("../../zidren-runtime/src/mail.rs"),
    )?;
    write(
        &dir.join("zidren-runtime/src/client.rs"),
        include_str!("../../zidren-runtime/src/client.rs"),
    )?;
    write(
        &dir.join("zidren-runtime/src/bindings.js"),
        include_str!("../../zidren-runtime/src/bindings.js"),
    )?;
    write(
        &dir.join("zidren-runtime/src/account.js"),
        include_str!("../../zidren-runtime/src/account.js"),
    )?;
    write(
        &dir.join("zidren-runtime/src/actions.js"),
        include_str!("../../zidren-runtime/src/actions.js"),
    )?;
    write(
        &dir.join("zidren-runtime/src/navigation.js"),
        include_str!("../../zidren-runtime/src/navigation.js"),
    )?;
    write(
        &dir.join("zidren-runtime/src/dev.js"),
        if dev {
            include_str!("../../zidren-runtime/src/dev.js")
        } else {
            ""
        },
    )?;
    Ok(())
}

pub(super) fn write(path: &Path, data: impl AsRef<[u8]>) -> Result<()> {
    if fs::read(path).is_ok_and(|s| s == data.as_ref()) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, data)?;
    Ok(())
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Mode {
    Release,
    Check,
    Dev,
    Reload,
    Seed,
}

fn handlers(root: &Path) -> Result<Vec<PathBuf>> {
    Ok(files(&root.join("app/routes"))?
        .into_iter()
        .filter(|p| p.ends_with("server.rs") || p.ends_with("api.rs"))
        .collect())
}
pub fn has_backend(root: &Path) -> Result<bool> {
    // Let the live compiler report invalid templates in the browser as usual.
    Ok(root.join("app/realtime.rs").is_file()
        || root.join("app/emails").is_dir()
        || root.join("app/jobs.rs").is_file()
        || root.join("app/schedule.rs").is_file()
        || root.join("app/middleware.rs").is_file()
        || !handlers(root)?.is_empty()
        || super::load(root).is_ok_and(|s| !s.auth_routes.is_empty() || !s.http_auth.is_empty()))
}

/// Existing handlers keep their database contract. HTTP-only projects opt into
/// memory by using HttpContext on every public entry point.
pub fn state_driver(root: &Path, site: &Site) -> Result<StateDriver> {
    Ok(state_config(root, site)?.0)
}

/// Identity tables are separate from the cache and jobs driver.
pub fn uses_database(root: &Path, site: &Site) -> Result<bool> {
    Ok(state_config(root, site)?.1)
}

fn state_config(root: &Path, site: &Site) -> Result<(StateDriver, bool)> {
    let explicit = super::config(root)?.state;
    if explicit == Some(StateDriver::Database)
        || !site.auth_routes.is_empty()
        || !site.upload_routes.is_empty()
        || files(&root.join("database/migrations"))?
            .into_iter()
            .chain(files(&root.join("database/orm"))?)
            .any(|p| p.extension().is_some_and(|s| s == "sql"))
    {
        return Ok((explicit.unwrap_or(StateDriver::Database), true));
    }
    let mut files = handlers(root)?;
    files.extend(
        ["app/jobs.rs", "app/middleware.rs"]
            .iter()
            .map(|p| root.join(p))
            .filter(|p| p.is_file()),
    );
    for path in files {
        let module = syn::parse_file(&fs::read_to_string(&path)?)
            .with_context(|| path.display().to_string())?;
        for item in &module.items {
            let syn::Item::Fn(f) = item else { continue };
            if matches!(f.vis, syn::Visibility::Inherited) {
                continue;
            }
            let name = f.sig.ident.to_string();
            if name == "webhook" && path.ends_with("api.rs") {
                return Ok((explicit.unwrap_or(StateDriver::Database), true));
            }
            if explicit.is_some()
                || !matches!(
                    name.as_str(),
                    "get"
                        | "post"
                        | "put"
                        | "patch"
                        | "delete"
                        | "call"
                        | "websocket"
                        | "sse"
                        | "stream"
                        | "action"
                        | "load"
                        | "handle"
                )
            {
                continue;
            }
            let http = matches!(f.sig.inputs.first(),Some(syn::FnArg::Typed(arg)) if
                matches!(arg.ty.as_ref(),syn::Type::Reference(r) if
                    matches!(r.elem.as_ref(),syn::Type::Path(p) if p.path.segments.last().is_some_and(|s|s.ident=="HttpContext"))));
            if !http {
                return Ok((StateDriver::Database, true));
            }
        }
    }
    Ok((explicit.unwrap_or(StateDriver::Memory), false))
}

pub fn backend(root: &Path, mode: Mode) -> Result<PathBuf> {
    let site = super::load(root)?;
    generate(root, &site, super::config(root)?.port, mode, None, None)
}
pub fn build(root: &Path, site: &Site, port: u16) -> Result<PathBuf> {
    let binary = release(root, site, port)?;
    let output = root.join("dist").join(binary.file_name().unwrap());
    fs::create_dir_all(root.join("dist"))?;
    fs::copy(binary, &output)?;
    Ok(output)
}

pub fn release(root: &Path, site: &Site, port: u16) -> Result<PathBuf> {
    generate(root, site, port, Mode::Release, None, None)
}

pub fn test(root: &Path, filter: Option<&str>, list: bool) -> Result<()> {
    let root = root.canonicalize()?;
    let site = super::load(&root)?;
    let mut suite = String::from(include_str!("testing.rs"));
    let folder = root.join("tests");
    let tests = files(&folder)?;
    let mut count = 0;
    for path in tests.iter().filter(|p| {
        p.extension().is_some_and(|s| s == "rs") && p.parent() == Some(folder.as_path())
    }) {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("Expected UTF-8 test filename")?;
        ensure!(
            name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
            "Use letters, digits and underscores in test filenames: {name}"
        );
        writeln!(
            suite,
            "#[path={:?}] mod test_{name};",
            path.to_str().context("Expected UTF-8 test path")?
        )?;
        count += 1;
    }
    ensure!(
        count > 0,
        "No Rust tests in tests/. Run zidren make test home"
    );
    run_suite(&root, &site, &suite, filter, list)
}

pub fn browser_test(root: &Path, filter: Option<&str>, list: bool) -> Result<()> {
    let root = root.canonicalize()?;
    let site = super::load(&root)?;
    let folder = root.join("tests/browser");
    let mut suite = String::from(include_str!("testing.rs"));
    suite.push_str(
        r#"
fn run_browser(path: &str, runner: &str) {
    let app = TestApp::new();
    let default = if cfg!(windows) { "python" } else { "python3" };
    let status = Command::new(std::env::var_os("PYTHON").unwrap_or_else(|| default.into()))
        .args(["-B", "-c", runner, path, &app.origin])
        .status().expect("Start Python with Playwright installed");
    assert!(status.success(), "Browser test {path} failed");
}
"#,
    );
    let mut names = Vec::new();
    for path in files(&folder)? {
        if path.parent() != Some(&folder) || path.extension().is_none_or(|s| s != "py") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|v| v.to_str())
            .context("Expected UTF-8 test name")?;
        if name.starts_with('_') || filter.is_some_and(|s| !name.contains(s)) {
            continue;
        }
        ensure!(
            name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
            "Invalid browser test filename: {name}"
        );
        names.push(name.to_owned());
        writeln!(
            suite,
            "#[test] fn browser_{name}() {{ run_browser({file:?}, {runner:?}); }}",
            runner = include_str!("browser.py"),
            file = path.to_str().context("Expected UTF-8 test path")?
        )?;
    }
    ensure!(
        !names.is_empty(),
        "No matching Playwright tests in tests/browser/*.py"
    );
    if list {
        for name in names {
            println!("{name}");
        }
        return Ok(());
    }
    run_suite(&root, &site, &suite, None, false)
}

fn run_suite(
    root: &Path,
    site: &Site,
    suite: &str,
    filter: Option<&str>,
    list: bool,
) -> Result<()> {
    let dir = generate(root, site, 0, Mode::Dev, Some(suite), None)?;
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(dir)
        .args(["test", "--target-dir", "target", "--test", "zidren", "--"]);
    if list {
        cargo.arg("--list");
    }
    if let Some(name) = filter {
        cargo.arg("--").arg(name);
    }
    for (name, _) in std::env::vars_os() {
        if name
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("ZIDREN_")
        {
            cargo.env_remove(name);
        }
    }
    ensure!(cargo.status()?.success(), "Application tests failed");
    Ok(())
}

/// Generate a self-contained release workspace for compilation on another system.
pub fn export(root: &Path, site: &Site, port: u16, dir: &Path) -> Result<()> {
    ensure!(
        dir.is_dir() && dir.read_dir()?.next().is_none(),
        "Expected an empty export directory"
    );
    generate(root, site, port, Mode::Release, None, Some(dir))?;
    Ok(())
}

fn route_helpers(site: &Site) -> Result<String> {
    let mut src = String::from("#[allow(dead_code)] pub mod urls {\n");
    let mut names = std::collections::BTreeSet::new();
    for route in &site.routes {
        let segments: Vec<_> = route.split('/').filter(|s| !s.is_empty()).collect();
        let name = if segments.is_empty() {
            "home".into()
        } else {
            segments
                .iter()
                .map(|s| {
                    if s.starts_with('[') {
                        format!("by_{}", s.trim_matches(['[', ']']))
                    } else {
                        s.replace(|c: char| !c.is_ascii_alphanumeric(), "_")
                    }
                })
                .collect::<Vec<_>>()
                .join("_")
        };
        let name = format!("to_{name}");
        ensure!(
            names.insert(name.clone()),
            "Duplicate typed route name {name} for {route}"
        );
        let mut args = Vec::new();
        let mut body = String::from("let mut parts:Vec<String>=Vec::new();");
        for s in segments {
            if s.starts_with('[') {
                let arg = format!("param_{}", s.trim_matches(['[', ']']));
                args.push(format!("{arg}:&str"));
                write!(body, "parts.push(zidren_server::encode_segment({arg})?);")?;
            } else {
                write!(body, "parts.push(zidren_server::encode_segment({s:?})?);")?;
            }
        }
        writeln!(
            src,
            "#[allow(unused_mut,non_snake_case)] pub fn {name}({})->Option<String>{{{body}Some(format!(\"/{{}}\",parts.join(\"/\")))}}",
            args.join(",")
        )?;
    }
    src.push_str("}\n");
    Ok(src)
}

pub(super) fn has_async_api(module: &syn::File) -> bool {
    module.items.iter().any(|item| {
        matches!(item, syn::Item::Fn(f)
        if f.sig.asyncness.is_some() && matches!(f.vis, syn::Visibility::Public(_)))
    })
}

fn generate(
    root: &Path,
    site: &Site,
    port: u16,
    mode: Mode,
    suite: Option<&str>,
    export: Option<&Path>,
) -> Result<PathBuf> {
    let root = root.canonicalize()?;
    let servers = handlers(&root)?;
    let modules = servers
        .iter()
        .map(|path| {
            syn::parse_file(&fs::read_to_string(path)?).with_context(|| path.display().to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    let defines = |module: &syn::File, name: &str| {
        module.items.iter().any(|item| {
            matches!(item, syn::Item::Fn(f)
            if f.sig.ident == name && !matches!(f.vis, syn::Visibility::Inherited))
        })
    };
    let websocket = servers
        .iter()
        .zip(&modules)
        .any(|(path, module)| path.ends_with("api.rs") && defines(module, "websocket"));
    let middleware = root.join("app/middleware.rs");
    let jobs = root.join("app/jobs.rs");
    let schedule = root.join("app/schedule.rs");
    ensure!(
        !schedule.is_file() || jobs.is_file(),
        "app/schedule.rs requires app/jobs.rs. Run zidren make jobs first."
    );
    let emails = super::project::email_templates(&root)?;
    let portable = !site.http_auth.is_empty();
    let native = portable
        || (mode != Mode::Release && root.join("app/emails").is_dir())
        || jobs.is_file()
        || middleware.is_file()
        || !servers.is_empty()
        || !site.auth_routes.is_empty();
    let (mut driver, database) = state_config(&root, site)?;
    ensure!(
        !portable || !database,
        "Portable auth needs HttpContext routes. Use native auth for database-backed native services."
    );
    if suite.is_some() && driver == StateDriver::Redis {
        driver = StateDriver::Memory;
    }
    let dev = mode != Mode::Release;
    let dir = if let Some(dest) = export {
        dest.to_owned()
    } else {
        root.join(if suite.is_some() {
            ".zidren/test"
        } else if dev {
            ".zidren/dev"
        } else {
            ".zidren/build"
        })
    };
    let module_path = |file: &Path| -> Result<String> {
        if export.is_some() {
            let relative = file.strip_prefix(&root)?;
            Ok(format!(
                "../{}",
                relative
                    .to_str()
                    .context("Expected UTF-8 module path")?
                    .replace('\\', "/")
            ))
        } else {
            Ok(file.to_str().context("Expected UTF-8 path")?.to_owned())
        }
    };
    let realtime = root.join("app/realtime.rs");
    let mut manifest = WORKSPACE.replace("{zidren_version}", env!("CARGO_PKG_VERSION"));
    manifest.push_str(MANIFEST);
    if realtime.is_file() {
        manifest.push_str("\n[dependencies.axum]\nworkspace=true\nfeatures=[\"ws\"]\n");
    }
    if native {
        manifest.push_str(
            r#"
[workspace.dependencies.serde]
version="1"
features=["derive"]
[dependencies.zidren-actions]
path="zidren-actions"
default-features=false
"#,
        );
        let mut features = Vec::new();
        if database {
            features.push("database");
        } else if portable {
            features.push("portable-auth");
        } else if modules.iter().any(has_async_api) {
            features.push("sql");
        }
        if driver == StateDriver::Redis {
            features.push("redis");
        }
        if websocket {
            features.push("websocket");
        }
        writeln!(manifest, "features={features:?}")?;
        if database {
            manifest.push_str(
                r#"[dependencies.sqlx]
version="0.9.1"
default-features=false
features=["derive"]
"#,
            );
        }
        manifest.push_str(
            r#"
[dependencies.serde]
workspace=true
[dependencies.serde_json]
workspace=true
"#,
        );
    }
    if dev {
        if !native {
            manifest.push_str("\n[dependencies.serde_json]\nworkspace=true\n[dependencies.serde]\nversion=\"1\"\nfeatures=[\"derive\"]\n");
        }
        manifest.push_str(
            r#"
[workspace.dependencies.syn]
version="2"
features=["full"]
[workspace.dependencies.anyhow]
version="1"
[dependencies.zidren-compiler]
path="zidren-compiler"
[dependencies.zidren-router]
path="zidren-router"
[dependencies.anyhow]
workspace=true
[dependencies.notify]
version="8"
[dependencies.pulldown-cmark]
version="0.13"
default-features=false
features=["html"]
[dependencies.walkdir]
version="2"
[dependencies.toml]
version="0.8"
[dependencies.mime_guess]
version="2"
[dependencies.image]
version="0.25.10"
default-features=false
features=["png","jpeg","webp","avif"]
[dependencies.sha2]
version="0.10"
[dependencies.cssparser]
version="0.37"
[dependencies.tempfile]
version="3"
"#,
        );
    }
    if let Some(suite) = suite {
        manifest.push_str(
            r#"
[[test]]
name="zidren"
path="src/suite.rs"
[dev-dependencies]
tempfile="3"
reqwest={version="0.12.28",default-features=false,features=["blocking"]}
"#,
        );
        if !native {
            manifest.push_str("serde_json.workspace=true\n");
        }
        write(&dir.join("src/suite.rs"), suite)?;
    }
    write(&dir.join("Cargo.toml"), manifest)?;
    if !dir.join("Cargo.lock").exists() {
        write(&dir.join("Cargo.lock"), include_str!("../../../Cargo.lock"))?;
    }
    bundle_runtime(&dir, dev, true)?;
    let mut src = String::new();
    if super::config(&root)?.strict_links {
        src.push_str(&route_helpers(site)?);
    }
    if native {
        bundle!(dir, "zidren-actions");
        for (file, source) in [
            (
                "credentials.rs",
                include_str!("../../zidren-actions/src/credentials.rs"),
            ),
            (
                "portable.rs",
                include_str!("../../zidren-actions/src/portable.rs"),
            ),
            (
                "request_auth.rs",
                include_str!("../../zidren-actions/src/request_auth.rs"),
            ),
        ] {
            write(&dir.join("zidren-actions/src").join(file), source)?;
        }
        write(
            &dir.join("zidren-actions/src/sql.rs"),
            include_str!("../../zidren-actions/src/sql.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/channel.rs"),
            include_str!("../../zidren-actions/src/channel.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/cache.rs"),
            include_str!("../../zidren-actions/src/cache.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/transient.rs"),
            include_str!("../../zidren-actions/src/transient.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/transient/remote.rs"),
            include_str!("../../zidren-actions/src/transient/remote.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/jobs/queue.rs"),
            include_str!("../../zidren-actions/src/jobs/queue.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/identity/mod.rs"),
            include_str!("../../zidren-actions/src/identity/mod.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/identity/dialect.rs"),
            include_str!("../../zidren-actions/src/identity/dialect.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/identity/remote.rs"),
            include_str!("../../zidren-actions/src/identity/remote.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/identity/postgres.sql"),
            include_str!("../../zidren-actions/src/identity/postgres.sql"),
        )?;
        write(
            &dir.join("zidren-actions/src/identity/mysql.sql"),
            include_str!("../../zidren-actions/src/identity/mysql.sql"),
        )?;
        write(
            &dir.join("zidren-actions/src/middleware.rs"),
            include_str!("../../zidren-actions/src/middleware.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/jobs.rs"),
            include_str!("../../zidren-actions/src/jobs.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/jobs/schedule.rs"),
            include_str!("../../zidren-actions/src/jobs/schedule.rs"),
        )?;
        if schedule.is_file() {
            writeln!(src, "#[path={:?}] mod schedule;", module_path(&schedule)?)?;
        }
        if jobs.is_file() {
            writeln!(src, "#[path={:?}] mod jobs;", module_path(&jobs)?)?;
        }
        if middleware.is_file() {
            writeln!(
                src,
                "#[path={:?}] mod middleware;",
                module_path(&middleware)?
            )?;
        }
        write(
            &dir.join("zidren-actions/src/form.rs"),
            include_str!("../../zidren-actions/src/form.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/storage/images.rs"),
            include_str!("../../zidren-actions/src/storage/images.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/storage/backend.rs"),
            include_str!("../../zidren-actions/src/storage/backend.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/storage.rs"),
            include_str!("../../zidren-actions/src/storage.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/ownership.rs"),
            include_str!("../../zidren-actions/src/ownership.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/audit.rs"),
            include_str!("../../zidren-actions/src/audit.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/organizations.rs"),
            include_str!("../../zidren-actions/src/organizations.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/passkeys.rs"),
            include_str!("../../zidren-actions/src/passkeys.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/two_factor.rs"),
            include_str!("../../zidren-actions/src/two_factor.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/auth_api.rs"),
            include_str!("../../zidren-actions/src/auth_api.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/oauth.rs"),
            include_str!("../../zidren-actions/src/oauth.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/orm.rs"),
            include_str!("../../zidren-actions/src/orm.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/api.rs"),
            include_str!("../../zidren-actions/src/api.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/auth.rs"),
            include_str!("../../zidren-actions/src/auth.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/stripe/credits.rs"),
            include_str!("../../zidren-actions/src/stripe/credits.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/stripe/merchant.rs"),
            include_str!("../../zidren-actions/src/stripe/merchant.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/stripe/invoices.rs"),
            include_str!("../../zidren-actions/src/stripe/invoices.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/stripe/payments.rs"),
            include_str!("../../zidren-actions/src/stripe/payments.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/stripe.rs"),
            include_str!("../../zidren-actions/src/stripe.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/db.rs"),
            include_str!("../../zidren-actions/src/db.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/mail.rs"),
            include_str!("../../zidren-actions/src/mail.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/recovery.rs"),
            include_str!("../../zidren-actions/src/recovery.rs"),
        )?;
        write(
            &dir.join("zidren-actions/src/sessions.rs"),
            include_str!("../../zidren-actions/src/sessions.rs"),
        )?;
        let shared = root.join("app/lib.rs");
        if shared.is_file() {
            writeln!(src, "#[path={:?}] mod app;", module_path(&shared)?)?;
        }
        for (i, path) in servers.iter().enumerate() {
            writeln!(src, "#[path={:?}] mod page{i};", module_path(path)?)?;
        }
    }
    if dev {
        bundle!(dir, "zidren-compiler");
        write(
            &dir.join("zidren-compiler/src/http.rs"),
            include_str!("../../zidren-compiler/src/http.rs"),
        )?;
        write(
            &dir.join("zidren-compiler/src/contracts.rs"),
            include_str!("../../zidren-compiler/src/contracts.rs"),
        )?;
        write(
            &dir.join("zidren-compiler/src/events.rs"),
            include_str!("../../zidren-compiler/src/events.rs"),
        )?;
        write(
            &dir.join("zidren-compiler/src/resource.rs"),
            include_str!("../../zidren-compiler/src/resource.rs"),
        )?;
        write(
            &dir.join("zidren-compiler/src/expression.rs"),
            include_str!("../../zidren-compiler/src/expression.rs"),
        )?;
        write(
            &dir.join("zidren-compiler/src/style.rs"),
            include_str!("../../zidren-compiler/src/style.rs"),
        )?;
        write(
            &dir.join("zidren-compiler/src/codegen.rs"),
            include_str!("../../zidren-compiler/src/codegen.rs"),
        )?;
        write(&dir.join("src/images.rs"), include_str!("images.rs"))?;
        src.push_str("mod images;\n");
        write(&dir.join("src/tailwind.rs"), include_str!("tailwind.rs"))?;
        src.push_str("mod tailwind;\n");
        write(&dir.join("src/project.rs"), include_str!("project.rs"))?;
        src.push_str("#[allow(dead_code)] mod project;\n");
    } else {
        src.push_str("use std::sync::Arc;\nuse zidren_server::Site;\n#[allow(unused_imports)] use zidren_runtime::{Op,Expr,Value};\n");
    }
    if realtime.is_file() {
        writeln!(src, "#[path={:?}] mod realtime;", module_path(&realtime)?)?;
    }
    write(
        &dir.join("src/environment.rs"),
        include_str!("environment.rs"),
    )?;
    writeln!(
        src,
        r#"mod environment;
fn main() -> Result<(), Box<dyn std::error::Error>> {{
    // SAFETY: this runs before Tokio or any other threads start.
    unsafe {{ environment::load_environment(std::path::Path::new("."), {})? }};
    run()
}}
#[tokio::main]
async fn run()->Result<(),Box<dyn std::error::Error>>{{"#,
        !dev
    )?;
    if realtime.is_file() {
        src.push_str("zidren_server::install_routes(realtime::routes);\n");
    }
    if native && dev {
        src.push_str(
            r#"
zidren_actions::register_mail_templates(|name| {
    project::email_templates(std::path::Path::new(".")).map_err(|e|e.to_string())?
        .remove(name).ok_or_else(|| format!("Unknown email template '{name}'"))
});
"#,
        );
    } else if native && !emails.is_empty() {
        src.push_str("zidren_actions::register_mail_templates(|name| match name {\n");
        for (name, email) in emails {
            let props = email
                .props
                .iter()
                .map(|(key, required)| format!("({key:?}.into(),{required})"))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                src,
                "{name:?} => Ok(zidren_runtime::MailTemplate{{props:vec![{props}],css:{:?}.into(),ops:{}}}),",
                email.css,
                emit(&email.ops)
            )?;
        }
        src.push_str("_ => Err(format!(\"Unknown email template '{name}'\")),});\n");
    }
    if schedule.is_file() {
        src.push_str(
            r#"
let mut plan = zidren_actions::Schedule::default();
schedule::schedule(&mut plan)?;
if std::env::args().nth(1).as_deref()==Some("schedule") {
    match std::env::args().skip(2).collect::<Vec<_>>().as_slice() {
        [cmd] if cmd=="list" => { print!("{}",plan.list()); return Ok(()) },
        [cmd] if cmd=="run" => (),
        _ => return Err("Use schedule list or schedule run".into()),
    }
}
"#,
        );
    } else {
        src.push_str(r#"if std::env::args().nth(1).as_deref()==Some("schedule"){return Err("Create app/schedule.rs first.".into())}
"#);
        if jobs.is_file() {
            src.push_str("let plan = zidren_actions::Schedule::default();\n");
        }
    }
    if native && database {
        src.push_str(r#"
let db=std::env::var_os("ZIDREN_DB").map(std::path::PathBuf::from).unwrap_or_else(||std::path::PathBuf::from(".zidren/app.sqlite3"));
let migrations:&[(&str,&str)]=&[
"#);
        for migration in files(&root.join("database/migrations"))? {
            if migration.extension().is_none_or(|s| s != "sql") {
                continue;
            }
            let name = migration
                .strip_prefix(root.join("database/migrations"))?
                .to_string_lossy()
                .replace('\\', "/");
            writeln!(src, "({name:?},{:?}),", fs::read_to_string(&migration)?)?;
        }
        src.push_str("];let orm_migrations:&[(&str,&str)]=&[\n");
        let orm_dir = root.join("database/orm");
        for migration in files(&orm_dir)? {
            if migration.extension().is_none_or(|s| s != "sql") {
                continue;
            }
            let name = migration
                .strip_prefix(&orm_dir)?
                .to_string_lossy()
                .replace('\\', "/");
            if let Some((driver, file)) = name.split_once('/') {
                ensure!(
                    matches!(driver, "postgres" | "mysql" | "mariadb" | "sqlite")
                        && !file.contains('/'),
                    "Unknown ORM migration directory in {name}"
                );
            }
            let sql = fs::read_to_string(&migration)?.replace("\r\n", "\n");
            writeln!(src, "({name:?},{sql:?}),")?;
        }
        writeln!(src, "];let dev={dev};")?;
        if mode == Mode::Seed {
            let sql = fs::read_to_string(root.join("database/seed.sql"))
                .context("Create database/seed.sql before running zidren db seed")?;
            ensure!(!sql.trim().is_empty(), "Empty database/seed.sql");
            writeln!(src, "let seed=Some({sql:?});")?;
        } else {
            src.push_str("let seed:Option<&'static str>=None;\n");
        }
        src.push_str(
            r#"
let command=std::env::args().nth(1);
let seeding=command.as_deref()==Some("seed");
if seeding && seed.is_none(){return Err("Use zidren db seed in development".into())}
let migrate=command.as_deref()==Some("migrate") || seeding;
let orm=zidren_actions::Orm::from_env(&db).await?;
let unified=orm.unified()?;
if unified && !migrations.is_empty(){return Err("Move application migrations to database/orm before using unified identity storage.".into())}
if command.as_deref()==Some("db-check"){
    orm.check().await?;
    println!("Connected to {}.",orm.driver());
    return Ok(())
}
if dev || migrate{
    if unified {
        if migrate {orm.migrate_identity().await?;}
    } else {
        if let Some(parent)=db.parent(){std::fs::create_dir_all(parent)?;}
        zidren_actions::migrate(&db,migrations)?;
    }
    if migrate || orm.driver()=="sqlite" {
        orm.migrate(orm_migrations).await?;
    }
    if seeding {
        orm.seed(seed.unwrap()).await?;
        println!("Seeded {} from database/seed.sql.",orm.driver());
        return Ok(())
    }
    if migrate{
        if unified {println!("Identity and ORM migrations applied to {}.",orm.driver());}
        else {println!("Migrations applied to {} (ORM: {}).",db.display(),orm.driver());}
        return Ok(())
    }
}else if !unified && !db.is_file(){return Err("Run this executable with 'migrate' first.".into())}
#[allow(unused_mut)] let mut routes=zidren_actions::Routes::new();
#[allow(unused_mut)] let mut apis=zidren_actions::ApiRoutes::new();
"#,
        );
        match driver {
            StateDriver::Redis => {
                src.push_str("let orm=orm.with_state(zidren_actions::State::redis()?);\n")
            }
            StateDriver::Memory => src.push_str(
                r#"
if matches!(command.as_deref(),Some("worker" | "schedule")) {
    return Err("Memory state is process-local. Start the server to run scheduled jobs.".into())
}
let orm=orm.with_state(zidren_actions::State::memory());
"#,
            ),
            StateDriver::Database => {}
        }
        if jobs.is_file() {
            if driver != StateDriver::Memory {
                src.push_str(
                    r#"
if command.as_deref()==Some("schedule") {
    println!("Queued {} scheduled jobs.",plan.run(db,orm).await?);
    return Ok(());
}
if command.as_deref()==Some("worker") {
    let once=match std::env::args().skip(2).collect::<Vec<_>>().as_slice() {
        []=>false, [flag] if flag=="--once"=>true, _=>return Err("Use worker [--once]".into())
    };
    zidren_actions::jobs::scheduled_worker_with_mail(db,orm,jobs::handle,once,plan,dev).await?;
    return Ok(());
}
if dev && std::env::var("ZIDREN_WORKER").as_deref()!=Ok("0") {
"#,
                );
            } else {
                src.push_str("{\n");
            }
            src.push_str(r#"
    let (path,pool)=(db.clone(),orm.clone());
    tokio::spawn(async move {
        loop {
            if zidren_actions::jobs::scheduled_worker_with_mail(path.clone(),pool.clone(),jobs::handle,false,plan.clone(),dev).await.is_err() {
                eprintln!("Job worker unavailable. Check your storage and migrations. Retrying in 5 seconds.");
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    });
}
"#);
        } else {
            src.push_str(r#"if command.as_deref()==Some("worker"){return Err("Create app/jobs.rs first.".into())}
"#);
        }
    } else if native {
        writeln!(src, "let dev={dev};")?;
        src.push_str(r#"
let command=std::env::args().nth(1);
if matches!(command.as_deref(),Some("db-check" | "migrate")){return Err("Database state is disabled for this app.".into())}
#[allow(unused_mut)] let mut routes=zidren_actions::Routes::new();
#[allow(unused_mut)] let mut apis=zidren_actions::ApiRoutes::new();
"#);
        if driver == StateDriver::Redis {
            src.push_str("let store=zidren_actions::State::redis()?;\n");
        } else {
            src.push_str(
                r#"
if matches!(command.as_deref(),Some("worker" | "schedule")) {
    return Err("Memory state is process-local. Start the server to run scheduled jobs.".into())
}
let store=zidren_actions::State::memory();
"#,
            );
        }
        if jobs.is_file() {
            if driver == StateDriver::Redis {
                src.push_str(
                    r#"
if command.as_deref()==Some("schedule") {
    println!("Queued {} scheduled jobs.",plan.enqueue_due(&store)?);
    return Ok(());
}
if command.as_deref()==Some("worker") {
    let once=match std::env::args().skip(2).collect::<Vec<_>>().as_slice() {
        []=>false, [flag] if flag=="--once"=>true, _=>return Err("Use worker [--once]".into())
    };
    zidren_actions::jobs::run_worker_with_mail(store,jobs::handle,plan,once,dev).await?;
    return Ok(())
}
if dev && std::env::var("ZIDREN_WORKER").as_deref()!=Ok("0") {
"#,
                );
            } else {
                src.push_str("{\n");
            }
            src.push_str(r#"
    let queue=store.clone();
    tokio::spawn(async move {
        loop {
            if zidren_actions::jobs::run_worker_with_mail(queue.clone(),jobs::handle,plan.clone(),false,dev).await.is_err() {
                eprintln!("Job worker unavailable. Retrying in 5 seconds.");
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    });
}
"#);
        } else {
            src.push_str(r#"if command.as_deref()==Some("worker"){return Err("Create app/jobs.rs first.".into())}
"#);
        }
    }
    if portable {
        for (path, method) in super::project::AUTH_ROUTES {
            if !site.http_auth.contains(&format!("auth.{method}")) {
                continue;
            }
            let handler = if *method == "session" {
                "get(|ctx|tokio::runtime::Handle::current().block_on(ctx.session_info()))"
                    .to_string()
            } else {
                format!(
                    "post(|ctx,input|tokio::runtime::Handle::current().block_on(ctx.{method}(input)))"
                )
            };
            writeln!(
                src,
                "apis.insert({path:?}.into(),zidren_actions::Api::default().{handler});"
            )?;
        }
    }
    if native {
        for (i, path) in servers.iter().enumerate() {
            let relative = path
                .parent()
                .unwrap()
                .strip_prefix(root.join("app/routes"))?
                .to_string_lossy()
                .replace('\\', "/");
            let route = super::project::public_route(&relative)?;
            let module = &modules[i];
            let defines = |name| defines(module, name);
            if path.ends_with("api.rs") {
                // Native API dispatch already runs on a blocking thread. Drive async
                // handlers on the server runtime without requiring a Send context.
                let invoke = |method: &str, args: &str| {
                    let call = format!("page{i}::{method}(ctx{args})");
                    if module.items.iter().any(|item| {
                        matches!(item, syn::Item::Fn(f)
                        if f.sig.ident == method && f.sig.asyncness.is_some())
                    }) {
                        format!("tokio::runtime::Handle::current().block_on({call})")
                    } else {
                        call
                    }
                };
                let mut api = String::from("zidren_actions::Api::default()");
                let mut found = false;
                if let Some(input) = zidren_compiler::server_arguments(module)
                    .with_context(|| path.display().to_string())?
                {
                    let count = input.len();
                    let mut args = String::new();
                    for (name, _) in input {
                        write!(
                            args,
                            ",serde_json::from_value(fields.remove({name:?}).ok_or_else(bad)?).map_err(|_| bad())?"
                        )?;
                    }
                    write!(
                        api,
                        ".function(|ctx,mut input:zidren_actions::Data|{{let bad=||zidren_actions::invalid(\"Check the submitted fields.\");let fields=input.as_object_mut().ok_or_else(bad)?;if fields.len()!={count}{{return Err(bad())}}{}}})",
                        invoke("call", &args)
                    )?;
                    found = true;
                }
                for method in ["get", "post", "put", "patch", "delete"] {
                    if defines(method) {
                        let args = if matches!(method, "get" | "delete") {
                            ""
                        } else {
                            ",input"
                        };
                        let call = invoke(method, args);
                        let setter = if method == "post" { "function" } else { method };
                        write!(api, ".{setter}(|ctx{args}|{call})")?;
                        found = true;
                    }
                }
                let mut reads = ["get", "websocket", "sse", "stream"]
                    .into_iter()
                    .filter(|method| defines(method));
                if let Some(method) = reads.next() {
                    ensure!(
                        reads.next().is_none(),
                        "{} can only define one GET handler (get, websocket, sse or stream)",
                        path.display()
                    );
                    if method != "get" {
                        let setter = if method == "websocket" {
                            "websocket"
                        } else {
                            "stream"
                        };
                        write!(api, ".{setter}(page{i}::{method})")?;
                        found = true;
                    }
                }
                if defines("webhook") {
                    ensure!(
                        !defines("call") && !defines("post"),
                        "{} cannot combine webhook with call or post",
                        path.display()
                    );
                    write!(api, ".stripe_webhook(page{i}::webhook)")?;
                    found = true;
                }
                ensure!(
                    found,
                    "{} requires a public get, call, post, put, patch, delete, websocket, sse, stream or webhook function",
                    path.display()
                );
                writeln!(src, "apis.insert({route:?}.into(),{api});")?;
                continue;
            }
            ensure!(
                (path.with_file_name("page.zidren").is_file()
                    || path.with_file_name("page.md").is_file())
                    && site.templates.contains_key(&route),
                "No page.zidren beside {}",
                path.display()
            );
            ensure!(
                defines("load"),
                "{} requires pub fn load(ctx: &Context) -> Result<Data>",
                path.display()
            );
            let action = if defines("action") {
                if defines("rules") {
                    format!(
                        "Some(|ctx,name,form|{{form.validate(&page{i}::rules(name))?;page{i}::action(ctx,name,form)}})"
                    )
                } else {
                    format!("Some(page{i}::action)")
                }
            } else {
                "None".into()
            };
            writeln!(
                src,
                "routes.insert({route:?}.into(),(page{i}::load,{action}));"
            )?;
        }
    }
    if dev {
        src.push_str("let (state,_watcher)=project::live(std::env::current_dir()?)?;\n");
    } else {
        src.push_str("let mut site=Site::default();\n");
        writeln!(src, "site.title={:?}.into();", site.title)?;
        writeln!(
            src,
            "site.seo=zidren_runtime::Seo{{site_url:{:?}.into(),image:{:?}.into(),twitter_card:{:?}.into()}};",
            site.seo.site_url, site.seo.image, site.seo.twitter_card
        )?;
        writeln!(
            src,
            "site.hints={:?}.into();site.transition_ms={:?};site.prefetch_public={};",
            site.hints, site.transition_ms, site.prefetch_public
        )?;
        for (path, page) in &site.prerender {
            let source = match &page.source {
                None => "None".to_owned(),
                Some(p) => format!(
                    "Some(std::path::PathBuf::from({:?}))",
                    p.strip_prefix(&root).unwrap_or(p)
                ),
            };
            writeln!(
                src,
                "site.prerender.insert({path:?}.into(),zidren_server::Prerender::new({source},{},{:?}.into()));",
                page.seconds,
                page.snapshot()
            )?;
        }
        for (name, strategy) in &site.islands {
            writeln!(
                src,
                "site.islands.insert({name:?}.into(),{strategy:?}.into());"
            )?;
        }
        for (locale, messages) in &site.locales {
            writeln!(
                src,
                "site.locales.insert({locale:?}.into(),std::collections::BTreeMap::from(["
            )?;
            for (key, value) in messages {
                writeln!(src, "({key:?}.into(),{value:?}.into()),")?;
            }
            writeln!(src, "]));")?;
        }
        writeln!(src, "site.navigation={};", site.navigation)?;
        if !site.templates.is_empty() {
            let actions = !site.auth_routes.is_empty()
                || servers.iter().any(|path| path.ends_with("server.rs"));
            crate::optimize::frontend(&dir, site, actions, &mut src)?;
        }
        for (key, ops) in &site.templates {
            writeln!(src, "site.templates.insert({key:?}.into(),{});", emit(ops))?;
        }
        for route in &site.routes {
            if let Some(details) = site.organization_routes.get(route) {
                writeln!(
                    src,
                    "site.organization_routes.insert({route:?}.into(),{details});"
                )?;
            }
            if site.organization_audit_routes.contains(route) {
                writeln!(
                    src,
                    "site.organization_audit_routes.insert({route:?}.into());"
                )?;
            }
            if site.invitation_routes.contains(route) {
                writeln!(src, "site.invitation_routes.insert({route:?}.into());")?;
            }
            if site.passkey_routes.contains(route) {
                writeln!(src, "site.passkey_routes.insert({route:?}.into());")?;
            }
            if site.session_routes.contains(route) {
                writeln!(src, "site.session_routes.insert({route:?}.into());")?;
            }
            if site.subscription_routes.contains(route) {
                writeln!(src, "site.subscription_routes.insert({route:?}.into());")?;
            }
            if site.plan_routes.contains(route) {
                writeln!(src, "site.plan_routes.insert({route:?}.into());")?;
            }
            if site.credit_routes.contains(route) {
                writeln!(src, "site.credit_routes.insert({route:?}.into());")?;
            }
            if site.invoice_routes.contains(route) {
                writeln!(src, "site.invoice_routes.insert({route:?}.into());")?;
            }
            if let Some(actions) = site.upload_routes.get(route) {
                for action in actions {
                    writeln!(
                        src,
                        "site.upload_routes.entry({route:?}.into()).or_default().insert({action:?}.into());"
                    )?;
                }
            }
            if let Some(actions) = site.auth_routes.get(route) {
                let names = actions
                    .iter()
                    .map(|name| format!("{name:?}.into()"))
                    .collect::<Vec<_>>()
                    .join(",");
                writeln!(
                    src,
                    "site.auth_routes.insert({route:?}.into(),std::collections::BTreeSet::from([{names}]));"
                )?;
            }
            if let Some(mode) = site.render_modes.get(route) {
                writeln!(
                    src,
                    "site.render_modes.insert({route:?}.into(),zidren_runtime::RenderMode::{mode:?});"
                )?;
            }
            writeln!(src, "site.routes.push({route:?}.into());")?
        }
        for (name, layouts) in &site.layouts {
            let names = layouts
                .iter()
                .map(|s| format!("{s:?}.into()"))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(src, "site.layouts.insert({name:?}.into(),vec![{names}]);")?;
        }
        for (i, (path, (mime, content))) in site.assets.iter().enumerate() {
            if let Some(tag) = site.asset_tags.get(path) {
                writeln!(
                    src,
                    "site.asset_tags.insert({path:?}.into(),{tag:?}.into());"
                )?;
            }
            let file = format!("asset-{i}");
            let optimized = crate::optimize::public(path, content)
                .with_context(|| format!("Cannot optimize public{path}"))?;
            if mime.starts_with("text/")
                || matches!(
                    mime.as_str(),
                    "application/javascript"
                        | "application/json"
                        | "image/svg+xml"
                        | "application/wasm"
                        | "application/xml"
                )
            {
                crate::optimize::gzip(&dir, &mut src, path, &optimized)?;
            }
            write(&dir.join("src").join(&file), optimized)?;
            writeln!(
                src,
                "site.assets.insert({path:?}.into(),({mime:?}.into(),include_bytes!({file:?}).to_vec()));"
            )?;
        }
        src.push_str("let state=zidren_server::LiveSite::new(Ok(Arc::new(site)));\n");
    }
    writeln!(src, "let default_port={port}u16;")?;
    src.push_str(
        r#"let port=std::env::var("PORT").map_or(Ok(default_port),|s|s.parse::<u16>())?;
let host=std::env::var("HOST").unwrap_or_else(|_|"127.0.0.1".into());
let addr=format!("{host}:{port}");
"#,
    );
    if native {
        let guard = if middleware.is_file() {
            "Some(middleware::handle)"
        } else {
            "None"
        };
        if database {
            writeln!(
                src,
                "zidren_actions::serve_app(state,&addr,dev,db,routes,apis,orm,{guard}).await?;"
            )?;
        } else {
            writeln!(
                src,
                "zidren_actions::serve_http(state,&addr,dev,store,routes,apis,{guard}).await?;"
            )?;
        }
    } else {
        src.push_str(r#"if std::env::args().nth(1).as_deref()==Some("worker"){return Err("Create app/jobs.rs first.".into())}
"#);
        writeln!(src, "zidren_server::serve(state,&addr,{dev}).await?;")?
    }
    src.push_str("Ok(())\n}\n");
    write(&dir.join("src/main.rs"), src)?;
    if export.is_some() {
        for file in files(&root.join("app"))? {
            if file.extension().is_some_and(|ext| ext == "rs") {
                write(&dir.join(file.strip_prefix(&root)?), fs::read(file)?)?;
            }
        }
        // Resolve the generated workspace once so Docker can enforce --locked.
        ensure!(
            Command::new("cargo")
                .current_dir(&dir)
                .args(["tree", "--depth", "0", "--prefix", "none"])
                .status()?
                .success(),
            "Cannot resolve deployment dependencies"
        );
        return Ok(dir);
    }
    if suite.is_some() {
        return Ok(dir);
    }
    let mut cargo = Command::new("cargo");
    cargo.current_dir(&dir).arg(if mode == Mode::Check {
        "check"
    } else {
        "build"
    });
    if !dev {
        cargo.arg("--release");
    }
    cargo.args(["--target-dir", "target", "--bin", "zidren-app"]);
    if mode == Mode::Reload {
        let log = dir.join(format!("cargo-{}.log", std::process::id()));
        let status = cargo.stderr(fs::File::create(&log)?).status()?;
        let message = fs::read_to_string(&log)?;
        if !status.success() {
            anyhow::bail!("{message}");
        }
        eprint!("{message}");
    } else {
        ensure!(
            cargo.status()?.success(),
            "Cargo failed to compile the application"
        );
    }
    let name = format!("zidren-app{}", std::env::consts::EXE_SUFFIX);
    if dev {
        return Ok(dir.join("target/debug").join(name));
    }
    Ok(dir.join("target/release").join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_includes_all_runtime_rust_sources() -> Result<()> {
        let dir = tempfile::tempdir()?;
        bundle_runtime(dir.path(), false, true)?;
        let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../zidren-runtime/src");
        for entry in walkdir::WalkDir::new(&sources) {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "rs") {
                let relative = path.strip_prefix(&sources)?;
                let bundled = dir.path().join("zidren-runtime/src").join(relative);
                let expected = fs::read(path)?;
                ensure!(
                    fs::read(&bundled).is_ok_and(|bytes| bytes == expected),
                    "missing or outdated runtime source {}",
                    relative.display()
                );
            }
        }
        Ok(())
    }
}
