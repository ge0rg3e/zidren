(() => {
  const {prefetch, loading, router} = document.currentScript.dataset;
  const pending = new Map(), native = new Set();
  const key = url => url.pathname + url.search;
  function clear() { pending.clear(); native.clear(); }
  for (const event of ["submit", "pagehide", "zidren:navigate"]) addEventListener(event, clear, true);
  function hint(link, strategy) {
    if (!link || navigator.connection?.saveData || document.hidden ||
        (link.getAttribute("prefetch") || prefetch) !== strategy ||
        link.matches("[download],[rel~=external],[target]:not([target=_self])")) return;
    const url = new URL(link.href, location.href), id = key(url);
    if (url.origin !== location.origin || !/^https?:$/.test(url.protocol) || url.username || url.password ||
        id === key(location) || pending.has(id) || native.has(id) || id.startsWith("/_zidren/") ||
        pending.size + native.size >= 24) return;
    if (router === "backend") return;
    if (router !== "yes" || link.hasAttribute("data-reload") || url.pathname.endsWith(".html")) {
      const tag = document.createElement("link");
      native.add(id);
      tag.rel = "prefetch"; tag.as = "document"; tag.href = url.href;
      document.head.append(tag);
      setTimeout(() => { tag.remove(); native.delete(id); }, 15000);
      return;
    }
    const task = fetch(url, {mode:"same-origin",redirect:"error",headers:{"X-Zidren-Navigation":"1","X-Zidren-Prefetch":"1"}})
      .then(r => r.ok && r.headers.get("X-Zidren-Prefetch") === "1" ? r : null)
      .catch(() => null);
    pending.set(id, task);
    setTimeout(() => { if (pending.get(id) === task) pending.delete(id); }, 10000);
  }
  for (const event of ["pointerover","focusin"])
    document.addEventListener(event, e => hint(e.target.closest?.("a[href]"), "hover"));
  if ("IntersectionObserver" in window) {
    const observer = new IntersectionObserver(items => {
      for (const item of items) if (item.isIntersecting) {
        observer.unobserve(item.target);
        hint(item.target, "viewport");
      }
    });
    function scan() {
      observer.disconnect();
      document.querySelectorAll('a[href]').forEach(a => {
        if ((a.getAttribute("prefetch") || prefetch) === "viewport") observer.observe(a);
      });
    }
    document.addEventListener("DOMContentLoaded", scan);
    document.addEventListener("zidren:navigate", scan);
  }
  const screens = JSON.parse(loading || "[]");
  window.__zidrenHints = {
    take(url) {
      const task = pending.get(key(url));
      pending.delete(key(url));
      return task;
    },
    show(url) {
      const parts = url.pathname.split("/");
      const match = screens.find(([dir]) => dir.split("/").every((s,i) => !s || s === parts[i] || (s.startsWith("[") && parts[i])));
      if (!match) return;
      const panel = document.createElement("div");
      panel.setAttribute("role","status");
      panel.setAttribute("data-zidren-loading","");
      panel.innerHTML = match[1];
      const timer = setTimeout(() => document.body.append(panel), 150);
      return () => { clearTimeout(timer); panel.remove(); };
    }
  };
})();
