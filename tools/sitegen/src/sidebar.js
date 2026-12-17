(() => {
  const nav = document.getElementById("docs-links");
  const key = "zidren.docs.sidebar";
  const groups = [...nav.querySelectorAll("details")];
  try {
    const saved = JSON.parse(sessionStorage.getItem(key));
    sessionStorage.removeItem(key);
    if (saved?.path === location.pathname && nav.clientHeight) {
      for (const group of groups) {
        group.open = !saved.closed.includes(group.dataset.group);
      }
      nav.dataset.restored = "";
      nav.scrollTop = saved.top;
    }
  } catch {
    // Storage can be disabled. Native links still work.
  }

  nav.addEventListener("click", event => {
    const link = event.target.closest("a");
    if (!link || event.button || event.metaKey || event.ctrlKey ||
        event.shiftKey || event.altKey || event.defaultPrevented) return;
    try {
      sessionStorage.setItem(key, JSON.stringify({
        path: link.pathname,
        top: nav.scrollTop,
        closed: groups.filter(g => !g.open).map(g => g.dataset.group)
      }));
    } catch {
      // Navigation does not depend on persistence.
    }
  });
})();
