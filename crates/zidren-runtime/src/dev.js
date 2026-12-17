// Development only. Keep the last working page mounted through compile errors.
function watchDev(version, navigation) {
  loadScripts([]);
  const events = new EventSource("/_zidren/events");
  let overlay, controller;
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
      let style = document.head.querySelector("style:not([data-zidren-navigation])");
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

// Called from the development copy of mount before the first reactive effect.
function inspectMount(program, get, set, flush, change) {
  window.__zidrenDevtools?.dispose?.();
  if (Object.getOwnPropertyDescriptor(window, "$n")?.get?.zidren) delete window.$n;
  const locals = new WeakMap(), ids = new WeakMap();
  const listenersId = performance.timeOrigin + performance.now();
  let next = 1, nodes = new Map(), picked, highlight, picker;
  const secret = /password|secret|token|csrf|cookie|authorization|nonce/i;
  const safe = (key, value) => secret.test(key) ? "[hidden]" :
    Array.isArray(value) ? value.slice(0, 60).map(v => safe("", v)) :
    value && typeof value === "object" ? "[object]" :
    typeof value === "string" ? value.slice(0, 500) : value;

  function snapshot() {
    const tree = [], stack = [];
    nodes = new Map();
    function add(node, kind, name, attrs = []) {
      if (!ids.has(node)) ids.set(node, next++);
      const id = ids.get(node);
      const entry = { id, kind, name, attrs, parent: stack.at(-1)?.id, events: [] };
      tree.push(entry);
      nodes.set(id, { node, entry });
      return entry;
    }
    function visit(parent, scope) {
      let row = scope;
      const depth = stack.length;
      for (const node of parent.childNodes) {
        if (tree.length >= 5000) break;
        if (node.nodeType === 8) {
          if (locals.has(node)) row = locals.get(node) || scope;
          if (node.data === "/zd") {
            if (stack.length > depth) stack.pop();
            continue;
          }
          if (!/^zd:\d+$/.test(node.data)) continue;
          const op = program[Number(node.data.slice(3))];
          if (op?.[0] !== "inspect") continue;
          const [, source, props, refs] = op;
          const name = source.startsWith("/") ? "App" : source.startsWith("@") ? "Layout" : source;
          const item = add(node, "component", name);
          item.source = source;
          const read = evaluator(program, id => program[id][0] === "local" ?
            (row?.get(id)?.value ?? program[id][2]) : get(id));
          function value(key, expr) {
            try { return safe(key, read(expr)); } catch { return "[unavailable]"; }
          }
          item.attrs = Object.entries(props).map(([k, expr]) => [k, value(k, expr)]);
          item.state = Object.entries(refs).map(([k, id]) => [
            k, value(k, ["ref", id]), !secret.test(k) && ["state","local"].includes(program[id][0])
          ]);
          Object.assign(nodes.get(item.id), { refs, row });
          stack.push(item);
        } else if (node.nodeType === 3 && node.data.trim()) {
          add(node, "text", node.data.trim().slice(0, 300));
        } else if (node.nodeType === 1 && !node.matches("script,style,template,link,[data-zidren-diagnostic]")) {
          const attrs = [...node.attributes].filter(a => !a.name.startsWith("data-zidren-")
            && !secret.test(a.name) && !["value","srcdoc"].includes(a.name))
            .map(a => [a.name, safe(a.name, /^(href|src|action)$/.test(a.name) ? a.value.split(/[?#]/)[0] : a.value)]);
          const item = add(node, "element", node.localName, attrs);
          const owner = stack.findLast(n => n.kind === "component");
          for (const binding of node.dataset.zidrenB?.split(" ") || []) {
            const [kind, event] = program[binding] || [];
            if (kind !== "event") continue;
            item.events.push(event);
            if (owner && !owner.events.includes(event)) owner.events.push(event);
          }
          stack.push(item);
          visit(node, row);
          stack.pop();
        }
      }
      stack.length = depth;
    }
    visit(document.body);
    const selection = picked && ids.get(picked);
    picked = null;
    return { tree, selection, mount: listenersId, route: location.pathname, picking: !!picker, truncated: tree.length >= 5000 };
  }

  function paint(id) {
    highlight?.remove();
    const target = nodes.get(id)?.node;
    if (!target?.isConnected) return;
    const range = document.createRange();
    range.selectNode(target);
    if (target.nodeType === 8) {
      let depth = 1;
      for (let n = target.nextSibling; n; n = n.nextSibling) {
        if (n.nodeType !== 8) continue;
        if (n.data.startsWith("zd:")) depth++;
        if (n.data === "/zd" && !--depth) { range.setEndBefore(n); break; }
      }
    }
    const box = range.getBoundingClientRect();
    highlight = document.createElement("div");
    highlight.style.cssText = "position:fixed;pointer-events:none;z-index:2147483647;background:#4285f43d;outline:1px solid #4285f4";
    Object.assign(highlight.style, { left: box.x+"px", top: box.y+"px", width: box.width+"px", height: box.height+"px" });
    document.documentElement.append(highlight);
    const overlay = highlight;
    setTimeout(() => overlay.remove(), 1800);
  }
  function stop() {
    picker?.abort();
    picker = null;
    paint();
  }
  window.__zidrenDevtools = {
    locals, snapshot, paint, dispose: stop,
    select(id) {
      const current = nodes.get(id);
      if (!current || ("$n" in window && !Object.getOwnPropertyDescriptor(window, "$n")?.get?.zidren)) return;
      const getter = () => current.entry.kind === "component" ?
        nodes.get(id)?.entry : current.node;
      getter.zidren = true;
      Object.defineProperty(window, "$n", { configurable: true, get: getter });
    },
    pick(enabled) {
      stop();
      if (!enabled) return;
      picker = new AbortController();
      const options = { capture: true, signal: picker.signal };
      document.addEventListener("pointermove", e => paint(ids.get(e.target)), options);
      document.addEventListener("click", e => {
        e.preventDefault();
        e.stopImmediatePropagation();
        picked = e.target;
        stop();
      }, options);
      document.addEventListener("keydown", e => { if (e.key === "Escape") stop(); }, options);
      const active = picker;
      setTimeout(() => { if (picker === active) stop(); }, 15000);
    },
    edit(id, key, value) {
      const current = nodes.get(id);
      if (!current?.node.isConnected || !current.entry.state?.some(([k,,editable]) => k === key && editable)) return false;
      const binding = current.refs[key];
      const local = current.row?.get(binding);
      const old = local ? local.value : get(binding);
      if (typeof value !== typeof old || !["boolean","string","number"].includes(typeof old)
          || typeof old === "number" && !Number.isSafeInteger(value)) return false;
      if (local) change(local,value);
      else set(binding, value);
      flush();
      return true;
    }
  };
}

function inspectRow(row) {
  const { locals } = window.__zidrenDevtools;
  locals.set(row.start, row.locals);
  locals.set(row.end, null);
}
