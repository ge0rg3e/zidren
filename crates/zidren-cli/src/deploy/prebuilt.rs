use super::serverless::{MARKER, SIGNATURE};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
use walkdir::WalkDir;

const TARGET: &str = "x86_64-unknown-linux-musl";

/// Keep Cargo's source paths and mtimes stable across exports. Cargo tracks
/// dependencies, compiler options, toolchain changes and compile-time env vars.
fn sync_sources(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in WalkDir::new(from).follow_root_links(false) {
        let entry = entry?;
        ensure!(!entry.file_type().is_symlink(), "Unexpected source symlink");
        let dest = to.join(entry.path().strip_prefix(from)?);
        ensure!(
            !dest.is_symlink(),
            "Refusing to overwrite a symlink at {}",
            dest.display()
        );
        if !entry.file_type().is_file() {
            continue;
        }
        let data = fs::read(entry.path())?;
        if fs::read(&dest).is_ok_and(|old| old == data) {
            continue;
        }
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::write(dest, data)?;
    }
    Ok(())
}

fn compile(project: &Path, target_dir: &Path, function: &Path) -> Result<()> {
    let cross = !cfg!(all(target_os = "linux", target_arch = "x86_64"));
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(project)
        .arg(if cross { "zigbuild" } else { "build" })
        .args([
            "--release",
            "--bin",
            "index",
            "--target",
            TARGET,
            "--target-dir",
        ])
        .arg(target_dir)
        .env("CARGO_PROFILE_RELEASE_STRIP", "symbols");
    if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
        cargo.args(["--jobs", "2"]);
    }
    let binary = target_dir.join(TARGET).join("release/index");
    let modified = || fs::metadata(&binary).and_then(|m| m.modified()).ok();
    let before = modified();
    ensure!(
        cargo.status().context("Start Cargo for Vercel")?.success(),
        "Vercel build failed. Install the {TARGET} target and musl-tools on Linux x64, or cargo-zigbuild and Zig for cross compilation."
    );
    if before.is_some() && before == modified() {
        println!("Reused cached Rust function.");
    }
    fs::create_dir_all(function)?;
    fs::copy(&binary, function.join("executable"))?;
    let settings = json!({
        "runtime": "executable",
        "handler": "executable",
        "architecture": "x86_64",
        "runtimeLanguage": "rust",
        "supportsResponseStreaming": true
    });
    fs::write(
        function.join(".vc-config.json"),
        serde_json::to_vec_pretty(&settings)?,
    )?;
    Ok(())
}

fn routes(rust: bool, auth: bool, not_found: bool, pages: &[(String, String)]) -> Value {
    let mut rules = Vec::new();
    if rust {
        rules.push(json!({"src": "^/api(?:/.*)?$", "dest": "/api"}));
        rules.push(json!({"src": "^/_zidren/csrf$", "dest": "/api"}));
        if auth {
            rules.push(json!({"src": "^/_zidren/auth(?:/.*)?$", "dest": "/api"}));
        }
    }
    rules.push(json!({"handle": "filesystem"}));
    for (_, pattern) in pages {
        rules.push(json!({"src":pattern,"dest":"/api"}));
    }
    if not_found {
        rules.push(json!({"handle": "error"}));
        rules.push(json!({"src": "^/.*$", "status": 404, "dest": "/404.html"}));
    }
    json!({"version":3,"routes":rules})
}

pub(super) fn package(root: &Path, dir: &Path) -> Result<()> {
    let out = dir.join(".vercel/output");
    let assets = out.join("static");
    fs::create_dir_all(&out)?;
    let generated = tempfile::tempdir_in(dir)?;
    let mut auth = false;
    let exported = !root.join("zidren.toml").is_file();
    let pages;
    let rust = if exported {
        ensure!(
            root.join("Cargo.toml").is_file()
                && root.join("api/index.rs").is_file()
                && root.join("public").is_dir(),
            "Expected a Zidren app or a Rust Vercel export"
        );
        let config: Value = serde_json::from_slice(&fs::read(root.join("vercel.json"))?)?;
        ensure!(
            config["outputDirectory"] == "public"
                && config
                    .as_object()
                    .is_some_and(|obj| obj.keys().all(|key| matches!(
                        key.as_str(),
                        "rewrites" | "outputDirectory"
                    ) || (key == "functions"
                        && config[key]
                            == json!({"api/index.rs":{"includeFiles":"zidren-templates.json"}}))
                        || (key == "git" && config[key] == json!({"deploymentEnabled":false})))),
            "Expected the standard Zidren Vercel export with public/ and rewrites"
        );
        pages = super::serverless::page_rules(root)?;
        for rule in config["rewrites"]
            .as_array()
            .context("Expected Vercel rewrites")?
        {
            ensure!(
                rule["destination"] == "/api"
                    && (matches!(
                        rule["source"].as_str(),
                        Some("/api/:path*" | "/_zidren/csrf" | "/_zidren/auth/:path*")
                    ) || pages.iter().any(|(source, _)| rule["source"] == *source)),
                "Unsupported rewrite in vercel.json"
            );
            auth |= rule["source"] == "/_zidren/auth/:path*";
        }
        sync_sources(&root.join("public"), &assets)?;
        true
    } else {
        ensure!(
            !root.join("app/serverless.mjs").exists(),
            "--prebuilt supports Rust and static sites only"
        );
        let rust = zidren::export_serverless(root, generated.path(), false)?;
        pages = super::serverless::page_rules(generated.path())?;
        fs::rename(generated.path().join("public"), &assets)?;
        rust
    };
    if rust {
        let cache = if exported {
            root.join("target/zidren-vercel")
        } else {
            root.join(".zidren/vercel-build")
        };
        ensure!(
            !cache.is_symlink() && !cache.parent().unwrap().is_symlink(),
            "Refusing a symlinked build cache"
        );
        let source = if exported {
            root.to_owned()
        } else {
            let path = cache.join("source");
            sync_sources(generated.path(), &path)?;
            path
        };
        let function = out.join("functions/api.func");
        if let Some(cached) = std::env::var_os("ZIDREN_CACHED_FUNCTION") {
            // The action restores only the executable and runtime descriptor
            // under an exact backend cache key. Routing and pages are fresh.
            let cached = Path::new(&cached);
            fs::create_dir_all(&function)?;
            for name in ["executable", ".vc-config.json"] {
                let path = cached.join(name);
                ensure!(
                    path.is_file() && !path.is_symlink() && path.metadata()?.len() > 0,
                    "Invalid cached function"
                );
                fs::copy(path, function.join(name))?;
            }
            println!("Reused cached Rust function.");
        } else {
            compile(&source, &cache.join("target"), &function)?;
        }
        let bundle = if exported { root } else { generated.path() }.join("zidren-templates.json");
        if bundle.try_exists()? {
            ensure!(!bundle.is_symlink(), "Invalid template bundle");
            fs::copy(bundle, function.join("zidren-templates.json"))?;
        }
    }
    fs::write(
        out.join("config.json"),
        serde_json::to_vec_pretty(&routes(
            rust,
            auth,
            assets.join("404.html").is_file(),
            &pages,
        ))?,
    )?;
    // Keep the user's Vercel project link across atomic replacements. Never
    // copy environment files, build logs or credentials into the output.
    let linked = root.join("dist/vercel-prebuilt/.vercel");
    let project = linked.join("project.json");
    if !linked.is_symlink() && !project.is_symlink() && project.is_file() {
        fs::copy(project, dir.join(".vercel/project.json"))?;
    }
    fs::write(dir.join(".gitignore"), "*\n")?;
    fs::write(dir.join(MARKER), SIGNATURE)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_output_has_no_function_or_cargo_cache() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        fs::create_dir_all(root.join("app/routes"))?;
        fs::write(root.join("zidren.toml"), "name = 'Prebuilt'")?;
        fs::write(root.join("app/routes/page.zidren"), "<h1>Test</h1>")?;
        let dir = root.join("dist/vercel-prebuilt");
        package(root, &dir)?;
        super::super::serverless::check_managed(&dir)?;
        let output = dir.join(".vercel/output");
        assert!(output.join("static/index.html").is_file());
        assert!(!output.join("functions").exists());
        assert!(!root.join(".zidren/vercel-build").exists());
        let config: Value = serde_json::from_slice(&fs::read(output.join("config.json"))?)?;
        assert_eq!(
            config,
            json!({"version":3,"routes":[{"handle":"filesystem"}]})
        );
        Ok(())
    }

    #[test]
    fn frontend_edits_keep_cargo_inputs_intact() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let api = root.join("app/routes/api/count");
        fs::create_dir_all(&api)?;
        fs::write(root.join("zidren.toml"), "name='Test'")?;
        let page = root.join("app/routes/page.zidren");
        let handler = api.join("api.rs");
        let cache = root.join(".zidren/vercel-build/source");
        let generate = || -> Result<()> {
            let stage = tempfile::tempdir()?;
            assert!(zidren::export_serverless(root, stage.path(), false)?);
            let assets = tempfile::tempdir()?;
            fs::rename(stage.path().join("public"), assets.path().join("static"))?;
            sync_sources(stage.path(), &cache)
        };
        fs::write(&page, "<h1>Before</h1>")?;
        let code = "pub fn get(_: &Context) -> Result<Data> { Ok(json!(1)) }";
        fs::write(&handler, code)?;
        generate()?;
        let cached = cache.join("app/routes/api/count/api.rs");
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1234567890);
        for input in [
            &cached,
            &cache.join("api/index.rs"),
            &cache.join("zidren_pages.rs"),
            &cache.join("Cargo.toml"),
        ] {
            fs::File::options()
                .write(true)
                .open(input)?
                .set_modified(old)?;
        }
        fs::write(&page, "<h1>After</h1>")?;
        let profile = root.join("app/routes/user/[id]");
        fs::create_dir_all(&profile)?;
        fs::write(profile.join("page.zidren"), "<p>Profile {params.id}</p>")?;
        generate()?;
        assert!(fs::read_to_string(cache.join("zidren-templates.json"))?.contains("Profile"));
        assert!(fs::read_to_string(cache.join("zidren-pages.json"))?.contains("/user/[id]"));
        fs::write(profile.join("page.zidren"), "<p>Updated {params.id}</p>")?;
        generate()?;
        assert!(fs::read_to_string(cache.join("zidren-templates.json"))?.contains("Updated"));
        for input in [
            &cached,
            &cache.join("api/index.rs"),
            &cache.join("zidren_pages.rs"),
            &cache.join("Cargo.toml"),
        ] {
            assert_eq!(fs::metadata(input)?.modified()?, old);
        }
        fs::write(handler, code.replace("1", "2"))?;
        generate()?;
        assert_eq!(fs::read_to_string(cached)?, code.replace("1", "2"));
        Ok(())
    }

    #[test]
    fn dynamic_fallback_follows_static_files_and_precedes_the_error_page() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let dir = root.join("app/routes/team/[team]/user/[id]");
        fs::create_dir_all(&dir)?;
        fs::write(
            root.join("zidren.toml"),
            "name='Profiles'\nstatic.paths=['/team/a/user/1']",
        )?;
        fs::write(dir.join("page.zidren"), "<p>{params.team} {params.id}</p>")?;
        let stage = tempfile::tempdir()?;
        assert!(zidren::export_serverless(root, stage.path(), false)?);
        assert!(
            stage
                .path()
                .join("public/team/a/user/1/index.html")
                .exists()
        );
        let pages = super::super::serverless::page_rules(stage.path())?;
        let config = routes(true, false, true, &pages);
        assert_eq!(config["routes"][2]["handle"], "filesystem");
        assert_eq!(config["routes"][3]["src"], "^/team/[^/]+/user/[^/]+/?$");
        assert_eq!(config["routes"][4]["handle"], "error");
        Ok(())
    }

    #[test]
    fn only_the_native_export_routes_auth() {
        assert!(
            !routes(true, false, false, &[])
                .to_string()
                .contains("/auth")
        );
        let config = routes(true, true, true, &[]);
        assert_eq!(config["routes"][2]["dest"], "/api");
        assert!(config.to_string().contains("/auth"));
        assert!(config.to_string().contains("/404.html"));
    }
}
