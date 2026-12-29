"""Interactive Windows smoke test (Python 3.10+ and pywin32). Uses a private profile."""
import ctypes
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import win32gui
import win32process


def cycle(exe, root, expected):
    profile = root / "GlassNote"
    proc = subprocess.Popen([exe], env=dict(os.environ, LOCALAPPDATA=str(root)))
    hwnd = None
    try:
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline and proc.poll() is None:
            handles = []

            def collect(h, _):
                if (win32gui.IsWindowVisible(h)
                        and win32process.GetWindowThreadProcessId(h)[1] == proc.pid
                        and win32gui.GetClassName(h) == "GPUI::Window"):
                    handles.append(h)

            win32gui.EnumWindows(collect, None)
            if handles:
                hwnd = handles[0]
                hidden = ctypes.c_ulong()
                ctypes.windll.dwmapi.DwmGetWindowAttribute(hwnd, 14, ctypes.byref(hidden), 4)
                if not hidden.value:
                    break
            time.sleep(.05)
        else:
            raise RuntimeError(f"Native window did not appear, exit={proc.poll()}")
        time.sleep(3)
        assert proc.poll() is None and not ctypes.windll.user32.IsHungAppWindow(hwnd)
        children = subprocess.check_output(
            ["powershell.exe", "-NoProfile", "-Command",
             f'(Get-CimInstance Win32_Process -Filter "ParentProcessId={proc.pid}").Name'])
        assert b"webview" not in children.lower()
        win32gui.PostMessage(hwnd, 16, 0, 0)
        assert proc.wait(timeout=12) == 0
    finally:
        if proc.poll() is None:
            proc.kill()  # isolated test process only
            proc.wait()
    assert not (profile / "last-error.txt").exists()
    saved = json.loads((profile / "session.json").read_text(encoding="utf8"))
    for k in ("path", "lang", "enc", "pos"):
        assert [t[k] for t in saved["tabs"]] == [t[k] for t in expected["tabs"]], k
    assert saved["recent"] == expected["recent"]
    for k, v in expected["settings"].items():
        assert saved["settings"][k] == v, k
    for key, default in dict(uiSize=12, codeSize=13, lineHeight=1.6, flatMaximized=True).items():
        assert saved["settings"][key] == expected["settings"].get(key, default), key
    assert saved["panes"] == expected["panes"]
    assert abs(saved["ratio"] - expected["ratio"]) < .001
    print("GPUI launch, exit and restoration OK:", len(saved["tabs"]), "tabs,", len(saved["recent"]), "recent")


if __name__ == "__main__":
    exe = Path(sys.argv[1] if len(sys.argv) > 1 else "target/release/GlassNote.exe").resolve()
    with tempfile.TemporaryDirectory(prefix="GlassNote-") as tmp:
        root = Path(tmp)
        profile = root / "GlassNote"
        profile.mkdir()
        tabs = []
        for lang, name in [("Markdown", "文档.md"), ("Rust", "demo.rs")]:
            path = root / name
            path.write_text("GlassNote 1.0\nhttps://example.com/\n", encoding="utf8")
            tabs.append(dict(path=str(path), lang=lang, pos=2, enc="UTF-8"))
        files = [t["path"] for t in tabs]
        state = dict(tabs=tabs, recent=files, panes=files, ratio=.57,
                     settings=dict(restore=True, autoUpdate=False, onlinePreview=False, glass=False))
        (profile / "session.json").write_text(json.dumps(state), encoding="utf8")
        for i in range(2):
            cycle(exe, root, state)
            if i == 0:
                state["settings"].update(flatMaximized=False, codeSize=15, uiSize=11, lineHeight=1.8)
                (profile / "session.json").write_text(json.dumps(state), encoding="utf8")
