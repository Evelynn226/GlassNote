from pathlib import Path
from PIL import Image
from io import BytesIO
import resvg_py, struct
src=Path('assets/note.svg').read_text()
sizes=[16,20,24,28,32,40,48,56,60,64,72,80,96,128,256]
def render(size):
    svg=src if size>32 else src.replace('stroke-width="7"','stroke-width="10"').replace('M46 76h11','').replace('stroke-width="4"','stroke-width="6"')
    return resvg_py.svg_to_bytes(svg_string=svg,width=size,height=size)
Path('assets/note.png').write_bytes(render(512))
offset=6+16*len(sizes)
payload=bytearray()
with open('assets/app.ico','wb') as out:
    out.write(struct.pack('<HHH',0,1,len(sizes)))
    for s in sizes:
        data=render(s)
        out.write(struct.pack('<BBBBHHII',s%256,s%256,0,0,1,32,len(data),offset+len(payload)))
        payload.extend(data)
    out.write(payload)
ico=Image.open('assets/app.ico')
assert sorted(ico.ico.sizes())==[(s,s) for s in sizes]
