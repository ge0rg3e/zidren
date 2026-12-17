const $ = id => document.getElementById(id);
const tree = $("tree"), search = $("search");
let data = [], selected, signature, currentRoute, initialized = false, busy = false;
let visible = [], matches = [], lastSelection;
const folded = new Set();
const pressed = id => $(id).getAttribute("aria-pressed") === "true";
function toggle(id, on = !pressed(id)) {
  $(id).setAttribute("aria-pressed", String(on));
  return on;
}

// Only fixed methods are called. All parameters cross the page boundary as JSON.
function call(method, args = [], done = () => {}) {
  let expression = "window.__zidrenDevtools?." + method + "?.(..." + JSON.stringify(args) + ")";
  if (method === "snapshot") {
    // Production has no bridge. Look only for existing frontend markers.
    expression += ` ?? ({ detected: !!(window.__zidrenDevtools ||
      document.querySelector('[data-zidren-b],link[href^="/_zidren/"],script[src^="/_zidren/"]') ||
      [...document.querySelectorAll('script[type="module"]:not([src])')].some(s => s.textContent.includes('/_zidren/'))) })`;
  }
  chrome.devtools.inspectedWindow.eval(expression, (value, error) => done(error ? null : value));
}
function span(parent, cls, text) {
  const node = document.createElement("span");
  node.className = cls;
  node.textContent = text;
  parent.append(node);
  return node;
}
function fields(id, values, owner) {
  const parent = $(id);
  parent.replaceChildren();
  if (!values?.length) return span(parent, "none", "None");
  for (const [key, value, editable] of values) {
    const line = document.createElement("div");
    line.className = "field";
    parent.append(line);
    span(line, "", key + (value === undefined ? "" : ": "));
    if (value === undefined) continue;
    const field = span(line, typeof value, JSON.stringify(value));
    if (!editable || !["string","boolean","number"].includes(typeof value)) continue;
    field.classList.add("edit");
    field.title = "Double-click to edit";
    field.ondblclick = () => {
      const input = document.createElement("input");
      input.value = String(value);
      input.setAttribute("aria-label", key);
      field.replaceWith(input);
      input.select();
      input.onblur = () => input.replaceWith(field);
      input.onkeydown = event => {
        if (event.key === "Escape") input.blur();
        if (event.key !== "Enter") return;
        let next = input.value;
        if (typeof value !== "string") {
          try { next = JSON.parse(next); } catch { next = null; }
          if (typeof next !== typeof value || typeof next === "number" && !Number.isSafeInteger(next)) {
            input.setCustomValidity("Expected a " + typeof value);
            input.reportValidity();
            return;
          }
        }
        input.blur();
        call("edit", [owner.id, key, next], ok => {
          if (!ok) field.title = "Edit rejected. Check the current value.";
          refresh();
        });
      };
    };
  }
}

function render(scroll = false) {
  const map = new Map(data.map(row => [row.id, {...row, children: []}]));
  const roots = [];
  for (const row of map.values()) {
    if (pressed("filter") && row.kind !== "component") continue;
    let parent = map.get(row.parent);
    while (pressed("filter") && parent && parent.kind !== "component") parent = map.get(parent.parent);
    row.owner = parent;
    (parent?.children || roots).push(row);
  }
  let active = map.get(selected);
  if (pressed("filter")) while (active && active.kind !== "component") active = map.get(active.parent);
  active ??= roots[0];
  selected = active?.id;
  if (selected !== lastSelection) {
    lastSelection = selected;
    if (active) call("select", [selected]);
  }
  const query = search.value.toLowerCase().trim();
  matches = query ? [...map.values()].filter(r => (!pressed("filter") || r.kind === "component")
    && [r.name, ...r.attrs.flat()].join(" ").toLowerCase().includes(query)) : [];
  $("matches").textContent = query ? (matches.indexOf(active)+1) + "/" + matches.length : "";
  $("next").disabled = $("prev").disabled = !matches.length;
  if (scroll) for (let p = active?.owner; p; p = p.owner) folded.delete(p.id);
  const fragment = document.createDocumentFragment();
  visible = [];
  let target;
  function draw(row, depth, closing = false) {
    const line = document.createElement("div");
    const isActive = !closing && row === active;
    const open = !folded.has(row.id);
    const branch = row.children.length > 0;
    line.className = "row" + (isActive ? " active" : "") + (!closing && matches.includes(row) ? " match" : "");
    line.style.paddingLeft = (4 + 12 * depth) + "px";
    if (active?.children.length && !folded.has(selected)) {
      let ancestor = row.owner;
      let level = depth - 1;
      while (ancestor && ancestor !== active) { ancestor = ancestor.owner; level--; }
      if (ancestor) line.style.setProperty("--guide", (10 + level * 12) + "px");
    }
    line.dataset.id = row.id;
    if (!closing) {
      visible.push(row);
      line.setAttribute("role","treeitem");
      line.setAttribute("aria-level", depth+1);
      line.setAttribute("aria-selected", isActive);
      if (branch) line.setAttribute("aria-expanded",open);
      if (isActive) target = line;
    }
    const arrow = document.createElement("i");
    if (branch && !closing) arrow.className = open ? "open" : "closed";
    line.append(arrow);
    if (row.kind === "text") span(line,"text",row.name);
    else {
      span(line, "tag", (closing ? "</" : "<") + row.name);
      if (!closing) for (const [name,val] of row.attrs) {
        span(line,"attr"," " + name);
        span(line,"","=");
        span(line,typeof val,JSON.stringify(val));
      }
      span(line,"tag",">");
      if (branch && !open && !closing) {
        span(line,"fold","…");
        span(line,"tag","</" + row.name + ">");
      }
      if (isActive) span(line,"selected","== $n");
    }
    line.onclick = e => {
      tree.focus({preventScroll:true});
      selected = row.id;
      if (branch && (e.target === arrow || e.target.classList.contains("fold")))
        open ? folded.add(row.id) : folded.delete(row.id);
      render();
    };
    fragment.append(line);
    if (!closing && branch && open) {
      for (const child of row.children) draw(child, depth + 1);
      draw(row, depth, true);
    }
  }
  for (const row of roots) draw(row,0);
  tree.replaceChildren(fragment);
  if (scroll) target?.scrollIntoView({block:"nearest"});
  let owner = active;
  while (owner && owner.kind !== "component") owner = map.get(owner.parent);
  fields("props",owner?.attrs,owner);
  fields("events",(active?.events.length ? active.events : owner?.events)?.map(k => [k]),owner);
  fields("state",owner?.state,owner);
}

function move(step) {
  if (!matches.length) return;
  const index = matches.findIndex(r => r.id === selected);
  selected = matches[(index < 0 ? 0 : index+step+matches.length) % matches.length].id;
  render(true);
}
search.oninput = () => { render(); if (matches.length) { selected = matches[0].id; render(true); } };
search.onkeydown = e => { if (e.key === "Enter") move(e.shiftKey ? -1 : 1); };
$("prev").onclick = () => move(-1);
$("next").onclick = () => move(1);
$("filter").onclick = () => { toggle("filter"); render(true); };
$("highlight").onclick = () => { if (!toggle("highlight")) call("paint"); };
$("pick").onclick = () => call("pick", [toggle("pick")]);
tree.onmouseover = e => {
  const row = e.target.closest(".row");
  if (row && !row.contains(e.relatedTarget) && pressed("highlight")) call("paint", [+row.dataset.id]);
};
tree.onmouseleave = () => call("paint");
tree.onkeydown = e => {
  const index = visible.findIndex(r => r.id === selected);
  const row = visible[index];
  if (!row || !e.key.startsWith("Arrow")) return;
  e.preventDefault();
  if (e.key === "ArrowLeft") {
    if (row.children.length && !folded.has(selected)) folded.add(selected);
    else selected = row.owner?.id ?? selected;
  } else if (e.key === "ArrowRight") {
    if (!folded.delete(selected)) selected = row.children[0]?.id ?? selected;
  } else selected = visible[index + (e.key === "ArrowUp" ? -1 : 1)]?.id ?? selected;
  render(true);
};
$("divider").onpointerdown = e => $("divider").setPointerCapture(e.pointerId);
$("divider").onpointermove = e => {
  if ($("divider").hasPointerCapture(e.pointerId))
    document.body.style.setProperty("--pane", (innerWidth-e.clientX)+"px");
};

function refresh() {
  if (busy || document.hidden) return;
  busy = true;
  call("snapshot", [], snapshot => {
    busy = false;
    const connected = Array.isArray(snapshot?.tree);
    document.body.classList.toggle("offline", !connected);
    if (!connected) {
      const reason = !snapshot ? "Chrome could not inspect this page" : snapshot.detected ?
        "Zidren detected. Development inspector unavailable." : "Zidren was not detected on this page";
      if ($("reason").textContent !== reason) $("reason").textContent = reason;
    }
    $("message").hidden = !connected || !snapshot.truncated;
    $("pick").disabled = !connected;
    toggle("pick", !!snapshot?.picking);
    const next = connected ? snapshot.tree : [];
    const key = JSON.stringify(next);
    const route = snapshot && snapshot.route + "#" + snapshot.mount;
    if (key === signature && !snapshot?.selection && currentRoute === route) return;
    if (connected && document.activeElement.closest("aside") && currentRoute === route) return;
    if (currentRoute !== route) {
      initialized = false;
      lastSelection = undefined;
      currentRoute = route;
      folded.clear();
      selected = undefined;
    }
    data = next;
    signature = key;
    if (!initialized && data.length) {
      for (const row of data) if (["h1","strong","option"].includes(row.name)) folded.add(row.id);
      selected = data.find(r => r.kind === "component" && r.state?.length)?.id;
      initialized = true;
    }
    if (snapshot?.selection) selected = snapshot.selection;
    render(!!snapshot?.selection);
  });
}
document.addEventListener("visibilitychange", () => document.hidden ? call("dispose") : refresh());
refresh();
setInterval(refresh, 400);
