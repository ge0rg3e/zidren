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
fn text_methods_have_a_fixed_signature() {
    for (input, message) in [
        (r#"{"a".replace("a","b")}"#, "Unknown text method"),
        (r#"{"a".trim(1)}"#, "Expected trim()"),
        (r#"{"a".contains()}"#, "Expected contains(text)"),
        (r#"{"a".contains("b","c")}"#, "Expected contains(text)"),
        (r#"{"a".trim::<i32>()}"#, "Expected trim()"),
        (r#"{"a".ends_with(missing)}"#, "Unknown binding"),
    ] {
        assert!(error(input).contains(message), "{input}");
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

#[test]
fn layout_scripts_are_explicit_static_and_case_insensitive() {
    let sig = Signatures::new();
    for tag in ["script", "sCript", "SCRIPT", "Script"] {
        let src = format!(r#"<slot /><{tag} SRC="/site.js" type="module" DEFER></ScRiPt>"#);
        let unit = compile("app/routes/layout.zidren", &src, &sig).unwrap();
        assert!(
            matches!(unit.ops.last(), Some(zidren_runtime::Op::Script(s, Some(t), true)) if s == "/site.js" && t == "module")
        );
        assert!(compile("page.zidren", &src, &sig).is_err());
        assert!(
            compile(
                "layout.zidren",
                &format!("<slot/><{tag}>run()</{tag}>"),
                &sig
            )
            .is_err()
        );
    }
    for invalid in [
        r#"<script src="/x.js" SRC="/y.js"></script>"#,
        r#"<script src="/x.js" onload="bad"></script>"#,
        r#"<script src="/x.js">bad</script>"#,
        r#"<script src={params.file}></script>"#,
        r#"<script src="//other/x.js"></script>"#,
        r#"<script src="/\other/x.js"></script>"#,
        r#"<script src="javascript:bad"></script>"#,
        r#"<script src="/x.js"/>"#,
    ] {
        assert!(
            compile("layout.zidren", invalid, &sig).is_err(),
            "{invalid}"
        );
    }
}
