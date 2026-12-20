"""Draw GlassNote format artwork and generate mobile-size assets for the tab strip."""
from pathlib import Path
from io import BytesIO
import base64, json, struct, sys
from PIL import Image, ImageDraw, ImageFont
import resvg_py
sys.path.insert(0, ".work/lib")
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen

out=Path("assets/formats")
out.mkdir(exist_ok=True)
sizes=[16,20,24,28,32,40,48,56,60,64,72,80,96,128,256]
# The order is also the stable resource ID order. Add new entries at the end.
formats=[
    ("txt","mint","lines"),("md","blue","md"),("log","slate","list"),("csv","leaf","table"),("tsv","cyan","table"),("rtf","violet","type"),
    ("json","amber","braces"),("xml","coral","code"),("yaml","red","list"),("toml","plum","tune"),("ini","slate","tune"),("cfg","blue","tune"),
    ("html","coral","code"),("css","blue","hash"),("js","amber","braces"),("ts","azure","braces"),("vue","mint","code"),("sql","violet","data"),
    ("rs","rust","code"),("py","azure","terminal"),("go","cyan","code"),("java","red","cup"),("kt","plum","code"),("swift","coral","code"),
    ("c","blue","braces"),("cpp","azure","code"),("h","slate","hash"),("cs","violet","hash"),("php","iris","code"),("rb","red","gem"),
    ("sh","leaf","terminal"),("ps1","blue","terminal"),("bat","slate","terminal"),("lua","iris","moon"),("env","mint","tune"),("svg","amber","pen"),
]
colors={
    "mint":("34d7b1","079b8b","006353"),"leaf":("80dc83","24a858","12633e"),
    "blue":("5fcfff","2787ec","1749af"),"azure":("78b2ff","3974e1","244ab4"),
    "cyan":("4ae0f1","0ca7ca","006580"),"amber":("ffd055","f29112","a84b00"),
    "coral":("ffab67","fa633a","bb311b"),"rust":("ffad82","da6139","923b22"),
    "plum":("ef99fa","b359de","7537ab"),"violet":("ae91ff","8559ec","5437b1"),
    "red":("ff949d","ec4961","b51d44"),"iris":("91a6ff","6368e1","38389a"),
    "slate":("a7c4d8","6389a6","354f70")
}
# Symbols are drawn on an 80 x 64 grid.
symbols={
    "lines":"M7 9H73M7 32H65M7 55H42",
    "list":"M6 9h1M6 32h1M6 55h1M26 9H74M26 32H66M26 55H52",
    "type":"M9 18V6h62v12M40 6v51M26 57h28",
    "table":"M6 6h68v52H6zM6 24h68M6 41h68M30 6v52",
    "md":"M3 53V11l18 24 18-24v42M63 11v42m-13-13 13 13 13-13",
    "braces":"M29 4Q16 4 16 15v6q0 10-12 11 12 1 12 11v6q0 11 13 11M51 4q13 0 13 11v6q0 10 12 11-12 1-12 11v6q0 11-13 11",
    "code":"M20 14 3 32l17 18M60 14l17 18-17 18M47 5 33 59",
    "hash":"M29 5 20 59M59 5 50 59M11 21h61M8 43h61",
    "tune":"M5 15h10m22 0h38M5 49h38m22 0h10M37 15a11 11 0 1 1-22 0 11 11 0 1 1 22 0M65 49a11 11 0 1 1-22 0 11 11 0 1 1 22 0",
    "terminal":"M7 10l24 22L7 54M41 54h32",
    "data":"M9 14a31 10 0 1 1 62 0 31 10 0 1 1-62 0M9 14v36a31 10 0 0 0 62 0V14M9 32a31 10 0 0 0 62 0",
    "cup":"M9 23h50v13q0 20-24 20T9 36zM59 25h6q17 10-8 20M26 12l3-9m14 9 3-9",
    "gem":"M4 23 19 5h42l15 18-36 36zM4 23h72M40 5 26 23l14 36 14-36z",
    "moon":"M54 53A28 28 0 1 1 33 6A28 28 0 0 0 54 53ZM61 7v18m-9-9h18",
    "pen":"M9 55 17 17 54 5l21 21-12 34zM9 55l21-21M38 19a9 9 0 1 1 0 18 9 9 0 1 1 0-18"
}
font=TTFont("C:/Windows/Fonts/segoeuib.ttf")
glyphs=font.getGlyphSet()
def letters(ext):
    paths=[]
    width=0
    for ch in ext.upper():
        key=font.getBestCmap()[ord(ch)]
        pen=SVGPathPen(glyphs)
        glyphs[key].draw(pen)
        paths.append(f'<path transform="translate({width} 0)" d="{pen.getCommands()}"/>')
        width+=glyphs[key].width+42
    width-=42
    scale=min(40/font["OS/2"].sCapHeight,150/width)
    return f'<g fill="white" transform="translate({135-width*scale/2:.3f} {189+font["OS/2"].sCapHeight*scale/2:.3f}) scale({scale} {-scale})">{"".join(paths)}</g>'

def art(ext,palette,kind,compact=False):
    a,b,c=colors[palette]
    if compact:
        return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
        <defs><linearGradient id="a" x2=".35" y2="1"><stop stop-color="#{b}"/><stop offset="1" stop-color="#{c}"/></linearGradient></defs>
        <path d="M14 2H38L57 21V53Q57 62 48 62H14Q6 62 6 54V10Q6 2 14 2Z" fill="url(#a)" stroke="#{a}" stroke-width="2"/>
        <path d="M38 2v12q0 7 7 7h12" fill="#fff" opacity=".88"/>
        <path d="{symbols[kind]}" transform="translate(12 23) scale(.49)" fill="none" stroke="#fff" stroke-linecap="round" stroke-linejoin="round" stroke-width="11"/>
        </svg>'''
    body='M60 10H143Q152 10 159 17L211 69Q218 76 218 85V216Q218 240 194 240H60Q36 240 36 216V34Q36 10 60 10Z'
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 256 256">
<defs>
 <linearGradient id="rim" x2=".65" y2="1"><stop stop-color="#{a}"/><stop offset=".55" stop-color="#{b}"/><stop offset="1" stop-color="#{c}"/></linearGradient>
 <linearGradient id="page" x2=".23" y2="1"><stop stop-color="white"/><stop offset=".52" stop-color="#f9fdff"/><stop offset="1" stop-color="#{a}" stop-opacity=".52"/></linearGradient>
 <linearGradient id="flag" x2=".19" y2="1"><stop stop-color="#{a}"/><stop offset=".32" stop-color="#{b}"/><stop offset="1" stop-color="#{c}"/></linearGradient>
 <linearGradient id="fold" x2="1" y2="0"><stop stop-color="#{b}"/><stop offset="1" stop-color="#{a}"/></linearGradient>
</defs>
<path d="{body}" transform="translate(0 7)" fill="#132e4c" opacity=".14"/>
<path d="{body}" transform="translate(0 4)" fill="url(#rim)" stroke="#{c}" stroke-width="3"/>
<path d="{body}" fill="#fff" stroke="#{b}" stroke-width="3"/>
<path d="{body}" fill="url(#page)"/>
<path d="M39 218V32Q39 13 61 13h80" fill="none" stroke="white" stroke-width="4" stroke-linecap="round"/>
<path d="M145 12l72 69h-51q-21 0-21-20z" fill="#{c}" opacity=".16"/>
<path d="M148 11q5 0 11 6l52 52q5 5 6 9h-48q-21 0-21-21z" fill="url(#fold)"/>
<path d="M152 18l58 56" fill="none" stroke="white" opacity=".45" stroke-width="3"/>
<path d="{symbols[kind]}" transform="translate(71 62)" fill="none" stroke="url(#rim)" stroke-linecap="round" stroke-linejoin="round" stroke-width="10"/>
<rect x="34" y="157" width="189" height="75" rx="21" fill="#{c}" opacity=".17"/>
<rect x="39" y="154" width="191" height="75" rx="21" fill="#{c}"/>
<rect x="39" y="151" width="191" height="74" rx="21" fill="url(#flag)" stroke="#fff" stroke-opacity=".72" stroke-width="2.7"/>
<path d="M46 171q3-14 18-14h141" stroke="white" stroke-width="2.6" opacity=".45" fill="none" stroke-linecap="round"/>
{letters(ext)}
</svg>'''

def render(svg,size):
    data=resvg_py.svg_to_bytes(svg_string=svg,width=size*3,height=size*3)
    im=Image.open(BytesIO(data)).convert("RGBA").resize((size,size),Image.Resampling.LANCZOS)
    im.putalpha(im.getchannel("A").point(lambda a: 0 if a<5 else a))
    return im
def png(im):
    data=BytesIO()
    im.save(data,format='PNG')
    return data.getvalue()
def save_ico(path,images):
    offset=6+16*len(sizes)
    payload=bytearray()
    with path.open('wb') as f:
        f.write(struct.pack('<HHH',0,1,len(sizes)))
        for s in sizes:
            data=png(images[s])
            f.write(struct.pack('<BBBBHHII',s%256,s%256,0,0,1,32,len(data),offset+len(payload)))
            payload.extend(data)
        f.write(payload)
    with Image.open(path) as im:
        assert sorted(im.ico.sizes())==[(s,s) for s in sizes]
        for s in sizes:
            decoded=im.ico.getimage((s,s))
            assert decoded.getpixel((0,0))[3]==0 and decoded.tobytes()==images[s].tobytes()

sheet=Image.new('RGB',(1200,1290),'#191b1c')
draw=ImageDraw.Draw(sheet)
label=ImageFont.truetype("C:/Windows/Fonts/seguisb.ttf",18)
draw.text((45,25),"GlassNote    /    File icons",fill="#ebf7f3",font=ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf",31))
draw.text((1150,42),"36 FORMATS     ·     16 — 256 PX",anchor="rm",fill="#94cbbb",font=label)
small=Image.new("RGB",(6*128,6*58),"#212426")
mapping={}
for i,(ext,color,kind) in enumerate(formats):
    svg=art(ext,color,kind)
    tiny=art(ext,color,kind,True)
    (out/(ext+".svg")).write_text(svg,encoding="utf8")
    render(svg,512).save(out/(ext+".png"))
    imgs={s:render(tiny if s<=32 else svg,s) for s in sizes}
    save_ico(out/(ext+".ico"),imgs)
    x,y=i%6*194+115,i//6*196+90
    icon=render(svg,144)
    sheet.paste(icon,(x-72,y),icon)
    draw.text((x,y+160),"."+ext,anchor="mm",fill="#e1e6e4",font=label)
    for s,pos in [(16,9),(24,40),(32,81)]:
        small.paste(imgs[s],(i%6*128+pos,i//6*58+29-s//2),imgs[s])
    mapping[ext]=[base64.b64encode(png(imgs[s])).decode() for s in (32,80)]
sheet.save("assets/formats-preview.png")
small.save("assets/compact-preview.png")
Path('ui/documents.json').write_text(json.dumps(mapping,separators=(',',':')),encoding="utf8")
Path("assets/formats.txt").write_text(''.join(f'{ext}\n' for ext,_,_ in formats),encoding="ascii")
print(len(formats),"formats verified,",len(sizes)*len(formats),"frames")
