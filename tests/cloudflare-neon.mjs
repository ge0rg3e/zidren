// Run from the repository root after packaging examples/cloudflare-neon.
import { Miniflare } from "miniflare";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { PGlite } from "@electric-sql/pglite";

const root = "examples/cloudflare-neon";
const pkg = root + "/dist/cloudflare";
const db = new PGlite();
await db.exec(await readFile("crates/zidren-actions/src/identity/postgres.sql", "utf8"));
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
    const { rows } = await db.query(query, params);
    return Response.json({ rows });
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
  const post = (path, body, session = "") => send(path, {
    method: "POST",
    headers: { ...headers, cookie: headers.cookie + "; " + session },
    body: JSON.stringify(body),
  });
  const read = (path, cookie) => send(path, { headers: { cookie } });
  const sessionCookie = async response => {
    assert.equal(response.status, 201, await response.text());
    const cookie = response.headers.get("set-cookie");
    assert.match(cookie, /^__Host-zidren-auth=[0-9a-f]{64}; Path=\/; Max-Age=604800; HttpOnly; SameSite=Lax; Secure$/);
    return cookie.split(";")[0];
  };
  assert.equal((await send("/api/items")).status, 403);
  assert.equal((await post("/api/items", { title: "Anonymous" })).status, 403);
  assert.equal(calls.length, 0);
  const credentials = { email: "Alice@example.org", password: "example password A" };
  assert.equal((await post("/api/auth/register", { ...credentials, password: "short" })).status, 422);
  const alice = await sessionCookie(await post("/api/auth/register", credentials));
  const session = await (await read("/api/auth/session", alice)).json();
  assert.equal(session.user.email, "alice@example.org");
  assert.ok(!JSON.stringify(session).includes("password"));
  const user = (await db.query("SELECT password_hash FROM zidren_users")).rows[0];
  assert.match(user.password_hash, /^\$argon2id\$/);
  assert.equal((await post("/api/auth/register", credentials)).status, 422);
  assert.equal((await post("/api/items", { title: "  " }, alice)).status, 422);
  const title = "Sam's café $1";
  const created = await post("/api/items", { title, user_id: 999 }, alice);
  assert.equal(created.status, 201);
  const item = { id: 1, title };
  assert.deepEqual(await created.json(), [item]);
  for (const { request, query } of calls) {
    assert.equal(request.url, "https://api.us-east-2.aws.neon.tech/sql");
    assert.equal(request.headers.get("Neon-Connection-String"), connection);
    assert.equal(request.method, "POST");
    assert.ok(!query.includes(title));
  }
  assert.deepEqual(calls.find(c => c.query.includes("INSERT INTO zidren_items")).params, [title, String(session.user.id)]);
  assert.deepEqual(await (await read("/api/items", alice)).json(), [item]);
  assert.deepEqual(await (await read("/api/items/1", alice)).json(), item);
  const bob = await sessionCookie(await post("/api/auth/register", { ...credentials, email: "bob@example.org" }));
  assert.deepEqual(await (await read("/api/items", bob)).json(), []);
  assert.equal((await read("/api/items/1", bob)).status, 404);
  const logout = await post("/api/auth/logout", {}, alice);
  assert.match(logout.headers.get("set-cookie"), /Max-Age=0/);
  assert.equal((await read("/api/items", alice)).status, 403);
  assert.equal((await post("/api/auth/login", { ...credentials, password: "wrong password" })).status, 422);
  const fresh = await sessionCookie(await post("/api/auth/login", credentials));
  assert.notEqual(fresh, alice);
  assert.deepEqual(await (await read("/api/items", fresh)).json(), [item]);
  await db.exec("UPDATE zidren_sessions SET expires=0");
  assert.equal((await read("/api/items", fresh)).status, 403);
  await db.query("INSERT INTO zidren_totp VALUES ($1, 'secret', 0)", [session.user.id]);
  assert.equal((await post("/api/auth/login", credentials)).status, 422);
  await db.exec("UPDATE zidren_attempts SET attempts=8");
  assert.equal((await post("/api/auth/login", credentials)).status, 429);
  fail = true;
  const failure = await read("/api/items", fresh);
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
