use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;
fn run(path: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zidren"))
        .current_dir(path)
        .args(args)
        .output()
        .unwrap()
}
fn write(root: &Path, name: &str, text: &str) {
    let file = root.join(name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}
#[test]
fn scaffold_checks_and_refuses_to_overwrite() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("demo");
    assert!(run(tmp.path(), &["new", "demo"]).status.success());
    assert!(run(&root, &["check"]).status.success());
    assert!(root.join("public/zidren.svg").is_file());
    write(
        &root,
        "app/routes/page.zidren",
        "<article>{mistake}</article>",
    );
    assert!(!run(tmp.path(), &["new", "demo"]).status.success());
    let check = run(&root, &["check"]);
    assert!(!check.status.success());
    assert!(String::from_utf8_lossy(&check.stderr).contains("page.zidren:1:11"));
}
#[test]
fn layouts_components_and_dynamic_data() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(root, "app/routes/layout.zidren", "A<slot/>B");
    write(root, "app/routes/posts/layout.zidren", "C<slot/>D");
    write(
        root,
        "app/components/Card.zidren",
        "<script>prop label</script>({label}:<slot/>)",
    );
    write(
        root,
        "app/routes/posts/[id]/page.zidren",
        r#"<script>
    let items = [1,2,3]
    let name = "ID " + params.id
</script>{#if 2 * 3 == 6}<Card label={name}>{#each items as item}{item + 1}{/each}</Card>{:else}Oops{/if}"#,
    );
    let site = zidren::load(root).unwrap();
    let page = site
        .render("/posts/[id]", &[("id".into(), "<&>".into())].into())
        .unwrap();
    assert_eq!(page, "AC(ID &lt;&amp;&gt;:234)DB");
}
#[test]
fn cycles_and_ambiguous_routes_are_rejected() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(root, "app/routes/[id]/page.zidren", "<Card/>");
    write(root, "app/components/Card.zidren", "<Card/>");
    assert!(
        zidren::load(root)
            .err()
            .unwrap()
            .to_string()
            .contains("Circular")
    );
    write(root, "app/components/Card.zidren", "ok");
    write(root, "app/routes/[slug]/page.zidren", "test");
    assert!(
        zidren::load(root)
            .err()
            .unwrap()
            .to_string()
            .contains("Conflicting")
    );
}
#[test]
fn runtime_errors_use_custom_error_template() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(root, "app/routes/page.zidren", "{1/0}");
    write(root, "app/routes/500.zidren", "Custom failure");
    let site = zidren::load(root).unwrap();
    assert_eq!(site.page(&"/".parse().unwrap(), false).status(), 500);
    assert_eq!(site.page(&"/missing".parse().unwrap(), false).status(), 404);
}
