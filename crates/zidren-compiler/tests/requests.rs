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

#[test]
fn await_defers_record_fields_until_a_response_exists() {
    let source = r#"<script>let people = resource("/api/people")</script>
    {#await people}
      <p>Loading</p>
    {:then data}
      {#each data.items as user (user.id)}
        <b>{user.name}</b>
      {:else}
        <p>Empty</p>
      {/each}
    {:catch error}
      <p>{error.message} {error.status}</p>
    {/await}"#;
    let ops = compile("page", source, &Signatures::new()).unwrap().ops;
    let templates = Templates::from([("page".into(), ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid, RenderMode::Client] {
        let page = renderer
            .fragment_in("page", "", &[], ParamsData::new(), mode)
            .unwrap();
        assert_eq!(page.html.contains("Loading"), mode != RenderMode::Client);
        assert!(!page.html.contains("Empty"));
        assert_eq!(page.program.is_empty(), mode == RenderMode::Server);
    }
}

#[test]
fn await_names_are_scoped_and_branches_are_ordered() {
    let prefix = r#"<script>let users = resource("/api/users")</script>"#;
    for block in [
        "{#await missing}{:then rows}{/await}",
        "{#await users}{/await}",
        "{#await users}{:catch error}{:then rows}{/await}",
        "{#await users}{:then rows}{:then again}{/await}",
        "{#await users}{:then users}{/await}",
        "{#await users}{:then rows}{:catch error}{rows}{/await}",
        "{#await users}{:then rows}{:catch error}{/await}{error}",
        "{#await users}{:thenx}{/await}",
    ] {
        assert!(
            compile("page", &format!("{prefix}{block}"), &Signatures::new()).is_err(),
            "{block}"
        );
    }
    let source = format!(
        "{prefix}{{#await users}}{{:then rows}}{{rows}}{{:catch err}}{{err.message}}{{/await}}"
    );
    let sig = Signatures::new();
    let at = source.find("{err.message}").unwrap();
    let locals = zidren_compiler::loop_bindings_at("page", &source, &sig, at);
    assert_eq!(locals.len(), 1);
    assert_eq!(locals[0].name, "err");
}
