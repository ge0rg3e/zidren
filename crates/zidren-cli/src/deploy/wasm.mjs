import wasm from './api.wasm';
const fail = (status, error) => Response.json({ error }, { status });

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === "/api" || url.pathname.startsWith("/api/") || url.pathname === "/_zidren/csrf") {
      return handle(request, url, env);
    }
    const asset = await env.ASSETS.fetch(request);
    if ((asset.status !== 404 && asset.status !== 405) || url.pathname.startsWith("/_zidren/") || !hasPages) return asset;
    try {
      const headers = new Headers({ "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
      const { api, write, read } = instance(headers);
      write(new TextEncoder().encode(JSON.stringify([request.method, url.pathname, url.search.slice(1)])));
      const status = api.page();
      if (!status) return asset;
      if (status === 405) headers.set("Allow", "GET, HEAD");
      return new Response(request.method === "HEAD" ? null : read(), { status, headers });
    } catch {
      return new Response("Internal server error.", { status: 500 });
    }
  },
};

const hasPages = WebAssembly.Module.exports(wasm).some(entry => entry.name === "page");

function instance(responseHeaders) {
  const api = new WebAssembly.Instance(wasm, {
    zidren: {
      random_bytes(ptr, len) {
        crypto.getRandomValues(new Uint8Array(api.memory.buffer, ptr, len));
      },
      set_cookie(ptr, len) {
        responseHeaders.set("Set-Cookie", new TextDecoder().decode(new Uint8Array(api.memory.buffer, ptr, len)));
      },
    },
  }).exports;
  function write(bytes) {
    const ptr = api.allocate(bytes.length);
    new Uint8Array(api.memory.buffer, ptr, bytes.length).set(bytes);
  }
  const read = () => new Uint8Array(api.memory.buffer, api.output(), api.length());
  return { api, write, read };
}

async function handle(request, url, env) {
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
    headers.get("cookie") || "", url.protocol,
  ]));
  try {
    const responseHeaders = new Headers({ "Content-Type": "application/json", "Cache-Control": "no-store" });
    const { api, write, read } = instance(responseHeaders);
    write(input);
    let status = api.run();
    while (status === 0) {
      const query = new TextDecoder().decode(read());
      // An empty buffer signals a database error without exposing provider details.
      const rows = await neon(env.ZIDREN_DATABASE_URL, query).catch(() => new Uint8Array());
      write(rows);
      status = api.resume();
    }
    const body = read();
    return new Response(method === "HEAD" ? null : body, {
      status,
      headers: responseHeaders,
    });
  } catch {
    return fail(500, "Internal server error.");
  }
}

// Neon SQL over HTTP. Only the host sees the connection string.
async function neon(connection, query) {
  const url = new URL(connection);
  if (!["postgres:", "postgresql:"].includes(url.protocol) ||
      !/^ep-[a-z0-9-]+(?:\.[a-z0-9-]+)+\.neon\.tech$/i.test(url.hostname)) {
    throw new Error("Expected a Neon PostgreSQL URL");
  }
  const host = url.hostname.replace(/^[^.]+\./, "api.");
  const response = await fetch("https://" + host + "/sql", {
    method: "POST",
    redirect: "manual",
    headers: {
      "Content-Type": "application/json",
      "Neon-Connection-String": connection,
    },
    body: query,
  });
  if (!response.ok) throw new Error("Neon query failed");
  const { rows } = await response.json();
  if (!Array.isArray(rows)) throw new Error("Invalid Neon response");
  return new TextEncoder().encode(JSON.stringify(rows));
}
