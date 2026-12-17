use zidren_compiler::{Signatures, compile};
use zidren_runtime::{Op, Params, ParamsData, RenderMode, Renderer, Templates};

#[test]
fn polling_follows_the_resource_in_both_build_modes() {
    let source = r#"<script>
        let id = 1
        let jobs = resource("/api/jobs", {poll: 1000})
        let item = resource("/api/jobs/{id}", {poll: 5000, debounce: 100})
    </script>"#;
    let ops = compile("page", source, &Signatures::new()).unwrap().ops;
    let code = zidren_compiler::codegen::emit(&ops);
    assert_eq!(code.matches("Op::Poll(").count(), 2);
    assert!(matches!(ops.last(),Some(Op::Poll(name,5000)) if name=="item"));
}

#[test]
fn endpoint_calls_run_get_on_mount_and_writes_only_in_handlers() {
    let page = r#"<script>
        let id = 42
        let title = "Draft"
        let users = http("api").get()
        let post = http("/posts/{id}")
        fn save() { http("https://example.org/items/{id}").patch({ title }) }
    </script>
    <button onclick={() => post.put({ title }, { timeout: 500 })}>Save</button>
    <button onclick={() => http("api").get()}>Reload</button>
    <button onclick={save}>Patch</button>
    {#await users}{:then rows}{rows.len()}{/await}"#;
    let ops = compile("page", page, &Signatures::new()).unwrap().ops;
    let code = zidren_compiler::codegen::emit(&ops);
    assert!(code.contains("\"/api\"") && code.contains("on_mount"));
    let templates = Templates::from([("page".into(), ops)]);
    Renderer {
        templates: &templates,
        params: &Params::new(),
    }
    .fragment_in("page", "", &[], ParamsData::new(), RenderMode::Client)
    .unwrap();
    for expr in [
        r#"http("api").post({})"#,
        r#"http("api").delete()"#,
        r#"http().get()"#,
        r#"http("javascript:alert(1)").get()"#,
        r#"http("api/{missing}").get()"#,
        r#"http("//example.org").get()"#,
    ] {
        let source = format!("<script>let api = {expr}</script>");
        assert!(
            compile("page", &source, &Signatures::new()).is_err(),
            "{expr}"
        );
    }
}

#[test]
fn http_methods_accept_multiline_objects_and_local_or_external_paths() {
    let source = r#"<script>
        let api = http("https://example.org/v1/")
        let local = http()
        let id = 23
        let title = "Draft"
        fn save() {
            api.patch("/posts/{id}", {
                title, visible: true, "note": "Hello; world"
            }, { headers: { "X-App": "Demo" }, timeout: 5000 })
        }
    </script>
    <button onclick={save}>Patch</button>
    <button onclick={() => local.get("/api/posts")}>Read</button>
    <button onclick={() => local.post("/api/posts", { title })}>Create</button>
    <button onclick={() => api.put("/posts/{id}", { title: title.trim() })}>Replace</button>
    <button onclick={() => api.delete("/posts/{id}")}>Delete</button>
    {#await api}Pending{:then result}{result.title}{:catch error}{error.message}{/await}"#;
    let ops = compile("page", source, &Signatures::new()).unwrap().ops;
    let code = zidren_compiler::codegen::emit(&ops);
    assert!(code.contains("https://example.org/v1/posts/{id}"));
    let templates = Templates::from([("page".into(), ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid, RenderMode::Client] {
        let page = renderer
            .fragment_in("page", "", &[], ParamsData::new(), mode)
            .unwrap();
        assert!(!page.html.contains("Pending"));
        assert_eq!(page.program.is_empty(), mode == RenderMode::Server);
    }
}

#[test]
fn http_rejects_invalid_origins_fields_and_managed_headers() {
    for expr in [
        r#"api.get("//example.org")"#,
        r#"api.get("http://example.org")"#,
        r#"api.get("https://user:pass@example.org")"#,
        r#"api.get("https://{id}.example.org/")"#,
        r#"api.get("https://example.org/#fragment")"#,
        r#"api.get("/api/%2e%2e/example")"#,
        r#"api.get("/%5fzidren/csrf")"#,
        r#"api.get("/api/{missing}")"#,
        r#"api.get("/api", {timeout: 0})"#,
        r#"api.get("/api", {headers: {"cOoKiE": "secret"}})"#,
        r#"api.get("/api", {headers: {"X-Zidren-CSRF": "token"}})"#,
        r#"api.get("/api", {headers: {"X-Key": "x", "x-key": "y"}})"#,
        r#"api.post("/api", { id, id })"#,
        r#"api.post("/api", { missing })"#,
        r#"api.post("/api", { "$url": "/other" })"#,
        r#"api.trace("/api")"#,
    ] {
        let page = format!("<script>let api = http()\nlet id = 1\nfn send() {{ {expr} }}</script>");
        assert!(
            compile("page", &page, &Signatures::new()).is_err(),
            "{expr}"
        );
    }
}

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
        r#"resource("/api", {poll: 999})"#,
        r#"resource("/api", {poll: 2147483648})"#,
        r#"resource("/api", {poll: 1000, poll: 1000})"#,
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

#[test]
fn realtime_bindings_have_fixed_local_paths_and_only_sockets_can_send() {
    let source = r#"<script>
      let chat = websocket("/socket")
      let feed = sse("/feed")
      let mut message = ""
    </script>
    <button onclick={() => chat.send(message)} disabled={!chat.connected}>Send</button>
    <p>{feed.data}</p>"#;
    let unit = compile("page", source, &Signatures::new()).unwrap();
    let code = zidren_compiler::codegen::emit(&unit.ops);
    assert_eq!(code.matches("Op::Live(").count(), 2);
    for invalid in [
        source.replace("chat.send", "feed.send"),
        source.replace("chat.send", "chat.load"),
        source.replace("/socket", "//other.test/socket"),
        source.replace("/feed", "/_zidren/events"),
        source.replace("let chat", "let mut chat"),
    ] {
        assert!(
            compile("page", &invalid, &Signatures::new()).is_err(),
            "{invalid}"
        );
    }
}
