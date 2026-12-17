"""Verify document metadata, layout scripts and rendering modes in both servers."""
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import read, serve


def fixture(root):
    def save(name, value):
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value, encoding="utf-8")

    save("zidren.toml", 'name = "A & B"\nnavigation = true\nrender = "client"\n[seo]\nsite_url="https://example.org/blog"\nsitemap=true\nrobots=true\n')
    save("public/site.js", "window.calls = (window.calls || 0) + 1;")
    save("public/site.css", "nav { height: 48px; overflow: auto } nav div { height: 240px } main { min-height: 1200px }")
    save("public/extra.js", "window.extra = (window.extra || 0) + 1;")
    save("public/docs/installation.md", "# Installation")
    save("app/routes/layout.zidren", """
        <link rel="stylesheet" href="/site.css" />
        <nav data-scroll-key="topics"><a href="/">Home</a><a href="/docs/installation">Docs</a>
        <a href="/server">Server</a><div></div></nav><slot />
        <form action="/docs/results?old=yes" method="get">
          <input name="q" value={query.q} />
          <input type="hidden" name="tag" value="one" />
          <button name="tag" value="two">Search</button>
        </form>
        <sCript src="/site.js" type="text/javascript" defer></SCRIPT>""")
    save("app/routes/docs/layout.zidren", """
        <slot /><script src="/site.js" type="text/javascript" defer></script>
        <script src="/extra.js" type="module"></script>""")
    save("app/components/Counter.zidren", """
        <script>let mut n = 2</script>
        <button onclick={() => n += 1}><slot /> {n * 3}</button><aside>{query.q}</aside>""")
    save("app/routes/page.zidren", """
        <zidren:options render="hybrid" />
        <main><h1>Home</h1><Counter>Total</Counter></main>""")
    save("app/routes/docs/[topic]/page.zidren", """
        <zidren:head title="Installation · Zidren" description='A & "B"'
          image="/cover.png" type="article" markdown="/docs/{params.topic}.md" />
        <main><h1>{params.topic}</h1><Counter>Total</Counter>
        <ol>{#each query_all.tag as tag}<li>{tag}</li>{/each}</ol>
        <p>{query.tag}</p></main>""")
    save("app/routes/server/page.zidren", """
        <zidren:options render="server" />
        <main><h1>Server</h1><Counter>Total</Counter></main>""")
    save("app/components/Preview.zidren", """
        <script>
          prop needle
          prop title = needle.to_uppercase()
        </script>
        <small {title}>{title}</small>""")
    save("app/components/Editor.zidren", """
        <script>
          prop mut value = "Local"
          prop label
        </script>
        <input aria-label={label} bind:value />
        <button onclick={() => value = value.to_uppercase()}>Capitalize {label}</button>""")
    save("app/components/Wrapper.zidren", """
        <script>prop mut title</script>
        <Editor label="Nested" bind:value={title} />""")
    save("app/components/Panel.zidren", """
        <script>prop title</script>
        <section>
          <header><slot name="heading">{title}</slot></header>
          <div><slot>Nothing here</slot></div>
          <footer><slot name="actions">Read only</slot></footer>
        </section>""")
    save("app/components/Topics.zidren", """
        <script>prop mut group</script>
        {#each ["News", "Tips", "Events"] as value (value)}
          <label><input name="topic" type="checkbox" {value} bind:group />{value}</label>
        {/each}""")
    for mode in ("client", "hybrid", "server"):
        save(f"app/routes/events-{mode}/page.zidren", """
            <script>
              let mut note = ""
              let mut saves = 0
              let mut submitted = 0
              let mut parent = 0
              let mut child = 0
              let mut spaces = 0
              fn save() { saves += 1 }
            </script>
            <zidren:options render="MODE" />
            <form id="draft" onsubmit|preventDefault={() => submitted += 1}>
              <textarea bind:value={note} onkeydown:Enter|ctrl|exact|preventDefault|noRepeat={save}
                onkeyup:Escape={() => note = ""} onkeydown:Space|once={() => spaces += 1}></textarea>
              <button>Apply</button>
              <output>{note.trim()} / {saves} / {submitted} / {spaces}</output>
            </form>
            <div id="parent" onclick|self={() => parent += 1}>
              <button onclick|stopPropagation={() => child += 1}>Nested</button>
              <span>Other child</span>
            </div>
            <strong>{parent} / {child}</strong>""".replace("MODE", mode))
        save(f"app/routes/controls-{mode}/page.zidren", """
            <script>
              let mut note = query.q
              let mut hour = 18
              let mut areas = ["North", "West"]
              let mut mixed = true
              let mut approved = false
              let mut expanded = true
              let mut toggled = true
              let mut resets = 0
              let mut latest = ""
              fn clear() {
                note = ""
                hour = 9
                areas = []
              }
            </script>
            <zidren:options render="MODE" />
            <form id="controls" onreset={() => resets += 1}>
              <textarea name="note" bind:value={note} aria-label="Note" oninput={() => latest = note}></textarea>
              <label><input type="checkbox" bind:indeterminate={mixed} bind:checked={approved} />Approval</label>
              <small>{mixed} {approved} {resets} {latest}</small>
              <select name="hour" bind:value={hour} aria-label="Hour">
                <option value="9">Morning</option>
                <option value={18}>Evening</option>
              </select>
              <select multiple name="area" bind:value={areas} aria-label="Areas">
                <option>North</option>
                {#each ["East", "West"] as area}
                  <option value={area}>{area}</option>
                {/each}
              </select>
              <output>{note.trim()} {hour + 1} {areas.join(",")}</output>
              <button type="button" onclick={clear}>Clear fields</button>
              <button type="reset">Reset fields</button>
            </form>
            <details bind:open={expanded} ontoggle={() => toggled = expanded}>
              <summary>More info</summary>Details body
            </details>
            <strong>{expanded} {toggled}</strong>
            <button onclick={() => expanded = true}>Expand</button>""".replace("MODE", mode))
        save(f"app/routes/groups-{mode}/page.zidren", """
            <script>
              let mut days = 7
              let mut topics = ["Tips"]
              fn restore() {
                days = 7
                topics = ["Tips"]
              }
            </script>
            <zidren:options render="MODE" />
            <form id="choices" method="get" action="/docs/results">
              <label><input type="radio" name="days" value={1} bind:group={days}/>Daily</label>
              <label><input type="radio" name="days" bind:group={days} value={7}/>Weekly</label>
              <Topics bind:group={topics}/>
              <output>{days + 1} / {topics.len()} / {topics.join(", ")} / {topics.contains("Tips")}</output>
              <button type="button" onclick={restore}>Restore</button>
              <button type="reset">Native reset</button>
              <button disabled={topics.is_empty()}>Send preferences</button>
            </form>""".replace("MODE", mode))
        save(f"app/routes/bind-{mode}/page.zidren", """
            <script>let mut title = "Start"</script>
            <zidren:options render="MODE" />
            <Panel title="Unused">
              <zidren:fragment slot="actions">
                <Editor label="Sibling" bind:value={title} />
                <button onclick={() => title = "Start"}>Reset title</button>
              </zidren:fragment>
              <Wrapper bind:title />
              <strong slot="heading">{title}</strong>
              <Editor label="Independent" value={title} />
              <Editor label="Default" />
            </Panel>
            <Panel title={title} />
            <Panel title="Only a heading">
              <Editor slot="actions" label="Isolated" />
            </Panel>""".replace("MODE", mode))
        save(f"app/routes/search-{mode}/page.zidren", """
            <script>
              let mut term = query.q
              let needle = derived(term.trim().to_lowercase())
              let empty = derived(needle.is_empty())
            </script>
            <zidren:options render="MODE" />
            <ol>
              {#each query_all.tag as tag, i (tag)}
                <li>{i + 1}. {tag}</li>
              {:else}
                <li>No tags for {query.q.trim()}</li>
              {/each}
            </ol>
            <ul>{#each query_all.tag as tag, n}<li>{n}</li>{:else}<li>Empty</li>{/each}</ul>
            <input type="search" aria-label="Filter" bind:value={term} />
            <Preview {needle} /><Preview {needle} title="Fixed" />
            <aside class="letters">{needle.len()} {needle.split("").join("-")} {needle.split("").contains("ș")}</aside>
            <section class:empty class="panel panel" class:panel={empty}
                     class:is-active={!empty} class:special={needle.starts_with("ș")}>
              {#if needle.is_empty()}<span>Empty filter</span>
              {:else if needle.starts_with("ș")}<span>First match</span>
              {:else if needle.ends_with("ă")}<span>Second match</span>
              {:else}<span>Other</span>{/if}
            </section>
            <output class="result {needle}" class:empty>{needle.to_uppercase()}</output>
            <button disabled={needle.is_empty()} onclick={() => term = ""}>Clear</button>
            <div hidden={!needle.starts_with("ș") || !needle.ends_with("ă")}>Matches both</div>
            {#each ["Școală", "Straße"] as item}
              <article hidden={!item.to_lowercase().contains(needle)}>{item}</article>
            {/each}""".replace("MODE", mode))


def check_controls(page, url, mode):
    page.goto(f"{url}/controls-{mode}?q=%0A%3C%2Ftextarea%3E%3Cb%3E%26")
    form = page.locator("#controls")
    note = form.get_by_label("Note")
    hour = form.get_by_label("Hour")
    areas = form.get_by_label("Areas")
    expect(note).to_have_value("\n</textarea><b>&")
    expect(form.locator("b")).to_have_count(0)
    expect(hour).to_have_value("18")
    expect(areas).to_have_values(["North", "West"])
    expect(form.locator("output")).to_have_text("</textarea><b>& 19 North,West")
    assert form.evaluate("f => new FormData(f).getAll('area')") == ["North", "West"]
    expect(page.locator("details")).to_have_attribute("open", "")
    if mode == "server":
        return
    page.get_by_text("More info", exact=True).click()
    expect(page.locator("strong")).to_have_text("false false")
    page.get_by_role("button", name="Expand").click()
    expect(page.locator("strong")).to_have_text("true true")
    approval = form.get_by_label("Approval")
    assert approval.evaluate("input => input.indeterminate")
    approval.click()
    note.fill("Draft")
    expect(form.locator("small")).to_have_text("false true 0 Draft")
    hour.select_option("9")
    areas.select_option(["West", "East"])
    expect(form.locator("output")).to_have_text("Draft 10 East,West")
    form.get_by_role("button", name="Clear fields").click()
    expect(note).to_have_value("")
    expect(areas).to_have_values([])
    expect(form.locator("output")).to_have_text("10")
    form.get_by_role("button", name="Reset fields").click()
    expect(note).to_have_value("\n</textarea><b>&")
    expect(hour).to_have_value("18")
    expect(areas).to_have_values(["North", "West"])
    expect(form.locator("small")).to_have_text("true false 1 Draft")
    assert approval.evaluate("input => input.indeterminate && !input.checked")
    note.fill("Keep")
    form.evaluate("f => { f.addEventListener('reset', e => e.preventDefault(), { once:true }); f.reset(); }")
    expect(note).to_have_value("Keep")
    expect(form.locator("output")).to_have_text("Keep 19 North,West")


def check_groups(page, url, mode):
    page.goto(f"{url}/groups-{mode}")
    daily, weekly, news, tips, events = [page.get_by_label(label, exact=True)
                                        for label in ("Daily", "Weekly", "News", "Tips", "Events")]
    expect(weekly).to_be_checked()
    expect(tips).to_be_checked()
    expect(news).not_to_be_checked()
    result = page.locator("output")
    expect(result).to_have_text("8 / 1 / Tips / true")
    submit = page.get_by_role("button", name="Send preferences")
    if mode != "server":
        page.evaluate("window.original = document")
        daily.check()
        tips.uncheck()
        expect(submit).to_be_disabled()
        expect(result).to_have_text("2 / 0 / / false")
        events.check()
        news.check()
        expect(result).to_have_text("2 / 2 / Events, News / false")
        page.get_by_role("button", name="Restore").click()
        expect(result).to_have_text("8 / 1 / Tips / true")
        expect(weekly).to_be_checked()
        expect(events).not_to_be_checked()
        daily.check()
        events.check()
        page.get_by_role("button", name="Native reset").click()
        expect(result).to_have_text("8 / 1 / Tips / true")
        expect(weekly).to_be_checked()
        expect(events).not_to_be_checked()
        assert page.evaluate("window.original === document")
    daily.check()
    news.check()
    submit.click()
    page.wait_for_url(url + "/docs/results?days=1&topic=News&topic=Tips")


def check_bindings(page, url, mode):
    page.goto(f"{url}/bind-{mode}")
    nested, sibling, independent, local = [page.get_by_label(name, exact=True)
        for name in ("Nested", "Sibling", "Independent", "Default")]
    for field in (nested, sibling, independent):
        expect(field).to_have_value("Start")
    expect(local).to_have_value("Local")
    expect(page.locator("section header")).to_have_text(["Start", "Start", "Only a heading"])
    expect(page.locator("section header > strong")).to_have_text("Start")
    expect(page.locator("section footer > input")).to_have_count(2)
    expect(page.locator("section footer").nth(1)).to_have_text("Read only")
    expect(page.locator("section > div").nth(2)).to_have_text("Nothing here")
    expect(page.locator("section [slot], section slot")).to_have_count(0)
    if mode == "server":
        return
    page.evaluate("window.originalInput = document.querySelector('[aria-label=Nested]')")
    nested.fill("<test>")
    expect(sibling).to_have_value("<test>")
    expect(page.locator("section header").nth(1)).to_have_text("<test>")
    expect(page.locator("strong")).to_have_text("<test>")
    expect(page.locator("strong test")).to_have_count(0)
    page.get_by_role("button", name="Capitalize Sibling").click()
    expect(nested).to_have_value("<TEST>")
    expect(independent).to_have_value("Start")
    independent.fill("Private")
    local.fill("Draft")
    expect(page.locator("strong")).to_have_text("<TEST>")
    page.get_by_role("button", name="Reset title").click()
    expect(nested).to_have_value("Start")
    expect(sibling).to_have_value("Start")
    expect(independent).to_have_value("Private")
    expect(local).to_have_value("Draft")
    assert nested.evaluate("node => node === window.originalInput")


def check_text(page, url, mode):
    path = f"{url}/search-{mode}?q=%20%C8%98coal%C4%83%20"
    page.goto(path + "&tag=rust&tag=%3Cb%3E")
    expect(page.locator("ol li")).to_have_text(["1. rust", "2. <b>"])
    expect(page.locator("ol b")).to_have_count(0)
    expect(page.locator("ul li")).to_have_text(["0", "1"])
    page.goto(path)
    expect(page.locator("ol li")).to_have_text(["No tags for Școală"])
    expect(page.locator("ul li")).to_have_text(["Empty"])
    rows = page.locator("article:visible")
    expect(rows).to_have_text(["Școală"])
    expect(page.locator("output")).to_have_text("ȘCOALĂ")
    expect(page.locator("small")).to_have_text(["ȘCOALĂ", "Fixed"])
    expect(page.locator("small").first).to_have_attribute("title", "ȘCOALĂ")
    expect(page.locator(".letters")).to_have_text("6 ș-c-o-a-l-ă true")
    expect(page.get_by_text("Matches both")).to_be_visible()
    visible_branch = page.locator("section span:visible")
    panel = page.locator("section")
    expect(panel).to_have_class("panel is-active special")
    expect(visible_branch).to_have_text(["First match"])
    if mode == "server":
        expect(page.locator("section span")).to_have_count(1)
        return
    page.evaluate("window.beforeFilter = document")
    field = page.get_by_role("searchbox")
    field.fill("Ș🙂")
    expect(page.locator(".letters")).to_have_text("2 ș-🙂 true")
    field.fill("casă")
    expect(panel).to_have_class("panel is-active")
    expect(page.locator("output")).to_have_class("result casă")
    expect(visible_branch).to_have_text(["Second match"])
    field.fill("\u0085Straße\u00a0")
    expect(visible_branch).to_have_text(["Other"])
    expect(rows).to_have_text(["Straße"])
    expect(page.locator("output")).to_have_text("STRASSE")
    expect(page.get_by_text("Matches both")).to_be_hidden()
    field.fill("<b>.*</b>")
    expect(page.locator("small")).to_have_text(["<B>.*</B>", "Fixed"])
    expect(page.locator("small").first).to_have_attribute("title", "<B>.*</B>")
    expect(page.locator("small b")).to_have_count(0)
    expect(rows).to_have_count(0)
    expect(page.locator("output")).to_have_text("<B>.*</B>")
    expect(page.locator("output b")).to_have_count(0)
    clear = page.get_by_role("button", name="Clear")
    clear.click()
    expect(clear).to_be_disabled()
    expect(panel).to_have_class("panel empty")
    expect(page.locator("output")).to_have_class("result empty")
    expect(rows).to_have_count(2)
    expect(visible_branch).to_have_text(["Empty filter"])
    field.fill("Școală")
    expect(panel).to_have_class("panel is-active special")
    expect(visible_branch).to_have_text(["First match"])
    assert page.evaluate("document === window.beforeFilter")


def check_events(page, url, mode):
    page.goto(f"{url}/events-{mode}")
    form = page.locator("#draft")
    result = form.locator("output")
    expect(result).to_have_text("/ 0 / 0 / 0")
    if mode == "server":
        assert not form.locator("[data-zidren-b]").count()
        return
    page.evaluate("window.original = document")
    note = form.locator("textarea")
    note.fill("Draft")
    note.press("Control+Enter")
    expect(note).to_have_value("Draft")
    expect(result).to_have_text("Draft / 1 / 0 / 0")
    for flag in ["isComposing", "repeat", "shiftKey"]:
        assert note.evaluate("""(node, flag) => node.dispatchEvent(new KeyboardEvent(
            'keydown', { key:'Enter', ctrlKey:true, cancelable:true, [flag]:true }))""", flag)
    note.press("Enter")
    expect(note).to_have_value("Draft\n")
    note.press("Space")
    note.press("Space")
    expect(result).to_have_text("Draft / 1 / 0 / 1")
    note.press("Escape")
    expect(note).to_have_value("")
    form.get_by_text("Apply").click()
    expect(result).to_have_text("/ 1 / 1 / 1")
    parent = page.locator("#parent")
    parent.evaluate("node => { window.bubbles = 0; node.addEventListener('click', () => window.bubbles++); }")
    parent.get_by_text("Nested").click()
    assert page.evaluate("window.bubbles") == 0
    parent.get_by_text("Other child").click()
    expect(page.locator("strong")).to_have_text("0 / 1")
    parent.evaluate("node => node.click()")
    expect(page.locator("strong")).to_have_text("1 / 1")
    assert page.evaluate("window.original === document && window.bubbles === 2")


def check(browser, port):
    url = f"http://127.0.0.1:{port}"
    docs = "/docs/installation"
    home = read(port, "/")
    assert home.count(b'<script src="/site.js" type="text/javascript" defer></script>') == 1
    assert b"<title>A &amp; B</title>" in home and b"<main" in home
    server = read(port, "/server")
    assert b"data-zidren-b" not in server and b"import{" not in server
    assert b"<main" in server and b">Total 6</button>" in server
    assert b"https://example.org/blog/sitemap.xml" in read(port, "/robots.txt")
    assert b"<loc>https://example.org/blog/server/</loc>" in read(port, "/sitemap.xml")
    html = read(port, docs)
    assert b'<link rel="canonical" href="https://example.org/blog/docs/installation/">' in html
    assert b'property="og:image" content="https://example.org/blog/cover.png"' in html
    assert b"<main" not in html and b'<meta name="description" content="A &amp; &quot;B&quot;">' in html
    basic = browser.new_page(java_script_enabled=False)
    basic.goto(url + docs)
    assert basic.title() == "Installation · Zidren"
    expect(basic.locator('head link[rel="alternate"][type="text/markdown"]')).to_have_attribute(
        "href", docs + ".md")
    expect(basic.locator("main")).to_have_count(0)
    basic.goto(url)
    expect(basic.locator("main button")).to_have_text("Total 6")
    basic.goto(url + "/server?q=rust+%2B+css")
    expect(basic.locator("aside")).to_have_text("rust + css")
    check_text(basic, url, "server")
    check_bindings(basic, url, "server")
    check_groups(basic, url, "server")
    check_controls(basic, url, "server")
    check_events(basic, url, "server")
    basic.close()

    page = browser.new_page()
    page.set_default_timeout(5000)
    errors, requests = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: requests.append(r.url))
    page.goto(url)
    page.evaluate("""() => {
        window.sheet = document.querySelector('link[rel=stylesheet]');
        document.querySelector('nav').scrollTop = 90;
        window.scrollTo(0, 210);
        const link = document.querySelector('nav a[href="/docs/installation"]');
        link.setAttribute('data-preserve-scroll', '');
        link.click();
    }""")
    expect(page.locator("h1")).to_have_text("installation")
    assert page.evaluate("sheet.isConnected && scrollY === 210 && document.querySelector('nav').scrollTop === 90")
    page.locator("nav a").first.evaluate("link => link.click()")
    expect(page.locator("h1")).to_have_text("Home")
    assert page.evaluate("sheet.isConnected && scrollY === 0 && document.querySelector('nav').scrollTop === 90")
    page.evaluate("window.original = document")
    page.locator("main button").click()
    expect(page.locator("main button")).to_have_text("Total 9")
    term = "café + <b> & Rust"
    page.locator("input[name=q]").fill(term)
    page.get_by_text("Search").click()
    expect(page.locator("h1")).to_have_text("results")
    expect(page.locator("aside")).to_have_text(term)
    expect(page.locator("aside b")).to_have_count(0)
    expect(page.locator("li")).to_have_text(["one", "two"])
    expect(page.locator("p")).to_have_text("one")
    assert "old=" not in page.url and "tag=one&tag=two" in page.url
    page.go_back()
    expect(page.locator("h1")).to_have_text("Home")
    page.go_forward()
    expect(page.locator("input[name=q]")).to_have_value(term)
    page.go_back()
    expect(page.locator("h1")).to_have_text("Home")
    page.get_by_text("Docs").click()
    expect(page.locator("h1")).to_have_text("installation")
    page.wait_for_function("window.extra === 1")
    assert page.title() == "Installation · Zidren"
    page.locator("main button").click()
    expect(page.locator("main button")).to_have_text("Total 9")
    page.go_back()
    expect(page.locator("h1")).to_have_text("Home")
    assert page.title() == "A & B"
    expect(page.locator('head link[rel="canonical"]')).to_have_attribute("href", "https://example.org/blog/")
    expect(page.locator('meta[property="og:image"],meta[name="twitter:image"]')).to_have_count(0)
    expect(page.locator('head link[rel="alternate"],head meta[name="description"]')).to_have_count(0)
    page.go_forward()
    expect(page.locator("h1")).to_have_text("installation")
    expect(page.locator('meta[property="og:type"]')).to_have_attribute("content", "article")
    expect(page.locator('meta[name="twitter:image"]')).to_have_attribute("content", "https://example.org/blog/cover.png")
    assert page.evaluate("window.original === document && window.calls === 1 && window.extra === 1")
    for path in ["/site.js", "/extra.js", "/site.css"]:
        assert requests.count(url + path) == 1
    page.goto(url + "/docs/%3Cb%3E")
    expect(page.locator("h1")).to_have_text("<b>")
    expect(page.locator("h1 b")).to_have_count(0)
    page.wait_for_function("window.calls === 1 && window.extra === 1")
    page.get_by_text("Server").click()
    expect(page.locator("h1")).to_have_text("Server")
    page.locator("main button").click()
    expect(page.locator("main button")).to_have_text("Total 6")
    for mode in ("client", "hybrid"):
        check_text(page, url, mode)
        check_bindings(page, url, mode)
        check_groups(page, url, mode)
        check_controls(page, url, mode)
        check_events(page, url, mode)
    assert not errors, errors
    page.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        root = Path(tmp)
        fixture(root)
        browser = pw.chromium.launch()
        with serve(["zidren", "dev", "--port", "0"], root) as port:
            check(browser, port)
        subprocess.run(["zidren", "build"], cwd=root, check=True)
        exe = root / "dist" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
        with serve([exe], root) as port:
            check(browser, port)
        browser.close()
    print("Rendering modes, metadata and script lifetimes passed in dev and release.")
