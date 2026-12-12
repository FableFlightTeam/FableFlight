# Paints the Airbus A350-900 and bakes its paint into assets/a350_paint.jpg (plain Python, with Pillow, NumPy and SciPy):
#
#   python assets/blender/a350_paint.py [--bake-only] [<dir of pictures>] [<out.jpg>]
#
# As the G650's (g650_paint.py, whose machinery this is): the paint is
# pictures of the aircraft, from straight above, from straight below, from its
# left side and from its right side (assets/blender/a350_paint/top.png,
# bottom.png, side.png, right.png), which the game projects back onto the skin
# (plane.wgsl, `hornet_paint`); and each side again seeing only the body and
# what is close to it (side_body.png, right_body.png: a350.py `body_x`), which
# the game uses there instead. Seen whole from a side, the outer wing, the
# nacelles and the outer tailplane stand in front of the fuselage, and the
# wing's and the tailplane's root fillets and the skin behind them face
# sideways too: from the whole side picture they would take the wing's and
# the nacelles' paint. They are painted here, by rule, over the guides that
#
#   blender -b assets/blender/a350.blend --python assets/blender/a350.py -- <scratch dir> --export-only --guides assets/blender/a350_paint
#
# renders (<view>_guide.png, <view>_mask.png, <view>_geo.npz: where on the
# aircraft each pixel is): a pixel's colour comes from where on the aircraft it
# is, so the livery and the panel lines meet across the views.
#
# The livery is FICTIONAL: Orivante, the made-up airline the game's 747 and
# G650 also fly for (no real carrier's name, colours or emblem): a white
# fuselage over a light grey belly, light grey wings, the deep teal fin with
# a coral wave sweeping across it, teal nacelles, the airline's name ahead of
# the wing, and the black mask round the flight deck's six windows that
# almost every A350 wears (drawn by the game, plane.wgsl `mask350`, not
# painted here). QX-ORV is no country's registration (Q is no country's
# prefix).
#
# A picture's pixel is 31 mm of aircraft (68.4 m in 2200 pixels). The skin is
# CFRP: large panels joined at the fuselage's section breaks (the radome's
# ring, the joins ahead of the wing box and behind it, ahead of door 2 and of
# the tail cone) and along longitudinal lap joints (above the window belt,
# along the floor line, either side of the keel and the crown), with rows of
# flush titanium fasteners along them and round the doors, drawn as faint
# dotted lines; no dense rivet fields, except on the aluminium nose round the
# flight deck, the belly fairing's panels, the nacelles' fan cowls and the
# slats. The wing shows its spar lines and the fuel tanks' access panels.
#
# The pictures can be touched up or replaced in any paint program:
# --bake-only then bakes them as they stand. (The background is magenta: keep
# it so, the bake leaves out what is that colour or outside the masks.)
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
BAKE_ONLY = "--bake-only" in sys.argv
SUFFIX = ""
SRC = ARGS[0] if ARGS else os.path.join(HERE, "a350_paint")
# The pictures, in the order the game's paint sheet holds them (a350/mod.rs `PAINT`, views: 6).
VIEWS = ("top", "bottom", "side", "right", "side_body", "right_body")
OUT = ARGS[1] if len(ARGS) > 1 else os.path.join(os.path.dirname(HERE), "a350_paint.jpg")

# The frames (as a350.py): drawing station d (m behind the radome's tip),
# height h (m above the ground); Blender: y forward, z up, origin at the CG.
CG_D, CG_H = 30.93, 5.00


def Y(d):
    return CG_D - d


def Z(h):
    return h - CG_H


# The rectangles the pictures cover (GUIDE_* in a350.py): metres across and
# fore and aft, the station and height at their middle, pixels per metre.
SPAN, LEN, MID_Y, MID_Z = 66.0, 68.4, Y(33.4), Z(8.6)
GUIDE_PX = 2200
PX = GUIDE_PX / LEN

# ---------------------------------------------------------------- the livery (sRGB)
WHITE = (246, 247, 245)
BELLY = (200, 203, 207)        # the belly, under a soft line
WING = (186, 190, 196)         # the wings and tailplane, Airbus's light grey
TEAL = (10, 82, 88)            # Orivante's teal: the fin, the nacelles, the titles
CORAL = (228, 112, 76)         # the wave on the fin, the nacelles' ring
METAL = (168, 172, 178)        # the slats and the leading edges
STEEL, STRAW, SOOT = (110, 106, 100), (150, 128, 92), (52, 50, 48)
WINDOW = (34, 40, 50)
DOOR_LINE = (122, 126, 132)
GRIME = (96, 90, 80)
REGISTRATION = "QX-ORV"        # (made up: Q is no country's prefix)
REG_AT = (55.6, 7.15, 0.55)    # on the rear fuselage under the fin: station, height of its middle, letter height
WING_REG = (17.0, 33.5, 2.0)   # |x|, station, letter height: under the left wing
TITLE = "ORIVANTE"
TITLE_AT = (14.6, 7.10, 1.05)  # ahead of the wing, above the windows
BELLY_LINE = ((0.0, 3.85), (3.0, 3.70), (8.0, 3.70), (48.0, 3.70), (52.0, 4.15), (56.0, 4.90), (60.0, 5.70), (66.0, 6.60))
# The doors (the AC): the passenger doors' middles, their outline (clear 1.07
# x 1.93 m in a 1.26 m cut-out: drawn 1.12 x 2.02), the cargo doors (d from,
# to; h from, to) and which side.
PAX_DOORS = (6.82, 18.86, 37.93, 52.55)
DOOR_W, DOOR_H0, DOOR_H1 = 1.12, 5.10, 7.12
CARGO = (((10.23, 13.13, 2.95, 5.20), 1), ((45.88, 48.73, 3.05, 5.25), 1), ((49.52, 50.46, 3.55, 4.40), -1))
# The cabin windows (a350.py): their middles, height and size.
WIN_H, WIN_SIZE, WIN_PITCH = 5.95, (0.28, 0.42), 0.63


def win_row(d0, d1):
    n = int((d1 - d0) / WIN_PITCH) + 1
    off = d0 + ((d1 - d0) - (n - 1) * WIN_PITCH) / 2
    return [off + WIN_PITCH * k for k in range(n)]


WIN_D = win_row(7.95, 17.95) + win_row(19.85, 37.05) + win_row(38.80, 51.75) + win_row(53.45, 54.20)

# ---------------------------------------------------------------- the structure under the paint (as a350.py)
WING_LE = [(0.0, 20.1), (2.98, 22.4), (7.75, 26.0), (10.2, 27.7), (29.5, 41.4)]
WING_TE = [(0.0, 35.9), (10.2, 35.9), (29.5, 43.8)]
W_X1 = 29.5
SECTION_JOINS = (1.40, 10.40, 17.90, 21.00, 42.80, 54.20, 58.00)   # the fuselage's section breaks (estimates)
NOSE_FRAMES = tuple(np.round(np.arange(1.95, 10.40, 0.533 * 3), 3))  # the aluminium nose's skin joints, every third frame
FUSE_MID = ((0.0, 4.02), (1.4, 4.22), (3.0, 4.58), (5.0, 4.98), (8.0, 5.30), (11.0, 5.39), (46.0, 5.40), (50.0, 5.60), (54.0, 6.00), (58.0, 6.33), (62.0, 6.52), (65.26, 6.70))
LONG_JOINTS = (6.78, 4.78)          # the window belt's lap joint and the floor line's (heights on the sides)
KEEL_X, CROWN_X = 1.15, 1.30        # the keel's and the crown's panels' edges (|x|)
WING_SPARS = (0.14, 0.62)
FIN_SPARS = (0.15, 0.62)
STAB_SPARS = (0.15, 0.62)
SEAM, RIVET_PITCH = 0.030, 0.13
SEAM_DARK, RIVET_DARK, SEAM_DIRT = (0.06, 0.09), (0.020, 0.040), (0.012, 0.025)
NOSE_BAY = (0.72, 1.55, 6.00)       # |x|, d from, to
MAIN_BAY = (0.12, 2.62, 31.55, 35.05)
NAC_X, NAC_H = 10.50, 2.75
FIN = ((7.84, 54.48, 62.27), (17.26, 63.57, 66.61))


def pl(table, x):
    t = np.asarray(table, np.float32)
    return np.interp(x, t[:, 0], t[:, 1]).astype(np.float32)


def wing_le(x):
    return pl(WING_LE, x)


def wing_te(x):
    return pl(WING_TE, x)


def fin_main_le(h):
    return FIN[0][1] + (h - FIN[0][0]) * (FIN[1][1] - FIN[0][1]) / (FIN[1][0] - FIN[0][0])


def fin_le(h):
    return np.minimum(fin_main_le(h), 52.60 + (h - 8.38) * 4.84)


def fin_te(h):
    return FIN[0][2] + (h - FIN[0][0]) * (FIN[1][2] - FIN[0][2]) / (FIN[1][0] - FIN[0][0])



# ---------------------------------------------------------------- a picture's geometry
# ---------------------------------------------------------------- a picture's geometry
class View:
    """One guide: for each pixel, the point of the model it shows (x, y, z), the
    surface's normal there, and what it is a picture of."""

    def __init__(self, name):
        self.name = name
        self.base = name.split("_")[0]  # a body view is seen as its side's
        g = np.load(os.path.join(SRC, name + "_geo.npz"))
        self.ok = g["piece"] < 255
        h, w = self.ok.shape
        i, j = np.meshgrid((np.arange(w, dtype=np.float32) + 0.5 - w / 2) / PX, (h / 2 - np.arange(h, dtype=np.float32) - 0.5) / PX)
        depth = np.nan_to_num(g["depth"].astype(np.float32))
        if name in ("top", "bottom"):
            pos = np.stack([i if name == "top" else -i, MID_Y + j, depth], -1)
        else:
            pos = np.stack([depth, MID_Y + (-i if self.base == "side" else i), MID_Z + j], -1)
        pos *= self.ok[..., None]
        self.x, self.y, self.z = pos[..., 0], pos[..., 1], pos[..., 2]
        nrm = g["nrm"].astype(np.float32) / 127.0
        self.nx, self.ny, self.nz = nrm[..., 0], nrm[..., 1], nrm[..., 2]
        self.pos = pos
        pieces, mats = [str(s) for s in g["pieces"]], [str(s) for s in g["mats"]]
        self.piece_id = g["piece"]
        self._piece = lambda test: np.isin(g["piece"], [k for k, n in enumerate(pieces) if test(n)])
        self._mat = lambda *names: np.isin(g["mat"], [mats.index(n) for n in names if n in mats])
        self.h, self.w = self.ok.shape
        guide = np.asarray(Image.open(os.path.join(SRC, name + "_guide.png")).convert("L"), np.float32) / 255.0
        self.shade = guide / np.median(guide[self.ok])

    def piece(self, *words):
        return self._piece(lambda n: any(w in n for w in words))

    def mat(self, *names):
        return self._mat(*names)

    def px(self, a, b):
        """The pixel of a point of the picture's plane: (x, station) seen from above
        or below, (station, height) seen from a side."""
        if self.name == "top":
            return self.w / 2 + a * PX, self.h / 2 - (b - MID_Y) * PX
        if self.name == "bottom":
            return self.w / 2 - a * PX, self.h / 2 - (b - MID_Y) * PX
        s = -1.0 if self.base == "side" else 1.0  # the left side is seen nose to the left
        return self.w / 2 + s * (a - MID_Y) * PX, self.h / 2 - (b - MID_Z) * PX


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def noise(pos, size, seed, n=18):
    """Smooth noise over the model, about -2..2 (unit variance): waves of random
    direction, `size` metres long along each axis."""
    rng = np.random.default_rng(seed)
    k = rng.normal(size=(n, 3))
    k = k / np.linalg.norm(k, axis=1)[:, None] * rng.uniform(0.6, 1.5, (n, 1)) * 2 * np.pi / np.asarray(size, np.float32)
    phase = rng.uniform(0, 2 * np.pi, n)
    out = np.zeros(pos.shape[:2], np.float32)
    for ki, p in zip(k.astype(np.float32), phase):
        out += np.cos(pos @ ki + p)
    return out * np.sqrt(2.0 / n)


def mix(a, b, t):
    return a + (np.asarray(b, np.float32) - a) * t[..., None]


def line(d, w=SEAM):
    """1 on a line, falling to 0 `w` metres from it; d the distance from it."""
    return 1.0 - smoothstep(w * 0.45, w, np.abs(d))


def lines_at(v, stations, w=SEAM):
    out = np.zeros(v.shape, np.float32)
    for s in stations:
        out = np.maximum(out, line(v - s, w))
    return out


def blur(a, r):
    return np.asarray(Image.fromarray(np.clip(a * 255, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r)), np.float32) / 255.0


def interp(x, table):
    t = np.asarray(table, np.float32)
    return np.interp(x, t[:, 0], t[:, 1]).astype(np.float32)


# ---------------------------------------------------------------- lettering and what is drawn on a sheet
# Capitals: strokes on a grid 4 wide and 6 high.
GLYPHS = {
    "A": [[(0, 0), (2, 6), (4, 0)], [(0.8, 2.1), (3.2, 2.1)]],
    "C": [[(4, 4.9), (3, 6), (1.2, 6), (0, 4.8), (0, 1.2), (1.2, 0), (3, 0), (4, 1.1)]],
    "D": [[(0, 0), (0, 6), (2.6, 6), (4, 4.6), (4, 1.4), (2.6, 0), (0, 0)]],
    "E": [[(4, 6), (0, 6), (0, 0), (4, 0)], [(0, 3.1), (3, 3.1)]],
    "F": [[(4, 6), (0, 6), (0, 0)], [(0, 3.1), (3, 3.1)]],
    "G": [[(4, 4.9), (3, 6), (1.2, 6), (0, 4.8), (0, 1.2), (1.2, 0), (3, 0), (4, 1.2), (4, 2.8), (2.2, 2.8)]],
    "I": [[(2, 0), (2, 6)]],
    "L": [[(0, 6), (0, 0), (4, 0)]],
    "N": [[(0, 0), (0, 6), (4, 0), (4, 6)]],
    "O": [[(1.2, 0), (3, 0), (4, 1.2), (4, 4.8), (3, 6), (1.2, 6), (0, 4.8), (0, 1.2), (1.2, 0)]],
    "Q": [[(1.2, 0), (3, 0), (4, 1.2), (4, 4.8), (3, 6), (1.2, 6), (0, 4.8), (0, 1.2), (1.2, 0)], [(2.4, 1.6), (4.2, -0.4)]],
    "R": [[(0, 0), (0, 6), (3, 6), (4, 5), (4, 4), (3, 3), (0, 3)], [(2.2, 3), (4, 0)]],
    "S": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 4), (1, 3), (3, 3), (4, 2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "T": [[(0, 6), (4, 6)], [(2, 6), (2, 0)]],
    "X": [[(0, 0), (4, 6)], [(0, 6), (4, 0)]],
    "-": [[(0.8, 3), (3.2, 3)]],
}
SS = 6  # sheets are drawn this many times too big and scaled down, for clean edges


class Sheet:
    """Something painted over the white: drawn `SS` times too big on a picture
    `w` by `h` pixels; `at(a, b)` is the pixel of a point given in metres."""

    def __init__(self, w, h, at):
        self.w, self.h, self.at = w, h, at
        self.im = Image.new("RGBA", (w * SS, h * SS), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def p(self, a, b):
        x, y = self.at(a, b)
        return x * SS, y * SS

    def text(self, s, a, b, height, colour, lean=0.0, weight=1.0, pitch=5.4):
        """Letters `height` m tall centred on (a, b), reading left to right in the
        picture; `lean`: how far their tops lean to the right (italics)."""
        cx, cy = self.p(a, b)
        u = height * PX * SS / 6.0
        # Each letter takes its own width (an I is narrow), with `pitch` - 4 between them.
        ext = [(min(g[0] for st in GLYPHS[ch] for g in st), max(g[0] for st in GLYPHS[ch] for g in st)) for ch in s]
        starts = np.cumsum([0.0] + [hi - lo + pitch - 4 for lo, hi in ext])
        x0 = cx - (starts[-1] - (pitch - 4)) * u / 2
        wd = max(int(round(weight * u)), 1)
        for k, ch in enumerate(s):
            for stroke in GLYPHS[ch]:
                pts = [(x0 + (starts[k] - ext[k][0] + gx + lean * (gy - 3)) * u, cy + (3 - gy) * u) for gx, gy in stroke]
                self.d.line(pts, fill=colour + (255,), width=wd, joint="curve")
                for q in pts:  # round the ends and the corners
                    self.d.ellipse([q[0] - wd / 2, q[1] - wd / 2, q[0] + wd / 2, q[1] + wd / 2], fill=colour + (255,))

    def rrect(self, a0, a1, b0, b1, r, fill=None, outline=None, width=0.03):
        p0, p1 = self.p(a0, b0), self.p(a1, b1)
        box = [min(p0[0], p1[0]), min(p0[1], p1[1]), max(p0[0], p1[0]), max(p0[1], p1[1])]
        self.d.rounded_rectangle(box, radius=r * PX * SS, fill=fill and fill + (255,), outline=outline and outline + (255,), width=max(int(round(width * PX * SS)), 1))

    def polygon(self, pts, colour):
        self.d.polygon([self.p(*q) for q in pts], fill=colour + (255,))

    def oval(self, a, b, ra, rb, colour):
        cx, cy = self.p(a, b)
        A, B = ra * PX * SS, rb * PX * SS
        self.d.ellipse([cx - A, cy - B, cx + A, cy + B], fill=colour + (255,))

    def ring(self, a, b, r, width, colour):
        cx, cy = self.p(a, b)
        R = r * PX * SS
        self.d.ellipse([cx - R, cy - R, cx + R, cy + R], outline=colour + (255,), width=max(int(round(width * PX * SS)), 1))

    def path(self, pts, width, colour, alpha=255):
        self.d.line([self.p(*q) for q in pts], fill=colour + (alpha,), width=max(int(round(width * PX * SS)), 1), joint="curve")

    def streak(self, a, b, length, width, colour, alpha):
        """A stain run back along the airflow from (a, b), fading out."""
        n = 12
        for k in range(n):
            t0, t1 = k / n, (k + 1) / n
            self.path([(a, b - length * t0), (a, b - length * t1)], width * (1 + 1.5 * t0), colour, int(alpha * (1 - t0) ** 1.5))

    def array(self, soft=0.0):
        im = self.im.filter(ImageFilter.GaussianBlur(soft * SS)) if soft else self.im
        return np.asarray(im.resize((self.w, self.h), Image.LANCZOS), np.float32)


def view_sheet(v):
    return Sheet(v.w, v.h, v.px)


def over(rgb, a, where):
    return mix(rgb, a[..., :3], a[..., 3] / 255.0 * where)


# The fuselage's sides and the nacelles, one sheet for each side: laid out by
# station (the nose to the left on the left side's, to the right on the right
# side's) and height, at the pictures' own scale.
SIDE_TOP, SIDE_BOTTOM = Z(18.0), Z(0.0)
SIDE_W, SIDE_H = GUIDE_PX, int(round((SIDE_TOP - SIDE_BOTTOM) * PX))


def look_up(sheet, y, z, s):
    """The side sheet's paint at station y, height z (s as side_sheet)."""
    fx = np.clip(SIDE_W / 2 + s * (y - MID_Y) * PX - 0.5, 0, SIDE_W - 1.001)
    fy = np.clip((SIDE_TOP - z) * PX - 0.5, 0, SIDE_H - 1.001)
    x0, y0 = fx.astype(np.int32), fy.astype(np.int32)
    tx, ty = (fx - x0)[..., None], (fy - y0)[..., None]
    return (sheet[y0, x0] * (1 - tx) + sheet[y0, x0 + 1] * tx) * (1 - ty) + (sheet[y0 + 1, x0] * (1 - tx) + sheet[y0 + 1, x0 + 1] * tx) * ty


# ---------------------------------------------------------------- skin panels (as f4_paint.py, at this picture's scale)
def hashf(*ks, seed=0):
    """A number 0..1 for each set of whole numbers, the same every time."""
    h = np.full(np.shape(ks[0]), (seed * 0x9E3779B1 + 0x85EBCA6B) & 0xFFFFFFFF, np.uint32)
    for k in ks:
        h ^= np.asarray(k).astype(np.int64).astype(np.uint32)
        h *= np.uint32(0x9E3779B1)
        h ^= h >> np.uint32(15)
        h *= np.uint32(0x85EBCA6B)
        h ^= h >> np.uint32(13)
    return h.astype(np.float32) / 4294967295.0


def dots(along):
    """Fasteners along a row: on for a pixel and a half every RIVET_PITCH metres."""
    return (np.mod(along, RIVET_PITCH) < 0.05).astype(np.float32)



GLYPHS["V"] = [[(0, 6), (2, 0), (4, 6)]]


def box_d(a, b, box, r=0.12):
    """Distance outside a round-cornered rectangle (a from, to; b from, to); negative inside."""
    a0, a1, b0, b1 = box
    qa = np.abs(a - (a0 + a1) / 2) - abs(a1 - a0) / 2 + r
    qb = np.abs(b - (b0 + b1) / 2) - abs(b1 - b0) / 2 + r
    return np.hypot(np.maximum(qa, 0), np.maximum(qb, 0)) + np.minimum(np.maximum(qa, qb), 0) - r


def side_sheet(s):
    """What is drawn on one side (s = -1 the left, 1 the right): windows, doors, titles, the registration."""
    k = Sheet(SIDE_W, SIDE_H, lambda y, z: (SIDE_W / 2 + s * (y - MID_Y) * PX, (SIDE_TOP - z) * PX))
    rx, rz = WIN_SIZE[0] / 2, WIN_SIZE[1] / 2
    for d in WIN_D:
        y, z = Y(d), Z(WIN_H)
        k.rrect(Y(d - rx - 0.035), Y(d + rx + 0.035), Z(WIN_H - rz - 0.035), Z(WIN_H + rz + 0.035), 0.15, fill=(214, 216, 219))
        k.rrect(Y(d - rx), Y(d + rx), Z(WIN_H - rz), Z(WIN_H + rz), 0.12, fill=WINDOW)
    for d in PAX_DOORS:
        k.rrect(Y(d - DOOR_W / 2), Y(d + DOOR_W / 2), Z(DOOR_H0), Z(DOOR_H1), 0.20, outline=DOOR_LINE, width=0.028)
        # the door's window, its handle's recess, the slide's girt bar flap
        k.rrect(Y(d - 0.14), Y(d + 0.14), Z(WIN_H - 0.20), Z(WIN_H + 0.20), 0.10, fill=WINDOW)
        k.rrect(Y(d - 0.20), Y(d + 0.20), Z(5.62), Z(5.72), 0.03, outline=DOOR_LINE, width=0.015)
        k.rrect(Y(d - 0.06), Y(d + 0.06), Z(DOOR_H1 - 0.28), Z(DOOR_H1 - 0.12), 0.02, outline=DOOR_LINE, width=0.012)
    for (d0, d1, h0, h1), side in CARGO:
        if side == s:
            k.rrect(Y(d0), Y(d1), Z(h0), Z(h1), 0.10, outline=DOOR_LINE, width=0.026)
            k.rrect(Y((d0 + d1) / 2 - 0.25), Y((d0 + d1) / 2 + 0.25), Z(h0 + 0.20), Z(h0 + 0.32), 0.03, outline=DOOR_LINE, width=0.015)
    # The airline's name, ahead of the wing; the registration under the fin.
    d, h, ht = TITLE_AT
    k.text(TITLE, Y(d), Z(h), ht, TEAL, weight=1.05, pitch=5.8)
    d, h, ht = REG_AT
    k.text(REGISTRATION, Y(d), Z(h), ht, (40, 44, 52), weight=0.9)
    # Small print: the static ports' red rings under the flight deck, the
    # avionics bay's access panel, the APU's access doors and intake.
    for d in (4.40, 4.60):
        k.oval(Y(d), Z(5.05), 0.04, 0.04, (180, 40, 36))
        k.oval(Y(d), Z(5.05), 0.025, 0.025, (200, 200, 200))
    k.rrect(Y(59.4), Y(62.4), Z(5.35), Z(6.35), 0.10, outline=DOOR_LINE, width=0.022)
    if s > 0:
        k.rrect(Y(60.2), Y(61.0), Z(6.85), Z(7.15), 0.06, fill=(70, 72, 76))
    return k.array()


# ---------------------------------------------------------------- the mask round the flight deck's windows
def mask_tree(views):
    """The glass of the six windows, as points in 3D, from every view."""
    pts = []
    for v in views:
        g = v.piece("windshield")
        pts.append(v.pos[g])
    pts = np.concatenate(pts)
    print(f"mask: {len(pts)} points of glass")
    return cKDTree(pts)


def in_mask(v, tree):
    """Is the skin here inside the black surround (0..1, soft at its edge)?"""
    d = CG_D - v.y
    h = v.z + CG_H
    near = v.ok & (d > 1.4) & (d < 4.8) & (h > 5.3) & (h < 7.6) & ~v.piece("windshield")
    out = np.zeros(v.ok.shape, np.float32)
    idx = np.nonzero(near)
    if not len(idx[0]):
        return out
    q = v.pos[idx]
    dist, _ = tree.query(q, distance_upper_bound=0.6)
    dist = np.minimum(dist, 0.6).astype(np.float32)
    dq, hq, xq = CG_D - q[:, 1], q[:, 2] + CG_H, np.abs(q[:, 0])
    # 13 cm round the windows (the posts between them filled), a little
    # more over the centre post (the mask's top peaks there), the lower edge
    # dipping under the windshield.
    reach = 0.13 + 0.07 * np.clip(1 - xq / 0.45, 0, 1) * (hq > 6.5) + 0.04 * (hq < 6.0) * (xq < 1.1)
    m = np.clip((reach - dist) / 0.012 + 0.5, 0, 1)
    # Its aft end: swept up and back into a point behind the aft lateral window.
    tip = np.zeros_like(m)
    poly = np.array([(3.84, 6.05), (4.06, 6.16), (4.52, 7.08), (4.10, 7.13), (3.94, 7.06)], np.float32)
    inside = np.zeros(len(dq), bool)
    j = len(poly) - 1
    for i in range(len(poly)):
        (xi, yi), (xj, yj) = poly[i], poly[j]
        cross = ((yi > hq) != (yj > hq)) & (dq < (xj - xi) * (hq - yi) / (yj - yi + 1e-9) + xi)
        inside ^= cross
        j = i
    tip[inside & (xq > 0.5)] = 1.0
    out[idx] = np.maximum(m, tip)
    return out


# ---------------------------------------------------------------- the paint
def paint(v, sheets, tree):
    sides = v.base in ("side", "right")
    rng = np.random.default_rng(("top", "bottom", "side", "right").index(v.base) + 1)

    def grain(r):
        g = blur(rng.random(v.ok.shape).astype(np.float32), r)
        return (g - g.mean()) / (g.std() + 1e-6)

    d = CG_D - v.y
    h = v.z + CG_H
    # (Seen from below, a gear well's roof stands for the door shut under it: paint it as the belly there.)
    h = np.where(v.mat("well") & (v.name == "bottom"), 2.2, h).astype(np.float32)
    body = v.piece("fuselage", "nose section", "radome", "tail cone", "door 1L")
    wing = v.piece("wing", "flap", "aileron", "spoiler", "slat", "droop")
    slat = v.piece("slat", "droop nose")
    fin = v.piece("fin", "rudder")
    stab = v.piece("stabiliser", "elevator")
    nacelle = v.piece("nacelle", "reverser")
    skin = v.mat("skin", "well", "door_in")
    ax = np.abs(v.x)
    left = (v.x < 0) if not sides else np.full(v.ok.shape, v.base == "side")
    mid = pl(FUSE_MID, d)

    rgb = np.empty(v.ok.shape + (3,), np.float32)
    rgb[:] = WHITE

    # ---- the livery: the grey belly under a soft line; the grey wings and tailplane.
    under = smoothstep(0.03, -0.03, h - pl(BELLY_LINE, d)) * body
    rgb = mix(rgb, BELLY, under)
    rgb = mix(rgb, WING, (wing | stab).astype(np.float32))
    # The fin: teal, the coral wave sweeping up across it, from low on its
    # leading edge to high on its trailing edge.
    ff = (d - fin_le(h)) / np.maximum(fin_te(h) - fin_le(h), 0.1)
    rgb = mix(rgb, TEAL, fin.astype(np.float32))
    wave = 10.2 + 5.2 * ff + 0.65 * np.sin(np.pi * 2.0 * ff)
    band = smoothstep(0.42, 0.36, np.abs(h - wave)) + smoothstep(0.14, 0.09, np.abs(h - (wave + 0.95 + 0.25 * ff)))
    rgb = mix(rgb, CORAL, np.clip(band, 0, 1) * fin * (ff > -0.02) * (ff < 1.02))
    # The nacelles: teal, a coral ring behind the lip.
    nd = d
    rgb = mix(rgb, TEAL, nacelle * skin * (nd > 22.0))
    rgb = mix(rgb, CORAL, nacelle * skin * line(nd - 22.85, 0.09))
    # Windows, doors, titles, the registration: from the side's own sheet.
    a = np.where(left[..., None], look_up(sheets[0], v.y, v.z, -1.0), look_up(sheets[1], v.y, v.z, 1.0))
    # (Not from above or below where the skin is seen edge on: there the top and
    # bottom pictures show the cabin windows' row along the fuselage's widest
    # line (the windows' glass too, below), and the skin itself hardly takes
    # paint from them, but the wing root's fillet under it, facing up, does.)
    edge_on = smoothstep(0.30, 0.45, np.abs(v.nz)).astype(np.float32) if not sides else 1.0
    rgb = over(rgb, a, body * skin * (np.abs(v.nz) < 0.92) * edge_on)
    # The registration under the left wing.
    k = view_sheet(v)
    if v.name == "bottom":
        k.text(REGISTRATION, -WING_REG[0], Y(WING_REG[1]), WING_REG[2], (40, 44, 52), weight=0.95)
    rgb = over(rgb, k.array(), wing * skin)
    # The mask round the flight deck's windows: the game draws it (plane.wgsl
    # `mask350`, crisp at any distance: at 31 mm a pixel, painted here, its
    # edge was a staircase). Here it only keeps the seams and fasteners off it.
    mk = in_mask(v, tree) * body

    # ---- bare metal and heat: the slats and the droop nose (aluminium), the fixed leading edges, the exhausts.
    le = wing_le(np.minimum(ax, W_X1))
    chord = np.maximum(wing_te(np.minimum(ax, W_X1)) - le, 0.5)
    xc = (d - le) / chord
    metal = np.clip(slat + wing * smoothstep(0.05, 0.02, xc) * (ax < W_X1), 0, 1)
    metal = np.maximum(metal, (fin | stab) * smoothstep(0.06, 0.03, np.where(fin, ff, (d - (57.18 + 0.762 * ax)) / np.maximum(6.21 - 0.3966 * ax, 0.5))))
    hot = v.mat("exhaust", "nozzle_in").astype(np.float32)
    rgb = mix(rgb, METAL, metal * 0.85)
    m = np.empty_like(rgb)
    m[:] = STEEL
    m = mix(m, STRAW, 0.4 * smoothstep(0.2, 0.9, noise(v.pos, (0.3, 1.5, 0.3), 31) * 0.3 + 0.5))
    rgb = mix(rgb, m, hot)
    rgb = mix(rgb, (150, 152, 156), v.mat("core").astype(np.float32))
    bare = np.clip(metal + hot, 0, 1)

    # ---- the structure showing through: seams and fastener rows
    seam = np.zeros(v.ok.shape, np.float32)
    rivet = np.zeros(v.ok.shape, np.float32)
    dots = lambda along, pitch=RIVET_PITCH: (np.mod(along, pitch) < 0.05).astype(np.float32)
    ang = np.arctan2(h - mid, ax)
    girth = np.maximum(np.hypot(v.x, h - mid), 0.3)
    # The fuselage: the section breaks, each with a fastener row either side of it.
    for j in SECTION_JOINS:
        w = 1.0 if j in (1.40, 58.00) else 0.75
        seam = np.maximum(seam, w * line(d - j) * body)
        rivet = np.maximum(rivet, line(np.abs(d - j) - 0.05, 0.022) * dots(ang * girth) * body * (j != 1.40))
    # The longitudinal lap joints: on the sides above the window belt and along the floor line; the keel's and the crown's panels.
    for hj in LONG_JOINTS:
        jl = line(h - hj) * (ax > 1.5) * body * (d > 10.4) * (d < 54.2)
        seam = np.maximum(seam, 0.7 * jl)
        rivet = np.maximum(rivet, line(np.abs(h - hj) - 0.05, 0.022) * dots(d) * (ax > 1.5) * body * (d > 10.4) * (d < 54.2))
    for xj, lo in ((KEEL_X, True), (CROWN_X, False)):
        sel = body * (d > 10.4) * (d < 54.2) * ((h < mid) if lo else (h > mid))
        seam = np.maximum(seam, 0.6 * line(ax - xj) * sel)
        rivet = np.maximum(rivet, line(np.abs(ax - xj) - 0.05, 0.022) * dots(d) * sel)
    # The aluminium nose: its skin joints at every third frame and a stringer
    # row or two, fastener rows along them, round the windows' frames.
    nose = body * (d > 1.45) * (d < 10.4)
    for f in NOSE_FRAMES:
        seam = np.maximum(seam, 0.45 * line(d - f) * nose)
        rivet = np.maximum(rivet, line(np.abs(d - f) - 0.04, 0.02) * dots(ang * girth, 0.10) * nose)
    for hj in (6.95, 4.85, 3.40):
        rivet = np.maximum(rivet, line(h - hj, 0.02) * dots(d, 0.10) * nose * (ax > 0.6))
    # The doors' surrounds: a doubler's fastener row 12 cm outside each outline.
    for dd in PAX_DOORS:
        bd = box_d(d, h, (dd - DOOR_W / 2, dd + DOOR_W / 2, DOOR_H0, DOOR_H1), 0.20)
        rivet = np.maximum(rivet, line(bd - 0.12, 0.02) * dots(d + h) * body * (ax > 2.0))
    for (d0, d1, h0, h1), sd in CARGO:
        bd = box_d(d, h, (d0, d1, h0, h1), 0.10)
        rivet = np.maximum(rivet, line(bd - 0.10, 0.02) * dots(d + h) * body * (ax > 1.5) * ((v.x > 0) == (sd > 0)))
    # The belly fairing: aluminium and composite panels on a frame, fastened all round.
    bf = body * (d > 20.5) * (d < 43.5) * (h < 3.6)
    for f in np.arange(21.2, 43.0, 1.25):
        seam = np.maximum(seam, 0.6 * line(d - f) * bf)
        rivet = np.maximum(rivet, line(np.abs(d - f) - 0.04, 0.02) * dots(v.x, 0.09) * bf)
    for xj in (0.0, 1.35, 2.35):
        seam = np.maximum(seam, 0.5 * line(ax - xj) * bf)
    # The escape hatch on the crown, right of the centreline; the avionics bay's door underneath.
    seam = np.maximum(seam, line(box_d(v.x, d, (0.05, 0.62, 3.85, 4.40), 0.06)) * body * (h > 7.0))
    seam = np.maximum(seam, line(box_d(v.x, d, (-0.35, 0.35, 6.25, 6.85), 0.05)) * body * (h < 3.0))
    # The nose gear well's and the main bays' doors' outlines underneath (their own joints show too).
    if v.name == "bottom":
        for box in ((-NOSE_BAY[0], NOSE_BAY[0], NOSE_BAY[1], NOSE_BAY[2]), (-MAIN_BAY[1], MAIN_BAY[1], MAIN_BAY[2], MAIN_BAY[3])):
            seam = np.maximum(seam, line(box_d(v.x, d, box, 0.06)))
        # The fuel tanks' access panels under the wing: ovals in a row behind the front spar.
        for x0 in np.arange(3.6, 27.5, 1.30):
            px_, pd = x0, wing_le(x0) + 0.24 * (wing_te(x0) - wing_le(x0))
            dd = np.hypot((ax - px_) / 0.24, (d - pd) / 0.36) - 1.0
            seam = np.maximum(seam, 0.7 * line(dd * 0.24) * wing)
            rivet = np.maximum(rivet, line(dd * 0.24 - 0.05, 0.02) * dots(np.arctan2(d - pd, ax - px_) * 0.3, 0.06) * wing)
    # The wing: its spars' fastener rows, the leading edge's joint; the tail's likewise.
    for s_ in WING_SPARS:
        rivet = np.maximum(rivet, line((xc - s_) * chord, 0.02) * dots(ax) * wing * (ax < W_X1))
        seam = np.maximum(seam, 0.35 * line((xc - s_) * chord) * wing * (ax < W_X1))
    for s_ in FIN_SPARS:
        rivet = np.maximum(rivet, line((ff - s_) * (fin_te(h) - fin_le(h)), 0.02) * dots(h) * fin)
    sxc = (d - (57.18 + 0.762 * ax)) / np.maximum(6.21 - 0.3966 * ax, 0.5)
    for s_ in STAB_SPARS:
        rivet = np.maximum(rivet, line((sxc - s_) * np.maximum(6.21 - 0.3966 * ax, 0.5), 0.02) * dots(ax) * stab)
    # The slats' and the leading edges' fasteners (aluminium).
    rivet = np.maximum(rivet, slat * line(xc * chord - 0.06, 0.02) * dots(ax, 0.08))
    # The nacelles: the lip's joint and the fan cowls' (their hinge line along the top, latches along the bottom).
    nang = np.arctan2(h - NAC_H, ax - NAC_X)
    seam = np.maximum(seam, nacelle * (0.8 * line(nd - 22.36) + 0.6 * line(nd - 24.70) + 0.8 * line(nd - 26.29)))
    seam = np.maximum(seam, 0.7 * nacelle * (nd > 22.36) * (nd < 26.29) * line((nang + np.pi / 2) * 1.95))
    rivet = np.maximum(rivet, nacelle * line(np.abs(nd - 22.36) - 0.05, 0.02) * dots(nang * 1.95, 0.08))
    # Where two pieces meet (the control surfaces, the doors, the reversers' sleeves).
    joint = np.zeros(v.ok.shape, np.float32)
    depth = v.z if not sides else v.x
    for axis in (0, 1):
        jd = (np.roll(v.piece_id, 1, axis) != v.piece_id) & v.ok & np.roll(v.ok, 1, axis) & (np.abs(np.roll(depth, 1, axis) - depth) < 0.25)
        joint = np.maximum(joint, jd.astype(np.float32))
    seam = np.maximum(seam, np.clip(blur(joint, 0.6) * 1.6, 0, 1))
    not_skin = v.mat("glass", "frame", "inlet", "rubber", "exhaust", "nozzle_in", "steel", "strut", "hub", "lip", "fan", "spinner", "cascade", "core")
    seam = np.clip(seam, 0, 1) * ~not_skin * (1 - 0.7 * mk)
    rivet = np.clip(rivet, 0, 1) * ~not_skin * (1 - seam) * (1 - mk)

    # ---- weathering (an airliner's, kept fairly clean)
    fade = noise(v.pos, (6.0, 9.0, 4.0), 11)
    low = np.clip(-v.nz, 0, 1)
    rgb *= (1.0 + 0.008 * fade + 0.006 * noise(v.pos, (0.8, 0.8, 0.8), 13))[..., None]
    rgb *= (1.0 + 0.005 * grain(0.8) + 0.005 * grain(3.0))[..., None]
    streaks = smoothstep(0.6, 1.9, noise(v.pos, (0.40, 14.0, 0.40), 14) + 0.5 * noise(v.pos, (6.0, 18.0, 6.0), 15))
    rgb = mix(rgb, GRIME, streaks * (0.012 + 0.07 * low))
    # Soot behind the nacelles' exhausts, on the pylons' aft fairings and under the wing behind them.
    soot = 0.35 * smoothstep(28.0, 30.5, d) * smoothstep(31.5, 30.5, d) * smoothstep(1.2, 0.3, np.abs(ax - NAC_X)) * v.piece("nacelle") * (v.nz < 0.2) * (0.6 + 0.4 * noise(v.pos, (0.3, 2.0, 0.3), 21))
    soot = np.maximum(soot, 0.25 * body * smoothstep(63.5, 65.26, d))
    rgb = mix(rgb, SOOT, np.clip(soot, 0, 0.45))
    # Hydraulic fluid streaks back from the main bays.
    if v.name == "bottom":
        ks = view_sheet(v)
        srng = np.random.default_rng(7)
        for _ in range(26):
            a_ = srng.choice([-1, 1]) * srng.uniform(0.2, 2.5)
            ks.streak(a_, Y(srng.uniform(34.8, 35.3)), srng.uniform(1.5, 6.0), srng.uniform(0.04, 0.09), (86, 74, 56), srng.uniform(30, 70))
        rgb = over(rgb, ks.array(soft=1.0), skin.astype(np.float32))

    # Seams and fasteners: dark lines (the game takes them to lie below the skin round them).
    grime = blur(seam, 2.0)
    rgb *= (1.0 - (SEAM_DIRT[0] + SEAM_DIRT[1] * low) * np.clip(grime * 2.0, 0, 1))[..., None]
    rgb *= (1.0 - (RIVET_DARK[0] + RIVET_DARK[1] * np.maximum(bare, low)) * rivet)[..., None]
    rgb *= (1.0 - (SEAM_DARK[0] + SEAM_DARK[1] * np.maximum(bare, low)) * seam)[..., None]

    rgb = mix(rgb, (34, 38, 44), v.mat("glass") * edge_on)
    rgb = mix(rgb, (28, 29, 31), v.mat("frame", "inlet", "rubber", "cascade").astype(np.float32))
    rgb *= (np.clip(v.shade, 0.6, 1.15) ** 0.08)[..., None]
    rgb = np.clip(rgb, 0, 250)
    rgb[~v.ok] = (255, 0, 255)
    Image.fromarray(rgb.astype(np.uint8)).save(os.path.join(SRC, v.name + SUFFIX + ".png"), optimize=True)
    print(f"painted {v.name}")



# ---------------------------------------------------------------- the bake (as fa18_paint.py)
def spread(rgb, ok, rounds=128):
    """Grow the painted pixels outward, a pixel a round, over the ones that are not."""
    rgb = rgb.astype(np.float32) * ok[..., None]
    ok = ok.astype(np.float32)
    for _ in range(rounds):
        s = np.zeros_like(rgb)
        n = np.zeros_like(ok)
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy or dx:
                    s += np.roll(rgb, (dy, dx), (0, 1))
                    n += np.roll(ok, (dy, dx), (0, 1))
        grow = (ok == 0) & (n > 0)
        if not grow.any():
            break
        rgb[grow] = s[grow] / n[grow][:, None]
        ok[grow] = 1
    rgb[ok == 0] = rgb[ok > 0].mean(0)
    return rgb


def layer(view):
    mask = Image.open(os.path.join(SRC, view + "_mask.png")).convert("L")
    paint_ = Image.open(os.path.join(SRC, view + SUFFIX + ".png")).convert("RGB")
    if paint_.size != mask.size:
        paint_ = paint_.resize(mask.size, Image.LANCZOS)
    rgb = np.asarray(paint_)
    # Painted: inside the silhouette, less a pixel (where the picture's own edge
    # may fall short of the model's), and not the background's magenta (which
    # also shows through the gaps at the hinges).
    ok = (np.asarray(mask.filter(ImageFilter.MinFilter(3))) > 128) & ~((rgb[..., 0] > 240) & (rgb[..., 1] < 40) & (rgb[..., 2] > 240))
    out = Image.fromarray(np.clip(spread(rgb, ok), 0, 255).astype(np.uint8))
    print(f"{view}: {paint_.size[0]}x{paint_.size[1]}, {ok.mean() * 100:.0f}% painted")
    return out




if not BAKE_ONLY:
    for name in VIEWS:
        for kind, mode in (("guide", "L"), ("mask", "1")):  # as Blender wrote them: pack them
            path = os.path.join(SRC, f"{name}_{kind}.png")
            im = Image.open(path)
            if kind == "mask" and name.endswith("_body"):
                # (A body view's silhouette: what its geometry pass saw, which
                # follows body_x; Blender's render of it only stops at its widest.)
                Image.fromarray(np.load(os.path.join(SRC, name + "_geo.npz"))["piece"] < 255).convert("1").save(path, optimize=True)
            elif im.mode != mode:
                im.convert("L").point(lambda c: c if kind == "guide" else 255 * (c > 127)).convert(mode).save(path, optimize=True)
    sheets = (side_sheet(-1.0), side_sheet(1.0))
    views = [View(name) for name in VIEWS]
    tree = mask_tree(views)
    for v in views:
        paint(v, sheets, tree)
tiles = []
for name in VIEWS:
    im = layer(name)
    # Nose up like the other two, height running left to right in both: the left
    # side is seen nose to the left, the right side nose to the right.
    if name.startswith("side"):
        im = im.transpose(Image.Transpose.ROTATE_270)
    elif name.startswith("right"):
        im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT).transpose(Image.Transpose.ROTATE_270)
    tiles.append(im)
assert len({im.size for im in tiles}) == 1, [im.size for im in tiles]
w, h = tiles[0].size
atlas = Image.new("RGB", (w * len(tiles), h))
for k, im in enumerate(tiles):
    atlas.paste(im, (w * k, 0))
atlas.save(OUT, quality=90, subsampling=0)
print("wrote", OUT, atlas.size, os.path.getsize(OUT), "bytes")
