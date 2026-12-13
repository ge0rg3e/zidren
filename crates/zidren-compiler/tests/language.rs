use zidren_compiler::{Signatures, compile, scope, signature};

fn error(src: &str) -> String {
    compile("page.zidren", src, &Signatures::new())
        .err()
        .expect("Invalid source accepted")
        .to_string()
}

#[test]
fn diagnostic_locations_are_unicode_aware() {
    assert!(error("<main>\n  Ă{missing}\n</main>").contains("page.zidren:2:5: Unknown binding"));
    assert!(error("<div>\n</p>").contains("page.zidren:2:1: Expected </div>"));
}
#[test]
fn rejects_broken_templates() {
    for src in [
        "<div>",
        "<style>.foo {</style>",
        "{#if true}yes",
        "<Missing/>",
        "{unknown}",
        "<script>let x = 1",
        "{#each [1] as x}{x}{/each}{x}",
        "{do_something()}",
        "<a onclick=\"x()\"/>",
    ] {
        assert!(!error(src).is_empty());
    }
}
#[test]
fn style_is_local_unless_marked_global() {
    let unit=compile("demo","<p>Text</p><style>p, a:hover {color:red} @media (max-width: 600px) { :global(body) {margin:0} }</style>",&Signatures::new()).unwrap();
    let attr = scope("demo");
    assert!(unit.css.contains(&format!("p[{attr}],a[{attr}]:hover")));
    assert!(unit.css.contains("body{margin:0}"));
    assert_ne!(scope("demo"), scope("other"))
}
#[test]
fn component_contract() {
    let card = signature("Card", "<script>\nprop title\n</script>").unwrap();
    let sig = Signatures::from([("Card".into(), card)]);
    assert!(compile("page", "<Card title=\"Yes\"/>", &sig).is_ok());
    assert!(compile("page", "<Card />", &sig).is_err());
    assert!(compile("page", "<Card title=\"Yes\" bad/>", &sig).is_err());
}
