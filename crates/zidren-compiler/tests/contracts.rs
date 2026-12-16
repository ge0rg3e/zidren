use zidren_compiler::{Contracts, Signatures, compile_with_contracts, response_fields};

const API: &str = r#"
#[derive(serde::Serialize)]
#[serde(rename_all="camelCase")]
pub struct Quote {
    grand_total: i64,
    #[serde(rename="currency")] code: String,
    #[serde(skip)] internal: bool,
    rows: Vec<Line>,
}
#[derive(Serialize)]
struct Line { label: String, units: i64 }

pub fn call(_: &Context, seats: i64, currency: String, trial: bool, tags: Vec<String>) -> Result<Quote> {
    todo!()
}
"#;
const PAGE: &str = r#"<script>
    let mut seats = store("seats", 3)
    let currency = derived(query.currency.trim())
    let trial = seats > 2
    let tags = ["web","mobile"]
    let quote = server("/api/quote")
    fn send() { quote.call(currency, trial, seats, tags) }
</script>
<button onclick={send}>Quote</button>
{#await quote}
    Loading
{:then result}
    {result.currency}
    {#each result.rows as line}
       {line.label} {line.units}
    {/each}
{:catch problem}
    {problem.message}
{/await}
{quote.data.grandTotal}"#;

fn contracts() -> Contracts {
    let mut index = Contracts::default();
    index.insert("/api/quote", API).unwrap();
    index
}

fn check(index: &Contracts, page: &str) -> Result<(), String> {
    compile_with_contracts("page.zidren", page, &Signatures::new(), index)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn matches_named_arguments_in_any_order_and_tracks_local_types() {
    let index = contracts();
    check(&index, PAGE).unwrap();
    for (from, to, reason) in [
        (
            "currency, trial, seats, tags",
            "seats, tags",
            "Expected quote.call(seats, currency, trial, tags)",
        ),
        (
            "currency, trial, seats, tags",
            "currency, trial, seats, tags, quote",
            "Expected quote.call",
        ),
        (
            "currency, trial, seats, tags",
            "currency, trial, seats, quote",
            "Expected quote.call",
        ),
        (
            "store(\"seats\", 3)",
            "\"three\"",
            "expects integer, found String",
        ),
        (
            "query.currency.trim()",
            "true",
            "expects String, found bool",
        ),
        ("seats > 2", "seats + 2", "expects bool, found integer"),
        (
            "[\"web\",\"mobile\"]",
            "[1,2]",
            "expects Vec<String>, found Vec<integer>",
        ),
        (
            "grandTotal",
            "grand_total",
            "Unknown response field 'grand_total'",
        ),
        (
            "result.currency",
            "result.code",
            "Unknown response field 'code'",
        ),
        (
            "result.currency",
            "result.internal",
            "Unknown response field 'internal'",
        ),
        ("line.units", "line.count", "Unknown response field 'count'"),
        (
            "problem.message",
            "problem.msg",
            "Unknown response field 'msg'",
        ),
        (
            "quote.data.grandTotal",
            "quote.data.grandTotal.value",
            "Cannot read field 'value'",
        ),
    ] {
        let err = check(&index, &PAGE.replace(from, to)).unwrap_err();
        assert!(err.contains(reason), "{err}");
    }
    let err = check(&index, &PAGE.replace("currency, trial, seats, tags", "")).unwrap_err();
    assert!(err.starts_with("page.zidren:7:17:"), "{err}");
}

#[test]
fn allows_runtime_checked_values_and_dynamic_responses() {
    let mut index = Contracts::default();
    index
        .insert("/api/quote", &API.replace("Result<Quote>", "Result<Data>"))
        .unwrap();
    check(
        &index,
        &PAGE
            .replace("store(\"seats\", 3)", "data.seats")
            .replace("grandTotal", "custom"),
    )
    .unwrap();
    index
        .insert(
            "/api/json",
            "pub fn post(ctx: &Context, body: Input) -> Result<Data> { todo!() }",
        )
        .unwrap();
    check(&index, &PAGE.replace("api/quote", "api/json")).unwrap();
    let mut custom = Contracts::default();
    custom
        .insert(
            "/api/quote",
            &API.replace("rename_all=\"camelCase\"", "transparent"),
        )
        .unwrap();
    check(&custom, &PAGE.replace("grandTotal", "custom")).unwrap();
}

#[test]
fn resolves_real_routes_and_checks_inline_handlers_and_zero_argument_calls() {
    let mut index = Contracts::default();
    index
        .insert(
            "/api/[slug]",
            "pub fn call(_: &Context) -> Result<String> { todo!() }",
        )
        .unwrap();
    index
        .insert(
            "/api/list",
            "pub fn get(_: &Context) -> Result<Data> { todo!() }",
        )
        .unwrap();
    let page = r#"<script>let fetch = server("/api/example?q=1")</script>
<button onclick={() => fetch.call()}>Go</button>"#;
    check(&index, page).unwrap();
    assert!(
        check(&index, &page.replace("example", "list"))
            .unwrap_err()
            .contains("needs pub fn call or post")
    );
    assert!(
        check(&index, &page.replace("/api/example", "/other"))
            .unwrap_err()
            .contains("No API route")
    );
    let wrong = page.replace("fetch.call()", "fetch.call(fetch)");
    let error = check(&index, &wrong).unwrap_err();
    assert!(error.starts_with("page.zidren:2:24:"), "{error}");
    assert!(error.contains("Expected fetch.call()"));
    assert!(
        index
            .insert("/conflict", "pub fn call(ctx:&Context){} pub fn post(){}")
            .is_err()
    );
}

#[test]
fn field_completion_respects_serialization_and_branch_scopes() {
    let index = contracts();
    let sig = Signatures::new();
    for (marker, expected) in [
        ("quote.data.", vec!["currency", "grandTotal", "rows"]),
        ("result.", vec!["currency", "grandTotal", "rows"]),
        ("line.", vec!["label", "units"]),
        ("problem.", vec!["message", "status"]),
    ] {
        let at = PAGE.find(marker).unwrap() + marker.len();
        let fields = response_fields("page", PAGE, &sig, &index, at).unwrap();
        assert_eq!(
            fields.into_iter().map(|(name, _)| name).collect::<Vec<_>>(),
            expected
        );
    }
    let after = format!("{PAGE}{{line.");
    assert!(response_fields("page", &after, &sig, &index, after.len()).is_none());
}

#[test]
fn get_and_call_on_the_same_route_have_independent_outputs() {
    let mut index = Contracts::default();
    let api = format!("{API}\npub fn get(_: &Context) -> Result<Vec<Line>> {{ todo!() }}");
    index.insert("/api/quote", &api).unwrap();
    let page = PAGE.replace(
        "</script>",
        r#"let lines = resource("/api/quote?q={currency}", { debounce: 100 })
</script>
{#await lines}
{:then rows}
  {#each rows as row (row.label)}{row.units}{/each}
{:catch problem}
  {problem.message}
{/await}"#,
    );
    check(&index, &page).unwrap();
    for (from, to) in [
        ("row.label", "row.currency"),
        ("row.units", "row.grandTotal"),
    ] {
        let err = check(&index, &page.replace(from, to)).unwrap_err();
        assert!(err.contains("Unknown response field"), "{err}");
    }
    let at = page.find("row.units").unwrap() + 4;
    let fields = response_fields("page", &page, &Signatures::new(), &index, at).unwrap();
    assert_eq!(
        fields,
        [
            ("label".into(), "String".into()),
            ("units".into(), "integer".into())
        ]
    );
}

#[test]
fn get_infers_nested_records_and_leaves_ambiguous_routes_dynamic() {
    let mut index = Contracts::default();
    index
        .insert(
            "/api/[slug]",
            r#"
        #[derive(Serialize)]
        struct Person { name: &'static str }
        #[derive(Serialize)]
        struct Team { owner: Option<Person> }
        pub fn get(_: &Context) -> Result<Team> { todo!() }
    "#,
        )
        .unwrap();
    index
        .insert(
            "/api/all",
            "pub fn get(_: &Context) -> Result<Data> { todo!() }",
        )
        .unwrap();
    let page = r#"<script>
        let slug = "all"
        let team = resource("/api/example")
        let owner = derived(team.data.owner)
    </script>
    {owner.name} {team.data.owner.name}"#;
    check(&index, page).unwrap();
    let at = page.find("team.data.owner.name").unwrap() + "team.data.owner.".len();
    let fields = response_fields("page", page, &Signatures::new(), &index, at).unwrap();
    assert_eq!(fields, [("name".into(), "String".into())]);
    let wrong = page.replace("owner.name", "owner.typo");
    assert!(
        check(&index, &wrong)
            .unwrap_err()
            .contains("Unknown response field 'typo'")
    );
    for path in ["/api/all", "/api/{slug}", "/external"] {
        check(&index, &wrong.replace("/api/example", path)).unwrap();
    }
}

#[test]
fn shared_models_and_dynamic_paths_use_the_same_schema_in_the_editor() {
    let mut index = Contracts::default();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts");
    let api = r#"use crate::app::models::{Person as Profile};
    pub fn get(_: &Context)->Result<Profile>{todo!()}"#;
    index
        .insert_project("/api/people/[id]", api, &root, &root.join("api.rs"))
        .unwrap();
    let page = r#"<script>
    let id = "1"
    let user = resource("/api/people/{id}")
    </script>
    {user.data.address.city}"#;
    check(&index, page).unwrap();
    assert!(
        check(&index, &page.replace("city", "typo"))
            .unwrap_err()
            .contains("Unknown response field")
    );
    let fields = response_fields(
        "page",
        page,
        &Signatures::new(),
        &index,
        page.find("city").unwrap(),
    )
    .unwrap();
    assert_eq!(fields, [("city".into(), "String".into())]);
}
