// Each island owns its subscriptions and bindings. The module loader shares
// downloads across instances without sharing their state.
const observer = "IntersectionObserver" in window && new IntersectionObserver(entries => {
  for (const {target, isIntersecting} of entries) if (isIntersecting) {
    observer.unobserve(target);
    activate(target);
  }
});
async function activate(root) {
  if (!root.isConnected || root.dataset.active) return;
  root.dataset.active = "loading";
  try {
    const {default:mount} = await import("./island-runtime.js");
    if (!root.isConnected) return;
    const cleanup = mount(root, JSON.parse(root.dataset.program));
    delete root.dataset.program;
    root.dataset.active = "true";
    window.addEventListener("pagehide", event => {
      if (!event.persisted) cleanup();
    });
  } catch (error) {
    root.dataset.active = "error";
    console.error("Could not activate Zidren island", error);
  }
}
for (const root of document.querySelectorAll("zidren-island[data-program]")) {
  if (root.dataset.when === "visible" && observer) observer.observe(root);
  else if (root.dataset.when === "idle" && window.requestIdleCallback)
    requestIdleCallback(() => activate(root), {timeout: 2000});
  else activate(root);
}
