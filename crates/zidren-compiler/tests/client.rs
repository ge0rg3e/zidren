use zidren_compiler::{Signatures, compile};
use zidren_runtime::{Params, ParamsData, RenderMode, Renderer, Templates, Value};

#[test]
fn class_directives_merge_once_and_keep_static_checks_on_the_server() {
    let source = r#"<script>
        let mut active = true
        let enabled = false
    </script>
    <div class:active class="card   card pinned" class:pinned={false}
         class:is-ready={data == "private-input"} class:enabled></div>"#;
    let page = compile("page", source, &Signatures::new()).unwrap();
    let templates = Templates::from([("page".into(), page.ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid, RenderMode::Client] {
        let data = ParamsData::from([("data".into(), Value::Text("private-input".into()))]);
        let result = renderer.fragment_in("page", "", &[], data, mode).unwrap();
        if mode != RenderMode::Client {
            assert_eq!(result.html.matches(" class=").count(), 1);
            assert!(
                result
                    .html
                    .contains(r#"class="card pinned active is-ready""#)
            );
        }
        assert!(!result.html.contains("class:"));
        assert!(!format!("{:?}", result.program).contains("private-input"));
        assert_eq!(result.program.is_empty(), mode == RenderMode::Server);
    }
}

#[test]
fn static_classes_escape_attribute_values_and_validate_types() {
    let render = |data: Value| {
        let source = r#"<div class={params.base} class:is-open={data}></div>"#;
        let ops = compile("page", source, &Signatures::new()).unwrap().ops;
        Renderer {
            templates: &Templates::from([("page".into(), ops)]),
            params: &Params::from([("base".into(), r#"a" title="b"#.into())]),
        }
        .fragment_with("page", "", &[], ParamsData::from([("data".into(), data)]))
    };
    let page = render(Value::Bool(true)).unwrap();
    assert!(
        page.html
            .contains(r#"class="a&quot; title=&quot;b is-open""#)
    );
    assert!(page.program.is_empty());
    assert!(render(Value::Num(1)).err().unwrap().contains("boolean"));
}

#[test]
fn static_else_if_stops_at_the_first_match_and_keeps_row_keys() {
    let source = concat!(
        r#"{#each ["a","b","c"] as item, i (item)}"#,
        r#"{#if i == 0}<b>A</b>"#,
        r#"{:else if item == "b"}<b>{#if false}X{:else if true}B{/if}</b>"#,
        r#"{:else if "}" == "}"}<b>C</b>"#,
        r#"{:else if data.missing}unreachable{:else}unused{/if}{/each}"#,
        "{#if false}X{:else if false}Y{/if}",
    );
    let page = compile("page", source, &Signatures::new()).unwrap();
    let templates = Templates::from([("page".into(), page.ops)]);
    let page = Renderer {
        templates: &templates,
        params: &Params::new(),
    }
    .fragment_with("page", "", &[], ParamsData::new())
    .unwrap();
    assert!(page.program.is_empty());
    assert_eq!(page.html.matches("data-zidren-key=").count(), 3);
    for label in [">A</b>", ">B</b>", ">C</b>"] {
        assert!(page.html.contains(label));
    }
    assert!(!page.html.contains(['X', 'Y']) && !page.html.contains("unused"));
}

#[test]
fn each_indexes_restart_per_list_and_empty_branches_see_the_parent() {
    let source = concat!(
        "{#each [[10,20],[],[30]] as group, i (i)}",
        "{#each group as item, j}{i}.{j}={item};{:else}empty {i};{/each}",
        "{:else}no groups{/each}",
        "{#each [] as x}{x.missing}{:else}done{/each}",
    );
    let page = compile("page", source, &Signatures::new()).unwrap();
    let templates = Templates::from([("page".into(), page.ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    assert_eq!(
        renderer.render("page", "").unwrap(),
        "0.0=10;0.1=20;empty 1;2.0=30;done"
    );
}

#[test]
fn text_methods_fold_static_receivers_and_require_text_values() {
    let source = r#"<script>let mut q = "ș"</script>
        <p hidden={!" ȘCOALĂ ".trim().to_lowercase().contains(q)}>Result</p>"#;
    let render = |source| {
        let ops = compile("page", source, &Signatures::new()).unwrap().ops;
        Renderer {
            templates: &Templates::from([("page".into(), ops)]),
            params: &Params::new(),
        }
        .fragment_with("page", "", &[], ParamsData::new())
    };
    let page = render(source).unwrap();
    assert!(!page.html.contains("hidden"));
    let program = format!("{:?}", page.program);
    assert!(program.contains("școală") && program.contains("contains"));
    assert!(!program.contains("to_lowercase") && !program.contains("trim"));
    for source in [
        r#"{true.trim()}"#,
        r#"{"abc".contains(1)}"#,
        r#"{[1].trim()}"#,
    ] {
        let error = render(source).err().expect("Invalid text method accepted");
        assert!(error.contains("Expected text") || error.contains("Expected a text argument"));
    }
}

#[test]
fn checked_options_preserve_types_and_escape_values_on_the_server() {
    let render = |source| {
        let ops = compile("page", source, &Signatures::new()).unwrap().ops;
        Renderer {
            templates: &Templates::from([("page".into(), ops)]),
            params: &Params::new(),
        }
        .fragment_in("page", "", &[], ParamsData::new(), RenderMode::Server)
    };
    let page = render(
        r#"<script>let mut number = 2
        let mut group = ["<team>"]</script>
        <input type="radio" value={2} bind:group={number}/>
        <input type="radio" value="2" bind:group={number}/>
        <input type="checkbox" value="<team>" bind:group/>"#,
    )
    .unwrap();
    assert_eq!(page.html.matches(" checked").count(), 2);
    assert!(page.html.contains("value=\"&lt;team&gt;\" checked"));
    assert!(page.program.is_empty());
    for input in [
        "<script>let mut group = []</script><input type='radio' value={2} bind:group/>",
        "<script>let mut group = true</script><input type='checkbox' value='a' bind:group/>",
        "<script>let mut group = []</script><input type='checkbox' value={[1]} bind:group/>",
    ] {
        assert!(render(input).err().unwrap().contains("bind:group"));
    }
}

#[test]
fn list_methods_and_unicode_lengths_match_template_values() {
    let source = r#"{["one", 2, true].join(" / ")}|{[].is_empty()}|{[1].contains("1")}|{[1].contains(1)}|{"🙂ș".len()}|{"🙂ș".split("").join("-")}|{"a,,b".split(",").len()}"#;
    let render = |source| {
        let ops = compile("page", source, &Signatures::new()).unwrap().ops;
        Renderer {
            templates: &Templates::from([("page".into(), ops)]),
            params: &Params::new(),
        }
        .render("page", "")
    };
    assert_eq!(
        render(source).unwrap(),
        "one / 2 / true|true|false|true|2|🙂-ș|3"
    );
    for source in [
        r#"{"a".join(",")}"#,
        "{[1].join(2)}",
        "{[1].contains([])}",
        "{true.len()}",
        "{[1].split(2)}",
    ] {
        assert!(render(source).is_err(), "{source}");
    }
}

#[test]
fn defaults_are_lazy_and_scoped_to_the_component_instance() {
    let source = r#"<script>
        prop title
        prop label = title.to_uppercase()
        prop amount = 7
        prop active = true
        prop form = "local"
        prop safe = 1 / 0
    </script>{label}|{amount}|{active}|{form}|{safe};"#;
    let sig = Signatures::from([(
        "Card".into(),
        zidren_compiler::signature("Card", source).unwrap(),
    )]);
    let card = compile("Card", source, &sig).unwrap();
    let page = compile(
        "page",
        r#"<Card title="First" safe={1}/><Card title="Other"
        label="" amount={0} active={false} form="passed" safe={2}/>"#,
        &sig,
    )
    .unwrap();
    let templates = Templates::from([("page".into(), page.ops), ("Card".into(), card.ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid] {
        let data = ParamsData::from([
            ("$auth".into(), Value::Bool(true)),
            ("form".into(), Value::Text("inherited".into())),
        ]);
        let fragment = renderer.fragment_in("page", "", &[], data, mode).unwrap();
        assert_eq!(fragment.html, "FIRST|7|true|local|1;|0|false|passed|2;");
        assert!(fragment.program.is_empty());
    }
}

#[test]
fn nested_bindings_share_one_state_and_unbound_instances_own_their_values() {
    let field = r#"<script>prop mut value = 1 / 0</script><input bind:value/><button onclick={() => value += 1}>{value}</button>"#;
    let wrapper = r#"<script>prop mut amount</script><Field bind:value={amount}/>"#;
    let sig = Signatures::from([
        (
            "Field".into(),
            zidren_compiler::signature("Field", field).unwrap(),
        ),
        (
            "Wrapper".into(),
            zidren_compiler::signature("Wrapper", wrapper).unwrap(),
        ),
    ]);
    let page = r#"<script>let mut amount = 7</script><Wrapper bind:amount/><Wrapper bind:amount/><Wrapper amount={amount}/><Wrapper amount={0}/>"#;
    let templates = Templates::from([
        ("page".into(), compile("page", page, &sig).unwrap().ops),
        (
            "Wrapper".into(),
            compile("Wrapper", wrapper, &sig).unwrap().ops,
        ),
        ("Field".into(), compile("Field", field, &sig).unwrap().ops),
    ]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid, RenderMode::Client] {
        let fragment = renderer
            .fragment_in("page", "", &[], ParamsData::new(), mode)
            .unwrap();
        if mode == RenderMode::Server {
            assert!(fragment.program.is_empty());
            assert_eq!(fragment.html.matches("value=\"7\"").count(), 3);
            assert!(fragment.html.contains("value=\"0\""));
            continue;
        }
        let program = fragment.program;
        assert_eq!(program.iter().filter(|op| op[0] == "state").count(), 3);
        assert!(program.iter().all(|op| op[0] != "derive"));
        let inputs = program
            .iter()
            .filter(|op| op[0] == "bind")
            .map(|op| op[2].as_u64().unwrap())
            .collect::<Vec<_>>();
        let clicks = program
            .iter()
            .filter(|op| op[0] == "event")
            .map(|op| op[2][0][0].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(inputs, clicks);
        assert_eq!(inputs.len(), 4);
        assert_eq!(inputs[..2], [0, 0]);
        assert_ne!(inputs[2], 0);
        assert_ne!(inputs[3], 0);
        assert_ne!(inputs[2], inputs[3]);
    }
}

#[test]
fn named_slots_keep_caller_scope_and_only_evaluate_missing_fallbacks() {
    let card = r#"<script>prop title</script>[<slot name="head">{title}</slot>|<slot>Empty</slot>|<slot name="tail">{title}</slot>]"#;
    let frame = r#"<Card title="Frame"><zidren:fragment slot="head"><slot name="heading">{1 / 0}</slot></zidren:fragment><slot /></Card>"#;
    let sig = Signatures::from([
        (
            "Card".into(),
            zidren_compiler::signature("Card", card).unwrap(),
        ),
        ("Frame".into(), Default::default()),
    ]);
    let page = r#"<script>let title = "Caller & Co"</script><Frame><zidren:fragment slot="heading">{title}</zidren:fragment>Body</Frame><Card title="Fallback">
        <zidren:fragment slot="tail"/>
    </Card><Card title="Last"/>"#;
    let templates = Templates::from([
        ("page".into(), compile("page", page, &sig).unwrap().ops),
        ("Card".into(), compile("Card", card, &sig).unwrap().ops),
        ("Frame".into(), compile("Frame", frame, &sig).unwrap().ops),
    ]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid] {
        let fragment = renderer
            .fragment_in("page", "", &[], ParamsData::new(), mode)
            .unwrap();
        assert_eq!(
            fragment.html,
            "[Caller &amp; Co|Body|Frame][Fallback|Empty|][Last|Empty|Last]"
        );
        assert!(fragment.program.is_empty());
    }
}

#[test]
fn nested_keyed_lists_keep_component_state_scoped_to_the_row() {
    let signatures = Signatures::from([("Editor".into(), Default::default())]);
    let page = compile(
        "page.zidren",
        r#"{#each data as group (group)}
              {#each [1, "1"] as item (item)}<Editor/>{/each}
              {#each [1] as item (item)}<Editor/>{/each}
            {/each}"#,
        &signatures,
    )
    .unwrap();
    let editor = compile(
        "Editor.zidren",
        r#"<script>let mut draft = ""</script><input bind:value={draft}/>"#,
        &signatures,
    )
    .unwrap();
    let templates = Templates::from([("page".into(), page.ops), ("Editor".into(), editor.ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    let render = |groups: &[&str], mode| {
        let data = Value::List(groups.iter().map(|s| Value::Text((*s).into())).collect());
        renderer
            .fragment_in(
                "page",
                "",
                &[],
                ParamsData::from([("data".into(), data)]),
                mode,
            )
            .unwrap()
    };
    let keys = |page: &zidren_runtime::Fragment| {
        page.program
            .iter()
            .filter(|op| op[0] == "state")
            .map(|op| op[1].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let first = render(&["a", "b"], RenderMode::Hybrid);
    let second = render(&["b", "a"], RenderMode::Client);
    let mut before = keys(&first);
    assert_eq!(
        before
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        6
    );
    before.rotate_left(3);
    assert_eq!(before, keys(&second));
    assert_eq!(first.html.matches("data-zidren-key=").count(), 6);
    let server = render(&["a"], RenderMode::Server);
    assert!(server.program.is_empty() && !server.html.contains("data-zidren-key"));
    let escaped = render(&["\"><script>"], RenderMode::Hybrid);
    assert!(!escaped.html.contains("<script>"));
}

#[test]
fn each_keys_are_unique_immutable_strings_or_integers() {
    for (source, error) in [
        ("{#each [1,1] as n (n)}<i/>{/each}", "Duplicate key"),
        ("{#each [true] as n (n)}<i/>{/each}", "string or integer"),
        (
            "<script>let mut x = 1</script>{#each [1] as n (x+n)}<i/>{/each}",
            "immutable key",
        ),
    ] {
        let ops = compile("page", source, &Signatures::new()).unwrap().ops;
        let templates = Templates::from([("page".into(), ops)]);
        let renderer = Renderer {
            templates: &templates,
            params: &Params::new(),
        };
        assert!(renderer.render("page", "").unwrap_err().contains(error));
    }
    let sig = Signatures::new();
    assert!(
        compile(
            "page",
            r#"{#each ["a as b"] as n (n + " as x")}{n}{/each}"#,
            &sig
        )
        .is_ok()
    );
    for key in ["()", "(missing)", "(n", "(n) extra"] {
        let source = format!("{{#each [1] as n {key}}}{{n}}{{/each}}");
        assert!(compile("page", &source, &sig).is_err());
    }
}

#[test]
fn metadata_is_escaped_and_separate_from_markup() {
    let ops = compile("page.zidren", r#"<zidren:head title={params.name} description='A "quote" & more' markdown="/doc.md?x=1&y=2" /><main />"#, &Signatures::new()).unwrap().ops;
    let templates = Templates::from([("page".into(), ops)]);
    let params = Params::from([("name".into(), "</title><script>".into())]);
    let page = Renderer {
        templates: &templates,
        params: &params,
    }
    .fragment_with("page", "", &[], ParamsData::new())
    .unwrap();
    assert_eq!(
        page.metadata("fallback"),
        r#"<title>&lt;/title&gt;&lt;script&gt;</title><meta name="description" content="A &quot;quote&quot; &amp; more"><link rel="alternate" type="text/markdown" href="/doc.md?x=1&amp;y=2">"#
    );
    assert!(!page.html.contains("zidren:head"));
    assert_eq!(
        zidren_runtime::Fragment::default().metadata("A & B"),
        "<title>A &amp; B</title>"
    );
    for bad in [
        r#"<zidren:head markdown="javascript:bad"/>"#,
        r#"<zidren:head title="a" title="b"/>"#,
        "<zidren:head/><zidren:head/>",
        "<main><zidren:head/></main>",
    ] {
        assert!(compile("page.zidren", bad, &Signatures::new()).is_err());
    }
}

#[test]
fn action_forms_work_without_local_state_or_client_scripting() {
    let ops = compile(
        "page",
        r#"<form action={actions.save}><button>Save</button></form>"#,
        &Signatures::new(),
    )
    .unwrap()
    .ops;
    let templates = Templates::from([("page".into(), ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    let form = Value::Object(ParamsData::from([(
        "csrf".into(),
        Value::Text("token".into()),
    )]));
    let data = ParamsData::from([("form".into(), form)]);
    let fragment = renderer
        .fragment_with("page", "", &[], data.clone())
        .unwrap();
    assert!(fragment.program.is_empty());
    assert!(!fragment.html.contains("<script"));
    assert!(fragment.html.contains(r#"method="post""#));
    assert!(fragment.html.contains(r#"data-zidren-action="save""#));
    assert!(fragment.html.contains(r#"name="_csrf" value="token""#));
    let page = renderer.document_with("page", "", &[], data).unwrap();
    assert!(page.contains("X-Zidren-Action"));
    assert!(
        compile(
            "page",
            r#"<form data-zidren-action="fake"></form>"#,
            &Signatures::new()
        )
        .is_err()
    );
}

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

#[test]
fn boundary_discards_failed_markup_and_bindings() {
    let source = r#"<script>let mut n = 1</script>before{#boundary}<b>{n}</b>{data.missing}{:catch}failed{/boundary}after"#;
    let page = compile("page", source, &Signatures::new()).unwrap();
    let templates = Templates::from([("page".into(), page.ops)]);
    let renderer = Renderer {
        templates: &templates,
        params: &Params::new(),
    };
    for mode in [RenderMode::Server, RenderMode::Hybrid] {
        let result = renderer
            .fragment_in("page", "", &[], ParamsData::new(), mode)
            .unwrap();
        assert_eq!(result.html, "beforefailedafter");
        assert!(!format!("{:?}", result.program).contains("watch"));
    }
    assert!(compile("page", "{#boundary}oops{/boundary}", &Signatures::new()).is_err());
}
