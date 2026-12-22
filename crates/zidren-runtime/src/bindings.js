let queue, navigateAfterAction, listeners, state = new Map();
const enableCopy = true;
const enableFocusGroups = true;
const enableGroups = true;
const enableLists = true;
const enableResources = true;
const enableLive = true;
const enablePolling = true;
const enableHttp = true;
const enableAwait = true;
const enableDynamicUrls = true;
const enableEventFilters = true;

function listen(node, spec, run, signal) {
  if (!enableEventFilters || !/[:|]/.test(spec)) {
    node.addEventListener(spec, run, { signal });
    return;
  }
  const [trigger, ...flags] = spec.split("|");
  const [type, key] = trigger.split(":");
  const keyboard = type === "keydown" || type === "keyup";
  const expected = key === "Space" ? " " : key?.toLowerCase();
  function handle(event) {
    if (flags.includes("self") && event.target !== node) return;
    if (keyboard) {
      if (event.isComposing || (event.repeat && flags.includes("noRepeat"))) return;
      if (expected && event.key.toLowerCase() !== expected) return;
      for (const name of ["ctrl", "alt", "shift", "meta"]) {
        const required = flags.includes(name);
        if ((required || flags.includes("exact")) && event[name + "Key"] !== required) return;
      }
    }
    // A non-matching key must not consume a one-shot handler.
    if (flags.includes("once")) node.removeEventListener(type, handle);
    if (flags.includes("preventDefault")) event.preventDefault();
    if (flags.includes("stopPropagation")) event.stopPropagation();
    run(event);
  }
  node.addEventListener(type, handle, { signal });
}

function focusGroup(root, kind, signal) {
  const tabs = kind === "tabs", list = kind === "listbox";
  const selector = tabs ? '[role="tab"]' : list ? '[role="option"]' : 'button[aria-expanded]';
  const owns = node => node.closest("[data-zidren-focus]") === root;
  const items = () => [...root.querySelectorAll(selector)].filter(node =>
    owns(node) && !node.disabled && node.getAttribute("aria-disabled") !== "true" && node.getClientRects().length);
  const trigger = () => root.querySelector('[aria-haspopup="listbox"]');
  let prefix = "", last = 0;
  if (list) {
    // Let the trigger's handler update aria-expanded and hidden before moving focus.
    root.addEventListener("click", event => {
      if (!owns(event.target)) return;
      const button = trigger();
      if (!button) return;
      if (button.getAttribute("aria-expanded") !== "true") button.focus();
      else if (button.contains(event.target)) {
        const choices = items();
        (choices.find(item => item.getAttribute("aria-selected") === "true") || choices[0])?.focus();
      }
    }, {signal});
  }
  root.addEventListener("keydown", event => {
    if (!owns(event.target) || event.isComposing || event.altKey || event.metaKey || event.ctrlKey) return;
    const key = event.key, button = list && trigger();
    if (button && (key === "Escape" || key === "Tab")) {
      button.focus();
      return;
    }
    const back = tabs ? "ArrowLeft" : "ArrowUp", forward = tabs ? "ArrowRight" : "ArrowDown";
    const typing = list && key.length === 1 && key !== " ";
    if (!typing && ![back, forward, "Home", "End"].includes(key)) return;
    if (!event.target.matches(selector) && event.target !== button) return;
    event.preventDefault();
    if (button && button.getAttribute("aria-expanded") === "false") {
      button.click();
      if (!typing) return;
    }
    const group = items(), n = group.length;
    if (!n) return;
    const index = group.indexOf(document.activeElement);
    let next;
    if (typing) {
      prefix = (event.timeStamp - last > 700 ? "" : prefix) + key.toLowerCase();
      last = event.timeStamp;
      next = group.find(item => item.textContent.trim().toLowerCase().startsWith(prefix));
    } else {
      const rtl = tabs && getComputedStyle(root).direction === "rtl";
      const delta = (key === forward) !== rtl ? 1 : -1;
      next = group[key === "Home" ? 0 : key === "End" ? n - 1 : (index + n + delta) % n];
    }
    next?.focus();
    if (tabs) next?.click();
  }, {signal});
}

function updateHead({title, description, markdown, lang, canonical, social}) {
  document.documentElement.lang = lang || "en";
  document.title = title;
  const head = document.head;
  head.querySelectorAll('link[rel="canonical"],meta[property^="og:"],meta[name^="twitter:"]').forEach(node => node.remove());
  if (canonical) {
    const link = document.createElement("link");
    link.rel = "canonical";
    link.setAttribute("href", canonical);
    head.append(link);
  }
  for (const [key, value] of Object.entries(social || {})) {
    const tag = document.createElement("meta");
    tag.setAttribute(key.startsWith("og:") ? "property" : "name", key);
    tag.content = value;
    head.append(tag);
  }
  let meta = head.querySelector('meta[name="description"]');
  if (description == null) meta?.remove();
  else {
    meta ??= document.createElement("meta");
    meta.name = "description";
    meta.content = description;
    if (!meta.isConnected) head.append(meta);
  }
  let link = head.querySelector('link[rel="alternate"][type="text/markdown"]');
  if (!markdown) link?.remove();
  else {
    link ??= document.createElement("link");
    link.rel = "alternate";
    link.type = "text/markdown";
    link.href = markdown;
    if (!link.isConnected) head.append(link);
  }
}

// Keep track across body replacements, including history traversal.
let loadedScripts;
function loadScripts(scripts) {
  loadedScripts ??= new Set([...document.scripts].map(node => node.src));
  for (const [src, type, defer] of scripts) {
    const url = new URL(src, location.origin);
    if (url.origin !== location.origin || loadedScripts.has(url.href)) continue;
    loadedScripts.add(url.href);
    const script = document.createElement("script");
    script.async = false;
    if (type !== null) script.type = type;
    script.defer = defer;
    script.src = url.href;
    document.head.append(script);
  }
}

function update(node, key, value) {
  if (key === "#text") {
    if (node.textContent !== String(value)) node.textContent = String(value);
    return;
  }
  if (key === "value" && "value" in node) {
    if (node.value !== String(value)) node.value = String(value);
    return;
  }
  if (key === "selectedOptions") {
    const selected = new Set(value);
    for (const option of node.options) option.selected = selected.has(option.value);
    return;
  }
  if (key === "checked" && "checked" in node) node.checked = value;
  if (key === "indeterminate") {
    node.indeterminate = value;
    return;
  }
  if (typeof value === "boolean" && /^(disabled|checked|selected|readonly|required|hidden|multiple|autofocus|open|controls|inert|novalidate|autoplay|loop|muted|reversed)$/i.test(key)) {
    node.toggleAttribute(key, value);
    return;
  }
  if (/^(href|src|action|formaction|xlink:href|data|poster)$/i.test(key)) {
    try {
      if (!["http:", "https:", "mailto:", "tel:"].includes(new URL(value, document.baseURI).protocol)) throw 0;
    } catch {
      node.removeAttribute(key);
      return;
    }
  }
  if (node.getAttribute(key) !== String(value)) node.setAttribute(key, String(value));
}

function evaluator(program, get) {
  function sequence(expr, lists = false) {
    const value = read(expr);
    if (typeof value !== "string" && !(lists && Array.isArray(value))) throw new TypeError("Expected text");
    return value;
  }
  const text = expr => sequence(expr);
  function read([op, a, b]) {
    if (enableAwait && op === "await") {
      const response = read(a);
      if (response.loading) return b === "pending" ? [true] : [];
      if (response.error) return b === "catch" ? [{message:response.error, status:response.status}] : [];
      return b === "then" && response.status ? [response.data] : [];
    }
    switch (op) {
      case "lit": return a;
      case "field": {
        const obj = read(a);
        return obj && Object.hasOwn(obj,b) ? obj[b] : "";
      }
      case "list": return a.map(read);
      case "epoch_days":
      case "month": {
        const iso = text(a), offset = op === "month" ? read(b) : 0;
        const today = new Date().toISOString().slice(0, 10);
        const date = new Date((iso || today) + "T00:00:00Z");
        if (!Number.isInteger(offset) || !(date.getUTCFullYear() >= 1) ||
            date.toISOString().slice(0, 10) !== (iso || today)) throw new TypeError("Invalid date");
        if (op === "epoch_days") return date.getTime() / 86400000;
        date.setUTCMonth(date.getUTCMonth() + offset, 1);
        const year = date.getUTCFullYear(), month = date.getUTCMonth();
        if (!(year >= 1 && year <= 9999)) throw new RangeError("Invalid month offset");
        const label = date.toLocaleString("en-US", {month:"long", timeZone:"UTC"}) + " " + String(year).padStart(4, "0");
        const start = date.getUTCDay() || 7, days = [];
        while (date.getUTCMonth() === month) {
          const iso = date.toISOString().slice(0, 10);
          days.push({iso, number:date.getUTCDate(), today:iso === today});
          date.setUTCDate(date.getUTCDate() + 1);
        }
        return {label, start, days};
      }
      case "ref": {
        const [kind, value] = program[a];
        return kind === "derive" ? read(value) : get(a);
      }
      case "if": {
        const condition = read(a);
        if (typeof condition !== "boolean") throw new TypeError("Expected a boolean condition");
        return read(b[condition ? 0 : 1]);
      }
      case "!": return !read(a);
      case "classes": {
        const names = new Set(text(a).split(/[ \t\n\r\f]+/));
        names.delete("");
        for (const [name, condition] of b) {
          const enabled = read(condition);
          if (typeof enabled !== "boolean") throw new TypeError("Expected a boolean class condition");
          if (enabled) names.add(name);
        }
        return [...names].join(" ");
      }
      case "trim": {
        // Match Rust's Unicode White_Space, including U+0085 and excluding U+FEFF.
        const value = text(a), space = /\p{White_Space}/u;
        let start = 0, end = value.length;
        while (start < end && space.test(value[start])) start++;
        while (start < end && space.test(value[end - 1])) end--;
        return value.slice(start, end);
      }
      case "to_lowercase": return text(a).toLowerCase();
      case "to_uppercase": return text(a).toUpperCase();
      case "len": {
        const value = sequence(a, true);
        return Array.isArray(value) ? value.length : [...value].length;
      }
      case "is_empty": return sequence(a, true).length === 0;
      case "contains": {
        const value = sequence(a, true);
        if (typeof value === "string") return value.includes(text(b));
        const item = read(b);
        if (Array.isArray(item)) throw new TypeError("Expected a scalar list item");
        return value.includes(item);
      }
      case "push": return [...read(a), read(b)];
      case "clear": return [];
      case "reverse": return [...read(a)].reverse();
      case "at": {
        const value = sequence(a, true), index = read(b);
        if (!Number.isInteger(index)) throw new TypeError("Expected an integer index");
        return (Array.isArray(value) ? value : [...value])[index] ?? "";
      }
      case "sort_by": {
        const rows = sequence(a, true), index = read(b);
        const types = ["number", "boolean", "string"];
        if (!Array.isArray(rows) || !Number.isInteger(index) || index < 0 ||
            rows.some(row => !Array.isArray(row) || !types.includes(typeof row[index]))) {
          throw new TypeError("Expected scalar cells at the selected column");
        }
        const key = value => typeof value === "string" ? value.toLowerCase() : value;
        return [...rows].sort((x, y) => {
          const left = key(x[index]), right = key(y[index]);
          return types.indexOf(typeof left) - types.indexOf(typeof right) ||
            (left < right ? -1 : left > right ? 1 : 0);
        });
      }
      case "filter_rows": {
        const rows = read(a), term = text(b).replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "").toLowerCase();
        if (!Array.isArray(rows) || rows.some(row => !Array.isArray(row) ||
            row.some(cell => !["number","boolean","string"].includes(typeof cell)))) throw new TypeError("Expected rows of scalar values");
        return rows.filter(row => !term || row.some(cell => String(cell).toLowerCase().includes(term)));
      }
      case "remove": {
        const index = read(b);
        return read(a).filter((_, i) => i !== index);
      }
      case "join": {
        const items = read(a);
        if (!Array.isArray(items) || items.some(Array.isArray)) throw new TypeError("Expected a list of scalar values");
        return items.join(text(b));
      }
      case "split": {
        const value = text(a), separator = text(b);
        return separator === "" ? [...value] : value.split(separator);
      }
      case "starts_with": return text(a).startsWith(text(b));
      case "ends_with": return text(a).endsWith(text(b));
      case "&&": return read(a) && read(b);
      case "||": return read(a) || read(b);
      case "==": return read(a) === read(b);
      case "!=": return read(a) !== read(b);
      case "<": return read(a) < read(b);
      case ">": return read(a) > read(b);
      case "<=": return read(a) <= read(b);
      case ">=": return read(a) >= read(b);
      case "+": return read(a) + read(b);
      case "-": return read(a) - read(b);
      case "*": return read(a) * read(b);
      case "/": return Math.trunc(read(a) / read(b));
      case "%": return read(a) % read(b);
    }
  }
  return read;
}

// Only the compiler supplies markup. Escape every interpolation before parsing,
// including values placed inside quoted attributes such as the CSRF field.
function view({html, program}) {
  const template = document.createElement("template");
  const last = program.at(-1);
  if (last?.[0] === "view") {
    const read = evaluator(program, id => program[id][2]);
    template.innerHTML = last[1].map(part => typeof part === "string" ? part :
      String(read(part)).replaceAll("&", "&amp;").replaceAll("<", "&lt;")
        .replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;")
    ).join("");
  } else template.innerHTML = html;
  return template.content;
}

function start(program, scripts) {
  document.body.replaceChildren(view({program}));
  mount(program);
  loadScripts(scripts);
}

// Keep shared layout stylesheets connected. Removing and reinserting even the
// same link can trigger a fresh request and a frame without the layout CSS.
function replacePage(next) {
  const body = document.body;
  const sheets = root => Array.from(root.children).filter(node =>
    node.matches('link[rel~="stylesheet"][href^="/"]:not([data-zidren-b])'));
  const live = sheets(body);
  if (!live.length) return body.replaceChildren(next);
  const incoming = sheets(next);
  if (live.length !== incoming.length || live.some((link, i) => !link.isEqualNode(incoming[i])))
    return body.replaceChildren(next);
  for (const node of Array.from(body.childNodes)) {
    if (!live.includes(node)) node.remove();
  }
  for (const [i, link] of live.entries()) {
    while (next.firstChild !== incoming[i]) body.insertBefore(next.firstChild, link);
    incoming[i].remove();
  }
  body.append(next);
}

function mount(program, reset = false, navigation = false, root = document) {
  listeners?.abort();
  listeners = new AbortController();
  const { signal } = listeners;
  /* dev:mount */
  const previous = state;
  state = new Map();
  // Keep named stores even when an intermediate route has no subscribers.
  // Session or organization resets discard the entire previous state.
  if (!reset || navigation) {
    for (const [key, value] of previous) {
      if (typeof key === "string" && key.startsWith("$store:")) state.set(key, value);
    }
  }
  const subscribers = [];
  const dirty = new Set();
  let active;
  function observe(effect, owner) {
    const run = () => {
      // Short-circuit expressions can read a different set of bindings each time.
      for (const group of run.groups) group.delete(run);
      run.groups.length = 0;
      const outer = active;
      active = run;
      try { effect(); } catch (error) {
        if (!owner?.recover) throw error;
        owner.recover();
      } finally { active = outer; }
    };
    run.groups = [];
    owner?.push(() => {
      dirty.delete(run);
      for (const group of run.groups) group.delete(run);
    });
    run();
  }
  function stateKey(id) {
    const [kind, key] = program[id];
    return kind === "resource" || (enableLive && kind === "live") ? id : key;
  }
  function get(id) {
    if (active) {
      const group = subscribers[id] ??= new Set();
      if (!group.has(active)) active.groups.push(group);
      group.add(active);
    }
    return state.get(stateKey(id));
  }
  function set(id, next) {
    const key = stateKey(id);
    if (state.get(key) === next) return;
    state.set(key, next);
    subscribers[id]?.forEach(effect => dirty.add(effect));
  }
  function flush() {
    for (let pass = 0; dirty.size; pass++) {
      if (pass >= 100) {
        dirty.clear();
        throw Error("Reactive effect cycle");
      }
      for (const effect of [...dirty]) if (dirty.delete(effect)) effect();
    }
  }
  for (const [kind, key, value] of program) {
    if (kind !== "state") continue;
    const old = (reset ? state : previous).get(key);
    state.set(key, typeof old === typeof value && Array.isArray(old) === Array.isArray(value) ? old : value);
  }
  const forms = new WeakMap();
  const cache = new Map(), pendingRequests = new Map();
  let token;
  function interpolate(template, values) {
    if (!values?.length) return template;
    let i = 0;
    const query = template.indexOf("?");
    const path = template.replace(/\{[^{}]+\}/g, (_, offset) => {
      const value = values[i++];
      if (!["string", "boolean", "number"].includes(typeof value)) throw TypeError();
      const part = String(value);
      if ((query < 0 || offset < query) && (!part || /[/\\]/.test(part))) throw TypeError();
      return encodeURIComponent(part);
    });
    // Reject dot segments before the browser can normalize them to another route.
    const route = path.split("?")[0];
    if (route.split("/").some(part => /^(?:\.|%2e){1,2}$/i.test(part))) throw TypeError();
    return path;
  }
  async function request(id, operation, input, changed = false) {
    if (signal.aborted) return;
    const [, template, initial, manual, ttl, debounce, inputs] = program[id];
    const http = enableHttp && manual && !template;
    const write = http ? operation !== "GET" : manual;
    const current = pendingRequests.get(id);
    if (current?.writing) return;
    current?.abort();
    pendingRequests.delete(id);
    let path = template, external = false;
    if (enableDynamicUrls || http) {
      try {
        if (http) {
          path = interpolate(input.$url, input.$params);
          const url = new URL(path, location.origin);
          external = !path.startsWith("/");
          if (external ? (url.protocol !== "https:" &&
            !(url.protocol === "http:" && ["localhost","127.0.0.1","[::1]"].includes(url.hostname)))
            : url.origin !== location.origin) throw TypeError();
          if (url.username || url.password || /^\/_zidren(?:\/|$)/.test(decodeURIComponent(url.pathname))) throw TypeError();
          for (const [key, value] of Object.entries(input)) {
            if (!key.startsWith("$params:")) continue;
            for (const part of Array.isArray(value) ? value : [value]) {
              if (!["string", "boolean", "number"].includes(typeof part)) throw TypeError();
              url.searchParams.append(key.slice(8), part);
            }
          }
          path = url.href;
        } else if (enableDynamicUrls && inputs?.length) {
          // Read all dependencies even if a parameter is currently invalid.
          path = interpolate(template, inputs.map(read));
        }
      } catch {
        set(id, { ...initial, loading:false, error:"Invalid resource parameter" });
        flush();
        return;
      }
    }
    if (operation === "invalidate") {
      cache.delete(path);
      set(id, { ...initial, loading:false });
      flush();
      return;
    }
    if (operation === "refresh" || (enablePolling && operation === "poll")) cache.delete(path);
    const hit = cache.get(path);
    if (!write && operation === "load" && hit && hit.until > Date.now()) {
      set(id, hit.value);
      flush();
      return;
    }
    const controller = new AbortController();
    controller.writing = write;
    pendingRequests.set(id, controller);
    const options = { signal:controller.signal, mode:"same-origin", redirect:"error", cache:"no-store" };
    // Reading the old response must not subscribe the calling effect to it.
    const prior = changed ? initial : state.get(id);
    if (!enablePolling || operation !== "poll") {
      set(id, { ...prior, loading:true, error:"" });
      flush();
    }
    let timer;
    try {
      if (enableDynamicUrls && changed && debounce) {
        await new Promise(resolve => {
          const timer = setTimeout(resolve, debounce);
          controller.signal.addEventListener("abort", () => {
            clearTimeout(timer);
            resolve();
          }, {once:true});
        });
        if (controller.signal.aborted || signal.aborted) return;
      }
      if (write && !external) {
        token ??= fetch("/_zidren/csrf", { ...options, signal, headers:{"X-Zidren-Request":"1"} })
          .then(async response => {
            if (!response.ok) throw Error();
            return (await response.json()).csrf;
          });
        const csrf = await token;
        if (controller.signal.aborted || signal.aborted) return;
        if (typeof csrf !== "string" || !csrf) throw Error();
        options.method = "POST";
        options.headers = { "Content-Type":"application/json", "X-Zidren-CSRF":csrf };
        if (!http) options.body = JSON.stringify(input);
      }
      if (http) {
        options.method = operation;
        if (external) {
          options.mode = "cors";
          options.credentials = "omit";
          options.referrerPolicy = "no-referrer";
        }
        const headers = new Headers(options.headers);
        const body = Object.create(null);
        for (const [key, value] of Object.entries(input)) {
          if (key.startsWith("$headers:")) headers.set(key.slice(9), value);
          else if (!key.startsWith("$")) body[key] = value;
        }
        if (write && operation !== "DELETE") {
          headers.set("Content-Type","application/json");
          options.body = JSON.stringify(body);
        }
        options.headers = headers;
        if (input.$timeout) timer = setTimeout(() => {
          if (pendingRequests.get(id) !== controller || signal.aborted) return;
          controller.abort();
          pendingRequests.delete(id);
          set(id, { ...initial, loading:false, error:"Request timed out" });
          flush();
        }, input.$timeout);
      }
      const response = await fetch(path, options);
      const json = http && (response.status === 204 || response.status === 205)
        ? null : await response.json().catch(() => undefined);
      if (controller.signal.aborted || signal.aborted) return;
      if (!external && response.status === 403) token = undefined;
      if (!response.ok || json === undefined) {
        set(id, { ...initial, loading:false, status:response.status,
          error:typeof json?.error === "string" && json.error ? json.error :
            http && typeof json?.message === "string" && json.message ? json.message : "Request failed" });
      } else {
        const value = { data:json, status:response.status, loading:false, error:"" };
        if (write && !external) cache.clear();
        else if (ttl) {
          // A live search can produce unbounded distinct URLs on one page.
          cache.delete(path);
          if (cache.size >= 64) cache.delete(cache.keys().next().value);
          cache.set(path, {value,until:Date.now()+1000*ttl});
        }
        set(id, value);
      }
    } catch {
      if (controller.signal.aborted || signal.aborted) return;
      if (write && !external) token = undefined;
      set(id, { ...initial, loading:false, error:"Request failed" });
    } finally {
      if (timer !== undefined) clearTimeout(timer);
      if (pendingRequests.get(id) === controller) pendingRequests.delete(id);
    }
    flush();
  }
  const sockets = enableLive && new Map();
  function connect(id, path, socket) {
    let source, timer, retries = 0;
    const update = changes => {
      if (signal.aborted) return;
      set(id, {...state.get(id), ...changes});
      flush();
    };
    function stop() {
      clearTimeout(timer);
      sockets.delete(id);
      const old = source;
      source = null;
      old?.close();
    }
    function open() {
      if (signal.aborted || source) return;
      const url = new URL(path, location.origin);
      if (socket) url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
      const client = source = socket ? new WebSocket(url) : new EventSource(url);
      client.onopen = () => {
        if (client !== source) return;
        retries = 0;
        if (socket) sockets.set(id, client);
        update({connected:true,loading:false,error:""});
      };
      client.onmessage = event => {
        if (client === source) update({data:event.data});
      };
      const retry = () => {
        if (client !== source) return;
        stop();
        timer = setTimeout(open, Math.min(30000, 500 * 2 ** retries++));
        update({connected:false,loading:true,error:"Connection lost"});
      };
      if (socket) client.onclose = retry;
      else client.onerror = () => {
        if (client !== source) return;
        // EventSource handles transient errors and Last-Event-ID itself.
        if (client.readyState === EventSource.CLOSED) {
          stop();
          update({connected:false,loading:false,error:"Stream closed"});
        } else update({connected:false,loading:true,error:"Connection lost"});
      };
    }
    signal.addEventListener("abort",stop,{once:true});
    addEventListener("pagehide",stop,{signal});
    addEventListener("pageshow",event => {
      if (event.persisted) {
        update({connected:false,loading:true});
        open();
      }
    },{signal});
    open();
  }
  function run(body, assign, read, event) {
    for (const [id, expr] of body) {
      if (expr[0] === "pointer") {
        assign(id, Math.round(expr[1] === "$event.client_x" ? event.clientX : event.clientY));
      } else if (enableLive && expr[0] === "invoke" && expr[1] === "send") {
        const socket = sockets.get(id);
        if (!socket || socket.readyState !== WebSocket.OPEN) {
          set(id,{...state.get(id),error:"Socket is not connected"});
          return;
        }
        socket.send(String(read(expr[2][0][1])));
      } else if (enableResources && expr[0] === "invoke") {
        const input = Object.fromEntries(expr[2].map(([key,value]) => [key,read(value)]));
        request(id, expr[1], input);
      } else assign(id, read(expr));
    }
  }
  const mountSignal = signal;
  function track(local) {
    if (active && !local.effects.has(active)) {
      local.effects.add(active);
      active.groups.push(local.effects);
    }
    return local.value;
  }
  function change(local, value) {
    if (local.value === value) return;
    local.value = value;
    for (const effect of local.effects) dirty.add(effect);
  }
  function each(anchor, items, [item, index, keyed, html, empty], parents, owner) {
    // Drop the static server fallback, including any nested list markup.
    while (anchor.nextSibling && !anchor.nextSibling.matches?.("template[data-zidren-end]"))
      anchor.nextSibling.remove();
    const end = anchor.nextSibling;
    if (!end) throw Error("Missing list boundary");
    const fallback = Symbol();
    let rows = new Map();
    function dispose(row) {
      for (const release of row.cleanup) release();
      while (row.start.nextSibling !== row.end) row.start.nextSibling.remove();
      row.start.remove();
      row.end.remove();
    }
    owner?.push(() => rows.forEach(dispose));
    observe(() => {
      const values = items();
      if (!Array.isArray(values)) throw TypeError("Expected a list in {#each}");
      const order = new Map();
      for (let i = 0; i < values.length; i++) {
        const id = typeof keyed === "string" ? values[i]?.[keyed] : keyed ? values[i] : i;
        if (keyed && typeof id !== "string" && !Number.isSafeInteger(id)) throw TypeError("Expected string or integer key");
        if (order.has(id)) throw Error("Duplicate key in {#each}");
        order.set(id, i);
      }
      if (!values.length && empty) order.set(fallback, 0);
      for (const [key, row] of rows) if (!order.has(key)) dispose(row);
      const next = new Map();
      let cursor = anchor.nextSibling;
      for (const [key, i] of order) {
        let row = rows.get(key);
        if (!row) {
          const content = document.createElement("template");
          content.innerHTML = key === fallback ? empty : html;
          const nodes = content.content.querySelectorAll("[data-zidren-b]");
          const locals = new Map(parents);
          locals.set(item, { value: values[i], effects: new Set() });
          locals.set(index, { value: i, effects: new Set() });
          row = { start: document.createComment(""), end: document.createComment(""), cleanup: [], locals };
          /* dev:row */
          cursor.before(row.start, content.content, row.end);
          row.cleanup.recover = owner?.recover;
          attach(nodes, locals, row.cleanup, anchor.closest("zidren-boundary"));
        } else {
          if (cursor !== row.start) {
            let node = row.start;
            while (node) {
              const after = node.nextSibling;
              cursor.before(node);
              if (node === row.end) break;
              node = after;
            }
          }
          change(row.locals.get(item), values[i]);
          change(row.locals.get(index), i);
        }
        next.set(key, row);
        cursor = row.end.nextSibling;
      }
      rows = next;
    }, owner);
  }
  function attach(nodes, locals, owner, container = null) {
    const children = new Set();
    const lookup = id => {
      if (locals && program[id][0] === "local") {
        if (!locals.has(id)) locals.set(id, { value: program[id][2], effects: new Set() });
        return track(locals.get(id));
      }
      return get(id);
    };
    const assign = (id, value) => locals?.has(id) ? change(locals.get(id), value) : set(id, value);
    const read = evaluator(program, lookup);
    const watch = effect => observe(effect, owner);
    const controller = owner && new AbortController();
    if (owner) owner.push(() => controller.abort());
    const signal = controller?.signal || listeners.signal;
    for (const node of nodes) {
      if (!node.isConnected) continue;
      const boundary = node.closest("zidren-boundary");
      if (boundary && boundary !== container) {
        let child = boundary;
        while (child.parentElement?.closest("zidren-boundary") &&
               child.parentElement.closest("zidren-boundary") !== container)
          child = child.parentElement.closest("zidren-boundary");
        if (children.has(child)) continue;
        children.add(child);
        const cleanup = [];
        const dispose = () => cleanup.splice(0).forEach(release => release());
        owner?.push(dispose);
        cleanup.recover = () => {
          const fallback = child.firstElementChild;
          if (!fallback?.matches("template[data-zidren-fallback]")) return;
          dispose();
          child.replaceWith(fallback.content);
        };
        attach(child.querySelectorAll("[data-zidren-b]"), locals, cleanup, child);
        continue;
      }
      for (const id of node.getAttribute("data-zidren-b").split(" ")) {
        if (signal.aborted) break;
        const [kind, key, value] = program[id];
        if ((kind === "bind" || (enableGroups && kind === "group")) && node.form) {
          const form = node.form;
          if (!forms.has(form)) {
            const ids = new Map();
            forms.set(form, ids);
            form.addEventListener("reset", event => queueMicrotask(() => {
              if (mountSignal.aborted || event.defaultPrevented) return;
              for (const restore of ids.values()) restore();
              flush();
            }), { signal: mountSignal });
          }
          const field = kind === "bind" ? value : key;
          const ids = forms.get(form);
          const token = {};
          ids.set(token, () => assign(field, program[field][2]));
          owner?.push(() => ids.delete(token));
        }
        if (enableLists && kind === "each") {
          each(node, () => read(key), value, locals, owner);
          continue;
        }
        if (kind === "watch") watch(() => update(node, key, read(value)));
        if (enableGroups && kind === "group") {
          const multiple = node.type === "checkbox";
          watch(() => {
            const selected = lookup(key), option = read(value);
            update(node, "value", option);
            update(node, "checked", multiple ? selected.includes(option) : selected === option);
          });
          node.addEventListener("input", () => {
            const option = read(value);
            if (multiple) {
              const selected = lookup(key);
              if (selected.includes(option) === node.checked) return;
              assign(key, node.checked ? [...selected, option] : selected.filter(item => item !== option));
            } else if (node.checked) assign(key, option);
            flush();
          }, { signal, capture: true });
        }
        if (enableCopy && kind === "copy") {
          let timer;
          node.addEventListener("click", async () => {
            const target = document.getElementById(key);
            let status = "error";
            try {
              if (target) {
                await navigator.clipboard.writeText(target.textContent);
                status = "copied";
              }
            } catch { /* Clipboard permissions depend on the browser and origin. */ }
            if (signal.aborted) return;
            node.dataset.zidrenCopy = status;
            clearTimeout(timer);
            timer = setTimeout(() => delete node.dataset.zidrenCopy, 1800);
          }, {signal});
        }
        if (enableFocusGroups && kind === "focus") focusGroup(node, key, signal);
        if (kind === "event") listen(node, key, event => {
          try { run(value, assign, read, event); }
          catch (error) {
            if (!owner?.recover) throw error;
            owner.recover();
          }
          flush();
        }, signal);
        if (kind === "bind" && key === "drag") {
          const vertical = () => node.getAttribute("data-axis") === "y";
          function move(event) {
            if (!node.hasPointerCapture(event.pointerId)) return;
            const rect = node.getBoundingClientRect();
            const parent = node.hasAttribute("data-drag-parent") ? node.parentElement.getBoundingClientRect() : rect;
            const fraction = vertical() ? (event.clientY - parent.top) / parent.height : (event.clientX - parent.left) / parent.width;
            setValue(null, fraction);
          }
          function setValue(key, fraction) {
            if (node.getAttribute("aria-disabled") === "true") return;
            const min = Number(node.getAttribute("aria-valuemin") ?? 0);
            const max = Number(node.getAttribute("aria-valuemax") ?? 100);
            const step = Number(node.getAttribute("data-step") ?? 1);
            if (!(max > min && step > 0)) return;
            const current = lookup(value);
            let next;
            switch (key) {
              case "Home": next = min; break;
              case "End": next = max; break;
              case "ArrowLeft": next = current - step; break;
              case "ArrowRight": next = current + step; break;
              case "ArrowDown": next = current + (vertical() ? step : -step); break;
              case "ArrowUp": next = current + (vertical() ? -step : step); break;
              default: next = min + Math.round(fraction * (max - min) / step) * step;
            }
            if (!Number.isSafeInteger(next)) return;
            assign(value, Math.max(min, Math.min(max, next)));
            flush();
          }
          node.addEventListener("pointerdown", event => {
            if (!event.isPrimary || event.button !== 0 || node.getAttribute("aria-disabled") === "true") return;
            node.setPointerCapture(event.pointerId);
            move(event);
          }, {signal});
          node.addEventListener("pointermove", move, {signal});
          node.addEventListener("keydown", event => {
            if (!["Home","End","ArrowUp","ArrowDown","ArrowLeft","ArrowRight"].includes(event.key)) return;
            event.preventDefault();
            setValue(event.key);
          }, {signal});
          continue;
        }
        if (kind === "bind") {
          watch(() => update(node, key, lookup(value)));
          node.addEventListener(key === "open" ? "toggle" : "input", () => {
            const next = key === "selectedOptions" ? Array.from(node.selectedOptions, option => option.value) :
              typeof lookup(value) === "number" ? Math.trunc(Number(node[key]) || 0) : node[key];
            assign(value, next);
            flush();
          }, { signal, capture: true });
        }
      }
    }
  }
  if (enableResources) {
    signal.addEventListener("abort", () => pendingRequests.forEach(c => c.abort()), {once:true});
    program.forEach(([kind,,initial], id) => {
      if (kind === "resource") state.set(id,initial);
    });
  }
  if (enableLive) program.forEach(([kind,,initial], id) => {
    if (kind === "live") state.set(id,initial);
  });
  attach(root.querySelectorAll("[data-zidren-b]"));
  const read = evaluator(program,get);
  program.forEach(([kind, key, body, write], id) => {
    if (enableLive && kind === "live") connect(id,key,write);
    if (enableResources && kind === "resource" && !write) {
      if (enableDynamicUrls && program[id][6]?.length) {
        let changed = false;
        observe(() => {
          request(id, "load", undefined, changed);
          changed = true;
        });
      } else request(id, "load");
    }
    if (enablePolling && kind === "poll") {
      const tick = () => {
        if (!document.hidden && !pendingRequests.has(key)) request(key, "poll");
      };
      const timer = setInterval(tick, body);
      signal.addEventListener("abort", () => clearInterval(timer), {once:true});
      document.addEventListener("visibilitychange", tick, {signal});
    }
    if (kind !== "hook") return;
    const call = () => run(body,set,read);
    if (key === "effect") observe(call);
    if (key === "on_mount") call();
    if (key === "on_destroy") signal.addEventListener("abort",call,{once:true});
  });
  flush();
}
