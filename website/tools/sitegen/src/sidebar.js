(() => {
  const nav = document.getElementById("docs-links");
  const toggle = document.getElementById("docs-toggle");
  const close = document.querySelector(".drawer-close");
  const mobile = matchMedia("(max-width: 820px)");
  const background = document.querySelectorAll("header, .docs > article, .toc, footer");
  close.tabIndex = 0;
  close.setAttribute("role", "button");

  function syncDrawer() {
    const open = mobile.matches && toggle.checked;
    for (const element of background) element.inert = open;
    toggle.checked = open;
    toggle.tabIndex = open ? -1 : 0;
    if (open) requestAnimationFrame(() => {
      if (toggle.checked) close.focus({ preventScroll: true });
    });
  }
  // Native label activation can scroll a long article back to the header.
  for (const label of toggle.labels) {
    label.addEventListener("click", event => {
      event.preventDefault();
      toggle.click();
    });
  }
  toggle.addEventListener("change", () => {
    syncDrawer();
    if (!toggle.checked) toggle.focus({ preventScroll: true });
  });
  document.addEventListener("keydown", event => {
    if (!mobile.matches) return;
    if ((toggle.checked && event.key === "Escape") ||
        (event.target === close && ["Enter", " "].includes(event.key)) ||
        (event.target === toggle && event.key === "Enter")) {
      event.preventDefault();
      toggle.click();
    }
  });
  function resetDrawer() {
    toggle.checked = false;
    syncDrawer();
  }
  mobile.addEventListener("change", resetDrawer);
  window.addEventListener("pageshow", event => {
    if (event.persisted) resetDrawer();
  });

  const key = "zidren.docs.sidebar";
  const groups = [...nav.querySelectorAll("details")];
  try {
    const saved = JSON.parse(sessionStorage.getItem(key));
    sessionStorage.removeItem(key);
    if (saved?.path === location.pathname && !mobile.matches) {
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
