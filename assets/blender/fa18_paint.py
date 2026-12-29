# Paints the Hornet's skin: assets/fa18_paint.jpg (plain Python, with Pillow and NumPy):
#
#   python assets/blender/fa18_paint.py [<out.jpg>]
#
# The paint is four pictures of the aircraft, side by side: from above, from
# below, from its left and from its right, each nose up. The game projects them
# back onto the skin (plane.wgsl, `hornet_paint`), so they must line up with
# the model: this script imports fa18.py for its shapes and draws every panel
# line and marking from them, in metres. Change the model there, then run this.
# (An earlier paint was three pictures by an image model, assets/blender/paint;
# this one does not use them.)
#
# What it is: the Navy's two-tone "tactical paint scheme", flat FS 36320 dark
# ghost grey on top over FS 36375 light ghost grey below, with countershaded
# low-visibility insignia, as on the aircraft in the walkaround photographs
# listed in fa18.py. (The two colours by number and name:
# https://www.federalstandardcolor.com/ ; the sRGB values here are estimates
# made by eye, darker than a paint chip so the game's daylight shows them so.) The modex (207), the numbers and the stencils are fictional,
# and no service title or squadron marking is carried. Panel lines follow what
# those photographs and the three-view show of the frames, spars, doors and
# control surfaces; their exact stations are estimates.
#
# The wear is that of a jet kept on a ship: touched-up patches along the seams
# (corrosion control), grime drawn aft from the seams, hydraulic and fuel
# stains under the engine bays, gun gas on the nose, soot by the nozzles.
import math
import os
import sys
import types

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(HERE), "fa18_paint.jpg")


# ---------------------------------------------------------------- the model's shapes (fa18.py, without Blender)
class Vec:
    """As much of mathutils.Vector as fa18.py's shape functions need."""
    __slots__ = ("x", "y", "z")

    def __init__(self, p=(0, 0, 0)):
        self.x, self.y, self.z = (float(c) for c in p)

    def __add__(self, o):
        return Vec((self.x + o.x, self.y + o.y, self.z + o.z))

    def __sub__(self, o):
        return Vec((self.x - o.x, self.y - o.y, self.z - o.z))

    def __mul__(self, k):
        return Vec((self.x * k, self.y * k, self.z * k))

    __rmul__ = __mul__

    def dot(self, o):
        return self.x * o.x + self.y * o.y + self.z * o.z

    @property
    def length(self):
        return math.sqrt(self.dot(self))

    def normalized(self):
        return self * (1.0 / max(self.length, 1e-12))


for name in ("bpy", "bmesh"):
    sys.modules.setdefault(name, types.ModuleType(name))
_mu = types.ModuleType("mathutils")
_mu.Vector, _mu.Matrix = Vec, None
sys.modules.setdefault("mathutils", _mu)
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True
_argv, sys.argv = sys.argv, sys.argv[:1]
import fa18 as M  # noqa: E402

sys.argv = _argv

# ---------------------------------------------------------------- the pictures
W, H = 1792, 2688
PPM = W / M.GUIDE_SPAN         # pixels to the metre (7.4 mm each)
SS = 3                         # lines and markings are drawn this much larger, then reduced
VIEWS = ("top", "bottom", "left", "right")
rng = np.random.default_rng(18207)
Y_TOP = M.GUIDE_Y + M.GUIDE_LEN / 2
Z_LOW = M.GUIDE_Z - M.GUIDE_SPAN / 2
HALF = M.GUIDE_SPAN / 2


def lin(srgb):
    c = np.asarray(srgb, dtype=np.float32) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(c, 0.0, 1.0)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055) * 255.0


DARK = lin((94, 104, 115))    # FS 36320, weathered
LIGHT = lin((139, 145, 151))   # FS 36375, weathered
RADOME = lin((112, 117, 122))  # its rain-erosion coating: flatter and a touch warmer


def px(view, x, y, z):
    row = (Y_TOP - y) * PPM
    if view == "top":
        return (x + HALF) * PPM, row
    if view == "bottom":
        return (HALF - x) * PPM, row
    return (z - Z_LOW) * PPM, row


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


# what is drawn, by view: seams as (points, width, strength), fastener heads, panels as (polygon, tone)
seams = {v: [] for v in VIEWS}
heads = {v: [] for v in VIEWS}
panels = {v: [] for v in VIEWS}


def draw(view, pts, width=0.0055, k=0.72, rivets=0.036, off=0.013, rows=2):
    """A panel line through pts ((x, y, z) in metres; only the two that the view
    sees count) with a row of flush fasteners on each side of it."""
    q = [px(view, *p) for p in pts]
    seams[view].append((q, width, k))
    if not rivets:
        return
    d0 = rivets * 0.5
    for (x0, y0), (x1, y1) in zip(q, q[1:]):
        L = math.hypot(x1 - x0, y1 - y0) / PPM
        if L < 1e-6:
            continue
        ux, uy = (x1 - x0) / (L * PPM), (y1 - y0) / (L * PPM)
        d = d0
        while d < L:
            for o in ((off, -off) if rows == 2 else (off,)):
                heads[view].append((x0 + (ux * d - uy * o) * PPM, y0 + (uy * d + ux * o) * PPM))
            d += rivets
        d0 = d - L


def sides(pts, **kw):
    for v in ("left", "right"):
        draw(v, [(0.0, y, z) for y, z in pts], **kw)


def both(view, pts, **kw):
    """A line on both halves of the top or bottom view: pts as (x out, y)."""
    for s in (1, -1):
        draw(view, [(s * x, y, 0.0) for x, y in pts], **kw)


def rect(a0, b0, a1, b1, r=0.03):
    """A rounded outline, closed."""
    r = min(r, abs(a1 - a0) / 2, abs(b1 - b0) / 2)
    sa, sb = math.copysign(r, a1 - a0), math.copysign(r, b1 - b0)
    out = []
    for ca, cb, t0 in ((a1 - sa, b0 + sb, -90), (a1 - sa, b1 - sb, 0), (a0 + sa, b1 - sb, 90), (a0 + sa, b0 + sb, 180)):
        out += [(ca + sa * math.cos(math.radians(t0 + t)), cb + sb * math.sin(math.radians(t0 + t))) for t in (0, 18, 36, 54, 72, 90)]
    return out + out[:1]


def tone(view, poly, t):
    panels[view].append(([px(view, *p) for p in poly], t))


# ---------------------------------------------------------------- the fuselage
RINGS = M.spline_rows(M.FUSE, 0, len(M.FUSE) - 1, 8)


def ring(y, a0=0.0, a1=360.0, **kw):
    """A frame's joint round the fuselage at station y, from angle a0 to a1
    (degrees, from the right side up over the top), in every view that sees it."""
    _, hw, top, mid, bot, p = M.table_at(RINGS, y)
    pl = M.p_lower(y, p)
    pts = []
    n = max(8, int((a1 - a0) / 4))
    for k in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * k / n)
        c, s = math.cos(a), math.sin(a)
        e = p if s >= 0 else pl
        x = hw * math.copysign(abs(c) ** (2 / e), c)
        z = mid + ((top - mid) if s >= 0 else (mid - bot)) * math.copysign(abs(s) ** (2 / e), s)
        pts.append((x, y, z, c, s))
    for view, sees in (("top", lambda c, s: s > 0.25), ("bottom", lambda c, s: s < -0.25), ("right", lambda c, s: c > 0.25), ("left", lambda c, s: c < -0.25)):
        run = []
        for x, yy, z, c, s in pts + [(0, 0, 0, 0, 0)]:
            if sees(c, s):
                run.append((x, yy, z))
            else:
                if len(run) > 1:
                    draw(view, run, **kw)
                run = []


ring(7.20, width=0.009, k=0.62)
ring(6.62)
for y in (5.98, 5.42, 4.85, 4.20, 3.62):
    ring(y, 180 - 25, 360 + 25)
for y in (3.02, 2.30, 1.62, 0.90, 0.18, -0.62, -1.40, -2.20, -2.95, -3.62, -4.30, -5.00, -5.62, -6.22):
    ring(y)
ring(-6.86, width=0.008, k=0.55, rivets=0.026)

# Longerons along the sides, and the doors between them.
sides([(7.15, -0.30), (5.0, -0.34), (3.1, -0.37)])
sides([(6.60, 0.30), (6.30, 0.40)])
sides([(-2.95, -0.36), (-5.0, -0.32), (-6.8, -0.26)])
sides([(-2.6, 0.24), (-4.4, 0.20), (-6.8, 0.16)])
SIDE_DOORS = [(6.52, -0.26, 6.06, -0.02), (5.90, -0.30, 5.48, 0.00), (4.78, -0.31, 4.26, -0.02), (4.12, -0.33, 3.70, -0.06), (3.54, -0.33, 3.10, -0.10), (6.52, -0.50, 6.08, -0.36), (4.70, -0.56, 4.30, -0.42), (3.50, -0.58, 3.12, -0.42),
              (-3.02, -0.28, -3.55, 0.02), (-4.38, -0.26, -4.92, 0.02), (-5.10, -0.24, -5.55, 0.10), (-5.70, -0.20, -6.14, 0.10), (-3.70, -0.52, -4.22, -0.38), (-5.10, -0.48, -5.54, -0.36), (-6.30, -0.18, -6.70, 0.10)]
for y0, z0, y1, z1 in SIDE_DOORS:
    sides(rect(y0, z0, y1, z1), width=0.0062, k=0.80, rivets=0.030, off=0.011, rows=1)
# The intakes' trunks.
sides([(2.42, -0.72), (2.44, -0.02)], width=0.004)
sides([(1.62, -0.76), (1.62, 0.02)])
sides([(0.92, -0.72), (0.92, 0.02)])
sides([(2.35, -0.62), (1.62, -0.66), (0.4, -0.58)])
sides(rect(1.50, -0.42, 1.06, -0.16), width=0.0062, k=0.80, off=0.011, rows=1)
sides(rect(0.80, -0.36, 0.44, -0.12), width=0.0062, k=0.80, off=0.011, rows=1)

# Above: the shoulders, the dorsal hump's edges, the speedbrake, the engine doors.
both("top", [(0.54, 2.95), (0.50, 0.5), (0.36, -3.4)])
both("top", [(0.86, 0.60), (0.88, -2.9), (0.80, -3.6)])
both("top", [(0.52, -4.98), (0.52, -6.84)])
for box in ((0.60, 0.80, 0.82, 0.30), (0.60, 0.04, 0.82, -0.48), (0.58, -0.76, 0.82, -1.26), (0.55, -1.55, 0.82, -2.06), (0.52, -2.34, 0.82, -2.82), (0.56, -5.12, 0.80, -5.50), (0.58, -5.74, 0.78, -6.10), (0.16, -5.12, 0.42, -5.50)):
    both("top", rect(*box), width=0.0062, k=0.80, rivets=0.030, off=0.011, rows=1)
draw("top", [(x, y, 0) for x, y in rect(-0.385, -3.59, 0.385, -4.91, 0.01)], width=0.012, k=0.75, off=0.018, rows=1)
for y in (2.1, 1.35, 0.35, -0.95, -2.35):
    draw("top", [(-0.42, y, 0), (0.42, y, 0)])
# The nose ahead of the windscreen: the gun bay's door and the panels round it.
draw("top", [(x, y, 0) for x, y in rect(-0.25, 7.14, 0.25, 6.36, 0.05)], width=0.007, k=0.55, rows=1)
both("top", [(0.34, 7.14), (0.40, 6.30)])

# Below: the keel, the doors of the engine and accessory bays.
both("bottom", [(0.29, 7.12), (0.33, 4.80), (0.40, 3.0), (0.46, -0.02)])
both("bottom", [(0.13, -2.25), (0.13, -6.80)])
both("bottom", [(0.92, -2.25), (0.86, -6.80)])
both("bottom", [(0.53, -2.25), (0.53, -6.80)])
for box in ((0.05, 4.55, 0.25, 4.05), (0.05, 3.50, 0.30, 3.10), (0.10, 2.20, 0.36, 1.72), (0.10, 1.45, 0.36, 1.00), (0.10, 0.75, 0.36, 0.30), (0.18, -2.45, 0.48, -2.88), (0.58, -2.45, 0.86, -2.88), (0.18, -3.08, 0.48, -3.54), (0.58, -3.08, 0.86, -3.54), (0.18, -3.76, 0.48, -4.22), (0.58, -3.76, 0.86, -4.22),
            (0.18, -4.42, 0.48, -4.92), (0.58, -4.42, 0.84, -4.92), (0.20, -5.12, 0.48, -5.54), (0.58, -5.12, 0.82, -5.54), (0.22, -5.76, 0.48, -6.12), (0.58, -5.76, 0.80, -6.12)):
    both("bottom", rect(*box), width=0.0062, k=0.80, rivets=0.030, off=0.011, rows=1)
for y in (2.40, 1.62, 0.92):
    both("bottom", [(0.62, y), (1.36, y)])
both("bottom", [(1.06, 2.5), (1.02, 0.6)])

# ---------------------------------------------------------------- the leading-edge extensions
edge = [(xe, y) for y, xe in M.spline_rows(M.LEX_EDGE[:11], 0, 10, 4)]
for view in ("top", "bottom"):
    both(view, [(x - 0.085, y) for x, y in edge if y < 6.0], width=0.004)
    for y in (5.30, 4.55, 3.80, 3.05, 2.30, 1.55):
        xe = M.table_at(M.LEX_EDGE, y)[1]
        both(view, [(0.66 if y > 1.6 else 0.90, y), (xe - 0.01, y)])
both("top", rect(0.80, 2.92, 1.00, 2.42), width=0.0062, k=0.80, rows=1, off=0.011)
# The bleed-air louvres beside the hump.
for k in range(7):
    both("top", [(0.66, 2.14 - 0.035 * k), (0.86, 2.14 - 0.035 * k)], width=0.012, k=0.75, rivets=0)


# ---------------------------------------------------------------- the wings and tails
def grid(view, sect, us, xcs, plan, us_for=None, **kw):
    """Ribs at span stations us and spars at chord fractions xcs."""
    def at(u, xc):
        le, c, cdir, _ = sect(u)
        p = le + cdir * (c * xc)
        return plan(p)
    for xc, (u0, u1), style in xcs:
        n = 12
        draw(view, [at(u0 + (u1 - u0) * k / n, xc) for k in range(n + 1)], **style)
    for u, (x0, x1), style in us:
        draw(view, [at(u, x0 + (x1 - x0) * k / 6) for k in range(7)], **style)
    return at


GAP = dict(width=0.013, k=0.85, rivets=0.036, off=0.020, rows=1)
FINE = dict(width=0.0050, k=0.68)
JOIN = dict(width=0.0060, k=0.80)
flat = lambda p: (p.x, p.y, p.z)
for view in ("top", "bottom"):
    for s in (1, -1):
        ws = M.wing_sect(s)
        spars = [(0.15, (M.LEF[0], M.LEF[1]), GAP), (0.75, (M.FLAP[0], M.AIL[1]), GAP), (0.30, (1.35, 5.55), FINE), (0.45, (1.35, 5.55), FINE), (0.60, (1.35, 5.55), FINE), (0.225, (4.05, 5.55), FINE)]
        ribs = [(1.32, (0.75, 1.0), GAP), (3.475, (0.75, 1.0), GAP), (5.60, (0.0, 1.0), GAP), (4.02, (0.15, 0.75), dict(width=0.010, k=0.7, rivets=0.028, off=0.018)), (3.94, (0.15, 0.75), JOIN), (4.02, (0.0, 0.15), GAP)]
        ribs += [(x, (0.15, 0.75), FINE) for x in (1.70, 2.15, 2.62, 3.10, 3.50, 4.50, 5.00)]
        ribs += [(x, (0.01, 0.15), FINE) for x in (2.45, 3.25, 4.80)]
        ribs += [(x, (0.76, 0.98), FINE) for x in (2.05, 2.80, 4.20, 4.95)]
        at = grid(view, ws, ribs, spars, flat)
        # each bay between them a little different from the next
        xs, cs = (1.35, 1.70, 2.15, 2.62, 3.10, 3.50, 4.02, 4.50, 5.00, 5.60), (0.0, 0.15, 0.30, 0.45, 0.60, 0.75, 1.0)
        for i in range(len(xs) - 1):
            for j in range(len(cs) - 1):
                tone(view, [at(xs[i], cs[j]), at(xs[i + 1], cs[j]), at(xs[i + 1], cs[j + 1]), at(xs[i], cs[j + 1])], rng.normal(0.0, 0.048))
        # fuel tank doors between the middle spars
        for x0, x1 in ((1.80, 2.05), (2.26, 2.52), (2.74, 3.00)):
            for c0, c1 in ((0.33, 0.42), (0.48, 0.57)):
                q = [at(x0, c0), at(x1, c0), at(x1, c1), at(x0, c1), at(x0, c0)]
                if view == "bottom":
                    draw(view, q, width=0.005, k=0.45, rivets=0.024, off=0.010, rows=1)
        ss = M.stab_sect(s)
        at = grid(view, ss, [(1.02, (0.0, 1.0), JOIN), (3.14, (0.0, 1.0), JOIN), (1.60, (0.07, 0.93), FINE), (2.35, (0.07, 0.93), FINE)], [(0.07, (0.92, 3.28), JOIN), (0.93, (0.92, 3.28), FINE), (0.48, (1.02, 3.14), FINE)], flat)
        for a, b in ((0.92, 1.60), (1.60, 2.35), (2.35, 3.28)):
            for c0, c1 in ((0.0, 0.07), (0.07, 0.48), (0.48, 0.93), (0.93, 1.0)):
                tone(view, [at(a, c0), at(b, c0), at(b, c1), at(a, c1)], rng.normal(0.0, 0.048))
for view, s in (("left", -1), ("right", 1)):
    fs = M.fin_sect(s)
    ribs = [(0.60, (0.70, 1.0), GAP), (0.13, (0.02, 0.69), FINE), (0.32, (0.09, 0.69), FINE), (0.50, (0.09, 0.69), FINE), (0.70, (0.09, 0.98), JOIN), (0.90, (0.02, 0.98), FINE), (0.30, (0.72, 0.98), FINE)]
    spars = [(0.70, (0.0, 0.60), GAP), (0.09, (0.06, 0.98), JOIN), (0.28, (0.06, 0.90), FINE), (0.49, (0.06, 0.90), FINE), (0.70, (0.60, 0.90), FINE)]
    at = grid(view, fs, ribs, spars, flat)
    us, cs = (0.0, 0.13, 0.32, 0.50, 0.70, 0.90, 1.0), (0.0, 0.09, 0.28, 0.49, 0.70, 1.0)
    for i in range(len(us) - 1):
        for j in range(len(cs) - 1):
            tone(view, [at(us[i], cs[j]), at(us[i + 1], cs[j]), at(us[i + 1], cs[j + 1]), at(us[i], cs[j + 1])], rng.normal(0.0, 0.048))
    draw(view, [at(u, c) for u, c in ((0.16, 0.32), (0.29, 0.32), (0.29, 0.46), (0.16, 0.46), (0.16, 0.32))], width=0.0062, k=0.80, rows=1, off=0.011)
# The fuselage's bays.
FR = (7.2, 6.62, 5.98, 5.42, 4.85, 4.20, 3.62, 3.02, 2.30, 1.62, 0.90, 0.18, -0.62, -1.40, -2.20, -2.95, -3.62, -4.30, -5.00, -5.62, -6.22, -6.86)
for y0, y1 in zip(FR, FR[1:]):
    for view in VIEWS:
        for a0, a1 in (((-0.85, -0.30), (-0.30, 0.30), (0.30, 0.85)) if view in ("top", "bottom") else ((-0.80, -0.34), (-0.34, 0.0), (0.0, 0.34), (0.34, 0.75))):
            q = [(a0, y0), (a1, y0), (a1, y1), (a0, y1)]
            tone(view, [(a, y, a) for a, y in q], rng.normal(0.0, 0.040))


# ---------------------------------------------------------------- markings
FONTS = ("/System/Library/Fonts/Supplemental/DIN Condensed Bold.ttf", "/System/Library/Fonts/Supplemental/Arial Narrow Bold.ttf", "DejaVuSansCondensed-Bold.ttf")


def font(size):
    for f in FONTS:
        try:
            return ImageFont.truetype(f, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


def text(t, cap, track=0.12):
    """Text with capitals `cap` metres tall, as a mask at SS times full size."""
    size = round(cap * PPM * SS / 0.71)
    f = font(size)
    gap = round(track * cap * PPM * SS)
    ws = [round(f.getlength(ch)) for ch in t]
    b = f.getbbox("H")
    img = Image.new("L", (sum(ws) + gap * len(t) + 4, b[3] - b[1] + 4), 0)
    d = ImageDraw.Draw(img)
    x = 2
    for ch, w in zip(t, ws):
        d.text((x, 2 - b[1]), ch, font=f, fill=255)
        x += w + gap
    return img


def star(cx, cy, r):
    return [(cx + (r if k % 2 == 0 else r * 0.382) * math.cos(-math.pi / 2 + math.pi * k / 5), cy + (r if k % 2 == 0 else r * 0.382) * math.sin(-math.pi / 2 + math.pi * k / 5)) for k in range(10)]


def insignia(r):
    """The national insignia in its low-visibility form: one grey, the star and
    the bars left in the skin's colour. r (m): the disc's radius."""
    R = r * PPM * SS
    img = Image.new("L", (round(R * 4.3), round(R * 2.1)), 0)
    d = ImageDraw.Draw(img)
    cx, cy = img.width / 2, img.height / 2
    b, e = R * 0.5, R * 0.125
    d.rectangle([cx - R * 2 - e, cy - b / 2 - e, cx + R * 2 + e, cy + b / 2 + e], fill=255)
    d.rectangle([cx - R * 2, cy - b / 2, cx + R * 2, cy + b / 2], fill=0)
    d.rectangle([cx - R * 2, cy - b / 6, cx + R * 2, cy + b / 6], fill=255)
    d.ellipse([cx - R - e, cy - R - e, cx + R + e, cy + R + e], fill=0)
    d.ellipse([cx - R, cy - R, cx + R, cy + R], fill=255)
    d.polygon(star(cx, cy, R), fill=0)
    return img


stamps = {v: [] for v in VIEWS}  # (mask, centre, colour, opacity)


def put(view, mask, a, y, colour, k=0.9, turn=0.0):
    """Mark `mask` (drawn upright as seen from outside) centred at a (x in plan, z on the sides), y."""
    if turn:
        mask = mask.rotate(turn, expand=True, resample=Image.BICUBIC)
    if view in ("left", "right"):
        if view == "right":
            mask = mask.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        mask = mask.transpose(Image.Transpose.ROTATE_270)
        c = px(view, 0, y, a)
    else:
        c = px(view, a, y, 0)
    stamps[view].append((mask, c, colour, k))


INK_ON_LIGHT = lin((84, 92, 101))   # near FS 36320 on 36375
INK_ON_DARK = lin((138, 144, 150))    # and the other way about
STENCIL = lin((70, 76, 83))
for v in ("left", "right"):
    put(v, insignia(0.215), -0.165, 4.46, INK_ON_LIGHT)
    put(v, text("207", 0.20), 0.225, 6.44, INK_ON_LIGHT)
    s = 1 if v == "right" else -1
    le, c, cdir, _ = M.fin_sect(s)(0.93)
    put(v, text("07", 0.20), le.z, le.y - 0.40, INK_ON_LIGHT)
    put(v, text("F/A-18C", 0.055), -0.30, -3.55, STENCIL)
    put(v, text("000207", 0.055), -0.40, -3.55, STENCIL)
    # The intake warning: a chevron pointing aft from the lip, its words along it.
    q = [(2.34, -0.10), (1.52, -0.36), (2.26, -0.62), (2.26, -0.555), (1.70, -0.36), (2.34, -0.165)]
    pts = [px(v, 0, y, z) for y, z in q]
    x0, y0 = min(p[0] for p in pts), min(p[1] for p in pts)
    x1, y1 = max(p[0] for p in pts), max(p[1] for p in pts)
    m = Image.new("L", (round((x1 - x0) * SS) + 2, round((y1 - y0) * SS) + 2), 0)
    ImageDraw.Draw(m).polygon([((x - x0) * SS, (y - y0) * SS) for x, y in pts], fill=255)
    stamps[v].append((m, ((x0 + x1) / 2, (y0 + y1) / 2), INK_ON_LIGHT, 0.85))
    put(v, text("DANGER", 0.050), -0.335, 2.08, INK_ON_LIGHT)
    put(v, text("JET INTAKE", 0.034), -0.400, 2.08, INK_ON_LIGHT)
    # Maintenance stencils: small print by the doors and fittings (estimated places).
    for t, z, y in (("NO STEP", 0.05, 5.70), ("GROUND HERE", -0.44, 5.24), ("HYD SERVICE", -0.38, 4.52), ("OXYGEN", -0.21, 3.30), ("EXT POWER", -0.40, 3.32), ("NO PUSH", 0.10, -3.28), ("ENGINE FIRE ACCESS", -0.34, -4.64), ("FUEL VENT", -0.30, -5.32), ("ARRESTING HOOK", -0.44, -5.86), ("CAUTION HOT", 0.20, -6.52),
                    ("RESCUE", 0.33, 5.86), ("DANGER EJECTION SEAT", 0.38, 5.16)):
        put(v, text(t, 0.026), z, y, STENCIL, 0.85)
        put(v, text("".join(chr(65 + int(c)) for c in rng.integers(0, 26, 14)), 0.011), z - 0.034, y, STENCIL, 0.55)
for view, s, ink in (("top", -1, INK_ON_DARK), ("bottom", 1, INK_ON_LIGHT)):
    le, c, cdir, _ = M.wing_sect(s)(4.72)
    put(view, insignia(0.255), le.x, le.y - c * 0.46, ink)
for s in (1, -1):
    for x, xc in ((1.9, 0.80), (3.0, 0.80), (4.1, 0.80), (5.1, 0.80), (2.4, 0.115), (3.7, 0.115), (5.0, 0.115)):
        le, c, cdir, _ = M.wing_sect(s)(x)
        put("top", text("NO STEP", 0.030), le.x, le.y - c * xc, STENCIL, 0.8)
    for u in (1.5, 2.6):
        le, c, cdir, _ = M.stab_sect(s)(u)
        put("top", text("NO STEP", 0.030), le.x, le.y - c * 0.84, STENCIL, 0.8)


# ---------------------------------------------------------------- the bake
YY = (Y_TOP - (np.arange(H, dtype=np.float32) + 0.5) / PPM)[:, None]


def noise(across, along, seed):
    """Smooth noise about 0 (unit variance), its features `across` by `along` metres."""
    r = np.random.default_rng(seed)
    n = (max(4, round(M.GUIDE_LEN / along)), max(4, round(M.GUIDE_SPAN / across)))
    im = Image.fromarray(r.normal(0.0, 1.0, n).astype(np.float32), mode="F").resize((W, H), Image.BICUBIC)
    a = np.asarray(im)
    return (a - a.mean()) / a.std()


def blur(a, metres):
    im = Image.fromarray(np.clip(a * 255.0, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(metres * PPM))
    return np.asarray(im, dtype=np.float32) / 255.0


def drag(a, length):
    """Smear aft (down the picture): each row keeps some of the one ahead of it."""
    out = np.empty_like(a)
    keep = math.exp(-1.0 / (length * PPM))
    row = np.zeros(a.shape[1], np.float32)
    for i in range(a.shape[0]):
        row = np.maximum(row * keep, a[i])
        out[i] = row
    return out


def layer(view):
    seed = 100 * VIEWS.index(view)
    side = view in ("left", "right")
    A = ((np.arange(W, dtype=np.float32) + 0.5) / PPM)[None, :]
    A = A + Z_LOW if side else (A - HALF if view == "top" else HALF - A)

    # The two greys. On the sides the darker one comes down over the shoulders
    # to a soft line; the fins stay light.
    if view == "top":
        dark = np.ones((H, W), np.float32)
    elif view == "bottom":
        dark = np.zeros((H, W), np.float32)
    else:
        ys = [8.9, 7.2, 6.2, 5.0, 3.0, 0.0, -3.0, -5.0, -7.4]
        zs = [0.02, 0.27, 0.40, 0.50, 0.55, 0.50, 0.40, 0.33, 0.22]
        line = np.interp(YY[:, 0], ys[::-1], zs[::-1])[:, None] + 0.025 * noise(3.0, 1.1, seed + 1)
        dark = smooth(-0.035, 0.035, A - line).astype(np.float32)
        fin = Image.new("L", (W, H), 0)
        s = 1 if view == "right" else -1
        fs = M.fin_sect(s)
        q = []
        for u, xc in ((-0.02, 0.0), (1.05, 0.0), (1.05, 1.1), (-0.02, 1.02)):
            le, c, cdir, _ = fs(u)
            p = le + cdir * (c * xc)
            q.append(px(view, p.x, p.y, p.z))
        ImageDraw.Draw(fin).polygon(q, fill=255)
        dark *= 1.0 - np.asarray(fin.filter(ImageFilter.GaussianBlur(3)), np.float32) / 255.0
    rgb = LIGHT * (1.0 - dark[..., None]) + DARK * dark[..., None]
    nose = smooth(7.195, 7.205, YY)
    rgb = rgb * (1.0 - nose[..., None] * 0.65) + RADOME * (nose[..., None] * 0.65)
    if view == "top":
        rgb = rgb * (1.0 - nose[..., None] * 0.10)

    # Lines, heads, panels and markings, drawn larger and reduced.
    big = (W * SS, H * SS)
    seam = Image.new("L", big, 0)
    d = ImageDraw.Draw(seam)
    for q, w, k in sorted(seams[view], key=lambda t: t[2]):
        d.line([(x * SS, y * SS) for x, y in q], fill=round(255 * k), width=max(1, round(w * PPM * SS)), joint="curve")
    seam = np.asarray(seam.resize((W, H), Image.BOX), np.float32) / 255.0
    head = Image.new("L", big, 0)
    d = ImageDraw.Draw(head)
    r = 0.0030 * PPM * SS
    for x, y in heads[view]:
        d.ellipse([x * SS - r, y * SS - r, x * SS + r, y * SS + r], fill=255)
    head = np.asarray(head.resize((W, H), Image.BOX), np.float32) / 255.0
    pan = np.zeros((H, W), np.float32)
    for q, t in panels[view]:
        m = Image.new("L", (W, H), 0)
        ImageDraw.Draw(m).polygon(q, fill=255)
        box = m.getbbox()
        if box:
            x0, y0, x1, y1 = box
            pan[y0:y1, x0:x1] += np.asarray(m.crop(box), np.float32) / 255.0 * t

    # Paint that has aged unevenly: broad mottling, chalking drawn out along
    # the airflow, each panel its own tone.
    tone_ = 1.0 + 0.042 * noise(1.1, 1.6, seed + 2) + 0.036 * noise(0.28, 0.40, seed + 3) + 0.011 * noise(0.05, 0.07, seed + 4)
    tone_ += (0.030 * noise(0.045, 1.3, seed + 5) + 0.024 * noise(0.018, 0.5, seed + 6)) * (0.6 + 0.4 * np.clip(noise(1.3, 2.0, seed + 7), -1, 2))
    tone_ += pan
    # Touch-up: rollered patches of fresher paint over the seams and fasteners.
    near = np.clip(blur(np.clip(seam * 2.2, 0, 1), 0.030) * 3.2, 0, 1)
    patch = smooth(0.66, 0.84, noise(0.20, 0.26, seed + 8) * 0.8 + noise(0.7, 0.9, seed + 9) * 0.55) * (0.35 + 0.65 * near)
    fresh = noise(0.5, 0.6, seed + 10) > 0.1
    tone_ += patch * np.where(fresh, 0.150, -0.140)
    rgb = rgb * tone_[..., None]

    # Grime: in the seams' edges, and drawn aft from them.
    grime = blur(seam, 0.016) * 0.55
    trail = drag(seam * smooth(0.0, 1.2, noise(0.030, 0.35, seed + 11)), 0.16)
    trail = blur(trail, 0.006) * (1.0 if view == "bottom" else 0.6)
    dirt = np.clip(grime + trail * 0.80, 0, 1)
    under = {"bottom": 1.0, "top": 0.35}.get(view, 0.6)
    aft = smooth(1.0, -5.5, YY)
    dirt += under * aft * 0.26 * np.clip(1.0 + noise(0.05, 1.1, seed + 12), 0, 3)
    rgb *= (1.0 - 0.34 * np.clip(dirt, 0, 1.2))[..., None] * np.array([1.0, 0.99, 0.965]) ** (np.clip(dirt, 0, 1)[..., None])

    # Stains: oil and hydraulic fluid run back from the bays' drains, browner.
    stain = np.zeros((H, W), np.float32)
    spots = {"bottom": [(0.33, -2.5, 1.5, 0.05, 0.6), (-0.36, -2.9, 1.7, 0.05, 0.7), (0.62, -3.3, 1.2, 0.04, 0.5), (-0.66, -3.6, 1.6, 0.05, 0.6), (0.40, -4.4, 1.6, 0.06, 0.8), (-0.42, -4.5, 1.4, 0.06, 0.7), (0.05, -3.0, 2.4, 0.06, 0.5), (0.70, -5.1, 0.9, 0.05, 0.6), (-0.72, -5.2, 1.0, 0.05, 0.5), (0.18, 4.6, 1.0, 0.03, 0.35), (-0.22, 1.7, 1.2, 0.03, 0.4), (0.24, 0.9, 1.0, 0.03, 0.35)],
             "top": [(0.55, -5.2, 0.9, 0.05, 0.35), (-0.60, -5.3, 1.0, 0.05, 0.35), (0.30, 1.9, 1.0, 0.03, 0.25)]}.get(view, [(-0.30, -3.1, 1.2, 0.025, 0.45), (-0.36, -4.7, 1.3, 0.03, 0.55), (-0.30, -5.6, 0.9, 0.03, 0.5), (-0.50, 4.6, 1.3, 0.02, 0.3), (-0.52, 1.0, 0.9, 0.03, 0.35)])
    for a, y, length, w, k in spots:
        back = np.clip((y - YY) / length, 0.0, None)
        wander = 0.35 * w * noise(3.0, 0.30, seed + int(abs(a * 100)) + 20)
        stain += k * smooth(0.0, 0.03, back) * np.exp(-back * 2.6) * np.exp(-((A - a + wander) / (w * (1.0 + 0.8 * back))) ** 2)
    stain *= 0.75 + 0.25 * noise(0.02, 0.25, seed + 14)
    stain = np.clip(stain, 0, 1)[..., None]
    rgb = rgb * (1.0 - stain * np.array([0.40, 0.46, 0.54]))
    # Soot: round the nozzles, and gun gas back from the muzzle.
    soot = 0.55 * smooth(-5.9, -7.1, YY) * np.clip(0.60 + 0.16 * noise(0.14, 0.9, seed + 15), 0, 1.4)
    if view == "top":
        back = np.clip((7.0 - YY) / 1.0, 0, None)
        soot = soot + 0.42 * smooth(0.0, 0.12, back) * np.exp(-back * 2.2) * np.exp(-(A / (0.07 + 0.07 * back)) ** 2) * np.clip(1.0 + 0.4 * noise(0.03, 0.4, seed + 16), 0, 2)
        # The non-skid walkways on the leading-edge extensions and beside the hump.
        inner = np.abs(A)
        walk = smooth(0.60, 0.63, inner) * smooth(3.55, 3.52, YY) * smooth(0.95, 0.98, YY)
        xe = np.interp(YY[:, 0], [e[0] for e in M.LEX_EDGE][::-1], [e[1] for e in M.LEX_EDGE][::-1])[:, None]
        walk = walk * smooth(-0.10, -0.13, inner - xe)
        rgb = rgb * (1.0 - 0.16 * walk * (1.0 + 0.25 * noise(0.012, 0.012, seed + 17)))[..., None]
    rgb = rgb * (1.0 - np.clip(soot, 0, 0.8) * 0.62)[..., None]

    # Markings, a little worn.
    for mask, (cx, cy), colour, k in stamps[view]:
        w, h = mask.width / SS, mask.height / SS
        x0, y0 = math.floor(cx - w / 2), math.floor(cy - h / 2)
        fx, fy = (cx - w / 2 - x0) * SS, (cy - h / 2 - y0) * SS
        pad = Image.new("L", ((math.ceil(w) + 2) * SS, (math.ceil(h) + 2) * SS), 0)
        pad.paste(mask, (round(fx), round(fy)))
        a = np.asarray(pad.resize((pad.width // SS, pad.height // SS), Image.BOX), np.float32) / 255.0 * k
        y1, x1 = y0 + a.shape[0], x0 + a.shape[1]
        part = rgb[y0:y1, x0:x1]
        base_ = LIGHT if side or view == "bottom" else DARK
        rgb[y0:y1, x0:x1] = part * (1.0 - a[..., None]) + colour * (part / base_).mean(axis=2, keepdims=True).clip(0.6, 1.2) * a[..., None]

    # The seams themselves, and the fasteners' heads: most a shade darker, some bright where the paint has gone.
    rgb = rgb * (1.0 - seam * 0.88)[..., None]
    worn = noise(0.16, 0.2, seed + 18)
    rgb = rgb * (1.0 - head * np.clip(0.26 + 0.09 * worn, 0.08, 0.42))[..., None]
    rgb = rgb + (head * smooth(1.3, 2.0, worn) * 0.10)[..., None]
    out = np.clip(to_srgb(rgb) + np.random.default_rng(seed + 19).normal(0, 0.7, (H, W, 1)), 0, 255).astype(np.uint8)
    print(f"{view}: {len(seams[view])} lines, {len(heads[view])} fasteners, {len(stamps[view])} markings")
    return Image.fromarray(out)


if __name__ == "__main__":
    atlas = Image.new("RGB", (W * len(VIEWS), H))
    for i, v in enumerate(VIEWS):
        atlas.paste(layer(v), (W * i, 0))
    atlas.save(OUT, quality=88, subsampling=0)
    print("wrote", OUT, atlas.size, os.path.getsize(OUT), "bytes")
