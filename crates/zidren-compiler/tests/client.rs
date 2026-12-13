use zidren_compiler::{Signatures, compile};
use zidren_runtime::{Params, Renderer, Templates};

#[test]
fn interactive_templates_keep_request_data_out_of_code() {
    let unit = compile(
        "page",
        r#"<script>
    let mut name = params.name
    let mut count = 2
    let total = derived(count * 3)
    fn add() { count += 1 }
    </script><input bind:value={name}/><button onclick={add}>{total}</button>"#,
        &Signatures::new(),
    )
    .unwrap();
    let templates = Templates::from([("page".into(), unit.ops)]);
    let params = Params::from([("name".into(), "</script><div>".into())]);
    let html = Renderer {
        templates: &templates,
        params: &params,
    }
    .render("page", "")
    .unwrap();
    assert_eq!(html.matches("</script>").count(), 1);
    assert!(html.contains(">6</z-text>"));
    assert!(html.contains("&lt;/script&gt;"));
    assert!(html.contains("addEventListener"));
}
#[test]
fn static_routes_emit_no_client_module() {
    let ops = compile("page", "<p>{2+2}</p>", &Signatures::new())
        .unwrap()
        .ops;
    let templates = Templates::from([("page".into(), ops)]);
    let html = Renderer {
        templates: &templates,
        params: &Params::new(),
    }
    .render("page", "")
    .unwrap();
    assert!(!html.contains("<script"));
}
#[test]
fn writes_require_mutable_state() {
    for s in [
        "<input bind:value={q}/>",
        "<script>let n = 1</script><button onclick={() => n += 1}/>",
        "<button onclick={missing}/>",
    ] {
        assert!(compile("page", s, &Signatures::new()).is_err())
    }
}
