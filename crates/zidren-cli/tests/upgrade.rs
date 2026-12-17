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
