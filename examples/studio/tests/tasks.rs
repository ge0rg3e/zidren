use crate::TestApp;
use serde_json::json;

#[test]
fn verification_stays_in_the_test_inbox() {
    let mut app = TestApp::new();
    assert!(app.mail().is_empty());
    let email = "test+studio@example.invalid";
    app.action(
        "/",
        "register",
        &[("email", email), ("password", "studio-test-only+&2026")],
    )
    .assert_redirect("/");
    app.action("/account", "send_verification", &[])
        .assert_redirect("/account");
    let messages = app.mail();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains(email));
}

#[test]
fn guest_tasks_are_private() {
    let mut app = TestApp::new();
    app.get("/api/tasks").assert_status(403);
    app.action("/", "demo", &[]).assert_redirect("/");
    let task = json!({"title": "Check the test runner", "category": "Design"});
    app.post_json("/api/tasks", &task).assert_status(201);
    app.get("/").assert_contains("Check the test runner");
    assert_eq!(
        app.get("/api/tasks").json()["tasks"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    app.clear_session();
    app.get("/api/tasks").assert_status(403);
}
