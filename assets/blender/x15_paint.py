"""Paint the X-15 (ship 1, 56-6670) and bake assets/x15_paint.jpg, the four
body-frame projections that `Paint` in src/aircraft/x15/mod.rs hands to the
shader (plane.wgsl `hornet_paint`):

    python3 assets/blender/x15_paint.py

(Pillow, NumPy and the DejaVu fonts.) The pictures are, side by side and nose
up: from above, from below, from the left, from the right. Each covers 16 m
fore and aft from half a metre ahead of the nose and 8 m across (from above
and below) or up (from the sides) about the reference line, at PPM pixels to
the metre.

Everything is placed on the model itself: this script imports x15.py (with
stand-ins for Blender's modules) and lays its panel lines and fastener rows
on the skin as 3D lines, which it then projects into whichever views see that
part of the skin, so the four pictures agree with each other and with the
airframe. The shader takes the darker lines as lying a little below the skin
and the lighter fastener heads as standing a little proud (`Paint::relief`).

The scheme is ship 1 as it flew in the early and middle 1960s and as the
National Air and Space Museum shows it (its photographs, NASM A19690360000;
D. R. Jenkins, NASA SP-2000-4518 and SP-2007-562): the heat-darkened black
finish over the Inconel X skin, "U.S. AIR FORCE" in white on the side fairings
ahead of the wing, the yellow "NASA" band with "66670" under it on the upper
fin, the national insignia on the aft fuselage and the wings with "USAF" on
the other wing, the yellow arrows on the nose, the serial block, the yellow
RESCUE panels, the ejection seat triangles, the "BEWARE OF BLAST" placards by
the reaction control ports and the jettison stencils at the tail. The bare
nose cone is a material of its own (x15.py `NOSECONE_FT`), not paint.

Estimates: the colours; the size and placement of every marking, read off
photographs; the layout of the access panels and fastener rows (Jenkins: the
side fairings' panels about every 20 in, dense rows of flush fasteners, the
wing's leading edge expansion slots with their shields, corrugated skins on
the verticals), which follows the airframe's structure as modelled, not a
drawing. The museum aircraft carries late fittings (wing-tip pods, a tail
box) that this one, as flown before late 1964, does not.
"""
import math
import sys
import types
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent


# ---------------------------------------------------------------- x15.py's geometry, outside Blender
class Vec:
    """Enough of mathutils.Vector for x15.py's geometry."""
    __slots__ = ("x", "y", "z")

    def __init__(self, v=(0.0, 0.0, 0.0)):
        self.x, self.y, self.z = (float(c) for c in v)

    def __iter__(self):
        return iter((self.x, self.y, self.z))

    def __getitem__(self, k):
        return (self.x, self.y, self.z)[k]

    def __len__(self):
        return 3

    def __add__(self, o):
        return Vec((self.x + o.x, self.y + o.y, self.z + o.z))

    def __sub__(self, o):
        return Vec((self.x - o.x, self.y - o.y, self.z - o.z))

    def __mul__(self, k):
        return Vec((self.x * k, self.y * k, self.z * k))

    __rmul__ = __mul__

    def __truediv__(self, k):
        return Vec((self.x / k, self.y / k, self.z / k))

    def __neg__(self):
        return Vec((-self.x, -self.y, -self.z))

    def dot(self, o):
        return self.x * o.x + self.y * o.y + self.z * o.z

    def cross(self, o):
        return Vec((self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x))

    @property
    def length(self):
        return math.sqrt(self.dot(self))

    def normalized(self):
        n = self.length
        return self / n if n > 0 else Vec(self)


for name in ("bpy", "bmesh"):
    sys.modules.setdefault(name, types.ModuleType(name))
_mu = types.ModuleType("mathutils")
_mu.Vector, _mu.Matrix = Vec, None
sys.modules.setdefault("mathutils", _mu)
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True   # (no __pycache__ beside the scripts)
_argv, sys.argv = sys.argv, sys.argv[:1]
import x15 as M  # noqa: E402

sys.argv = _argv

# ---------------------------------------------------------------- the pictures
PPM = 192                      # pixels to the metre
SS = 3                         # lines and markings drawn this much larger, then reduced
SPAN, LENGTH = 8.0, 16.0
W, H = round(SPAN * PPM), round(LENGTH * PPM)
FT = M.FT
rng = np.random.default_rng(6670)

# The finish (sRGB): the heat-darkened black, a shade warmer aft where the
# engine bay ran hot; the panel lines darker, the fastener heads lighter where
# the paint has worn off them.
BLACK = np.array([38.0, 40.0, 43.0])
SEAM = 0.45                    # how much a seam darkens the paint
HEAD = (74, 75, 77)            # a fastener's head
WHITE = (214, 214, 208, 255)
YELLOW = (226, 172, 32, 255)
INK = (16, 16, 18, 255)
RED = (176, 32, 34, 255)
NAVY = (22, 26, 40, 255)


def row_of(y):
    """The picture's row (full size) for a Blender station y (m forward of the CG)."""
    return (M.CG_FT * FT - y + 0.5) * PPM


def px(view, p):
    """Where a point (Blender frame) lands in a view, at full size: (column, row)."""
    r = row_of(p.y)
    if view == "top":
        return (p.x + SPAN / 2) * PPM, r
    if view == "bottom":
        return (SPAN / 2 - p.x) * PPM, r
    return (p.z + SPAN / 2) * PPM, r       # the sides (the layer's own orientation)


def weights(n):
    """How much each view counts where the skin faces n (as hornet_paint weighs them)."""
    w = {"top": max(n.z, 0.0) ** 4, "bottom": max(-n.z, 0.0) ** 4, "left": max(-n.x, 0.0) ** 4, "right": max(n.x, 0.0) ** 4}
    s = sum(w.values()) or 1.0
    return {k: v / s for k, v in w.items()}


VIEWS = ("top", "bottom", "left", "right")
seam = {v: Image.new("L", (W * SS, H * SS), 0) for v in VIEWS}
head = {v: Image.new("L", (W * SS, H * SS), 0) for v in VIEWS}
dseam = {v: ImageDraw.Draw(seam[v]) for v in VIEWS}
dhead = {v: ImageDraw.Draw(head[v]) for v in VIEWS}


def line(pts, width=0.0045, pitch=0.030, off=0.012, rows=1, rivets=True):
    """A panel line along the skin: pts is a list of (point, outward normal).
    Drawn in every view that sees that stretch of skin, with its fasteners in
    `rows` rows (1: on the line's one side... 2: either side) every `pitch` m."""
    if len(pts) < 2:
        return
    wpx = max(1, round(width * PPM * SS))
    for (a, na), (b, nb) in zip(pts, pts[1:]):
        n = (na + nb).normalized()
        for v, w in weights(n).items():
            if w < 0.03:
                continue
            (x0, y0), (x1, y1) = px(v, a), px(v, b)
            dseam[v].line([(x0 * SS, y0 * SS), (x1 * SS, y1 * SS)], fill=255, width=wpx)
    if not rivets:
        return
    # the fasteners, evenly along it
    seg = [(a, b, na, nb, (b - a).length) for (a, na), (b, nb) in zip(pts, pts[1:])]
    total = sum(s[4] for s in seg)
    k, d0 = 0, pitch * 0.5
    r = 0.0023 * PPM * SS
    while d0 < total:
        d, i = d0, 0
        while i < len(seg) - 1 and d > seg[i][4]:
            d -= seg[i][4]
            i += 1
        a, b, na, nb, L = seg[i]
        t = d / L if L > 0 else 0.0
        p = a + (b - a) * t
        n = (na * (1 - t) + nb * t).normalized()
        side = n.cross((b - a).normalized()).normalized()
        offs = (off,) if rows == 1 else (off, -off)
        for o in offs:
            q = p + side * o
            for v, w in weights(n).items():
                if w < 0.03:
                    continue
                x, y = px(v, q)
                dhead[v].ellipse([x * SS - r, y * SS - r, x * SS + r, y * SS + r], fill=255)
        d0 += pitch
        k += 1


# ---------------------------------------------------------------- the airframe's lines
def fuse(ft, a):
    """The fuselage's skin at station ft (ft from the nose), round from the top by a: point and outward normal."""
    a %= 2 * math.pi
    p = M.fuse_point(M.Y(ft), a)
    pa = M.fuse_point(M.Y(ft), (a + 0.01) % (2 * math.pi)) - M.fuse_point(M.Y(ft), (a - 0.01) % (2 * math.pi))
    pf = M.fuse_point(M.Y(ft + 0.05), a) - M.fuse_point(M.Y(ft - 0.05), a)
    n = pf.cross(pa).normalized()
    if n.dot(Vec((p.x, 0.0, p.z - M.ZC))) < 0:
        n = -n
    return p, n


def ring(ft, a0, a1, step=math.radians(2.5)):
    """A frame line round the fuselage at station ft, from angle a0 to a1."""
    k = max(2, int(abs(a1 - a0) / step) + 1)
    return [fuse(ft, a0 + (a1 - a0) * i / (k - 1)) for i in range(k)]


def stringer(a, ft0, ft1, step=0.15):
    """A line along the fuselage at angle a."""
    k = max(2, int((ft1 - ft0) / step) + 1)
    return [fuse(ft0 + (ft1 - ft0) * i / (k - 1), a) for i in range(k)]


DEG = math.radians
SILL = M.CANOPY_OPEN + DEG(4)


def round_frame(ft, rows=2):
    """A whole frame line, round the canopy's opening where it crosses it."""
    if M.CANOPY_FT[0] - 0.1 < ft < M.CANOPY_FT[1] + 0.1:
        line(ring(ft, SILL, 2 * math.pi - SILL), rows=rows)
    else:
        line(ring(ft, 0.0, 2 * math.pi), rows=rows)


# The main frames: the nose cone's joint, the nose and cockpit sections, the
# tanks' and the engine bay's frames.
for ft in (2.9, 3.05, 4.0, 5.6, 7.2, 9.2, 11.0, 13.3, 15.5, 17.6, 21.0, 24.3, 27.6, 31.2, 34.8, 38.4, 41.8, 45.2, 48.0):
    round_frame(ft, rows=1 if ft < 4.5 else 2)
# The side fairings: removable panels about every 20 in (Jenkins), their
# joints across the fairing, and their edges along it top and bottom.
TUN = (DEG(48), DEG(132))
ft = 18.5
while ft < 47.6:
    for s in (1, -1):
        line(ring(ft, s * TUN[0], s * TUN[1]), rows=1, pitch=0.034)
    ft += 20 / 12
for a in (TUN[0], TUN[1], -TUN[0], -TUN[1]):
    line(stringer(a, 16.0, 48.2), rows=1, pitch=0.034)
# The fairings' crown: a line along each (their outer sheets over corrugations).
for a in (DEG(90), DEG(-90)):
    line(stringer(a, 18.6, 48.0), rows=2, pitch=0.045, width=0.003)
# The nose's split lines along each side at the waterline, and the keel.
for a in (DEG(90), DEG(-90)):
    line(stringer(a, 3.0, 13.3), rows=2)
line(stringer(math.pi, 9.2, 47.5), rows=2)
# Access doors (outlines in station and angle: estimates). The rescue
# panels under the cockpit, the equipment bays' doors in the nose's sides
# below the waterline, and a door each side behind the cockpit.
DOORS = [(11.5, 13.9, DEG(52), DEG(80)), (4.3, 7.0, DEG(100), DEG(140)), (7.4, 10.9, DEG(100), DEG(140)), (14.0, 17.2, DEG(98), DEG(128))]
for f0, f1, a0, a1 in DOORS:
    for s in (1, -1):
        loop = ring(f0, s * a0, s * a1) + stringer(s * a1, f0, f1)[1:] + ring(f1, s * a1, s * a0)[1:] + stringer(s * a0, f1, f0)[1:]
        line(loop, rows=1, pitch=0.026, off=0.010)


def wing_pt(s, x, xc, sgn):
    le, c, cdir, up = M.wing_sect(s)(x)
    return le + cdir * (c * xc) + up * (sgn * c * M.naca_t(xc, M.W_T)), up * sgn


def wing_lines():
    """The wing's spars and ribs, with their fastener rows; its leading edge's
    expansion slots, each with its shield and a fastener behind it; the tip's joint."""
    for s in (1, -1):
        for sgn in (1, -1):
            x0, x1 = M.W_X0 + 0.17, M.W_SPAN - 0.03
            for xc in (0.10, 0.40, 0.66):
                pts = []
                k = 40
                for i in range(k + 1):
                    x = x0 + (x1 - x0) * i / k
                    if xc > M.flap_frac(x) - 0.02 and M.FLAP_X[0] < x < M.FLAP_X[1]:
                        if len(pts) > 1:
                            line(pts, rows=2)
                        pts = []
                        continue
                    pts.append(wing_pt(s, x, xc, sgn))
                line(pts, rows=2)
            for x in (1.55, 2.05, 2.55, 3.0):
                end = min(0.97, M.flap_frac(x) - 0.01) if M.FLAP_X[0] < x < M.FLAP_X[1] else 0.97
                line([wing_pt(s, x, 0.03 + (end - 0.03) * i / 12, sgn) for i in range(13)], rows=1, pitch=0.035)
            # (the tip, a separate piece)
            xt = M.W_SPAN - 0.15
            line([wing_pt(s, xt, 0.02 + 0.95 * i / 8, sgn) for i in range(9)], rows=1, pitch=0.03)
            # the leading edge's expansion slots, shielded (Jenkins: seven, the outboard three added)
            for x in (1.35, 1.70, 2.05, 2.40, 2.75, 3.05, 3.30):
                le, c, cdir, up = M.wing_sect(s)(x)
                d = 0.10 / c
                line([wing_pt(s, x, 0.002, sgn), wing_pt(s, x, d, sgn)], width=0.003, rivets=False)
                shield = [wing_pt(s, x + dx, f, sgn) for dx, f in ((-0.012, 0.004), (-0.012, d * 1.1), (0.012, d * 1.1), (0.012, 0.004), (-0.012, 0.004))]
                line(shield, width=0.0018, rivets=False)
                line([wing_pt(s, x - 0.004, d * 1.3, sgn), wing_pt(s, x + 0.004, d * 1.3, sgn)], width=0.0015, pitch=0.004, off=0.0, rows=1)


def htail_lines():
    for s in (1, -1):
        hs = M.htail_sect(s)
        x0, x1 = M.H_ROOT_X + 0.05, M.H_SPAN - 0.04
        for sgn in (1, -1):
            def pt(x, xc):
                le, c, cdir, up = hs(x)
                return le + cdir * (c * xc) + up * (sgn * c * M.naca_t(xc, M.W_T)), up * sgn
            for xc in (0.30, 0.56):
                line([pt(x0 + (x1 - x0) * i / 20, xc) for i in range(21)], rows=2)
            for x in (1.6, 2.1, 2.5):
                line([pt(x, 0.04 + 0.92 * i / 10) for i in range(11)], rows=1)


def fin_lines():
    """The vertical tails: spar rows, the fixed stubs' joint with the moving
    parts, the speed brakes' outlines; their corrugated skins are drawn as
    shading (`corrugate`)."""
    for f in (M.UF, M.LF):
        fs = M.fin_sect(f)
        up = f["z1"] > f["z0"]
        root, stub, tip = f["z0"] + (0.02 if up else -0.02), f["stub"], f["z1"] - (0.03 if up else -0.03)
        for sgn in (1, -1):
            def pt(z, xc):
                le, c, cdir, side = fs(z)
                return le + cdir * (c * xc) + side * (sgn * (c * xc * math.tan(math.radians(5.0)) + 0.001)), side * sgn
            bk = lambda z: (fs(z)[0].y - M.BRAKE_Y) / fs(z)[1]
            for xc in (0.15, 0.36):
                line([pt(root + (tip - root) * i / 12, xc) for i in range(13)], rows=2)
            line([pt(root + (stub - root) * i / 8, 0.62) for i in range(9)], rows=2)
            # the stub's top, under the moving part
            line([pt(stub, 0.02 + 0.97 * i / 10) for i in range(11)], rows=1)
            # the speed brake's outline (its hinge forward)
            line([pt(root + (stub - root) * i / 6, bk(root + (stub - root) * i / 6) + 0.006) for i in range(7)], rows=1, pitch=0.03)
            line([pt(root + (tip - root) * 0.55, 0.02 + 0.96 * i / 10) for i in range(11)], rows=1)


wing_lines()
htail_lines()
fin_lines()

# ---------------------------------------------------------------- the paint under the lines
def base(view):
    """The black, sheet by sheet: each panel between the main frames a little
    different in tone, a fine grain, warmer aft."""
    rows = np.arange(H)[:, None] / PPM                # metres from the atlas's top
    ft = (rows - 0.5) / FT
    g = rng.normal(0.0, 1.2, (H, W))
    edges = [0, 2.9, 5.6, 9.2, 13.3, 17.6, 21.0, 24.3, 27.6, 31.2, 34.8, 38.4, 41.8, 45.2, 48.0, 60]
    for a, b in zip(edges, edges[1:]):
        m = (ft >= a) & (ft < b)
        g += np.where(m, rng.uniform(-2.2, 2.2), 0.0)
    # (the side fairings' panels, each its own)
    f = 18.5
    while f < 48:
        m = (ft >= f) & (ft < f + 20 / 12)
        g += np.where(m, rng.uniform(-1.4, 1.4), 0.0)
        f += 20 / 12
    aft = np.clip((ft * FT - 11.0) / 3.5, 0.0, 1.0)
    rgb = np.stack([BLACK[0] + g + 7 * aft, BLACK[1] + g + 4 * aft, BLACK[2] + g + 0 * aft], axis=2)
    return rgb


def corrugate(rgb, view):
    """The verticals' and the fairings' aft ends' corrugated skins: faint
    bands, lighter on their crowns, about 2 in apart (seen from the sides)."""
    if view not in ("left", "right"):
        return rgb
    cols = np.arange(W)[None, :] / PPM - SPAN / 2      # height (m)
    rows = np.arange(H)[:, None] / PPM
    ft = (rows - 0.5) / FT
    wave = np.cos(2 * math.pi * cols / 0.05)
    mask = np.zeros((H, W))
    for f in (M.UF, M.LF):
        z0, z1 = sorted((f["z0"], f["z1"]))
        le_ft = lambda z: M.CG_FT - M.fin_sect(f)(z)[0].y / FT
        zz = np.clip(cols, z0, z1)
        le = M.CG_FT - (M.FIN_TE + M.lerp(M.FIN_ROOT_C, f["c1"], (zz - f["z0"]) / (f["z1"] - f["z0"]))) / FT
        mask = np.maximum(mask, ((cols > z0) & (cols < z1) & (ft > le + 0.4) & (ft < 49.3)).astype(float))
    # the fairings' aft ends
    mask = np.maximum(mask, ((ft > 45.4) & (ft < 48.2) & (np.abs(cols) < 0.25)).astype(float) * 0.6)
    return rgb + (wave * 2.2 * mask)[..., None]


# ---------------------------------------------------------------- markings
FONT = "DejaVuSans-Bold.ttf"
FONT_C = "DejaVuSansCondensed-Bold.ttf"


def text_img(text, cap, colour, font=FONT, background=None, pad=0.0, track=0.0):
    """Text `cap` metres tall (capital height) at SS times full size, as an RGBA image."""
    size = round(cap * PPM * SS / 0.73)
    f = ImageFont.truetype(font, size)
    if track:
        widths = [f.getbbox(ch)[2] - f.getbbox(ch)[0] if ch != " " else size * 0.3 for ch in text]
        tw = sum(widths) + track * PPM * SS * (len(text) - 1)
    else:
        b = f.getbbox(text)
        tw = b[2] - b[0]
    b = f.getbbox("HX")
    th = b[3] - b[1]
    p = round(pad * PPM * SS)
    img = Image.new("RGBA", (int(tw) + 2 * p + 4, th + 2 * p + 4), background or (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    if track:
        x = p + 2
        for ch, wch in zip(text, widths):
            if ch != " ":
                d.text((x - f.getbbox(ch)[0], p + 2 - b[1]), ch, font=f, fill=colour)
            x += wch + track * PPM * SS
    else:
        d.text((p + 2 - f.getbbox(text)[0], p + 2 - b[1]), text, font=f, fill=colour)
    return img


# Side markings are drawn in elevation, nose to the left (x: station, y: down
# from 4 m up), the right side's mirrored so that it reads from that side;
# then turned into the layer's orientation.
EW, EH = H * SS, W * SS
elev = {"left": Image.new("RGBA", (EW, EH), (0, 0, 0, 0)), "right": Image.new("RGBA", (EW, EH), (0, 0, 0, 0))}


def at_elev(ft, z):
    return ((ft * FT + 0.5) * PPM * SS, (SPAN / 2 - z) * PPM * SS)


def put(side, img, ft, z, anchor="c"):
    """Paste img centred (or anchored) at station ft, height z, reading properly from that side."""
    if side == "right":
        img = img.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    x, y = at_elev(ft, z)
    if anchor == "c":
        x -= img.width / 2
    y -= img.height / 2
    elev[side].alpha_composite(img, (round(x), round(y)))


def poly(side, pts, colour):
    ImageDraw.Draw(elev[side]).polygon([at_elev(f, z) for f, z in pts], fill=colour)


def star(cx, cy, r, rot=-math.pi / 2):
    out = []
    for k in range(10):
        rr = r if k % 2 == 0 else r * 0.382
        a = rot + math.pi * k / 5
        out.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    return out


def insignia(r):
    """The national insignia, r (m) the circle's radius, at SS times full
    size: on the black skin the blue hardly shows (a near-black navy), the
    star and bars white, the bars' stripes red."""
    R = r * PPM * SS
    w, h = round(R * 4.2), round(R * 2.2)
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    cx, cy = w / 2, h / 2
    bh = R * 0.55
    # the bars: white with their red stripe, outlined in navy
    for s in (-1, 1):
        x0, x1 = (cx + R * 0.7, cx + R * 2.0) if s > 0 else (cx - R * 2.0, cx - R * 0.7)
        d.rectangle([x0 - R * 0.06, cy - bh / 2 - R * 0.06, x1 + R * 0.06, cy + bh / 2 + R * 0.06], fill=NAVY)
        d.rectangle([x0, cy - bh / 2, x1, cy + bh / 2], fill=WHITE)
        d.rectangle([x0, cy - bh / 6, x1, cy + bh / 6], fill=RED)
    d.ellipse([cx - R, cy - R, cx + R, cy + R], fill=NAVY)
    d.polygon(star(cx, cy, R * 0.98), fill=WHITE)
    return img


def arrow(side, tip_ft, z, length=0.78, height=0.34):
    """The yellow arrow on the nose, pointing forward: a barbed head with a
    thin shaft along its top edge running on ahead of it."""
    L = length / FT
    hh = height / 2
    pts = [(tip_ft, z), (tip_ft + L, z + hh), (tip_ft + L * 0.72, z), (tip_ft + L, z - hh)]
    poly(side, pts, YELLOW)
    # (the disc at its middle the photographs show)
    x, y = at_elev(tip_ft + L * 0.62, z)
    r = height * 0.24 * PPM * SS
    ImageDraw.Draw(elev[side]).ellipse([x - r, y - r, x + r, y + r], fill=YELLOW)
    poly(side, [(tip_ft + L * 0.12, z + hh * 0.30), (tip_ft + L * 0.96, z + hh * 0.98), (tip_ft + L * 0.95, z + hh * 0.88), (tip_ft + L * 0.10, z + hh * 0.22)], YELLOW)


def fin_poly(f, inset=0.0):
    """A vertical tail's side in elevation: (station ft, height m)."""
    fs = M.fin_sect(f)
    z0, z1 = f["z0"], f["z1"]
    le0 = M.CG_FT - fs(z0)[0].y / FT
    le1 = M.CG_FT - fs(z1)[0].y / FT
    return [(le0, z0), (le1, z1), (49.4, z1), (49.4, z0)]


def clip_to(side, pts, layer):
    """Paste RGBA layer (elevation size) onto the side, only inside polygon pts."""
    m = Image.new("L", (EW, EH), 0)
    ImageDraw.Draw(m).polygon([at_elev(f, z) for f, z in pts], fill=255)
    a = layer.getchannel("A")
    layer.putalpha(Image.fromarray(np.minimum(np.asarray(a), np.asarray(m))))
    elev[side].alpha_composite(layer)


for side in ("left", "right"):
    # "U.S. AIR FORCE" on the side fairing ahead of the wing.
    put(side, text_img("U.S. AIR FORCE", 0.165, WHITE, track=0.012), 22.4, 0.02)
    # The arrows on the nose and the serial block over them.
    arrow(side, 6.0, -0.02)
    put(side, text_img("U.S. AIR FORCE X-15", 0.030, WHITE, FONT_C), 8.9, 0.29)
    put(side, text_img("A.F. SERIAL NO. 56-6670", 0.030, WHITE, FONT_C), 8.9, 0.235)
    # The rescue panel under the cockpit (its outline is a door: DOORS).
    put(side, text_img("RESCUE", 0.055, INK, background=YELLOW, pad=0.022), 12.7, 0.40)
    if side == "left":
        put(side, text_img("EMERGENCY ENTRANCE", 0.030, YELLOW, FONT_C), 12.75, 0.305)
        put(side, text_img("CONTROL ON OTHER SIDE", 0.030, YELLOW, FONT_C), 12.75, 0.26)
    else:
        put(side, text_img("PUSH FOR CANOPY", 0.026, YELLOW, FONT_C), 12.75, 0.30)
    # The ejection seat's warning: a red triangle, point down.
    tri = Image.new("RGBA", (round(0.20 * PPM * SS), round(0.18 * PPM * SS)), (0, 0, 0, 0))
    ImageDraw.Draw(tri).polygon([(0, 0), (tri.width, 0), (tri.width / 2, tri.height)], fill=RED)
    t = text_img("EJECTION", 0.018, WHITE, FONT_C)
    tri.alpha_composite(t, ((tri.width - t.width) // 2, round(tri.height * 0.12)))
    t = text_img("SEAT", 0.018, WHITE, FONT_C)
    tri.alpha_composite(t, ((tri.width - t.width) // 2, round(tri.height * 0.34)))
    put(side, tri, 15.4, 0.20)
    # "BEWARE OF BLAST" beside the reaction control ports.
    pl = text_img("BEWARE", 0.020, RED, FONT_C, background=WHITE, pad=0.010)
    pl2 = text_img("OF BLAST", 0.020, RED, FONT_C, background=WHITE, pad=0.010)
    card = Image.new("RGBA", (max(pl.width, pl2.width), pl.height + pl2.height - round(0.012 * PPM * SS)), WHITE)
    card.alpha_composite(pl, ((card.width - pl.width) // 2, 0))
    card.alpha_composite(pl2, ((card.width - pl2.width) // 2, card.height - pl2.height))
    put(side, card, 4.25, 0.07)
    # The national insignia on the aft fuselage, under the fin.
    put(side, insignia(0.20), 42.8, 0.0)
    # The jettison stencils at the fairings' aft ends and on the ventral.
    put(side, text_img("LOX JETT" if side == "left" else "FUEL JETT", 0.032, WHITE, FONT_C), 46.9, -0.22)
    put(side, text_img("H2O2 JETT", 0.026, WHITE, FONT_C), 47.6, -0.95)
    # The upper fin: the yellow NASA band with its black edges over the
    # moving part, "66670" under it.
    band = Image.new("RGBA", (EW, EH), (0, 0, 0, 0))
    bd = ImageDraw.Draw(band)
    z0, z1 = 1.40, 1.82
    bd.rectangle([0, at_elev(0, z1)[1], EW, at_elev(0, z0)[1]], fill=YELLOW)
    for zz in (z1 - 0.022, z0 + 0.012):
        bd.rectangle([0, at_elev(0, zz + 0.010)[1], EW, at_elev(0, zz)[1]], fill=INK)
    t = text_img("NASA", 0.25, INK, track=0.03)
    if side == "right":
        t = t.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    x, y = at_elev(45.2, (z0 + z1) / 2)
    band.alpha_composite(t, (round(x - t.width / 2), round(y - t.height / 2)))
    clip_to(side, fin_poly(M.UF), band)
    put(side, text_img("66670", 0.17, WHITE, track=0.01), 45.6, 1.17)


def to_layer(img):
    """Elevation (nose left) to the layer's orientation (nose up, height across)."""
    return img.transpose(Image.Transpose.ROTATE_270)


# Plan markings: from above and below, nose up (the bottom's mirrored as the
# shader samples it, so lettering reads from below).
plan = {"top": Image.new("RGBA", (W * SS, H * SS), (0, 0, 0, 0)), "bottom": Image.new("RGBA", (W * SS, H * SS), (0, 0, 0, 0))}


def put_plan(view, img, x, ft, rot=0.0):
    if rot:
        img = img.rotate(rot, expand=True, resample=Image.Resampling.BICUBIC)
    c, r = px(view, Vec((x, M.CG_FT * FT - ft * FT, 0.0)))
    plan[view].alpha_composite(img, (round(c * SS - img.width / 2), round(r * SS - img.height / 2)))


# Upper surface: the star on the left wing, "USAF" on the right; lower: the other way about.
for view, star_x, usaf_x in (("top", -2.15, 2.25), ("bottom", 2.15, -2.25)):
    ins = insignia(0.30)
    put_plan(view, ins, star_x, 33.4)
    t = text_img("USAF", 0.42, WHITE, track=0.05)
    put_plan(view, t, usaf_x, 33.8)

# ---------------------------------------------------------------- side markings seen from above and below
# Where the fuselage curves over toward the top or bottom, the top and bottom
# views count for some of what is seen: carry the side markings onto them by
# finding, for each of their pixels on the fuselage, its height on the skin.
def carry(view):
    out = np.zeros((H * SS // SS, W, 4), np.float32)
    left = np.asarray(to_layer(elev["left"]).reduce(SS), np.float32)
    right = np.asarray(to_layer(elev["right"]).reduce(SS), np.float32)
    up = view == "top"
    angs = np.linspace(0.0, math.pi, 64)
    for r in range(0, H):
        ft = (r / PPM - 0.5) / FT
        if ft < 0.6 or ft > 48.2:
            continue
        y = M.Y(ft)
        # the skin's points round the top (or the bottom) at this station
        # (only as far round as the skin keeps moving outward: past the
        # widest point the top view no longer sees it)
        pts = [M.fuse_point(y, (a if up else math.pi - a) % (2 * math.pi)) for a in np.linspace(0.0, math.pi / 2, 32)]
        xs, zs = [abs(pts[0].x)], [pts[0].z]
        for p in pts[1:]:
            if abs(p.x) > xs[-1] + 1e-4:
                xs.append(abs(p.x))
                zs.append(p.z)
        xs, zs = np.array(xs), np.array(zs)
        for s, src in ((1, right), (-1, left)):
            cx = np.arange(W)
            x = (cx / PPM - SPAN / 2) if up else (SPAN / 2 - cx / PPM)
            ok = (s * x >= 0) & (np.abs(x) <= xs[-1])
            if not ok.any():
                continue
            z = np.interp(np.abs(x[ok]), xs, zs)
            col = np.clip(np.round((z + SPAN / 2) * PPM).astype(int), 0, W - 1)
            out[r, cx[ok]] = src[r, col]
    return out


# ---------------------------------------------------------------- compose
atlas = Image.new("RGB", (4 * W, H))
for li, view in enumerate(VIEWS):
    rgb = corrugate(base(view), view)
    if view in ("left", "right"):
        mk = np.asarray(to_layer(elev[view]).reduce(SS), np.float32)
    else:
        mk = np.asarray(plan[view].reduce(SS), np.float32)
        c = carry(view)
        mk = np.where(mk[..., 3:4] > 0, mk, c)
    a = mk[..., 3:4] / 255.0
    rgb = rgb * (1 - a) + mk[..., :3] * a
    sm = np.asarray(seam[view].reduce(SS), np.float32)[..., None] / 255.0
    hm = np.asarray(head[view].reduce(SS), np.float32)[..., None] / 255.0
    rgb = rgb * (1 - SEAM * sm)
    rgb = rgb * (1 - hm) + np.array(HEAD, np.float32) * hm
    atlas.paste(Image.fromarray(np.uint8(np.clip(rgb, 0, 255))), (li * W, 0))
    print(f"{view} done")

out = HERE.parent / "x15_paint.jpg"
atlas.save(out, quality=90, subsampling=0)
print("wrote", out, atlas.size)
