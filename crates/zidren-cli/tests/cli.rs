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
fn static_build_exports_the_starter_without_a_backend() {
    let tmp = tempdir().unwrap();
    assert!(run(tmp.path(), &["new", "demo"]).status.success());
    let app = tmp.path().join("demo");
    let output = run(&app, &["build", "--static"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let site = app.join("dist/static");
    for file in [
        "index.html",
        "guide/components/index.html",
        "pricing/index.html",
        "404.html",
        "favicon.svg",
    ] {
        assert!(site.join(file).is_file(), "{file}");
    }
    let guide = fs::read_to_string(site.join("guide/start/index.html")).unwrap();
    assert!(guide.contains("Quickstart") && guide.contains("<style>"));
    assert!(!guide.contains("X-Zidren-Navigation"));
}

#[test]
fn static_build_expands_locales_and_dynamic_routes_and_replaces_stale_files() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(
        root,
        "zidren.toml",
        "name='Test'\nrender='server'\n[static]\npaths=['/items/42']",
    );
    write(
        root,
        "app/routes/(shop)/layout.zidren",
        "<main><slot /></main>",
    );
    write(
        root,
        "app/routes/(shop)/items/[id]/page.zidren",
        "<p>{params.id}</p>",
    );
    write(
        root,
        "app/routes/[locale]/page.zidren",
        r#"<zidren:head title={t("title")} /><h1>{t("title")}</h1>"#,
    );
    write(root, "app/locales/en.toml", "title='Books'");
    write(root, "app/locales/ro.toml", "title='Carti'");
    write(root, "public/hello.txt", "hello");
    write(root, "app/global.css", "body { display: grid; }");
    write(root, "dist/keep", "native");
    let args = ["build", "--static"];
    let build = run(root, &args);
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let site = root.join("dist/static");
    let ro = fs::read_to_string(site.join("ro/index.html")).unwrap();
    assert!(ro.contains("lang=\"ro\"") && ro.contains("<title>Carti</title>"));
    assert!(ro.contains("<style>body{display:grid}</style></head>"));
    assert!(!ro.contains("rel=\"stylesheet\""));
    assert!(!ro.contains("<script") && !site.join("_zidren").exists());
    assert!(site.join("en/index.html").exists());
    let item = fs::read_to_string(site.join("items/42/index.html")).unwrap();
    assert!(item.contains("<main") && item.contains(">42</p>"));
    assert_eq!(fs::read_to_string(site.join("hello.txt")).unwrap(), "hello");
    write(
        root,
        "zidren.toml",
        "name='Test'\nstatic.paths=['/items/7']",
    );
    assert!(run(root, &args).status.success());
    assert!(site.join("items/7/index.html").is_file());
    assert!(!site.join("items/42").exists());
    assert_eq!(
        fs::read_to_string(root.join("dist/keep")).unwrap(),
        "native"
    );
}

#[test]
fn static_build_rejects_unsafe_paths_collisions_and_server_features() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let build = || run(root, &["build", "--static"]);
    write(root, "app/routes/[slug]/page.zidren", "{params.slug}");
    write(root, "zidren.toml", "name='Test'");
    assert!(String::from_utf8_lossy(&build().stderr).contains("[slug]"));
    for path in ["/..", "/a/b", "/C:bad", "//host", "/a?b", "/a%2fb"] {
        write(
            root,
            "zidren.toml",
            &format!("name='Test'\nstatic.paths=['{path}']"),
        );
        assert!(!build().status.success(), "{path}");
    }
    write(root, "zidren.toml", "name='Test'\nstatic.paths=['/hello']");
    write(root, "dist/static/keep", "user file");
    assert!(!build().status.success());
    assert_eq!(
        fs::read_to_string(root.join("dist/static/keep")).unwrap(),
        "user file"
    );
    fs::remove_file(root.join("dist/static/keep")).unwrap();
    assert!(build().status.success());
    let page = root.join("dist/static/hello/index.html");
    let original = fs::read(&page).unwrap();
    write(root, "app/routes/[slug]/page.zidren", "{data.missing}");
    assert!(!build().status.success());
    write(root, "app/routes/[slug]/page.zidren", "changed");
    write(root, "public/hello/index.html", "collision");
    assert!(String::from_utf8_lossy(&build().stderr).contains("conflict"));
    write(root, "app/routes/[slug]/server.rs", "pub fn load() {}");
    assert!(String::from_utf8_lossy(&build().stderr).contains("server.rs"));
    assert_eq!(fs::read(page).unwrap(), original);
}
#[test]
fn test_generator_and_discovery_protect_project_files() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(root, "app/routes/page.zidren", "<p>Hello</p>");
    let missing = run(root, &["test"]);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("zidren make test"));
    assert!(!run(root, &["make", "test", "../escape"]).status.success());
    assert!(run(root, &["make", "test", "home"]).status.success());
    let path = root.join("tests/home.rs");
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("TestApp::new()")
    );
    fs::write(&path, "// user test").unwrap();
    assert!(!run(root, &["make", "test", "home"]).status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), "// user test");
    assert!(!run(root, &["test", "--list", "--watch"]).status.success());
}

#[test]
fn auth_is_built_in_and_actions_are_scoped_to_the_template_graph() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(root, "app/routes/page.zidren", "<p>auth.sign_up_email</p>");
    write(
        root,
        "app/components/Signup.zidren",
        "<form action={auth.sign_up_email}></form>",
    );
    assert!(!zidren::has_backend(root).unwrap());
    write(
        root,
        "app/routes/account/layout.zidren",
        "{#if auth.signed_in}{auth.session.user.email}{/if}<slot />",
    );
    write(
        root,
        "app/routes/account/page.zidren",
        "{#each auth.providers as p}{p.name}{/each}",
    );
    write(
        root,
        "app/routes/account/new/page.zidren",
        "{#if !auth.signed_in}<Signup />{/if}",
    );
    assert!(zidren::has_backend(root).unwrap());
    let site = zidren::load(root).unwrap();
    assert!(!site.auth_routes.contains_key("/"));
    assert!(site.auth_routes["/account"].is_empty());
    assert!(site.session_routes.is_empty());
    assert!(site.passkey_routes.is_empty());
    assert_eq!(
        site.auth_routes["/account/new"],
        ["auth.sign_up_email".into()].into()
    );
    write(
        root,
        "app/components/Devices.zidren",
        "{#each auth.sessions as s (s.id)}{s.device}{/each}",
    );
    write(root, "app/routes/devices/page.zidren", "<Devices />");
    write(
        root,
        "app/components/Keys.zidren",
        "{#each auth.passkeys as key (key.id)}{key.name}{/each}<form action={auth.register_passkey}></form>",
    );
    write(root, "app/routes/keys/page.zidren", "<Keys />");
    write(
        root,
        "app/components/Directory.zidren",
        "{#if auth.has_organization}{auth.organization.name}{/if}",
    );
    write(
        root,
        "app/routes/organizations/page.zidren",
        "<Directory />{#each auth.organizations as org}{org.name}{/each}",
    );
    write(
        root,
        "app/routes/switch/page.zidren",
        "{#if auth.has_organization}Choose another organization{/if}",
    );
    write(
        root,
        "app/components/Events.zidren",
        "{#each auth.organization_audit_log as event (event.id)}{event.action}{/each}",
    );
    write(root, "app/routes/audit/page.zidren", "<Events />");
    write(
        root,
        "app/components/Invites.zidren",
        "{#each auth.pending_invitations as invite (invite.id)}{invite.organization_name}{/each}",
    );
    write(root, "app/routes/inbox/page.zidren", "<Invites />");
    write(
        root,
        "app/components/Billing.zidren",
        "{#each stripe.subscriptions as sub (sub.id)}{sub.status}{/each}<form action={stripe.portal}></form>",
    );
    write(root, "app/routes/billing/page.zidren", "<Billing />");
    write(
        root,
        "app/components/Upgrade.zidren",
        r#"{#if payments.has_plan("pro")}Access{/if}"#,
    );
    write(root, "app/routes/plans/page.zidren", "<Upgrade />");
    write(
        root,
        "app/components/Invoices.zidren",
        "{#each stripe.invoices as bill (bill.id)}{bill.status}<form action={stripe.invoice_pdf}></form>{/each}",
    );
    write(root, "app/routes/history/page.zidren", "<Invoices />");
    write(
        root,
        "app/components/Wallet.zidren",
        "<p>{payments.credits}</p>",
    );
    write(root, "app/routes/credits/page.zidren", "<Wallet />");
    let updated = zidren::load(root).unwrap();
    assert_eq!(updated.credit_routes, ["/credits".into()].into());
    assert!(updated.auth_routes["/credits"].is_empty());
    assert_eq!(updated.invoice_routes, ["/history".into()].into());
    assert_eq!(
        updated.auth_routes["/history"],
        ["stripe.invoice_pdf".into()].into()
    );
    assert_eq!(updated.plan_routes, ["/plans".into()].into());
    assert!(updated.auth_routes["/plans"].is_empty());
    assert_eq!(updated.subscription_routes, ["/billing".into()].into());
    assert_eq!(
        updated.auth_routes["/billing"],
        ["stripe.portal".into()].into()
    );
    assert_eq!(updated.invitation_routes, ["/inbox".into()].into());
    assert!(updated.auth_routes["/inbox"].is_empty());
    assert_eq!(updated.organization_audit_routes, ["/audit".into()].into());
    assert_eq!(
        updated.organization_routes,
        [
            ("/organizations".into(), true),
            ("/switch".into(), false),
            ("/audit".into(), false)
        ]
        .into()
    );
    assert_eq!(updated.passkey_routes, ["/keys".into()].into());
    assert_eq!(
        updated.auth_routes["/keys"],
        ["auth.register_passkey".into()].into()
    );
    assert_eq!(updated.session_routes, ["/devices".into()].into());
    assert!(updated.auth_routes["/devices"].is_empty());
    write(
        root,
        "app/routes/page.zidren",
        "<form action={auth.register}></form>",
    );
    assert!(
        zidren::load(root)
            .err()
            .unwrap()
            .to_string()
            .contains("auth.register")
    );
}

#[test]
fn scaffold_checks_and_refuses_to_overwrite() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("demo");
    assert!(run(tmp.path(), &["new", "demo"]).status.success());
    assert!(zidren::config(&root).unwrap().navigation);
    assert!(run(&root, &["check"]).status.success());
    assert!(root.join("public/zidren.svg").is_file());
    assert!(root.join("tests/home.rs").is_file());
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
    write(root, "zidren.toml", "name='Test'\nnavigation=false");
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
fn check_validates_slot_names_across_component_files() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(root, "app/routes/page.zidren", "<Card/>");
    write(
        root,
        "app/components/Card.zidren",
        "<Panel>\n<button slot='action'>Save</button></Panel>",
    );
    write(
        root,
        "app/components/Panel.zidren",
        "<slot name='actions'/>",
    );
    let check = run(root, &["check"]);
    assert!(!check.status.success());
    let message = String::from_utf8_lossy(&check.stderr);
    assert!(
        message.contains("Card.zidren:2:15: Unknown slot 'action' on <Panel>"),
        "{message}"
    );
    write(root, "app/components/Panel.zidren", "<slot name='action'/>");
    assert!(run(root, &["check"]).status.success());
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
fn route_styles_follow_layouts_and_transitive_component_references() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    for (name, source) in [
        (
            "routes/layout",
            "<Nav/><slot/><style>:global(body){margin:0}</style>",
        ),
        ("routes/page", "<p>Home</p><style>.home{color:blue}</style>"),
        (
            "routes/posts/layout",
            "<slot/><style>.posts{color:red}</style>",
        ),
        ("routes/posts/[id]/page", "{#if false}<Card/>{/if}<Card/>"),
        (
            "routes/404",
            "<p>Oops</p><style>.missing{color:gray}</style>",
        ),
        ("components/Nav", "<nav/><style>.nav{color:black}</style>"),
        (
            "components/Card",
            "<Badge/><style>.card{color:purple}</style>",
        ),
        (
            "components/Badge",
            "<span/><style>.badge{color:gold}</style>",
        ),
        (
            "components/Unused",
            "<p/><style>:global(body){margin:200px}</style>",
        ),
    ] {
        write(root, &format!("app/{name}.zidren"), source);
    }
    let site = zidren::load(root).unwrap();
    for css in site.route_styles.values() {
        assert!(css.contains("margin:0") && css.contains(".nav"));
        assert!(!css.contains("200px"));
    }
    let post = &site.route_styles["/posts/[id]"];
    for selector in [".badge", ".posts", ".card"] {
        assert_eq!(post.matches(selector).count(), 1);
    }
    assert!(!post.contains(".missing") && !post.contains(".home"));
    assert!(site.route_styles["404"].contains(".missing"));
    assert!(!site.route_styles["/"].contains(".posts"));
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
#[test]
fn generators_create_editable_files_without_overwriting() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    for args in [
        ["make", "page", "posts/[id]"],
        ["make", "layout", "posts"],
        ["make", "component", "Avatar"],
        ["make", "migration", "posts"],
        ["make", "migration", "comments"],
    ] {
        assert!(run(root, &args).status.success(), "{args:?}");
    }
    assert!(root.join("database/migrations/002_comments.sql").is_file());
    write(root, "database/orm/postgres/003_types.sql", "-- postgres");
    let orm_migration = run(root, &["make", "migration", "books", "--orm"]);
    assert!(orm_migration.status.success());
    assert!(root.join("database/orm/004_books.sql").is_file());
    assert!(run(root, &["check"]).status.success());
    assert!(!run(root, &["make", "page", "../escape"]).status.success());
    assert!(!run(root, &["make", "page", "posts/[id]"]).status.success());
    assert!(root.join("app/components/Avatar.zidren").is_file());
    assert!(!run(root, &["make", "component", "Avatar"]).status.success());
    assert!(
        run(root, &["make", "server", "posts/[id]"])
            .status
            .success()
    );
    assert!(root.join("app/routes/posts/[id]/server.rs").is_file());
}

#[test]
fn jobs_require_a_handler_and_never_overwrite_it() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    assert!(!run(root, &["make", "schedule"]).status.success());
    assert!(!run(root, &["schedule", "list"]).status.success());
    assert!(!run(root, &["worker", "--once"]).status.success());
    assert!(run(root, &["make", "jobs"]).status.success());
    assert!(
        fs::read_to_string(root.join("app/jobs.rs"))
            .unwrap()
            .contains("pub fn handle")
    );
    assert!(!run(root, &["make", "jobs"]).status.success());
    assert!(run(root, &["make", "schedule"]).status.success());
    assert!(
        fs::read_to_string(root.join("app/schedule.rs"))
            .unwrap()
            .contains("pub fn schedule")
    );
    assert!(!run(root, &["make", "schedule"]).status.success());
    assert!(!run(root, &["schedule", "unknown"]).status.success());
}

#[test]
fn api_routes_work_without_pages_and_share_route_validation() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    let generate = ["make", "api", "api/items/[id]"];
    assert!(run(root, &generate).status.success());
    assert!(zidren::has_backend(root).unwrap());
    assert!(!run(root, &generate).status.success());
    assert!(
        !run(root, &["make", "page", "api/items/[id]"])
            .status
            .success()
    );
    assert!(!run(root, &["make", "api", "../escape"]).status.success());
    let site = zidren::load(root).unwrap();
    assert_eq!(site.routes, ["/api/items/[id]"]);
    assert!(site.templates.is_empty() && site.layouts.is_empty());
    write(root, "app/routes/api/items/new/page.zidren", "New");
    assert_eq!(zidren::load(root).unwrap().routes[0], "/api/items/new");
    assert!(
        !run(root, &["make", "api", "api/items/new"])
            .status
            .success()
    );
    write(root, "app/routes/api/items/[slug]/page.zidren", "Conflict");
    assert!(
        zidren::load(root)
            .err()
            .unwrap()
            .to_string()
            .contains("Conflicting")
    );
}

#[test]
fn mail_templates_check_required_metadata_and_reject_browser_behavior() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    write(root, "zidren.toml", "name='Mail'");
    write(root, "app/routes/page.zidren", "<p>Example</p>");
    for invalid in [
        "<p>No subject</p>",
        "<zidren:mail text='missing subject' />",
        "<zidren:mail subject={missing} />",
        r#"<zidren:mail subject="One"/><zidren:mail subject="Two"/>"#,
        r#"<script>let mut n = 0</script><zidren:mail subject="One"/><p>{n}</p>"#,
        r#"<zidren:mail subject="One"/><iframe src="https://example.org"></iframe>"#,
    ] {
        write(root, "app/emails/welcome.zidren", invalid);
        let output = run(root, &["check"]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("app/emails/welcome.zidren"));
    }
}

#[test]
fn mail_generator_preserves_custom_templates() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    write(root, "zidren.toml", "name='Mail'");
    assert!(run(root, &["make", "mail"]).status.success());
    let template = fs::read_to_string(root.join("app/emails/welcome.zidren")).unwrap();
    assert!(template.contains("prop name") && template.contains("<zidren:mail"));
    assert!(
        run(root, &["make", "mail", "order-shipped"])
            .status
            .success()
    );
    assert!(!run(root, &["make", "mail", "../bad"]).status.success());
    write(root, "app/emails/welcome.zidren", "// custom");
    assert!(!run(root, &["make", "mail"]).status.success());
    assert_eq!(
        fs::read_to_string(root.join("app/emails/welcome.zidren")).unwrap(),
        "// custom"
    );
}

#[test]
fn mail_resolves_the_selected_project_and_distinguishes_an_empty_inbox() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let studio = root.join("examples/studio");
    write(&studio, "zidren.toml", "name='Studio'");
    let nested = studio.join("app/routes");
    fs::create_dir_all(&nested).unwrap();
    let empty = run(&nested, &["mail"]);
    assert!(empty.status.success());
    assert!(String::from_utf8_lossy(&empty.stdout).contains("No local emails"));

    let message = format!(".zidren/mail/{}.txt", "a".repeat(64));
    write(&studio, &message, "Studio message");
    for output in [
        run(root, &["mail", "examples/studio"]),
        run(&nested, &["mail"]),
    ] {
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "Studio message"
        );
    }
    let outside = run(root, &["mail"]);
    assert!(!outside.status.success() && outside.stdout.is_empty());
    assert!(String::from_utf8_lossy(&outside.stderr).contains("zidren mail examples/studio"));
    let missing = run(&studio, &["mail", "missing"]);
    assert!(!missing.status.success() && missing.stdout.is_empty());
}

#[test]
fn studio_template_contains_rust_handlers_and_migrations() {
    let tmp = tempdir().unwrap();
    assert!(
        run(tmp.path(), &["new", "studio", "--template", "studio"])
            .status
            .success()
    );
    let root = tmp.path().join("studio");
    let settings = fs::read_to_string(root.join("zidren.toml")).unwrap();
    assert!(!settings.contains("navigation"));
    assert!(zidren::config(&root).unwrap().navigation);
    assert!(zidren::has_backend(&root).unwrap());
    assert!(root.join("database/migrations/001_tasks.sql").is_file());
    assert!(root.join("app/lib.rs").is_file());
    assert!(root.join("app/routes/api/tasks/api.rs").is_file());
    assert!(root.join("app/routes/api/tasks/[id]/api.rs").is_file());
    assert!(root.join("app/routes/account/server.rs").is_file());
    assert!(root.join("app/routes/account/page.zidren").is_file());
    assert!(zidren::load(&root).is_ok());
}

#[test]
fn commands_reject_invalid_calls_before_invoking_cargo() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Typed'");
    write(
        root,
        "app/routes/api/quote/api.rs",
        r#"
        #[derive(Serialize)]
        pub struct Quote { total: i64 }
        pub fn call(_: &Context, seats: i64) -> Result<Quote> { todo!() }
    "#,
    );
    let source = r#"<script>
    let seats = 2
    let price = server("/api/quote")
</script>
<button onclick={() => price.call(seats)}>Go</button>
{price.data.total}"#;
    write(root, "app/routes/page.zidren", source);
    zidren::load(root).unwrap();
    for (from, to, message) in [
        (
            "price.call(seats)",
            "price.call()",
            "Expected price.call(seats)",
        ),
        ("seats = 2", "seats = false", "expects integer, found bool"),
        (
            "price.data.total",
            "price.data.missing",
            "Unknown response field 'missing'",
        ),
        ("/api/quote", "/api/typo", "No API route"),
    ] {
        write(root, "app/routes/page.zidren", &source.replace(from, to));
        for command in ["check", "build"] {
            let result = run(root, &[command]);
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(!result.status.success());
            assert!(
                error.contains("app/routes/page.zidren:") && error.contains(message),
                "{error}"
            );
            assert!(!root.join(".zidren").exists());
        }
    }
}

#[test]
fn http_apps_use_memory_until_persistence_is_requested() {
    use zidren::{StateDriver::*, state_driver};
    let temp = tempdir().unwrap();
    let root = temp.path();
    write(root, "zidren.toml", "name='HTTP'");
    assert!(run(root, &["make", "api", "api/count"]).status.success());
    let driver = || state_driver(root, &zidren::load(root).unwrap());
    assert_eq!(driver().unwrap(), Memory);
    assert!(!zidren::uses_database(root, &zidren::load(root).unwrap()).unwrap());
    let output = run(root, &["db", "migrate"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("without a database"));
    assert!(!root.join(".zidren").exists());
    write(
        root,
        "app/routes/api/count/api.rs",
        "pub fn get(_: &Context) {}",
    );
    assert_eq!(driver().unwrap(), Database);
    write(root, "zidren.toml", "name='HTTP'\nstate='redis'");
    assert_eq!(driver().unwrap(), Redis);
    write(
        root,
        "app/routes/api/count/api.rs",
        "pub fn webhook(_: &Context) {}",
    );
    assert_eq!(driver().unwrap(), Redis);
    assert!(zidren::uses_database(root, &zidren::load(root).unwrap()).unwrap());
    write(
        root,
        "app/routes/api/count/api.rs",
        "pub fn get(_: &HttpContext) {}",
    );
    write(
        root,
        "app/routes/page.zidren",
        "{#if auth.signed_in}Account{/if}",
    );
    assert_eq!(driver().unwrap(), Redis);
    assert!(zidren::uses_database(root, &zidren::load(root).unwrap()).unwrap());
    write(root, "zidren.toml", "name='HTTP'");
    assert_eq!(driver().unwrap(), Database);
    write(root, "app/routes/page.zidren", "<p>Ready</p>");
    write(root, "database/orm/001_demo.sql", "SELECT 1;");
    assert_eq!(driver().unwrap(), Database);
    write(root, "zidren.toml", "name='HTTP'\nstate='memory'");
    assert_eq!(driver().unwrap(), Memory);
    assert!(zidren::uses_database(root, &zidren::load(root).unwrap()).unwrap());
    write(root, "zidren.toml", "name='HTTP'\nstate='invalid'");
    assert!(zidren::config(root).is_err());
}

#[test]
fn route_groups_preserve_physical_layouts_and_reject_collisions() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Group'");
    write(
        root,
        "app/routes/layout.zidren",
        "<header>Root</header><slot />",
    );
    write(
        root,
        "app/routes/(shop)/layout.zidren",
        "<main>Shop<slot /></main>",
    );
    write(
        root,
        "app/routes/(shop)/(public)/items/[id]/page.zidren",
        "<p>{params.id}</p>",
    );
    assert!(
        run(root, &["make", "page", "(other)/help"])
            .status
            .success()
    );
    let site = zidren::load(root).unwrap();
    assert_eq!(site.layouts["/items/[id]"], ["@(shop)", "@"]);
    assert_eq!(site.layouts["/help"], ["@"]);
    write(
        root,
        "app/routes/(other)/items/[slug]/page.zidren",
        "collision",
    );
    assert!(zidren::load(root).is_err());
}

#[test]
fn browser_discovery_filters_without_starting_chromium() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    write(root, "zidren.toml", "name='Browser'");
    write(root, "app/routes/page.zidren", "<p>Ready</p>");
    write(root, "tests/browser/_shared.py", "raise Exception()");
    write(root, "tests/browser/home.py", "raise Exception()");
    let out = run(root, &["test", "--browser", "--list"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "home");
    assert!(!run(root, &["test", "--browser", "other"]).status.success());
}

#[test]
#[ignore = "downloads the official standalone Tailwind CSS compiler on first use"]
fn static_build_compiles_tailwind_from_zidren_sources() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    write(root, "zidren.toml", "name='Test'");
    write(
        root,
        "app/global.css",
        r#"@import "tailwindcss";
@theme { --color-brand: #123456; }"#,
    );
    write(
        root,
        "app/routes/page.zidren",
        r#"<h1 class="text-brand md:flex">Hello</h1>"#,
    );
    let output = run(root, &["build", "--static"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let html = fs::read_to_string(root.join("dist/static/index.html")).unwrap();
    assert!(html.contains(".text-brand{"));
    assert!(html.contains(r#".md\:flex"#));
    assert!(!html.contains("@import"));
    write(
        root,
        "app/global.css",
        "@import 'tailwindcss'; a { @apply unknown-utility; }",
    );
    let output = run(root, &["build", "--static"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown-utility"));
}
