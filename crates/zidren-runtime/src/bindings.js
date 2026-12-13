let listeners, state = new Map();

function update(node, key, value) {
  if (key === "#text") {
    if (node.textContent !== String(value)) node.textContent = String(value);
    return;
  }
  if (key === "value" && "value" in node) {
    if (node.value !== String(value)) node.value = String(value);
    return;
  }
  if (key === "checked" && "checked" in node) node.checked = value;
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

function mount(program, reset = false) {
  listeners?.abort();
  listeners = new AbortController();
  const { signal } = listeners;
  const previous = state;
  state = new Map();
  const effects = [];
  const refresh = () => effects.forEach(run => run());
  function read([op, a, b]) {
    switch (op) {
      case "lit": return a;
      case "list": return a.map(read);
      case "ref": {
        const [kind, value] = program[a];
        return kind === "state" ? state.get(value) : read(value);
      }
      case "!": return !read(a);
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
  program.forEach(([kind, key, value], id) => {
    if (kind === "derive") return;
    if (kind === "state") {
      const old = previous.get(key);
      state.set(key, !reset && typeof old === typeof value ? old : value);
      return;
    }
    const node = document.querySelector("[data-zidren-" + id + "]");
    if (!node) return;
    if (kind === "watch") effects.push(() => update(node, key, read(value)));
    if (kind === "event") node.addEventListener(key, () => {
      for (const [index, expr] of value) state.set(program[index][1], read(expr));
      refresh();
    }, { signal });
    if (kind === "bind") {
      const name = program[value][1];
      effects.push(() => update(node, key, state.get(name)));
      node.addEventListener("input", () => {
        const next = typeof state.get(name) === "number" ? Math.trunc(Number(node[key]) || 0) : node[key];
        state.set(name, next);
        refresh();
      }, { signal });
    }
  });
  refresh();
}
