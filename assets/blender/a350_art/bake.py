"""Paint the five fictional airline liveries onto the A350 mesh UV islands."""
from pathlib import Path
from math import cos, pi
import numpy as np
from scipy.ndimage import distance_transform_edt
from PIL import Image, ImageDraw, ImageFont, ImageOps
from layout import BODY_SCALE, BODY_TOP, FIN_SCALE, FIN_X, FIN_Y, SIZE, COWL_X, COWL_Y

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[1]
# Enamel, principal colour, trim, lettering face and fleet registration.
SCHEMES = {
    "Borealis": ("#f3f7f7", "#183e49", "#75cdb7", "LiberationSans-Regular.ttf", "QX-BRL"),
    "Caldera": ("#fff7eb", "#943d2d", "#df9458", "LiberationSerif-Bold.ttf", "QX-CLD"),
    "Pelagic": ("#f3f7fa", "#16426a", "#40acbc", "LiberationSans-Italic.ttf", "QX-PLG"),
    "Sunbird": ("#fffaf2", "#601d42", "#eeaf41", "LiberationSans-BoldItalic.ttf", "QX-SNB"),
    "Glacier": ("#f6f9fb", "#344e68", "#97c2db", "LiberationSans-Bold.ttf", "QX-GLC"),
}
# Fin art, in station and height metres. Each silhouette is placed inside the
# swept fin, independent of the tailplane UVs that overlap it in a side view.
MARKS = {
    "Borealis": [[(56,9),(58,9.1),(61.6,13.7),(64.8,16.4),(62.8,15.5),(59,11.4)]],
    "Caldera": [[(56.6,9.7),(61.3,14.1),(64.1,12.1),(61.4,13.0)],[(58.2,9.2),(61.9,12.1),(63.7,11.1),(62,11.4)]],
    "Pelagic": [[(56,9.4),(59.4,11.8),(62,12.2),(64,14.5),(63,12.2),(60.8,11.2),(58,10.4)]],
    "Sunbird": [[(56.5,9.5),(60.8,12.3),(63.3,15.5),(63,13.2),(64.7,14.1),(62.9,12.3),(64.3,12.6),(61.9,11.4)]],
    "Glacier": [[(56.7,9.7),(61.6,14.5),(64.3,11.9),(61.7,13.1)],[(59,9.6),(62,12.4),(63.8,10.8),(62,11.5)]],
}

def row(start, end):
    count = int((end-start)/0.63)+1
    return [start + (end-start-(count-1)*0.63)/2 + i*0.63 for i in range(count)]

def bake(name, scheme, wings):
    enamel, dark, trim, face, registration = scheme
    atlas = Image.new("RGB", (SIZE, SIZE), enamel)
    pen = ImageDraw.Draw(atlas)
    for right, top in enumerate(BODY_TOP):
        def point(d,h):
            return (round(60+(67-d if right else d)*BODY_SCALE), round(top+(9-h)*BODY_SCALE))
        def boundary(d):
            t = max(0,min(1,(d-44)/18))
            rise = (1-cos(pi*t))/2
            if name == "Caldera": return 2.6+6.2*rise
            if name == "Pelagic": return 4.6+0.55*cos(d/7)+2.4*rise
            if name == "Sunbird": return 2.2+6.9*rise
            if name == "Glacier": return 3.4+max(0,min(5.8,(d-49)*0.53))
            return 3.1+5.7*rise
        stations = [i/4 for i in range(-4,276)]
        for offset, color in [(0.17,trim),(0,dark)]:
            edge = [point(d,boundary(d)+offset) for d in stations]
            pen.polygon(edge+[point(stations[-1],-1),point(stations[0],-1)],fill=color)
        for d in (6.82,18.86,37.93,52.55):
            corners = [point(d-0.57,6.76),point(d+0.57,4.74)]
            xs,ys=zip(*corners)
            pen.rounded_rectangle((min(xs),min(ys),max(xs),max(ys)),9,outline="#92989b",width=2)
        for d in sum([row(a,b) for a,b in [(7.95,17.95),(19.85,37.05),(38.8,51.75),(53.45,54.2)]],[])+[6.82,18.86,37.93,52.55]:
            x,y=point(d,5.95)
            pen.rounded_rectangle((x-9,y-13,x+9,y+13),8,fill="#34404c",outline="#a9b4b9",width=2)
        word = name.upper() if name in ("Borealis","Glacier") else name
        pen.text(point(13,7.05),word,font=ImageFont.truetype(face,90),fill=dark,anchor="mm")
        pen.text(point(48.5,6.7),registration,font=ImageFont.truetype("LiberationSans-Regular.ttf",26),fill=dark,anchor="mm")
        for d in (1.4,10.4,21,42.8):
            pen.line([point(d,2.4),point(d,8.55)],fill="#c6c7c5",width=1)
    pen.rectangle((0,1370,1050,2047),fill=dark)
    def fin_point(d,h):
        return (round(FIN_X+(d-50)*FIN_SCALE),round(FIN_Y+(18-h)*FIN_SCALE))
    # Retain the generated artwork as a duotone texture within the tail mark.
    art = Image.open(HERE/(name.lower()+".jpg")).convert("L").resize((820,550))
    motif = ImageOps.colorize(art, trim, enamel)
    mask = Image.new("L",atlas.size)
    for mark in MARKS[name]:
        ImageDraw.Draw(mask).polygon([fin_point(*p) for p in mark],fill=255)
    box=(FIN_X,FIN_Y,FIN_X+820,FIN_Y+550)
    atlas.paste(motif,box,mask.crop(box))
    pen.rectangle((1051,1370,4095,2047),fill=dark)
    pen.rectangle((COWL_X+92,1370,COWL_X+103,2047),fill=trim)
    atlas.paste(wings,(0,2048))
    atlas.save(ASSETS/("a350_"+name.lower()+".jpg"),quality=95,subsampling=0)

def wing_charts():
    stock = Image.open(ASSETS / "a350_paint.jpg")
    width = stock.width // 6  # top, bottom, the sides, the body's sides (a350_paint.py VIEWS)
    wings = Image.new("RGB", (4096, 2048))
    guides = HERE.parent / "a350_paint"
    for i, view in enumerate(("top", "bottom")):
        tile = stock.crop((i * width, 0, (i + 1) * width, stock.height))
        with np.load(guides / (view + "_geo.npz")) as geo:
            pieces = geo["pieces"]
            ids = [k for k, label in enumerate(pieces) if any(part in label for part in
                   ("wing", "aileron", "flap", "droop", "slat", "spoiler", "stabiliser", "elevator"))]
            valid = np.isin(geo["piece"], ids)
        # Extend adjacent wing paint across areas formerly hidden by engines
        # and fuselage. Otherwise their silhouettes get printed on the wing.
        if view == "bottom":
            # Remove the stock fleet registration from the port wing.
            scale = stock.height / 68.4
            x = int(width / 2 + 17 * scale)
            y = int((33.5 + 0.8) * scale)
            valid[y-40:y+40, x-245:x+245] = False
        nearest = distance_transform_edt(~valid, return_distances=False, return_indices=True)
        clean = Image.fromarray(np.asarray(tile)[tuple(nearest)])
        wings.paste(clean.resize((2048, 2048), Image.Resampling.LANCZOS), (i * 2048, 0))
    return wings


wings = wing_charts()
for name, scheme in SCHEMES.items():
    bake(name, scheme, wings)
