// Run with the checkout's zidren CLI on PATH. No Cloudflare account required.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { Miniflare } from "miniflare";

const root = await mkdtemp(join(tmpdir(), "zidren-pages-"));
const pkg = join(root, "dist/cloudflare");
async function file(path, data) {
  await mkdir(dirname(join(root, path)), { recursive: true });
  await writeFile(join(root, path), data);
}
async function run(test) {
  execFileSync("zidren", ["deploy", "--target", "cloudflare"], { cwd: root, stdio: "inherit" });
  const worker = new Miniflare({
    cf: false,
    modules: true,
    modulesRoot: pkg,
    scriptPath: join(pkg, "worker.mjs"),
    modulesRules: [{ type: "CompiledWasm", include: ["**/*.wasm"] }],
    compatibilityDate: "2025-09-01",
    assets: {
      directory: join(pkg, "public"),
      binding: "ASSETS",
      routerConfig: { has_user_worker: true },
      assetConfig: { html_handling: "force-trailing-slash", not_found_handling: "404-page" },
    },
  });
  try {
    await test((path, method = "GET") => worker.dispatchFetch("https://example.org" + path, { method }));
  } finally {
    await worker.dispose();
  }
}

try {
  await file("zidren.toml", "name='Profiles'");
  await file("app/routes/layout.zidren", "<main><slot /></main>");
  await file("app/routes/404.zidren", "<p>Profile missing</p>");
  await file("app/components/Counter.zidren", `<script>
    let mut count = 0
  </script>
  <button onclick={() => count += 1}>Count {count}</button>`);
  await file("app/routes/user/[id]/page.zidren", `
    <zidren:head title="User profile" />
    <h1>User {params.id}</h1><p>Tab {query.tab}</p><Counter />`);
  await run(async send => {
    const response = await send("/user/42?tab=recent+posts");
    assert.equal(response.status, 200);
    assert.match(response.headers.get("content-type"), /text\/html/);
    assert.equal(response.headers.get("cache-control"), "no-store");
    const html = await response.text();
    assert.match(html, /<title>User profile<\/title>/);
    assert.match(html, /<main[^>]*>.*User 42.*Tab recent posts.*Count /s);
    const runtime = html.match(/\/_zidren\/runtime-[a-f0-9]+\.js/);
    assert.ok(runtime);
    assert.equal((await send(runtime[0])).status, 200);
    const escaped = await (await send("/user/%3Cimg%3E/?tab=%3Cscript%3E")).text();
    assert.match(escaped, /User &lt;img&gt;/);
    assert.match(escaped, /Tab &lt;script&gt;/);
    const head = await send("/user/123", "HEAD");
    assert.equal(head.status, 200);
    assert.equal(await head.text(), "");
    const post = await send("/user/123", "POST");
    assert.equal(post.status, 405);
    assert.equal(post.headers.get("allow"), "GET, HEAD");
    for (const url of ["/missing", "/user/a%2Fb", "/user/1/extra"]) {
      const missing = await send(url);
      assert.equal(missing.status, 404);
      assert.match(await missing.text(), /Profile missing/);
    }
  });

  await file("zidren.toml", 'name="Profiles"\nstatic.paths=["/user/42"]');
  await file("app/routes/api/user/[id]/api.rs", `
    use zidren_actions::{HttpContext, Result, Data, json};
    pub fn get(ctx: &HttpContext) -> Result<Data> {
        Ok(json!({"id": ctx.params["id"]}))
    }`);
  await run(async send => {
    const html = await readFile(join(pkg, "public/user/42/index.html"), "utf8");
    assert.equal(await (await send("/user/42/?tab=ignored")).text(), html);
    assert.match(await (await send("/user/99?tab=new")).text(), /User 99.*Tab new/s);
    assert.deepEqual(await (await send("/api/user/99")).json(), { id: "99" });
    assert.equal((await send("/zidren-templates.json")).status, 404);
  });
  console.log("Cloudflare dynamic pages passed");
} finally {
  await rm(root, { recursive: true, force: true });
}
