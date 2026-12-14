"""Exercise the development runtime with deterministic responses and delayed GETs."""
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


PAGE = """<script>
  let mut term = "first"
  let mut group = "team"
  let people = resource("/api/{group}?q={term}", { debounce: 80, cache: 60 })
  let save = server("/api/save")
</script>
<input aria-label="Term" bind:value={term} />
<input aria-label="Group" bind:value={group} />
<button onclick={() => people.invalidate()}>Clear</button>
<button onclick={() => people.load()}>Load</button>
<button onclick={() => save.call(term)}>Save</button>
{#await people}
  <p>Loading</p>
{:then result}
  {#each result.items as row (row.id)}
    <Person person={row} />
  {:else}
    <p>Empty</p>
  {/each}
{:catch problem}
  <p role="alert">{problem.status} {problem.message}</p>
  <button onclick={() => people.refresh()}>Retry</button>
{/await}
{#await save}
  <p>Saving</p>
{:then saved}
  <output>{saved.value}</output>
{:catch error}
  <p>{error.message}</p>
{/await}
<a href="/other">Leave</a>
"""

# A delayed transport deliberately resolves even after being aborted.
TRANSPORT = """() => {
    const original = window.fetch;
    window.reads = [];
    window.fetch = async (path, options) => {
        if (path === "/_zidren/csrf") return Response.json({csrf:"test"});
        if (path === "/api/save") {
            if (options.headers["X-Zidren-CSRF"] !== "test") throw Error();
            return Response.json({value: JSON.parse(options.body).term}, {status:201});
        }
        if (!String(path).startsWith("/api/")) return original(path, options);
        reads.push(path);
        const q = new URL(path, location.href).searchParams.get("q");
        if (q === "slow") {
            window.oldSignal = options.signal;
            await new Promise(resolve => window.finishOld = resolve);
        }
        if (q === "missing") return Response.json({error:"Not found"}, {status:404});
        return Response.json({items:q ? [{id:1, name:q}] : []});
    };
}"""


def check(browser, base):
    page = browser.new_page()
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.add_init_script("(" + TRANSPORT + ")()")
    page.goto(base)
    term = page.get_by_label("Term")
    group = page.get_by_label("Group")
    result = page.locator("strong")
    expect(result).to_have_text("FIRST")
    expect(page.locator("output")).to_have_count(0)
    term.fill("slow")
    page.wait_for_function("window.finishOld !== undefined")
    term.fill("new")
    assert page.evaluate("oldSignal.aborted")
    expect(result).to_have_text("NEW")
    page.evaluate("finishOld()")
    page.wait_for_timeout(100)
    expect(result).to_have_text("NEW")
    term.fill("missing")
    expect(page.get_by_role("alert")).to_have_text("404 Not found")
    term.fill("")
    expect(page.get_by_text("Empty")).to_be_visible()
    group.fill("..")
    expect(page.get_by_role("alert")).to_have_text("0 Invalid resource parameter")
    group.fill("design & art")
    expect(page.get_by_text("Empty")).to_be_visible()
    assert page.evaluate("reads.at(-1)") == "/api/design%20%26%20art?q="
    term.fill("<b>text</b>")
    expect(result).to_have_text("<B>TEXT</B>")
    expect(result.locator("b")).to_have_count(0)
    page.get_by_text("Save", exact=True).click()
    expect(page.locator("output")).to_have_text("<b>text</b>")
    page.get_by_text("Clear").click()
    expect(result).to_have_count(0)
    expect(page.get_by_text("Loading")).to_have_count(0)
    page.get_by_text("Load", exact=True).click()
    expect(result).to_have_text("<B>TEXT</B>")
    page.evaluate("""() => {
        const input = document.querySelector("input");
        input.value = "cancel";
        input.dispatchEvent(new Event("input"));
        document.querySelector("button").click();
    }""")
    page.wait_for_timeout(150)
    assert not page.evaluate('reads.some(url => url.includes("cancel"))')
    term.fill("slow")
    page.wait_for_function("!oldSignal.aborted")
    page.get_by_text("Leave").click()
    expect(page.get_by_text("Other page")).to_be_visible()
    assert page.evaluate("oldSignal.aborted")
    assert not errors, errors
    page.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        root = Path(tmp)
        routes = root / "app/routes"
        (routes / "other").mkdir(parents=True)
        (routes / "other/page.zidren").write_text("<p>Other page</p>")
        components = root / "app/components"
        components.mkdir()
        (components / "Person.zidren").write_text(
            "<script>prop person\nlet name = person.name.to_uppercase()</script><strong>{name}</strong>")
        (routes / "page.zidren").write_text(PAGE)
        browser = pw.chromium.launch()
        for mode in ["hybrid", "client"]:
            (root / "zidren.toml").write_text(f'name = "Requests"\nrender = "{mode}"\n')
            with serve(["zidren", "dev", "--port", "0"], root) as port:
                check(browser, f"http://127.0.0.1:{port}")
        browser.close()
    print("Reactive requests, scoped await branches, cancellation and retry controls passed.")
