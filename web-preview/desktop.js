"use strict";
const $ = id => document.getElementById(id);
const desktop = $("desktop");
const windows = new Map();
const apps = {
  files: ["Files", "▰"], tasks: ["Task Manager", "▥"], terminal: ["Terminal", "›_"],
  notes: ["Text Editor", "▤"], settings: ["Settings", "⚙"], calculator: ["Calculator", "⊞"],
  about: ["System Information", "ⓘ"]
};
function element(tag, text, parent, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  parent?.append(node);
  return node;
}
function button(parent, label, action, title = label) {
  const node = element("button", label, parent);
  node.title = title;
  node.setAttribute("aria-label", title);
  node.onclick = action;
  return node;
}
function load(key, initial) {
  try { return JSON.parse(localStorage.getItem("yobis." + key)) ?? initial; }
  catch { return initial; }
}
function save(key, value) {
  try { localStorage.setItem("yobis." + key, JSON.stringify(value)); return true; }
  catch { alert("Browser storage is unavailable or full."); return false; }
}
const bootSteps = ["Limine · Load kernel", "Read physical memory map", "Test physical page allocation", "Initialize serial diagnostics", "Render YOBIS framebuffer splash", "Start browser desktop"];
let started = Date.now();
let bootTimer;
let layer = 1;
let folder = "home";
let editorId;
let settings = load("settings", {brightness:100, volume:50, wifi:true, bluetooth:false, sound:false});
let files = load("files", [
  {id:"home", parent:null, name:"Home"},
  {id:"documents", parent:"home", name:"Documents"},
  {id:"downloads", parent:"home", name:"Downloads"},
  {id:"welcome", parent:"documents", name:"Welcome.txt", content:"Welcome to YOBIS OS Purple.\n\nOpen Files to manage this browser workspace. Use Task Manager to see and close running preview apps."}
]);
function focusWindow(win) { win.hidden = false; win.style.zIndex = ++layer; }
function redraw(id) {
  const win = windows.get(id);
  if (!win) return;
  const body = win.querySelector(".content");
  body.replaceChildren();
  renderers[id](body);
}
function closeApp(id) {
  windows.get(id)?.remove();
  windows.delete(id);
  $("dock").querySelector('[data-app="' + id + '"]')?.classList.remove("running");
  redraw("tasks");
}
function openApp(id) {
  if (!apps[id]) return;
  $("panel").hidden = true;
  if (windows.has(id)) { focusWindow(windows.get(id)); redraw("tasks"); return; }
  const [label, icon] = apps[id];
  const win = element("section", undefined, desktop, "window");
  win.setAttribute("aria-label", label);
  const offset = windows.size % 5 * 20;
  win.style.left = Math.max(0, (desktop.clientWidth - Math.min(690, desktop.clientWidth * .96)) / 2 + offset / 2) + "px";
  win.style.top = Math.min(22 + offset, desktop.clientHeight * .035) + "px";
  win.onpointerdown = () => focusWindow(win);
  const bar = element("div", undefined, win, "titlebar");
  element("strong", icon + "  " + label, bar);
  const controls = element("div", undefined, bar);
  button(controls, "−", () => { win.hidden = true; redraw("tasks"); }, "Minimize " + label);
  button(controls, "□", () => win.classList.toggle("max"), "Maximize or restore " + label);
  button(controls, "×", () => closeApp(id), "Close " + label);
  bar.onpointerdown = event => {
    if (event.target.closest("button") || win.classList.contains("max")) return;
    const x = event.clientX - win.offsetLeft;
    const y = event.clientY - win.offsetTop;
    bar.setPointerCapture(event.pointerId);
    bar.onpointermove = move => {
      win.style.left = Math.max(0, Math.min(desktop.clientWidth - 130, move.clientX - x)) + "px";
      win.style.top = Math.max(0, Math.min(desktop.clientHeight - 40, move.clientY - y)) + "px";
    };
    bar.onlostpointercapture = () => { bar.onpointermove = null; };
  };
  element("div", undefined, win, "content");
  windows.set(id, win);
  $("dock").querySelector('[data-app="' + id + '"]')?.classList.add("running");
  focusWindow(win);
  redraw(id);
  if (id !== "tasks") redraw("tasks");
}
function updateFiles(next) {
  if (!save("files", next)) return false;
  files = next;
  redraw("files");
  return true;
}
function askName(label, current = "", parent = folder) {
  const name = prompt(label, current)?.trim();
  if (!name) return;
  if (/[\\/]/.test(name) || name === "." || name === ".." || files.some(file => file.parent === parent && file.name !== current && file.name.toLowerCase() === name.toLowerCase())) {
    alert("Choose a unique name without slashes.");
    return;
  }
  return name;
}
function addFile(isFolder) {
  const name = askName(isFolder ? "Folder name" : "File name");
  // The proposed file name is valid even when accepted without edits.
  if (!name) return;
  const file = {id: Date.now().toString(36) + Math.random().toString(36).slice(2), parent:folder, name};
  if (!isFolder) file.content = "";
  if (updateFiles([...files, file]) && !isFolder) edit(file);
}
function edit(file) {
  if (editorId !== file.id && document.querySelector(".editor[data-dirty]") && !confirm("Discard unsaved editor changes?")) return;
  const changed = editorId !== file.id;
  editorId = file.id;
  openApp("notes");
  if (changed) redraw("notes");
}
function settingsForm(body) {
  for (const [key, label] of [["brightness","Brightness"],["volume","System tone volume"]]) {
    const row = element("label", label + " ", body);
    const output = element("output", settings[key] + "%", row);
    const range = element("input", undefined, row);
    range.setAttribute("aria-label", label);
    range.type = "range";
    range.min = key === "brightness" ? 20 : 0;
    range.max = 100;
    range.value = settings[key];
    range.oninput = () => { settings[key] = Number(range.value); output.value = range.value + "%"; applySettings(); };
    range.onchange = () => save("settings", settings);
  }
  for (const [key, label] of [["wifi","Wi-Fi (simulated)"],["bluetooth","Bluetooth (simulated)"]]) {
    const row = element("label", undefined, body);
    const check = element("input", undefined, row);
    check.type = "checkbox";
    check.checked = settings[key];
    row.append(" " + label);
    check.onchange = () => { settings[key] = check.checked; save("settings", settings); applySettings(); };
  }
  button(body, "Play system tone", async () => {
    const audio = new AudioContext();
    await audio.resume();
    const tone = audio.createOscillator();
    const gain = audio.createGain();
    tone.frequency.value = 520;
    gain.gain.value = settings.volume / 450;
    tone.connect(gain).connect(audio.destination);
    tone.onended = () => audio.close();
    tone.start();
    tone.stop(audio.currentTime + .22);
  });
  button(body, "Toggle fullscreen", async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await document.documentElement.requestFullscreen();
    } catch { alert("Fullscreen is unavailable in this browser."); }
  });
}
const renderers = {
  files(body) {
    const current = files.find(file => file.id === folder);
    const bar = element("div", undefined, body, "toolbar");
    button(bar, "Home", () => { folder = "home"; redraw("files"); });
    if (current.parent) button(bar, "Up", () => { folder = current.parent; redraw("files"); });
    button(bar, "New folder", () => addFile(true));
    button(bar, "New text file", () => addFile(false));
    const path = [current.name];
    for (let parent = current.parent; parent;) {
      const item = files.find(file => file.id === parent);
      path.unshift(item.name);
      parent = item.parent;
    }
    element("h3", path.join(" / "), body);
    const children = files.filter(file => file.parent === folder);
    if (!children.length) element("p", "This folder is empty.", body, "muted");
    for (const file of children) {
      const isFolder = !("content" in file);
      const row = element("div", undefined, body, "row");
      button(row, (isFolder ? "▰ " : "▤ ") + file.name, () => {
        if (isFolder) { folder = file.id; redraw("files"); }
        else edit(file);
      });
      element("span", undefined, row);
      button(row, "Rename", () => {
        const name = askName("Rename " + file.name, file.name);
        if (name && name !== file.name) updateFiles(files.map(item => item.id === file.id ? {...item, name} : item));
      });
      button(row, "Delete", () => {
        if (!confirm('Delete "' + file.name + '"' + (isFolder ? " and its contents?" : "?"))) return;
        const deleted = new Set([file.id]);
        function collect(id) {
          for (const item of files.filter(entry => entry.parent === id)) { deleted.add(item.id); collect(item.id); }
        }
        collect(file.id);
        if (updateFiles(files.filter(item => !deleted.has(item.id))) && deleted.has(editorId)) {
          closeApp("notes");
          editorId = undefined;
        }
      });
    }
  },
  tasks(body) {
    element("h2", "Running apps", body);
    element("p", windows.size + " running · " + [...windows.values()].filter(win => win.hidden).length + " minimized", body, "muted");
    for (const [id, win] of windows) {
      const row = element("div", undefined, body, "row");
      element("strong", apps[id][0], row);
      element("span", win.hidden ? "Minimized" : "Open", row);
      button(row, "Show", () => { focusWindow(win); redraw("tasks"); });
      button(row, "End task", () => closeApp(id));
    }
  },
  notes(body) {
    const file = files.find(item => item.id === editorId) ?? files.find(item => "content" in item);
    if (!file) { button(body, "Open Files", () => openApp("files")); return; }
    editorId = file.id;
    element("h3", file.name, body);
    const input = element("textarea", undefined, body, "editor");
    input.setAttribute("aria-label", "File contents");
    input.value = file.content;
    input.oninput = () => { input.dataset.dirty = ""; status.textContent = "Unsaved changes"; };
    button(body, "Save", () => {
      if (updateFiles(files.map(item => item.id === file.id ? {...item, content:input.value} : item))) {
        delete input.dataset.dirty;
        status.textContent = "Saved";
      }
    });
    button(body, "Download", () => {
      const url = URL.createObjectURL(new Blob([input.value], {type:"text/plain"}));
      const link = element("a");
      link.href = url;
      link.download = files.find(item => item.id === file.id)?.name || file.name;
      link.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    });
    const status = element("p", "", body, "muted");
    status.setAttribute("role", "status");
  },
  terminal(body) {
    const log = element("pre", "YOBIS OS Purple\nType help for commands.", body);
    const form = element("form", undefined, body, "toolbar");
    const input = element("input", undefined, form);
    input.setAttribute("aria-label", "Terminal command");
    input.placeholder = "Command";
    button(form, "Run", () => {}).type = "submit";
    form.onsubmit = event => {
      event.preventDefault();
      const command = input.value.trim();
      input.value = "";
      if (!command) return;
      const [name, arg] = command.split(/\s+/);
      const commands = {
        help: () => "help · clear · bootlog · ls · uptime · about · open <app>",
        bootlog: () => bootSteps.join("\n"),
        ls: () => files.filter(file => file.parent === folder).map(file => file.name).join("\n") || "(empty)",
        uptime: () => Math.floor((Date.now() - started) / 1000) + " seconds",
        about: () => "YOBIS OS Purple · browser prototype",
        open: () => Object.hasOwn(apps, arg) ? (openApp(arg), "Opened " + apps[arg][0]) : Object.keys(apps).join(", ")
      };
      if (name === "clear") log.textContent = "";
      else log.textContent += "\n> " + command + "\n" + (Object.hasOwn(commands, name) ? commands[name]() : "Unknown command");
      input.focus();
    };
  },
  settings: settingsForm,
  calculator(body) {
    const form = element("form", undefined, body, "toolbar");
    const left = element("input", undefined, form);
    const op = element("select", undefined, form);
    const right = element("input", undefined, form);
    for (const [input, label] of [[left,"First number"],[right,"Second number"]]) {
      input.type = "number"; input.step = "any"; input.required = true;
      input.setAttribute("aria-label", label);
    }
    op.setAttribute("aria-label", "Operation");
    for (const symbol of ["+", "−", "×", "÷"]) element("option", symbol, op);
    button(form, "Calculate", () => {}).type = "submit";
    const output = element("output", "", body);
    form.onsubmit = event => {
      event.preventDefault();
      const a = left.valueAsNumber;
      const b = right.valueAsNumber;
      const result = {"+":a+b, "−":a-b, "×":a*b, "÷":a/b}[op.value];
      output.value = Number.isFinite(result) ? String(result) : "Result is undefined or out of range.";
    };
  },
  about(body) {
    element("h2", "YOBIS OS Purple", body);
    element("p", "The native Rust kernel uses Limine, inspects physical memory, tests page allocation, writes serial diagnostics, and displays the framebuffer splash.", body);
    element("p", "This browser prototype reenacts startup and supplies interactive desktop apps. Files and preferences are stored in this browser. Wi-Fi and Bluetooth controls simulate device settings.", body);
    element("p", "Preview display · " + innerWidth + " × " + innerHeight + " CSS pixels", body);
    element("pre", bootSteps.join("\n"), body);
  }
};
function applySettings() {
  $("shade").style.opacity = (100 - settings.brightness) / 100;
  $("controls").textContent = (settings.wifi ? "◈ " : "◇ ") + new Date().toLocaleTimeString([], {hour:"2-digit",minute:"2-digit"});
}
function panel(mode) {
  const box = $("panel");
  if (!box.hidden && box.dataset.mode === mode) { box.hidden = true; return; }
  box.dataset.mode = mode;
  box.className = mode === "quick" ? "quick" : "";
  box.replaceChildren();
  box.hidden = false;
  element("h3", {apps:"Applications", quick:"Quick settings", power:"Power"}[mode], box);
  if (mode === "quick") settingsForm(box);
  if (mode === "apps") {
    const grid = element("div", undefined, box, "tiles");
    for (const [id, [label, icon]] of Object.entries(apps)) button(grid, icon + "  " + label, () => openApp(id));
  }
  if (mode === "power") {
    for (const [label, mode] of [["Lock","lock"],["Sleep","sleep"],["Restart","restart"],["Shut down","off"]]) {
      button(box, label, () => {
        if (["restart","off"].includes(mode) && document.querySelector(".editor[data-dirty]") && !confirm("Discard unsaved editor changes?")) return;
        power(mode);
      });
    }
  }
}
function power(mode) {
  clearInterval(bootTimer);
  $("panel").hidden = true;
  const screen = $("boot");
  screen.replaceChildren();
  screen.hidden = false;
  screen.style.background = mode === "lock" ? "linear-gradient(#0b0317a0,#0b0317b0),url(horizon.png) center/cover" : "";
  document.querySelector("header").inert = true;
  document.querySelector("footer").inert = true;
  desktop.inert = true;
  function resume() {
    screen.hidden = true;
    document.querySelector("header").inert = false;
    document.querySelector("footer").inert = false;
    desktop.inert = false;
    $("start").focus();
  }
  const card = element("article", undefined, screen);
  if (mode === "off" || mode === "restart") {
    for (const id of windows.keys()) closeApp(id);
    folder = "home";
    editorId = undefined;
  }
  if (mode !== "restart") {
    element("h2", {off:"YOBIS OS is powered off", sleep:"YOBIS OS is sleeping", lock:"YOBIS OS is locked"}[mode], card);
    button(card, {off:"Power on",sleep:"Wake",lock:"Unlock preview"}[mode], mode === "off" ? () => power("restart") : resume).focus();
    return;
  }
  const logo = element("img", undefined, card);
  logo.src = "boot.png";
  logo.alt = "YOBIS OS Purple boot splash";
  const status = element("p", bootSteps[0], card);
  status.setAttribute("role", "status");
  const progress = element("progress", undefined, card);
  progress.setAttribute("aria-label", "Startup progress");
  progress.max = bootSteps.length;
  progress.value = 1;
  button(card, "Skip startup", finish).focus();
  function finish() { clearInterval(bootTimer); started = Date.now(); resume(); }
  bootTimer = setInterval(() => {
    if (progress.value >= progress.max) { finish(); return; }
    status.textContent = bootSteps[progress.value];
    progress.value++;
  }, 470);
}
for (const [id, [label, icon]] of Object.entries(apps)) {
  const node = button($("dock"), icon, () => openApp(id), label);
  node.classList.add("icon");
  node.dataset.app = id;
  if (["files","tasks","terminal","settings","about"].includes(id)) {
    const shortcut = button($("shortcuts"), "", () => openApp(id), label);
    element("span", icon, shortcut, "icon");
    element("span", label, shortcut);
  }
}
$("start").onclick = () => panel("apps");
$("controls").onclick = () => panel("quick");
$("power").onclick = () => panel("power");
desktop.addEventListener("pointerdown", () => { $("panel").hidden = true; });
document.addEventListener("keydown", event => { if (event.key === "Escape") $("panel").hidden = true; });
applySettings();
setInterval(applySettings, 1000);
power("restart");


