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
