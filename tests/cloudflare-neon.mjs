// Run from the repository root after packaging examples/cloudflare-neon.
import { Miniflare } from "miniflare";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { PGlite } from "@electric-sql/pglite";

const root = "examples/cloudflare-neon";
const pkg = root + "/dist/cloudflare";
const db = new PGlite();
await db.exec(await readFile(root + "/database/items.sql", "utf8"));

const connection = "postgresql://test:secret@ep-test-pooler.us-east-2.aws.neon.tech/demo?sslmode=require";
const calls = [];
let fail = false;
const mf = new Miniflare({
  cf: false,
  modules: true,
  scriptPath: pkg + "/worker.mjs",
  modulesRules: [{ type: "CompiledWasm", include: ["**/*.wasm"] }],
  compatibilityDate: "2025-09-01",
  bindings: { ZIDREN_DATABASE_URL: connection },
  outboundService: async request => {
    const { query, params } = await request.json();
    calls.push({ request, query, params });
    if (fail) return new Response(connection, { status: 400 });
    return Response.json({ rows: (await db.query(query, params)).rows });
  },
});
const send = (path, init) => mf.dispatchFetch("https://example.org" + path, init);

async function test() {
  assert.equal((await send("/api/health")).status, 200);
  assert.equal((await send("/api/items", { method: "POST" })).status, 403);
  const token = await send("/_zidren/csrf", { headers: { "x-zidren-request": "1" } });
  const headers = {
    "content-type": "application/json",
    "x-zidren-csrf": (await token.json()).csrf,
    cookie: token.headers.get("set-cookie").split(";")[0],
  };
  const add = title => send("/api/items", { method: "POST", headers, body: JSON.stringify({ title }) });
  assert.equal((await add("  ")).status, 422);
  assert.equal(calls.length, 0);
  const title = "Sam's café $1";
  const created = await add(title);
  assert.equal(created.status, 201);
  const item = { id: 1, title };
  assert.deepEqual(await created.json(), [item]);
  for (const { request, query } of calls) {
    assert.equal(request.url, "https://api.us-east-2.aws.neon.tech/sql");
    assert.equal(request.headers.get("Neon-Connection-String"), connection);
    assert.equal(request.method, "POST");
    assert.ok(!query.includes(title));
  }
  assert.deepEqual(calls[0].params, [title]);
  assert.deepEqual(await (await send("/api/items")).json(), [item]);
  assert.deepEqual(await (await send("/api/items/1")).json(), item);
  assert.equal((await send("/api/items/2")).status, 404);
  fail = true;
  const failure = await send("/api/items");
  assert.equal(failure.status, 500);
  assert.deepEqual(await failure.json(), { error: "Internal server error." });
}

try {
  await test();
  console.log("Cloudflare Neon integration passed");
} finally {
  await mf.dispose();
  await db.close();
}
