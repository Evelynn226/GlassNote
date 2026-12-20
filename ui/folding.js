import { RangeSetBuilder } from "@codemirror/state";
import { GutterMarker, gutter, ViewPlugin } from "@codemirror/view";
import {
  foldable,
  foldEffect,
  foldedRanges,
  foldService,
  unfoldEffect,
  syntaxTree,
} from "@codemirror/language";

// TOML and INI use stream parsers. Expose their sections through the same
// fold service that CodeMirror uses for structured languages.
const section = /^\s*\[{1,2}[^\]\r\n]+\]{1,2}\s*(?:[#;].*)?$/;
const comment = /^\s*[#;]/;
function configRange({ doc }, start, end) {
  const line = doc.lineAt(start);
  const header = section.test(line.text);
  if (
    !header &&
    (!comment.test(line.text) ||
      (line.number > 1 && comment.test(doc.line(line.number - 1).text)))
  )
    return null;
  let to = end;
  for (let i = line.number + 1; i <= doc.lines; i++) {
    const next = doc.line(i);
    if (header ? section.test(next.text) : !comment.test(next.text)) break;
    if (next.text.trim()) to = next.to;
  }
  return to > end ? { from: end, to } : null;
}
export function extraFolds(name) {
  return name === "TOML" || name === "INI" ? foldService.of(configRange) : [];
}

function target(state, line) {
  let folded;
  foldedRanges(state).between(line.from, line.to, (from, to) => {
    if (!folded && from >= line.from) folded = { from, to, closed: true };
  });
  return folded || foldable(state, line.from, line.to);
}

class Marker extends GutterMarker {
  constructor(kind) {
    super();
    this.kind = kind;
  }
  toDOM() {
    const span = document.createElement("span");
    span.className = "foldMark " + this.kind;
    if (this.kind === "open" || this.kind === "closed") {
      span.title = this.kind === "open" ? "折叠" : "展开";
      span.setAttribute("aria-label", span.title);
    }
    return span;
  }
}
const open = new Marker("open"),
  closed = new Marker("closed"),
  mid = new Marker("mid"),
  tail = new Marker("tail");

// Render only the visible part of each guide, including wrapped line heights.
function marks(view) {
  const builder = new RangeSetBuilder();
  let end = -1;
  for (const line of view.viewportLineBlocks) {
    const range = target(view.state, line);
    if (range) {
      builder.add(line.from, line.from, range.closed ? closed : open);
      if (!range.closed) end = Math.max(end, range.to);
    } else if (line.from <= end) {
      builder.add(line.from, line.from, line.to >= end ? tail : mid);
    }
  }
  return builder.finish();
}
const plugin = ViewPlugin.fromClass(
  class {
    constructor(view) {
      this.set = marks(view);
    }
    update(u) {
      if (
        u.docChanged ||
        u.viewportChanged ||
        u.startState.facet(foldService) !== u.state.facet(foldService) ||
        syntaxTree(u.startState) !== syntaxTree(u.state) ||
        foldedRanges(u.startState) !== foldedRanges(u.state)
      )
        this.set = marks(u.view);
    }
  },
);
export const foldMargin = [
  plugin,
  gutter({
    class: "cm-foldGutter",
    markers: (view) => view.plugin(plugin).set,
    initialSpacer: () => closed,
    domEventHandlers: {
      click(view, line) {
        const range = target(view.state, line);
        if (!range) return false;
        const effect = range.closed ? unfoldEffect : foldEffect;
        view.dispatch({
          effects: effect.of({ from: range.from, to: range.to }),
        });
        return true;
      },
    },
  }),
];
