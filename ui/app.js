import { tabDrag } from "./drag.js";
import thumbnails from "./documents.json";
import {
  create,
  snapshot,
  configure,
  command,
  setLanguage,
  languages,
  detectLanguage,
} from "./editor.js";
import {
  createElement,
  FilePlus2,
  FolderOpen,
  Save,
  SaveAll,
  X,
  Settings2,
  Plus,
  Search,
  Sun,
  Moon,
  Minus,
  Square,
  Copy,
  History,
  Keyboard,
  WrapText,
  House,
  Undo2,
  Redo2,
  FileText,
  FileCode2,
  ArrowRight,
  ArrowUpRight,
  Check,
  ChevronDown,
  ChevronRight,
  Info,
  Ellipsis,
  LockKeyhole,
  PanelTop,
  Trash2,
  Replace,
  BookOpen,
  Clock,
  Braces,
  Palette,
  Type,
  SlidersHorizontal,
  Monitor,
  Cloud,
  Files,
  Glasses,
  Columns2,
  ArrowLeftRight,
  ExternalLink,
} from "lucide";
const icons = {
  FilePlus2,
  FolderOpen,
  Save,
  SaveAll,
  X,
  Settings2,
  Plus,
  Search,
  Sun,
  Moon,
  Minus,
  Square,
  Copy,
  History,
  Keyboard,
  WrapText,
  House,
  Undo2,
  Redo2,
  FileText,
  FileCode2,
  ArrowRight,
  ArrowUpRight,
  Check,
  ChevronDown,
  ChevronRight,
  Info,
  Ellipsis,
  LockKeyhole,
  PanelTop,
  Trash2,
  Replace,
  BookOpen,
  Clock,
  Braces,
  Palette,
  Type,
  SlidersHorizontal,
  Monitor,
  Cloud,
  Files,
  Glasses,
  Columns2,
  ArrowLeftRight,
  ExternalLink,
};
const $ = (q) => document.querySelector(q),
  el = (tag, cls = "", text = "") =>
    Object.assign(document.createElement(tag), {
      className: cls,
      textContent: text,
    });
const icon = (name) =>
  createElement(icons[name], { "stroke-width": 1.75, width: 17, height: 17 });
const base = (p) => p.split(/[\\/]/).pop(),
  same = (a, b) => a?.toLowerCase() === b?.toLowerCase();
function documentIcon(path, large = false) {
  const suffix = path.split(".").pop().toLowerCase();
  const alias = {
    xaml: "xml",
    rss: "xml",
    svelte: "html",
    mts: "ts",
    cts: "ts",
    ino: "cpp",
    yml: "yaml",
    htm: "html",
    markdown: "md",
    mdx: "md",
    jsonc: "json",
    jsonl: "json",
    conf: "cfg",
    properties: "ini",
    jsx: "js",
    tsx: "ts",
    mjs: "js",
    cjs: "js",
    cc: "cpp",
    hpp: "h",
    cxx: "cpp",
    bash: "sh",
    zsh: "sh",
    cmd: "bat",
    pyw: "py",
    psm1: "ps1",
    kts: "kt",
  };
  const id = Object.hasOwn(alias, suffix) ? alias[suffix] : suffix;
  const src = Object.hasOwn(thumbnails, id) ? thumbnails[id] : thumbnails.txt;
  const img = el("img", "docIcon");
  img.src = "data:image/png;base64," + src[large ? 1 : 0];
  img.alt = "";
  img.draggable = false;
  return img;
}
const defaults = {
  theme: "light",
  glass: true,
  frost: 64,
  refraction: 67,
  saturation: 62,
  tint: 54,
  wash: 68,
  hue: 183,
  uiFont: "Microsoft YaHei UI",
  codeFont: "Consolas",
  uiSize: 12,
  codeSize: 12,
  lineHeight: 1.6,
  spacing: 0,
  autoUpdate: true,
  typographyVersion: 1,
  tabSize: 4,
  restore: true,
  remember: true,
  wrap: false,
  wrapMarks: true,
  folds: true,
  lines: true,
};
let version = "",
  updateMessage = "",
  checking = false,
  available = false;
let s = { ...defaults },
  docs = [],
  active = null,
  recent = [],
  encodings = [],
  registered = false,
  formatsRegistered = false,
  ready = false,
  seq = 0,
  formatCount = 0,
  sharedState = "",
  count = 0,
  queue = Promise.resolve(),
  timer,
  saveTimer,
  fonts = [],
  lastStatus = {};
const pending = new Map();
const post = (op, params = {}) =>
  window.ipc.postMessage(JSON.stringify({ op, ...params }));
function call(op, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++seq;
    pending.set(id, { resolve, reject });
    post(op, { ...params, id });
  });
}
function toast(msg) {
  const box = $("#toast");
  box.textContent = msg;
  box.hidden = false;
  clearTimeout(timer);
  timer = setTimeout(() => (box.hidden = true), 3400);
}
function ask(title, desc, choices) {
  const dlg = $("#dialog");
  dlg.querySelector("h3").textContent = title;
  dlg.querySelector("p").textContent = desc;
  const area = $("#answers");
  area.replaceChildren();
  return new Promise((resolve) => {
    const finish = (x) => {
      dlg.close();
      resolve(x);
    };
    for (const [value, label] of choices) {
      const b = el("button", area.children.length ? "" : "primary", label);
      b.onclick = () => finish(value);
      area.append(b);
    }
    dlg.oncancel = (e) => {
      e.preventDefault();
      finish(null);
    };
    dlg.showModal();
    // A watcher dialog may appear mid-keystroke. Enter must preserve local edits.
    if (title.startsWith("文件已") || title.startsWith("重新读取 "))
      area.lastElementChild.focus();
  });
}
function enqueue(fn) {
  queue = queue
    .then(fn)
    .catch((e) =>
      ask("操作未完成", String(e.message || e), [[null, "知道了"]]),
    );
}
window.receive = (m) => {
  if (m.id) {
    const p = pending.get(m.id);
    pending.delete(m.id);
    if (p) m.error ? p.reject(Error(m.error)) : p.resolve(m.data);
    return;
  }
  if (m.event === "snapshot") later();
  if (m.event === "select")
    enqueue(() => {
      const d = docs.find((d) => same(d.path, m.path));
      if (d) activate(d);
    });
  if (m.event === "shared") {
    Object.assign(s, m.settings);
    recent = m.recent;
    sharedState = JSON.stringify([s, recent]);
    apply();
    if (!active) renderRecent();
    if (!$("#overlay").hidden) fields();
  }
  if (m.event === "open") {
    $("#dropping").hidden = true;
    enqueue(() => openMany(m.paths));
  }
  if (m.event === "drop") $("#dropping").hidden = !m.on;
  if (m.event === "close") enqueue(exit);
  if (m.event === "change") enqueue(() => external(m));
  if (m.event === "size") {
    document.body.classList.toggle("max", m.max);
    $('[data-act="max"]')?.replaceChildren(icon(m.max ? "Copy" : "Square"));
  }
};
function persist() {
  clearTimeout(saveTimer);
  const tabs = s.restore
    ? docs
        .filter((d) => d.path)
        .map((d) => ({
          path: d.path,
          lang: d.lang,
          enc: d.originalEnc,
          stamp: d.stamp,
          pos: d.view.state.selection.main.head,
        }))
    : [];
  return call("persist", {
    value: {
      settings: s,
      panes:
        s.restore && pair?.every((d) => d.path)
          ? pair.map((d) => d.path)
          : null,
      ratio,
      recent: s.remember ? recent : [],
      tabs,
      active: s.restore ? active?.path : null,
    },
  });
}
function later() {
  if (!ready) return;
  const summary = JSON.stringify([s, recent]);
  if (sharedState !== summary) {
    sharedState = summary;
    post("shared", { settings: s, recent });
  }
  clearTimeout(saveTimer);
  saveTimer = setTimeout(
    () => persist().catch((e) => toast("保存设置失败 " + e.message)),
    300,
  );
}
function watch() {
  post("watch", {
    list: docs.filter((d) => d.path).map((d) => [d.path, d.seen || d.stamp]),
  });
}
function remember(path) {
  if (path && s.remember)
    recent = [path, ...recent.filter((p) => !same(p, path))].slice(0, 40);
  later();
}
function dirty(d) {
  return (
    d &&
    ((d.view.state.doc !== d.clean && !d.view.state.doc.eq(d.clean)) ||
      d.enc !== d.originalEnc ||
      d.eol !== d.originalEol)
  );
}
function markClean(d) {
  d.clean = d.view.state.doc;
  d.originalEnc = d.enc;
  d.originalEol = d.eol;
  d.seen = null;
  d.changed = false;
}
function stats() {
  const d = active,
    area = $("#info");
  area.replaceChildren();
  if (!d) {
    area.append(el("span", "", "GlassNote  " + version));
    return;
  }
  const { doc, selection } = d.view.state,
    r = selection.main,
    line = doc.lineAt(r.head);
  area.append(
    el(
      "span",
      "count",
      doc.lines +
        " 行  ·  " +
        doc.length +
        " 字符" +
        (r.empty ? "" : "  ·  已选 " + (r.to - r.from)),
    ),
  );
  if (d.changed) area.append(button("reload", "磁盘已变更", "History"));
  if (d.locked) area.append(button("lock", "只读", "LockKeyhole"));
  area.append(
    button("goto", "行 " + line.number + "，列 " + (r.head - line.from + 1)),
    button("language", d.lang, "Braces"),
    button("eol", d.mixed ? "混合 · " + d.eol : d.eol),
    button("encoding", d.enc),
  );
}
function tabs() {
  const row = $("#tabs");
  row.replaceChildren();
  const home = button("home", docs.length ? "" : "起始页", "House");
  home.classList.toggle("on", !active);
  row.append(home);
  for (const d of docs) {
    const tab = el("div", "tab" + (d === active ? " on" : ""));
    tab.title = d.path || d.name;
    tab.append(
      d.locked ? icon("LockKeyhole") : documentIcon(d.name),
      el("span", "", (d.changed ? "! " : "") + d.name),
    );
    const x = el("button", "cross" + (dirty(d) ? " modified" : ""));
    x.title = "关闭标签";
    x.append(icon("X"));
    x.onclick = (e) => {
      e.stopPropagation();
      enqueue(() => closeDoc(d));
    };
    tab.append(x);
    tab.classList.toggle(
      "alongside",
      !!active && pair?.includes(d) && active !== d,
    );
    tabDrag(tab, {
      activate: () => activate(d),
      reorder: (slot) => reorder(d, slot),
      detach: () => enqueue(() => detach(d, true)),
    });
    tab.onauxclick = (e) => {
      if (e.button === 1) enqueue(() => closeDoc(d));
    };
    tab.oncontextmenu = (e) => {
      e.preventDefault();
      const anchor = tab.getBoundingClientRect();
      activate(d);
      popup(
        [
          "save",
          "saveAs",
          "copyPath",
          "detach",
          "split",
          "mirror",
          "reload",
          "lock",
          "-",
          "close",
          "others",
        ],
        anchor,
      );
    };
    row.append(tab);
  }
  row
    .querySelector(".on")
    ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  post("title", {
    value: active
      ? (dirty(active) ? "* " : "") + active.name + " — GlassNote"
      : "GlassNote",
  });
  $("#actions").hidden = !active;
  paneHeads();
  const toggle = $('#actions [data-act="split"]');
  toggle.classList.toggle("selected", !!pair);
  toggle.title = pair ? "退出左右分栏  Ctrl+\\" : "左右分栏  Ctrl+\\";
  stats();
}
let pair = null,
  side = 0,
  ratio = 0.5,
  mirror = null;
function resetMirror() {
  if (mirror) {
    mirror.view.destroy();
    mirror.panel.remove();
    mirror = null;
  }
}
function updateMirror(d, u) {
  if (mirror?.source === d && u.docChanged) {
    mirror.view.dispatch({ changes: u.changes });
  }
}
function mirrorFor(d) {
  if (mirror && mirror.source !== d) resetMirror();
  if (!mirror) {
    mirror = {
      source: d,
      name: d.name,
      lang: d.lang,
      locked: true,
      text: d.view.state.doc,
    };
    mirror.view = create(mirror, s, () => {});
    mirror.panel.classList.add("mirror");
    mirror.view.scrollDOM.scrollTop = d.view.scrollDOM.scrollTop;
  }
  if (mirror.lang !== d.lang) setLanguage(mirror, d.lang);
  return mirror;
}
function paneHeads() {
  $("#divider").hidden = !pair || !active;
  $("#editor").classList.toggle("split", !!pair && !!active);
  for (const n of [0, 1]) {
    const head = $("#pane" + n);
    head.hidden = !pair || !active;
    if (head.hidden) continue;
    const item = pair[n];
    const label = el("button", "paneName");
    label.append(
      documentIcon(item.name),
      el("span", "", item.name),
      icon("ChevronDown"),
    );
    label.title = (item.path || item.name) + " · 选择此栏的文档";
    label.onclick = () =>
      showMenu(
        docs.map((d) => ({
          label: d.name,
          file: d.name,
          title: d.path,
          checked: item === d,
          run: () => place(n, d),
        })),
        head,
        "选择文档",
      );
    head.replaceChildren(label);
    head.classList.toggle(
      "current",
      active === item && !(n === 1 && pair[0] === pair[1]),
    );
    if (n === 1 && pair[0] === pair[1])
      head.append(el("small", "mirrorLabel", "同步只读"));
    head.append(el("div", "grow"));
    if (n === 0 && pair[0] !== pair[1]) {
      const swap = button("swap", "", "ArrowLeftRight");
      head.append(swap);
    }
    const close = el("button", "paneClose");
    close.append(icon("X"));
    close.title = "收起此栏，保留标签";
    close.onclick = () => single(pair[1 - n]);
    head.append(close);
  }
}
function renderPanels(focus = true) {
  $("#editor").hidden = !active;
  $("#home").hidden = !!active;
  if (!pair || pair[0] !== pair[1]) resetMirror();
  const visible = active
    ? pair
      ? [pair[0], pair[0] === pair[1] ? mirrorFor(pair[0]) : pair[1]]
      : [active]
    : [];
  for (const d of [...docs, ...(mirror ? [mirror] : [])]) {
    const n = visible.indexOf(d);
    d.panel.hidden = n === -1;
    if (n >= 0) {
      d.panel.style.gridColumn = n === 0 ? "1" : "3";
      d.panel.style.gridRow = pair ? "2" : "1";
      d.view.requestMeasure();
    }
  }
  if (!active) renderRecent();
  tabs();
  if (focus && active) active.view.focus();
  later();
}
function place(n, d) {
  if (!pair || !docs.includes(d)) return;
  pair[n] = d;
  side = pair[0] === pair[1] ? 0 : n;
  active = d;
  renderPanels();
}
function single(d) {
  pair = null;
  side = 0;
  active = d;
  renderPanels();
}
function split(sameDoc = false) {
  if (!active) return;
  if (pair && !sameDoc) return single(active);
  const next = docs[(docs.indexOf(active) + 1) % docs.length];
  pair = [active, sameDoc ? active : next];
  side = 0;
  renderPanels();
}
function activate(d) {
  if (d && !docs.includes(d)) return;
  hideMenu();
  $("#toast").hidden = true;
  if (pair && d) {
    const n = pair.indexOf(d);
    if (n >= 0) side = n;
    else {
      if (pair[0] === pair[1]) side = 1;
      pair[side] = d;
    }
  }
  active = d;
  renderPanels();
}
function focusPane(d) {
  if (!pair || !pair.includes(d) || active === d) return;
  active = d;
  side = pair.indexOf(d);
  tabs();
  later();
}
function setRatio(value) {
  ratio = Math.max(0.23, Math.min(0.77, value));
  $("#editor").style.setProperty("--left-width", ratio * 100 + "%");
  $("#divider").setAttribute("aria-valuenow", Math.round(ratio * 100));
}
function setupDivider() {
  const bar = $("#divider");
  bar.onpointerdown = (e) => {
    if (e.button !== 0) return;
    bar.setPointerCapture(e.pointerId);
    bar.classList.add("adjusting");
  };
  bar.onpointermove = (e) => {
    if (!bar.hasPointerCapture(e.pointerId)) return;
    const box = $("#editor").getBoundingClientRect();
    setRatio((e.clientX - box.left) / box.width);
  };
  bar.onlostpointercapture = () => {
    bar.classList.remove("adjusting");
    later();
  };
  bar.ondblclick = () => {
    setRatio(0.5);
    later();
  };
  bar.onkeydown = (e) => {
    if (["ArrowLeft", "ArrowRight"].includes(e.key)) {
      e.preventDefault();
      setRatio(ratio + (e.key === "ArrowLeft" ? -0.03 : 0.03));
      later();
    }
  };
}
function reorder(d, slot) {
  const from = docs.indexOf(d);
  if (from < 0) return;
  docs.splice(from, 1);
  docs.splice(slot > from ? slot - 1 : slot, 0, d);
  tabs();
  later();
}
async function detach(d, atCursor = false) {
  if (!docs.includes(d)) return;
  const snapshotData = snapshot(d);
  document.body.inert = true;
  try {
    await call("detach", {
      atCursor,
      doc: snapshotData,
      store: { settings: s, recent },
    });
    removeDoc(d);
    await persist();
  } finally {
    document.body.inert = false;
  }
}
function receiveTab(transfer) {
  const d = add({ ...transfer.meta }, { lang: transfer.meta.lang }, transfer);
  if (!d.path) count = Math.max(count, Number(d.name.split(" ").pop()) || 1);
  requestAnimationFrame(() => {
    d.view.scrollDOM.scrollTop = transfer.top;
    d.view.scrollDOM.scrollLeft = transfer.left;
  });
  post("received");
}

function add(data, prior = {}, transfer = null) {
  const name = data.name || (data.path ? base(data.path) : "未命名 " + ++count);
  const d = {
    ...data,
    name,
    lang: Object.hasOwn(languages, prior.lang)
      ? prior.lang
      : detectLanguage(name),
  };
  d.view = create(
    d,
    s,
    (u) => {
      if (!d.view) return;
      updateMirror(d, u);
      if (u.docChanged && dirty(d) !== d.wasDirty) {
        d.wasDirty = dirty(d);
        tabs();
      }
      if (active === d) stats();
    },
    transfer?.state,
  );
  if (transfer) {
    d.clean =
      transfer.baseline === null
        ? d.view.state.doc
        : d.view.state.toText(transfer.baseline);
    d.wasDirty = dirty(d);
  } else markClean(d);
  d.panel.addEventListener("pointerdown", () => focusPane(d), true);
  d.panel.addEventListener("focusin", () => focusPane(d));
  docs.push(d);
  activate(d);
  if (prior.pos)
    d.view.dispatch({
      selection: { anchor: Math.min(prior.pos, d.clean.length) },
      scrollIntoView: true,
    });
  watch();
  return d;
}
async function openMany(paths, restore = false, enc = "") {
  const failures = [];
  for (const item of paths) {
    const path = restore ? item.path : item;
    const old = docs.find((d) => same(d.path, path));
    if (old) {
      activate(old);
      if (enc) await reload(old, enc);
      if (!restore) remember(path);
      continue;
    }
    try {
      const data = await call("read", {
        path,
        enc: restore ? item.enc : enc,
        stamp: restore ? item.stamp : null,
      });
      if (data.redirected) continue;
      add(data, restore ? item : {});
      if (!restore) remember(path);
    } catch (e) {
      failures.push(e.message);
    }
  }
  if (failures.length) {
    if (restore) toast(failures.length + " 个文件未能恢复");
    else
      await ask(
        "未能打开",
        failures.slice(0, 4).join("\n") + "\n可从「文件」中选择指定编码打开。",
        [[null, "知道了"]],
      );
  }
}
async function reload(d, enc = "", confirmed = false) {
  if (!d.path) return;
  if (
    !confirmed &&
    dirty(d) &&
    !(await ask("重新读取 " + d.name + "？", "重新读取会丢弃未保存的编辑。", [
      [1, "重新读取"],
      [null, "取消"],
    ]))
  )
    return;
  const before = d.view.state.doc;
  const data = await call("read", { path: d.path, enc });
  if (before !== d.view.state.doc)
    return toast("读取期间内容发生更改，已保留编辑");
  const pos = d.view.state.selection.main.head,
    focus = active === d;
  if (mirror?.source === d) resetMirror();
  d.view.destroy();
  Object.assign(d, data);
  d.view = create(d, s, (u) => {
    updateMirror(d, u);
    if (u.docChanged && dirty(d) !== d.wasDirty) {
      d.wasDirty = dirty(d);
      tabs();
    }
    if (d === active) stats();
  });
  markClean(d);
  d.wasDirty = false;
  d.view.dispatch({
    selection: { anchor: Math.min(pos, d.clean.length) },
    scrollIntoView: true,
  });
  if (focus) activate(d);
  else renderPanels(false);
  watch();
  later();
}
async function external({ path, stamp }) {
  const d = docs.find((x) => same(x.path, path));
  if (!d || stamp === d.stamp || stamp === d.seen) return;
  d.seen = stamp;
  d.changed = true;
  tabs();
  const missing = ["missing", "unavailable"].includes(stamp);
  const action = await ask(
    missing ? "文件已移走或无法访问" : "文件已在外部修改",
    path +
      "\n" +
      (missing
        ? "当前内容仍保留在标签中。"
        : dirty(d)
          ? "重新载入会丢弃当前未保存的编辑。"
          : "是否载入磁盘上的最新内容？"),
    [
      missing ? ["save", "另存为"] : ["reload", "重新载入"],
      [null, "保留当前内容"],
    ],
  );
  if (action === "reload") await reload(d, "", true);
  if (action === "save") await save(d, true);
}
async function save(d, as = false) {
  if (!d) return false;
  const path =
    as || !d.path
      ? await call("saveDialog", { name: d.path ? d.name : d.name + ".txt" })
      : d.path;
  if (!path) return false;
  if (docs.some((x) => d !== x && same(x.path, path)))
    throw Error("该文件已在其他标签中打开。请先关闭对应标签。");
  const current = same(path, d.path);
  if (
    d.mixed &&
    !(await ask(
      "统一换行符？",
      "此文件混用了多种换行符，保存会统一为 " + d.eol + "。",
      [
        [true, "继续保存"],
        [null, "取消"],
      ],
    ))
  )
    return false;
  const snapshot = d.view.state.doc;
  const data = {
    path,
    text: snapshot.toString(),
    enc: d.enc,
    eol: d.eol,
    stamp: current ? d.stamp : "missing",
    digest: current ? d.digest : null,
    force: !current,
  };
  let result = await call("save", data);
  if (result.conflict) {
    const choice = await ask(
      "磁盘版本已变化",
      path + "\n文件已修改、移动或删除。请选择如何保留当前内容。",
      [
        ["as", "另存为"],
        ["force", "覆盖写入"],
        [null, "取消"],
      ],
    );
    if (choice === "as") return save(d, true);
    if (choice !== "force") return false;
    result = await call("save", { ...data, force: true });
  }
  Object.assign(d, result, {
    mixed: false,
    name: base(path),
    originalEnc: data.enc,
    originalEol: data.eol,
    clean: snapshot,
    changed: false,
    seen: null,
  });
  d.wasDirty = dirty(d);
  if (!current) {
    setLanguage(d, detectLanguage(d.name));
    if (mirror?.source === d) setLanguage(mirror, d.lang);
  }
  remember(path);
  watch();
  tabs();
  toast("已保存  " + d.name);
  return !dirty(d);
}
async function allowed(d) {
  if (!dirty(d)) return true;
  activate(d);
  const choice = await ask(
    "保存对「" + d.name + "」的更改？",
    d.path || "此文档尚未保存到磁盘。",
    [
      ["save", "保存"],
      ["discard", "不保存"],
      [null, "取消"],
    ],
  );
  return choice === "save" ? save(d) : choice === "discard";
}
async function closeDoc(d) {
  if (!d || !docs.includes(d)) return true;
  if (!(await allowed(d))) return false;
  removeDoc(d);
  return true;
}
function removeDoc(d) {
  const i = docs.indexOf(d);
  docs.splice(i, 1);
  d.view.destroy();
  d.panel.remove();
  if (pair?.includes(d)) {
    const other = pair.find((x) => x !== d);
    pair = null;
    side = 0;
    if (active === d && other) active = other;
  }
  activate(active === d ? docs[Math.min(i, docs.length - 1)] || null : active);
  watch();
  return true;
}
async function exit() {
  const origin = active,
    originalPair = pair?.slice();
  for (const d of docs) if (!(await allowed(d))) return;
  if (originalPair) pair = originalPair;
  activate(origin);
  document.body.inert = true;
  try {
    await persist();
    post("quit");
  } catch (e) {
    document.body.inert = false;
    throw e;
  }
}

const actions = {
  new: ["新建文档", "Ctrl+N", "FilePlus2"],
  open: ["打开文件", "Ctrl+O", "FolderOpen"],
  choose: ["指定编码打开", "", "ChevronRight"],
  history: ["最近打开", "", "History"],
  save: ["保存", "Ctrl+S", "Save"],
  saveAs: ["另存为", "Ctrl+Shift+S"],
  saveAll: ["全部保存", "Ctrl+Alt+S", "SaveAll"],
  reload: ["从磁盘重新载入", "F5"],
  copyPath: ["复制完整路径"],
  close: ["关闭标签", "Ctrl+W", "X"],
  others: ["关闭其他标签"],
  detach: ["移至新窗口", "", "ExternalLink"],
  split: ["左右分栏", "Ctrl+\\", "Columns2"],
  mirror: ["同一文档对照阅读", "", "BookOpen"],
  swap: ["交换左右栏", "", "ArrowLeftRight"],
  exit: ["退出", "Alt+F4"],
  undo: ["撤销", "Ctrl+Z", "Undo2"],
  redo: ["重做", "Ctrl+Y", "Redo2"],
  cut: ["剪切", "Ctrl+X"],
  copy: ["复制", "Ctrl+C"],
  paste: ["粘贴", "Ctrl+V"],
  selectAll: ["全选", "Ctrl+A"],
  blank: ["清除空行"],
  trim: ["清除行尾空白"],
  dedup: ["删除重复行"],
  find: ["查找", "Ctrl+F", "Search"],
  replace: ["查找和替换", "Ctrl+H", "Replace"],
  goto: ["跳转到行", "Ctrl+G"],
  lock: ["只读模式", "", "LockKeyhole"],
  wrap: ["自动换行", "Alt+Z", "WrapText"],
  lines: ["显示行号"],
  folds: ["显示折叠栏"],
  wrapMarks: ["显示自动换行符"],
  toggleFold: ["折叠 / 展开当前块", "Ctrl+Shift+F"],
  foldAll: ["全部折叠", "Ctrl+Alt+["],
  unfoldAll: ["全部展开", "Ctrl+Alt+]"],
  zoomIn: ["放大代码字号", "Ctrl++"],
  zoomOut: ["缩小代码字号", "Ctrl+−"],
  zoomReset: ["重置代码字号", "Ctrl+0"],
  encoding: ["文本编码"],
  decode: ["以其他编码重新读取"],
  language: ["语法高亮"],
  eol: ["换行符"],
  theme: ["切换深浅色模式", "", "Moon"],
  settings: ["设置", "Ctrl+,", "Settings2"],
  about: ["关于 GlassNote", "", "Info"],
  check: ["检查更新", "", "Cloud"],
  homepage: ["项目主页", "", "ExternalLink"],
  home: ["起始页", "", "House"],
  clear: ["清空记录"],
  min: ["最小化", "", "Minus"],
  max: ["最大化 / 还原", "", "Square"],
  quit: ["关闭窗口", "", "X"],
  all: ["所有标签", "", "ChevronDown"],
};
const menus = {
  file: [
    "文件",
    [
      "new",
      "open",
      "choose",
      "history",
      "-",
      "save",
      "saveAs",
      "saveAll",
      "reload",
      "copyPath",
      "-",
      "close",
      "others",
      "exit",
    ],
  ],
  edit: [
    "编辑",
    [
      "undo",
      "redo",
      "-",
      "cut",
      "copy",
      "paste",
      "selectAll",
      "-",
      "blank",
      "trim",
      "dedup",
    ],
  ],
  search: ["搜索", ["find", "replace", "goto"]],
  view: [
    "视图",
    [
      "split",
      "mirror",
      "swap",
      "detach",
      "-",
      "wrap",
      "wrapMarks",
      "lines",
      "folds",
      "toggleFold",
      "foldAll",
      "unfoldAll",
      "lock",
      "-",
      "zoomIn",
      "zoomOut",
      "zoomReset",
      "-",
      "theme",
      "settings",
    ],
  ],
  format: ["格式", ["encoding", "decode", "eol", "language"]],
  help: ["帮助", ["homepage", "check", "-", "about"]],
};
const requires =
  "save saveAs reload copyPath close others undo redo cut copy paste selectAll blank trim dedup find replace goto lock encoding decode language eol split swap mirror detach toggleFold foldAll unfoldAll".split(
    " ",
  );
function button(act, label = "", glyph) {
  const b = el("button");
  b.dataset.act = act;
  if (glyph) b.append(icon(glyph));
  if (label) b.append(el("span", "", label));
  b.title = actions[act]?.slice(0, 2).filter(Boolean).join("  ") || label;
  return b;
}
function hideMenu() {
  $("#popup").hidden = true;
  panelLens(false);
  document
    .querySelectorAll("#menus .selected")
    .forEach((x) => x.classList.remove("selected"));
}
function showMenu(entries, anchor, heading) {
  const box = $("#popup");
  hideMenu();
  box.replaceChildren();
  if (heading) box.append(el("small", "", heading));
  for (const item of entries) {
    if (item === "-") {
      box.append(el("hr"));
      continue;
    }
    const { label, key, checked, glyph, disabled, run, title, file } = item;
    const b = el("button", checked ? "checked" : "");
    b.title = title || label;
    b.disabled = !!disabled;
    b.append(
      file && !checked
        ? documentIcon(file)
        : checked || glyph
          ? icon(checked ? "Check" : glyph)
          : el("i"),
      el("span", "", label),
    );
    if (key) b.append(el("kbd", "", key));
    b.onclick = (e) => {
      e.stopPropagation();
      hideMenu();
      enqueue(run);
    };
    box.append(b);
  }
  box.hidden = false;
  box.scrollTop = 0;
  const rect = anchor.getBoundingClientRect?.() || anchor;
  box.style.left =
    Math.max(6, Math.min(rect.left, innerWidth - box.offsetWidth - 6)) + "px";
  box.style.top =
    Math.max(6, Math.min(rect.bottom + 5, innerHeight - box.offsetHeight - 6)) +
    "px";
  box.querySelector(".checked")?.scrollIntoView({ block: "nearest" });
  panelLens(false);
}
function popup(list, anchor) {
  showMenu(
    list.map((k) => {
      if (k === "-") return k;
      const [label, key, glyph] = actions[k];
      return {
        label: k === "split" && pair ? "退出左右分栏" : label,
        key,
        glyph,
        checked:
          k === "split"
            ? !!pair
            : k === "lock"
              ? active?.locked
              : s[k] === true,
        disabled:
          (k === "swap" && (!pair || pair[0] === pair[1])) ||
          (!active && requires.includes(k)) ||
          (["decode", "reload", "copyPath"].includes(k) && !active?.path) ||
          (active?.locked &&
            ["cut", "paste", "trim", "dedup", "blank", "undo", "redo"].includes(
              k,
            )),
        run: () => action(k, anchor),
      };
    }),
    anchor,
  );
}
function renderRecent() {
  const area = $("#recent");
  area.replaceChildren();
  $("#clear").hidden = !recent.length;
  if (!recent.length) {
    const well = el("div", "empty");
    well.append(
      icon("Files"),
      el("strong", "", s.remember ? "还没有打开过文档" : "最近记录已关闭"),
      el("span", "", "拖放文件到这里，或点击选择文件"),
    );
    well.onclick = () => enqueue(() => action("open"));
    area.append(well);
  }
  for (const path of recent) {
    const row = el("div", "recent"),
      cols = el("div", "grow");
    const badge = el("div", "badge");
    badge.append(documentIcon(path, true));
    cols.append(el("strong", "", base(path)), el("small", "", path));
    const x = el("button");
    x.append(icon("X"));
    x.title = "从历史记录中移除";
    x.onclick = (e) => {
      e.stopPropagation();
      recent = recent.filter((p) => p !== path);
      renderRecent();
      later();
    };
    row.append(badge, cols, x);
    row.title = path;
    row.onclick = () => enqueue(() => openMany([path]));
    area.append(row);
  }
}
function showSettings(show) {
  $("#overlay").hidden = !show;
  panelLens(true);
  if (show) {
    hideMenu();
    Promise.all([call("formats"), call("menu")])
      .then(([formats, menu]) => {
        formatsRegistered = formats;
        registered = menu;
        if (!$("#overlay").hidden) {
          if (!$("#formats").disabled) $("#formats").checked = formats;
          if (!$("#menu").disabled) $("#menu").checked = menu;
        }
      })
      .catch((e) => toast(e.message));
    fields();
    $("#fields").scrollTop = 0;
    if (!fonts.length)
      call("fonts").then((list) => {
        fonts = list;
        fillFonts();
      });
  } else active?.view.focus();
}
const media = matchMedia("(prefers-color-scheme: dark)");
const dark = () => s.theme === "dark" || (s.theme === "auto" && media.matches);
function apply(refresh = true) {
  const root = document.documentElement;
  for (const [key, min, max] of [
    ["uiSize", 10, 15],
    ["codeSize", 8, 18],
    ["lineHeight", 1.2, 2.4],
    ["spacing", 0, 4],
  ]) {
    s[key] = Number.isFinite(s[key])
      ? Math.max(min, Math.min(max, s[key]))
      : defaults[key];
  }
  root.style.setProperty("--lineHeight", s.lineHeight);
  root.style.setProperty("--spacing", s.spacing + "px");
  root.classList.toggle("dark", dark());
  for (const k of ["ui", "code"]) {
    root.style.setProperty("--" + k + "Font", JSON.stringify(s[k + "Font"]));
    root.style.setProperty("--" + k + "Size", s[k + "Size"] + "px");
  }
  root.style.setProperty("--wash", s.wash / 100);
  root.style.setProperty("--hue", s.hue);
  post("look", { ...s, dark: dark() });
  if (ready && s.glass && lastStatus.state !== "running") status();
  if (!s.glass) {
    lastStatus = { state: "off" };
    clearTimeout(statusTimer);
    engine();
  }
  $('[data-act="theme"]').replaceChildren(icon(dark() ? "Sun" : "Moon"));
  for (const b of document.querySelectorAll('[data-act="wrap"]'))
    b.classList.toggle("selected", s.wrap);
  if (refresh)
    for (const d of mirror ? [...docs, mirror] : docs) {
      configure(d, s);
      d.view.requestMeasure();
    }
  later();
}
media.onchange = () => apply();
function engine() {
  const running = lastStatus.state === "running";
  document.documentElement.classList.toggle("solid", !running || !s.glass);
  if (!running || !s.glass) $("#workspace").style.clipPath = "";
  const name = !s.glass
    ? "玻璃已关闭"
    : running
      ? "rf-glass"
      : lastStatus.state === "failed"
        ? "玻璃不可用 · 纯色背景"
        : "正在启动玻璃";
  const label =
    running && lastStatus.mode === "Affinity"
      ? "兼容模式 · 截图可能不显示窗口"
      : running
        ? "实时玻璃已开启"
        : name;
  if ($("#glassStatus")) $("#glassStatus").textContent = label;
}
function panelLens(settings) {
  const panel = $(settings ? "aside" : "#popup");
  const r = panel.getBoundingClientRect(),
    d = devicePixelRatio;
  // Cut the editor out beneath the panel so the native lens can show
  // through without a second layer of text competing with menu labels.
  const area = $("#workspace");
  const box = (
    !$("#popup").hidden ? $("#popup") : $("aside")
  ).getBoundingClientRect();
  if (!box.width || !s.glass || lastStatus.state !== "running")
    area.style.clipPath = "";
  else {
    const { left: x, top: y, right: b, bottom: c } = box;
    area.style.clipPath = `path(evenodd,"M0 0H${innerWidth}V${innerHeight}H0Z M${x + 13} ${y}H${b - 13}a13 13 0 0 1 13 13V${c - 13}a13 13 0 0 1 -13 13H${x + 13}a13 13 0 0 1 -13 -13V${y + 13}a13 13 0 0 1 13 -13Z")`;
  }
  post("lens", {
    settings,
    rect:
      r.width && r.height
        ? [r.x * d, r.y * d, r.width * d, r.height * d]
        : null,
    radius: 13 * d,
  });
}
let statusTimer,
  polling = false,
  attempts = 0;
async function status() {
  if (polling) return;
  polling = true;
  clearTimeout(statusTimer);
  const old = lastStatus.state;
  lastStatus = await call("status");
  polling = false;
  engine();
  if (old !== lastStatus.state && lastStatus.state === "running") {
    panelLens(false);
    panelLens(true);
  }
  if (s.glass && lastStatus.state === "starting") attempts++;
  else attempts = 0;
  if (s.glass)
    statusTimer = setTimeout(status, attempts && attempts < 45 ? 24 : 1800);
}
function updateLabel() {
  if (!$("#updateMessage")) return;
  $("#updateMessage").textContent = updateMessage;
  $("#checkNow").disabled = checking;
  $("#releasePage").hidden = !available;
  if ($("#checkNow").matches(":focus"))
    $("#updateMessage").scrollIntoView({ block: "nearest" });
}
async function checkUpdates(automatic = false) {
  if (checking || (automatic && !s.autoUpdate)) return;
  checking = true;
  updateMessage = "正在检查 GitHub 上的稳定版本…";
  updateLabel();
  try {
    const result = await call("updates");
    available = result.available;
    updateMessage = available
      ? "发现新版本 " + result.tag
      : result.missing
        ? "暂未找到公开发布的稳定版本。"
        : "没有可用更新。GitHub 最新稳定版为 " + result.tag + "。";
    if (automatic && available && s.autoUpdate)
      enqueue(async () => {
        if (
          await ask(
            "发现新版本",
            updateMessage + "，是否前往 GitHub 查看更新？",
            [
              [true, "查看发布页"],
              [null, "稍后"],
            ],
          )
        )
          await call("homepage", { releases: true });
      });
  } catch (e) {
    updateMessage = "检查失败，请稍后重试。 " + e.message;
  } finally {
    checking = false;
    updateLabel();
  }
}
function showAbout() {
  showSettings(true);
  $("#about").scrollIntoView({ block: "start" });
}
function fillFonts() {
  for (const k of ["uiFont", "codeFont"]) {
    const sel = $("#" + k);
    if (!sel) continue;
    sel.replaceChildren();
    for (const name of new Set([s[k], defaults[k], ...fonts]))
      sel.add(new Option(name, name));
    sel.value = s[k];
  }
}
function fields() {
  const box = $("#fields");
  box.replaceChildren();
  const heading = (name, glyph) => {
    const h = el("h4", "", name);
    h.prepend(icon(glyph));
    box.append(h);
  };
  const field = (k, label, opts, min, max, step = 1) => {
    const row = el("label", "setting"),
      control = el(Array.isArray(opts) ? "select" : "input");
    control.id = k;
    row.append(el("span", "", label));
    const value = el("output");
    if (Array.isArray(opts)) {
      for (const entry of opts) {
        const [v, t] = Array.isArray(entry) ? entry : [entry, entry];
        control.add(new Option(t, v));
      }
      control.value = s[k];
    } else if (opts === "range") {
      control.type = "range";
      control.min = min;
      control.max = max;
      control.step = step;
      control.value = s[k];
      value.textContent = s[k];
    } else {
      control.type = "checkbox";
      control.checked =
        k === "formats" ? formatsRegistered : k === "menu" ? registered : s[k];
    }
    row.append(control);
    if (opts === "range") row.append(value);
    control.oninput = async () => {
      if (k === "formats") {
        control.disabled = true;
        try {
          if (
            !control.checked &&
            !(await ask(
              "移除文档图标注册？",
              "如果 GlassNote 是某些类型的默认应用，请先在 Windows 设置里为这些文件选择其他应用。",
              [
                [null, "取消"],
                [true, "已更改，移除注册"],
              ],
            ))
          )
            return;
          formatsRegistered = await call("formats", { on: control.checked });
          toast(
            formatsRegistered
              ? "已添加到 Windows 默认应用列表"
              : "已移除文档图标注册",
          );
        } catch (e) {
          toast(e.message);
        } finally {
          control.checked = formatsRegistered;
          control.disabled = false;
        }
        return;
      }
      if (k === "menu") {
        control.disabled = true;
        try {
          registered = await call("menu", { on: control.checked });
          toast(registered ? "已注册当前用户右键菜单" : "已移除右键菜单");
        } catch (e) {
          toast(e.message);
        } finally {
          control.disabled = false;
          control.checked = registered;
        }
        return;
      }
      const isNum = typeof s[k] === "number";
      s[k] =
        control.type === "checkbox"
          ? control.checked
          : isNum
            ? +control.value
            : control.value;
      value.textContent = s[k];
      if (k === "remember" && !s[k]) {
        recent = [];
        renderRecent();
      }
      if (k === "remember" && s[k]) renderRecent();
      apply(
        !["frost", "refraction", "saturation", "tint", "wash", "hue"].includes(
          k,
        ),
      );
      if (k === "glass") {
        attempts = 0;
        engine();
        status();
      }
    };
    box.append(row);
  };
  heading("主题与玻璃", "Palette");
  field("theme", "颜色模式", [
    ["light", "浅色"],
    ["dark", "深色"],
    ["auto", "跟随系统"],
  ]);
  field("glass", "启用 rf-glass");
  const state = el("small");
  state.id = "glassStatus";
  box.append(state);
  engine();
  for (const [k, label] of Object.entries({
    frost: "磨砂度",
    refraction: "折射度",
    saturation: "饱和度",
    tint: "染色强度",
    hue: "色调",
    wash: "界面遮罩",
  }))
    field(k, label, "range", k === "wash" ? 10 : 0, k === "hue" ? 360 : 100);
  const reset = el("button", "reset", "恢复玻璃默认值");
  reset.onclick = () => {
    for (const k of [
      "frost",
      "refraction",
      "saturation",
      "tint",
      "hue",
      "wash",
    ])
      s[k] = defaults[k];
    apply();
    fields();
  };
  box.append(reset);
  heading("字体与排版", "Type");
  field("uiFont", "软件字体", []);
  field("uiSize", "软件字号", "range", 10, 15);
  field("codeFont", "代码字体", []);
  field("codeSize", "代码字号", "range", 8, 18);
  field("lineHeight", "行间距（倍）", "range", 1.2, 2.4, 0.1);
  field("spacing", "字间距（px）", "range", 0, 4, 0.1);
  fillFonts();
  field("tabSize", "缩进空格数", [2, 4, 8]);
  field("wrap", "自动换行");
  field("wrapMarks", "显示自动换行符 ↵");
  field("lines", "显示行号");
  field("folds", "显示折叠栏");
  heading("启动与系统", "SlidersHorizontal");
  field("restore", "启动时恢复已打开的文件");
  field("remember", "保存最近记录");
  field("menu", "右键菜单「用GlassNote打开」");
  box.append(
    el(
      "small",
      "",
      "仅为当前用户注册。Windows 11 可在「显示更多选项」中找到。",
    ),
  );
  field("formats", "注册文档类型与图标");
  const all = el(
    "button",
    "defaultApps",
    "一键注册全部 " + formatCount + " 种扩展名并打开默认应用",
  );
  all.prepend(icon("ExternalLink"));
  all.onclick = async () => {
    all.disabled = true;
    try {
      const result = await call("defaults");
      formatsRegistered = true;
      $("#formats").checked = true;
      toast(
        result.opened
          ? "已注册，请在 Windows 中确认默认应用"
          : "已注册，请手动打开 Windows 设置 → 应用 → 默认应用",
      );
    } catch (e) {
      toast(e.message);
    } finally {
      all.disabled = false;
    }
  };
  box.append(all);
  box.append(
    el(
      "small",
      "",
      "注册后由 Windows 确认默认打开方式。若系统没有批量设置选项，请在 GlassNote 页面按扩展名选择。",
    ),
  );
  heading("关于 GlassNote", "Info");
  box.lastElementChild.id = "about";
  const name = el("div", "aboutBrand", "GlassNote  " + version);
  name.prepend($("#brand svg").cloneNode(true));
  box.append(
    name,
    el(
      "small",
      "",
      "Windows 文本阅读器与代码编辑器 · Rust / CodeMirror 6 / rf-glass",
    ),
  );
  field("autoUpdate", "启动时自动检查更新");
  const row = el("div", "updateActions"),
    home = button("homepage", "项目主页", "ExternalLink"),
    check = el("button", "primary", "检查更新"),
    releases = el("button", "", "查看发布页"),
    msg = el("small");
  check.id = "checkNow";
  releases.id = "releasePage";
  msg.id = "updateMessage";
  check.onclick = () => checkUpdates();
  releases.onclick = () => enqueue(() => call("homepage", { releases: true }));
  row.append(check, home, releases);
  box.append(row, msg);
  updateLabel();
}

async function action(k, anchor = $("#brand")) {
  const d = active;
  if (menus[k]) {
    popup(menus[k][1], anchor);
    anchor.classList.add("selected");
    return;
  }
  if (!d && requires.includes(k)) return;
  switch (k) {
    case "home":
      activate(null);
      break;
    case "new":
      add({ text: "", path: null, enc: "UTF-8", eol: "CRLF" });
      break;
    case "open":
      return openMany(await call("openDialog"));
    case "history":
      return showMenu(
        recent.length
          ? recent.map((path) => ({
              label: base(path),
              title: path,
              file: path,
              run: () => openMany([path]),
            }))
          : [{ label: "暂无记录", disabled: true }],
        anchor,
      );
    case "all":
      return showMenu(
        docs.map((item) => ({
          label: item.name,
          file: item.name,
          title: item.path,
          checked: item === active,
          run: () => activate(item),
        })),
        anchor,
      );
    case "detach":
      return detach(d);
    case "split":
      return split();
    case "mirror":
      return split(true);
    case "swap":
      if (pair) {
        pair.reverse();
        side = pair.indexOf(active);
        renderPanels();
      }
      return;
    case "save":
    case "saveAs":
      return save(d, k === "saveAs");
    case "saveAll":
      for (const item of docs) if (dirty(item) && !(await save(item))) break;
      break;
    case "close":
      return closeDoc(d);
    case "others":
      for (const item of [...docs])
        if (item !== d && !(await closeDoc(item))) break;
      break;
    case "reload":
      return reload(d);
    case "paste": {
      if (d.locked) break;
      const text = await call("paste");
      if (text) d.view.dispatch(d.view.state.replaceSelection(text));
      d.view.focus();
      break;
    }
    case "copyPath": {
      const area = el("textarea");
      area.value = d.path;
      document.body.append(area);
      area.select();
      const done = document.execCommand("copy");
      area.remove();
      d.view.focus();
      if (done) toast("已复制文件路径");
      break;
    }
    case "clear":
      if (
        await ask("清空最近打开记录？", "磁盘上的文档会保留。", [
          [true, "清空"],
          [null, "取消"],
        ])
      ) {
        recent = [];
        later();
        renderRecent();
      }
      break;
    case "exit":
    case "quit":
      return exit();
    case "min":
    case "max":
      post(k);
      break;
    case "lock":
      d.locked = !d.locked;
      configure(d, s);
      tabs();
      break;
    case "wrap":
    case "folds":
    case "wrapMarks":
    case "lines":
      s[k] = !s[k];
      apply();
      break;
    case "theme":
      s.theme = dark() ? "light" : "dark";
      apply();
      break;
    case "settings":
      showSettings($("#overlay").hidden);
      break;
    case "about":
      showAbout();
      break;
    case "check":
      showAbout();
      checkUpdates();
      break;
    case "homepage":
      await call("homepage");
      break;
    case "zoomIn":
    case "zoomOut":
    case "zoomReset":
      s.codeSize =
        k === "zoomReset"
          ? defaults.codeSize
          : Math.max(8, Math.min(18, s.codeSize + (k === "zoomIn" ? 1 : -1)));
      apply();
      break;
    case "choose":
    case "decode":
    case "encoding":
    case "language":
    case "eol": {
      const list =
        k === "language"
          ? Object.keys(languages)
          : k === "eol"
            ? ["CRLF", "LF", "CR"]
            : encodings;
      const current =
        k === "language"
          ? d.lang
          : k === "eol"
            ? d.eol
            : k === "choose"
              ? ""
              : d.enc;
      const options = list.map((x) => ({
        label: x,
        checked: current === x,
        run: async () => {
          if (k === "choose")
            return openMany(await call("openDialog"), false, x);
          if (k === "decode") return reload(d, x);
          if (k === "language") {
            setLanguage(d, x);
            if (mirror?.source === d) setLanguage(mirror, x);
          }
          if (k === "encoding") {
            d.enc = x;
            toast("保存时将使用 " + x);
          }
          if (k === "eol") d.eol = x;
          d.wasDirty = dirty(d);
          tabs();
          later();
        },
      }));
      if (k === "encoding" && d.path)
        options.unshift(
          {
            label: "重新读取编码…",
            glyph: "History",
            run: () => action("decode", anchor),
          },
          "-",
        );
      showMenu(
        options,
        anchor,
        k === "encoding" ? "转换为 · 保存后生效" : actions[k][0],
      );
      break;
    }
    default:
      if (command(d, k) === false)
        toast(k === "unfoldAll" ? "没有已折叠的内容" : "未找到可折叠的内容");
  }
}
function setup() {
  const panelObserver = new ResizeObserver(() => {
    panelLens(false);
    panelLens(true);
  });
  panelObserver.observe($("#popup"));
  panelObserver.observe($("aside"));
  window.addEventListener("resize", () => {
    panelLens(true);
    panelLens(false);
  });
  for (const i of document.querySelectorAll("[data-icon]"))
    i.replaceWith(icon(i.dataset.icon));
  for (const [k, [name]] of Object.entries(menus))
    $("#menus").append(button(k, name));
  for (const [target, acts] of Object.entries({
    tools: ["open", "save", "find", "theme", "settings"],
    system: ["min", "max", "quit"],
    plus: ["new"],
    actions: ["undo", "redo", "wrap", "split", "all"],
  })) {
    for (const key of acts)
      $("#" + target).append(
        button(key, "", target === "plus" ? "Plus" : actions[key][2]),
      );
  }
  for (const k of ["open", "new"]) {
    const [label, , glyph] = actions[k],
      b = button(k, label, glyph);
    b.className = k === "open" ? "primary" : "secondary";
    $("#primary").append(b);
  }
  for (const k of ["new", "open", "wrap", "settings"]) {
    const [label, key, glyph] = actions[k],
      b = button(k, label, glyph);
    b.append(el("kbd", "", key));
    $("#quick").append(b);
  }
  for (const side of ["n", "s", "e", "w", "ne", "se", "sw", "nw"]) {
    const edge = el("div", "edge " + side);
    edge.onmousedown = (e) => {
      if (e.button === 0) post("resize", { dir: side });
    };
    document.body.append(edge);
  }
  document.addEventListener("pointerdown", (e) => {
    if (!e.target.closest("#popup")) hideMenu();
  });
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-act]");
    if (b) enqueue(() => action(b.dataset.act, b));
    if (e.target === $("#overlay")) showSettings(false);
  });
  for (const part of [$("#bar"), $("#strip")]) {
    part.onmousedown = (e) => {
      if (!e.target.closest("button,.tab") && !e.button && e.detail < 2)
        post("drag");
    };
    part.ondblclick = (e) => {
      if (!e.target.closest("button,.tab")) post("max");
    };
  }
  $("#tabs").onwheel = (e) => {
    $("#tabs").scrollLeft += e.deltaY;
  };
  $("#editor").oncontextmenu = (e) => {
    e.preventDefault();
    if (!e.target.closest(".cm-panel,.mirror,.paneHead,#divider"))
      popup(
        [
          "undo",
          "redo",
          "-",
          "cut",
          "copy",
          "paste",
          "selectAll",
          "-",
          "find",
          "toggleFold",
          "wrap",
          "lock",
        ],
        { left: e.clientX, bottom: e.clientY },
      );
  };
  document.addEventListener(
    "keydown",
    (e) => {
      if ($("#dialog").open) return;
      if (e.isComposing) return;
      if (e.key === "Escape") {
        if (!$("#popup").hidden) {
          hideMenu();
          e.preventDefault();
          e.stopPropagation();
        } else if (!$("#overlay").hidden) showSettings(false);
        return;
      }
      if (!$("#overlay").hidden) return;
      let k;
      const key = e.key.toLowerCase();
      if (e.ctrlKey) {
        if (key === "tab" && docs.length) {
          e.preventDefault();
          activate(
            docs[
              (docs.indexOf(active) + (e.shiftKey ? -1 : 1) + docs.length) %
                docs.length
            ],
          );
          return;
        }
        k = {
          "\\": "split",
          n: "new",
          o: "open",
          s: e.shiftKey ? "saveAs" : e.altKey ? "saveAll" : "save",
          w: "close",
          f: e.shiftKey ? "toggleFold" : "find",
          h: "replace",
          g: "goto",
          ",": "settings",
          "=": "zoomIn",
          "+": "zoomIn",
          "-": "zoomOut",
          0: "zoomReset",
        }[key];
      } else if (e.altKey && key === "z") k = "wrap";
      else if (key === "f5") k = "reload";
      if (k) {
        e.preventDefault();
        e.stopPropagation();
        enqueue(() => action(k));
      }
    },
    true,
  );
}
async function init() {
  // Restore dialogs and slow disks must not strand a cloaked window.
  const fallback = setTimeout(() => post("reveal"), 900);
  setup();
  setupDivider();
  const config = await call("init");
  version = config.version;
  window.receive({ event: "size", max: config.max });
  encodings = config.encodings;
  registered = config.menu;
  formatsRegistered = config.formats;
  formatCount = config.count;
  const store = config.store || {};
  Object.assign(s, store.settings);
  if (
    !store.settings?.typographyVersion &&
    s.uiSize === 14 &&
    s.codeSize === 16
  ) {
    s.uiSize = defaults.uiSize;
    s.codeSize = defaults.codeSize;
  }
  recent = s.remember ? store.recent || [] : [];
  sharedState = JSON.stringify([s, recent]);
  setRatio(store.ratio || 0.5);
  apply();
  activate(null);
  status();
  if (config.transfer) {
    try {
      receiveTab(config.transfer);
    } catch (e) {
      post("reject");
      return;
    }
  }
  if (s.restore && store.tabs?.length) {
    await openMany(store.tabs, true);
    const current = docs.find((d) => same(d.path, store.active));
    if (current) activate(current);
    if (store.panes?.length === 2) {
      const restored = store.panes.map((path) =>
        docs.find((d) => same(d.path, path)),
      );
      if (restored.every(Boolean)) {
        pair = restored;
        activate(pair.includes(current) ? current : pair[0]);
      }
    }
  }
  await openMany(config.paths);
  ready = true;
  later();
  const start = performance.now();
  const show = () => {
    if (
      s.glass &&
      (!lastStatus.state || lastStatus.state === "starting") &&
      performance.now() - start < 200
    ) {
      setTimeout(show, 16);
      return;
    }
    clearTimeout(fallback);
    post("reveal");
  };
  let scheduled = false;
  const afterPaint = () => {
    if (!scheduled) {
      scheduled = true;
      show();
    }
  };
  const paint = setTimeout(afterPaint, 80);
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      clearTimeout(paint);
      afterPaint();
    }),
  );
  if (!config.transfer && s.autoUpdate)
    setTimeout(() => checkUpdates(true), 3500);
}
enqueue(init);
