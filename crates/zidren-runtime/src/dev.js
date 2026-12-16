// Development only. Keep the last working page mounted through compile errors.
function watchDev(version, navigation) {
  loadScripts([]);
  const events = new EventSource("/_zidren/events");
  let overlay, controller;
  const tools = window.__zidrenDevtools ??= { state: {}, requests: [] };
  const originalFetch = window.fetch;
  window.fetch = async (...args) => {
    const started = performance.now();
    try {
      const response = await originalFetch(...args);
      tools.requests.unshift({ method: args[1]?.method || "GET", url: String(args[0]), status: response.status, ms: Math.round(performance.now() - started) });
      tools.requests.splice(20);
      return response;
    } catch (error) {
      tools.requests.unshift({ method: args[1]?.method || "GET", url: String(args[0]), error: String(error), ms: Math.round(performance.now() - started) });
      tools.requests.splice(20);
      throw error;
    }
  };
  const panel = document.createElement("aside");
  panel.setAttribute("data-zidren-devtools", "");
  panel.innerHTML = `<style>:host{all:initial;position:fixed;z-index:2147483646;right:16px;bottom:16px;color:#eee;font:12px/1.4 ui-monospace,monospace}button,section{background:#17191f;color:inherit;border:1px solid #454a59;border-radius:8px;padding:7px 10px;box-shadow:0 8px 30px #0005}button{cursor:pointer}section{display:none;width:430px;max-height:60vh;overflow:auto;margin-bottom:8px}pre{white-space:pre-wrap;overflow-wrap:anywhere;margin:8px 0;color:#c8d2e8}strong{color:#8dd6ff}</style><section><strong>Zidren DevTools</strong><pre></pre></section><button>Open DevTools</button>`;
  document.body.append(panel);
  const section = panel.querySelector("section"), output = panel.querySelector("pre"), button = panel.querySelector("button");
  const renderTools = () => {
    const state = tools.getState?.() ?? {};
    output.textContent = `Route  ${location.pathname}\n\nState\n${JSON.stringify(state, null, 2)}\n\nRequests\n${JSON.stringify(tools.requests, null, 2)}`;
  };
  button.onclick = () => { const open = section.style.display === "block"; section.style.display = open ? "none" : "block"; button.textContent = open ? "Open DevTools" : "Refresh DevTools"; renderTools(); };
  setInterval(() => { if (section.style.display === "block") renderTools(); }, 500);

  function report(message) {
    overlay?.remove();
    if (!message) return;
    overlay = document.createElement("aside");
    overlay.setAttribute("data-zidren-diagnostic", "");
    overlay.setAttribute("role", "alert");
    const box = overlay.attachShadow({ mode: "open" });
    box.innerHTML = `
      <style>
        :host { all:initial; position:fixed; z-index:2147483647; inset:16px 16px auto;
          display:block; max-width:860px; margin:auto; background:#211e20; color:white;
          box-shadow:0 12px 50px #0004; padding:20px; border-radius:14px; font:15px/1.5 system-ui }
        strong { color:#ffa77c }
        pre { font:14px/1.6 monospace; max-height:40vh; margin:12px 0 0;
          white-space:pre-wrap; overflow:auto; overflow-wrap:anywhere }
        button { float:right; cursor:pointer; padding:3px 8px; border-radius:6px;
          border:1px solid #fff4; color:inherit; background:none }
      </style>
      <button>Dismiss</button><strong>Zidren · Development error</strong><pre></pre>`;
    box.querySelector("pre").textContent = message;
    box.querySelector("button").onclick = () => overlay.remove();
    document.body.append(overlay);
  }

  async function apply(revision, signal) {
    while (!signal.aborted) {
      // A late GET must never undo a submitted form or a route change.
      const actions = queue;
      await actions;
      if (signal.aborted) return;
      if (document.documentElement.hasAttribute("aria-busy")) {
        await new Promise(resolve => setTimeout(resolve, 50));
        continue;
      }
      const url = location.href;
      const response = await fetch(url, {
        signal, cache: "no-store", mode: "same-origin", redirect: "error",
        headers: { "X-Zidren-Update": "1" }
      });
      if (response.headers.get("X-Zidren-Render") === "server") {
        location.reload();
        return;
      }
      if (response.status === 404) throw Error("The current route no longer exists.");
      if (response.headers.get("X-Zidren-Navigation") !== "1") {
        const text = await response.text();
        const doc = new DOMParser().parseFromString(text, "text/html");
        throw Error(doc.querySelector("pre")?.textContent || text.slice(0, 1000));
      }
      const page = await response.json();
      if (signal.aborted || page.revision !== revision) return;
      if (queue !== actions || url !== location.href || document.documentElement.hasAttribute("aria-busy")) continue;
      if (page.navigation !== navigation) {
        location.reload();
        return;
      }
      const next = view(page);
      const active = document.activeElement;
      const x = scrollX, y = scrollY;
      const token = root => root.querySelector('input[name="_csrf"]')?.value;
      const reset = token(document) && token(next) && token(document) !== token(next);
      report(null);
      let style = document.head.querySelector("style");
      if (!style && page.css) {
        style = document.createElement("style");
        document.head.append(style);
      }
      if (style && style.textContent !== page.css) style.textContent = page.css;
      updateHead(page);
      if (reset) replacePage(next);
      else patch(document.body, next);
      mount(page.program, Boolean(reset));
      loadScripts(page.scripts);
      if (active?.isConnected && active !== document.activeElement) active.focus({preventScroll:true});
      if (!reset) window.scrollTo(x, y);
      version = revision;
      return;
    }
  }

  events.onmessage = event => {
    const { error, revision } = JSON.parse(event.data);
    controller?.abort();
    if (error) return report(error);
    if (revision === version) return;
    controller = new AbortController();
    const { signal } = controller;
    apply(revision, signal).catch(error => {
      if (!signal.aborted) report(error.message);
    });
  };
}
