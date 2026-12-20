use std::{fs, path::Path, process::Command};

fn deploy(root: &Path, args: &[&str], ok: bool) {
    let output = Command::new(env!("CARGO_BIN_EXE_zidren"))
        .current_dir(root)
        .env("CARGO_NET_OFFLINE", "true")
        .arg("deploy")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.success(), ok, "{output:?}");
}

#[test]
fn prebuilt_refreshes_assets_and_preserves_only_the_project_link() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let page = root.join("app/routes/page.zidren");
    fs::create_dir_all(page.parent().unwrap()).unwrap();
    fs::write(root.join("zidren.toml"), "name='Test'").unwrap();
    fs::write(&page, "<h1>First</h1>").unwrap();
    let args = ["--target", "vercel", "--prebuilt"];
    deploy(root, &["--target", "cloudflare", "--prebuilt"], false);
    deploy(root, &["--target", "vercel", "--init", "--prebuilt"], true);
    let workflow = root.join(".github/workflows/zidren-vercel.yml");
    let generated = fs::read_to_string(&workflow).unwrap();
    assert!(generated.contains("workflow_dispatch:"));
    assert!(
        generated
            .contains("uses: zidren-lab/deploy-action@79f6af00cd71028258df73c756638d37d93d66d3")
    );
    assert!(generated.contains(concat!("zidren-version: '", env!("CARGO_PKG_VERSION"), "'")));
    for secret in ["VERCEL_TOKEN", "VERCEL_ORG_ID", "VERCEL_PROJECT_ID"] {
        assert!(generated.contains(&format!("secrets.{secret}")));
    }
    assert!(!generated.contains("push:"));
    assert!(!generated.contains("contents: write"));
    assert!(!generated.contains("git push"));
    let config: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("vercel.json")).unwrap()).unwrap();
    assert_eq!(config["git"]["deploymentEnabled"], false);
    deploy(root, &["--target", "vercel", "--init", "--prebuilt"], false);
    assert_eq!(fs::read_to_string(workflow).unwrap(), generated);
    deploy(root, &args, true);
    let dir = root.join("dist/vercel-prebuilt/.vercel");
    let html = dir.join("output/static/index.html");
    let project = dir.join("project.json");
    fs::write(&project, "{}").unwrap();
    fs::write(dir.join(".env.production.local"), "secret").unwrap();
    fs::write(&page, "<h1>Second</h1>").unwrap();
    deploy(root, &args, true);
    assert_eq!(fs::read_to_string(project).unwrap(), "{}");
    assert!(!dir.join(".env.production.local").exists());
    assert!(fs::read_to_string(&html).unwrap().contains("Second"));
    fs::write(root.join("app/serverless.mjs"), "export default {}").unwrap();
    deploy(root, &args, false);
    assert!(fs::read_to_string(&html).unwrap().contains("Second"));
    deploy(
        root,
        &["--target", "vercel", "--prebuilt", "--rollback"],
        true,
    );
    assert!(fs::read_to_string(html).unwrap().contains("First"));
}

#[test]
fn git_prebuild_preserves_export_rewrites_and_refuses_custom_settings() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("api")).unwrap();
    fs::create_dir(root.join("public")).unwrap();
    fs::write(root.join("api/index.rs"), "fn main() {}").unwrap();
    fs::write(root.join("Cargo.toml"), "[workspace]").unwrap();
    let config = root.join("vercel.json");
    let args = ["--target", "vercel", "--init", "--prebuilt"];
    let custom = r#"{"outputDirectory":"public","rewrites":[],"headers":[]}"#;
    fs::write(&config, custom).unwrap();
    deploy(root, &args, false);
    assert_eq!(fs::read_to_string(&config).unwrap(), custom);
    let original = serde_json::json!({
        "outputDirectory":"public",
        "rewrites":[{"source":"/api/:path*","destination":"/api"}]
    });
    fs::write(&config, original.to_string()).unwrap();
    deploy(root, &args, true);
    let updated: serde_json::Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    assert_eq!(updated["rewrites"], original["rewrites"]);
    assert_eq!(updated["git"]["deploymentEnabled"], false);
    assert!(root.join(".github/workflows/zidren-vercel.yml").is_file());
}

#[test]
fn vercel_renders_unknown_parameters_without_an_api_or_static_paths() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let page = root.join("app/routes/user/[id]/page.zidren");
    fs::create_dir_all(page.parent().unwrap()).unwrap();
    fs::write(root.join("zidren.toml"), "name='Profiles'").unwrap();
    fs::write(page, "<h1>{params.id} {query.tab}</h1>").unwrap();
    deploy(root, &["--target", "cloudflare"], false);
    deploy(root, &["--target", "vercel"], true);
    let export = root.join("dist/vercel");
    let function = fs::read_to_string(export.join("api/index.rs")).unwrap();
    assert!(function.contains("zidren_page(method"));
    assert!(export.join("zidren_pages.rs").is_file());
    assert!(!export.join("public/user").exists());
    for name in ["zidren-router", "zidren-runtime", "zidren-server"] {
        assert!(export.join(name).join("src/lib.rs").is_file());
        assert!(!export.join("public").join(name).exists());
    }
    deploy(root, &["--target", "vercel", "--init"], true);
    for path in [root, export.as_path()] {
        let metadata = Command::new("cargo")
            .current_dir(path)
            .args([
                "metadata",
                "--offline",
                "--no-deps",
                "--format-version",
                "1",
            ])
            .output()
            .unwrap();
        assert!(metadata.status.success(), "{metadata:?}");
        let manifest: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
        let app = manifest["packages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|package| package["name"] == "zidren-vercel")
            .unwrap();
        for name in ["zidren-router", "zidren-runtime", "zidren-server"] {
            let dep = app["dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .find(|dep| dep["name"] == name)
                .unwrap();
            assert!(dep["source"].is_null());
            assert_eq!(
                Path::new(dep["path"].as_str().unwrap())
                    .canonicalize()
                    .unwrap(),
                export.join(name).canonicalize().unwrap()
            );
        }
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(path.join("vercel.json")).unwrap()).unwrap();
        assert!(
            config["rewrites"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["source"] == "/user/:z1" && r["destination"] == "/api")
        );
    }
}

#[test]
fn rust_routes_generate_a_native_vercel_function_and_git_entry() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("app/routes/api/estimate")).unwrap();
    fs::write(root.join("zidren.toml"), "name='Test'").unwrap();
    fs::write(
        root.join("app/routes/page.zidren"),
        r#"<script>
  let mut seats = 3
  let quote = server("/api/estimate")
</script>
<button onclick={() => quote.call(seats)}>Get quote</button>"#,
    )
    .unwrap();
    let route = "app/routes/api/estimate/api.rs";
    fs::write(
        root.join(route),
        r#"use zidren_actions::{HttpContext, Data, Result, json};
pub fn call(_: &HttpContext, seats: i64) -> Result<Data> {
    Ok(json!({"total": seats * 12}))
}"#,
    )
    .unwrap();
    let args = ["--target", "vercel"];
    deploy(root, &args, true);
    let project = root.join("dist/vercel");
    assert!(project.join("public/index.html").is_file());
    assert!(project.join(route).is_file());
    assert!(!project.join("public/api").exists());
    assert!(!project.join("serverless.mjs").exists());
    let function = fs::read_to_string(project.join("api/index.rs")).unwrap();
    assert!(function.contains("vercel_runtime"));
    assert!(function.contains("page0::call"));
    let init = ["--target", "vercel", "--init"];
    deploy(root, &init, true);
    assert!(root.join("Cargo.toml").is_file());
    assert!(root.join("api/index.rs").is_file());
    assert!(
        fs::read_to_string(root.join("vercel.json"))
            .unwrap()
            .contains("/_zidren/csrf")
    );
    fs::write(root.join("app/serverless.mjs"), "").unwrap();
    deploy(root, &args, false);
    assert_eq!(
        fs::read_to_string(project.join("api/index.rs")).unwrap(),
        function
    );
}

#[test]
fn vercel_git_import_builds_from_source_and_protects_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("app/routes")).unwrap();
    fs::write(root.join("zidren.toml"), "name='Test'").unwrap();
    fs::write(root.join("app/routes/page.zidren"), "<main>Hello</main>").unwrap();
    let args = ["--target", "vercel", "--init"];
    let config = root.join("vercel.json");
    let entry = root.join("api/index.mjs");
    deploy(root, &args, true);
    let settings: serde_json::Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    assert_eq!(settings["framework"], serde_json::Value::Null);
    assert_eq!(settings["outputDirectory"], "dist/static");
    let install = settings["installCommand"].as_str().unwrap();
    assert!(install.contains(concat!(
        "releases/download/v",
        env!("CARGO_PKG_VERSION"),
        "/"
    )));
    assert!(install.contains("sha256sum -c checksum"));
    assert!(!install.contains("cargo install"));
    assert_eq!(
        settings["buildCommand"],
        "$HOME/.cargo/bin/zidren build --static"
    );
    assert!(settings.get("rewrites").is_none());
    assert!(!entry.exists());
    assert!(!root.join("dist").exists());
    fs::write(
        root.join("app/serverless.mjs"),
        "export default () => new Response()",
    )
    .unwrap();
    deploy(root, &args, false);
    assert!(!entry.exists());
    fs::remove_file(&config).unwrap();
    deploy(root, &args, true);
    assert!(
        fs::read_to_string(&entry)
            .unwrap()
            .contains("../app/serverless.mjs")
    );
    assert!(fs::read_to_string(&config).unwrap().contains("/api/:path*"));
    fs::remove_file(&config).unwrap();
    fs::write(&entry, "custom").unwrap();
    deploy(root, &args, false);
    assert_eq!(fs::read_to_string(entry).unwrap(), "custom");
    assert!(!config.exists());
}

#[test]
fn serverless_packages_isolate_assets_and_preserve_last_success() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("app/routes/guide")).unwrap();
    fs::write(root.join("zidren.toml"), "name='Test'\nport=0").unwrap();
    fs::write(
        root.join("app/routes/guide/page.zidren"),
        "<main>Guide</main>",
    )
    .unwrap();
    fs::write(root.join("app/routes/404.zidren"), "<main>Lost</main>").unwrap();
    fs::write(root.join(".env"), "SECRET=private").unwrap();
    let handler = root.join("app/serverless.mjs");
    let backend = root.join("app/routes/server.rs");
    for (target, config, entry) in [("vercel", "vercel.json", "api/index.mjs")] {
        let project = root.join("dist").join(target);
        let args = ["--target", target];
        deploy(root, &args, true);
        assert!(project.join(config).is_file());
        assert!(!project.join(entry).exists());
        assert!(project.join("public/guide/index.html").is_file());
        assert!(project.join("public/404.html").is_file());
        assert!(!project.join(".env").exists());
        fs::write(&handler, "export default () => new Response('ok')").unwrap();
        deploy(root, &args, true);
        assert!(project.join(entry).is_file());
        assert!(project.join("serverless.mjs").is_file());
        assert!(!project.join("public/serverless.mjs").exists());
        fs::write(&backend, "").unwrap();
        deploy(root, &args, false);
        assert!(project.join(entry).is_file());
        fs::remove_file(&backend).unwrap();
        fs::remove_file(&handler).unwrap();
        deploy(root, &["--target", target, "--migrate"], false);
        deploy(root, &["--target", target, "--image", "test"], false);
        deploy(root, &["--target", target, "--rollback"], true);
        assert!(!project.join(entry).exists());
    }
    assert!(!root.join("dist/static").exists());
}

#[test]
fn portable_context_is_replaced_only_after_success() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("app/routes")).unwrap();
    let page = root.join("app/routes/page.zidren");
    fs::write(&page, "<main>Hello</main>").unwrap();
    fs::write(
        root.join("app/routes/server.rs"),
        r#"use zidren_actions::{Data, HttpContext, Result, json};
pub fn load(_: &HttpContext) -> Result<Data> { Ok(json!({})) }"#,
    )
    .unwrap();
    fs::write(root.join(".env"), "SECRET=private").unwrap();
    fs::write(root.join("app/private.txt"), "private").unwrap();
    fs::write(root.join("Dockerfile"), "custom").unwrap();
    let config = root.join("zidren.toml");
    fs::write(&config, "name='Test'\nport=8181").unwrap();
    deploy(root, &["--docker"], true);
    let ctx = root.join("dist/docker");
    let recipe = ctx.join("Dockerfile");
    let original = fs::read_to_string(&recipe).unwrap();
    assert!(original.contains("\nEXPOSE 8181\n"));
    assert!(original.contains("cargo build --locked --release"));
    assert!(!original.contains(".exe"));
    assert_eq!(
        fs::read_to_string(root.join("Dockerfile")).unwrap(),
        "custom"
    );
    assert!(ctx.join("Cargo.lock").is_file());
    assert!(ctx.join("app/routes/server.rs").is_file());
    assert!(
        fs::read_to_string(ctx.join("src/main.rs"))
            .unwrap()
            .contains("../app/routes/server.rs")
    );
    for file in [".env", ".zidren", "app/private.txt", "target"] {
        assert!(!ctx.join(file).exists());
    }
    fs::write(&config, "name='Test'\nport=8282").unwrap();
    deploy(root, &["--target", "docker"], true);
    let updated = fs::read_to_string(&recipe).unwrap();
    assert!(updated.contains("\nEXPOSE 8282\n"));
    fs::write(&page, "{missing}").unwrap();
    deploy(root, &["--docker"], false);
    assert_eq!(fs::read_to_string(&recipe).unwrap(), updated);
    deploy(root, &["--docker", "--rollback"], true);
    assert_eq!(fs::read_to_string(&recipe).unwrap(), original);
    assert_eq!(
        fs::read_to_string(root.join("dist/docker.previous/Dockerfile")).unwrap(),
        updated
    );
}

#[test]
fn protects_custom_context_and_swaps_native_releases() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("dist/docker")).unwrap();
    let custom = root.join("dist/docker/Dockerfile");
    fs::write(&custom, "custom").unwrap();
    deploy(root, &["--docker"], false);
    assert_eq!(fs::read_to_string(custom).unwrap(), "custom");
    let name = format!("dist/zidren-app{}", std::env::consts::EXE_SUFFIX);
    let current = root.join(&name);
    let previous = root.join(format!("{name}.previous"));
    fs::write(&current, "new").unwrap();
    deploy(root, &["--rollback"], false);
    fs::write(&previous, "old").unwrap();
    deploy(root, &["--rollback"], true);
    assert_eq!(fs::read_to_string(current).unwrap(), "old");
    assert_eq!(fs::read_to_string(previous).unwrap(), "new");
}

#[test]
fn email_forms_generate_only_reachable_routes_without_configuration() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let routes = root.join("app/routes");
    fs::create_dir_all(&routes).unwrap();
    fs::write(root.join("zidren.toml"), "name='Test'").unwrap();
    let components = root.join("app/components");
    fs::create_dir_all(&components).unwrap();
    fs::write(
        components.join("Login.zidren"),
        "<form action={auth.sign_in_email}><button>Enter</button></form>",
    )
    .unwrap();
    fs::write(
        components.join("Unused.zidren"),
        "<form action={auth.sign_up_email}></form>",
    )
    .unwrap();
    let args = ["--target", "vercel"];
    let public = root.join("dist/vercel/public");
    fs::write(routes.join("page.zidren"), "<p>auth.sign_in_email</p>").unwrap();
    deploy(root, &args, true);
    assert!(!public.join("_zidren/account.js").exists());
    fs::write(routes.join("page.zidren"), "<Login />").unwrap();
    deploy(root, &args, true);
    let source = fs::read_to_string(root.join("dist/vercel/api/index.rs")).unwrap();
    assert!(source.contains("/api/auth/login"));
    assert!(!source.contains("/api/auth/register"));
    let html = fs::read_to_string(public.join("index.html")).unwrap();
    assert!(html.contains("data-zidren-account"));
    assert!(public.join("_zidren/account.js").is_file());
    assert!(root.join("dist/vercel/Cargo.toml").is_file());
    let login = routes.join("api/auth/login");
    fs::create_dir_all(&login).unwrap();
    fs::write(
        login.join("api.rs"),
        "pub fn get() -> String { String::new() }",
    )
    .unwrap();
    deploy(root, &args, false);
}

#[test]
fn http_guard_enables_sessions_without_account_forms() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let routes = root.join("app/routes");
    fs::create_dir_all(routes.join("api/me")).unwrap();
    fs::write(root.join("zidren.toml"), "name='Test'").unwrap();
    fs::write(routes.join("page.zidren"), "<p>Profile</p>").unwrap();
    fs::write(
        routes.join("api/me/api.rs"),
        r#"
        use zidren_actions::{HttpContext, Result};
        pub async fn get(ctx: &HttpContext) -> Result<String> {
            Ok(ctx.require_user().await?.email)
        }
    "#,
    )
    .unwrap();
    let site = zidren::load(root).unwrap();
    assert!(site.routes.iter().any(|r| r == "/api/auth/session"));
    assert!(!site.assets.contains_key("/_zidren/account.js"));
    deploy(root, &["--target", "vercel"], true);
    let source = fs::read_to_string(root.join("dist/vercel/api/index.rs")).unwrap();
    assert!(source.contains("/api/auth/session"));
    assert!(!source.contains("/api/auth/register"));
}
