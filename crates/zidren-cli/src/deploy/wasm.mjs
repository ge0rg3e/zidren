import wasm from './api.wasm';
const fail = (status, error) => Response.json({ error }, { status });

export default {
  fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === "/api" || url.pathname.startsWith("/api/") || url.pathname === "/_zidren/csrf") {
      return handle(request, url);
    }
    return env.ASSETS.fetch(request);
  },
};

async function handle(request, url) {
  const { headers, method } = request;
  const origin = headers.get("origin");
  if (origin && origin !== url.origin) return fail(403, "Forbidden.");
  if (url.pathname === "/_zidren/csrf") {
    if (method !== "GET" || headers.get("x-zidren-request") !== "1") {
      return fail(403, "Forbidden.");
    }
    const csrf = crypto.randomUUID();
    const secure = url.protocol === "https:" ? "; Secure" : "";
    return Response.json({ csrf }, {
      headers: {
        "Cache-Control": "no-store",
        "Set-Cookie": "zidren_csrf=" + csrf + "; Path=/; HttpOnly; SameSite=Strict" + secure,
      },
    });
  }
  if (method !== "GET" && method !== "HEAD") {
    const csrf = headers.get("x-zidren-csrf");
    const cookies = headers.get("cookie")?.split(/;\s*/) ?? [];
    if (!csrf || !cookies.includes("zidren_csrf=" + csrf)) return fail(403, "Forbidden.");
  }
  if (["POST", "PUT", "PATCH"].includes(method) &&
      headers.get("content-type")?.split(";")[0].trim().toLowerCase() !== "application/json") {
    return fail(415, "Expected application/json.");
  }
  const input = new TextEncoder().encode(JSON.stringify([
    method === "HEAD" ? "GET" : method, url.pathname, url.search.slice(1), await request.text(),
  ]));
  try {
    const api = new WebAssembly.Instance(wasm).exports;
    const ptr = api.allocate(input.length);
    new Uint8Array(api.memory.buffer, ptr, input.length).set(input);
    const status = api.run();
    const body = new Uint8Array(api.memory.buffer, api.output(), api.length());
    return new Response(method === "HEAD" ? null : body, {
      status,
      headers: { "Content-Type": "application/json", "Cache-Control": "no-store" },
    });
  } catch {
    return fail(500, "Internal server error.");
  }
}
