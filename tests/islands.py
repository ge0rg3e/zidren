"""Only visible islands activate. Instances do not share local state."""
from pathlib import Path
import tempfile
import subprocess
from smoke import serve
from playwright.sync_api import sync_playwright, expect

with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    root = Path(tmp)
    (root/"app/routes/demo").mkdir(parents=True)
    (root/"app/components").mkdir()
    (root/"zidren.toml").write_text('name="Demo"\nrender="server"\nstatic.relative_links=true\n[islands]\nCounter="visible"')
    (root/"app/components/Counter.zidren").write_text("""
        <script>let mut n = 0</script>
        <button onclick={() => n += 1}>Count {n}</button>""")
    (root/"app/routes/demo/page.zidren").write_text('<main><div style="height:200vh">Scroll down</div><Counter/><Counter/></main>')
    for slug,body in [("plain","<Counter/>"), ("repeat","<Counter/>"), ("filtered",'<button onkeydown:Enter={() => n += 1}>{n}</button>')]:
        path = root/"app/routes"/slug
        path.mkdir()
        (path/"page.zidren").write_text('<script>let mut n = 0</script><zidren:options render="hybrid" />'+body)
    browser = pw.chromium.launch()
    subprocess.run(["zidren","build","--static"],cwd=root,check=True)
    chunks = list((root/"dist/static/_zidren").glob("runtime-*.js"))
    assert len(chunks) == 2, chunks
    for command in [["dev","--port","0"],["preview","--port","0"]]:
        with serve(["zidren",*command],root) as port:
            page = browser.new_page()
            page.on("pageerror",lambda e: print(e))
            requests = []
            page.on("request",lambda r:requests.append(r.url))
            page.goto(f"http://127.0.0.1:{port}/demo/")
            buttons = page.locator("button")
            expect(buttons).to_have_text(["Count 0","Count 0"])
            assert not any("island-runtime" in r for r in requests)
            buttons.first.scroll_into_view_if_needed()
            expect(page.locator('zidren-island[data-active="true"]')).to_have_count(2)
            buttons.first.click()
            expect(buttons).to_have_text(["Count 1","Count 0"])
            assert sum("island-runtime" in r for r in requests)==1
            page.close()
    browser.close()
