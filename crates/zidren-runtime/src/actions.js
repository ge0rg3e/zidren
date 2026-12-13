// Reuse matching nodes so edits, focus and scroll containers survive a server action.
function identity(node) {
  if (node.nodeType !== 1) return node.nodeName;
  return JSON.stringify([node.nodeName, node.getAttribute("data-zidren-key"),
    node.getAttribute("id"), node.getAttribute("data-zidren-action"),
    node.getAttribute("name"), node.getAttribute("type")]);
}

function patch(parent, incoming) {
  const available = new Map();
  for (const child of parent.childNodes) {
    const key = identity(child);
    if (!available.has(key)) available.set(key, []);
    available.get(key).push(child);
  }
  let cursor = parent.firstChild;
  for (const fresh of [...incoming.childNodes]) {
    const node = available.get(identity(fresh))?.shift();
    if (!node) {
      parent.insertBefore(fresh, cursor);
      continue;
    }
    if (node !== cursor) parent.insertBefore(node, cursor);
    cursor = node.nextSibling;
    if (node.nodeType !== 1) {
      if (node.nodeValue !== fresh.nodeValue) node.nodeValue = fresh.nodeValue;
      continue;
    }
    for (const name of node.getAttributeNames()) {
      if (name === "open" && node.localName === "details") continue;
      if (name === "aria-busy" && pending.has(node)) continue;
      if (!fresh.hasAttribute(name)) node.removeAttribute(name);
    }
    for (const { name, value } of fresh.attributes) {
      if (node.getAttribute(name) !== value) node.setAttribute(name, value);
    }
    patch(node, fresh);
  }
  while (cursor) {
    const next = cursor.nextSibling;
    cursor.remove();
    cursor = next;
  }
}

const pending = new WeakSet();
document.addEventListener("submit", event => {
  const form = event.target;
  if (event.defaultPrevented || !form.matches("form[data-zidren-action]")) return;
  event.preventDefault();
  if (pending.has(form)) return;
  const destination = location.href;
  const body = new URLSearchParams(new FormData(form, event.submitter));
  const snapshot = new URLSearchParams(new FormData(form)).toString();
  pending.add(form);
  form.setAttribute("aria-busy", "true");
  queue = (queue || Promise.resolve()).then(async () => {
    if (!form.isConnected) return;
    document.querySelector("[data-zidren-error]")?.remove();
    const response = await fetch(destination, {
      method: "POST", body, mode: "same-origin", redirect: "error",
      headers: { "X-Zidren-Action": "1" }
    });
    if (response.status !== 200 && response.status !== 422) throw response.status;
    const page = await response.json();
    const { program, reset, redirect } = page;
    if (response.ok && redirect) {
      const url = new URL(redirect, location.origin);
      if (url.origin !== location.origin) throw 0;
      if (navigateAfterAction) return navigateAfterAction(url);
      return location.assign(url.href);
    }
    updateHead(page);
    const next = view(page);
    const active = document.activeElement;
    if (reset) {
      document.body.replaceChildren(next);
      window.scrollTo(0, 0);
    } else {
      if (response.ok && new URLSearchParams(new FormData(form)).toString() === snapshot) {
        HTMLFormElement.prototype.reset.call(form);
      }
      patch(document.body, next);
    }
    mount(program, reset);
    if (active?.isConnected && active !== document.activeElement) active.focus({preventScroll:true});
  }).catch(status => {
    const alert = document.createElement("p");
    alert.setAttribute("role", "alert");
    alert.setAttribute("data-zidren-error", "");
    alert.textContent = status === 403 ? "Access denied. Check your session." :
      "Could not confirm the change. Check your connection and try again.";
    form.before(alert);
  }).finally(() => {
    pending.delete(form);
    form.removeAttribute("aria-busy");
  });
});
