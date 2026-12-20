(() => {
  const paths = {
    "auth.sign_up_email": "register",
    "auth.sign_in_email": "login",
    "auth.sign_out": "logout",
  };
  document.addEventListener("submit", async event => {
    const form = event.target;
    const action = paths[form.dataset.zidrenAccount];
    if (typeof action !== "string") return;
    event.preventDefault();
    if (form.getAttribute("aria-busy") === "true") return;
    form.setAttribute("aria-busy", "true");
    const error = form.querySelector('[role="alert"]') || form.appendChild(document.createElement("p"));
    error.setAttribute("role", "alert");
    error.textContent = "";
    try {
      const csrf = await fetch("/_zidren/csrf", {headers: {"x-zidren-request":"1"}, redirect:"error"});
      if (!csrf.ok) throw Error();
      const response = await fetch("/api/auth/" + action, {
        method:"POST", redirect:"error",
        headers: {"content-type":"application/json","x-zidren-csrf":(await csrf.json()).csrf},
        body: JSON.stringify(Object.fromEntries(new FormData(form))),
      });
      const result = await response.json();
      if (!response.ok) {
        error.textContent = result.error || "Check the submitted fields.";
        return;
      }
      form.reset();
      const next = new URL(form.dataset.redirect || "/", location.href);
      location.replace(next.origin === location.origin ? next.href : "/");
    } catch {
      error.textContent = "Could not reach the account service. Please try again.";
    } finally {
      form.removeAttribute("aria-busy");
    }
  });
})();
