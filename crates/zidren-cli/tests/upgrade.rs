use std::{fs, path::Path, process::Command};

fn upgrade(root: &Path, args: &[&str], ok: bool) {
    let out = Command::new(env!("CARGO_BIN_EXE_zidren"))
        .current_dir(root)
        .arg("upgrade")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), ok, "{out:?}");
}

#[test]
fn upgrade_preserves_configuration_and_refuses_to_lose_edits() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    upgrade(root, &["--check"], false);
    fs::create_dir_all(root.join("app/routes")).unwrap();
    let page = root.join("app/routes/page.zidren");
    fs::write(&page, "<main>Home</main>").unwrap();
    let config = root.join("zidren.toml");
    let old = "# demo\r\nname='Test'\r\n[format]\r\nindent=4\r\n";
    fs::write(&config, old).unwrap();
    upgrade(root, &["--check"], false);
    upgrade(root, &["--dry-run", "--from", "0.2.0"], true);
    assert!(!root.join(".zidren").exists());
    assert_eq!(fs::read_to_string(&config).unwrap(), old);
    upgrade(root, &["--from", "0.2.0"], true);
    let next = fs::read_to_string(&config).unwrap();
    assert!(
        next.contains("navigation = false\r\n")
            && next.contains("# demo")
            && next.contains("indent=4"),
        "{next}"
    );
    upgrade(root, &["--check"], true);
    upgrade(root, &[], true);
    fs::write(&config, format!("{next}# edited")).unwrap();
    upgrade(root, &["--rollback"], false);
    fs::write(&config, next).unwrap();
    upgrade(root, &["--rollback"], true);
    assert_eq!(fs::read_to_string(&config).unwrap(), old);
    fs::write(&page, "{missing}").unwrap();
    upgrade(root, &[], false);
    assert_eq!(fs::read_to_string(&config).unwrap(), old);
    fs::write(&page, "<main>Home</main>").unwrap();
    for bad in ["99.0.0", "invalid", "0.1.0"] {
        fs::write(&config, format!("name='Test'\nzidren_version='{bad}'")).unwrap();
        upgrade(root, &[], false);
    }
    fs::write(
        &config,
        "name='Test'\nzidren_version='0.2.0' # pin\nnavigation=true",
    )
    .unwrap();
    upgrade(root, &["--version", "99.0.0"], false);
    upgrade(root, &[], true);
    assert!(zidren::config(root).unwrap().navigation);
    assert!(fs::read_to_string(config).unwrap().contains("# pin"));
}

#[test]
fn cli_checkout_version_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    upgrade(root, &["--cli", ".", "--check"], true);
    upgrade(
        root,
        &["--cli", ".", "--dry-run", "--version", "99.0.0"],
        false,
    );
}

#[cfg(windows)]
#[test]
fn installed_cli_can_replace_itself_on_windows() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = root.join("crates/zidren-cli/src");
    fs::create_dir_all(&source).unwrap();
    fs::write(root.join("Cargo.toml"), format!(
        "[workspace]\nmembers=['crates/zidren-cli']\nresolver='3'\n[workspace.package]\nversion='{}'\n",
        env!("CARGO_PKG_VERSION")
    )).unwrap();
    fs::write(
        root.join("crates/zidren-cli/Cargo.toml"),
        "[package]\nname='zidren'\nversion.workspace=true\nedition='2024'\n",
    )
    .unwrap();
    fs::write(
        source.join("main.rs"),
        "fn main() { println!(\"updated\"); }",
    )
    .unwrap();
    assert!(
        Command::new("cargo")
            .current_dir(root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap()
            .success()
    );
    fs::create_dir(root.join("bin")).unwrap();
    let exe = root.join("bin/zidren.exe");
    fs::copy(env!("CARGO_BIN_EXE_zidren"), &exe).unwrap();
    let result = Command::new(&exe)
        .current_dir(root)
        .env("CARGO_INSTALL_ROOT", root)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .env("CARGO_NET_OFFLINE", "true")
        .args(["upgrade", "--cli", "."])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert!(root.join("bin/zidren.exe.previous").is_file());
    assert_eq!(
        String::from_utf8(Command::new(exe).output().unwrap().stdout)
            .unwrap()
            .trim(),
        "updated"
    );
}

#[test]
fn cli_uses_the_registry_without_a_checkout() {
    // Serve a tiny package from a private Cargo home. No network or global installation.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = root.join("source");
    fs::create_dir_all(source.join("src")).unwrap();
    fs::write(
        source.join("Cargo.toml"),
        "[workspace]\n[package]\nname='zidren'\nversion='99.0.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(
        source.join("src/main.rs"),
        r#"fn main() { println!("installed"); }"#,
    )
    .unwrap();
    let mut cargo = Command::new("cargo");
    let result = cargo
        .current_dir(&source)
        .env("CARGO_HOME", root)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .args(["package", "--workspace", "--no-verify", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    use sha2::{Digest, Sha256};
    let registry = root.join("target/package");
    let index = registry.join("index/zi/dr");
    fs::create_dir_all(&index).unwrap();
    let checksum = Sha256::digest(fs::read(registry.join("zidren-99.0.0.crate")).unwrap());
    fs::write(index.join("zidren"),format!(
        r#"{{"name":"zidren","vers":"99.0.0","deps":[],"cksum":"{checksum:x}","features":{{}},"yanked":false}}"#
    )).unwrap();
    fs::write(
        root.join("config.toml"),
        format!(
            "[source.crates-io]\nreplace-with='fixture'\n[source.fixture]\nlocal-registry='{}'\n",
            registry.display()
        ),
    )
    .unwrap();
    let exe = root
        .join("bin")
        .join(format!("zidren{}", std::env::consts::EXE_SUFFIX));
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_zidren"))
            .current_dir(root)
            .env("CARGO_HOME", root)
            .env("CARGO_INSTALL_ROOT", root)
            .env("CARGO_TARGET_DIR", root.join("build"))
            .env("CARGO_NET_OFFLINE", "true")
            .args(["upgrade", "--cli"])
            .args(args)
            .output()
            .unwrap()
    };
    let check = run(&["--check"]);
    assert!(!check.status.success());
    assert!(
        String::from_utf8_lossy(&check.stderr).contains("upgrade available"),
        "{check:?}"
    );
    let preview = run(&["--version", "99.0.0", "--dry-run"]);
    assert!(preview.status.success(), "{preview:?}");
    assert!(!exe.exists());
    let install = run(&[]);
    assert!(install.status.success(), "{install:?}");
    assert_eq!(
        String::from_utf8(Command::new(exe).output().unwrap().stdout)
            .unwrap()
            .trim(),
        "installed"
    );
}
