// One active GET. Keep the current document usable until the next route's CSS is ready.
let transition;
let current = location.pathname + location.search;
let entry = history.state?.zidren ?? 0;
const positions = new Map();
history.scrollRestoration = "manual";
loadScripts([]);

async function prepareStyle(page, signal) {
  const old = document.head.querySelector('link[rel="stylesheet"],style:not([data-zidren-navigation])');
  if (page.stylesheet && old?.getAttribute("href") === page.stylesheet) return () => {};
  if (!page.stylesheet && old?.tagName === "STYLE" && old.textContent === page.css)
    return () => {};
  const next = document.createElement(page.stylesheet ? "link" : "style");
  if (page.stylesheet) {
    next.rel = "stylesheet";
    next.href = page.stylesheet;
    next.media = "not all";
    await new Promise((resolve, reject) => {
      next.onload = resolve;
      next.onerror = () => { next.remove(); reject(); };
      signal.addEventListener("abort", () => { next.remove(); reject(); }, { once: true });
      document.head.append(next);
    });
  } else {
    next.textContent = page.css;
  }
  return () => {
    if (page.stylesheet) next.media = "all";
    else if (page.css) document.head.append(next);
    old?.remove();
  };
}

function positionPage(url, position) {
  let anchor;
  if (url.hash) {
    try { anchor = document.getElementById(decodeURIComponent(url.hash.slice(1))); }
    catch { /* malformed fragment */ }
  }
  const target = anchor || document.querySelector("main,h1");
  if (target) {
    if (!target.hasAttribute("tabindex")) target.setAttribute("tabindex", "-1");
    target.focus({ preventScroll: true });
  }
  if (!position && anchor) anchor.scrollIntoView({behavior:"instant"});
  else window.scrollTo({left:position?.[0] ?? 0, top:position?.[1] ?? 0, behavior:"instant"});
}

// A newer click or history traversal takes priority over a late action.
// The redirect itself belongs to the queue and cannot wait for that queue.
navigateAfterAction = url => {
  if (!transition || transition.signal.aborted) return visit(url, false, null);
};

async function visit(url, back = false, actions = queue, preserveScroll = false) {
  transition?.abort();
  const controller = new AbortController();
  const { signal } = controller;
  transition = controller;
  document.documentElement.setAttribute("aria-busy", "true");
  const dismiss = window.__zidrenHints?.show(url);
  try {
    // Let pending mutations finish before the next loader reads its session.
    await actions;
    if (signal.aborted) return;
    const warm = !back && !preserveScroll && await window.__zidrenHints?.take(url);
    if (signal.aborted) return;
    const response = warm || await fetch(url, {
      mode: "same-origin", redirect: "error", signal,
      headers: { "X-Zidren-Navigation": "1" }
    });
    if (!response.ok || response.headers.get("X-Zidren-Navigation") !== "1") throw 0;
    const page = await response.json();
    if (signal.aborted) return;
    const next = view(page);
    const applyStyle = await prepareStyle(page, signal);
    if (signal.aborted) return;
    dismiss?.();
    function commit() {
      if (signal.aborted) return;
      const previous = [scrollX, scrollY];
      positions.set(entry, previous);
      const panes = new Map();
      for (const pane of document.querySelectorAll("[data-scroll-key]"))
        panes.set(pane.dataset.scrollKey, [pane.scrollLeft, pane.scrollTop]);
      if (back) {
        entry = history.state?.zidren ?? 0;
      } else if (url.href !== location.href) {
        history.pushState({ zidren: ++entry }, "", url);
        positions.delete(entry);
      }
      current = url.pathname + url.search;
      applyStyle();
      updateHead(page);
      replacePage(next);
      mount(page.program, true, actions !== null);
      loadScripts(page.scripts);
      for (const pane of document.querySelectorAll("[data-scroll-key]")) {
        const offset = panes.get(pane.dataset.scrollKey);
        if (offset) pane.scrollTo({left:offset[0], top:offset[1], behavior:"instant"});
      }
      positionPage(url, back ? positions.get(entry) : preserveScroll && !url.hash && previous);
      document.dispatchEvent(new Event("zidren:navigate"));
    }
    if (!document.querySelector("meta[name=zidren-no-transition]") && document.startViewTransition && document.visibilityState === "visible" &&
        !matchMedia("(prefers-reduced-motion: reduce)").matches) {
      const change = document.startViewTransition(commit);
      signal.addEventListener("abort", () => change.skipTransition(), {once:true});
      await change.updateCallbackDone;
    } else commit();
  } catch {
    // Native navigation handles downloads, redirects, errors and older servers.
    if (!signal.aborted) {
      if (back) location.reload();
      else location.assign(url.href);
    }
  } finally {
    dismiss?.();
    if (transition === controller) {
      transition = null;
      document.documentElement.removeAttribute("aria-busy");
    }
  }
}

function localRoute(url) {
  return url.origin === location.origin && /^https?:$/.test(url.protocol) &&
    !url.pathname.startsWith("/_zidren/files/") && !url.username && !url.password && !/\.[^/]+$/.test(url.pathname);
}

document.addEventListener("click", event => {
  if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey ||
      event.shiftKey || event.altKey) return;
  const link = event.target.closest("a[href]");
  if (!(link instanceof HTMLAnchorElement) || link.matches("[download],[data-reload]") ||
      link.relList.contains("external") || (link.target && link.target !== "_self")) return;
  const url = new URL(link.href);
  if (!localRoute(url)) return;
  if (url.pathname + url.search === current && url.href.includes("#")) {
    transition?.abort();
    return;
  }
  event.preventDefault();
  visit(url, false, queue, link.hasAttribute("data-preserve-scroll"));
});

// GET forms replace the action's query, just like native browser submissions.
document.addEventListener("submit", event => {
  const form = event.target, button = event.submitter;
  if (event.defaultPrevented || !(form instanceof HTMLFormElement) ||
      form.matches("[data-reload],[data-zidren-action]") ||
      button?.matches("[data-reload],input[type=image]")) return;
  const attr = name => button?.getAttribute("form" + name) ?? form.getAttribute(name);
  const target = attr("target") ?? document.querySelector("base[target]")?.target;
  if ((target && target !== "_self") || (attr("method") || "get").toLowerCase() !== "get") return;
  const url = new URL(attr("action") || location.href, document.baseURI);
  if (!localRoute(url)) return;
  const fields = new FormData(form, button);
  const search = new URLSearchParams();
  for (const [key, value] of fields) {
    if (typeof value !== "string") return;
    search.append(key, value.replace(/\r?\n|\r/g, "\r\n"));
  }
  url.search = search.toString();
  event.preventDefault();
  visit(url);
});

window.addEventListener("popstate", () => {
  if (location.pathname + location.search !== current) visit(new URL(location.href), true);
  else transition?.abort();
});

// During a history traversal the URL can already be ahead of the visible form.
document.addEventListener("submit", event => {
  if (location.pathname + location.search !== current) event.preventDefault();
  else transition?.abort();
}, true);
