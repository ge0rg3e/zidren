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
fn validate_event_filters_and_modifiers() {
    for (attr, expected) in [
        ("onkeydown:Esc", "Unknown key"),
        ("onkeydown:Enter:Escape", "Unknown key"),
        ("oninput:Enter", "Key filters require"),
        ("onclick|ctrl", "Unsupported modifier"),
        ("onkeyup|once|once", "Duplicate modifier"),
        ("onreset|prevent", "Unsupported modifier"),
        ("onload|once", "Unsupported event"),
    ] {
        let src = format!("<script>let mut n = 0</script><button {attr}={{() => n += 1}}/>");
        assert!(error(&src).contains(expected), "{attr}");
    }
}

#[test]
fn class_directives_reject_invalid_names_and_conditions() {
    for (attr, expected) in [
        ("class:={true}", "Expected class:name"),
        ("class:a:b={true}", "Expected class:name"),
        ("class:b", "binding named 'b'"),
        ("class:active={missing}", "Unknown binding"),
        ("class:active={1}", "boolean condition"),
        ("class:active={[]}", "boolean condition"),
        (r#"class:active="yes""#, "boolean expression"),
        ("class:a={false} class:a={true}", "Duplicate attribute"),
        (
            r#"class="a" CLASS="b" class:c={true}"#,
            "Duplicate attribute",
        ),
    ] {
        let message = error(&format!("<div {attr}></div>"));
        assert!(message.contains(expected), "{message}");
    }
    let sig = Signatures::from([("Card".into(), Default::default())]);
    assert!(compile("page", "<Card class:a={true} />", &sig).is_err());
}

#[test]
fn else_if_requires_a_condition_and_a_single_final_else() {
    for src in [
        "{#if true}A{:else if}B{/if}",
        "{#if true}A{:else if  }B{/if}",
        "{#if false}A{:else iftrue}B{/if}",
        "{#if true}A{:else if true}B",
        "{#if true}A{:else if true}B{:else}C{:else}D{/if}",
        "{#if true}A{:else}B{:else if true}C{/if}",
        "{#each [] as item}{item}{:else if false}B{/each}",
    ] {
        assert!(!error(src).is_empty());
    }
    let message = error("{#if true}A\n{:else if  missing}B{/if}");
    assert!(
        message.contains("page.zidren:2:12: Unknown binding 'missing'"),
        "{message}"
    );
    let deep = format!("{{#if false}}{}{{/if}}", "{:else if false}".repeat(96));
    assert!(error(&deep).contains("too deeply nested"));
}

#[test]
fn each_bindings_are_local_to_the_nonempty_branch() {
    for invalid in [
        "{#each [1] as x, x}{/each}",
        "{#each [1] as x, }{/each}",
        "{#each [1] as x, i, j}{/each}",
        "{#each [1] as x, i}{/each}{i}",
        "{#each [] as x, i}{:else}{x}{/each}",
        "{#each [] as x, i}{:else}{i}{/each}",
        "{#each [] as x}{:else}none{:else}again{/each}",
        "{#each [] as x}{:else}none{/if}",
        "<script>let i = 0</script>{#each [1] as x, i}{/each}",
    ] {
        assert!(!error(invalid).is_empty());
    }
}

#[test]
fn nested_loop_symbols_follow_each_branch() {
    let source = r#"{#each [" as "] as outer, i (outer)}
        {#each [] as inner, j}{j}{:else}{i}{/each}
        {:else}empty{/each}"#;
    let sig = Signatures::new();
    let names = |marker: &str| {
        zidren_compiler::loop_bindings_at("page", source, &sig, source.find(marker).unwrap())
            .into_iter()
            .map(|b| {
                assert!(source[b.start..].starts_with(b.name));
                b.name
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(names("{j}"), ["outer", "i", "inner", "j"]);
    assert_eq!(names("{i}"), ["outer", "i"]);
    assert!(names("empty").is_empty());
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
fn component_defaults_and_shorthand_respect_the_contract() {
    let card = signature(
        "Card",
        "<script>prop title\nprop subtitle = title\nprop active = false;</script>",
    )
    .unwrap();
    assert_eq!(card["title"].default, None);
    assert_eq!(card["subtitle"].default.as_deref(), Some("title"));
    let sig = Signatures::from([("Card".into(), card)]);
    let check = |body: &str| {
        compile(
            "page",
            &format!(r#"<script>let title = "A"</script>{body}"#),
            &sig,
        )
    };
    assert!(check("<Card {title} />").is_ok());
    assert!(check("<Card { title } active subtitle={title} />").is_ok());
    assert!(check("{#each [1,2] as subtitle}<Card {title} {subtitle} />{/each}").is_ok());
    for (body, message) in [
        ("<Card />", "Missing required prop 'title'"),
        ("<Card {title} other />", "Unknown prop 'other'"),
        ("<Card {title} title={title} />", "Duplicate attribute"),
        ("<Card {title} {subtitle} />", "Unknown binding"),
        ("<Card {title.trim()} />", "single binding"),
        ("<input {title} {title} />", "Duplicate attribute"),
    ] {
        assert!(
            check(body).err().unwrap().to_string().contains(message),
            "{body}"
        );
    }
    for src in [
        "<script>prop title = </script>",
        "<script>prop title = title</script>",
        "<script>prop a = b\nprop b</script>",
        "<script>prop title\nprop title = 5</script>",
        "<script>let onclick = 1</script><button {onclick}/>",
        "<script>let srcdoc = 1</script><iframe {srcdoc}/>",
        "<script>let mut value = 0</script><input {value} bind:value={value}/>",
    ] {
        assert!(!error(src).is_empty());
    }
}

#[test]
fn bound_controls_reject_ambiguous_defaults() {
    for src in [
        r#"<script>let mut open = true</script><div bind:open/>"#,
        r#"<script>let mut open = true</script><details open bind:open/>"#,
        r#"<script>let mut mixed = true</script><input type="text" bind:indeterminate={mixed}/>"#,
        r#"<script>let mut value = ""</script><textarea bind:value>Other</textarea>"#,
        r#"<script>let mut value = ""</script><select bind:value value="extra"></select>"#,
        r#"<script>let mut value = []</script><select multiple={query.kind == "all"} bind:value/>"#,
    ] {
        assert!(!error(src).is_empty());
    }
}

#[test]
fn group_bindings_require_a_single_choice_type_and_value() {
    let check = |attrs: &str| {
        compile(
            "page",
            &format!(r#"<script>let mut group = []</script><input bind:group {attrs}/>"#),
            &Signatures::new(),
        )
    };
    assert!(check("type='checkbox' value='team'").is_ok());
    for attrs in [
        "type='checkbox'",
        "value='a'",
        "type='text' value='a'",
        "type={query.kind} value='a'",
        "type='radio' value='a' checked",
        "type='checkbox' value='a' bind:checked={group}",
        "type='checkbox' value='a' bind:value={group}",
        "type='radio' value='a' VALUE='b'",
    ] {
        assert!(check(attrs).is_err(), "{attrs}");
    }
}

#[test]
fn component_bindings_require_a_mutable_prop_and_a_writable_target() {
    let field = signature(
        "Field",
        "<script>prop mut value\nprop label = \"Field\"</script>",
    )
    .unwrap();
    assert!(field["value"].mutable);
    assert!(!field["label"].mutable);
    let sig = Signatures::from([("Field".into(), field)]);
    let check = |body: &str| {
        compile(
            "page",
            &format!("<script>let mut value = 2\nlet fixed = 3</script>{body}"),
            &sig,
        )
    };
    for body in [
        "<Field bind:value />",
        "<Field bind:value={value} />",
        "<Field value={fixed} />",
        "<input bind:value />",
    ] {
        assert!(check(body).is_ok(), "{body}");
    }
    for (body, message) in [
        ("<Field />", "Missing required prop"),
        ("<Field bind:value={fixed}/>", "requires a let mut"),
        ("<Field bind:value={value + 1}/>", "requires a let mut"),
        ("<Field bind:value={missing}/>", "requires a let mut"),
        ("<Field bind:value bind:label={value}/>", "prop mut label"),
        ("<Field bind:value bind:missing={value}/>", "Unknown prop"),
        ("<Field bind:value {value}/>", "Duplicate attribute"),
        ("<Field value={fixed} bind:value/>", "Duplicate attribute"),
        (
            "<Field bind:value bind:value={value}/>",
            "Duplicate attribute",
        ),
        ("<input bind:value {value}/>", "Duplicate binding"),
        ("<div bind:value/>", "Unsupported bind"),
    ] {
        assert!(
            check(body).err().unwrap().to_string().contains(message),
            "{body}"
        );
    }
    assert!(!error("<script>prop value</script><input bind:value/>").is_empty());
}

#[test]
fn named_slots_require_static_names_and_direct_children() {
    let sig = Signatures::from([("Card".into(), Default::default())]);
    for (source, message) in [
        ("<slot name={query.q}/>", "static quoted"),
        ("<slot name='bad name'/>", "Use a name"),
        ("<slot name='default'/>", "omit the name"),
        ("<slot onclick={noop}/>", "Use <slot"),
        ("<slot>Oops", "Expected </slot>"),
        ("<zidren:fragment slot='title'/>", "directly inside"),
        (
            "<Card><div><zidren:fragment slot='title'/></div></Card>",
            "directly inside",
        ),
        ("<Card><zidren:fragment/></Card>", "Expected a slot"),
        (
            "<Card><zidren:fragment slot='a' id='x'/></Card>",
            "only a slot",
        ),
        ("<Card><p slot={query.q}/></Card>", "static quoted"),
        ("<Card><p slot='a' slot='b'/></Card>", "Duplicate slot"),
        (
            "<Card><p slot='a'/><zidren:fragment slot='a'/></Card>",
            "Duplicate slot",
        ),
    ] {
        let err = compile("page", source, &sig).err().unwrap().to_string();
        assert!(err.contains(message), "{source}: {err}");
    }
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

#[test]
fn multipart_actions_are_explicit() {
    for attr in ["multipart", r#"enctype="multipart/form-data""#] {
        let source = format!(
            "<form action={{actions.save}} {attr}><input type=\"file\" /></form><form action={{actions.delete}}></form>"
        );
        let unit = compile("page.zidren", &source, &Signatures::new()).unwrap();
        assert_eq!(unit.uploads.into_iter().collect::<Vec<_>>(), ["save"]);
    }
    assert!(
        error("<form action={auth.sign_in_email} multipart></form>")
            .contains("custom server action")
    );
    assert!(
        error(r#"<form action={actions.save} multipart enctype="text/plain"></form>"#)
            .contains("multipart alone")
    );
}

#[test]
fn hyphenated_attributes_resolve_to_declared_props() {
    let sig = signature("Icon", "<script>prop aria_label</script>").unwrap();
    let signatures = Signatures::from([("Icon".into(), sig)]);
    let check = |src| compile("page", src, &signatures);
    check(r#"<Icon aria-label="Close" />"#).unwrap();
    for (src, message) in [
        ("<Icon aria-label aria_label />", "Duplicate attribute"),
        ("<Icon aria-label data-unknown />", "Unknown prop"),
    ] {
        assert!(check(src).err().unwrap().to_string().contains(message));
    }
}

#[test]
fn html_keywords_use_declared_trailing_underscore_props() {
    let sig = signature("Control", "<script>prop type_\nprop for_</script>").unwrap();
    let signatures = Signatures::from([("Control".into(), sig)]);
    compile(
        "page",
        r#"<Control type="text" for="email" />"#,
        &signatures,
    )
    .unwrap();
    assert!(compile("page", "<Control type type_ for />", &signatures).is_err());
}

#[test]
fn contextmenu_accepts_event_modifiers() {
    compile(
        "page",
        "<script>let mut open = false</script><div oncontextmenu|preventDefault={() => open = true}></div>",
        &Signatures::new(),
    )
    .unwrap();
}

#[test]
fn drag_bindings_require_a_mutable_div_binding() {
    compile(
        "page",
        "<script>let mut size = 50</script><div bind:drag={size}></div>",
        &Signatures::new(),
    )
    .unwrap();
    assert!(
        error("<script>let mut size = 50</script><input bind:drag={size}/>")
            .contains("Unsupported bind:drag")
    );
}

#[test]
fn if_expressions_require_two_single_expressions() {
    compile("page", "{if true { 1 } else { 2 }}", &Signatures::new()).unwrap();
    assert!(error("{if true { 1 }}").contains("Expected else"));
    assert!(error("{if true { 1; 2 } else { 3 }}").contains("one expression"));
}

#[test]
fn focus_groups_accept_static_patterns() {
    for name in ["tabs", "accordion", "listbox"] {
        compile(
            "page",
            &format!(r#"<div focus:group="{name}"></div>"#),
            &Signatures::new(),
        )
        .unwrap();
    }
    assert!(error(r#"<div focus:group="unknown"></div>"#).contains("focus:group"));
}

#[test]
fn copy_targets_require_a_button_and_static_id() {
    compile(
        "page",
        r#"<button copy:target="sample">Copy</button>"#,
        &Signatures::new(),
    )
    .unwrap();
    assert!(error(r#"<div copy:target="sample"></div>"#).contains("button"));
    assert!(error(r#"<button copy:target="two words"></button>"#).contains("whitespace"));
    assert!(error(r#"<button copy:target={params.id}></button>"#).contains("static"));
}
