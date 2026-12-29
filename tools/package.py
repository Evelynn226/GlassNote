from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import shutil

dest=Path("dist")
dest.mkdir(exist_ok=True)
exe=Path("target/release/GlassNote.exe")
shutil.copy2(exe,dest/exe.name)
docs=["README.md","README.en.md","GUIDE.md","THIRD-PARTY-NOTICES.txt"]
previews=["assets/native-menu.webp","assets/native-settings.webp","assets/link-preview.webp","assets/note.png","assets/glassnote.webp","assets/menu.webp","assets/appearance.webp"]
(dest/"assets").mkdir(exist_ok=True)
for name in [*docs,*previews]:
    shutil.copy2(name,dest/name)

def pack(label,items):
    path=dest/f"GlassNote-1.0.0-{label}.zip"
    with ZipFile(path,"w",compression=ZIP_DEFLATED,compresslevel=9) as z:
        for source,member in items:z.write(source,member)
    with ZipFile(path) as z:
        assert z.testzip() is None
        for source,member in items:
            assert z.read(str(member).replace("\\","/"))==source.read_bytes()
    print(path,len(items),path.stat().st_size,"bytes verified")

pack("windows-x64",[(dest/f,f) for f in ["GlassNote.exe",*docs,*previews]])
pack("GitHub-docs",[(dest/f,f) for f in [*docs,*previews]])
files=[Path(f) for f in ["Cargo.toml","Cargo.lock","build.rs",*docs,".gitignore"]]
files.extend(f for folder in ["src","tools","vendor","assets","installer"] for f in Path(folder).rglob("*") if f.is_file() and "__pycache__" not in f.parts)
pack("source",[(f,f) for f in files])
art=sorted(Path("assets/formats").glob("*"))
for f in ["formats-preview.png","compact-preview.png","tabs-preview.png"]:
    shutil.copy2(Path("assets")/f,dest/f)
pack("icons",[(f,Path(f.suffix[1:].upper())/f.name) for f in art]+[(f,Path("Tabs")/f.name) for f in sorted(Path("assets/tabs").glob("*.png"))]+[(dest/f,f) for f in ["formats-preview.png","compact-preview.png","tabs-preview.png"]])
