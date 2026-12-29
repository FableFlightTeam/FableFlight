# Paints the Raptor and bakes its paint into assets/f22_paint.jpg (plain Python, with Pillow and NumPy):
#
#   python assets/blender/f22_paint.py [<dir of guides>] [<out.jpg>]
#
# The paint is four pictures of the aircraft: from straight above, from
# straight below, from its left side and from its right side. The game
# projects them back onto the skin (plane.wgsl, `hornet_paint`), and pit18.wgsl
# `finish22` gives the paint its metallic sheen, telling the coats apart by
# their colour: the silvers here are warm (red above blue) and flash with the
# light, the edge treatments, radome, seals and markings are cool or black and
# stay flat. So keep warm greys warm and cool ones cool. The pictures must
# line up with the model: they are painted over the guides that
#
#   blender -b --factory-startup --python assets/blender/f22.py -- <scratch dir> --guides assets/blender/f22_paint
#
# renders (<view>_guide.png, with the silhouette in <view>_mask.png). Unlike
# the Hornet's, which an image model painted, these are painted here, by
# rule: every colour, patch, panel line and marking below is placed in metres
# on the model (Blender frame: +X right, +Y forward, +Z up, origin at the
# centre of gravity), so the four views agree with each other and with the
# airframe. The painted views are written beside the guides (top.png,
# bottom.png, side.png, right.png) and can be touched up in any paint program;
# run with --bake-only to bake them as they stand without repainting.
#
# What it follows (photographs on Wikimedia Commons; the file names are in
# f22.py): two silvers, FS 36251 and FS 36176 being the nearest flat colours
# (modellers' matches: no official specification of the topcoat is public:
# https://www.usaf-sig.org/index.php/references/reference/112-color-schemes/84-f-22a-raptor-colors-mark-s-bilas),
# in soft-edged patches; flat, paler grey bands along every edge, their inner
# limit a crisp line; few seams, since most are filled or taped over; sawtooth
# ends to the doors; the bays' doors, the vents and the refuelling
# receptacle's marks where those pictures show them, placed by eye. The tail
# code and serial are made up.
#
# The bake is the Hornet's (fa18_paint.py): each picture is cut to the model's
# silhouette, the paint at its edge spread outward over the background, and
# the four laid side by side, nose up: top | bottom | left side | right side.
# The right side's picture is mirrored first, so both sides are read the same
# way (across: height; down: station) and lettering reads properly on each.
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
BAKE_ONLY = "--bake-only" in sys.argv
SRC = ARGS[0] if len(ARGS) > 0 else os.path.join(HERE, "f22_paint")
OUT = ARGS[1] if len(ARGS) > 1 else os.path.join(os.path.dirname(HERE), "f22_paint.jpg")

# The rectangles the pictures cover (m), as GUIDE_* in f22.py.
SPAN, LEN, MID_Y, MID_Z, PX = 14.4, 21.6, 0.4, 1.0, 2688
SHORT = round(PX * SPAN / LEN)
PPM = PX / LEN  # pixels to the metre
RIVET_PITCH, RIVET_OFF = 0.085, 0.034  # fasteners along a seam: how far apart, how far from it (m)
SEED = {"top": 1, "bottom": 2, "side": 3, "right": 4}  # each view weathers its own way
SS = 2          # lines and markings are drawn this many times larger, then reduced

# ---------------------------------------------------------------- the scheme (sRGB)
LIGHT = (150, 147, 142)    # the lighter silver
DARK = (99, 95, 92)        # the darker one, in patches
EDGE = (125, 131, 136)     # leading and trailing edges, intake lips, the canopy's frame: flat
RADOME = (123, 125, 126)   # (between the two: half as metallic)
LINE = (46, 49, 53)        # seams
TAPE = (139, 145, 150)     # filled and taped joints
MARK = (136, 142, 146)     # low-visibility markings: paler than the patches they sit on
STENCIL = (84, 90, 96)
BLACK = (24, 25, 27)       # vents
RAM = (138, 128, 108)      # bare patches of radar absorber, tan
STRAW = (150, 134, 108)
BLUE = (112, 116, 128)
TAIL_CODE, SERIAL = "FB", "AF22 042"  # (made up)


def fin(u, c):
    """A point of the fin seen from the side: u up it (0..1), c along its chord (0..1)."""
    return (-2.30 - 1.27 * u - (4.30 - 2.54 * u) * c, 0.42 + 2.66 * u)


# Where the darker patches sit, right side (mirrored to the left): outlines in
# (x, y) seen from above, in (y, z) from the side. Their edges are softened and
# made a little irregular when painted.
TOP_PATCHES = [
    [(0, 8.9), (0.25, 8.3), (0.42, 7.5), (0.36, 7.2), (0, 7.15)],                                                  # ahead of the canopy
    [(0, 3.3), (0.35, 3.0), (0.55, 2.5), (1.05, 1.9), (1.30, 1.1), (1.05, 0.5), (0.85, -0.1), (1.15, -0.7), (1.42, -1.2), (1.20, -1.9), (0.55, -1.75), (0, -2.2)],  # back
    [(0, -3.2), (0.22, -3.4), (0.24, -5.2), (0, -5.4)],                                                            # between the engines
    [(2.30, 0.50), (2.75, 0.22), (3.3, -0.15), (4.3, -1.05), (5.35, -2.00), (6.10, -2.75), (6.20, -3.25), (5.75, -3.55), (5.1, -3.50), (4.65, -3.15), (4.30, -3.60), (3.7, -4.00), (3.15, -3.75), (2.85, -3.10), (2.35, -2.75), (2.10, -1.6), (2.12, -0.4)],  # wing
    [(2.15, -6.05), (3.0, -6.80), (3.80, -7.45), (4.02, -7.95), (3.45, -8.30), (3.05, -8.10), (2.60, -8.35), (2.2, -7.6)],  # tailplane
    [(1.02, 3.35), (1.45, 3.05), (1.72, 2.25), (1.55, 2.05), (1.18, 2.55)],                                        # over the intake
    [(1.00, -2.7), (1.35, -2.5), (1.55, -3.4), (1.45, -4.6), (1.10, -4.9), (1.02, -3.8)],                          # beside the engine
]
BOTTOM_PATCHES = [
    [(1.95, 1.1), (3.3, -0.05), (5.2, -1.80), (6.15, -2.75), (6.1, -3.7), (5.0, -4.0), (2.3, -4.6), (1.95, -3.0)],  # wing
    [(2.1, -5.9), (3.2, -6.9), (4.0, -7.6), (4.0, -8.2), (2.75, -8.6), (2.1, -8.0)],                               # tailplane
    [(0, 3.2), (0.75, 3.0), (1.2, 1.6), (1.35, -1.6), (1.1, -4.6), (0, -5.2)],                                     # belly
]
SIDE_PATCHES = [
    [(8.6, 0.28), (7.9, 0.16), (7.3, 0.26), (7.1, 0.7), (8.6, 0.7)],                                               # ahead of the canopy
    [(2.6, 0.02), (0.8, 0.08), (-1.2, 0.05), (-2.4, -0.10), (-1.9, -0.62), (0.4, -0.80), (2.0, -0.66)],            # flank
    [fin(u, c) for u, c in ((0.02, 0.19), (0.02, 0.73), (0.20, 0.735), (0.40, 0.70), (0.57, 0.64), (0.68, 0.52), (0.70, 0.42), (0.60, 0.35), (0.42, 0.30), (0.22, 0.24))],
]

# The airframe's own lines (f22.py), for the panel lines that follow them.
WING_TIP, BODY_HW, CLIP = 6.78, 1.92, 6.0
FLAP_X = (2.3, 4.3, 5.95)   # flaperon, aileron
CANOPY = [(7.30, 0.20, 0.52), (7.00, 0.33, 0.74), (6.60, 0.42, 0.98), (6.20, 0.46, 1.14), (5.70, 0.48, 1.23), (5.20, 0.48, 1.25), (4.70, 0.46, 1.17), (4.20, 0.42, 1.01)]


def wing_le(x):
    return 3.6 - 0.9004 * x


def wing_te(x):
    return wing_le(x) - (9.85 - 1.2061 * x)


def lef_hinge(x):
    return wing_le(x) - np.interp(x, (2.3, 5.95), (0.60, 0.35))


def te_hinge(x):
    return wing_te(x) + np.interp(x, (2.3, 5.95), (1.25, 0.50))


# The lifting surfaces' outlines, right side, from above.
WING = [(2.3, wing_le(2.3)), (WING_TIP, wing_le(WING_TIP)), (WING_TIP, wing_te(CLIP) + 0.9004 * (WING_TIP - CLIP)), (CLIP, wing_te(CLIP)), (2.3, wing_te(2.3))]
STAB = [(1.80, -5.095), (4.42, -7.454), (4.42, -8.494), (2.70, -9.02), (1.80, -8.21)]
RUDDER_HINGE = lambda u: 1.0 - (0.93 - 0.10 * u) / (4.30 - 2.54 * u)

# The body's sections (f22.py FUSE: y, half width, top, chine height, bottom, top flat, bottom flat, ku, kl).
FUSE = [(9.90, 0.00, -0.10, -0.10, -0.10, 0.00, 0.00, 2.0, 1.8), (9.60, 0.15, 0.02, -0.10, -0.23, 0.00, 0.00, 2.0, 1.8), (9.10, 0.32, 0.16, -0.10, -0.39, 0.01, 0.01, 2.0, 1.8),
        (8.40, 0.50, 0.31, -0.09, -0.55, 0.02, 0.02, 2.1, 1.8), (7.60, 0.68, 0.45, -0.07, -0.69, 0.04, 0.03, 2.2, 1.8), (6.80, 0.82, 0.55, -0.04, -0.79, 0.07, 0.05, 2.3, 1.8),
        (5.90, 0.94, 0.62, 0.00, -0.86, 0.12, 0.10, 2.3, 1.75), (5.00, 1.03, 0.66, 0.05, -0.92, 0.18, 0.20, 2.2, 1.7), (4.20, 1.12, 0.67, 0.09, -0.95, 0.24, 0.40, 2.1, 1.6),
        (3.20, 1.50, 0.66, 0.14, -0.98, 0.35, 0.95, 1.9, 1.15), (2.00, 1.86, 0.64, 0.18, -1.00, 0.50, 1.40, 1.8, 1.05), (0.50, 1.92, 0.62, 0.18, -1.00, 0.62, 1.45, 1.8, 1.05),
        (-1.50, 1.92, 0.58, 0.16, -0.98, 0.70, 1.45, 1.8, 1.05), (-3.50, 1.92, 0.52, 0.12, -0.92, 0.80, 1.30, 1.8, 1.3), (-5.00, 1.94, 0.44, 0.08, -0.80, 0.95, 1.20, 1.7, 1.5),
        (-6.00, 1.96, 0.36, 0.04, -0.60, 1.36, 1.30, 1.4, 1.3)]
FUSE_Y = [r[0] for r in FUSE][::-1]


def fuse(y, k):
    """Column k of the section table at station y (a number or an array)."""
    return np.interp(y, FUSE_Y, [r[k] for r in FUSE][::-1])


def skin_z(x, y):
    """Height of the forebody's upper skin x out from the centreline at station y."""
    hw, top, mid, wt, ku = (fuse(y, k) for k in (1, 2, 3, 5, 7))
    t = min(max((hw - abs(x)) / max(hw - wt, 1e-6), 0.0), 1.0)
    return mid + (top - mid) * (1 - (1 - t) ** ku)


# ---------------------------------------------------------------- views
class View:
    """One of the four pictures: which way it looks and how metres become pixels.
    Its plane's coordinates are (x, y) from above and below, (y, z) from the sides."""

    def __init__(self, name):
        self.name = name
        self.flat = name in ("top", "bottom")
        self.w, self.h = (SHORT, PX) if self.flat else (PX, SHORT)
        # which way the picture's first axis runs: +x to the right from above, -x from below;
        # the nose to the left from the left side, to the right from the right side
        self.sign = {"top": 1, "bottom": -1, "side": -1, "right": 1}[name]
        cols, rows = np.meshgrid(np.arange(self.w) + 0.5, np.arange(self.h) + 0.5)
        if self.flat:
            self.a = (cols / self.w - 0.5) * SPAN * self.sign
            self.b = MID_Y + (0.5 - rows / self.h) * LEN
        else:
            self.a = MID_Y + (cols / self.w - 0.5) * LEN * self.sign
            self.b = MID_Z + (0.5 - rows / self.h) * SPAN
        self.mask = np.asarray(Image.open(os.path.join(SRC, name + "_mask.png")).convert("L")) > 128
        self.guide = np.asarray(Image.open(os.path.join(SRC, name + "_guide.png")).convert("L")).astype(np.float32) / 255
        self.art = Image.new("RGBA", (self.w * SS, self.h * SS), (0, 0, 0, 0))
        self.pen = ImageDraw.Draw(self.art)
        self.riv = np.zeros((self.h, self.w), np.float32)       # fastener heads
        self.run = Image.new("L", (self.w, self.h), 0)          # streaks
        self.run_pen = ImageDraw.Draw(self.run)
        self.rng = np.random.default_rng(SEED[name])

    def px(self, a, b, ss=SS):
        if self.flat:
            return ((a * self.sign / SPAN + 0.5) * self.w * ss, (0.5 - (b - MID_Y) / LEN) * self.h * ss)
        return (((a - MID_Y) * self.sign / LEN + 0.5) * self.w * ss, (0.5 - (b - MID_Z) / SPAN) * self.h * ss)

    def line(self, pts, col=LINE, alpha=200, width=0.012, rivets=True):
        """A seam through these points of the view's plane, `width` m wide, a row of fasteners along each side of it."""
        self.pen.line([self.px(*p) for p in pts], fill=(*col, alpha), width=max(1, round(width * PPM * SS)), joint="curve")
        if rivets:
            self.rivets(pts)

    def rivets(self, pts, pitch=RIVET_PITCH, off=RIVET_OFF):
        """Fastener heads every `pitch` m along both sides of a line, `off` m from it."""
        p = np.asarray([self.px(*q, ss=1) for q in pts], np.float32)
        for q0, q1 in zip(p, p[1:]):
            d = q1 - q0
            n = float(np.hypot(*d))
            if n < 2.0:
                continue
            t = (np.arange(pitch * PPM * 0.5, n, pitch * PPM) / n)[:, None]
            nrm = np.array([-d[1], d[0]]) / n * off * PPM
            for side, lag in ((1, 0.0), (-1, 0.5)):
                c = q0 + d * np.clip(t + lag * pitch * PPM / n, 0, 1) + nrm * side - 0.5
                x0, y0 = np.floor(c[:, 0]).astype(int), np.floor(c[:, 1]).astype(int)
                fx, fy = c[:, 0] - x0, c[:, 1] - y0
                for dx, dy, wgt in ((0, 0, (1 - fx) * (1 - fy)), (1, 0, fx * (1 - fy)), (0, 1, (1 - fx) * fy), (1, 1, fx * fy)):
                    ok = (x0 + dx >= 0) & (x0 + dx < self.w) & (y0 + dy >= 0) & (y0 + dy < self.h)
                    np.add.at(self.riv, (y0[ok] + dy, x0[ok] + dx), wgt[ok])

    def streak(self, start, length, strength=1.0):
        """A stain running aft from a point of the view's plane."""
        a, b = start
        end = (a, b - length) if self.flat else (a - length, b)
        self.run_pen.line([self.px(*start, ss=1), self.px(*end, ss=1)], fill=int(255 * min(strength, 1.0)), width=2)

    def shape(self, polys, blur=0.10):
        """These outlines filled, their edges softened over `blur` m: 0..1."""
        im = Image.new("L", (self.w, self.h), 0)
        d = ImageDraw.Draw(im)
        for p in polys:
            d.polygon([self.px(*q, ss=1) for q in p], fill=255)
        return np.asarray(im.filter(ImageFilter.GaussianBlur(blur * PPM))).astype(np.float32) / 255

    def inside(self, margin):
        """How far inside the silhouette each pixel is (m), up to `margin`."""
        im = Image.fromarray((self.mask * 255).astype(np.uint8))
        n = int(margin * PPM) + 2
        d = np.zeros(self.mask.shape, np.float32)
        for _ in range(n):
            d += np.asarray(im) > 128
            im = im.filter(ImageFilter.MinFilter(3))
        return d / PPM


def mirrored(polys):
    return polys + [[(-a, b) for a, b in p] for p in polys]


def noise(view, cell, seed, stretch=1.0):
    """Smooth noise, 0..1, with features about `cell` m across (`stretch` times longer fore and aft)."""
    rng = np.random.default_rng(seed)
    fore, across = cell * PPM * stretch, cell * PPM
    cw, ch = (across, fore) if view.flat else (fore, across)
    g = rng.random((int(view.h / ch) + 3, int(view.w / cw) + 3)).astype(np.float32)
    im = Image.fromarray((g * 255).astype(np.uint8)).resize((round(g.shape[1] * cw), round(g.shape[0] * ch)), Image.BICUBIC)
    return np.asarray(im).astype(np.float32)[: view.h, : view.w] / 255


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(c0, c1, t):
    return c0 + (np.asarray(c1, np.float32) - c0) * t[..., None]


def zigzag(p0, p1, teeth, depth):
    """A sawtooth from p0 to p1: the serrated edge of a door or panel."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    d = p1 - p0
    n = np.array([-d[1], d[0]]) / max(np.hypot(*d), 1e-9)
    out = []
    for k in range(2 * teeth + 1):
        out.append(tuple(p0 + d * k / (2 * teeth) + n * (depth if k % 2 else 0.0)))
    return out


# ---------------------------------------------------------------- lettering and insignia
# Stencil capitals and figures as strokes on a 4 x 6 grid.
GLYPHS = {
    "A": [[(0, 0), (0, 4), (1, 6), (3, 6), (4, 4), (4, 0)], [(0, 3), (4, 3)]],
    "B": [[(0, 0), (0, 6), (3, 6), (4, 5), (4, 4), (3, 3), (0, 3)], [(3, 3), (4, 2), (4, 1), (3, 0), (0, 0)]],
    "F": [[(4, 6), (0, 6), (0, 0)], [(0, 3), (3, 3)]],
    "0": [[(1, 0), (0, 1), (0, 5), (1, 6), (3, 6), (4, 5), (4, 1), (3, 0), (1, 0)]],
    "1": [[(1, 5), (2, 6), (2, 0)], [(1, 0), (3, 0)]],
    "2": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (0, 0), (4, 0)]],
    "3": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3), (1, 3)], [(3, 3), (4, 2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "4": [[(3, 0), (3, 6), (0, 2), (4, 2)]],
    "5": [[(4, 6), (0, 6), (0, 3), (3, 3), (4, 2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "6": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (3, 3), (0, 3)]],
    "7": [[(0, 6), (4, 6), (1, 0)]],
    "8": [[(1, 3), (0, 4), (0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3), (1, 3), (0, 2), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (3, 3)]],
    "9": [[(0, 1), (1, 0), (3, 0), (4, 1), (4, 5), (3, 6), (1, 6), (0, 5), (0, 4), (1, 3), (4, 3)]],
    " ": [],
}


def text(v, s, centre, height, col=MARK, alpha=240):
    """Lettering `height` m tall centred on a point of the view's plane, reading left to right in the picture."""
    u = height * PPM * SS / 6
    cx, cy = v.px(*centre)
    x = cx - (len(s) * 5.6 - 1.6) * u / 2
    for ch in s:
        for stroke in GLYPHS[ch]:
            v.pen.line([(x + gx * u, cy + (3 - gy) * u) for gx, gy in stroke], fill=(*col, alpha), width=max(1, round(u * 0.95)), joint="curve")
        x += 5.6 * u


def star_and_bar(v, centre, r, col=MARK, alpha=225):
    """The national insignia in outline, low-visibility: a star in its disc and a bar each side; r m the disc's radius."""
    cx, cy = v.px(*centre)
    R = r * PPM * SS
    w = max(1, round(R * 0.07))
    pts = []
    for k in range(10):
        a = np.pi / 2 + k * np.pi / 5
        rr = R * (0.94 if k % 2 == 0 else 0.36)
        pts.append((cx + rr * np.cos(a), cy - rr * np.sin(a)))
    v.pen.polygon(pts, fill=(*col, alpha))
    v.pen.ellipse([cx - R, cy - R, cx + R, cy + R], outline=(*col, alpha), width=w)
    top, bot = cy - 0.31 * R, cy + 0.19 * R
    for s in (-1, 1):
        x0, x1 = cx + s * R * 1.02, cx + s * R * 2.0
        v.pen.line([(x0, top), (x1, top), (x1, bot), (x0 * 0.985 + cx * 0.015, bot)], fill=(*col, alpha), width=w)
        v.pen.line([(x0, (top + bot) / 2), (x1, (top + bot) / 2)], fill=(*col, alpha // 2), width=w)


# ---------------------------------------------------------------- panel lines and markings, view by view
def panel(v, pts, fill=None, fa=255, alpha=150, width=0.008, col=LINE, dots=0.0):
    """A door or panel with this outline, filled or not; `dots`: screws that far inside its edge."""
    if fill:
        v.pen.polygon([v.px(*p) for p in pts], fill=(*fill, fa))
    if alpha:
        v.line(list(pts) + [pts[0]], col=col, alpha=alpha, width=width, rivets=False)
    if dots:
        c = np.mean(np.asarray(pts, float), axis=0)
        ins = [tuple(np.asarray(p) + (c - np.asarray(p)) / np.hypot(*(c - np.asarray(p))) * dots * 1.4) for p in pts]
        v.rivets(ins + [ins[0]], pitch=0.075, off=0.0)


def pair(f, v, pts, **kw):
    """`f` on the right side and mirrored on the left (views from above and below)."""
    f(v, pts, **kw)
    f(v, [(-a, b) for a, b in pts], **kw)


def seams(v, pts, **kw):
    v.line(pts, **{**dict(alpha=120, width=0.007, rivets=False), **kw})


def tape(v, pts, width=0.045, alpha=70):
    """A joint filled flush: a strip hardly paler than the paint beside it."""
    v.line(pts, col=TAPE, alpha=alpha, width=width, rivets=False)


def hexagon(x0, x1, y0, y1, point):
    """A door seen in plan whose fore and aft ends each come to a point."""
    m = (x0 + x1) / 2
    return [(x0, y0), (m, y0 + point), (x1, y0), (x1, y1), (m, y1 - point), (x0, y1)]


def diamond(x, y, w, l):
    return [(x - w, y), (x, y + l), (x + w, y), (x, y - l)]


def saw(x0, x1, y0, y1, n, depth):
    """A door's outline, its fore and aft edges serrated."""
    return zigzag((x0, y0), (x1, y0), n, depth) + zigzag((x1, y1), (x0, y1), n, depth)


def lines_flat(v):
    top = v.name == "top"
    # The wing: its hinges' gaps, the joint with the body, a few taped spars and ribs.
    k = dict(alpha=225, width=0.014)
    pair(seams, v, [(FLAP_X[0], lef_hinge(FLAP_X[0])), (FLAP_X[2], lef_hinge(FLAP_X[2]))], **k)
    pair(seams, v, [(x, te_hinge(x)) for x in FLAP_X], **k)
    for x in FLAP_X:
        pair(seams, v, [(x, te_hinge(x)), (x, wing_te(x))], **k)
    for x in (FLAP_X[0], FLAP_X[2]):
        pair(seams, v, [(x, wing_le(x)), (x, lef_hinge(x))], **k)
    pair(seams, v, [(1.98, 1.35), (1.98, -5.0)], alpha=130)
    pair(tape, v, [(2.02, 0.6), (4.2, -1.55), (5.9, -3.2)], alpha=38)
    pair(tape, v, [(2.02, -2.2), (5.9, -3.45)], alpha=38)
    pair(tape, v, [(3.35, -0.05), (3.35, -4.0)], alpha=30)
    pair(seams, v, [(4.85, -1.15), (4.85, -3.8)], alpha=46)
    if top:
        # The radome's joint: a jagged edge.
        seams(v, [(x * fuse(7.6, 1), 7.60 + (0.10 if i % 2 else -0.02)) for i, x in enumerate(np.linspace(-1, 1, 9))], alpha=95)
        # Body joints, taped, their ends serrated.
        for y, half, n in ((3.35, 1.35, 5), (-1.75, 1.9, 7), (-4.95, 1.85, 7)):
            v.line(zigzag((-half, y), (half, y), n, 0.12), col=LINE, alpha=62, width=0.007, rivets=False)
        # The boundary layer's bleed panels on the intakes' shoulders: rows of short chevron slits.
        for s in (-1, 1):
            for r in range(6):
                for c in range(4):
                    x, y = 0.80 + c * 0.15 + 0.075 * (r % 2), 1.70 - r * 0.14
                    v.line([(s * (x - 0.055), y), (s * x, y + 0.035), (s * (x + 0.055), y)], col=(178, 178, 176), alpha=140, width=0.010, rivets=False)
            panel(v, [(s * 0.68, 1.92), (s * 1.36, 1.92), (s * 1.44, 1.3), (s * 1.36, 0.85), (s * 0.68, 0.85)], alpha=50)
            # Bypass and bleed doors, black inside a pale surround.
            panel(v, [(s * a, b) for a, b in hexagon(1.44, 1.76, 0.42, -0.42, 0.16)], fill=EDGE, fa=170, alpha=110)
            panel(v, [(s * a, b) for a, b in diamond(1.60, 0.05, 0.085, 0.17)], fill=BLACK, alpha=0)
            # Over the engines: the long pale panels, a black exit at their head.
            panel(v, [(s * 0.60, -2.30), (s * 0.95, -2.30), (s * 0.95, -4.55), (s * 0.60, -4.55)], fill=TAPE, fa=120, alpha=95)
            panel(v, [(s * a, b) for a, b in ((0.62, -1.98), (0.78, -1.86), (0.94, -1.98), (0.94, -2.16), (0.78, -2.28), (0.62, -2.16))], fill=(58, 46, 36), alpha=190)
            # The environmental system's slots by the canopy, tan absorber patches, the gun port's panel.
            panel(v, [(s * a, b) for a, b in ((0.60, 3.62), (0.82, 3.74), (0.92, 3.30), (0.80, 3.08), (0.66, 3.16))], fill=RAM, fa=190, alpha=90)
            panel(v, [(s * a, b) for a, b in diamond(0.98, 4.05, 0.075, 0.20)], fill=(70, 62, 48), alpha=150)
            panel(v, [(s * a, b) for a, b in ((1.32, 3.72), (1.42, 3.62), (1.62, 3.02), (1.52, 3.12))], fill=(52, 48, 42), alpha=150)
            panel(v, [(s * a, b) for a, b in ((2.42, 1.02), (2.78, 0.70), (2.78, 0.24), (2.42, 0.42))], fill=EDGE, fa=200, alpha=110)
            panel(v, [(s * a, b) for a, b in hexagon(1.02, 1.42, 2.62, 2.12, 0.12)], alpha=75, dots=0.04)
            panel(v, [(s * a, b) for a, b in hexagon(2.35, 3.05, -1.2, -2.2, 0.2)], alpha=52, dots=0.05)
            panel(v, [(s * a, b) for a, b in hexagon(1.15, 1.75, -2.4, -3.6, 0.2)], alpha=58, dots=0.05)
        # The refuelling receptacle's door and the marks that lead the boom to it.
        panel(v, hexagon(-0.21, 0.21, 1.02, 0.46, 0.13), fill=(112, 116, 118), fa=200, alpha=190)
        for s in (-1, 1):
            panel(v, [(s * 0.17, 1.17), (s * 0.31, 1.17), (s * 0.60, 1.98), (s * 0.38, 1.98)], fill=(196, 197, 194), fa=215, alpha=0)
            panel(v, [(s * 0.095, 1.17), (s * 0.16, 1.17), (s * 0.36, 1.98), (s * 0.22, 1.98)], fill=BLACK, fa=225, alpha=0)
        for y in (1.34, 1.56, 1.78):
            v.line([(-0.09, y), (0.09, y)], col=(196, 197, 194), alpha=210, width=0.028, rivets=False)
        panel(v, [(-0.36, 0.42), (0, 0.30), (0.36, 0.42), (0.30, 0.10), (0, 0.24), (-0.30, 0.10)], fill=(196, 197, 194), fa=200, alpha=0)
        panel(v, hexagon(-0.16, 0.16, 2.60, 2.28, 0.08), alpha=70)
        star_and_bar(v, (-4.35, -1.75), 0.42)
        for s in (-1, 1):
            v.pen.polygon([v.px(*p) for p in warning_triangle(s)], fill=(*STENCIL, 200))
    else:
        # The main bay: two pairs of doors, their ends serrated, meeting on the keel.
        for s in (-1, 1):
            panel(v, [(s * a, b) for a, b in saw(0.02, 0.76, 2.95, -1.05, 3, 0.13)], alpha=215, width=0.012)
            v.line([(s * 0.40, 2.95), (s * 0.40, -1.05)], alpha=120, width=0.007, rivets=False)
            # The engines' access doors, the hexagonal panels at the wing's root.
            panel(v, [(s * a, b) for a, b in saw(0.34, 1.26, -2.55, -4.75, 4, 0.11)], alpha=150, dots=0.05)
            panel(v, [(s * a, b) for a, b in hexagon(1.42, 2.02, -1.75, -2.75, 0.2)], alpha=110, dots=0.05)
            panel(v, [(s * a, b) for a, b in hexagon(2.08, 2.62, -0.65, -1.55, 0.18)], alpha=95, dots=0.05)
            # Ram air exits: black diamonds.
            panel(v, [(s * a, b) for a, b in diamond(0.42, -1.62, 0.125, 0.15)], fill=BLACK, alpha=0)
            panel(v, [(s * a, b) for a, b in diamond(0.36, -2.12, 0.085, 0.10)], fill=BLACK, alpha=0)
            panel(v, [(s * a, b) for a, b in diamond(4.05, -1.75, 0.06, 0.07)], fill=BLACK, alpha=0)
            panel(v, [(s * a, b) for a, b in ((2.42, 0.95), (2.78, 0.64), (2.78, 0.16), (2.42, 0.36))], fill=EDGE, fa=200, alpha=110)
            v.streak((s * 0.42, -1.78), 1.2, 0.8)
            v.streak((s * 0.36, -2.20), 1.0, 0.7)
        # The forebody's equipment bays each side of the nose wheel's.
        for s in (-1, 1):
            panel(v, [(s * a, b) for a, b in saw(0.26, 0.62, 6.65, 5.05, 1, 0.10)], alpha=120, dots=0.04)
        panel(v, hexagon(-0.18, 0.18, 7.45, 7.12, 0.07), alpha=110)
        v.line(zigzag((-0.55, 7.60), (0.55, 7.60), 4, 0.10), alpha=150, width=0.008, rivets=False)
        v.line(zigzag((-1.35, 3.30), (1.35, 3.30), 5, 0.12), alpha=80, width=0.007, rivets=False)
        v.line(zigzag((-1.5, -5.05), (1.5, -5.05), 6, 0.12), alpha=110, width=0.007, rivets=False)
        star_and_bar(v, (4.35, -1.75), 0.42)


def warning_triangle(s):
    """The ejection seat warning triangle on the forebody's shoulder, side s: its corners (x, y) from above."""
    return [(s * 0.62, 4.86), (s * 0.80, 4.86), (s * 0.71, 4.60)]


def lines_side(v):
    # The radome's jagged joint, the taped joint behind the cockpit, the last frame's.
    seams(v, [(7.60 + (0.09 if i % 2 else -0.02), z) for i, z in enumerate(np.linspace(-0.70, 0.46, 8))], alpha=110)
    v.line(zigzag((3.30, -0.98), (3.30, 0.14), 4, 0.09), alpha=75, width=0.007, rivets=False)
    v.line(zigzag((-4.95, -0.80), (-4.95, 0.44), 4, 0.09), alpha=95, width=0.007, rivets=False)
    # Forebody: equipment bays, the air data probe's plate, a black sensor window.
    panel(v, [(7.05, -0.16), (5.35, -0.14), (5.25, -0.30), (5.35, -0.60), (6.85, -0.56), (7.05, -0.38)], alpha=125, dots=0.04)
    panel(v, [(5.1, 0.13), (4.45, 0.19), (4.35, 0.33), (4.45, 0.47), (5.05, 0.45), (5.15, 0.30)], alpha=95, dots=0.035)
    panel(v, [(7.42, -0.42), (7.30, -0.34), (7.12, -0.38), (7.24, -0.47)], fill=BLACK, alpha=0)
    panel(v, [(8.0, -0.20), (7.86, -0.13), (7.74, -0.20), (7.86, -0.27)], alpha=110)
    # The side weapon bay: its long door pointed at both ends, split along its length, inside a wider frame.
    panel(v, [(2.95, -0.30), (2.80, -0.08), (0.20, -0.10), (0.02, -0.36), (0.20, -0.64), (2.80, -0.66), (2.95, -0.50)], alpha=165, width=0.010)
    panel(v, [(2.72, -0.36), (2.62, -0.19), (0.32, -0.21), (0.20, -0.37), (0.32, -0.54), (2.62, -0.56)], alpha=215, width=0.011)
    v.line([(2.72, -0.36), (0.20, -0.37)], alpha=170, width=0.008, rivets=False)
    panel(v, [(-1.45, -0.10), (-2.35, -0.12), (-2.52, -0.36), (-2.35, -0.56), (-1.45, -0.54), (-1.28, -0.32)], alpha=120, dots=0.05)
    panel(v, [(-2.75, -0.14), (-3.95, -0.16), (-4.12, -0.36), (-3.95, -0.52), (-2.75, -0.52), (-2.60, -0.34)], alpha=95, dots=0.05)
    # The fin: the rudder's gap, a taped spar.
    k = dict(alpha=225, width=0.014)
    seams(v, [fin(0.03, RUDDER_HINGE(0.03)), fin(1.0, RUDDER_HINGE(1.0))], **k)
    seams(v, [fin(0.03, RUDDER_HINGE(0.03)), fin(0.03, 1.0)], **k)
    tape(v, [fin(0.04, 0.40), fin(0.94, 0.33)], alpha=34)
    seams(v, [fin(0.045, 0.02), fin(0.045, RUDDER_HINGE(0.04))], alpha=90)
    # Markings: tail code and serial on the fin, the insignia and the pilot's step on the body.
    text(v, TAIL_CODE, (-4.35, 1.42), 0.50)
    text(v, SERIAL, (-4.33, 0.92), 0.16)  # (inner22 in pit18.wgsl knows where these two are)
    star_and_bar(v, (3.42, -0.40), 0.17)
    s = 1 if v.name == "right" else -1
    v.pen.polygon([v.px(y, skin_z(x, y)) for x, y in warning_triangle(s)], fill=(*STENCIL, 200))


def stencils(v, d, count):
    """Servicing stencils: too small to read, a few short dark dashes each."""
    rows, cols = np.nonzero(d > 0.12)
    for k in v.rng.choice(len(rows), count):
        x, y = cols[k] * SS, rows[k] * SS
        for row in range(v.rng.integers(1, 4)):
            x1 = x
            for _ in range(v.rng.integers(1, 4)):
                l = v.rng.uniform(0.04, 0.13) * PPM * SS
                v.pen.line([(x1, y + row * 2.6 * SS), (x1 + l, y + row * 2.6 * SS)], fill=(*STENCIL, 175), width=SS)
                x1 += l + 1.5 * SS


# ---------------------------------------------------------------- the coats
def reach(a, b, p0, p1):
    """Distance (m) of every point (a, b) from the line p0-p1."""
    d = np.array([p1[0] - p0[0], p1[1] - p0[1]], np.float32)
    t = np.clip(((a - p0[0]) * d[0] + (b - p0[1]) * d[1]) / (d @ d), 0, 1)
    return np.hypot(a - p0[0] - t * d[0], b - p0[1] - t * d[1])


def within(a, b, poly):
    """1 where (a, b) lies inside this convex outline."""
    n = len(poly)
    area = sum(poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1] for i in range(n))
    ok = np.ones(a.shape, bool)
    for i in range(n):
        (x0, y0), (x1, y1) = poly[i], poly[(i + 1) % n]
        ok &= ((x1 - x0) * (b - y0) - (y1 - y0) * (a - x0)) * np.sign(area) >= -0.03
    return ok


def border(a, b, poly, widths):
    """How far a point is into the band along this outline's edges, each edge with its own width (0: none): m, positive inside."""
    out = np.full(a.shape, -1.0, np.float32)
    for i, w in enumerate(widths):
        if w > 0:
            out = np.maximum(out, w - reach(a, b, poly[i], poly[(i + 1) % len(poly)]))
    return np.where(within(a, b, poly), out, -1.0)


def edges(v):
    """The flat grey edge treatments: m inside them, positive within."""
    a, b = v.a, v.b
    if v.flat:
        x = np.abs(a)
        out = border(x, b, WING, (0.0, 0.26, 0.27, 0.20, 0.0))
        lef = np.where((x > 1.95) & (x < WING_TIP), b - np.where(x < 5.95, lef_hinge(x), wing_le(x) - 0.35), -1.0)
        out = np.maximum(out, np.where(b < wing_le(x) + 0.05, lef, -1.0))
        for x0, x1 in zip(FLAP_X, FLAP_X[1:]):  # a border right round the flaperon and the aileron
            q = [(x0, te_hinge(x0)), (x1, te_hinge(x1)), (x1, wing_te(x1)), (x0, wing_te(x0))]
            out = np.maximum(out, border(x, b, q, (0.10, 0.13, 0.20, 0.13)))
        out = np.maximum(out, border(x, b, STAB, (0.27, 0.27, 0.25, 0.25, 0.0)))
        # The intakes' lips; the canopy's frame (under its glass the skin is not painted by this).
        if v.name == "top":
            out = np.maximum(out, np.where((x > 1.0) & (x < 1.95) & (b > 3.4), 0.13 - np.abs(4.80 - 0.90 * (x - 1.0) - b), -1.0))
            w = np.interp(b, [r[0] for r in CANOPY][::-1], [r[1] for r in CANOPY][::-1])
            out = np.maximum(out, np.where((b < 7.32) & (b > 4.19), (w + 0.03) - x, -1.0))
        else:
            out = np.maximum(out, np.where((x > 0.62) & (x < 1.6) & (b > 3.0), 0.14 - np.abs(4.02 - 0.72 * (x - 0.66) - b), -1.0))
        return out
    out = np.full(a.shape, -1.0, np.float32)
    q = [fin(0, 0), fin(1, 0), fin(1, 1), fin(0, 1)]
    out = np.maximum(out, border(a, b, q, (0.27, 0.20, 0.21, 0.0)))
    u = (b - 0.42) / 2.66
    line = -2.30 - 1.27 * u - (4.30 - 2.54 * u) * RUDDER_HINGE(u)
    out = np.maximum(out, np.where((u > 0.03) & (u < 1.02), 0.10 - np.abs(a - line), -1.0))
    # The intake's lip, down and back from the chine.
    lip = 4.20 + np.minimum(0.0, (b - 0.14)) * 0.55
    out = np.maximum(out, np.where((b < 0.16) & (b > -0.95), 0.13 - np.abs(lip - 0.13 - a), -1.0))
    sill = np.array([skin_z(r[1], r[0]) - 0.02 for r in CANOPY])
    z0 = np.interp(a, [r[0] for r in CANOPY][::-1], sill[::-1])
    return np.maximum(out, np.where((a < 7.32) & (a > 4.19), b - z0 + 0.01, -1.0))


def lattice(v):
    """Skins laid at different times, each its own shade by a hair: 0 mean."""
    rng = np.random.default_rng(SEED[v.name] + 60)
    across, along = (np.abs(v.a), v.b) if v.flat else (v.b, v.a)
    cell = np.floor(along / 1.15 + 0.35 * np.floor(across / 0.8)).astype(int) * 37 + np.floor(across / 0.8).astype(int) * 101
    if v.flat:
        cell = cell + (v.a > 0) * 7919
    return rng.normal(0, 1, 4096).astype(np.float32)[np.mod(cell, 4096)]


# ---------------------------------------------------------------- painting a view
def paint(name):
    v = View(name)
    a, b = v.a, v.b
    seed = SEED[name]
    patches = mirrored(TOP_PATCHES) if name == "top" else mirrored(BOTTOM_PATCHES) if name == "bottom" else SIDE_PATCHES
    tone = v.shape(patches, blur=0.13)
    # Soft, wandering edges to the patches.
    wander = 0.42 * (noise(v, 0.75, seed + 10) - 0.5) + 0.16 * (noise(v, 0.25, seed + 11) - 0.5)
    tone = smooth(0.33, 0.67, tone + wander * smooth(0.02, 0.25, tone) * smooth(1.0, 0.85, tone))
    rgb = mix(np.asarray(LIGHT, np.float32) * np.ones((v.h, v.w, 1), np.float32), DARK, tone)

    y = b if v.flat else a
    # Uneven coats: broad clouds, each skin's own shade, drawn out aft of the wing's thickest part.
    rgb *= (0.93 + 0.14 * noise(v, 1.5, seed + 30))[..., None]
    rgb *= (0.965 + 0.07 * noise(v, 0.42, seed + 32, stretch=1.8))[..., None]
    rgb *= (1 + 0.013 * lattice(v))[..., None]
    rgb *= (0.985 + 0.03 * noise(v, 0.05, seed + 31, stretch=14.0))[..., None]

    # The radome's own flat grey.
    ragged = 7.60 + 0.05 * np.sign(np.sin((np.abs(a) if v.flat else b) * 24.0))
    rgb = mix(rgb, RADOME, smooth(-0.004, 0.004, y - ragged))

    # The edge treatments, with a fine dark line where they end.
    e = edges(v)
    flat_ = np.asarray(EDGE, np.float32) * (0.955 + 0.09 * noise(v, 0.6, seed + 34))[..., None]
    rgb = mix(rgb, flat_, smooth(-0.003, 0.003, e))
    rgb *= (1 - 0.34 * np.exp(-(e / 0.007) ** 2))[..., None]

    # The body's end round the nozzles: heat has turned it straw and blue.
    across = np.abs(a) if v.flat else np.full_like(a, 0.6)
    hot = smooth(-5.45, -5.95, y + 0.10 * np.cos(across * 9.0)) * smooth(1.42, 1.34, across) * smooth(-6.12, -6.05, y)
    if not v.flat:
        hot = hot * smooth(0.34, 0.26, b) * 0.4
    streak = noise(v, 0.05, seed + 20, stretch=22.0)
    metal = mix(np.asarray(STRAW, np.float32) * np.ones((v.h, v.w, 1), np.float32), BLUE, smooth(0.4, 0.7, noise(v, 0.3, seed + 21))) * (0.8 + 0.35 * streak)[..., None]
    rgb = mix(rgb, metal, hot * 0.75)

    # Streaks: from the hinges, the drains and vents, aft of the engine bay's doors.
    lines = lines_flat if v.flat else lines_side
    lines(v)
    if v.flat:
        for sg in (-1, 1):
            for x in v.rng.uniform(2.35, 5.9, 16):
                v.streak((sg * x, te_hinge(x)), v.rng.uniform(0.15, 0.5), v.rng.uniform(0.2, 0.6))
        for _ in range(34 if name == "bottom" else 12):
            v.streak((v.rng.uniform(-1.4, 1.4), v.rng.uniform(-4.6, 0.5)), v.rng.uniform(0.4, 1.6), v.rng.uniform(0.2, 0.6))
    run = np.asarray(v.run.filter(ImageFilter.GaussianBlur(2.6))).astype(np.float32) / 255
    rgb *= 1 - run[..., None] * np.asarray((0.20, 0.21, 0.225), np.float32)
    # Underneath, aft: a film of oil and soot drawn out along the engine bays.
    if name == "bottom":
        film = smooth(-1.6, -3.4, y) * smooth(1.45, 1.0, np.abs(a)) * (0.35 + 0.9 * noise(v, 0.16, seed + 36, stretch=9.0))
        rgb *= (1 - 0.20 * np.clip(film, 0, 1))[..., None]
    stencils(v, v.inside(0.2), 60 if v.flat else 30)

    # The model's own hollows and creases, softly, from the guide.
    g = Image.fromarray((np.where(v.mask, v.guide, v.guide[v.mask].mean()) * 255).astype(np.uint8))
    blur = lambda r: np.maximum(np.asarray(g.filter(ImageFilter.GaussianBlur(r))).astype(np.float32) / 255, 0.05)
    rgb *= np.clip(blur(1) / blur(6), 0.90, 1.01)[..., None]

    art = np.asarray(v.art.resize((v.w, v.h), Image.LANCZOS)).astype(np.float32)
    al = art[..., 3:] / 255
    rgb = rgb * (1 - al) + art[..., :3] * al
    # A little grime gathered along the lines; the screws' heads.
    soft = np.asarray(v.art.getchannel("A").resize((v.w, v.h), Image.LANCZOS).filter(ImageFilter.GaussianBlur(3.5))).astype(np.float32) / 255
    rgb *= (1 - 0.10 * soft)[..., None]
    rgb *= (1 - 0.34 * np.clip(v.riv * 1.5, 0, 1))[..., None]

    out = np.where(v.mask[..., None], np.clip(rgb, 0, 255), 255).astype(np.uint8)
    Image.fromarray(out).save(os.path.join(SRC, name + ".png"))
    print(f"painted {name}: {v.w}x{v.h}")


# ---------------------------------------------------------------- the bake (as fa18_paint.py)
def spread(rgb, ok):
    """Fill the unpainted pixels from the painted ones round them: averages over ever larger squares, the finest that has any paint."""
    c, w = rgb.astype(np.float32) * ok[..., None], ok.astype(np.float32)
    levels = [(c, w)]
    while min(w.shape) > 2:
        h, k = (w.shape[0] + 1) // 2, (w.shape[1] + 1) // 2
        pad = ((0, h * 2 - w.shape[0]), (0, k * 2 - w.shape[1]))
        c = np.pad(c, (*pad, (0, 0))).reshape(h, 2, k, 2, 3).sum((1, 3))
        w = np.pad(w, pad).reshape(h, 2, k, 2).sum((1, 3))
        levels.append((c, w))
    fill = levels[-1][0] / np.maximum(levels[-1][1], 1e-6)[..., None]
    for c, w in levels[-2::-1]:
        up = fill.repeat(2, 0).repeat(2, 1)[: w.shape[0], : w.shape[1]]
        fill = np.where(w[..., None] > 0, c / np.maximum(w, 1e-6)[..., None], up)
    return fill


def layer(view):
    mask = Image.open(os.path.join(SRC, view + "_mask.png")).convert("L")
    pic = Image.open(os.path.join(SRC, view + ".png")).convert("RGB")
    if pic.size != mask.size:
        pic = pic.resize(mask.size, Image.LANCZOS)
    rgb = np.asarray(pic)
    # Painted: inside the silhouette (less a few pixels, where the picture's
    # own edge may fall short of the model's) and not the white of the background.
    inside = np.asarray(mask.filter(ImageFilter.MinFilter(7))) > 128
    ok = inside & (rgb.min(axis=2) < 236)
    out = Image.fromarray(np.clip(spread(rgb, ok), 0, 255).astype(np.uint8))
    print(f"{view}: {pic.size[0]}x{pic.size[1]}, {ok.mean() * 100:.0f}% painted")
    return out


VIEWS = ("top", "bottom", "side", "right")
if not BAKE_ONLY:
    for name in VIEWS:
        paint(name)
top, bottom, side, right = (layer(n) for n in VIEWS)
# Nose up, like the other two: the left side turned, the right side mirrored and turned the same way.
side = side.transpose(Image.Transpose.ROTATE_270)
right = right.transpose(Image.Transpose.FLIP_LEFT_RIGHT).transpose(Image.Transpose.ROTATE_270)
assert top.size == bottom.size == side.size == right.size, (top.size, bottom.size, side.size, right.size)
w, h = top.size
atlas = Image.new("RGB", (w * 4, h))
for k, im in enumerate((top, bottom, side, right)):
    atlas.paste(im, (w * k, 0))
atlas.save(OUT, quality=92, subsampling=0)
print("wrote", OUT, atlas.size, os.path.getsize(OUT), "bytes")
