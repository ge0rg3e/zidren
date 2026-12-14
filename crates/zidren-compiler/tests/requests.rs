use zidren_compiler::{Signatures, compile};
use zidren_runtime::{Op, Params, ParamsData, RenderMode, Renderer, Templates};

#[test]
fn dynamic_get_tracks_bindings_and_preserves_static_syntax() {
    let source = r#"<script>
    let mut term = ""
    let page = 2
    let books = resource("/api/books?q={term}&page={page}", {
      debounce: 250,
      cache: 60,
    })
    let fixed = resource("/api/tags", 15)
    </script>"#;
    let ops = compile("page", source, &Signatures::new()).unwrap().ops;
    assert!(matches!(&ops[3], Op::Resource(_, _, false, 15)));
    let templates = Templates::from([("page".into(), ops)]);
    let result = Renderer {
        templates: &templates,
        params: &Params::new(),
    }
    .fragment_in("page", "", &[], ParamsData::new(), RenderMode::Hybrid)
    .unwrap();
    let resource = &result.program[1];
    assert_eq!(resource[0], "resource");
    assert_eq!(resource[4], 60);
    assert_eq!(resource[5], 250);
    assert_eq!(resource[6][0][0], "ref");
    assert_eq!(resource[6][1][1], 2);
}

#[test]
fn malformed_resources_are_rejected_at_compile_time() {
    for call in [
        r#"resource("https://example.com")"#,
        r#"resource("//example.com")"#,
        r#"resource("/_zidren/events")"#,
        r#"resource("/{term}/people")"#,
        r#"resource("/api?q={term")"#,
        r#"resource("/api?q={missing}")"#,
        r#"resource("/api?q={term.trim()}")"#,
        r#"resource("/api", {cache: -1})"#,
        r#"resource("/api", {debounce: 2147483648})"#,
        r#"resource("/api", {cache: 1, cache: 2})"#,
        r#"resource("/api", {delay: 100})"#,
        r#"server("/api/{term}")"#,
    ] {
        let source = format!("<script>let term = 0\nlet results = {call}</script>");
        assert!(
            compile("page", &source, &Signatures::new()).is_err(),
            "{call}"
        );
    }
}
