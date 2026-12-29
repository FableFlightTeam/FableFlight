# SpaceX Starship for FableFlight, built procedurally in Blender: the whole
# stack, the Super Heavy booster with the ship on top.
#
#   blender -b --factory-startup --python assets/blender/starship.py -- <repo>/assets [--render <dir>]
#
# Builds both stages from lathed sections, one object per piece that moves or
# comes away on its own, saves it as assets/blender/starship.blend and exports
# assets/starship.bin.gz (the same file format as the Hornet's, see fa18.py).
# That rebuild starts from scratch, so it throws away anything edited by hand
# in the .blend.
#
# To keep hand edits, export the .blend as it stands instead (save it first):
#
#   blender -b assets/blender/starship.blend --python assets/blender/starship.py -- <repo>/assets --export-only
#
# Keep the piece names and the "Starship" collection: the game finds pieces by
# name (see EXPECTED below). Every piece of the booster is called "booster
# ...", every piece of the ship "ship ...", so the game can let the booster go
# at staging. Each object records where its hinge is in its own frame (custom
# properties "pivot", "axis", "angle").
#
# There is no paint picture: the finish is the materials below (bare stainless
# steel in rings of slightly different tone, black heat-shield tiles on the
# ship's windward half), carried as vertex colours. The game's own shader for
# the type (src/shaders/skinstarship.wgsl) draws the rest from the pattern ids:
# single tiles and the steps of their edge, welds, dents, heat stains. Keep its
# constants (stations, TILE_EDGE, the nose) in step with the ones here.
#
# Which one it is: a Block 1 ship (50.3 m, side-mounted forward flaps, as flown
# on flights 2 to 6) on a Block 1 booster (71 m with the 1.8 m vented
# hot-staging ring), 121 m in all. Shapes and layout from photographs:
#   the nose's outline, flaps, the tiles' edge (Ship 20):
#     https://commons.wikimedia.org/wiki/File:Starship_S20.jpg
#     https://commons.wikimedia.org/wiki/File:Starship_SN20,_detail_of_the_non-tiled_side_(51437314772).jpg
#     https://commons.wikimedia.org/wiki/File:Starship_SN20_getting_a_tile_inspection_(close-up)_(51432107025).jpg
#   a flap's construction: https://commons.wikimedia.org/wiki/File:Starship_SN15_flap_and_nosecone_(51437260707).jpg
#   the booster's stringers, conduit and grid fins (Boosters 4, 7, 10):
#     https://commons.wikimedia.org/wiki/File:Booster_10_(cropped).jpg
#     https://commons.wikimedia.org/wiki/File:Booster_grid_fins_in_the_High_Bay.jpg
#     https://commons.wikimedia.org/wiki/File:Space_X_booster_Full_Stack.jpg
#   the hot-staging ring's slots and shield (Booster 9):
#     https://www.nextbigfuture.com/2023/08/spacex-hot-staging-ring-attached-to-booster-9-and-ready-for-next-orbital-launch-attempt.html
#   the engines: https://commons.wikimedia.org/wiki/File:Raptor_Sea_Level.png
#     https://commons.wikimedia.org/wiki/File:A_person_viewing_Raptor_Vacuum.jpg
# Scaled from those by eye, so estimates: every dimension below that is not the
# 9 m barrel, the 1.8 m ring, or a stage's length. Simplified: the engines'
# plumbing, the launch clamps' sockets; no logos or lettering.
#
# --render writes preview pictures.
#
# Blender frame here: +Y up the stack (toward the nose), +X right, +Z the
# ship's leeward (bare steel) side, so its heat shield faces -Z; the origin is
# on the centreline 48 m above the booster's engines' exit plane, metres. The
# game's body frame is +X right, +Y up, -Z forward, so a point (x, y, z) here
# is (x, z, -y) there: the nose is forward, the heat shield is the belly.
import bpy, bmesh, math, struct, gzip, sys, os
from mathutils import Vector as V, Matrix

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ASSETS = os.path.abspath(argv[0]) if argv else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RENDER = argv[argv.index("--render") + 1] if "--render" in argv else None
EXPORT_ONLY = "--export-only" in argv


def lerp(a, b, t):
    return a + (b - a) * t


def smoothstep(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


def hash01(k):
    """A number in 0..1 from an integer: the same every build."""
    x = math.sin(k * 127.1 + 311.7) * 43758.5453
    return x - math.floor(x)


def game(v):
    return (v.x, v.z, -v.y)


# ---------------------------------------------------------------- materials
# name: (game material id, surface pattern, linear colour, extra); ids as airframe::mat.
# The skin is bare stainless steel: game material 2 (bare metal, whose
# roughness and tone the shader varies finely, as brushed sheet does), each
# ring of the barrel a slightly different tone, the welds between them darker.
# Material 11 (exhaust) extra: 0 the engine bells outside, 1 inside them, 2 the
# injector face; material 17 (the exhaust plume, drawn in the transparent pass)
# extra: 0 heat haze, 1 the flame, 2 its core, 3 discs across it.
# Surface patterns (the ids skinstarship.wgsl knows, P_STAR_*): 25 the ship's
# skin, 26 the booster's, 27 other bare steel, 28 tiled parts off the barrel,
# 29 the engines (uv: metres from the engine's own axis), 30 grid fins, 31 the
# hot-staging ring.
SHIP, BOOST, PART, TILED, ENG, GRID, HSR = 25, 26, 27, 28, 29, 30, 31
TONES = {"steel_a": (0.60, 0.60, 0.60), "steel_b": (0.54, 0.54, 0.55), "steel_c": (0.65, 0.65, 0.64), "weld": (0.34, 0.34, 0.34)}
MATS = {
    "steel_d": (2, PART, (0.50, 0.50, 0.51), 0),  # raceways, chines, covers
    "heat": (3, PART, (0.33, 0.30, 0.27), 2),  # heat-tinted: inside the skirts
    "shield": (3, HSR, (0.20, 0.19, 0.18), 2),  # the shield over the booster's dome
    "hsr": (2, HSR, (0.55, 0.54, 0.52), 0),  # the hot-staging ring
    "hsr_in": (3, HSR, (0.22, 0.20, 0.18), 2),
    "grid": (3, GRID, (0.060, 0.058, 0.056), 0),  # the grid fins: dark, oxidised steel
    "hardware": (3, ENG, (0.22, 0.22, 0.23), 0),  # the engines' powerheads
    "tile": (10, SHIP, (0.020, 0.020, 0.022), 0),  # heat-shield tiles on the body
    "tile_b": (10, SHIP, (0.030, 0.030, 0.032), 0),
    "tiled": (10, TILED, (0.022, 0.022, 0.024), 0),  # and on the flaps and their fairings
    "dark": (10, 0, (0.03, 0.03, 0.03), 0),
    "dull": (15, 0, (0.10, 0.10, 0.105), 0),  # antennas, covers
    "bell": (11, ENG, (0.30, 0.28, 0.26), 0),
    "bell_in": (11, ENG, (0.06, 0.055, 0.05), 1),
    "injector": (11, ENG, (0.10, 0.09, 0.08), 2),
    "haze": (17, 0, (1.0, 1.0, 1.0), 0),
    "flame": (17, 0, (1.0, 0.6, 0.3), 1),
    "core": (17, 0, (0.7, 0.8, 1.0), 2),
    "disc": (17, 0, (1.0, 0.8, 0.6), 3),
}
for _n, _c in TONES.items():
    MATS[_n] = (2, SHIP, _c, 0)
    MATS["b_" + _n] = (2, BOOST, _c, 0)
    MATS["p_" + _n] = (2, PART, _c, 0)

MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("starship_" + name) or bpy.data.materials.new("starship_" + name)
        srgb = tuple(max(c, 0.0) ** (1 / 2.2) for c in col)
        m.diffuse_color = (*srgb, 0.3 if gid == 17 else 1.0)
        m["game"] = name
        MAT[name] = m


# ---------------------------------------------------------------- mesh building
class Geo:
    def __init__(self):
        self.bm = bmesh.new()
        self.mats = []
        self.facing = []  # (face, point it must face): surfaces whose outside cannot be worked out

    def mi(self, m):
        if m not in self.mats:
            self.mats.append(m)
        return self.mats.index(m)

    def face(self, vs, m, toward=None):
        try:
            f = self.bm.faces.new(vs)
        except ValueError:
            return None
        f.material_index = self.mi(m)
        if toward is not None:
            self.facing.append((f, toward))
        return f

    def loft(self, rings, m, cap0=True, cap1=True, cap_mat=None):
        """Join closed rings of equal length; a ring that is a single point closes to
        it. `m`: one finish, or a function of (segment along, side round the ring)."""
        vr = []
        for r in rings:
            if max((p - r[0]).length for p in r) < 1e-5:
                vr.append([self.bm.verts.new(r[0])])
            else:
                vr.append([self.bm.verts.new(p) for p in r])
        n = len(rings[0])
        for s, (a, b) in enumerate(zip(vr, vr[1:])):
            for i in range(n):
                j = (i + 1) % n
                mm = m(s, i) if callable(m) else m
                if len(a) == 1 and len(b) == 1:
                    continue
                if len(a) == 1:
                    self.face([a[0], b[i], b[j]], mm)
                elif len(b) == 1:
                    self.face([a[i], a[j], b[0]], mm)
                else:
                    self.face([a[i], a[j], b[j], b[i]], mm)
        if cap0 and len(vr[0]) > 2:
            self.face(vr[0], cap_mat or (m(0, 0) if callable(m) else m))
        if cap1 and len(vr[-1]) > 2:
            self.face(vr[-1], cap_mat or (m(len(vr) - 2, 0) if callable(m) else m))

    def box(self, c, h, m, basis=None):
        ax, ay, az = basis or (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1)))
        vs = [self.bm.verts.new(c + ax * (h[0] * sx) + ay * (h[1] * sy) + az * (h[2] * sz)) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            self.face([vs[k] for k in q], m)

    def plate(self, outline, normal, t, m, m_back=None, m_edge=None):
        """A flat plate: this outline (3D points in one plane) made 2t thick along
        `normal`; `m_back` is the finish of the face away from the normal."""
        normal = normal.normalized()
        a = [self.bm.verts.new(p + normal * t) for p in outline]
        b = [self.bm.verts.new(p - normal * t) for p in outline]
        self.face(a, m)
        self.face(b[::-1], m_back or m)
        n = len(outline)
        for i in range(n):
            j = (i + 1) % n
            self.face([a[i], b[i], b[j], a[j]], m_edge or m)

    def finish(self, name, smooth=38.0, pivot=None, axis=None, angle=0.0, recalc=True, parent=None):
        bm = self.bm
        if recalc:
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        for f, toward in self.facing:
            f.normal_update()
            if (toward - f.calc_center_median()).dot(f.normal) < 0:
                f.normal_flip()
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        for m in self.mats:
            me.materials.append(MAT[m])
        for p in me.polygons:
            p.use_smooth = True
        me.set_sharp_from_angle(angle=math.radians(smooth))
        ob = bpy.data.objects.new(name, me)
        COLL.objects.link(ob)
        # The hinge, in this object's own (local) frame: moving or turning the
        # object in Blender carries its hinge along.
        ob["pivot"] = list(pivot or V((0, 0, 0)))
        ob["axis"] = list((axis or V((1, 0, 0))).normalized())
        ob["angle"] = float(angle)
        if parent:
            ob["parent"] = parent
        return ob


def frame_at(t, ref=None):
    t = t.normalized()
    if ref is None:
        ref = V((0, 0, 1)) if abs(t.z) < 0.9 else V((1, 0, 0))
    u = t.cross(ref).normalized()
    return u, t.cross(u)


def tube(g, pts, r, m, n=10, caps=True, ref=None):
    rings = []
    for i, p in enumerate(pts):
        t = pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]
        u, w = frame_at(t, ref)
        rr = r(i / (len(pts) - 1)) if callable(r) else r
        rings.append([p + (u * math.cos(a) + w * math.sin(a)) * rr for a in (2 * math.pi * k / n for k in range(n))])
    g.loft(rings, m, caps, caps)


def rev(g, c, axis, prof, m, n=24, u=None, w=None):
    """Revolve the profile (radius, distance along the axis) about the axis
    through c. Which way the surface faces follows from the way the profile
    runs: outward when it goes up the axis, so trace an outside from the near
    end to the far end and an inside the other way; a step in radius faces the
    far end when it runs inward. `m`: one finish, or a function of (segment of
    the profile, segment round the ring, the angle there, the distance along
    the axis there)."""
    axis = axis.normalized()
    if u is None:
        u, w = frame_at(axis)
    rows = []
    for r, a in prof:
        if r < 1e-6:
            rows.append([g.bm.verts.new(c + axis * a)])
        else:
            rows.append([g.bm.verts.new(c + axis * a + (u * math.cos(t) + w * math.sin(t)) * r) for t in (2 * math.pi * k / n for k in range(n))])
    for s, ((r0, a0), (r1, a1)) in enumerate(zip(prof, prof[1:])):
        ra, rb = rows[s], rows[s + 1]
        if len(ra) == 1 and len(rb) == 1:
            continue
        dr, da = r1 - r0, a1 - a0
        l = math.hypot(dr, da) or 1.0
        nr, na = da / l, -dr / l
        for i in range(n):
            j = (i + 1) % n
            t = 2 * math.pi * (i + 0.5) / n
            rad = u * math.cos(t) + w * math.sin(t)
            mid = c + axis * ((a0 + a1) / 2) + rad * ((r0 + r1) / 2)
            mm = m(s, i, t, (a0 + a1) / 2) if callable(m) else m
            toward = mid + (rad * nr + axis * na) * 50.0
            if len(ra) == 1:
                g.face([ra[0], rb[i], rb[j]], mm, toward)
            elif len(rb) == 1:
                g.face([ra[i], ra[j], rb[0]], mm, toward)
            else:
                g.face([ra[i], ra[j], rb[j], rb[i]], mm, toward)


def catmull(p0, p1, p2, p3, t):
    t2, t3 = t * t, t * t * t
    return 0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3)


def spline_rows(table, i0, i1, sub):
    """Rows of a station table from station i0 to i1, Catmull-Rom between them."""
    out = []
    n = len(table)
    for i in range(i0, i1):
        a, b, c, d = table[max(i - 1, 0)], table[i], table[i + 1], table[min(i + 2, n - 1)]
        for k in range(sub):
            t = k / sub
            out.append(tuple(catmull(a[j], b[j], c[j], d[j], t) for j in range(len(b))))
    out.append(table[i1])
    return out


# ---------------------------------------------------------------- the stack
UP = V((0, 1, 0))
X, Z = V((1, 0, 0)), V((0, 0, 1))
R = 4.5            # both stages are 9 m across
N = 96             # sides round the barrel
RING = 1.8         # height of one ring of the barrel, weld to weld
WELD = 0.03        # half width of a weld line

# Stations up the stack (y).
B_EXIT = -48.0     # the booster's engines' exit plane
B_SKIRT = -47.2    # bottom of its skirt
B_PLATE = -45.4    # the thrust structure the engines hang from
B_TOP = 21.2       # top of the booster's tanks: the hot-staging ring stands on it
HSR_TOP = 23.0     # top of the hot-staging ring: where the ship sits
S_EXIT = 23.2      # the ship's engines' exit plane (inside the ring until staging)
S_SKIRT = 23.0     # bottom of the ship's skirt
S_PLATE = 26.8     # the ship's thrust structure
S_NOSE = 59.45     # where the ship's barrel becomes the nose: 13.5 m below the tip
S_TIP = 72.95      # the nose's tip
OGIVE_L = 14.0     # the nose: a tangent ogive this long, its point rounded off
OGIVE_RHO = (R * R + OGIVE_L * OGIVE_L) / (2 * R)
CAP_R = 0.653      # the ball that rounds it (tangent to the ogive)
NOSE_STEP = 1.5    # height of a ring of the nose
DOOR = (56.55, 57.45, math.radians(60), math.radians(120))  # the payload slot: stations, angles round the leeward side
# How far round from the windward side the tiles reach (station, degrees),
# straight lines between; two rows at one station are a step.
TILE_EDGE = ((23.0, 90), (32.0, 90), (32.0, 106), (35.5, 109), (36.5, 104), (56.6, 104), (56.6, 134), (57.6, 133), (60.4, 108), (60.4, 90),
             (64.6, 90), (64.6, 136), (65.6, 136), (67.0, 124), (69.0, 122), (71.1, 136), (71.1, 181), (73.5, 181))


def tile_edge(y):
    for (y0, a0), (y1, a1) in zip(TILE_EDGE, TILE_EDGE[1:]):
        if y0 <= y < y1:
            return lerp(a0, a1, (y - y0) / (y1 - y0))
    return 90.0


def tiled_at(t, y):
    """Whether tiles cover the ship at angle t (from +X toward the leeward +Z), station y."""
    d = abs((math.degrees(t) + 90.0 + 180.0) % 360.0 - 180.0)
    return d < tile_edge(y)


def ship_r(y):
    """Radius of the ship at station y."""
    if y <= S_NOSE:
        return R
    cap = S_TIP - CAP_R
    if y > cap:
        ball = math.sqrt(max(CAP_R * CAP_R - (y - cap) ** 2, 0.0))
    x = min(y - S_NOSE, OGIVE_L)
    og = max(math.sqrt(OGIVE_RHO * OGIVE_RHO - x * x) - (OGIVE_RHO - R), 0.0)
    return min(og, ball) if y > cap else og


def barrel(y0, y1, radius=lambda y: R, step=RING):
    """The profile of a barrel from y0 to y1: (radius, y) rows, a narrow pair
    at every weld; and which rows start a weld line."""
    prof, welds = [(radius(y0), y0)], set()
    y = y0 + step
    while y < y1 - 0.3:
        welds.add(len(prof))
        prof += [(radius(y - WELD), y - WELD), (radius(y + WELD), y + WELD)]
        y += step
    prof.append((radius(y1), y1))
    return prof, welds


def steel(k):
    """The tone of ring k of a barrel."""
    return ("steel_a", "steel_b", "steel_c", "steel_a", "steel_b")[int(hash01(k) * 5) % 5]


# ---------------------------------------------------------------- engines
# Raptors: a powerhead, the throat, the bell. Sea-level ones on both stages,
# three vacuum ones with their big bells round the ship's.
RAPTOR_R = 0.60    # a sea-level bell's exit radius
RAPTOR_L = B_PLATE - B_EXIT
RVAC_R = 1.17
RVAC_L = S_PLATE - S_EXIT
B_RINGS = ((3, 0.78, 0.0), (10, 2.20, 0.0), (20, 3.88, 0.0))  # the booster's 33: how many, on what radius, turned by
S_SEA = (3, 0.85, math.radians(90))                              # the ship's three sea-level engines
S_VAC = (3, 2.95, math.radians(30))                              # and three vacuum ones between them
# A bell's outline: (share of the exit radius, of the engine's length), throat to lip.
BELL = ((0.27, 0.36), (0.30, 0.39), (0.44, 0.45), (0.58, 0.52), (0.70, 0.60), (0.80, 0.69), (0.89, 0.79), (0.96, 0.90), (1.0, 1.0))
BELL_VAC = ((0.13, 0.27), (0.16, 0.30), (0.29, 0.36), (0.43, 0.43), (0.57, 0.52), (0.70, 0.62), (0.81, 0.73), (0.91, 0.86), (1.0, 1.0))
AXES = []  # every engine's axis, for the exporter: x, z, whether it is the ship's


def powerhead(g, c, out, side, top, rt, at):
    down = -UP
    # The gimbal's block, the main chamber and its injector's flange, the coolant's manifold round the throat.
    g.box(c + down * (top * 0.5), (0.13, max(top * 0.5, 0.02) + 0.02, 0.13), "hardware", (out, UP, side))
    rev(g, c + down * top, down, [(0.0, 0.0), (0.24, 0.0), (0.26, 0.06), (0.26, 0.20), (0.21, 0.24), (0.21, 0.62), (0.24, 0.66), (0.24, 0.72), (rt + 0.03, 0.86), (rt, 0.94)], "hardware", 10)
    # Its two turbopumps, and the ducts from them to the chamber and the bell.
    for s, r, l, y0 in ((1, 0.155, 0.62, 0.04), (-1, 0.135, 0.52, 0.10)):
        q = c + out * (0.36 * s) + side * (0.05 * s) + down * (top + y0)
        rev(g, q, down, [(0.0, 0.0), (r * 0.7, 0.0), (r * 0.8, l * 0.3), (r, l * 0.34), (r, l * 0.62), (r * 0.75, l * 0.7), (r * 0.6, l), (0.0, l)], "hardware", 7)
        e = q + down * l
        tube(g, [e - down * 0.05, e + down * 0.10 - out * (0.03 * s), c + out * (0.24 * s) + down * (at - 0.02)], 0.055, "hardware", n=5)
        tube(g, [q + down * (l * 0.5) + side * (r * s), q + side * (0.26 * s) - out * (0.12 * s) + down * (l * 0.45), c + side * (0.24 * s) + down * (top + 0.12)], 0.05, "hardware", n=5)


def raptor(g, c, r_exit, length, n=20, vac=False, turn=0.0, bare=False):
    """An engine hanging from c, firing down the stack; `turn`: which way its
    pumps face; `bare`: its powerhead is out of sight behind a heat shield, left out."""
    AXES.append((c.x, c.z, c.y > 0))
    down = -UP
    L = length
    bell = [(r_exit * r, a * L) for r, a in (BELL_VAC if vac else BELL)]
    rt, at = bell[0]
    out = V((math.cos(turn), 0, math.sin(turn)))
    side = out.cross(UP)
    top = at - 0.94  # the powerhead's height does not grow with the bell
    if not bare:
        powerhead(g, c, out, side, top, rt, at)
    rows = [bell[0], (rt + 0.055, at + 0.01), (rt + 0.055, at + 0.07)] + bell[1:]
    rows = [r for i, r in enumerate(rows) if i == 0 or r[1] > rows[i - 1][1] + 1e-4]
    lip = r_exit * 0.022
    rev(g, c, down, rows[:-1] + [(r_exit * 0.995, L - 0.05), (r_exit + lip, L - 0.045), (r_exit + lip, L)], "bell", n)
    if vac:
        # The hoops that stiffen the big, thin bell.
        for r, a in (bell[5], bell[6], bell[7]):
            rev(g, c, down, [(r - 0.01, a - 0.03), (r + 0.035, a - 0.02), (r + 0.045, a + 0.02), (r + 0.005, a + 0.03)], "bell", n)
    inner = len(bell[-3::-2] if n <= 20 else bell[-2::-1]) + 2
    rev(g, c, down, [(r_exit + lip, L), (r_exit * 0.985, L)] + [(r * 0.98 - 0.004, a) for r, a in (bell[-3::-2] if n <= 20 else bell[-2::-1])] + [(rt * 0.9, at - 0.02), (0.0, at - 0.02)],
        lambda seg, *_: "injector" if seg == inner else "bell_in", n)


def ring_of(count, radius, turn, y):
    return [V((radius * math.cos(turn + 2 * math.pi * k / count), y, radius * math.sin(turn + 2 * math.pi * k / count))) for k in range(count)]


# ---------------------------------------------------------------- Super Heavy
GRID_Y = 19.0                     # the grid fins' station
GRID_AT = (60.0, 120.0, 240.0, 300.0)  # round the booster (degrees from +X toward +Z): two pairs, either side of the catch pins
GRID_LEN = 4.3                    # out from the skin
GRID_D = 0.40                     # half depth of the lattice
GRID_CELL = 0.40                  # its cells, plate to plate
# A fin's outline (out from the skin, half width there): a long hexagon.
GRID_PLAN = ((0.32, 0.95), (1.05, 1.62), (3.45, 1.62), (GRID_LEN, 0.95))
CHINE_AT = (45.0, 135.0, 225.0, 315.0)
CHINE_Y = (-46.9, -23.5)
STRINGERS = 66                    # hat-section stringers round the top and the engine section
B_STR = 16.75                     # where the top ones end
PIN_Y = 17.4                      # the catch pins the tower's arms take it by


def hats(g, y0, y1, count, r=R, h=0.085, w=0.062, m="b_steel_c", skip=lambda a: False, cut0=0.10, cut1=0.02):
    """Hat-section stringers welded up a barrel, their ends cut on the slant."""
    for k in range(count):
        a = 2 * math.pi * (k + 0.5) / count
        if skip(a):
            continue
        d = V((math.cos(a), 0, math.sin(a)))
        t = d.cross(UP)
        rings = []
        for y, k1 in ((y0, 0.0), (y0 + cut0, 1.0), (y1 - cut1, 1.0), (y1, 0.0)):
            o = V((0, y, 0)) + d * (r - 0.01)
            f = 0.01 + h * k1
            rings.append([o - t * w, o + d * f - t * (w * 0.62), o + d * f + t * (w * 0.62), o + t * w])
        g.loft(rings, m, False, False)


def booster():
    g = Geo()
    prof, welds = barrel(B_SKIRT, B_TOP)
    prof = [(r, y - B_SKIRT) for r, y in prof]
    rev(g, V((0, B_SKIRT, 0)), UP, prof, lambda s, i, t, a: "b_weld" if s in welds else "b_" + steel(s // 2), N, X, Z)
    # Inside the skirt, up to the thrust structure the engines hang from.
    rev(g, V((0, B_SKIRT, 0)), UP, [(0.0, B_PLATE - B_SKIRT), (R - 0.06, B_PLATE - B_SKIRT), (R - 0.06, 0.0), (R, 0.0)],
        lambda s, *_: "dark" if s == 0 else "heat", N, X, Z)
    # The heat shield between the rim's twenty engines, a boot round each, and the well the inner thirteen swing in.
    y = -46.42
    rev(g, V((0, y, 0)), UP, [(3.26, B_PLATE - y), (3.26, 0.0), (R - 0.07, 0.0)], "heat", 60, X, Z)
    for c in ring_of(*B_RINGS[2], y):
        rev(g, c, -UP, [(0.50, -0.01), (0.47, 0.06), (0.36, 0.13), (0.33, 0.13)], "hardware", 14)
    # The forward dome, under the hot-staging ring.
    rev(g, V((0, B_TOP, 0)), UP, [(R, 0.0), (3.9, 0.10), (2.6, 0.2), (0.0, 0.25)], "heat", N // 2, X, Z)
    # Stringers stiffening the engine section and the top of the tanks.
    chine = lambda a: min(abs((math.degrees(a) - c + 180) % 360 - 180) for c in CHINE_AT) < 8.0
    hats(g, B_SKIRT + 0.12, -41.75, STRINGERS, skip=chine, cut0=0.03, cut1=0.10)
    pins = lambda a: min(abs((math.degrees(a) - c + 180) % 360 - 180) for c in (0.0, 180.0)) < 5.0
    hats(g, B_STR, B_TOP - 0.06, STRINGERS, skip=pins)
    # The rim the ring clamps to.
    rev(g, V((0, B_TOP - 0.10, 0)), UP, [(R, 0.0), (R + 0.045, 0.01), (R + 0.045, 0.09), (R, 0.10)], "p_steel_b", N, X, Z)
    # The chines down the sides, over the pressure vessels: long boxes, their tops faired in.
    for deg in CHINE_AT:
        a = math.radians(deg)
        d = V((math.cos(a), 0, math.sin(a)))
        t = d.cross(UP)
        rings = []
        for y, h, hw in ((CHINE_Y[0], 0.36, 0.48), (CHINE_Y[0] + 0.5, 0.45, 0.50), (-36.0, 0.45, 0.50), (-26.4, 0.45, 0.50), (-25.6, 0.41, 0.48), (-24.6, 0.25, 0.38), (CHINE_Y[1], 0.02, 0.20)):
            o = V((0, y, 0))
            rings.append([o + d * (R - 0.15) - t * (hw + 0.05), o + d * (R + h * 0.80) - t * hw, o + d * (R + h * 0.95) - t * (hw * 0.90), o + d * (R + h) - t * (hw * 0.72),
                          o + d * (R + h) + t * (hw * 0.72), o + d * (R + h * 0.95) + t * (hw * 0.90), o + d * (R + h * 0.80) + t * hw, o + d * (R - 0.15) + t * (hw + 0.05)])
        g.loft(rings, "steel_d")
    # The conduits up the leeward side in their clamps, and a filler line beside the next chine.
    for deg, r, y0, y1, off in ((90.0, 0.085, -41.5, 18.6, 0.17), (93.6, 0.045, -41.5, 17.2, 0.10), (20.0, 0.06, -41.5, 17.6, 0.13)):
        a = math.radians(deg)
        d = V((math.cos(a), 0, math.sin(a)))
        t = d.cross(UP)
        o = d * (R + off)
        tube(g, [d * (R - 0.1) + UP * y0, o + UP * (y0 + 0.25), o + UP * (y1 - 0.25), d * (R - 0.1) + UP * y1], r, "steel_d", n=8)
        y = y0 + 0.9
        while y < y1 - 0.6:
            g.box(d * (R + off * 0.55) + UP * y, (r + 0.05, 0.035, off * 0.55 + 0.02), "p_steel_b", (t, UP, d))
            y += 1.8 if r > 0.05 else 3.6
    # Vents just under the stringers, on their doubler plates, and slots between the stringers.
    for deg in (35.0, 145.0, 215.0, 325.0):
        a = math.radians(deg)
        d = V((math.cos(a), 0, math.sin(a)))
        t = d.cross(UP)
        g.box(d * (R + 0.006) + UP * 15.9, (0.42, 0.30, 0.012), "p_steel_b", (t, UP, d))
        rev(g, d * (R + 0.01) + UP * 15.9, d, [(0.17, 0.0), (0.15, 0.09), (0.12, 0.09), (0.11, 0.02), (0.0, 0.02)], lambda s, *_: "dark" if s > 2 else "p_steel_c", 14)
    for deg in (78.0, 258.0):
        a = 2 * math.pi * (math.floor(math.radians(deg) / (2 * math.pi) * STRINGERS)) / STRINGERS
        d = V((math.cos(a), 0, math.sin(a)))
        g.box(d * (R + 0.02) + UP * 19.4, (0.085, 0.42, 0.045), "dark", (d.cross(UP), UP, d))
    # The catch pins, between each pair of grid fins.
    for s in (1, -1):
        tube(g, [V((s * (R - 0.2), PIN_Y, 0)), V((s * (R + 0.75), PIN_Y, 0))], 0.20, "p_steel_b", n=16)
        tube(g, [V((s * (R + 0.68), PIN_Y, 0)), V((s * (R + 0.76), PIN_Y, 0))], 0.25, "p_steel_b", n=16)
        g.box(V((s * (R + 0.10), PIN_Y - 0.30, 0)), (0.20, 0.42, 0.36), "steel_d")
    g.finish("booster body", smooth=32)

    # The engines: three in the middle and ten round them that gimbal, twenty fixed round the rim.
    for name, rings in (("booster centre engines", B_RINGS[:2]), ("booster outer engines", B_RINGS[2:])):
        g = Geo()
        for count, radius, turn in rings:
            for c in ring_of(count, radius, turn, B_PLATE):
                raptor(g, c, RAPTOR_R, RAPTOR_L, turn=math.atan2(c.z, c.x) + math.pi / 2, bare=count == 20)
        g.finish(name, smooth=30, pivot=V((0, B_PLATE, 0)), axis=X)

    # Grid fins: a deep lattice of thin plates in a frame, standing straight
    # out; the edges underneath scalloped between the crossings.
    for k, deg in enumerate(GRID_AT):
        a = math.radians(deg)
        d = V((math.cos(a), 0, math.sin(a)))
        t = d.cross(UP)
        root = V((0, GRID_Y, 0)) + d * R
        g = Geo()
        plan = [(s, -w) for s, w in GRID_PLAN] + [(s, w) for s, w in GRID_PLAN[::-1]]
        at = lambda s, w, y: root + d * s + t * w + UP * y

        def plate(p, q, th, marks=None):
            """A plate on edge from p to q; `marks`: where along it (0..1) others cross."""
            l = math.hypot(q[0] - p[0], q[1] - p[1])
            if l < 0.05:
                return
            nx, nw = -(q[1] - p[1]) / l * th, (q[0] - p[0]) / l * th
            row = [(0.0, -GRID_D), (1.0, -GRID_D)]
            if marks:
                m = [0.0] + [u for u in marks if 0.02 < u < 0.98] + [1.0]
                row = []
                for u0, u1 in zip(m, m[1:]):
                    short = (u1 - u0) * l < 0.2
                    row += [(u0, -GRID_D)] + ([] if short else [(lerp(u0, u1, 0.28), -GRID_D + 0.10), (lerp(u0, u1, 0.72), -GRID_D + 0.10)])
                row.append((1.0, -GRID_D))
            cols = []
            for u, y in row:
                s, w = lerp(p[0], q[0], u), lerp(p[1], q[1], u)
                cols.append([g.bm.verts.new(at(s + nx * i, w + nw * i, h)) for i in (1, -1) for h in (y, GRID_D)])
            for c0, c1 in zip(cols, cols[1:]):
                for i, j in ((0, 1), (1, 3), (3, 2), (2, 0)):
                    g.face([c0[i], c0[j], c1[j], c1[i]], "grid")

        for p, q in zip(plan, plan[1:] + plan[:1]):
            plate(p, q, 0.035)
        # Two families of plates crossing at right angles, cut off at the frame.
        lines = {1: [], -1: []}
        for sign in (1, -1):
            c0 = -3.2 + (0.1 if sign > 0 else 0.0)
            while c0 < GRID_LEN + 3.2:
                pts = []  # the line s + sign * w = c0, clipped to the frame
                for (sa, wa), (sb, wb) in zip(plan, plan[1:] + plan[:1]):
                    fa, fb = sa + sign * wa - c0, sb + sign * wb - c0
                    if (fa < 0) != (fb < 0):
                        u = fa / (fa - fb)
                        pts.append((lerp(sa, sb, u), lerp(wa, wb, u)))
                if len(pts) == 2:
                    lines[sign].append((c0, sorted(pts)))
                c0 += GRID_CELL * math.sqrt(2)
        for sign in (1, -1):
            for c0, (p, q) in lines[sign]:
                marks = []
                for c1, _ in lines[-sign]:
                    s = (c0 + c1) / 2  # where the two lines cross
                    if q[0] - p[0] > 1e-6:
                        marks.append((s - p[0]) / (q[0] - p[0]))
                plate(p, q, 0.012, sorted(marks))
        # The root: the shaft it turns on, its hub under the fin and the plate on the skin.
        tube(g, [root - d * 0.3, root + d * 0.42], 0.30, "grid", n=16)
        rings = []
        for u in (0.0, 0.25, 0.5, 0.72, 0.9, 1.0):
            r = math.sqrt(max(1.0 - u * u, 0.0))
            rings.append([root - UP * (0.34 + 0.62 * u) + d * (0.02 + max(0.40 * r * math.sin(b), 0.0)) + t * (0.44 * r * math.cos(b)) for b in (math.pi * j / 8 for j in range(9))])
        g.loft(rings, "steel_d", True, False)
        g.box(root + d * 0.03, (0.72, 0.60, 0.05), "p_steel_b", (t, UP, d))
        g.finish(f"booster grid fin {k + 1}", smooth=30, pivot=root, axis=d)

    # The hot-staging ring: two rows of slots between stringers, which the
    # ship's engines fire through as it leaves, four solid bays between them,
    # and the shield over the booster's dome, a cone with a flat top.
    g = Geo()
    h = HSR_TOP - B_TOP
    c = V((0, B_TOP, 0))
    bays = STRINGERS
    rows = ((0.16, 0.86), (0.96, 1.62))
    wall = 0.035
    for k in range(bays):
        a0, a1 = 2 * math.pi * (k + 0.5) / bays, 2 * math.pi * (k + 1.5) / bays
        am, half = (a0 + a1) / 2, (a1 - a0) / 2
        at = lambda u, y, r: V((r * math.cos(am + half * u), B_TOP + y, r * math.sin(am + half * u)))
        q = (k + 0.5) / bays * 4
        solid = min(abs(q - round(q)), 1) < 0.058
        for r, m, face_out in ((R, "hsr", 1), (R - wall, "hsr_in", -1)):
            face = lambda vs: g.face([g.bm.verts.new(p) for p in vs], m, vs[0] * (1.0 + face_out * 0.5) - UP * (vs[0].y * face_out * 0.5))
            if solid:
                face([at(-1, 0, r), at(1, 0, r), at(1, h, r), at(-1, h, r)])
                continue
            y = 0.0
            for y0, y1 in rows:
                face([at(-1, y, r), at(1, y, r), at(1, y0, r), at(-1, y0, r)])
                y = y1
                # Round the slot: its corners cut.
                o = 0.66
                b = 0.10
                inner = [(-o + 0.24, y0), (o - 0.24, y0), (o, y0 + b), (o, y1 - b), (o - 0.24, y1), (-o + 0.24, y1), (-o, y1 - b), (-o, y0 + b)]
                outer = [(-1, y0), (1, y0), (1, y0 + b), (1, y1 - b), (1, y1), (-1, y1), (-1, y1 - b), (-1, y0 + b)]
                for i in range(8):
                    j = (i + 1) % 8
                    face([at(*p, r) for p in (outer[i], outer[j], inner[j], inner[i])])
                    if face_out > 0:
                        vs = [g.bm.verts.new(p) for p in (at(*inner[i], R), at(*inner[j], R), at(*inner[j], R - wall), at(*inner[i], R - wall))]
                        g.face(vs, "hsr_in", at(0, (y0 + y1) / 2, R - wall / 2))
            face([at(-1, y, r), at(1, y, r), at(1, h, r), at(-1, h, r)])
    hats(g, B_TOP + 0.10, HSR_TOP - 0.09, bays, h=0.07, w=0.055, m="hsr", cut0=0.03, cut1=0.03)
    for y0, y1, r1 in ((0.0, 0.09, R + 0.055), (h - 0.08, h, R + 0.05)):
        rev(g, c, UP, [(R, y0), (r1, y0 + 0.005), (r1, y1), (R - 0.14, y1), (R - 0.14, y1 - 0.06), (R - wall, y1 - 0.06)], "hsr", N, X, Z)
    rev(g, c, UP, [(R - 0.05, 0.22), (4.15, 0.24), (2.30, 1.52), (2.24, 1.55), (0.0, 1.57)], "shield", N // 2, X, Z)
    g.finish("booster hot stage ring", smooth=30)


# ---------------------------------------------------------------- Starship
# The flaps: (out from the centreline, station) corners of the right one, the
# first two along the hinge. They lie in the plane between the heat shield and
# the bare steel; a positive angle folds them toward the leeward side.
FWD_FLAP = [(4.92, 60.5), (3.62, 67.3), (7.30, 63.9), (7.30, 60.65)]
AFT_FLAP = [(4.92, 23.35), (4.92, 35.8), (9.00, 31.3), (9.00, 23.35)]
FLAP_T = (0.25, 0.15)  # half thickness at the hinge, at the far edge


def inset(poly, e):
    """A convex outline (2D) drawn in by e."""
    n = len(poly)
    area = sum(poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1] for i in range(n))
    sg = 1.0 if area > 0 else -1.0
    ls = []
    for i in range(n):
        (x0, y0), (x1, y1) = poly[i], poly[(i + 1) % n]
        l = math.hypot(x1 - x0, y1 - y0)
        nx, ny = -(y1 - y0) / l * sg, (x1 - x0) / l * sg
        ls.append((nx, ny, nx * x0 + ny * y0 + e))
    out = []
    for i in range(n):
        a, b = ls[i - 1], ls[i]
        det = a[0] * b[1] - a[1] * b[0]
        out.append(((a[2] * b[1] - a[1] * b[2]) / det, (a[0] * b[2] - a[2] * b[0]) / det))
    return out


def flap(g, outline, s):
    """A flap: tapering toward its outer edge, its edges round; bare steel on
    the leeward face inside a border of the tiles that wrap round from windward."""
    (hx0, hy0), (hx1, hy1) = outline[0], outline[1]
    l = math.hypot(hx1 - hx0, hy1 - hy0)
    far = max(x for x, _ in outline)

    def half(x, y):
        d = abs((x - hx0) * (hy1 - hy0) - (y - hy0) * (hx1 - hx0)) / l
        return lerp(FLAP_T[0], FLAP_T[1], min(d / (far - 4.3), 1.0))

    prof = ((0.12, -1.0), (0.055, -0.90), (0.015, -0.62), (0.0, 0.0), (0.015, 0.62), (0.055, 0.90), (0.12, 1.0), (0.27, 1.02), (0.275, 0.94))
    rings = []
    for e, z in prof:
        rings.append([V((s * x, y, half(x, y) * z)) for x, y in inset(outline, e)])
    vr = [[g.bm.verts.new(p) for p in r] for r in rings]
    for a, b in zip(vr, vr[1:]):
        for i in range(4):
            j = (i + 1) % 4
            g.face([a[i], a[j], b[j], b[i]], "tiled")
    g.face(vr[0], "tiled")
    g.face(vr[-1], "p_steel_a")


def flap_root(g, outline, s, top):
    """The fixed fairing a flap hinges on: bare steel to leeward, tiled to
    windward, a dark gap with the hinge's arms across it, a tiled cap over the top end."""
    (hx0, hy0), (hx1, hy1) = outline[0], outline[1]
    hx = lambda y: lerp(hx0, hx1, (y - hy0) / (hy1 - hy0))
    rows = []
    ys = [lerp(hy0 - 0.02, hy1, k / 10) for k in range(11)]
    for y in ys:
        r, x = ship_r(y), hx(y)
        rows.append([V((s * u, y, w)) for u, w in ((r - 0.035, 0.52), (x - 0.24, 0.26), (x - 0.18, 0.20), (x - 0.18, -0.20), (x - 0.24, -0.28), (r - 0.035, -0.52))])
    g.loft(rows, lambda _s, i: ("p_steel_b", "dark", "dark", "tiled", "tiled", "dark")[i], True, False, cap_mat="dark")
    # The hinge's shaft and the arms between the two.
    tube(g, [V((s * (hx(y) - 0.10), y, 0.0)) for y in (hy0 + 0.15, hy1 - 0.15)], 0.10, "dark", n=8)
    ax = V((s * (hx1 - hx0), hy1 - hy0, 0)).normalized()
    for f in (0.10, 0.48, 0.88):
        y = lerp(hy0, hy1, f)
        g.box(V((s * (hx(y) - 0.12), y, 0.07)), (0.17, 0.11, 0.17), "steel_d", (ax.cross(Z), ax, Z))
    # The cap: over the flap's top corner, running up into the skin.
    rows = []
    for f in (0.0, 0.10, 0.30, 0.55, 0.80, 1.0):
        y = hy1 + 0.04 + (top - hy1) * f
        r = ship_r(y)
        x = lerp(hx(hy1) + 0.42, r + 0.02, 1.0 - (1.0 - f) ** 1.6) - (0.10 if f == 0.0 else 0.0)
        w = 0.40 * math.sqrt(max(1.0 - f ** 1.7, 0.0)) + 0.04
        rows.append([V((s * u, y, v)) for u, v in ((r - 0.35, w * 1.45), (lerp(r - 0.35, x, 0.62), w * 1.10), (lerp(r - 0.35, x, 0.90), w * 0.62), (x, 0.0),
                                                    (lerp(r - 0.35, x, 0.90), -w * 0.62), (lerp(r - 0.35, x, 0.62), -w * 1.10), (r - 0.35, -w * 1.45))])
    g.loft(rows, "tiled", True, True, cap_mat="dark")


def ship_skin(s, i, t, a, welds, y0):
    y = y0 + a
    if tiled_at(t, y):
        # (Tiles replaced since the last flight are a shade lighter.)
        return "tile_b" if s not in welds and hash01(i * 7 + s * 131) > 0.86 else "tile"
    return "weld" if s in welds else steel(s // 2 + 50)


def ship():
    g = Geo()
    prof, welds = barrel(S_SKIRT, S_NOSE)
    # The nose: an ogive, its rings closer together toward the tip.
    y = S_NOSE
    rows = []
    k = 1
    while y < S_TIP - 0.75:
        y1 = min(S_NOSE + NOSE_STEP * k, S_TIP - 0.7)
        rows += [lerp(y, y1, 0.34), lerp(y, y1, 0.67), y1]
        y, k = y1, k + 1
    rows += [S_TIP - CAP_R * (1.0 - math.sin(math.radians(a))) for a in (12, 30, 48, 64, 78)]
    prof += [(ship_r(y), y) for y in rows] + [(0.0, S_TIP)]
    prof = [(r, y - S_SKIRT) for r, y in prof]
    rev(g, V((0, S_SKIRT, 0)), UP, prof, lambda s, i, t, a: ship_skin(s, i, t, a, welds, S_SKIRT), N, X, Z)
    # Inside the skirt, up to the thrust structure, with its frames and stringers.
    rev(g, V((0, S_SKIRT, 0)), UP, [(0.0, S_PLATE - S_SKIRT), (R - 0.05, S_PLATE - S_SKIRT), (R - 0.05, 0.0), (R, 0.0)],
        lambda s, *_: "dark" if s == 0 else "heat", N, X, Z)
    for y in (0.9, 2.0, 3.0):
        rev(g, V((0, S_SKIRT + y, 0)), UP, [(R - 0.05, 0.06), (R - 0.18, 0.05), (R - 0.18, 0.0), (R - 0.05, -0.01)], "heat", N // 2, X, Z)
    # A shield across the bay at the engines' throats, open round the middle three.
    y = S_PLATE - 0.75
    rev(g, V((0, y, 0)), UP, [(1.62, 0.5), (1.62, 0.0), (R - 0.05, 0.0)], "heat", 48, X, Z)
    # The cover over the lines up the leeward side, in lengths, with a strap at each joint.
    y = 27.6
    while y < 53.0:
        y1 = min(y + 3.6, 53.0)
        g.loft([[V((u, v, w)) for u, w in ((-0.21, R - 0.02), (-0.19, R + 0.10), (-0.13, R + 0.14), (0.13, R + 0.14), (0.19, R + 0.10), (0.21, R - 0.02))] for v in (y + 0.02, y1 - 0.02)], "steel_d")
        g.box(V((0, y, R + 0.06)), (0.24, 0.045, 0.105), "p_steel_b")
        y = y1
    tube(g, [V((0.42, y, R + 0.045)) for y in (27.6, 55.4)], 0.045, "steel_d", n=6)
    # The plate the tower's arm fills the ship through.
    g.box(V((0, 25.6, R + 0.035)), (0.62, 0.95, 0.06), "steel_d")
    for x, y, r in ((-0.28, 25.95, 0.17), (0.28, 25.95, 0.17), (0.0, 25.25, 0.12), (-0.36, 25.05, 0.07), (0.36, 25.05, 0.07)):
        rev(g, V((x, y, R + 0.09)), Z, [(r, 0.0), (r, 0.06), (r * 0.8, 0.06), (r * 0.75, 0.01), (0.0, 0.01)], lambda s, *_: "dark" if s > 2 else "p_steel_c", 12)
    # The slot the satellites leave by: its frame, and the door in it.
    for y in (DOOR[0], DOOR[1]):
        tube(g, [V((math.cos(a), 0, math.sin(a))) * (R + 0.012) + UP * y for a in (lerp(DOOR[2], DOOR[3], k / 12) for k in range(13))], 0.035, "p_steel_b", n=6)
    for a in (DOOR[2], DOOR[3]):
        tube(g, [V((math.cos(a), 0, math.sin(a))) * (R + 0.012) + UP * y for y in DOOR[:2]], 0.035, "p_steel_b", n=6)
    # Round vents on the leeward side, and the antennas on the nose.
    for deg, y in ((62.0, 50.9), (60.0, 31.4), (128.0, 44.0)):
        a = math.radians(deg)
        d = V((math.cos(a), 0, math.sin(a)))
        rev(g, d * (R - 0.02) + UP * y, d, [(0.34, 0.0), (0.33, 0.055), (0.27, 0.06), (0.25, 0.035), (0.0, 0.035)], lambda s, *_: "dark" if s > 1 else "p_steel_b", 20)
    for deg, y, hw, hh in ((74.0, 62.2, 0.17, 0.30), (106.0, 62.2, 0.17, 0.30), (74.0, 63.6, 0.17, 0.30), (106.0, 63.6, 0.17, 0.30), (68.0, 69.0, 0.055, 0.20), (112.0, 69.0, 0.055, 0.20), (90.0, 69.0, 0.055, 0.20)):
        a = math.radians(deg)
        d = V((math.cos(a), 0, math.sin(a)))
        r0, r1 = ship_r(y - hh), ship_r(y + hh)
        up = (d * (r1 - r0) + UP * (2 * hh)).normalized()
        n = d.cross(UP).cross(up) * -1.0
        n = n if n.dot(d) > 0 else -n
        g.box(d * ((r0 + r1) / 2 + 0.02) + UP * y, (hw, hh, 0.03), "dull" if hw > 0.1 else "dark", (d.cross(UP), up, n))
    # The fairings the flaps hinge on.
    for outline, top in ((FWD_FLAP, 69.0), (AFT_FLAP, 37.7)):
        for s in (1, -1):
            flap_root(g, outline, s, top)
    g.finish("ship body", smooth=32)

    for name, outline in (("forward flap", FWD_FLAP), ("aft flap", AFT_FLAP)):
        for s, side in ((1, "right"), (-1, "left")):
            g = Geo()
            flap(g, outline, s)
            (x0, y0), (x1, y1) = outline[0], outline[1]
            hinge = (V((x1, y1, 0.0)) - V((x0, y0, 0.0))).normalized()
            # Round the hinge a positive angle takes the tip toward +Z: the two sides turn opposite ways.
            axis = -hinge if s > 0 else V((-hinge.x, hinge.y, hinge.z))
            g.finish(f"ship {side} {name}", smooth=30, pivot=V((s * x0, y0, 0.0)), axis=axis)

    g = Geo()
    for c in ring_of(S_SEA[0], S_SEA[1], S_SEA[2], S_PLATE):
        raptor(g, c + V((0, S_EXIT + RAPTOR_L - S_PLATE, 0)), RAPTOR_R, RAPTOR_L, n=22, turn=math.atan2(c.z, c.x))
        tube(g, [c, c + V((0, S_EXIT + RAPTOR_L - S_PLATE, 0))], 0.20, "hardware", n=10)
    g.finish("ship sea level engines", smooth=30, pivot=V((0, S_EXIT + RAPTOR_L, 0)), axis=X)
    g = Geo()
    for c in ring_of(S_VAC[0], S_VAC[1], S_VAC[2], S_PLATE):
        raptor(g, c, RVAC_R, RVAC_L, n=32, vac=True, turn=math.atan2(c.z, c.x) + math.pi)
    g.finish("ship vacuum engines", smooth=30, pivot=V((0, S_PLATE, 0)), axis=X)


# ---------------------------------------------------------------- exhaust
# One plume for each stage on the centreline, drawn in the game's transparent
# pass: shells and discs whose brightness the shader works out from the
# engines (material 17). Haze first, then the flame, its core and the discs:
# they are drawn in this order. Distance down from the exit plane, radius.
B_PLUME = (
    [(-0.3, 4.3), (5.0, 5.2), (20.0, 6.5), (45.0, 7.0), (70.0, 5.6), (85.0, 2.6), (90.0, 0.0)],
    [(-0.5, 4.2), (4.0, 4.5), (15.0, 4.2), (30.0, 3.4), (45.0, 2.3), (58.0, 1.0), (64.0, 0.0)],
    [(-0.5, 3.2), (5.0, 3.0), (15.0, 2.3), (28.0, 1.2), (36.0, 0.0)],
    (4.0, 50.0, 56.0),  # discs: the widest one's radius, how far down they go, where the cone they fill would end
)
S_PLUME = (
    [(-0.2, 3.9), (3.0, 4.6), (10.0, 5.4), (22.0, 5.2), (32.0, 3.2), (38.0, 0.0)],
    [(-0.3, 3.7), (2.0, 3.9), (8.0, 3.5), (15.0, 2.6), (22.0, 1.3), (28.0, 0.0)],
    [(-0.3, 2.6), (3.0, 2.4), (8.0, 1.6), (13.0, 0.7), (16.0, 0.0)],
    (3.4, 22.0, 26.0),
)


def plume(name, y_exit, shells):
    g = Geo()
    c = V((0, y_exit, 0))
    haze, flame, core, (disc_r, disc_len, cone) = shells
    for prof, m, n, sub in ((haze, "haze", 24, 2), (flame, "flame", 28, 3), (core, "core", 24, 3)):
        rows = spline_rows(prof, 0, len(prof) - 1, sub)
        rev(g, c, -UP, [(max(r, 0.0), a) for a, r in rows], m, n, X, Z)
    for k in range(14):
        a = 0.6 + (disc_len - 0.6) * (k / 13) ** 1.3
        rev(g, c, -UP, [(0.0, a), (disc_r * (1.0 - a / cone), a)], "disc", 24, X, Z)
    ob = g.finish(name, smooth=80, recalc=False)
    ob.hide_render = True
    ob.display_type = "WIRE"


# ---------------------------------------------------------------- export
# Every piece the game looks for; other objects are ignored.
EXPECTED = ["booster body", "booster centre engines", "booster outer engines", "booster hot stage ring", "booster plume"] + [f"booster grid fin {k}" for k in (1, 2, 3, 4)] + [
    "ship body", "ship sea level engines", "ship vacuum engines", "ship plume"] + [f"ship {s} {n} flap" for s in ("left", "right") for n in ("forward", "aft")]


def game_mat(m):
    """Which game material a Blender material is: its "game" property, its starship_ name, or else steel."""
    if m is None:
        return "steel_a"
    name = m.get("game") or (m.name[9:].split(".")[0] if m.name.startswith("starship_") else None)
    return name if name in MATS else "steel_a"


def export(path):
    out = bytearray(b"FFAC")
    obs = [o for o in COLL.all_objects if o.type == "MESH"]
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"starship export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
    deps = bpy.context.evaluated_depsgraph_get()
    out += struct.pack("<II", 2, len(obs))  # (version 2: with a uv)
    total = 0
    lo, hi = V((1e9, 1e9, 1e9)), V((-1e9, -1e9, -1e9))
    for ob in obs:
        ob_eval = ob.evaluated_get(deps)
        me = ob_eval.to_mesh()  # with its modifiers applied
        mw = ob.matrix_world
        nm = mw.to_3x3().inverted().transposed()
        pivot = mw @ V(ob.get("pivot", (0, 0, 0)))
        axis = (mw.to_3x3() @ V(ob.get("axis", (1, 0, 0)))).normalized()
        me.calc_loop_triangles()
        verts, index, idx = [], [], {}
        for tri in me.loop_triangles:
            mat = game_mat(me.materials[tri.material_index] if tri.material_index < len(me.materials) else None)
            gid, pat, col, extra = MATS[mat]
            for k in range(3):
                vi = tri.vertices[k]
                n = (nm @ V(tri.split_normals[k])).normalized()
                key = (vi, round(n.x, 3), round(n.y, 3), round(n.z, 3), mat)
                if key not in idx:
                    p = mw @ me.vertices[vi].co
                    if "plume" not in ob.name:
                        lo, hi = V(map(min, lo, p)), V(map(max, hi, p))
                    idx[key] = len(verts)
                    # (An engine's: metres from its own axis, across, for the shader.)
                    uv = (0.0, 0.0)
                    if pat == ENG and AXES:
                        ex, ez, _ = min((e for e in AXES if e[2] == (p.y > 0)), key=lambda e: (p.x - e[0]) ** 2 + (p.z - e[1]) ** 2)
                        uv = (p.x - ex, p.z - ez)
                    verts.append((*game(p), *game(n), *col, float(gid), float(pat), 0.3, float(extra), *uv))
                index.append(idx[key])
        ob_eval.to_mesh_clear()
        name = ob.name.encode()
        out += struct.pack("<I", len(name)) + name
        out += struct.pack("<7f", *game(pivot), *game(axis), float(ob.get("angle", 0.0)))
        out += struct.pack("<I", len(verts))
        for v in verts:
            out += struct.pack("<15f", *v)
        out += struct.pack("<I", len(index))
        out += struct.pack("<%dI" % len(index), *index)
        total += len(index) // 3
        print(f"  {ob.name}: {len(verts)} vertices, {len(index) // 3} triangles, pivot {tuple(round(c, 3) for c in pivot)}, axis {tuple(round(c, 3) for c in axis)}")
    with gzip.open(path, "wb", compresslevel=9) as f:
        f.write(bytes(out))
    print("wrote", path, len(out), "bytes raw,", total, "triangles")
    print("bounds without the plumes (Blender frame):", tuple(round(c, 2) for c in lo), "to", tuple(round(c, 2) for c in hi))


# ---------------------------------------------------------------- pictures
def render_previews(outdir):
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "MATERIAL"
    sc.display.shading.show_cavity = True
    sc.render.film_transparent = False
    cam_data = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", cam_data)
    sc.collection.objects.link(cam)
    sc.camera = cam
    cam_data.clip_start, cam_data.clip_end = 0.5, 3000.0
    mid = V((0, (B_EXIT + S_TIP) / 2, 0))
    ship_mid = V((0, (S_SKIRT + S_TIP) / 2, 0))
    tall, wide = (800, 1280), (1280, 800)
    # name, eye, lens, what it looks at, picture size, which stage to leave out
    views = (
        ("stack_side", V((235, 12.5, 0)), 50, mid, tall, None),
        ("stack_windward", V((0, 12.5, -235)), 50, mid, tall, None),
        ("stack_three_quarter", V((150, 45, -150)), 50, mid, tall, None),
        ("stack_leeward", V((-120, 60, 170)), 50, mid, tall, None),
        ("booster_engines", V((9, -66, -9)), 35, V((0, -47, 0)), wide, None),
        ("grid_fins", V((26, 31, -18)), 40, V((0, 19.5, 0)), wide, None),
        ("ship", V((75, 55, -75)), 50, ship_mid, tall, "booster"),
        ("ship_leeward", V((-60, 60, 85)), 50, ship_mid, tall, "booster"),
        ("ship_engines", V((7, 9, -7)), 35, V((0, 24.5, 0)), wide, "booster"),
    )
    obs = list(COLL.all_objects)
    for name, eye, lens, look, (w, h), leave_out in views:
        for o in obs:
            o.hide_render = "plume" in o.name or (leave_out is not None and o.name.startswith(leave_out))
        fwd = (look - eye).normalized()
        up = UP if abs(fwd.y) < 0.95 else Z
        right = fwd.cross(up).normalized()
        cam.location = eye
        cam.rotation_euler = Matrix((right, right.cross(fwd), -fwd)).transposed().to_euler()
        cam_data.lens = lens
        sc.render.resolution_x, sc.render.resolution_y = w, h
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)
    for o in obs:
        o.hide_render = "plume" in o.name


def main():
    global COLL
    if EXPORT_ONLY:
        # Export the .blend that is open, edits and all, without rebuilding anything.
        for count, radius, turn, up in (*((*b, False) for b in B_RINGS), (*S_SEA, True), (*S_VAC, True)):
            AXES.extend((c.x, c.z, up) for c in ring_of(count, radius, turn, 0.0))
        COLL = bpy.data.collections.get("Starship")
        if COLL is None:
            raise SystemExit("starship export: no 'Starship' collection in this file (open assets/blender/starship.blend)")
        export(os.path.join(ASSETS, "starship.bin.gz"))
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("Starship")
        bpy.context.scene.collection.children.link(COLL)
        make_materials()
        booster()
        plume("booster plume", B_EXIT, B_PLUME)
        ship()
        plume("ship plume", S_EXIT, S_PLUME)
        os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0  # no starship.blend1 beside it
        export(os.path.join(ASSETS, "starship.bin.gz"))
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "starship.blend"))
    if RENDER:
        render_previews(RENDER)


main()
