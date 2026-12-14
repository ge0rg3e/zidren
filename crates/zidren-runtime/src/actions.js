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

// The release compiler removes unused provider branches.
const enableStripe = true;
const enablePasskeys = true;
async function passkeyResponse(options) {
  const api = globalThis.PublicKeyCredential;
  const create = !!options.user;
  const parse = create ? api?.parseCreationOptionsFromJSON : api?.parseRequestOptionsFromJSON;
  if (!parse || !api.prototype.toJSON) throw "unsupported";
  try {
    const request = {publicKey: parse.call(api, options)};
    const credential = await (create ? navigator.credentials.create(request) : navigator.credentials.get(request));
    if (!credential) throw "cancelled";
    return JSON.stringify(credential.toJSON());
  } catch {
    throw "passkey";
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
    const post = body => fetch(destination, {
      method: "POST", body, mode: "same-origin", redirect: "error",
      headers: { "X-Zidren-Action": "1" }
    });
    const login = enablePasskeys && body.get("_action") === "auth.sign_in_passkey";
    const code = login && body.get("code");
    if (login) body.delete("code");
    let response = await post(body);
    if (response.status !== 200 && response.status !== 422) throw response.status;
    let page = await response.json();
    if (enablePasskeys && response.ok && page.passkey) {
      const credential = await passkeyResponse(page.passkey);
      if (!form.isConnected) return;
      const proof = new URLSearchParams({credential});
      if (code) proof.set("code", code);
      for (const key of ["_action", "_csrf"]) {
        if (body.has(key)) proof.set(key, body.get(key));
      }
      response = await post(proof);
      if (response.status !== 200 && response.status !== 422) throw response.status;
      page = await response.json();
    }
    const { program, reset, redirect } = page;
    if (enableStripe && response.ok && page.stripe_url) {
      const url = new URL(page.stripe_url);
      if (!["https://checkout.stripe.com", "https://billing.stripe.com", "https://invoice.stripe.com"].includes(url.origin)) throw 0;
      return location.assign(url.href);
    }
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
      replacePage(next);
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
    alert.textContent = enablePasskeys && status === "unsupported" ? "Passkeys require a modern browser on HTTPS or localhost." :
      enablePasskeys && status === "passkey" ? "Passkey request cancelled or unavailable. Try again." :
      status === 403 ? "Access denied. Check your session." :
      "Could not confirm the change. Check your connection and try again.";
    form.before(alert);
  }).finally(() => {
    pending.delete(form);
    form.removeAttribute("aria-busy");
  });
});
