"""Collect available dependency licenses for the Windows build and bundled UI."""
import json, subprocess
from pathlib import Path

out = ["GlassNote 0.4.0 | Third-party notices",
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
    if not found and name.startswith('webview2-com'):
        licenses.setdefault(Path("assets/webview2-rs-LICENSE.txt").read_text(encoding="utf8"),[]).append(label)
    elif not found: print("manifest only",label)

out.append("\nWeb editor and user interface")
for path,p in json.loads(Path('package-lock.json').read_text())['packages'].items():
    if not path or not Path(path).is_dir() or p.get("dev"):continue
    name=path.split("node_modules/")[-1]
    if name.startswith(("@esbuild/","esbuild","playwright")):continue
    collect(Path(path),name,p["version"],p.get("license",""))
out.append("\nRust dependencies (including build dependencies)")
meta=json.loads(subprocess.check_output(["cargo","metadata","--locked","--offline","--filter-platform","x86_64-pc-windows-msvc","--format-version","1"]))
for p in meta["packages"]:
    if p["name"] not in ["GlassNote","rf-glass"]:
        collect(Path(p["manifest_path"]).parent,p["name"],p["version"],p["license"])
for text,packages in licenses.items():
    out.extend(["\n"+"="*65, *packages, "",text])
Path("THIRD-PARTY-NOTICES.txt").write_text("\n".join(out), encoding="utf-8")

