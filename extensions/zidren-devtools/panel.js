const status = document.querySelector("#status");
const route = document.querySelector("#route");
const state = document.querySelector("#state");
const requests = document.querySelector("#requests");

function inspect(expression, callback) {
  chrome.devtools.inspectedWindow.eval(expression, (value, exception) => {
    if (exception) {
      status.textContent = "Open a Zidren development page";
      return;
    }
    callback(value);
  });
}

function refresh() {
  inspect(`(() => {
    const tools = window.__zidrenDevtools;
    return tools ? {
      route: location.pathname,
      state: tools.getState?.() ?? {},
      requests: tools.requests ?? []
    } : null;
  })()`, data => {
    if (!data) {
      status.textContent = "Open a Zidren development page";
      return;
    }
    status.textContent = "Connected";
    route.textContent = data.route;
    state.textContent = JSON.stringify(data.state, null, 2);
    requests.textContent = JSON.stringify(data.requests, null, 2);
  });
}

refresh();
setInterval(refresh, 500);
