# Paints the Phantom's skin: assets/f4_paint.jpg (plain Python, with Pillow and NumPy):
#
#   python assets/blender/f4_paint.py [<out.jpg>] [--model <f4.bin.gz>] [--views <dir>]
#
# The paint is four pictures of the aircraft, side by side, each nose up: from
# above, from below, from its left and from its right. The game projects them
# back onto the skin (plane.wgsl, `hornet_paint`, layers 3 to 6), so they must
# line up with the model: this script draws the exported model itself
# (assets/f4.bin.gz) into each view, so that it knows which point of which
# piece every pixel shows, and paints by where on the aircraft that is. The
# camouflage, the panel lines and the bare metal so meet across the views.
# Export the model first (f4.py), then run this. --views also saves the four
# pictures by themselves. (The pictures and guides in assets/blender/f4_paint/
# belong to an earlier paint of an earlier model; nothing reads them now.)
#
# The scheme is the USAF's Southeast Asia camouflage: tan (FS 30219) and two
# greens (FS 34102, FS 34079) over light grey (FS 36622), sprayed freehand with
# soft edges, a gloss black radome, bare titanium and steel round and behind the
# jet pipes and on the inner stabilators. The FS numbers are as modellers' forums
# give them (seen only as a search listing: forum.finescale.com/t/f-4-phantom-colors-sea/217426);
# neither the technical order nor a colour standard was consulted, so all the
# sRGB values below are estimates by eye. How the bands lie, where the metal
# starts, its colours, the corrugated heat shield and its big washers, the
# strips and the doors follow photographs of F-4Es at
# https://www.net-maquettes.com/pictures/mcdonnell-douglas-f-4-phantom-ii/ ;
# the bands' exact outlines, the panels and all stencils are estimates too. The
# tail code and serial are made up. The wings carry the star only (upper left,
# lower right) and no USAF: believed right for this scheme, not verified.
#
# Over the scheme goes what makes it a used aircraft: the skin cut into panels
# along its frames, spars and ribs with a row of fasteners inside every seam,
# access panels and stencilling; paint chalked and faded panel by panel,
# touched-up patches, a little chipping, thin streaks aft of what leaks, gun
# gas and jet soot. The game takes the darker lines to lie below the skin round
# them (plane.wgsl), so the seams and fasteners are relief there, not only ink.
import gzip
import os
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))


def option(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


OUT = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else os.path.join(os.path.dirname(HERE), "f4_paint.jpg")
MODEL = option("--model", os.path.join(os.path.dirname(HERE), "f4.bin.gz"))
VIEWS = option("--views", None)

# The rectangles the pictures cover (the same as the Hornet's: Paint in
# src/aircraft/f4/mod.rs): metres across and fore and aft, the station and
# height at their middle; and the size of each picture.
SPAN, LEN, MID_Y, MID_Z = 13.2, 19.8, 0.4, 1.0
W, H = 1536, 2304
PX = H / LEN

# ---------------------------------------------------------------- the scheme (sRGB, all estimates; metres, Blender frame: x right, y forward, z up)
TAN = (165, 132, 100)        # FS 30219
GREEN = (88, 98, 66)         # FS 34102
DARK_GREEN = (56, 67, 54)    # FS 34079
GREY = (190, 192, 184)       # FS 36622, underneath
BLACK = (24, 24, 26)         # radome, anti-glare panel
METAL = (158, 155, 148)      # bare titanium and steel: the inner stabilators, the boom
BURNT = (96, 89, 82)         # the heat shields just behind the jet pipes
STRAW, BLUED, SOOT = (150, 126, 92), (92, 96, 112), (34, 32, 31)
GLASS, FRAME = (34, 38, 40), (26, 27, 28)
INSIGNIA_BLUE, INSIGNIA_WHITE, INSIGNIA_RED = (27, 40, 68), (226, 226, 220), (150, 34, 38)
WARNING_RED = (168, 36, 34)
WALKWAY = (48, 48, 46)

CAMO_SEED = 4
# The bands of the pattern, painted over the medium green: strokes through these
# points (x right, y forward, z up, metres), so wide each side. Tan first, then dark green.
TAN_BANDS = (
    (((0.45, 7.95, -0.45), (0.50, 7.10, -0.25), (0.55, 6.10, 0.05)), 0.46),
    (((0.60, 5.40, 0.25), (0.60, 4.70, 0.75), (0.10, 4.30, 1.35)), 0.42),
    (((-0.45, 7.60, 0.05), (-0.50, 6.60, 0.30), (-0.60, 5.75, 0.10), (-0.70, 4.75, -0.50)), 0.44),
    (((-1.45, 1.70, -0.10), (-1.10, 1.15, 0.65), (-0.20, 0.70, 1.28), (0.75, 0.05, 0.85)), 0.52),
    (((1.45, -1.35, -0.55), (1.35, -2.30, 0.00), (1.00, -3.60, 0.65), (0.45, -4.70, 1.00), (0.05, -5.60, 1.55), (0.0, -6.15, 1.95)), 0.46),
    (((-1.40, -2.55, -0.60), (-1.20, -3.40, 0.05), (-0.75, -4.50, 0.70), (-0.30, -5.60, 0.95)), 0.44),
    (((0.0, -8.75, 1.10), (0.0, -8.55, 1.90)), 0.34),
    (((1.55, 2.10, -0.75), (2.35, 0.85, -0.75), (2.95, 0.25, -0.75)), 0.50),
    (((3.55, -1.90, -0.75), (4.35, -2.40, -0.70), (5.15, -2.35, -0.55)), 0.48),
    (((-1.50, 0.10, -0.75), (-2.05, -1.20, -0.75), (-2.60, -2.70, -0.75)), 0.55),
    (((-4.10, -0.55, -0.75), (-4.75, -1.90, -0.60), (-5.55, -2.90, -0.45)), 0.46),
    (((1.75, -8.25, -0.10), (2.55, -8.60, -0.45)), 0.30),
    (((-1.45, -8.70, 0.05), (-1.80, -8.05, -0.10)), 0.32),
)
DARK_BANDS = (
    (((0.15, 7.60, 0.35), (0.05, 6.70, 0.55), (-0.25, 5.90, 0.75)), 0.26),
    (((1.40, 3.70, 0.45), (1.40, 2.60, 0.25), (1.42, 1.60, 0.30), (0.80, 1.75, 0.90), (0.20, 2.10, 1.35)), 0.50),
    (((-1.40, 3.55, -0.45), (-1.40, 2.85, 0.10), (-0.95, 2.70, 0.75)), 0.46),
    (((-1.45, -0.80, 0.45), (-0.80, -1.60, 0.90), (0.0, -2.20, 1.20), (0.75, -2.55, 0.95)), 0.46),
    (((1.45, -4.40, -0.45), (1.25, -4.60, 0.05)), 0.30),
    (((0.0, -7.50, 2.75), (0.0, -8.30, 2.55), (0.0, -9.10, 2.35)), 0.36),
    (((0.0, -6.50, 1.05), (0.0, -7.40, 1.25), (0.0, -8.00, 1.05)), 0.34),
    (((1.95, -1.90, -0.70), (2.90, -1.10, -0.70), (3.90, -0.65, -0.75)), 0.46),
    (((5.10, -3.60, -0.50), (5.70, -3.30, -0.40)), 0.36),
    (((-2.00, 1.45, -0.75), (-2.90, 0.45, -0.75), (-3.40, -0.70, -0.75)), 0.44),
    (((-3.55, -2.60, -0.75), (-4.55, -3.10, -0.65)), 0.42),
    (((-2.20, -8.85, -0.25), (-2.60, -8.70, -0.40)), 0.30),
)
CAMO_FEATHER = 0.045         # half the width of the sprayed edge
DEMARCATION = -0.50          # height where the grey starts on the fuselage, and how much it waves
DEMARCATION_WAVE = 0.07

TAIL_CODE, SERIAL = "XF", "65-999"            # (made up)
FIN_CODE = (-7.02, 1.62, 0.48)                # station, height of its middle, letter height (clear of the formation light strip)
FIN_SERIAL = (-7.02, 1.22, 0.17)
FUSELAGE_STAR = (-0.15, 0.06, 0.29)            # station, height, the star's radius
WING_STAR_TOP = (-3.00, -1.95, 0.36)          # x, station, radius: upper left wing
WING_STAR_BOTTOM = (3.30, -1.95, 0.40)        # lower right wing
INTAKE_STRIPE, TURBINE_STRIPE = 5.02, -2.45   # stations of the red warning stripes round the fuselage
SEAT_TRIANGLES = ((5.32, 0.40), (3.62, 0.50))  # station, height: under each cockpit's sill
WALKWAY_BOX = (1.46, 2.05, 1.00, -2.30)       # x from, to; station from, to (each wing root)

# ---------------------------------------------------------------- the structure under the paint
# What the panel lines and fastener rows follow. Each surface is cut into skin
# panels: seams that run its whole length (the fuselage's frames by station;
# the spars of the wing and tail by chord fraction), and between each pair of
# them the seams that cross, at places of their own in every bay (PANEL_SEED:
# another number, another aircraft's panels), so no two bays are cut alike.
FRAMES = (8.10, 7.55, 7.20, 6.85, 6.50, 6.20, 5.80, 5.40, 5.00, 4.60, 4.20, 3.80, 3.40, 3.00, 2.60, 2.20, 1.80, 1.30, 0.80, 0.30,
          -0.10, -0.50, -0.95, -1.40, -1.80, -2.15, -2.45, -2.80, -3.20, -3.70, -4.20, -4.66, -5.00, -5.50, -6.00, -6.50, -7.00, -7.50, -8.00, -8.50, -8.95)
WING_SPARS, WING_FOLD = (0.12, 0.25, 0.44, 0.63, 0.82), 4.05
STAB_SPARS = (0.12, 0.35, 0.62, 0.85)
FIN_SPARS, FIN_CAP = (0.10, 0.28, 0.52, 0.775), 2.72   # (the rudder hinges at 0.775; the fin's cap is a dielectric panel)
PANEL_SEED = 21
# How far apart the crossing seams are: round the fuselage (m of girth), along the wing, the stabilator and up the fin (m).
PANEL_PITCH = (0.46, 0.58, 0.40, 0.36)
RIVET_PITCH, RIVET_INSET = 0.052, 0.024   # fasteners along every seam: 6 pixels apart, this far in from the seam

# Things with a place of their own (m, Blender frame). On the fuselage's sides:
# station from, to; height from, to. Underneath and on top: |x| from, to;
# station from, to.
SIDE_PANELS = ((7.75, 7.35, -0.50, -0.20), (6.95, 6.60, -0.45, -0.05), (6.05, 5.45, -0.30, 0.10), (4.95, 4.55, -0.55, -0.15), (3.10, 2.30, -0.45, 0.05),
               (1.60, 1.00, -0.50, -0.25), (0.40, -0.30, 0.20, 0.50), (-0.80, -1.50, -0.45, 0.00), (-2.00, -2.35, 0.25, 0.60), (-2.75, -3.30, -0.50, 0.10),
               (-4.40, -4.90, 0.50, 0.80), (-5.60, -6.20, 0.50, 0.78), (-7.00, -7.50, 0.55, 0.78))
BELLY_PANELS = ((0.08, 0.34, 8.10, 6.30), (0.0, 0.25, 5.60, 4.90), (0.30, 0.80, 3.60, 2.70), (2.70, 3.30, -0.60, -1.30), (3.00, 3.80, -1.90, -2.60), (4.30, 4.90, -2.20, -2.90),
                (1.50, 2.30, 1.10, 0.20), (0.0, 0.12, 1.20, -0.60), (1.95, 2.30, 0.55, -1.00), (3.15, 3.40, -1.20, -2.20))
TOP_PANELS = ((0.0, 0.20, 2.10, 0.90), (0.0, 0.22, -0.40, -1.60), (2.70, 3.50, 0.10, -0.60), (4.30, 4.95, -2.30, -2.95), (1.45, 2.40, 1.20, 0.40))
GUN_BAY = (0.19, 0.40, 7.95, 6.70)                               # the gun bay's doors, either side of the fairing under the nose
GUN_MUZZLE = 8.74                                                # station of the muzzle: gun gas soots the belly behind it
SPARROW_WELLS = ((0.34, 0.56, 3.90, 0.30), (0.50, 0.72, -0.30, -3.50))  # the four missile recesses under the fuselage
ENGINE_DOORS = ((0.76, 1.26, 0.20, -1.35), (0.76, 1.22, -1.40, -3.05))  # engine bay doors: the oil and hydraulic leaks start here
AUX_AIR_DOORS = (0.08, 0.42, -0.95, -1.55)                       # auxiliary air doors on the belly
RAMP_HOLES = (4.22, 3.70)                                        # the intake ramps' boundary-layer bleed holes (stations)
BLEED_LOUVRES = (3.36, 2.86)                                     # and the louvres the bled air leaves by, on top of and under each duct
SPOILERS = (1.90, 3.90, 0.63, 0.80)                              # upper wing: span stations, chord fractions
WHEEL_BULGE = (1.97, -0.80, 0.63)                               # the bulge over each main wheel: x, station, radius
FILLERS = ((0.0, 1.55, 0.065), (0.0, 0.15, 0.065), (0.0, -1.35, 0.065), (2.55, -0.95, 0.055), (3.45, -1.75, 0.055))  # fuel fillers on top: |x|, station, radius
RECEPTACLE = (0.0, 0.13, 0.75, 0.05)                             # the air refuelling receptacle's door on the spine
RESCUE = (5.85, 0.16)                                            # station, height of the rescue arrow under the front canopy
DATA_BLOCK = (5.55, -0.05)                                       # and of the stencilled data block (left side only, clear of the nose art)
CHIP = (150, 152, 149)                                           # paint chipped to the metal, and to its primer
PRIMER = (120, 126, 78)
RESCUE_YELLOW = (190, 160, 40)
FUEL_RED = (150, 40, 36)
GRIME = (44, 38, 30)
NOSE_ART = (7.82, -0.66)                 # the nose art: station of its forward edge, height of its bottom (left side only)
NOSE_ART_NAME = "SMOKIN' SUE"             # (made up: for the trail a pair of J79s leaves)
NOSE_ART_MISSIONS = 14                   # bombs painted for sorties flown
ART_SKIN, ART_SHADE, ART_LINE = (226, 172, 138), (188, 126, 100), (46, 26, 22)
ART_SUIT, ART_SUIT_LIGHT, ART_HAIR, ART_HAIR_LIGHT = (184, 30, 34), (226, 86, 76), (196, 120, 34), (232, 176, 70)
ART_RIBBON, ART_LETTER, ART_BOMB = (222, 206, 160), (120, 22, 26), (214, 180, 52)
ART_SIZE = (1.86, 0.92)                  # metres: along the fuselage, and up it
ART_SS = 12                              # the art is drawn this many times too big and scaled down


# ---------------------------------------------------------------- a picture's geometry
# Pieces that hang in front of the skin: only their own painted faces are drawn (the gear's doors, down as they are modelled).
HIDDEN = ("leg", "wheel", "fork", "door", "afterburner")
# How the exporter's materials (f4.py MATS: game id, pattern, extra) read here.
KINDS = {(15, 17): "skin", (3, 0): "steel", (11, 0): "exhaust", (7, 0): "glass", (4, 0): "rubber", (10, 0): "inlet", (8, 0): "slime", (15, 0): "satin", (0, 0): "satin", (17, 0): "plume"}


def load(path):
    """The exported model: per piece, its name, vertices (x right, y forward, z up), normals, material, colour, triangles."""
    d = gzip.open(path).read()
    n = struct.unpack_from("<I", d, 8)[0]
    o, out = 12, []
    for _ in range(n):
        k = struct.unpack_from("<I", d, o)[0]
        name = d[o + 4:o + 4 + k].decode()
        o += 4 + k + 28
        nv = struct.unpack_from("<I", d, o)[0]
        v = np.frombuffer(d, np.float32, nv * 13, o + 4).reshape(nv, 13)
        o += 4 + nv * 52
        ni = struct.unpack_from("<I", d, o)[0]
        t = np.frombuffer(d, np.uint32, ni, o + 4).reshape(-1, 3)
        o += 4 + ni * 4
        out.append((name, np.stack([v[:, 0], -v[:, 2], v[:, 1]], 1), np.stack([v[:, 3], -v[:, 5], v[:, 4]], 1), v[:, 6:], t))
    return out


PARTS = load(MODEL)


class View:
    """One view, nose as in the game's picture turned upright: for each pixel, the
    point of the model it shows (x, y, z), the surface's normal there, and which
    piece and material it is."""

    def __init__(self, name):
        self.name = name
        flat = name in ("top", "bottom")
        self.w, self.h = (W, H) if flat else (H, W)
        w, h = self.w, self.h
        near = np.full((h, w), -1e9, np.float32)
        pos, nrm = np.zeros((h, w, 3), np.float32), np.zeros((h, w, 3), np.float32)
        self.piece_id = np.full((h, w), 255, np.uint8)
        mat = np.full((h, w), 255, np.uint8)
        self.pieces = [p[0] for p in PARTS]
        self.kinds = sorted(set(KINDS.values()) | {"radome"})
        for k, (piece, p, nn, a, tri) in enumerate(PARTS):
            if flat:
                u, v = self.px(p[:, 0], p[:, 1])
                depth = p[:, 2] if name == "top" else -p[:, 2]
            else:
                u, v = self.px(p[:, 1], p[:, 2])
                depth = p[:, 0] if name == "right" else -p[:, 0]
            kind = np.array([self.kinds.index("radome" if (int(r[3] + 0.5), int(r[4] + 0.5)) == (15, 17) and r[0] < 0.03 and "radome" in piece else KINDS.get((int(r[3] + 0.5), int(r[4] + 0.5)), "satin")) for r in a[tri[:, 0]]], np.uint8)
            if any(q in piece for q in HIDDEN):
                keep = (kind == self.kinds.index("skin")) & (not flat)
                tri, kind = tri[keep], kind[keep]
                if not len(tri):
                    continue
            q = np.stack([u, v], 1)[tri]
            lo, hi = np.floor(q.min(1) - 0.5).astype(int), np.ceil(q.max(1) + 0.5).astype(int)
            e = (q[:, 1, 0] - q[:, 0, 0]) * (q[:, 2, 1] - q[:, 0, 1]) - (q[:, 2, 0] - q[:, 0, 0]) * (q[:, 1, 1] - q[:, 0, 1])
            for t in np.nonzero(np.abs(e) > 1e-7)[0]:
                x0, y0, x1, y1 = max(lo[t, 0], 0), max(lo[t, 1], 0), min(hi[t, 0], w), min(hi[t, 1], h)
                if x1 <= x0 or y1 <= y0:
                    continue
                (ax, ay), (bx, by), (cx, cy) = q[t]
                gx, gy = np.arange(x0, x1) + 0.5, (np.arange(y0, y1) + 0.5)[:, None]
                b1 = ((gx - ax) * (cy - ay) - (gy - ay) * (cx - ax)) / e[t]
                b2 = ((gy - ay) * (bx - ax) - (gx - ax) * (by - ay)) / e[t]
                b0 = 1 - b1 - b2
                i = tri[t]
                z = b0 * depth[i[0]] + b1 * depth[i[1]] + b2 * depth[i[2]]
                on = (b0 > -1e-4) & (b1 > -1e-4) & (b2 > -1e-4) & (z > near[y0:y1, x0:x1])
                if not on.any():
                    continue
                near[y0:y1, x0:x1][on] = z[on]
                b = np.stack([b0[on], b1[on], b2[on]], 1).astype(np.float32)
                pos[y0:y1, x0:x1][on] = b @ p[i]
                nrm[y0:y1, x0:x1][on] = b @ nn[i]
                self.piece_id[y0:y1, x0:x1][on] = k
                mat[y0:y1, x0:x1][on] = kind[t]
        self.ok = self.piece_id < 255
        nrm /= np.maximum(np.linalg.norm(nrm, axis=2), 1e-6)[..., None]
        self.x, self.y, self.z = pos[..., 0], pos[..., 1], pos[..., 2]
        self.nx, self.ny, self.nz = nrm[..., 0], nrm[..., 1], nrm[..., 2]
        self.pos = pos
        self._m = mat

    def piece(self, *words):
        return np.isin(self.piece_id, [k for k, n in enumerate(self.pieces) if any(w in n for w in words)])

    def mat(self, *names):
        return np.isin(self._m, [self.kinds.index(n) for n in names if n in self.kinds])

    def px(self, a, b):
        """The pixel of a point of the picture's plane: (x, station) seen from above
        or below, (station, height) seen from a side."""
        if self.name == "top":
            return self.w / 2 + a * PX, self.h / 2 - (b - MID_Y) * PX
        if self.name == "bottom":
            return self.w / 2 - a * PX, self.h / 2 - (b - MID_Y) * PX
        s = -1.0 if self.name == "side" else 1.0  # the left side is seen nose to the left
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


def bands(pos, strokes, wander):
    """How far each point is outside the nearest of these strokes (negative within): points, radius."""
    out = np.full(pos.shape[:2], 1e3, np.float32)
    for pts, r in strokes:
        for a, b in zip(pts, pts[1:]):
            a, ab = np.asarray(a, np.float32), np.asarray(b, np.float32) - np.asarray(a, np.float32)
            q = pos - a
            t = np.clip(q @ ab / (ab @ ab), 0, 1)
            out = np.minimum(out, np.linalg.norm(q - t[..., None] * ab, axis=2) - r)
    return out + wander


def metal_at(v):
    """Where the skin is bare metal: the end of the body round the jet pipes, the
    boom under a line that climbs aft, the inner stabilators (as metal4 in pit18.wgsl)."""
    ax = np.abs(v.x)
    line_ = 0.16 + 0.62 * smoothstep(-4.9, -7.0, v.y)
    boom = v.piece("tail cone") * smoothstep(-4.685, -4.70, v.y) * smoothstep(line_ + 0.012, line_ - 0.012, v.z) * smoothstep(-8.80, -8.78, v.y)
    return np.maximum(boom, v.piece("stabilator") * smoothstep(1.262, 1.250, ax))


def line(d, w=0.0085):
    """1 on a line, falling to 0 `w` metres from it; d the distance from it."""
    return 1.0 - smoothstep(w * 0.45, w, np.abs(d))


def lines_at(v, stations, w=0.0085):
    out = np.zeros(v.shape, np.float32)
    for s in stations:
        out = np.maximum(out, line(v - s, w))
    return out


def blur(a, r):
    return np.asarray(Image.fromarray(np.clip(a * 255, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r)), np.float32) / 255.0


# ---------------------------------------------------------------- lettering and insignia
# Block capitals as the USAF stencilled them: strokes on a grid 4 wide and 6 high.
GLYPHS = {
    "U": [[(0, 6), (0, 1), (1, 0), (3, 0), (4, 1), (4, 6)]],
    "S": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 4), (1, 3), (3, 3), (4, 2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "A": [[(0, 0), (0, 4.4), (1.2, 6), (2.8, 6), (4, 4.4), (4, 0)], [(0, 2.3), (4, 2.3)]],
    "F": [[(0, 0), (0, 6), (4, 6)], [(0, 3.2), (3, 3.2)]],
    "X": [[(0, 0), (4, 6)], [(0, 6), (4, 0)]],
    "0": [[(1, 0), (3, 0), (4, 1), (4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0)]],
    "1": [[(1, 5), (2, 6), (2, 0)], [(1, 0), (3, 0)]],
    "2": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (0, 0.9), (0, 0), (4, 0)]],
    "3": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3), (1.5, 3)], [(3, 3), (4, 2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "4": [[(3, 0), (3, 6), (0, 2), (0, 1.7), (4, 1.7)]],
    "5": [[(4, 6), (0, 6), (0, 3.4), (3, 3.4), (4, 2.4), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "6": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2.4), (3, 3.4), (0, 3.4)]],
    "7": [[(0, 6), (4, 6), (4, 5), (1.5, 0)]],
    "8": [[(1, 3), (0, 4), (0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3), (1, 3), (0, 2), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (3, 3)]],
    "9": [[(0, 1), (1, 0), (3, 0), (4, 1), (4, 5), (3, 6), (1, 6), (0, 5), (0, 3.6), (1, 2.6), (4, 2.6)]],
    "-": [[(0.8, 3), (3.2, 3)]],
}
SS = 3  # the markings are drawn this many times too big and scaled down, for clean edges


class Markings:
    """What is painted over the camouflage in one view: drawn in the picture's
    own plane, positions and sizes in metres."""

    def __init__(self, view):
        self.v = view
        self.im = Image.new("RGBA", (view.w * SS, view.h * SS), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def p(self, a, b):
        x, y = self.v.px(a, b)
        return x * SS, y * SS

    def text(self, s, a, b, height, colour):
        """Letters `height` m tall centred on (a, b), reading left to right in the picture."""
        cx, cy = self.p(a, b)
        u = height * PX * SS / 6.0
        pitch = 5.3 * u
        x0 = cx - (len(s) * pitch - 1.3 * u) / 2
        for k, ch in enumerate(s):
            for stroke in GLYPHS[ch]:
                pts = [(x0 + k * pitch + gx * u, cy + (3 - gy) * u) for gx, gy in stroke]
                self.d.line(pts, fill=colour + (255,), width=max(int(round(1.05 * u)), 1), joint="curve")
                for q in (pts[0], pts[-1]):  # square the ends
                    self.d.rectangle([q[0] - 0.5 * u, q[1] - 0.5 * u, q[0] + 0.5 * u, q[1] + 0.5 * u], fill=colour + (255,))

    def star(self, a, b, r):
        """The national insignia: star in a disc, a bar each side, the red stripe of 1947."""
        cx, cy = self.p(a, b)
        R = r * PX * SS
        e = R / 8
        d = self.d
        d.ellipse([cx - R - e, cy - R - e, cx + R + e, cy + R + e], fill=INSIGNIA_BLUE + (255,))
        top = cy - R * np.sin(np.radians(18))  # the bars' top edge: level with the star's arms
        d.rectangle([cx - 2 * R - e, top - e, cx + 2 * R + e, top + R / 2 + e], fill=INSIGNIA_BLUE + (255,))
        d.rectangle([cx - 2 * R, top, cx + 2 * R, top + R / 2], fill=INSIGNIA_WHITE + (255,))
        d.rectangle([cx - 2 * R, top + R / 6, cx + 2 * R, top + R / 3], fill=INSIGNIA_RED + (255,))
        d.ellipse([cx - R, cy - R, cx + R, cy + R], fill=INSIGNIA_BLUE + (255,))
        pts = []
        for k in range(10):
            ang = np.radians(-90 + 36 * k)
            rr = R if k % 2 == 0 else R * 0.382
            pts.append((cx + rr * np.cos(ang), cy + rr * np.sin(ang)))
        d.polygon(pts, fill=INSIGNIA_WHITE + (255,))

    def triangle(self, a, b, size):
        """Ejection seat warning: a red triangle, point down, edged in white."""
        cx, cy = self.p(a, b)
        for s, col in ((size * 1.25, INSIGNIA_WHITE), (size, WARNING_RED)):
            R = s * PX * SS / 2
            self.d.polygon([(cx - R, cy - R * 0.75), (cx + R, cy - R * 0.75), (cx, cy + R)], fill=col + (255,))

    def outline(self, a0, a1, b0, b1, colour, width):
        p0, p1 = self.p(a0, b0), self.p(a1, b1)
        self.d.rectangle([min(p0[0], p1[0]), min(p0[1], p1[1]), max(p0[0], p1[0]), max(p0[1], p1[1])], outline=colour + (255,), width=max(int(round(width * PX * SS)), 1))

    def streak(self, a, b, length, width, colour, alpha):
        """A stain run back along the airflow from (a, b), fading out."""
        n = 12
        for k in range(n):
            t0, t1 = k / n, (k + 1) / n
            p0, p1 = self.p(a, b - length * t0), self.p(a, b - length * t1)
            self.d.line([p0, p1], fill=colour + (int(alpha * (1 - t0) ** 1.5),), width=max(int(round(width * (1 + 1.5 * t0) * PX * SS)), 1))

    def arrow(self, a, b, length, colour):
        """An arrow along the fuselage, pointing forward to (a + length / 2, b)."""
        t, n = a + length / 2, a + length / 2 - 0.14
        pts = [(t, b), (n, b + 0.075), (n, b + 0.028), (a - length / 2, b + 0.028), (a - length / 2, b - 0.028), (n, b - 0.028), (n, b - 0.075)]
        self.d.polygon([self.p(*q) for q in pts], fill=colour + (255,))

    def dashes(self, a, b, width, rows, height, colour, seed):
        """Small stencilling, too small to read: rows of dashes centred on (a, b), letters `height` m tall."""
        rng = np.random.default_rng(seed)
        cx, cy = self.p(a, b)
        u = PX * SS
        for r in range(rows):
            x, end = cx - width / 2 * u, cx + width / 2 * u * rng.uniform(0.6, 1.0)
            y = cy + r * height * 2.1 * u
            while x < end:
                w = rng.uniform(1.5, 5.0) * height * u
                self.d.line([(x, y), (min(x + w, end), y)], fill=colour + (255,), width=max(int(round(height * u)), 1))
                x += w + rng.uniform(0.6, 1.4) * height * u

    def over(self, rgb, where, soft=0.0):
        im = self.im.filter(ImageFilter.GaussianBlur(soft * SS)) if soft else self.im
        a = np.asarray(im.resize((self.v.w, self.v.h), Image.LANCZOS), np.float32)
        return mix(rgb, a[..., :3], a[..., 3] / 255.0 * where)


# ---------------------------------------------------------------- nose art
# Brush capitals for the name: strokes on a grid 4 wide and 6 high.
BRUSH = {
    "S": [[(4, 5.2), (3, 6), (1, 6), (0, 5), (0.3, 3.8), (3.7, 2.4), (4, 1), (3, 0), (1, 0), (0, 0.9)]],
    "M": [[(0, 0), (0.3, 6), (2, 2.4), (3.7, 6), (4, 0)]],
    "O": [[(2, 0), (0.6, 0.8), (0, 3), (0.6, 5.2), (2, 6), (3.4, 5.2), (4, 3), (3.4, 0.8), (2, 0)]],
    "K": [[(0, 0), (0.2, 6)], [(4, 6), (0.2, 2.6)], [(1.5, 3.7), (4, 0)]],
    "I": [[(2, 0), (2, 6)]],
    "N": [[(0, 0), (0.2, 6), (3.8, 0), (4, 6)]],
    "U": [[(0, 6), (0, 1.6), (1, 0), (3, 0), (4, 1.6), (4, 6)]],
    "E": [[(4, 6), (0, 6), (0, 0), (4, 0)], [(0, 3.1), (3, 3.1)]],
    "'": [[(2.2, 6.4), (1.6, 4.6)]],
    " ": [],
}


def spline(pts, sub=12):
    """A smooth curve through the points (Catmull-Rom); each point may carry more than x and y (a radius)."""
    p = np.asarray(pts, np.float32)
    out = []
    for i in range(len(p) - 1):
        a, b, c, d = p[max(i - 1, 0)], p[i], p[i + 1], p[min(i + 2, len(p) - 1)]
        for t in np.linspace(0, 1, sub, endpoint=False):
            out.append(0.5 * ((2 * b) + (-a + c) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (-a + 3 * b - 3 * c + d) * t ** 3))
    out.append(p[-1])
    return np.asarray(out)


def pin_up(ppm):
    """The pin-up on the nose, as a crew chief would have painted her: an RGBA
    picture `ppm` pixels to the metre, ART_SIZE across, the aircraft's nose to
    the left. She sits leaning back on one arm, a knee up, a hand behind her
    head, in a red swimsuit and heels; her name on a ribbon underneath, and a
    row of bombs for the missions flown. Drawn on a grid 150 by 74 from the
    picture's lower left corner, as limbs (curves with a width) and outlines,
    each part inked round its edge before it is filled."""
    w, h = int(round(ART_SIZE[0] * ppm)), int(round(ART_SIZE[1] * ppm))
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    s = w / 150.0
    ink = 0.9  # the outline's width
    P = lambda x, y: (x * s, h - y * s)

    def limb(pts, colour, grow=0.0):
        """A curve through (x, y, half width) points, round at both ends."""
        for x, y, r in spline(pts, 24):
            r = (r + grow) * s
            cx, cy = P(x, y)
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=colour + (255,))

    def shape(pts, colour, grow=0.0, smooth=True):
        q = spline(pts + pts[:1], 10)[:, :2] if smooth else np.asarray(pts, np.float32)
        if grow:
            d.line([P(x, y) for x, y in q] + [P(*q[0])], fill=ART_LINE + (255,), width=max(int(round(2 * grow * s)), 1), joint="curve")
        d.polygon([P(x, y) for x, y in q], fill=colour + (255,))

    def part(pts, colour, lit=None, lit_shift=(0.0, 0.0), lit_scale=0.45):
        limb(pts, ART_LINE, ink)
        limb(pts, colour)
        if lit:  # a highlight along the limb's upper side
            limb([(x + lit_shift[0], y + lit_shift[1], r * lit_scale) for x, y, r in pts], lit)

    Y0 = 16.0  # the line she sits on, above the ribbon
    # Her hair, falling behind her shoulders.
    hair_back = [(111, Y0 + 44), (118, Y0 + 44), (124, Y0 + 37), (126, Y0 + 28), (131, Y0 + 20), (127, Y0 + 17), (121, Y0 + 21), (115, Y0 + 24), (110, Y0 + 32)]
    shape(hair_back, ART_HAIR, ink)
    # The arm she leans on, behind her; the far leg, stretched out toward the nose, toes pointed.
    part([(109, Y0 + 30, 2.3), (116, Y0 + 19, 2.0), (120, Y0 + 9, 1.7), (123, Y0 + 1.5, 1.5)], ART_SHADE)
    part([(90, Y0 + 5.5, 5.4), (70, Y0 + 5.0, 4.3), (52, Y0 + 3.8, 3.3), (36, Y0 + 3.2, 2.4), (24, Y0 + 2.6, 1.5)], ART_SHADE)
    shape([(25, Y0 + 4.2), (17, Y0 + 3.6), (11, Y0 + 1.2), (17, Y0 + 0.6), (26, Y0 + 1.0)], ART_SUIT, ink)  # the far shoe
    # Her body: the swimsuit from bust to hip, shoulders and chest above it.
    torso = [(84, Y0 + 2), (97, Y0 + 0.5), (103, Y0 + 6), (103, Y0 + 14), (106, Y0 + 22), (111, Y0 + 29), (110.5, Y0 + 34), (103.5, Y0 + 35.5), (97.5, Y0 + 32), (93.2, Y0 + 27.5), (92.6, Y0 + 22.5), (91.5, Y0 + 16), (83, Y0 + 9)]
    shape(torso, ART_SKIN, ink)
    suit = [(84, Y0 + 2), (97, Y0 + 0.5), (103, Y0 + 6), (103, Y0 + 14), (106, Y0 + 22), (109.5, Y0 + 27.5), (104, Y0 + 30.0), (98.5, Y0 + 30.5), (93.2, Y0 + 27.5), (92.6, Y0 + 22.5), (91.5, Y0 + 16), (83, Y0 + 9)]
    shape(suit, ART_SUIT, ink * 0.6)
    limb([(95.6, Y0 + 27, 1.7), (95.0, Y0 + 20, 1.2), (92.5, Y0 + 12.5, 1.2)], ART_SUIT_LIGHT)  # the light on it
    for k in range(4):  # and its white polka dots
        for j in range(2 + k % 2):
            cx, cy = P(100.2 + 3.0 * j - 1.5 * (k % 2) - 0.9 * k, Y0 + 25.5 - 5.4 * k)
            r = 0.75 * s
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(240, 232, 220, 255))
    # The near leg: thigh up to the raised knee, shin down to the heel.
    part([(92, Y0 + 7.5, 6.0), (80, Y0 + 15, 5.4), (69, Y0 + 23.5, 4.3)], ART_SKIN, (244, 200, 168), (0.6, 1.4))
    part([(69, Y0 + 23.5, 4.1), (63, Y0 + 15, 3.7), (57, Y0 + 7, 2.6), (54, Y0 + 3.0, 1.7)], ART_SKIN, (244, 200, 168), (-0.9, 0.3), 0.4)
    shape([(55.5, Y0 + 4.6), (51.5, Y0 + 5.0), (45, Y0 + 2.2), (40, Y0 + 0.2), (46, Y0 - 0.4), (52, Y0 + 0.4), (56.5, Y0 + 1.6)], ART_SUIT, ink)  # the near shoe
    d.line([P(55.8, Y0 + 1.8), P(56.6, Y0 - 1.6)], fill=ART_LINE + (255,), width=max(int(round(0.9 * s)), 1))  # its heel
    part([(98.0, Y0 + 45.5, 2.0), (102.5, Y0 + 51.5, 1.8), (109.5, Y0 + 51.0, 1.7)], ART_SKIN)  # the near forearm, its hand behind her head
    # Neck and head, turned to look out at whoever walks up to the aircraft.
    part([(107.5, Y0 + 33, 2.1), (109.5, Y0 + 37.5, 1.9)], ART_SKIN)
    head = (110.0, Y0 + 42.5)
    shape([(head[0] - 4.6, head[1] + 0.2), (head[0] - 3.7, head[1] + 3.6), (head[0] - 0.2, head[1] + 5.0), (head[0] + 3.6, head[1] + 3.6), (head[0] + 4.6, head[1] - 0.2), (head[0] + 2.6, head[1] - 4.0), (head[0] - 1.2, head[1] - 5.4), (head[0] - 3.8, head[1] - 3.4)], ART_SKIN, ink)
    # Her face: eyes, brows, a red smile, a touch of rouge.
    for ex in (-2.3, 0.9):
        cx, cy = P(head[0] + ex, head[1] + 0.3)
        d.ellipse([cx - 0.75 * s, cy - 0.6 * s, cx + 0.75 * s, cy + 0.6 * s], fill=ART_LINE + (255,))
        d.line([P(head[0] + ex - 1.2, head[1] + 1.7), P(head[0] + ex + 1.1, head[1] + 2.0)], fill=ART_LINE + (255,), width=max(int(round(0.4 * s)), 1))
    d.line([P(*q) for q in spline([(head[0] - 2.5, head[1] - 2.1), (head[0] - 1.0, head[1] - 3.0), (head[0] + 0.9, head[1] - 2.2)], 8)[:, :2]], fill=ART_SUIT + (255,), width=max(int(round(0.95 * s)), 1), joint="curve")
    cx, cy = P(head[0] + 2.2, head[1] - 1.3)
    d.ellipse([cx - 1.0 * s, cy - 0.7 * s, cx + 1.0 * s, cy + 0.7 * s], fill=(232, 140, 124, 255))
    # Hair over her brow and down the side of her face, with the light on its waves.
    hair = [(head[0] - 5.1, head[1] + 1.8), (head[0] - 4.1, head[1] + 5.6), (head[0], head[1] + 7.6), (head[0] + 5.0, head[1] + 6.2), (head[0] + 7.5, head[1] + 1.5), (head[0] + 8.0, head[1] - 4.5), (head[0] + 5.1, head[1] - 7.0), (head[0] + 4.1, head[1] - 2.0), (head[0] + 3.1, head[1] + 2.2), (head[0] - 0.3, head[1] + 3.6), (head[0] - 3.1, head[1] + 2.4)]
    shape(hair, ART_HAIR, ink)
    limb([(head[0] - 2.5, head[1] + 5.3, 0.6), (head[0] + 1.5, head[1] + 6.0, 0.8), (head[0] + 5.5, head[1] + 3.5, 0.7), (head[0] + 6.4, head[1] - 2.5, 0.6)], ART_HAIR_LIGHT)
    cx, cy = P(head[0] + 4.6, head[1] + 5.2)  # a red flower in it
    d.ellipse([cx - 1.7 * s, cy - 1.7 * s, cx + 1.7 * s, cy + 1.7 * s], fill=ART_LINE + (255,))
    d.ellipse([cx - 1.25 * s, cy - 1.25 * s, cx + 1.25 * s, cy + 1.25 * s], fill=ART_SUIT_LIGHT + (255,))
    limb([(121, Y0 + 35, 0.6), (124, Y0 + 28, 0.7), (127.5, Y0 + 21, 0.5)], ART_HAIR_LIGHT)
    # The near arm's upper part, raised.
    part([(104.0, Y0 + 32.5, 2.6), (100.5, Y0 + 39.5, 2.3), (98.0, Y0 + 45.5, 2.1)], ART_SKIN, (244, 200, 168), (-0.7, 0.2), 0.4)

    # Her name on a ribbon, its ends folded back and notched.
    r0, r1, x0, x1 = 1.5, 12.5, 13.0, 136.0
    wave = lambda x: 1.2 * np.sin((x - x0) / (x1 - x0) * 2 * np.pi)
    for sx, xe in ((-1, x0), (1, x1)):  # the tails behind
        shape([(xe + sx * 9, r0 + 2.0 + wave(xe)), (xe - sx * 4, r0 + 2.0 + wave(xe)), (xe - sx * 4, r1 + 2.0 + wave(xe)), (xe + sx * 9, r1 + 2.0 + wave(xe)), (xe + sx * 5.5, (r0 + r1) / 2 + 2.0 + wave(xe))], tuple(int(c * 0.72) for c in ART_RIBBON), ink * 0.7, smooth=False)
    xs = np.linspace(x0, x1, 40)
    shape([(x, r1 + wave(x)) for x in xs] + [(x, r0 + wave(x)) for x in xs[::-1]], ART_RIBBON, ink * 0.7, smooth=False)
    u = (r1 - r0 - 3.6) / 6.0  # letter grid unit, cm
    pitch = 5.25 * u
    start = (x0 + x1) / 2 - (len(NOSE_ART_NAME) * pitch - 1.25 * u) / 2
    for k, ch in enumerate(NOSE_ART_NAME):
        for stroke in BRUSH[ch]:
            pts = [(start + k * pitch + gx * u + 0.16 * gy * u, r0 + 1.8 + gy * u) for gx, gy in stroke]  # (slanted like brush lettering)
            pts = [(x, y + wave(x)) for x, y in pts]
            limb([(x, y, 0.5 * u * (1.0 + 0.25 * np.cos(i * 1.7))) for i, (x, y) in enumerate(pts)] if len(pts) > 2 else [(x, y, 0.5 * u) for x, y in pts], ART_LETTER)
    # The missions: two rows of little bombs ahead of her, over her legs.
    for n in range(NOSE_ART_MISSIONS):
        bx, by = 8.0 + 5.4 * (n % 7), Y0 + 31.0 - 9.0 * (n // 7)
        limb([(bx, by + 4.2, 0.5), (bx, by + 2.6, 1.4), (bx, by + 0.6, 1.2), (bx, by - 0.4, 0.5)], ART_BOMB)
        d.polygon([P(bx - 1.6, by + 6.0), P(bx + 1.6, by + 6.0), P(bx, by + 3.6)], fill=ART_BOMB + (255,))
    return im


def nose_art(v, rgb, where):
    """Paint her onto the left side of the nose (before the weathering, so the
    fasteners, the grime and the fading run over her like the rest of the paint)."""
    art = pin_up(PX * ART_SS)
    w, h = int(round(ART_SIZE[0] * PX)), int(round(ART_SIZE[1] * PX))
    x, y = v.px(NOSE_ART[0], NOSE_ART[1] + ART_SIZE[1])
    layer_ = Image.new("RGBA", (v.w, v.h), (0, 0, 0, 0))
    layer_.paste(art.resize((w, h), Image.LANCZOS), (int(round(x)), int(round(y))))
    a = np.asarray(layer_, np.float32)
    # Brushed on by hand: not quite opaque, and worn thin in places.
    thin = 0.95 - 0.30 * smoothstep(1.0, 2.0, noise(v.pos, (0.06, 0.06, 0.06), 41))
    return mix(rgb, a[..., :3], a[..., 3] / 255.0 * thin * where)


# ---------------------------------------------------------------- skin panels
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
    """Fasteners along a row, every RIVET_PITCH metres."""
    return (np.mod(along, RIVET_PITCH) < 0.0145).astype(np.float32)


class Detail:
    """What is drawn into one view's paint: seams, fastener rows, stencilled
    lettering (1 dark, -1 light), the inside of access panels, and a number
    0..1 for each skin panel (its paint aged a little differently)."""

    def __init__(self, v):
        self.seam, self.rivet, self.stencil, self.access = (np.zeros(v.ok.shape, np.float32) for _ in range(4))
        self.tone = np.full(v.ok.shape, 0.5, np.float32)


def panels(out, mask, a, b, breaks, b0, b1, pitch, seed, ma=1.0, mb=1.0):
    """Cut the surface under `mask` into skin panels. Seams run its whole length
    where `a` crosses `breaks`; between each pair of them others cross, about
    `pitch` apart in `b` (from b0 to b1), at places of their own in each bay.
    ma, mb: metres per unit of a and b. Every panel gets fasteners inside its
    edges, the wider ones a stiffener's row down the middle, some an access
    panel with its ring of fasteners, some a block of stencilling."""
    idx = np.nonzero(mask)
    if not len(idx[0]):
        return
    a, b = a[idx], b[idx]
    ma = ma[idx] if isinstance(ma, np.ndarray) else np.float32(ma)
    mb = mb[idx] if isinstance(mb, np.ndarray) else np.float32(mb)
    ab = np.concatenate(([-1e3], np.sort(np.asarray(breaks, np.float32)), [1e3])).astype(np.float32)
    i = np.clip(np.searchsorted(ab, a) - 1, 0, len(ab) - 2)
    lo_a, hi_a = ab[i], ab[i + 1]
    rng = np.random.default_rng(seed)
    n = int((b1 - b0) / (0.6 * pitch)) + 2
    table = np.full((len(ab) - 1, n), 1e3, np.float32)
    for row in table:
        p, k = b0 + rng.uniform(0.2, 1.0) * pitch, 0
        while p < b1 and k < n:
            row[k] = p
            p += rng.uniform(0.6, 1.4) * pitch
            k += 1
    t = table[i]
    below = b[:, None] > t
    j = below.sum(1)
    lo_b, hi_b = np.where(below, t, -1e3).max(1), np.where(below, 1e3, t).min(1)
    da, db = np.minimum(a - lo_a, hi_a - a) * ma, np.minimum(b - lo_b, hi_b - b) * mb   # metres from the nearest seam each way
    ha, hb = (hi_a - lo_a) / 2 * ma, (hi_b - lo_b) / 2 * mb                              # the panel's half size
    along_a, along_b = dots(a * ma), dots(b * mb)
    seam = np.maximum(line(da), line(db))
    rivet = np.maximum(line(da - RIVET_INSET, 0.009) * along_b, line(db - RIVET_INSET, 0.009) * along_a)
    rivet = np.maximum(rivet, line(ha - da, 0.009) * along_b * (ha > 0.24) * (ha < 9) * (db > 0.03))
    rivet = np.maximum(rivet, line(hb - db, 0.009) * along_a * (hb > 0.24) * (hb < 9) * (da > 0.03))
    h = lambda k: hashf(i, j, seed=seed * 16 + k)
    # An access panel: a rectangle with round corners, or an oval.
    ea, eb = np.minimum(ha * (0.35 + 0.30 * h(2)), 0.42), np.minimum(hb * (0.35 + 0.30 * h(3)), 0.42)
    has = (h(1) > 0.74) & (ha > 0.13) & (hb > 0.13) & (ha < 9) & (hb < 9)
    r = np.minimum(ea, eb) * np.where(h(4) > 0.7, 1.0, 0.3)
    qa, qb = np.abs(a - (lo_a + hi_a) / 2) * ma - ea + r, np.abs(b - (lo_b + hi_b) / 2) * mb - eb + r
    d = np.hypot(np.maximum(qa, 0), np.maximum(qb, 0)) + np.minimum(np.maximum(qa, qb), 0) - r
    seam = np.maximum(seam, 0.6 * line(d) * has)
    rivet = np.maximum(rivet, line(d + 0.020, 0.009) * np.where(qa > qb, along_b, along_a) * has)
    inside = (d < 0) & has
    # Stencilling: a few rows of dashes in a corner of the panel.
    la, lb = (a - lo_a) * ma - 0.07, (b - lo_b) * mb - 0.06
    rows, wide = 2 + (h(6) * 3).astype(np.int32), 0.10 + 0.22 * h(7)
    st = (h(5) < 0.30) & ~inside & (la > 0) & (la < wide) & (lb > 0) & (lb < rows * 0.034) & (np.mod(lb, 0.034) < 0.015) & (ha < 9) & (hb < 9)
    st &= hashf(np.floor(la / 0.024), np.floor(lb / 0.034), i, j, seed=seed) > 0.32
    out.seam[idx] = np.maximum(out.seam[idx], seam)
    out.rivet[idx] = np.maximum(out.rivet[idx], rivet)
    out.tone[idx] = h(0)
    out.access[idx] = inside
    out.stencil[idx] = st * np.where(h(8) > 0.45, 1.0, -1.0)


def box_d(a, b, box, r=0.05):
    """Distance outside a round-cornered rectangle (a from, to; b from, to); negative inside."""
    a0, a1, b0, b1 = box
    qa = np.abs(a - (a0 + a1) / 2) - abs(a1 - a0) / 2 + r
    qb = np.abs(b - (b0 + b1) / 2) - abs(b1 - b0) / 2 + r
    return np.hypot(np.maximum(qa, 0), np.maximum(qb, 0)) + np.minimum(np.maximum(qa, qb), 0) - r


def boxes(a, b, list_, w=0.0085, r=0.04):
    """The outlines of round-cornered rectangles."""
    out = np.zeros(a.shape, np.float32)
    for box in list_:
        out = np.maximum(out, line(box_d(a, b, box, r), w))
    return out


def smear(src, axis, step, decay, ok):
    """Drag `src` across the picture along `axis` (step 1 or -1), dying away by
    `decay` (a picture of its own) each pixel: what runs back from a leak."""
    out, dec, okm = np.moveaxis(src.copy(), axis, 0), np.moveaxis(decay, axis, 0), np.moveaxis(ok, axis, 0)
    for i in (range(1, len(out)) if step > 0 else range(len(out) - 2, -1, -1)):
        out[i] = np.maximum(out[i], out[i - step] * dec[i]) * okm[i]
    return np.moveaxis(out, 0, axis)


# ---------------------------------------------------------------- painting a view
def wing_chord(v):
    """Chord fraction (0 the leading edge) of a point of the wing, its span station, and the chord there (m)."""
    ax = np.abs(v.x)
    c = 7.00 - 5.60 * ax / 5.85
    le = 4.30 - 1.2526 * ax
    outer = ax > WING_FOLD
    le = np.where(outer, le + 0.10 * c, le)  # the dogtooth
    c = np.where(outer, 1.10 * c, c)
    return (le - v.y) / c, ax, c


def paint(v):
    sides = v.name in ("side", "right")
    rng = np.random.default_rng(("top", "bottom", "side", "right").index(v.name) + 1)

    def grain(r):
        """Fine random grain, blurred over r pixels: unit variance."""
        g = blur(rng.random(v.ok.shape).astype(np.float32), r)
        return (g - g.mean()) / (g.std() + 1e-6)

    body = v.piece("fuselage", "nose section", "tail cone", "spine", "intake", "radome", "canopy frame")
    wing = v.piece("wing", "flap", "aileron", "speedbrake")
    stab = v.piece("stabilator")
    fin = v.piece("fin", "rudder")
    ax = np.abs(v.x)
    above, below, steep = v.nz > 0.45, v.nz < -0.45, np.abs(v.nx) > 0.45

    # The camouflage: bands of tan and dark green over the medium green, wandering
    # a little and with soft edges (sprayed freehand).
    wander = 0.085 * noise(v.pos, (1.5, 1.7, 1.3), CAMO_SEED) + 0.022 * noise(v.pos, (0.45, 0.5, 0.4), CAMO_SEED + 2)
    f = CAMO_FEATHER * np.clip(1.0 + 0.35 * noise(v.pos, (0.9, 0.9, 0.9), CAMO_SEED + 3), 0.5, 2.0)
    rgb = np.empty(v.ok.shape + (3,), np.float32)
    rgb[:] = GREEN
    rgb = mix(rgb, TAN, smoothstep(f, -f, bands(v.pos, TAN_BANDS, wander)))
    rgb = mix(rgb, DARK_GREEN, smoothstep(f, -f, bands(v.pos, DARK_BANDS, -wander)))
    # Light grey underneath: the under surfaces, and the fuselage below a wavy line.
    wave = DEMARCATION + DEMARCATION_WAVE * (np.sin(v.y * 1.9) + 0.5 * np.sin(v.y * 4.3 + 1.0))
    under = np.where(body, smoothstep(wave + 0.045, wave - 0.045, v.z), smoothstep(-0.12, -0.3, v.nz))
    under = np.where(fin, 0.0, under)
    # (the gear's doors, the pylons and what else hangs under the wing: grey all over)
    under = np.where(v.piece("leg", "door") | (v.piece("wing") & (np.abs(ax - 2.08) < 0.075) & (v.z < -0.86)), 1.0, under)
    rgb = mix(rgb, GREY, under)
    # Black: the radome, and the anti-glare panel ahead of the windscreen.
    glare = v.piece("nose section") * smoothstep(0.20, 0.30, v.nz) * smoothstep(0.012, -0.012, ax - (0.235 + 0.075 * (8.1 - v.y))) * smoothstep(6.50, 6.53, v.y)
    rgb = mix(rgb, BLACK, np.maximum(glare, v.mat("radome").astype(np.float32)))

    # Bare metal: round and behind the jet pipes, under the tail boom, the inner stabilators.
    metal = np.maximum(metal_at(v), v.mat("exhaust", "steel").astype(np.float32))
    r_jet = np.hypot(ax - 0.50, v.z + 0.36)  # distance from the nearer engine's centreline
    near_jet = smoothstep(-6.6, -4.9, v.y) * smoothstep(1.05, 0.62, r_jet) * v.piece("tail cone")
    heat = np.maximum(near_jet, 0.55 * stab * smoothstep(-7.6, -6.3, v.y) * smoothstep(1.2, 0.5, ax))
    streaky = noise(v.pos, (0.11, 2.2, 0.11), 31)  # streaked along the airflow
    sheet = hashf(np.floor(v.y / 0.55), np.floor((v.z + 2.0) / 0.30) * (~stab) + np.floor(ax / 0.38) * stab, stab, seed=5)  # each sheet's own shade
    m = np.empty_like(rgb)
    m[:] = METAL
    m *= (0.86 + 0.26 * sheet)[..., None]
    m = mix(m, STRAW, 0.40 * smoothstep(0.10, 0.45, heat + 0.10 * streaky) * smoothstep(0.95, 0.5, heat))
    m = mix(m, BLUED, 0.35 * smoothstep(0.35, 0.7, heat + 0.10 * noise(v.pos, (0.5, 0.7, 0.5), 32)) * smoothstep(1.0, 0.7, heat))
    m = mix(m, BURNT, smoothstep(0.45, 0.95, heat + 0.07 * streaky))
    m *= (1.0 + 0.07 * streaky)[..., None]
    # The heat shield's corrugations, and the big washers its sheets hang on.
    shield = v.piece("tail cone") * smoothstep(-7.3, -7.2, v.y) * smoothstep(0.22, 0.18, v.z - 0.10 * smoothstep(-5.5, -7.0, v.y))
    m *= (1.0 - 0.13 * shield * (0.5 + 0.5 * np.cos(v.y * 2 * np.pi / 0.062)))[..., None]
    wd = np.hypot(np.mod(v.y, 0.23) - 0.115, np.mod(v.z if sides else ax, 0.21) - 0.105)
    m *= (1.0 + shield * (0.22 * smoothstep(0.017, 0.012, wd) - 0.30 * line(wd - 0.019, 0.006)))[..., None]
    rgb = mix(rgb, m, metal)
    # The fin's cap: a dielectric panel over the antennas, in its own dull grey-green.
    cap = fin * smoothstep(FIN_CAP - 0.01, FIN_CAP + 0.01, v.z)
    rgb = mix(rgb, (66, 72, 62), 0.45 * cap)

    # Markings.
    k = Markings(v)
    if v.name == "top":
        k.star(*WING_STAR_TOP)
        for s in (-1, 1):
            x0, x1, y0, y1 = WALKWAY_BOX
            k.outline(s * x0, s * x1, y0, y1, WALKWAY, 0.03)
    elif v.name == "bottom":
        k.star(*WING_STAR_BOTTOM)
    else:
        k.star(*FUSELAGE_STAR)
        k.text(TAIL_CODE, *FIN_CODE, INSIGNIA_WHITE)
        k.text(SERIAL, *FIN_SERIAL, BLACK)
        for y, z in SEAT_TRIANGLES:
            k.triangle(y, z, 0.17)
        # The rescue arrow under the front canopy with its instructions, and
        # (left side) the data block: rows of small stencilling.
        k.arrow(*RESCUE, 0.42, RESCUE_YELLOW)
        k.dashes(RESCUE[0] - 0.50, RESCUE[1] - 0.09, 0.40, 3, 0.016, RESCUE_YELLOW, 3)
        if v.name == "side":
            k.dashes(*DATA_BLOCK, 0.34, 5, 0.014, BLACK, 5)
    on = v.mat("skin").astype(np.float32)
    rgb = k.over(rgb, on * ((fin | body) if sides else (wing | body)))
    if v.name == "side":
        rgb = nose_art(v, rgb, on * body)
    # The red warning stripes round the fuselage: at the intakes, and in the plane of the turbines.
    stripes = np.maximum(line(v.y - INTAKE_STRIPE, 0.035) * v.piece("nose section"), line(v.y - TURBINE_STRIPE, 0.03) * v.piece("fuselage") * (np.sin(v.z * 40) > -0.3))
    rgb = mix(rgb, WARNING_RED, stripes * (1 - under) * (1 - glare) * steep)
    fresh = rgb.copy()  # as it left the paint shop

    # ---- the structure showing through: skin panels, fasteners, doors, vents
    D = Detail(v)
    pan = v.ok & v.mat("skin")
    # The fuselage: frames by station; stringers at angles round its axis (the boom's is higher), so they meet across the views.
    zc = 0.55 * smoothstep(-3.7, -4.2, v.y)
    girth = np.maximum(np.hypot(v.x, v.z - zc), 0.15)
    panels(D, body & pan, v.y, np.arctan2(v.z - zc, ax), FRAMES, -1.6, 1.6, PANEL_PITCH[0], PANEL_SEED, 1.0, girth)
    # Wing, stabilators and fin: spars by chord fraction, ribs along the span; the upper and lower skins cut differently.
    frac, _, chord = wing_chord(v)
    ks = (ax - 0.12) / 2.58
    fs, stab_c = (-6.10 - 2.62 * ks - v.y) / (2.80 - 2.12 * ks), 2.80 - 2.12 * ks
    u = (v.z - 0.88) / 2.005
    ff, fin_c = (-3.95 - 3.77 * u - v.y) / (5.10 - 3.77 * u), 5.10 - 3.77 * u
    for n, face in enumerate((v.nz >= 0, v.nz < 0)):
        panels(D, wing & pan & face, frac, ax, WING_SPARS, 0.0, 5.9, PANEL_PITCH[1], PANEL_SEED + 1 + n, chord, 1.0)
        panels(D, stab & pan & face, fs, ax, STAB_SPARS, 0.1, 2.75, PANEL_PITCH[2], PANEL_SEED + 3 + n, stab_c, 1.0)
    panels(D, fin & pan, ff, v.z, FIN_SPARS, 0.9, 2.95, PANEL_PITCH[3], PANEL_SEED + 5, fin_c, 1.0)
    seam, rivet = D.seam, D.rivet

    # Where two pieces of one surface meet (the control surfaces, the doors).
    joint = np.zeros(v.ok.shape, np.float32)
    depth = v.z if not sides else v.x
    for axis in (0, 1):
        d = (np.roll(v.piece_id, 1, axis) != v.piece_id) & v.ok & np.roll(v.ok, 1, axis) & (np.abs(np.roll(depth, 1, axis) - depth) < 0.10)
        joint = np.maximum(joint, d.astype(np.float32))
    seam = np.maximum(seam, np.clip(blur(joint, 0.6) * 1.6, 0, 1))
    # Doors and panels with places of their own.
    seam = np.maximum(seam, boxes(v.y, v.z, SIDE_PANELS) * body * steep)
    under_side = (body | wing) & below
    seam = np.maximum(seam, boxes(ax, v.y, BELLY_PANELS + (GUN_BAY, AUX_AIR_DOORS) + ENGINE_DOORS) * under_side)
    seam = np.maximum(seam, boxes(ax, v.y, SPARROW_WELLS, r=0.10) * under_side)
    seam = np.maximum(seam, boxes(ax, v.y, TOP_PANELS + (RECEPTACLE,)) * (body | wing) * above)
    for door in ENGINE_DOORS:  # their latches
        rivet = np.maximum(rivet, line(box_d(ax, v.y, door) + 0.035, 0.014) * dots(v.y + ax) * under_side)
    # The wing: the fold joint with its double row of fasteners, the spoilers, the bulge over each wheel.
    seam = np.maximum(seam, line(ax - WING_FOLD, 0.014) * wing)
    rivet = np.maximum(rivet, lines_at(ax, (WING_FOLD - 0.04, WING_FOLD + 0.04), 0.009) * dots(v.y) * wing)
    x0, x1, c0, c1 = SPOILERS
    seam = np.maximum(seam, line(np.maximum(np.abs(ax - (x0 + x1) / 2) - (x1 - x0) / 2, (np.abs(frac - (c0 + c1) / 2) - (c1 - c0) / 2) * chord)) * wing * above)
    seam = np.maximum(seam, 0.0 * wing)
    # The rudder's and stabilators' close-set ribs: rows of fasteners.
    rivet = np.maximum(rivet, (np.mod(v.z, 0.13) < 0.010) * dots(v.y) * v.piece("rudder"))
    rivet = np.maximum(rivet, (np.mod(ax, 0.17) < 0.010) * dots(v.y) * stab * (fs > 0.12) * (fs < 0.85))
    seam = np.maximum(seam, line(v.z - FIN_CAP, 0.012) * fin)
    # Fuel fillers on top, ringed in red; the radome's joint and its tip cap.
    ring = np.zeros(v.ok.shape, np.float32)
    for fx, fy, fr in FILLERS:
        d = np.hypot(ax - fx, v.y - fy) - fr
        seam = np.maximum(seam, line(d, 0.011) * above)
        ring = np.maximum(ring, line(d - 0.035, 0.013) * above)
    seam = np.maximum(seam, lines_at(v.y, (9.16,)) * v.mat("radome"))
    # The intake ramps' bleed holes, and the louvres the bled air leaves by; gun gas louvres' surrounds.
    intake = v.piece("intake")
    holes = intake * steep * (v.y < RAMP_HOLES[0]) * (v.y > RAMP_HOLES[1]) * (np.abs(v.z + 0.06) < 0.52) * (np.mod(v.y, 0.034) < 0.013) * (np.mod(v.z, 0.034) < 0.013)
    louvre_box = (0.74, 1.20, BLEED_LOUVRES[0], BLEED_LOUVRES[1])
    louvres = intake * (above | below) * (box_d(ax, v.y, louvre_box, 0.03) < 0) * (np.mod(v.y, 0.075) < 0.032)
    seam = np.maximum(seam, boxes(ax, v.y, (louvre_box,), r=0.03) * intake * (above | below))
    # The formation light strips' surrounds.
    slime = v.mat("slime").astype(np.float32)
    seam = np.maximum(seam, 0.7 * np.clip(blur(slime, 1.5) * 4, 0, 1) * (1 - slime))
    not_skin = v.mat("glass", "inlet", "rubber", "slime", "satin", "exhaust", "steel")
    seam = np.clip(seam, 0, 1) * ~not_skin
    rivet = np.clip(np.maximum(rivet, holes), 0, 1) * ~not_skin * (1 - seam)

    # ---- weathering
    # The paint faded and chalked in broad patches, more on top; every skin panel aged a little differently.
    fade = noise(v.pos, (1.9, 2.6, 1.6), 11)
    chalk = smoothstep(-0.4, 1.6, noise(v.pos, (0.8, 1.1, 0.7), 12) + 0.7 * fade + 1.0 * (D.tone < 0.10)) * (0.13 + 0.15 * np.clip(v.nz, 0, 1)) * (1 - 0.6 * under) * (1 - metal) * (1 - v.mat("radome"))
    lum = rgb @ np.array([0.30, 0.59, 0.11], np.float32)
    rgb = mix(rgb, lum[..., None] * 0.40 + rgb * 0.60 + 24.0, chalk)
    rgb *= (1.0 + 0.045 * fade + (0.13 - 0.03 * under) * (D.tone - 0.5) + 0.015 * noise(v.pos, (0.15, 0.15, 0.15), 13))[..., None]
    # Panels repainted since (fresher and darker), and touched-up patches round some access panels.
    rgb = mix(rgb, fresh * 0.95, 0.7 * ((D.tone > 0.94) | ((D.access > 0) & (D.tone > 0.75))) * (1 - metal))
    # Grain: the paint's own mottle and the dust on it, so nowhere is one flat colour.
    rgb *= (1.0 + 0.012 * grain(0.9) + 0.014 * grain(3.5) + 0.018 * grain(12.0))[..., None]
    # Blotchy stains, where fluids were spilt and wiped.
    rgb *= (1.0 - 0.045 * smoothstep(0.9, 1.7, noise(v.pos, (0.28, 0.38, 0.28), 24)) - 0.05 * smoothstep(0.8, 1.8, noise(v.pos, (0.7, 0.9, 0.7), 25)))[..., None]
    # Grime streaked back along the airflow; rain run down the fuselage's sides and the fin.
    streaks = smoothstep(0.5, 1.8, noise(v.pos, (0.09, 3.0, 0.09), 14) + 0.5 * noise(v.pos, (1.5, 4.0, 1.5), 15))
    rgb *= (1.0 - streaks * (0.055 + 0.045 * under))[..., None]
    rain = noise(v.pos, (6.0, 0.07, 2.4), 18) + 0.6 * noise(v.pos, (6.0, 0.9, 3.0), 19)
    rgb *= (1.0 - (0.055 * smoothstep(0.7, 1.9, rain) - 0.035 * smoothstep(0.7, 1.9, -rain)) * steep * (body | fin))[..., None]
    # Walkways: scuffed by boots.
    if v.name == "top":
        x0, x1, y0, y1 = WALKWAY_BOX
        scuff = (box_d(ax, v.y, (x0, x1, y0, y1)) < 0) * wing * (0.5 + 0.35 * noise(v.pos, (0.25, 0.4, 0.25), 20) + 0.25 * grain(1.5))
        rgb = mix(rgb, (70, 68, 62), np.clip(0.30 * scuff, 0, 0.5))

    # What leaks: dirt and fluid dragged aft from seams, doors and vents (and, on the sides, down by the rain).
    leaky = noise(v.pos, (0.5, 0.5, 0.5), 17)
    leak = np.clip(seam * smoothstep(0.75, 1.3, leaky) + 0.6 * louvres + 0.4 * holes + ring, 0, 1)
    wet = np.zeros(v.ok.shape, np.float32)
    for door in ENGINE_DOORS + (AUX_AIR_DOORS, GUN_BAY):
        wet = np.maximum(wet, line(box_d(ax, v.y, door), 0.014) * under_side * smoothstep(-0.2, 0.9, leaky))
    for well in SPARROW_WELLS:
        wet = np.maximum(wet, 0.6 * line(box_d(ax, v.y, well, 0.10), 0.02) * under_side)
    reach = np.clip(0.955 + 0.028 * noise(v.pos, (0.10, 0.3, 0.10), 23), 0.88, 0.990)
    axis, step = (1, 1 if v.name == "side" else -1) if sides else (0, 1)   # which way aft is in this picture
    trail = smear(np.maximum(leak, wet), axis, step, reach, v.ok)
    oil = smear(wet, axis, step, np.clip(reach + 0.018, 0, 0.994), v.ok)
    if sides:
        trail = np.maximum(trail, smear(leak * (leaky > 0.9), 0, 1, reach, v.ok))
    trail = blur(np.clip(trail - leak, 0, 1), 0.7) * ~not_skin
    rgb = mix(rgb, GRIME, np.clip(trail * (0.13 + 0.10 * under), 0, 0.5))
    rgb = mix(rgb, (52, 40, 26), np.clip(blur(oil, 1.2) * 0.30 * under, 0, 0.5) * ~not_skin)

    # Paint chipped to the primer and the metal: the leading edges and intake lips, round seams and opened panels.
    worn = np.maximum.reduce([wing * smoothstep(0.035, 0.008, frac), stab * smoothstep(0.045, 0.010, fs), fin * smoothstep(0.035, 0.008, ff), intake * smoothstep(3.99, 4.05, v.y + 0.15 * (0.6 - v.z) / 1.3) * (ax > 0.80) * (v.mat("skin") > 0)])
    g = grain(0.9)
    chip = worn * (g > 1.1) + (blur(seam, 1.0) > 0.2) * (g > 2.5) + (blur(D.access, 1.0) > 0.1) * (blur(D.access, 1.0) < 0.9) * (g > 1.8)
    chip = np.clip(chip, 0, 1) * (1 - metal) * ~not_skin * (1 - v.mat("radome"))
    rgb = mix(rgb, mix(np.broadcast_to(np.asarray(PRIMER, np.float32), rgb.shape).copy(), CHIP, (grain(1.2) > 0.2).astype(np.float32)), (0.40 + 0.3 * worn) * chip)

    # Fittings: the bleed louvres' slats and the Sparrow recesses in shadow, the auxiliary air doors, the fillers' rings.
    rgb *= (1.0 - 0.55 * louvres)[..., None]
    for well in SPARROW_WELLS:
        d = box_d(ax, v.y, well, 0.10)
        rgb *= (1.0 - 0.50 * smoothstep(0.0, -0.045, d) * under_side)[..., None]
    rgb *= (1.0 - 0.10 * (box_d(ax, v.y, AUX_AIR_DOORS) < 0) * under_side)[..., None]
    rgb = mix(rgb, FUEL_RED, 0.8 * ring * (1 - metal))

    # Seams, fasteners and stencilling. A seam is a dark line with dirt gathered
    # along it and the paint worn light on its edge (the game takes dark lines
    # to lie below the skin round them).
    grime = blur(seam, 3.5) * (0.6 + 0.4 * noise(v.pos, (0.4, 0.8, 0.4), 16))
    rgb *= (1.0 - 0.075 * np.clip(grime * 2.2, 0, 1) * (1 + 0.6 * under))[..., None]
    rim = np.clip(np.roll(seam, (1, 1), (0, 1)) - seam, 0, 1)
    rgb *= (1.0 + 0.10 * rim)[..., None]
    rgb = mix(rgb, (24, 24, 24), 0.6 * (D.stencil > 0) * (1 - metal) * under)
    rgb = mix(rgb, (30, 32, 28), 0.5 * (D.stencil < 0) * (1 - metal) * (1 - under))
    rgb *= (1.0 - 0.20 * rivet)[..., None]
    rgb *= (1.0 - 0.31 * seam)[..., None]

    # Stains: gun gas behind the muzzle; soot behind the jet pipes; hydraulic fluid and oil run back under the belly.
    gun = np.exp(-((v.x / 0.26) ** 2)) * smoothstep(GUN_MUZZLE + 0.05, GUN_MUZZLE - 0.30, v.y) * smoothstep(5.0, 7.7, v.y) * body * (v.z < -0.45)
    rgb = mix(rgb, SOOT, np.clip(gun * (0.34 + 0.16 * streaky), 0, 0.55))
    soot = 0.42 * smoothstep(-4.7, -5.4, v.y) * np.exp(-((r_jet / 0.68) ** 2)) * (0.75 + 0.25 * streaky)
    rgb = mix(rgb, SOOT, np.clip(soot, 0, 0.85) * np.maximum(metal, stab))
    if v.name == "bottom":
        k = Markings(v)
        srng = np.random.default_rng(7)
        for _ in range(30):
            a = srng.choice([-1, 1]) * abs(srng.normal(0.0, 1.5))
            k.streak(a, srng.uniform(-3.2, 6.5), srng.uniform(0.4, 1.6), srng.uniform(0.010, 0.022), (70, 58, 44), srng.uniform(40, 110))
        for s in (-1, 1):  # round the wheel wells and the speedbrakes
            for _ in range(7):
                k.streak(s * srng.uniform(1.5, 2.9), srng.uniform(-2.2, -1.2), srng.uniform(0.5, 1.3), srng.uniform(0.012, 0.024), (66, 54, 42), srng.uniform(40, 90))
        rgb = k.over(rgb, on, soft=1.2)

    # The satin and the glass keep their own finish in the game; only their edges show here.
    rgb = mix(rgb, GLASS, v.mat("glass").astype(np.float32))
    rgb = mix(rgb, FRAME, v.mat("inlet", "rubber").astype(np.float32))
    print(f"painted {v.name}")
    return np.clip(rgb, 0, 255)


# ---------------------------------------------------------------- the bake
def spread(rgb, ok, rounds=48):
    """Grow the painted pixels outward, a pixel a round, over the ones that are not."""
    rgb = rgb * ok[..., None]
    ok = ok.astype(np.float32)
    for _ in range(rounds):
        s = np.zeros_like(rgb)
        n = np.zeros_like(ok)
        for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            s += np.roll(rgb, (dy, dx), (0, 1))
            n += np.roll(ok, (dy, dx), (0, 1))
        grow = (ok == 0) & (n > 0)
        rgb[grow] = s[grow] / n[grow][:, None]
        ok[grow] = 1
    rgb[ok == 0] = rgb[ok > 0].mean(0)
    return rgb


atlas = Image.new("RGB", (W * 4, H))
for k, name in enumerate(("top", "bottom", "side", "right")):
    v = View(name)
    im = paint(v)
    # Painted: the skin, less a pixel at the silhouette. What is not skin in the
    # middle of it (glass, lamps) takes the paint round it, so nothing bleeds.
    ok = v.ok & v.mat("skin", "radome")
    ok &= np.asarray(Image.fromarray((v.ok * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(3))) > 128
    im = Image.fromarray(np.clip(spread(im, ok), 0, 255).astype(np.uint8))
    if VIEWS:
        im.save(os.path.join(VIEWS, name + ".png"))
    # Nose up like the other two, height running left to right in both: the left
    # side is seen nose to the left, the right side nose to the right.
    if name == "side":
        im = im.transpose(Image.Transpose.ROTATE_270)
    elif name == "right":
        im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT).transpose(Image.Transpose.ROTATE_270)
    atlas.paste(im, (W * k, 0))
    del v
atlas.save(OUT, quality=90, subsampling=0, optimize=True)
print("wrote", OUT, atlas.size, os.path.getsize(OUT), "bytes")
