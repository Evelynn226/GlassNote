// WebView2 handles file drops natively. Capture the pointer instead of
// starting an OLE drag so that the release outside the window still arrives.
export function tabDrag(tab, handlers) {
  tab.addEventListener("pointerdown", (start) => {
    if (start.button !== 0 || start.target.closest("button")) return;
    const strip = document.querySelector("#strip");
    const row = document.querySelector("#tabs");
    const pointer = start.pointerId;
    let ghost,
      mark,
      edge = 0,
      raf,
      x = start.clientX,
      y = start.clientY;
    function remove() {
      if (raf) cancelAnimationFrame(raf);
      document.body.classList.remove("tabDragging");
      row.removeEventListener("pointermove", move);
      row.removeEventListener("pointerup", finish);
      row.removeEventListener("lostpointercapture", remove);
      row.removeEventListener("pointercancel", remove);
      document.removeEventListener("keydown", cancel, true);
      if (row.hasPointerCapture(pointer)) row.releasePointerCapture(pointer);
      ghost?.remove();
      mark?.remove();
    }
    function cancel(e) {
      if (e.key === "Escape") {
        e.stopPropagation();
        remove();
      }
    }
    function outside() {
      return (
        x < 0 ||
        y < 0 ||
        x >= innerWidth ||
        y >= innerHeight ||
        (document.body.classList.contains("max") &&
          y > strip.getBoundingClientRect().bottom + 72)
      );
    }
    function inStrip() {
      const r = strip.getBoundingClientRect();
      return y >= r.top - 8 && y <= r.bottom + 10;
    }
    function slot() {
      const tabs = Array.from(row.querySelectorAll(".tab"));
      let index = tabs.findIndex((t) => {
        const r = t.getBoundingClientRect();
        return x < r.left + r.width / 2;
      });
      if (index < 0) index = tabs.length;
      const rect = (tabs[index] || tabs.at(-1)).getBoundingClientRect();
      const bounds = row.getBoundingClientRect();
      mark.style.left =
        Math.min(
          bounds.right,
          Math.max(
            bounds.left,
            index === tabs.length ? rect.right + 1 : rect.left - 3,
          ),
        ) + "px";
      mark.style.top = rect.top + "px";
      mark.style.height = rect.height + "px";
      return index;
    }
    function scroll() {
      if (!edge) return;
      row.scrollLeft += edge;
      slot();
      raf = requestAnimationFrame(scroll);
    }
    function move(e) {
      if (e.pointerId !== pointer) return;
      x = e.clientX;
      y = e.clientY;
      if (!ghost) {
        if (Math.hypot(x - start.clientX, y - start.clientY) < 6) return;
        ghost = document.createElement("div");
        ghost.className = "dragGhost";
        mark = document.createElement("div");
        mark.className = "insertMark";
        document.body.append(ghost, mark);
        document.body.classList.add("tabDragging");
      }
      ghost.textContent = outside()
        ? "在新窗口打开"
        : inStrip()
          ? tab.querySelector("span").textContent
          : document.body.classList.contains("max")
            ? "继续向下拖动以独立打开"
            : "拖出窗口以独立打开";
      ghost.style.left =
        Math.min(innerWidth - ghost.offsetWidth - 8, Math.max(8, x + 10)) +
        "px";
      ghost.style.top =
        Math.min(innerHeight - ghost.offsetHeight - 8, Math.max(8, y + 14)) +
        "px";
      mark.hidden = outside() || !inStrip();
      const r = row.getBoundingClientRect();
      const speed = mark.hidden
        ? 0
        : x > r.right - 22
          ? 10
          : x < r.left + 22
            ? -10
            : 0;
      if (!mark.hidden) slot();
      if (speed !== edge) {
        edge = speed;
        cancelAnimationFrame(raf);
        if (edge) scroll();
      }
    }
    function finish(e) {
      if (e.pointerId !== pointer) return;
      x = e.clientX;
      y = e.clientY;
      const index = ghost && inStrip() && !outside() ? slot() : null;
      remove();
      if (
        outside() &&
        (ghost || Math.hypot(x - start.clientX, y - start.clientY) > 6)
      )
        handlers.detach();
      else if (!ghost) handlers.activate();
      else if (index !== null) handlers.reorder(index);
    }
    row.setPointerCapture(pointer);
    row.addEventListener("pointermove", move);
    row.addEventListener("pointerup", finish);
    row.addEventListener("lostpointercapture", remove);
    row.addEventListener("pointercancel", remove);
    document.addEventListener("keydown", cancel, true);
  });
}
