use crate::project::{files, public_route, relative};
use anyhow::{Context, Result, ensure};
use std::{fmt::Write, fs, path::Path, process::Command};

mod pages;

const TARGET: &str = "wasm32-unknown-unknown";

/// Render pages separately from the stateless Rust API. No source goes in public/.
pub fn export_serverless(root: &Path, dir: &Path, cloudflare: bool) -> Result<bool> {
    let public = &dir.join("public");
    let routes = root.join("app/routes");
    let handlers: Vec<_> = files(&routes)?
        .into_iter()
        .filter(|p| p.ends_with("api.rs"))
        .collect();
    let javascript = root.join("app/serverless.mjs").try_exists()?;
    ensure!(
        !cloudflare || !javascript,
        "Cloudflare deployment is framework-managed. Remove app/serverless.mjs and define API routes under app/routes/api"
    );
    let fallback = !javascript;
    let site = crate::ssg::export_pages(root, public, true, fallback)?;
    let portable = !site.http_auth.is_empty();
    let dynamic = fallback && site.routes.iter().any(|route| route.contains('['));
    if !portable && handlers.is_empty() && !dynamic {
        return Ok(false);
    }
    ensure!(
        !javascript,
        "Choose Rust api.rs routes or app/serverless.mjs, not both"
    );
    ensure!(
        !public.join("api").try_exists()?,
        "Rust serverless routes reserve /api"
    );
    let mut source = include_str!("serverless/runtime.rs").to_owned();
    writeln!(
        source,
        "mod request_auth {{\n{}\n}}",
        include_str!("../../zidren-actions/src/request_auth.rs")
    )?;
    let mut arms = String::new();
    let mut patterns = Vec::new();
    let mut asynchronous = portable;
    if portable {
        writeln!(
            source,
            "mod credentials {{\n{}\n}}\nmod portable {{\n{}\n}}\npub use portable::User;",
            include_str!("../../zidren-actions/src/credentials.rs"),
            include_str!("../../zidren-actions/src/portable.rs")
        )?;
        for &(route, handler) in crate::project::AUTH_ROUTES {
            if !site.http_auth.contains(&format!("auth.{handler}")) {
                continue;
            }
            let (verb, call) = if handler == "session" {
                ("GET", "session_info()".to_owned())
            } else {
                ("POST", format!("{handler}(decode(body)?)"))
            };
            writeln!(
                arms,
                "{route:?} => match method {{ {verb:?} => encode(ctx.{call}.await?), _ => Err(Error::Method) }},"
            )?;
            patterns.push(route.to_string());
        }
    }
    for (index, path) in handlers.iter().enumerate() {
        let route = public_route(&relative(&routes, path.parent().unwrap())?)?;
        ensure!(
            route == "/api" || route.starts_with("/api/"),
            "Move {} under app/routes/api for serverless deployment",
            path.display()
        );
        let module = syn::parse_file(&fs::read_to_string(path)?)?;
        asynchronous |= crate::build::has_async_api(&module);
        let methods = dispatch(&module, index).with_context(|| path.display().to_string())?;
        let module_path = if cloudflare {
            path.canonicalize()?.to_string_lossy().into_owned()
        } else {
            let relative = path.strip_prefix(root)?;
            let dest = dir.join(relative);
            fs::create_dir_all(dest.parent().unwrap())?;
            fs::copy(path, dest)?;
            format!("../{}", relative.to_string_lossy().replace('\\', "/"))
        };
        writeln!(source, "#[path = {:?}] mod page{index};", module_path)?;
        writeln!(
            arms,
            "{route:?} => match method {{ {methods} _ => Err(Error::Method) }},"
        )?;
        patterns.push(route);
    }
    patterns.sort_by(|a, b| zidren_router::priority(a).cmp(&zidren_router::priority(b)));
    source = source
        .replace("/* count */", &patterns.len().to_string())
        .replace("/* routes */", &format!("{patterns:?}"))
        .replace("/* methods */", &arms);
    let manifest = |package: &str| {
        let mut manifest = runtime_manifest(package);
        if portable {
            manifest.push_str(
                r#"
[dependencies.sha2]
version="0.10"
[dependencies.argon2]
version="0.5"
default-features=false
features=["alloc","password-hash"]
"#,
            );
            if !cloudflare {
                manifest.push_str(
                    "[dependencies.rand_core]\nversion=\"0.6\"\nfeatures=[\"getrandom\"]\n",
                );
            }
        }
        manifest
    };
    if !cloudflare {
        fs::create_dir(dir.join("api"))?;
        crate::build::bundle_runtime(dir, false, true)?;
        let mut manifest = manifest(include_str!("serverless/vercel.toml"));
        if asynchronous {
            manifest.push_str(
                r#"
[dependencies.reqwest]
version = "0.12.28"
default-features = false
features = ["rustls-tls"]
"#,
            );
            writeln!(
                source,
                "mod sql {{\n{}\n}}",
                include_str!("../../zidren-actions/src/sql.rs")
            )?;
        }
        let handler = include_str!("serverless/vercel.rs");
        if dynamic || !patterns.is_empty() {
            let mut module = String::new();
            pages::generate(&site, dir, public, &mut module)?;
            fs::write(dir.join("zidren_pages.rs"), module)?;
            source.push_str("\ninclude!(\"../zidren_pages.rs\");\n");
            source.push_str(&handler.replace(
                "/* pages */",
                r#"
    if let Some(page) = zidren_page(method, path, parts.uri.query().unwrap_or("")) {
        return Ok(page);
    }"#,
            ));
        } else {
            source.push_str(handler);
        }
        fs::write(dir.join("api/index.rs"), source)?;
        fs::write(dir.join("Cargo.toml"), manifest)?;
        return Ok(true);
    }
    source.push_str(include_str!("serverless/worker.rs"));
    let wasm = dir.join("api.wasm");
    let staging = tempfile::tempdir()?;
    let dir = staging.path();
    let mut worker_manifest = manifest(include_str!("serverless/manifest.toml"));
    if dynamic {
        pages::generate(&site, dir, public, &mut source)?;
        worker_manifest.push_str("\n[dependencies.zidren-server]\npath = \"zidren-server\"\n");
    }
    fs::write(dir.join("lib.rs"), source)?;
    crate::build::bundle_runtime(dir, false, dynamic)?;
    fs::write(dir.join("Cargo.toml"), worker_manifest)?;
    let target = root.canonicalize()?.join(".zidren/wasm-target");
    if let Ok(installed) = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        && installed.status.success()
        && !String::from_utf8_lossy(&installed.stdout)
            .lines()
            .any(|line| line == TARGET)
    {
        ensure!(
            Command::new("rustup")
                .args(["target", "add", TARGET])
                .status()?
                .success(),
            "Failed to install {TARGET}"
        );
    }
    let status = Command::new("cargo")
        .current_dir(dir)
        .args(["build", "--release", "--target", TARGET, "--target-dir"])
        .arg(&target)
        .status()
        .context("Start Cargo to compile the serverless API")?;
    ensure!(
        status.success(),
        "Cannot compile Rust API. Install the target with rustup target add {TARGET} and check the handlers for native-only services."
    );
    fs::copy(target.join(TARGET).join("release/zidren_api.wasm"), wasm)?;
    Ok(true)
}

fn runtime_manifest(package: &str) -> String {
    let mut manifest =
        crate::build::WORKSPACE.replace("{zidren_version}", env!("CARGO_PKG_VERSION"));
    manifest.push_str(package);
    manifest
}

fn dispatch(module: &syn::File, index: usize) -> Result<String> {
    let mut methods = String::new();
    for item in &module.items {
        let syn::Item::Fn(function) = item else {
            continue;
        };
        if !matches!(function.vis, syn::Visibility::Public(_)) {
            continue;
        }
        let name = function.sig.ident.to_string();
        let mut args = String::new();
        let wait = if function.sig.asyncness.is_some() {
            ".await"
        } else {
            ""
        };
        let verb = match name.as_str() {
            "get" | "delete" => name.to_uppercase(),
            "post" | "put" | "patch" => {
                args.push_str(", decode(body)?");
                name.to_uppercase()
            }
            "call" => {
                let fields =
                    zidren_compiler::server_arguments(module)?.context("Invalid call signature")?;
                let count = fields.len();
                write!(
                    methods,
                    "\"POST\" => {{ let mut fields: serde_json::Map<String,Data> = decode(body)?; if fields.len() != {count} {{return Err(bad_fields())}}"
                )?;
                for (field, _) in fields {
                    write!(
                        args,
                        ", serde_json::from_value(fields.remove({field:?}).ok_or_else(bad_fields)?).map_err(|_| bad_fields())?"
                    )?;
                }
                writeln!(methods, "encode(page{index}::call(ctx{args}){wait}?) }},")?;
                continue;
            }
            "stream" | "websocket" | "sse" | "webhook" => {
                anyhow::bail!("{name} requires a native server")
            }
            _ => continue,
        };
        writeln!(
            methods,
            "{verb:?} => encode(page{index}::{name}(ctx{args}){wait}?),"
        )?;
    }
    ensure!(!methods.is_empty(), "Expected a public JSON API handler");
    Ok(methods)
}
