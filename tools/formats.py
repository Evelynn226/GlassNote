"""Draw GlassNote format artwork and generate mobile-size assets for the tab strip."""
from pathlib import Path
from io import BytesIO
import struct, sys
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

# These glyphs are only for the editor. Explorer continues to use the
# original 15-frame .ico resources in assets/formats.
def tab_icon(ext, color, mark):
    a,b,c=colors[color]
    paths={
        "js":"M33 9v34q0 21-23 9M71 13q-25-12-25 5c0 13 26 9 26 26q0 17-27 8",
        "ts":"M4 11h29M18 12v42M71 13q-25-12-25 5c0 13 26 9 26 26q0 17-27 8",
        "vue":"M5 10l35 47 35-47H59L40 37 21 10Z",
        "c":"M61 14a26 26 0 1 0 0 36",
        "cpp":"M33 13a21 21 0 1 0 0 38M45 33h31M60 19v28",
        "rs":"M21 55V9h23q24 0 14 20-4 6-14 6H21M42 35l21 20",
        "go":"M36 21q-25-18-30 8-2 23 29 18V33H24M73 33a13 17 0 1 1-26 0 13 17 0 0 1 26 0",
        "py":"M12 40Q3 40 6 23h40M26 16V8h30v22q0 7-9 7H25v19h28v-7M60 43Q78 46 74 26",
        "kt":"M19 9v46M62 9 21 36M37 27l25 28",
        "swift":"M9 22l30 17L24 13q28 29 35 24L54 7q21 22 13 40l5 9-13-4q-27 10-50-9",
        "php":"M23 54 33 10h17q28 0 10 21-4 6-29 5",
        "xml":"M23 11 4 32l19 21M57 11l19 21-19 21",
        "yaml":"M13 7 40 34 67 7M40 34v23",
        "tsv":"M8 7h64v50H8zM30 8v48M51 8v48",
        "ini":"M24 7H12v50h12M56 7h12v50H56M40 23v23M40 8v1",
        "env":"M14 29h52v28H14zM25 29V19a15 15 0 1 1 30 0v10M40 40v5",
        "bat":"M5 12h70v42H5zM19 24l9 9-9 9M40 42h17",
    }
    paths.update({
        "cs":"M31 14A21 21 0 1 0 31 50M52 10l-6 44M70 10l-6 44M39 24h37M37 40h37",
        "h":"M18 10v44M62 10v44M19 32h42",
        "cfg":"M8 14h32m21 0h11M8 49h11m21 0h32M60 14a10 10 0 1 1-20 0 10 10 0 1 1 20 0M40 49a10 10 0 1 1-20 0 10 10 0 1 1 20 0",
        "jsonl":"M6 7h28M6 24h48M6 41h28M6 57h48M69 7v49",
        "jsonc":"M5 13h70v31H33L14 57V44H5ZM20 28h1m17 0h1m17 0h1",
        "rss":"M9 7Q61 7 69 56M9 29Q39 29 45 56M14 52a3 3 0 1 0 1 0",
        "svelte":"M15 43Q0 32 21 18L45 5Q63 -1 69 15M65 21Q80 32 59 46L35 59Q17 65 11 49M26 40l28-16",
        "mdx":"M5 52V12l16 22 16-22v40M49 18l26 30M49 48l26-30",
        "markdown":"M5 53V11l18 24 18-24v42M55 18h20M55 33h15M55 48h20",
        "ino":"M40 32C0 -23 -12 88 40 32C92 -24 80 87 40 32M14 32h9M55 32h11M61 26v12",
        "kts":"M9 9v46M42 9L9 36M24 25l18 30M51 20l21 13-21 13",
        "pyw":"M5 7h70v50H5zM5 22h70M32 32v16M32 32h11q10 0 6 8H32",
        "sh":"M6 10l24 22L6 54M40 54h32",
        "ps1":"M18 8h56L62 56H5ZM29 21l12 10-16 12M45 44h8",
        "cmd":"M9 7l24 25L9 57M45 7l24 25-24 25",
        "lock":"M17 26h46v31H17zM26 26V15a14 14 0 0 1 28 0v11M40 38v7",
        "gitignore":"M14 8l51 48M65 8 14 56M7 32h10M63 32h10",
        "srt":"M6 9h68v46H6zM18 30h11m13 0h20M18 43h23m13 0h8",
        "lrc":"M30 48V15L68 6v33M29 48a10 7 0 1 1-1-1M68 39a10 7 0 1 1-1-1",
    })
    if mark.startswith("@"):
        # Short bold monograms fit at 17-19 logical pixels, including long suffixes.
        text=mark[1:]
        glyph=[]
        width=0
        for ch in text:
            key=font.getBestCmap()[ord(ch)]
            pen=SVGPathPen(glyphs)
            glyphs[key].draw(pen)
            glyph.append(f'<path transform="translate({width} 0)" d="{pen.getCommands()}"/>')
            width+=glyphs[key].width+45
        sy=25/font["OS/2"].sCapHeight
        sx=min(sy,44/(width-45))
        symbol=f'<g fill="white" transform="translate({32-(width-45)*sx/2} 53) scale({sx} {-sy})">{"".join(glyph)}</g>'
    else:
        path=paths.get(ext,symbols[mark])
        symbol=f'<path d="{path}" transform="translate(12 23) scale(.50)" fill="none" stroke="white" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>'
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
    <defs><linearGradient id="t" x1="0" y1="0" x2=".32" y2="1"><stop stop-color="#{b}"/><stop offset="1" stop-color="#{c}"/></linearGradient></defs>
    <path d="M14 2H37L57 22V54Q57 62 49 62H14Q7 62 7 55V9Q7 2 14 2Z" fill="url(#t)" stroke="#{a}" stroke-width="2"/>
    <path d="M37 2v13q0 7 7 7h13" fill="white" opacity=".86"/>
    {symbol}
    </svg>"""

tabs=Path("assets/tabs")
tabs.mkdir(exist_ok=True)
# Tab-only artwork. Keep Windows association IDs and Explorer artwork stable.
variants=[
    ("text","cyan","@T"),("markdown","azure","md"),("mdx","plum","md"),
    ("jsonl","coral","list"),("jsonc","amber","braces"),("xaml","iris","@X"),("rss","coral","lines"),
    ("yml","rust","@Y"),("conf","slate","@CF"),("properties","leaf","@P"),
    ("htm","rust","@H"),("svelte","coral","code"),("jsx","cyan","@JX"),
    ("mjs","amber","@MJ"),("cjs","rust","@CJ"),("tsx","blue","@TX"),
    ("mts","cyan","@MT"),("cts","iris","@CT"),("pyw","blue","terminal"),
    ("kts","violet","code"),("cc","blue","@CC"),("cxx","cyan","@CX"),
    ("ino","mint","code"),("hpp","azure","@H+"),("bash","mint","@B"),
    ("zsh","violet","@Z"),("psm1","iris","@PM"),("psd1","cyan","@PD"),("cmd","slate","terminal"),
    ("config","violet","@CG"),("gitignore","rust","code"),("lock","slate","tune"),
    ("json5","amber","@J5"),("scss","plum","@SC"),("less","blue","@LS"),
    ("srt","cyan","lines"),("lrc","plum","lines"),("ass","violet","@AS"),
    ("reg","blue","@RG"),("vbs","azure","@VB"),("nfo","slate","@i"),
    ("bak","slate","@BK"),("diff","leaf","@±"),("patch","mint","@+"),
    ("dart","cyan","@D"),("r","azure","@R"),("gradle","mint","@G"),
    ("tex","leaf","@Te"),("rst","azure","@Re"),("out","slate","@O"),
]
seen=set()
for ext,color,mark in formats+variants:
    im=render(tab_icon(ext,color,mark),40)
    assert im.tobytes() not in seen,ext
    seen.add(im.tobytes())
    im.save(tabs/(ext+".png"))
files=sorted(Path("assets/tabs").glob("*.png"))
im=Image.new('RGB',(1100,838),'#202327')
d=ImageDraw.Draw(im)
font=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf",16)
title=ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf",26)
d.text((29,18),'GlassNote   /   Tab icons',fill='#e3efed',font=title)
d.text((1073,39),f"{len(files)} EXTENSIONS",fill='#86d3c4',font=font,anchor='rm')
for i,f in enumerate(files):
 x=54+i%10*110
 y=75+i//10*84
 ic=Image.open(f).convert('RGBA')
 im.paste(ic,(x-20,y),ic)
 d.text((x,y+52),'.'+f.stem,fill='#c8d0d6',font=font,anchor='mm')
im.save('assets/tabs-preview.png')

if "--tabs-only" in sys.argv:
    print(len(seen),"tab icons")
    sys.exit(0)

sheet=Image.new('RGB',(1200,1290),'#191b1c')
draw=ImageDraw.Draw(sheet)
label=ImageFont.truetype("C:/Windows/Fonts/seguisb.ttf",18)
draw.text((45,25),"GlassNote    /    File icons",fill="#ebf7f3",font=ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf",31))
draw.text((1150,42),"36 FORMATS     ·     16 — 256 PX",anchor="rm",fill="#94cbbb",font=label)
small=Image.new("RGB",(6*128,6*58),"#212426")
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
sheet.save("assets/formats-preview.png")
small.save("assets/compact-preview.png")
Path("assets/formats.txt").write_text(''.join(f'{ext}\n' for ext,_,_ in formats),encoding="ascii")
print(len(formats),"formats verified,",len(sizes)*len(formats),"frames")
