/* Editable folder and display profiles. Uses the settings page's existing save queue. */
(() => {
  const make = (tag, text, cls) => {
    const node = document.createElement(tag);
    if (text) node.textContent = text;
    if (cls) node.className = cls;
    return node;
  };
  const button = (label, action) => {
    const node = make("button", label, "btn");
    node.type = "button";
    node.addEventListener("click", action);
    return node;
  };
  const select = (values, value, label, onChange) => {
    const node = make("select");
    node.setAttribute("aria-label", label);
    for (const [key, title] of values) {
      const option = make("option", title);
      option.value = key;
      node.append(option);
    }
    node.value = value;
    node.addEventListener("change", () => onChange(node.value));
    return node;
  };
  const field = (label, input) => {
    const node = make("label", "", "set");
    node.append(make("span", label), input);
    return node;
  };

  function editor(settings, installed, save) {
    const view = make("div", "", "set col"), folders = make("div", "", "lanes"), profiles = make("div", "", "set col");
    const layout = settings.layouts ??= { folders: [], snapshots: {}, internal: "", external: "" };
    const status = make("p", "", "mut small");
    status.setAttribute("role", "status");
    const name = (label, used) => {
      const value = prompt(label)?.trim();
      if (!value) return null;
      if ([...value].length > 32 || used.some((n) => n.toLowerCase() === value.toLowerCase())) {
        status.textContent = "Choose a unique name of up to 32 characters.";
        return null;
      }
      return value;
    };
    const change = () => { save(); draw(); };
    const moveApp = (id, to) => {
      if (!id) return;
      for (const folder of layout.folders) folder.apps = folder.apps.filter((app) => app !== id);
      if (to) {
        to.apps.push(id);
        settings.hide.visible = settings.hide.visible.filter((app) => app !== id);
        settings.hide.always_hidden = settings.hide.always_hidden.filter((app) => app !== id);
        settings.hide.hidden = (settings.hide.hidden || []).filter((app) => app !== id);
      }
      change();
    };
    const names = new Map(installed.map((app) => [app.id, app.name]));
    function dropHere(node, action) {
      node.addEventListener("dragover", (e) => { e.preventDefault(); node.classList.add("over"); });
      node.addEventListener("dragleave", (e) => { if (!node.contains(e.relatedTarget)) node.classList.remove("over"); });
      node.addEventListener("drop", (e) => {
        e.preventDefault();
        node.classList.remove("over");
        action(e.dataTransfer);
      });
    }
    function appChip(id, canRemove) {
      const title = names.get(id) || id;
      const chip = make("div", title, "achip");
      chip.draggable = true;
      chip.addEventListener("dragstart", (e) => e.dataTransfer.setData("application/x-topframe-app", id));
      if (canRemove) chip.append(button("Remove " + title, () => moveApp(id, null)));
      return chip;
    }
    function draw() {
      const grouped = new Set(layout.folders.flatMap((folder) => folder.apps));
      const unused = make("div", "", "lane");
      unused.append(make("strong", "Other apps"));
      for (const app of installed.filter((a) => !grouped.has(a.id))) unused.append(appChip(app.id, false));
      dropHere(unused, (data) => moveApp(data.getData("application/x-topframe-app"), null));
      folders.replaceChildren(unused);
      layout.folders.forEach((folder, i) => {
        const lane = make("div", "", "lane"), title = make("strong", folder.name, "lane-h");
        title.draggable = true;
        title.addEventListener("dragstart", (e) => e.dataTransfer.setData("application/x-topframe-folder", String(i)));
        lane.append(title);
        for (const id of folder.apps) lane.append(appChip(id, true));
        lane.append(select([["", "Add app…"], ...installed.map((app) => [app.id, app.name])], "", "Add app to " + folder.name, (id) => moveApp(id, folder)));
        lane.append(select([["pill", "Name"], ["symbol", "Symbol"], ["count", "Count"], ["dot", "Status dot"]], folder.style, folder.name + " style", (style) => { folder.style = style; change(); }));
        if (folder.style === "symbol") {
          const symbol = make("input");
          symbol.value = folder.symbol || "▤";
          symbol.maxLength = 3;
          symbol.addEventListener("change", () => { folder.symbol = symbol.value; save(); });
          lane.append(field("Symbol", symbol));
        }
        lane.append(select([[0, "Preview off"], [150, "150 ms"], [300, "300 ms"], [500, "500 ms"], [800, "800 ms"]],
          String(folder.peek_ms), folder.name + " hover preview", (ms) => { folder.peek_ms = Number(ms); save(); }));
        const reposition = (from, to) => {
          if (!Number.isInteger(from) || from < 0 || from >= layout.folders.length || to < 0 || to >= layout.folders.length || from === to) return;
          const [item] = layout.folders.splice(from, 1);
          layout.folders.splice(to, 0, item);
          change();
        };
        const controls = make("div", "", "pill");
        if (i) controls.append(button("Move up", () => reposition(i, i - 1)));
        if (i < layout.folders.length - 1) controls.append(button("Move down", () => reposition(i, i + 1)));
        controls.append(button("Rename", () => {
          const value = name("Folder name", layout.folders.filter((f) => f !== folder).map((f) => f.name));
          if (value) { folder.name = value; change(); }
        }), button("Delete folder", () => { layout.folders.splice(i, 1); change(); }));
        lane.append(controls);
        dropHere(lane, (data) => {
          const other = data.getData("application/x-topframe-folder");
          if (other !== "") reposition(Number(other), i);
          else moveApp(data.getData("application/x-topframe-app"), folder);
        });
        folders.append(lane);
      });
      const names = Object.keys(layout.snapshots);
      profiles.replaceChildren(make("strong", "Layout snapshots"), button("Save current layout", () => {
        const value = name("Snapshot name", names);
        if (!value) return;
        Object.defineProperty(layout.snapshots, value, { enumerable: true, configurable: true, writable: true,
          value: { bar: [...settings.bar], visible: [...settings.hide.visible], always_hidden: [...settings.hide.always_hidden], hidden: [...(settings.hide.hidden || [])] } });
        change();
      }));
      for (const title of names) {
        const row = make("div", "", "pill");
        row.append(make("span", title), button("Restore", () => {
          const snap = layout.snapshots[title];
          settings.bar = [...snap.bar];
          settings.hide.visible = [...snap.visible];
          settings.hide.always_hidden = [...snap.always_hidden];
          if (snap.hidden) settings.hide.hidden = [...snap.hidden];
          change();
          status.textContent = "Restored " + title + ".";
        }), button("Delete", () => {
          delete layout.snapshots[title];
          for (const key of ["internal", "external"]) if (layout[key] === title) layout[key] = "";
          change();
        }));
        profiles.append(row);
      }
      const opts = [["", "Current layout"], ...names.map((n) => [n, n])];
      for (const [key, label] of [["internal", "Built-in display only"], ["external", "External display connected"]]) {
        profiles.append(field(label, select(opts, layout[key], label, (value) => { layout[key] = value; save(); })));
      }
    }
    view.append(button("New folder", () => {
      if (layout.folders.length >= 12) { status.textContent = "Up to 12 folders are supported."; return; }
      const value = name("Folder name", layout.folders.map((f) => f.name));
      if (!value) return;
      layout.folders.push({ name: value, style: "pill", symbol: "▤", peek_ms: 0, apps: [] });
      change();
    }), status, folders, profiles);
    draw();
    return view;
  }
  window.TopFrameLayouts = { editor };
})();
