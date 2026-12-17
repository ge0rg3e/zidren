use crate::TestApp;

#[test]
fn home_loads() {
    let mut app = TestApp::new();
    app.get("/").assert_status(200);
}
