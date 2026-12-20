import { EditorState, Compartment } from "@codemirror/state";
import {
  EditorView,
  keymap,
  lineNumbers,
  highlightActiveLine,
  highlightActiveLineGutter,
  drawSelection,
  rectangularSelection,
} from "@codemirror/view";
import {
  defaultKeymap,
  history,
  historyKeymap,
  historyField,
  indentWithTab,
  undo,
  redo,
} from "@codemirror/commands";
import {
  StreamLanguage,
  HighlightStyle,
  syntaxHighlighting,
  foldAll,
  unfoldAll,
  toggleFold,
  codeFolding,
  foldKeymap,
  foldState,
  bracketMatching,
  indentOnInput,
  indentUnit,
} from "@codemirror/language";
import {
  search,
  searchKeymap,
  openSearchPanel,
  gotoLine,
  highlightSelectionMatches,
} from "@codemirror/search";
import { extraFolds, foldMargin } from "./folding.js";
import { tags as t } from "@lezer/highlight";
import { javascript } from "@codemirror/lang-javascript";
import { rust } from "@codemirror/lang-rust";
import { python } from "@codemirror/lang-python";
import { sql } from "@codemirror/lang-sql";
import { cpp } from "@codemirror/lang-cpp";
import { java } from "@codemirror/lang-java";
import { go } from "@codemirror/lang-go";
import { html } from "@codemirror/lang-html";
import { css } from "@codemirror/lang-css";
import { json } from "@codemirror/lang-json";
import { markdown } from "@codemirror/lang-markdown";
import { xml } from "@codemirror/lang-xml";
import { php } from "@codemirror/lang-php";
import { yaml } from "@codemirror/lang-yaml";
import { kotlin, csharp } from "@codemirror/legacy-modes/mode/clike";
import { shell } from "@codemirror/legacy-modes/mode/shell";
import { powerShell } from "@codemirror/legacy-modes/mode/powershell";
import { properties } from "@codemirror/legacy-modes/mode/properties";
import { toml } from "@codemirror/legacy-modes/mode/toml";
import { ruby } from "@codemirror/legacy-modes/mode/ruby";
import { swift } from "@codemirror/legacy-modes/mode/swift";
import { lua } from "@codemirror/legacy-modes/mode/lua";

const legacy = (mode) => () => StreamLanguage.define(mode);
export const languages = {
  纯文本: ["txt log text csv tsv", () => []],
  Rust: ["rs", rust],
  Python: ["py pyw", python],
  JavaScript: ["js jsx mjs cjs", () => javascript({ jsx: true })],
  TypeScript: [
    "ts tsx mts cts",
    () => javascript({ jsx: true, typescript: true }),
  ],
  "C / C++": ["c cpp h hpp cc cxx ino", cpp],
  "C#": ["cs", legacy(csharp)],
  Java: ["java", java],
  Go: ["go", go],
  Kotlin: ["kt kts", legacy(kotlin)],
  HTML: ["htm html vue svelte", html],
  CSS: ["css", css],
  JSON: ["json jsonl jsonc", json],
  Markdown: ["md markdown mdx", markdown],
  SQL: ["sql", sql],
  XML: ["xml svg xaml rss", xml],
  PHP: ["php", php],
  YAML: ["yaml yml", yaml],
  TOML: ["toml", legacy(toml)],
  INI: ["ini cfg properties conf env", legacy(properties)],
  Shell: ["sh bash zsh", legacy(shell)],
  PowerShell: ["ps1 psm1 psd1", legacy(powerShell)],
  Ruby: ["rb", legacy(ruby)],
  Lua: ["lua", legacy(lua)],
  Swift: ["swift", legacy(swift)],
};
export const detectLanguage = (name) =>
  Object.keys(languages).find((k) =>
    languages[k][0].split(" ").includes(name.toLowerCase().split(".").pop()),
  ) || "纯文本";
const highlight = HighlightStyle.define([
  {
    tag: [t.keyword, t.operatorKeyword, t.modifier, t.controlKeyword, t.meta],
    color: "var(--violet)",
  },
  {
    tag: [t.string, t.regexp, t.special(t.string), t.inserted],
    color: "var(--green)",
  },
  {
    tag: [t.number, t.bool, t.null, t.atom, t.deleted],
    color: "var(--orange)",
  },
  {
    tag: [
      t.function(t.variableName),
      t.function(t.propertyName),
      t.labelName,
      t.attributeName,
      t.heading,
    ],
    color: "var(--blue)",
  },
  {
    tag: [
      t.tagName,
      t.typeName,
      t.className,
      t.namespace,
      t.standard(t.variableName),
      t.propertyName,
    ],
    color: "var(--teal)",
  },
  { tag: t.comment, color: "var(--comment)", fontStyle: "italic" },
  { tag: [t.strong, t.heading], fontWeight: "bold" },
  { tag: t.emphasis, fontStyle: "italic" },
  { tag: t.link, textDecoration: "underline", color: "var(--blue)" },
  { tag: t.invalid, color: "var(--danger)" },
]);
const phrases = EditorState.phrases.of({
  Find: "查找",
  Replace: "替换",
  next: "下一个",
  previous: "上一个",
  all: "全选",
  "match case": "区分大小写",
  "by word": "全词匹配",
  regexp: "正则表达式",
  replace: "替换",
  "replace all": "全部替换",
  close: "关闭",
  "Go to line": "跳转到行",
  go: "跳转",
  "Fold line": "折叠行",
  "Unfold line": "展开行",
  "Control character": "控制字符",
  "replaced $ matches": "已替换 $ 处",
  "replaced match on line $": "已替换第 $ 行的匹配项",
});
const lang = new Compartment(),
  layout = new Compartment();
const options = (s, d) => [
  s.wrap ? EditorView.lineWrapping : [],
  s.lines ? [lineNumbers(), highlightActiveLineGutter()] : [],
  s.folds ? foldMargin : [],
  s.wrap && s.wrapMarks
    ? EditorView.editorAttributes.of({ class: "wrapMarks" })
    : [],
  EditorState.tabSize.of(s.tabSize),
  indentUnit.of(" ".repeat(s.tabSize)),
  EditorState.readOnly.of(!!d.locked),
  EditorView.editable.of(!d.locked),
];
const transferFields = { history: historyField, folds: foldState };
export function snapshot(d) {
  const { view, clean, panel, ...meta } = d;
  return {
    meta,
    state: view.state.toJSON(transferFields),
    baseline: view.state.doc.eq(clean) ? null : clean.toString(),
    top: view.scrollDOM.scrollTop,
    left: view.scrollDOM.scrollLeft,
  };
}
export function create(d, s, onUpdate, restored) {
  if (!d.panel) {
    d.panel = document.createElement("div");
    d.panel.className = "documentPanel";
    document.querySelector("#editor").append(d.panel);
  }
  const extensions = [
    phrases,
    history(),
    drawSelection(),
    rectangularSelection(),
    highlightActiveLine(),
    bracketMatching(),
    indentOnInput(),
    search({ top: true }),
    highlightSelectionMatches(),
    EditorState.allowMultipleSelections.of(true),
    codeFolding(),
    lang.of([languages[d.lang][1](), extraFolds(d.lang)]),
    layout.of(options(s, d)),
    syntaxHighlighting(highlight),
    keymap.of([
      indentWithTab,
      ...defaultKeymap,
      ...searchKeymap,
      ...historyKeymap,
      ...foldKeymap,
    ]),
    EditorView.updateListener.of((u) => {
      if (u.docChanged || u.selectionSet) onUpdate(u);
    }),
  ];
  const state = restored
    ? EditorState.fromJSON(restored, { extensions }, transferFields)
    : EditorState.create({ doc: d.text, extensions });
  const editor = new EditorView({ parent: d.panel, state });
  delete d.text;
  return editor;
}
export function configure(d, s) {
  d.view.dispatch({ effects: layout.reconfigure(options(s, d)) });
}
export function setLanguage(d, name) {
  if (d.lang !== name) unfoldAll(d.view);
  d.lang = name;
  d.view.dispatch({
    effects: lang.reconfigure([languages[name][1](), extraFolds(name)]),
  });
}
export function command(d, cmd) {
  const view = d.view;
  if (cmd === "find" || cmd === "replace") {
    openSearchPanel(view);
    if (cmd === "replace") view.dom.querySelector("[name=replace]")?.focus();
    return;
  }
  if (cmd === "goto") {
    gotoLine(view);
    return;
  }
  view.focus();
  const fold = { toggleFold, foldAll, unfoldAll }[cmd];
  if (fold) return fold(view);
  if (cmd === "undo" || cmd === "redo") {
    if (!d.locked) (cmd === "undo" ? undo : redo)(view);
    return;
  }
  if (["copy", "cut", "selectAll"].includes(cmd)) {
    document.execCommand(cmd);
    return;
  }
  if (d.locked) return;
  const doc = view.state.doc,
    value = doc.toString();
  let next = value;
  if (cmd === "blank")
    next = value
      .split("\n")
      .filter((s) => s.trim())
      .join("\n");
  if (cmd === "trim") next = value.replace(/[ \t]+$/gm, "");
  if (cmd === "dedup") next = [...new Set(value.split("\n"))].join("\n");
  if (next !== value)
    view.dispatch({ changes: { from: 0, to: doc.length, insert: next } });
}
