"""End-to-end API specification, typed paths, forms and prerendered pages."""
from pathlib import Path
from http.client import HTTPConnection
import os
import subprocess
import json
from smoke import read, serve
from playwright.sync_api import expect, sync_playwright

root = Path(".zidren/contract-example").resolve()


def save(path, text):
    target = root/path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)


save("zidren.toml", """name="Test"
strict_links=true
openapi=true
[hybrid]
paths=["/about"]
""")
save("app/routes/about/page.md", "# Hello")
save("app/routes/page.zidren", """<main>
<a href="/about">About</a>
<form action={actions.signup}><input name="email"/><button>Send</button></form>
<p>{form.errors.email}</p>
</main>""")
save("app/routes/server.rs", """
use zidren_actions::{HttpContext, Rule, Form, Data, Result, json};
pub fn load(_: &HttpContext) -> Result<Data> {Ok(json!({}))}
pub fn rules(_: &str) -> Vec<(&'static str, Rule<'static>)> {
    vec![("email", Rule::Required), ("email", Rule::Email)]
}
pub fn action(_: &mut HttpContext, _: &str, _: &Form) -> Result<()> { Ok(()) }
""")
save("app/routes/api/items/[id]/api.rs", """
use zidren_actions::{HttpContext, Data, Result, json};
pub fn get(_: &HttpContext) -> Result<Data> {
    Ok(json!({"path":crate::urls::to_api_items_by_id("a b")}))
}
pub fn call(_: &HttpContext, count:i32) -> Result<Data> {Ok(json!(count))}
""")
save("app/routes/progress/api.rs", """
use zidren_actions::{HttpContext, Result, Stream, stream_html};

pub fn stream(_ctx: &HttpContext) -> Result<Stream> {
    Ok(stream_html(
        "<!doctype html><title>Report</title><main><h1>Report</h1>",
        |out| async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let _ = out.send("<p>Finished</p></main>".into()).await;
        },
    ))
}
""")
subprocess.run(["zidren","build"],cwd=root,check=True)
exe = root/"dist"/("zidren-app.exe" if os.name == "nt" else "zidren-app")
with serve([exe],root) as port, sync_playwright() as pw:
    spec = json.loads(read(port,"/openapi.json"))
    api = spec["paths"]["/api/items/{id}"]
    assert api["get"]["parameters"][0]["name"] == "id"
    assert api["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["count"]["type"]=="integer"
    assert b"SwaggerUIBundle" in read(port,"/swagger")
    assert b"Hello" in read(port,"/about")
    assert b"/api/items/a%20b" in read(port,"/api/items/1")
    conn = HTTPConnection("127.0.0.1", port, timeout=5)
    conn.request("GET", "/progress")
    response = conn.getresponse()
    assert response.chunked and response.read(15) == b"<!doctype html>"
    assert response.read().endswith(b"<p>Finished</p></main>")
    conn.close()
    browser = pw.chromium.launch()
    page = browser.new_page()
    page.goto(f"http://127.0.0.1:{port}/")
    page.locator("input[name=email]").fill("bad")
    page.locator("button").click()
    expect(page.locator("p")).to_have_text("Enter an email address.")
    browser.close()
