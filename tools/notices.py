"""Collect available dependency licenses for the Windows build and bundled UI."""
import json, subprocess
from pathlib import Path

out = ["GlassNote 1.0.0 | Third-party notices",
       "rf-glass, RustyFiles, by Özer Güzel\nhttps://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass",
       Path("assets/rf-glass-LICENSE.txt").read_text(encoding="utf-8")]
licenses = {}
def collect(root,name,version,license):
    label=f"{name} {version} ({license})"
    out.append(label)
    found=False
    for f in sorted(root.iterdir()):
        if f.name.lower().startswith(("licen","copying","unlicense","notice")) and f.is_file():
            text=f.read_text(encoding="utf-8",errors="replace").strip()
            licenses.setdefault(text,[]).append(label)
            found=True
    if not found and (root.parent.parent / "LICENSE-APACHE").is_file() and license == "Apache-2.0":
        licenses.setdefault((root.parent.parent / "LICENSE-APACHE").read_text(encoding="utf8").strip(),[]).append(label)
    elif not found:
        print("manifest only",label)

out.append("Native UI: rf-gpui, derived from Zed GPUI, Apache-2.0\nhttps://github.com/gelenmedya/rf-gpui/tree/49ca46f4a5729db2d66ed6e9b6d2d399288f1084")
out.append(Path("vendor/gpui_platform_windows/GLASSNOTE.md").read_text(encoding="utf8"))
out.append(Path("vendor/gpui_renderer_d3d11/GLASSNOTE.md").read_text(encoding="utf8"))
out.append("Lucide icons from gpui-kit-assets (see LICENSE-LUCIDE below)\nhttps://lucide.dev/")
out.append("\nRust dependencies (including build dependencies)")
meta=json.loads(subprocess.check_output(["cargo","metadata","--locked","--offline","--filter-platform","x86_64-pc-windows-msvc","--format-version","1"]))
for p in meta["packages"]:
    if p["name"] not in ["GlassNote","rf-glass"]:
        collect(Path(p["manifest_path"]).parent,p["name"],p["version"],p["license"])
for text,packages in licenses.items():
    out.extend(["\n"+"="*65, *packages, "",text])
Path("THIRD-PARTY-NOTICES.txt").write_text("\n".join(out), encoding="utf-8")

