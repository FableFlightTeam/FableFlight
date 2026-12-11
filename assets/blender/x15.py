# The North American X-15 for FableFlight, built procedurally in Blender.
#
#   blender -b --factory-startup --python assets/blender/x15.py -- <repo>/assets [--render <dir>]
#
# Builds the airframe from lofted sections and thin lifting surfaces, one
# object per piece that moves or breaks off on its own, saves it as
# assets/blender/x15.blend and exports assets/x15.bin.gz, which
# src/aircraft/x15 loads. That rebuild starts from scratch, so it throws away
# anything edited by hand in the .blend. To keep hand edits, export the .blend
# as it stands instead (save it first):
#
#   blender -b assets/blender/x15.blend --python assets/blender/x15.py -- <repo>/assets --export-only
#
# Keep the piece names and the "X-15" collection: the game finds pieces by
# name (EXPECTED below; PIECES in Rust); each object records its hinge in its
# own frame (custom properties "pivot", "axis", "angle"), as sr71.py's do.
# The toolkit (Geo and what follows it) is the Hornet's and the Blackbird's.
#
# The variant: the standard X-15 (X-15-1 and -3 as flown from 1961 with the
# XLR99 and the "Q-ball" nose), not the lengthened X-15A-2.
# The skin uses the four projections from x15_paint.py.
#
# Sources (see docs/x15.md for the figures and what is estimated):
# - NASA TM X-518 (McKay & Scott, 1961), table I and the three-view, fig. 2:
#   https://ntrs.nasa.gov/api/citations/19630002687/downloads/19630002687.pdf
# - Wikipedia's specifications (from the X-15 flight records): 49 ft 2 in
#   long with the Q-ball nose, 22 ft 4 in span, 11 ft 6 in tall on its gear
#   without the ventral.
# - Photographs of the aircraft (NASA E-5258, and others in the TM).
#
# Stations below are in feet from the tip of the nose, as the three-view was
# measured, turned into metres by Y(); heights in feet from the fuselage
# reference line by Z(). The centre of gravity is at station 29.6 ft (19% of
# the mean chord, the landings' 17.3 to 19.4%) on the reference line.
#
# Blender frame here: +X right, +Y forward (nose), +Z up, origin at the centre
# of gravity, metres. The game's body frame is +X right, +Y up, -Z forward,
# so a point (x, y, z) here is (x, z, -y) there.
import math, struct, gzip, sys, os
# (x15_paint.py imports this file outside Blender for its geometry, with stand-ins for these)
import bpy, bmesh
from mathutils import Vector as V, Matrix

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ASSETS = os.path.abspath(argv[0]) if argv else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RENDER = argv[argv.index("--render") + 1] if "--render" in argv else None
EXPORT_ONLY = "--export-only" in argv

FT = 0.3048
CG_FT = 29.6


def Y(ft):
    """A station (ft from the nose's tip) as Blender y (m forward of the CG)."""
    return (CG_FT - ft) * FT


def Z(ft):
    """A height (ft above the fuselage reference line) in metres."""
    return ft * FT


def lerp(a, b, t):
    return a + (b - a) * t


def smoothstep(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


def M(v, s):
    """Mirror to side s (+1 right, -1 left)."""
    return V((v.x * s, v.y, v.z))


def game(v):
    return (v.x, v.z, -v.y)


# ---------------------------------------------------------------- materials
# name: (game material id, surface pattern, linear colour, extra); ids as airframe::mat.
# Pattern 17 samples the aircraft paint atlas in body coordinates.
# Material 11 (exhaust) extra: 0 the nozzle outside, 1 inside it; material 17
# (the exhaust plume, drawn in the transparent pass) extra: 0 haze, 1 flame,
# 2 core, 3 discs across it.
MATS = {
    "skin": (15, 17, (0.016, 0.016, 0.018), 0),       # the black heat-resistant paint: semi-gloss, heat-dulled (plane.wgsl x15_rough)
    "seam": (15, 0, (0.024, 0.024, 0.026), 0),       # the raised butt straps at the skin's joints
    "rivet": (12, 0, (0.045, 0.045, 0.048), 0),      # flush-head fasteners, painted over
    "port": (10, 0, (0.006, 0.006, 0.007), 0),       # reaction control and Q-ball ports
    "qball": (3, 0, (0.27, 0.265, 0.26), 0),         # the Q-ball's gimballed sphere: bare Inconel, like the cone round it
    "nosecone": (3, 0, (0.30, 0.29, 0.28), 0),       # the bare Inconel X nose cone round it, heat-tinted
    "bare": (3, 0, (0.22, 0.215, 0.21), 0),          # unpainted panels: round the reaction control ports
    "glass": (7, 0, (0.10, 0.10, 0.10), 0),
    "inside": (10, 0, (0.03, 0.03, 0.033), 0),       # the canopy's lining, the tub
    "exhaust": (11, 0, (0.26, 0.23, 0.20), 0),       # the XLR99's tube-wall nozzle
    "nozzle_in": (11, 0, (0.07, 0.065, 0.06), 1),
    "base": (3, 0, (0.08, 0.075, 0.07), 0),          # the base round the nozzle, sooted steel
    "strut": (3, 0, (0.50, 0.50, 0.51), 0),          # the gear: bare steel and Inconel
    "skid": (3, 0, (0.40, 0.40, 0.41), 0),           # 4130 steel skids, scuffed
    "chrome": (3, 0, (0.85, 0.86, 0.88), 1),
    "steel": (3, 0, (0.32, 0.32, 0.33), 0),
    "rubber": (4, 0, (0.03, 0.03, 0.03), 0),
    "hub": (2, 0, (0.55, 0.55, 0.53), 0),
    "well": (2, 0, (0.40, 0.41, 0.42), 0),
    "haze": (17, 0, (1.0, 1.0, 1.0), 0),
    "flame": (17, 0, (1.0, 0.6, 0.3), 1),
    "core": (17, 0, (0.7, 0.8, 1.0), 2),
    "disc": (17, 0, (1.0, 0.8, 0.6), 3),
    "glass_skip": (10, 0, (0.03, 0.03, 0.033), 0),  # (the lining where the windows are: left out on export)
}

MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("x15_" + name) or bpy.data.materials.new("x15_" + name)
        srgb = tuple(max(c, 0.0) ** (1 / 2.2) for c in col)
        m.diffuse_color = (*srgb, 0.3 if gid in (7, 17) else 1.0)
        m["game"] = name
        MAT[name] = m


# ---------------------------------------------------------------- mesh building (sr71.py's)
class Geo:
    def __init__(self):
        self.bm = bmesh.new()
        self.mats = []
        self.facing = []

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

    def poly(self, pts, m, toward=None):
        return self.face([self.bm.verts.new(p) for p in pts], m, toward)

    def loft(self, rings, m, cap0=True, cap1=True, cap_mat=None, skip=None, mat=None):
        """Join closed rings of equal length; a ring that is a single point closes to it.
        `skip(row, i)`: leave out that face; `mat(row, i)`: its finish, if not m."""
        vr = []
        for r in rings:
            if max((p - r[0]).length for p in r) < 1e-5:
                vr.append([self.bm.verts.new(r[0])])
            else:
                vr.append([self.bm.verts.new(p) for p in r])
        n = len(rings[0])
        for row, (a, b) in enumerate(zip(vr, vr[1:])):
            for i in range(n):
                j = (i + 1) % n
                if skip and skip(row, i):
                    continue
                mm = (mat(row, i) if mat else None) or m
                if len(a) == 1 and len(b) == 1:
                    continue
                if len(a) == 1:
                    self.face([a[0], b[i], b[j]], mm)
                elif len(b) == 1:
                    self.face([a[i], a[j], b[0]], mm)
                else:
                    self.face([a[i], a[j], b[j], b[i]], mm)
        if cap0 and len(vr[0]) > 2:
            self.face(vr[0], cap_mat or m)
        if cap1 and len(vr[-1]) > 2:
            self.face(vr[-1], cap_mat or m)

    def strip(self, rows, m, toward=None, mat=None):
        vr = [[self.bm.verts.new(p) for p in r] for r in rows]
        for row, (a, b) in enumerate(zip(vr, vr[1:])):
            for i in range(len(a) - 1):
                self.face([a[i], a[i + 1], b[i + 1], b[i]], (mat(row, i) if mat else None) or m, toward)

    def box(self, c, h, m, basis=None):
        ax, ay, az = basis or (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1)))
        vs = [self.bm.verts.new(c + ax * (h[0] * sx) + ay * (h[1] * sy) + az * (h[2] * sz)) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            self.face([vs[k] for k in q], m)

    def plate(self, outline, normal, t, m, m_back=None):
        normal = normal.normalized()
        a = [self.bm.verts.new(p + normal * t) for p in outline]
        b = [self.bm.verts.new(p - normal * t) for p in outline]
        self.face(a, m)
        self.face(b[::-1], m_back or m)
        n = len(outline)
        for i in range(n):
            j = (i + 1) % n
            self.face([a[i], b[i], b[j], a[j]], m)

    def finish(self, name, smooth=38.0, pivot=None, axis=None, angle=0.0, recalc=True, parent=None, coll=None):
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
        (coll or COLL).objects.link(ob)
        ob["pivot"] = list(pivot or V((0, 0, 0)))
        ob["axis"] = list((axis or V((1, 0, 0))).normalized())
        ob["angle"] = float(angle)
        if parent:
            ob["parent"] = parent
        return ob


def cutter(name, rings):
    g = Geo()
    g.loft(rings, "well")
    ob = g.finish(name, smooth=30, coll=CUTS)
    ob.hide_render = True
    ob.display_type = "WIRE"
    return ob


def carve(ob, cutters, smooth=38.0):
    for c in cutters:
        md = ob.modifiers.new("well", "BOOLEAN")
        md.operation, md.solver, md.object = "DIFFERENCE", "EXACT", c
        md.material_mode = "TRANSFER"
        md.use_hole_tolerant = True
    deps = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(deps))
    ob.modifiers.clear()
    old = ob.data
    ob.data = me
    bpy.data.meshes.remove(old)
    for p in me.polygons:
        p.use_smooth = True
    me.set_sharp_from_angle(angle=math.radians(smooth))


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


def lathe(g, c, axis, prof, m, n=24, cap_mat=None, caps=(True, True), zig=None):
    axis = axis.normalized()
    u, w = frame_at(axis)
    zig = zig or [0.0] * len(prof)
    rings = [[c + axis * a + (u * math.cos(t) + w * math.sin(t)) * (r * (1.0 - z * (k % 2))) for k, t in ((k, 2 * math.pi * k / n) for k in range(n))] for (r, a), z in zip(prof, zig)]
    g.loft(rings, m, caps[0], caps[1], cap_mat)


def ball(g, c, r, m, n=16, squash=(1.0, 1.0, 1.0)):
    rings = []
    for j in range(n // 2 + 1):
        t = math.pi * j / (n // 2)
        rings.append([c + V((r * math.sin(t) * math.cos(a) * squash[0], r * math.sin(t) * math.sin(a) * squash[1], -r * math.cos(t) * squash[2])) for a in (2 * math.pi * k / n for k in range(n))])
    g.loft(rings, m, False, False)


def catmull(p0, p1, p2, p3, t):
    t2, t3 = t * t, t * t * t
    return 0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3)


def spline_rows(table, i0, i1, sub):
    out = []
    n = len(table)
    for i in range(i0, i1):
        a, b, c, d = table[max(i - 1, 0)], table[i], table[i + 1], table[min(i + 2, n - 1)]
        for k in range(sub):
            t = k / sub
            out.append(tuple(catmull(a[j], b[j], c[j], d[j], t) for j in range(len(b))))
    out.append(table[i1])
    return out


def table_at(table, y):
    if y >= table[0][0]:
        return table[0]
    for a, b in zip(table, table[1:]):
        if a[0] >= y >= b[0]:
            t = (a[0] - y) / (a[0] - b[0])
            return tuple(lerp(a[k], b[k], t) for k in range(len(a)))
    return table[-1]


def pair_axis(right_axis, s):
    """The axis a mirrored piece turns about so equal angles move both sides alike (as Builder::pair)."""
    return right_axis if s > 0 else -M(right_axis, -1)


def stow(pivot, down, up):
    d0, d1 = down - pivot, up - pivot
    return d0.cross(d1).normalized(), d0.angle(d1)


# ---------------------------------------------------------------- fuselage
# A round body 4.5 ft across (its centre a quarter of a foot under the
# reference line) with an ogive nose, and the side fairings (the "tunnels"
# that carry the propellant lines and wiring past the tanks) standing out
# either side from behind the cockpit to the base: 7.33 ft across them, about
# 1.9 ft deep, on the reference line. Behind the canopy a low dorsal fairing
# falls away into the top of the body. Kept in step with `fuse` in
# src/aircraft/x15/mod.rs.
R_BODY = Z(2.25)
ZC = Z(-0.25)
NOSE_FT = 14.0          # where the nose has grown to the body's full size
# The Q-ball: a 6.5 in Inconel sphere (NASA TN D-3070 and TN D-2923), set
# into the tip of a straight bare cone so that only its front half shows,
# behind a thin collar (photographs of 56-6670). Its front stays where the
# overall length puts it.
Q_R = 6.5 * 0.0254 / 2  # the Q-ball's radius
TIP_FT = 0.04 + Q_R / 0.3048    # the Q-ball's centre, where the cone's lip meets it
Q_LIP = Q_R + 0.002     # the cone's radius at its lip
TUN_FT = (13.0, 18.5)   # the side fairings: where they start, and are full size
TUN_HW, TUN_A, TUN_B, TUN_Z = Z(3.665), 0.55, Z(0.95), 0.0
DORSAL_FT = (16.6, 24.0)
DORSAL_HW = 0.36
BASE_FT = 48.3          # the base, round the nozzle
N_RING = 56


def body_r(y):
    ft = CG_FT - y / FT
    if ft >= NOSE_FT:
        return R_BODY
    if ft < NOSECONE_FT:
        # the bare nose cone: straight from its lip round the Q-ball to its
        # joint, where it meets the drawn profile (about 16° a side)
        r1 = drawn_r(NOSECONE_FT)
        return Q_LIP + (r1 - Q_LIP) * max(ft - TIP_FT, 0.0) / (NOSECONE_FT - TIP_FT)
    return drawn_r(ft)


def drawn_r(ft):
    """The nose's radius as the three-view draws it, ft from the nose."""
    t = max(ft, 0.0) / NOSE_FT
    return R_BODY * (1.0 - (1.0 - t) ** 2.2) ** 0.85


def tunnel(y):
    """The right side fairing at station y: its centre's x and its half height (None: none there)."""
    ft = CG_FT - y / FT
    s = smoothstep(TUN_FT[0], TUN_FT[1], ft)
    if s <= 0.0:
        return None
    rb = body_r(y)
    return lerp(rb - TUN_A - 0.03, TUN_HW - TUN_A, s), TUN_B * (0.35 + 0.65 * s)


def dorsal(y):
    """The dorsal fairing's height over the body's top at station y (0: none)."""
    ft = CG_FT - y / FT
    if not DORSAL_FT[0] - 0.5 <= ft <= DORSAL_FT[1]:
        return 0.0
    return 0.10 * (1.0 - smoothstep(DORSAL_FT[0], DORSAL_FT[1], ft)) * smoothstep(DORSAL_FT[0] - 0.5, DORSAL_FT[0], ft)


def smin(a, b, k):
    h = max(k - abs(a - b), 0.0) / k
    return min(a, b) - h * h * k * 0.25


def fuse_sdf(y, x, z):
    rb = body_r(y)
    d = math.hypot(x, z - ZC) - rb
    t = tunnel(y)
    if t:
        xc, b = t
        dx, dz = (abs(x) - xc) / TUN_A, (z - TUN_Z) / b
        dt = ((abs(dx) ** 4 + abs(dz) ** 4) ** 0.25 - 1.0) * min(TUN_A, b)
        d = smin(d, dt, 0.10)
    h = dorsal(y)
    if h > 0.0:
        top = ZC + rb
        b = 0.12 + h
        dz = (z - (top + h - b)) / b
        dd = (((abs(x) / DORSAL_HW) ** 3 + abs(dz) ** 3) ** (1 / 3) - 1.0) * min(DORSAL_HW, b)
        d = smin(d, dd, 0.08)
    return d


def ring_angle(k, n=N_RING):
    """The k-th point's direction round the ring: 0 at the top, going round to the right."""
    return 2 * math.pi * k / n


def fuse_point(y, a):
    """Where the skin is at station y, in the direction a (0 up, pi/2 right) from the body's centre."""
    dx, dz = math.sin(a), math.cos(a)
    lo, hi = 0.0, 2.0
    # (the union is star-shaped from the body's centre: march in from outside, then bisect)
    t = hi
    while t > 0.0 and fuse_sdf(y, dx * t, ZC + dz * t) > 0.0:
        t -= 0.02
    lo, hi = max(t, 0.0), t + 0.02
    for _ in range(24):
        m = 0.5 * (lo + hi)
        if fuse_sdf(y, dx * m, ZC + dz * m) < 0.0:
            lo = m
        else:
            hi = m
    return V((dx * lo, y, ZC + dz * lo))


def fuse_ring(y, grow=0.0, n=N_RING):
    pts = [fuse_point(y, ring_angle(k, n)) for k in range(n)]
    if grow:
        c = V((0, y, ZC))
        pts = [p + V((p.x, 0, p.z - ZC)).normalized() * grow for p in pts]
    return pts


def fuse_top(y):
    return fuse_point(y, 0.0).z


def fuse_bottom(y):
    return fuse_point(y, math.pi).z


# The canopy: station (ft), half width at its sill, height of its top (m).
# Hinged at its back, it opens upward from the front (the flight manual's
# figure 1-13: a clamshell that slides an inch aft to unlock, then swings up).
# It is metal but for its two flat windows (Jenkins, SP-2007-562: trapezoidal
# panes, an alumino-silicate outer pane over two soda-lime inner ones), which
# make a V across its sloping front either side of a narrow centre post: the
# post runs up from the nose and on over the canopy as its ridge
# (photographs of 56-6670 at the National Air and Space Museum). Under it the
# fuselage is open (CANOPY_OPEN round the top of the ring), and the cockpit is
# built in Rust (pit.rs keeps `lining_y` and WINDOW in step with this).
CANOPY_FT = (6.9, 16.8)
CANOPY = [(6.9, 0.30, None), (7.6, 0.34, 0.58), (8.6, 0.38, 0.67), (9.8, 0.40, 0.712), (11.5, 0.41, 0.716), (13.5, 0.41, 0.714), (15.3, 0.40, 0.700), (16.8, 0.37, 0.668)]
CANOPY_OPEN = math.radians(38.0)   # half the angle of the opening round the top of the fuselage
CANOPY_N = 40
CANOPY_P = 0.85      # how the facets crowd toward the ridge (x = w |cos a|^P)
POST = 0.03          # the centre post's half width (m)
VEE_FT = (10.0, 11.4)  # where the front's V gives way to the rounded section behind
# Each window, an outline in (station ft, distance out from the centreline m),
# by eye from the photographs (no dimensions were found): its inner edge
# along the post, its top square across, its outer edge sloping down and
# forward to a short bottom edge near the nose. (pit.rs WINDOW)
WINDOW = [(7.45, 0.046), (9.95, 0.046), (10.50, 0.300), (8.55, 0.330)]
WINDOW_FT = (min(p[0] for p in WINDOW), max(p[0] for p in WINDOW))


def canopy_sill(y):
    """The canopy's edge at station y: the right sill point on the skin."""
    return fuse_point(y, CANOPY_OPEN)


def canopy_top(ft):
    ft = max(ft, CANOPY_FT[0] + 0.01)
    if ft < CANOPY[1][0]:
        z0 = canopy_sill(Y(CANOPY_FT[0])).z + 0.02
        return lerp(z0, CANOPY[1][2], (ft - CANOPY_FT[0]) / (CANOPY[1][0] - CANOPY_FT[0]))
    for a, b in zip(CANOPY[1:], CANOPY[2:]):
        if a[0] <= ft <= b[0]:
            return lerp(a[2], b[2], (ft - a[0]) / (b[0] - a[0]))
    return CANOPY[-1][2]


def canopy_z(ft, x, grow=0.0):
    """The canopy's height at station ft, x out from the centreline: ahead a V,
    two flat faces meeting at the post; behind it the section rounds out,
    steep-sided and flat-topped."""
    s = canopy_sill(Y(ft))
    zt = canopy_top(ft) + grow
    w = abs(s.x) + grow
    ax = min(abs(x), w)
    c = (ax / w) ** (1.0 / CANOPY_P)
    sn = math.sqrt(max(1.0 - c * c, 0.0))
    z_round = s.z + (zt - s.z) * sn ** 0.45
    z_vee = s.z + (zt - s.z) * min(1.0, (w - ax) / (w - POST))
    return lerp(z_round, z_vee, 1.0 - smoothstep(VEE_FT[0], VEE_FT[1], ft))


def canopy_arc(ft, grow=0.0, n=CANOPY_N):
    """The canopy's cross-section at station ft, from the right sill over the top to the left."""
    y = Y(ft)
    w = abs(canopy_sill(y).x) + grow
    pts = []
    for k in range(n + 1):
        c = math.cos(math.pi * k / n)
        x = w * math.copysign(abs(c) ** CANOPY_P, c)
        pts.append(V((x, y, canopy_z(ft, x, grow))))
    return pts


def in_window(ft, x):
    """Inside a window's outline (either side)."""
    ax, inside = abs(x), False
    for (f0, x0), (f1, x1) in zip(WINDOW, WINDOW[1:] + WINDOW[:1]):
        if (f0 > ft) != (f1 > ft) and ax < x0 + (x1 - x0) * (ft - f0) / (f1 - f0):
            inside = not inside
    return inside


# The base's rim: the skin rolls in onto the base over about RIM_R (an estimate).
RIM_R = 0.035


def rim_ring(y):
    """The fuselage's section at y, drawn in toward the centre over its last RIM_R
    so that the edge onto the base is rounded rather than cut."""
    r = fuse_ring(y)
    yb = Y(BASE_FT)
    if y > yb + RIM_R:
        return r
    t = (yb + RIM_R - y) / RIM_R                       # 0 where the roll begins, 1 at the base
    pull = RIM_R * (1 - math.sqrt(max(0.0, 1 - t * t)))
    out = []
    for p in r:
        d = V((p.x, 0, p.z - ZC))
        out.append(p - d.normalized() * pull if d.length > 1e-6 else p)
    return out


def fuselage():
    g = Geo()
    # Q-ball nose: a gimballed sphere at the tip, its five pressure ports; the
    # skin starts round its back.
    tip_y = Y(TIP_FT)
    # (the first ring a point just ahead of the lip, closing it inside the ball)
    ys = [tip_y + 0.004]
    ft = TIP_FT
    while ft < BASE_FT:
        ys.append(Y(ft))
        ft += 0.12 if ft < 2.0 else 0.35 if ft < NOSE_FT else 0.55
    ys.append(Y(BASE_FT))
    # (the base's rim is rounded: two rings just ahead of it, the last ring drawn in)
    ys += [Y(BASE_FT) + RIM_R * f for f in (0.75, 0.45, 0.20, 0.05)]
    # (rings where the nose cone and the reaction controls' bare panels end)
    ys = sorted(set(ys + [Y(f) for f in (NOSECONE_FT, RCS_PANEL_FT[0], RCS_PANEL_FT[1])]), reverse=True)
    rings = []
    for y in ys:
        if y == ys[0]:
            rings.append([V((0, y, ZC))] * N_RING)
        else:
            rings.append(rim_ring(y))
    yc0, yc1 = Y(CANOPY_FT[0]) - 0.02, Y(CANOPY_FT[1]) + 0.05

    def open_top(row, i):
        # the cockpit's opening under the canopy
        y = 0.5 * (ys[row] + ys[row + 1])
        a = ring_angle(i + 0.5)
        a = min(a, 2 * math.pi - a)
        return yc1 < y < yc0 and a < CANOPY_OPEN

    def finish_of(row, i):
        ft = CG_FT - 0.5 * (ys[row] + ys[row + 1]) / FT
        if ft < NOSECONE_FT:
            return "nosecone"
        if RCS_PANEL_FT[0] < ft < RCS_PANEL_FT[1]:
            a = ring_angle(i + 0.5)
            if min(abs((a - q + math.pi) % (2 * math.pi) - math.pi) for q in (0.0, math.pi / 2, math.pi, 1.5 * math.pi)) < RCS_PANEL_A:
                return "bare"
        return None

    g.loft(rings, "skin", cap0=False, cap1=False, skip=open_top, mat=finish_of)
    # The base: an annulus from the skin in to the nozzle's lip.
    rb = rings[-1]
    yb = ys[-1]
    r_in = nozzle_r(yb) + 0.012
    inner = [V((r_in * math.sin(ring_angle(k)), yb, ZC + r_in * math.cos(ring_angle(k)))) for k in range(N_RING)]
    g.strip([rb + rb[:1], inner + inner[:1]], "base", toward=V((0, yb - 5.0, ZC)))
    # The side fairings end in ribbed closures either side of the nozzle
    # (photographs of 56-6670 from behind): vertical ribs about every 2 in,
    # standing a little proud of the base. (Estimates.)
    xmax = max(abs(p.x) for p in rb)
    x = r_in + 0.08
    while x < xmax - 0.04:
        for sx in (1, -1):
            zs = []
            for a_, b_ in zip(rb, rb[1:] + rb[:1]):
                if (a_.x - sx * x) * (b_.x - sx * x) < 0:
                    zs.append(a_.z + (b_.z - a_.z) * (sx * x - a_.x) / (b_.x - a_.x))
            if len(zs) >= 2:
                z0, z1 = min(zs) + 0.025, max(zs) - 0.025
                if z1 > z0 + 0.03:
                    g.box(V((sx * x, yb - 0.004, (z0 + z1) / 2)), (0.005, 0.005, (z1 - z0) / 2), "seam")
        x += 0.05
    ob = g.finish("fuselage", smooth=40)
    carve(ob, [nose_well_cutter()], smooth=40)

    g = Geo()
    c = V((0, tip_y, ZC))
    ball(g, c, Q_R, "qball", n=24)
    # Its ports: one ahead, two above and below, two either side.
    for d in (V((0, 1, 0)), V((0, 0.7, 0.71)), V((0, 0.7, -0.71)), V((0.71, 0.7, 0)), V((-0.71, 0.7, 0))):
        d = d.normalized()
        u, w = frame_at(d)
        lathe(g, c + d * (Q_R - 0.004), d, [(0.0, 0.0), (0.0045, 0.0), (0.0045, 0.0052), (0.0, 0.0052)], "port", n=10)
    # The collar round it at the cone's lip.
    lathe(g, c, V((0, -1, 0)), [(Q_R + 0.0004, -0.002), (Q_LIP + 0.0025, 0.0), (Q_LIP + 0.0025, 0.012), (Q_LIP - 0.001, 0.016)], "steel", n=32, caps=(False, False))
    g.finish("q-ball", smooth=60)

    skin_detail()


# The nose cone round the Q-ball is bare Inconel X; just behind it the
# reaction controls' pitch and yaw rockets fire through pairs of 1.40 in
# holes, one behind the other, up, down and to either side (eight rockets:
# the two systems'), each pair on a small unpainted panel (Jenkins,
# SP-2007-562; the flight manual's figure 1-1; photographs of 56-6670).
NOSECONE_FT = 2.9
RCS_PANEL_FT = (3.05, 3.8)
RCS_PANEL_A = math.radians(9.0)
RCS_FT = (3.30, 3.55)
RCS_R = 1.40 * 0.0254 / 2


def port(g, p, n, r, lip=0.004, m="port"):
    """A round hole in the skin: its dark mouth just proud of the skin (the
    skin is not cut) and a thin metal lip round it."""
    lathe(g, p, n, [(0.0, 0.0006), (r, 0.0006)], m, n=16, caps=(False, False))
    lathe(g, p, n, [(r, 0.0004), (r, 0.0010), (r + lip, 0.0010), (r + lip, -0.0004)], "steel", n=16, caps=(False, False))


def skin_normal(ft, a):
    """The fuselage skin's outward normal at station ft, angle a (it tapers, so
    not straight out from the axis)."""
    a %= 2 * math.pi
    pa = fuse_point(Y(ft), (a + 0.01) % (2 * math.pi)) - fuse_point(Y(ft), (a - 0.01) % (2 * math.pi))
    pf = fuse_point(Y(ft - 0.05), a) - fuse_point(Y(ft + 0.05), a)
    n = pa.cross(pf).normalized()
    p = fuse_point(Y(ft), a)
    if n.dot(V((p.x, 0, p.z - ZC))) < 0:
        n = -n
    return n


def surface_frame(p, n):
    u = V((0, 1, 0)).cross(n)
    if u.length < 1e-4:
        u = V((1, 0, 0))
    u = u.normalized()
    return u, n.cross(u)


def skin_detail():
    """What stands on or is let into the fuselage's skin (the flight manual's
    figure 1-1 for where things are; the photographs for what they look
    like): the reaction control ports, the static ports, the dogleg pitot
    ahead of the windscreen, the auxiliary power units' exhausts behind the
    canopy, the liquid oxygen vent and the UHF antennas, the three fittings
    that hung it under the B-52's pylon, and at the tail the propellant
    jettison pipes and the turbopump's exhaust. (Its panel lines and
    fasteners are painted: x15_paint.py.)"""
    g = Geo()
    # Reaction control ports.
    for a in (0.0, math.pi / 2, math.pi, 1.5 * math.pi):
        for ft in RCS_FT:
            p = fuse_point(Y(ft), a)
            port(g, p, skin_normal(ft, a), RCS_R)
    # Static ports: a flush plate each side ahead of the cockpit, an inch over the waterline, its holes in a ring.
    for s_ in (1, -1):
        a_ = (s_ * (math.pi / 2 - 0.03)) % (2 * math.pi)
        p = fuse_point(Y(4.17), a_)
        n = skin_normal(4.17, a_)
        lathe(g, p - n * 0.001, n, [(0.0, 0.0018), (0.018, 0.0018), (0.018, 0.0)], "steel", n=12, caps=(False, False))
        u, w = surface_frame(p, n)
        for k in range(6):
            a = 2 * math.pi * k / 6
            lathe(g, p + (u * math.cos(a) + w * math.sin(a)) * 0.008 - n * 0.002, n, [(0.0, 0.0), (0.0012, 0.0), (0.0012, 0.0042), (0.0, 0.0042)], "port", n=6, caps=(False, False))
    # The alternate pitot: a dogleg tube on the centreline just ahead of the windscreen.
    base = fuse_point(Y(6.25), 0.0)
    up = base + V((0, 0.01, 0.075))
    tube(g, [base - V((0, 0, 0.01)), base + V((0, 0, 0.03)), up], lambda t: 0.009 - 0.003 * t, "steel", n=8)
    tube(g, [up, up + V((0, 0.06, 0.0)), up + V((0, 0.13, -0.004))], 0.005, "steel", n=8)
    lathe(g, base, V((0, 0, 1)), [(0.022, -0.004), (0.022, 0.002), (0.012, 0.006), (0.0, 0.006)], "steel", n=12, caps=(False, False))
    # The auxiliary power units' exhausts: a stub either side behind the canopy, turned out and back.
    for s_ in (1, -1):
        p = fuse_point(Y(17.4), (s_ * math.radians(52)) % (2 * math.pi))
        n = V((p.x, 0, p.z - ZC)).normalized()
        d = (n + V((0, -0.55, 0.15))).normalized()
        tube(g, [p - n * 0.02, p + d * 0.07], 0.022, "base", n=12)
        lathe(g, p + d * 0.07, d, [(0.022, 0.0), (0.016, 0.002), (0.016, -0.03), (0.0, -0.03)], "port", n=12, caps=(False, False))
    # The liquid oxygen tank's vent, on top behind the forward fitting.
    p = fuse_point(Y(18.6), 0.0)
    d = V((0, -0.6, 0.8)).normalized()
    tube(g, [p - V((0, 0, 0.02)), p + d * 0.05], 0.016, "steel", n=10)
    lathe(g, p + d * 0.05, d, [(0.016, 0.0), (0.011, 0.002), (0.011, -0.02), (0.0, -0.02)], "port", n=10, caps=(False, False))
    # UHF antennas: a small swept blade on top behind the canopy and another under the cockpit.
    for ft, a, h in ((19.4, 0.0, 0.11), (12.6, math.pi, 0.09)):
        p = fuse_point(Y(ft), a)
        sg = 1.0 if a == 0.0 else -1.0
        root = [p + V((0, 0.07, -sg * 0.01)), p + V((0, -0.10, -sg * 0.01))]
        tip = [p + V((0, -0.06, sg * h)), p + V((0, -0.11, sg * h))]
        g.plate([root[0], root[1], tip[1], tip[0]], V((1, 0, 0)), 0.004, "base")
        g.box(p + V((0, -0.015, 0.0)), (0.025, 0.10, 0.004), "base", (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, sg))))
    # The pylon fittings: one on top at the forward oxygen tank's bulkhead,
    # one either side of the top at the rear spar. A hook's eye each: two
    # lugs and their pin, on a doubler plate.
    for ft, a in ((17.9, 0.0), (34.6, math.radians(38)), (34.6, -math.radians(38))):
        p = fuse_point(Y(ft), a % (2 * math.pi))
        n = V((p.x, 0, p.z - ZC)).normalized()
        u, w = surface_frame(p, n)
        g.box(p + n * 0.001, (0.05, 0.09, 0.002), "base", (u, V((0, 1, 0)), n))
        for x in (-0.018, 0.018):
            g.box(p + n * 0.024 + u * x, (0.009, 0.045, 0.022), "steel", (u, V((0, 1, 0)), n))
        tube(g, [p + n * 0.032 - u * 0.03, p + n * 0.032 + u * 0.03], 0.007, "steel", n=8)
    # The propellant jettison pipes out of the side fairings' aft ends (the
    # flight manual's figure 1-15; photographs of 56-6670): on the left the
    # liquid oxygen's, a big straight pipe angled down and out, with the
    # peroxide's small one inboard of it; on the right the ammonia's, bent
    # down at its end, and its vent.
    yb = Y(BASE_FT)
    for s_ in (1, -1):
        p0 = V((s_ * 0.86, yb + 0.25, -0.16))
        if s_ < 0:
            pts = [p0, p0 + V((0, -0.30, -0.02)), p0 + V((-0.03, -0.52, -0.09))]
            tube(g, pts, 0.045, "steel", n=14)
            lathe(g, pts[-1], (pts[-1] - pts[-2]).normalized(), [(0.045, 0.0), (0.036, 0.003), (0.036, -0.05), (0.0, -0.05)], "port", n=14, caps=(False, False))
            tube(g, [p0 + V((0.16, 0.05, 0.02)), p0 + V((0.16, -0.20, 0.0))], 0.016, "steel", n=8)
        else:
            pts = [p0, p0 + V((0, -0.30, 0)), p0 + V((0.01, -0.42, -0.04)), p0 + V((0.02, -0.47, -0.14))]
            tube(g, pts, 0.042, "steel", n=14)
            lathe(g, pts[-1], (pts[-1] - pts[-2]).normalized(), [(0.042, 0.0), (0.034, 0.003), (0.034, -0.05), (0.0, -0.05)], "port", n=14, caps=(False, False))
            tube(g, [p0 + V((-0.15, 0.05, 0.05)), p0 + V((-0.15, -0.18, 0.05))], 0.014, "steel", n=8)
    # The turbopump's exhaust: an oval opening in the base, up and to the right of the nozzle.
    c = V((0.42, yb - 0.004, ZC + 0.42))
    ax_u, ax_w = V((0.71, 0, -0.71)), V((0.71, 0, 0.71))
    rows = []
    for r_, dy in ((1.0, 0.0), (0.82, -0.005), (0.82, 0.06)):
        rows.append([c + V((0, dy, 0)) + (ax_u * (0.045 * math.sin(a)) + ax_w * (0.075 * math.cos(a))) * r_ for a in (2 * math.pi * k / 16 for k in range(16))])
    g.loft(rows, "steel", cap0=False, cap1=False, mat=lambda row, i: "port" if row == 1 else None)
    # The turbopump's peroxide jettison and drain, on the ventral's sides near its trailing edge.
    for s_ in (1, -1):
        p = V((s_ * 0.05, Y(48.6), Z(-2.6)))
        tube(g, [p - V((s_ * 0.02, 0, 0)), p + V((s_ * 0.012, -0.08, 0))], 0.010, "steel", n=8)
    g.finish("skin detail", smooth=50)


def rivet(g, p, n, r=0.0035, h=0.0010):
    """A round fastener head, a low dome standing just proud of the skin."""
    lathe(g, p - n * 0.0004, n, [(r, 0.0), (r * 0.8, h * 0.7), (r * 0.4, h), (0.0, h)], "rivet", n=6, caps=(False, False))


# ---------------------------------------------------------------- canopy
def canopy():
    """Metal, with its two windows in the V of its front: built as rows of its
    section, a face glass where its middle lies inside a window's outline; a
    lining inside (it is opaque), the windows' retainer frames, the centre
    post's ridge, its frame along the sills and the hooks that hold it
    down. Hinged across its back, it opens upward."""
    g = Geo()
    n_rows = 140
    fts = sorted(set([CANOPY_FT[0] + (CANOPY_FT[1] - CANOPY_FT[0]) * k / n_rows for k in range(n_rows + 1)]))
    rows = [canopy_arc(ft) for ft in fts]

    def window(row, i):
        ft = 0.5 * (fts[row] + fts[row + 1])
        x = 0.25 * (rows[row][i].x + rows[row][i + 1].x + rows[row + 1][i].x + rows[row + 1][i + 1].x)
        return "glass" if in_window(ft, x) else None

    g.strip(rows, "skin", toward=V((0, Y(11.0), 30.0)), mat=window)
    # The nose of it, ahead of the first row: closed down to the fuselage.
    first = rows[0]
    g.strip([first, [V((0, p.y + 0.0, canopy_sill(p.y).z)) for p in first]], "skin", toward=V((0, Y(5.0), 1.0)))
    # Its back: shut against the dorsal fairing.
    last = rows[-1]
    g.strip([last, [V((p.x * 0.6, p.y, lerp(canopy_sill(p.y).z, p.z, 0.4))) for p in last]], "skin", toward=V((0, Y(19.0), 1.0)))
    # The lining, a little inside (not over the windows).
    lin = [canopy_arc(ft, grow=-0.025) for ft in fts]

    def lin_window(row, i):
        # (the same facets as the skin's windows: the lining's rows are the skin's, grown in)
        return "glass_skip" if window(row, i) else None

    g.strip(lin, "inside", toward=V((0, Y(11.0), -5.0)), mat=lin_window)
    # (and over the nose's closing wall, so that from the seat it is the dark lining beside the panel, not the skin's back)
    l0 = [p + V((0, -0.02, 0)) for p in lin[0]]
    zc = sum(p.z for p in l0) / len(l0)
    g.strip([l0, [V((0, p.y, canopy_sill(p.y).z + 0.01)) for p in l0]], "inside", toward=V((0, Y(11.0), zc)))

    def on(ft, x, out=0.0):
        """A point on the canopy's skin, `out` along its normal."""
        p = V((x, Y(ft), canopy_z(ft, x)))
        dx = (canopy_z(ft, x + 0.002) - canopy_z(ft, x - 0.002)) / 0.004
        dy = (canopy_z(ft + 0.01, x) - canopy_z(ft - 0.01, x)) / (0.02 * FT)
        n = V((-dx, dy, 1.0)).normalized()
        return p + n * out

    # The windows' retainer frames: a flat titanium rim round each pane,
    # standing a little proud, with its screws.
    for s in (1, -1):
        loop = WINDOW + WINDOW[:1]
        pts = []
        for (f0, x0), (f1, x1) in zip(loop, loop[1:]):
            for k in range(8):
                t = k / 8
                pts.append((lerp(f0, f1, t), lerp(x0, x1, t)))
        pts.append(pts[0])
        tube(g, [on(f, s * x, 0.004) for f, x in pts], 0.013, "skin", n=6)
        # (and inside, round the hole in the lining: the frame's inner flange)
        tube(g, [on(f, s * x * 0.94, -0.024) for f, x in pts], 0.016, "inside", n=6)
        for f, x in pts[1:-1:2]:
            p = on(f, s * x, 0.0)
            # (the screws stand outside the pane, on the rim's outer half)
            cx = sum(q[1] for q in WINDOW) / 4
            cf = sum(q[0] for q in WINDOW) / 4
            d = V((x - cx, (cf - f) * FT, 0.0)).normalized() * 0.008
            q = on(f - d.y / FT, s * (x + d.x), 0.0)
            rivet(g, q, (on(f, s * x, 0.01) - p).normalized(), r=0.0032, h=0.0018)
    # The centre post's ridge, from the nose of the canopy over its top.
    ridge = [on(ft, 0.0, 0.006) for ft in [CANOPY_FT[0] + 0.25 + k * 0.3 for k in range(33)] if ft < CANOPY_FT[1] - 0.1]
    tube(g, ridge, 0.014, "skin", n=8)
    # The sills' rails.
    for s in (0, CANOPY_N):
        tube(g, [canopy_arc(ft)[s] + V((0, 0, 0.012)) for ft in fts[::6] + [fts[-1]]], 0.016, "skin", n=8)
    # Fasteners along the sills.
    for ft in fts[1:-1:2]:
        for k in (0, CANOPY_N):
            p = canopy_arc(ft)[k]
            rivet(g, p + V((0, 0, 0.03)), V((math.copysign(1.0, p.x), 0, 0.3)).normalized())
    pv = V((0, Y(CANOPY_FT[1]), canopy_top(CANOPY_FT[1]) - 0.06))
    g.finish("canopy", smooth=35, pivot=pv, axis=V((1, 0, 0)), recalc=False)


# ---------------------------------------------------------------- lifting surfaces
def naca_t(x, t):
    x = max(0.0, min(1.0, x))
    return 5 * t * (0.2969 * math.sqrt(x) - 0.1260 * x - 0.3516 * x * x + 0.2843 * x ** 3 - 0.1036 * x ** 4)


def foil_ring(sect, t, a, b, m=16):
    le, c, cdir, up = sect
    xs = [a + (b - a) * (1 - math.cos(math.pi * k / m)) / 2 for k in range(m + 1)]
    upper = [le + cdir * (c * x) + up * max(c * naca_t(x, t), 0.002) for x in xs]
    lower = [le + cdir * (c * x) - up * max(c * naca_t(x, t), 0.002) for x in reversed(xs)]
    return upper + lower


# The vertical tails' 10° single wedge (TM X-518, table I). Real edges are
# not knife edges: the leading edge is rounded (WEDGE_LE_R, an estimate:
# no figure found) and the blunt base's corners are radiused (WEDGE_BEVEL,
# an estimate from photographs, as is the base's ribbed closure below).
WEDGE_HALF = math.radians(5.0)
WEDGE_LE_R = 0.25 * 0.0254
WEDGE_BEVEL = 0.018
# (the faces' apex lies this far ahead of the rounded nose's front)
WEDGE_S = WEDGE_LE_R / math.sin(WEDGE_HALF) - WEDGE_LE_R


def wedge_half(c, x):
    """The wedge's half thickness at chord fraction x of chord c (on its flat faces)."""
    return math.tan(WEDGE_HALF) * (c * x + WEDGE_S)


def wedge_ring(sect, a, b, m=10):
    """A 10° single-wedge section (the X-15's vertical tails), from chord
    fraction a to b: its nose rounded where a is the leading edge, its base's
    corners radiused where b is the trailing edge."""
    le, c, cdir, side = sect
    r, R = WEDGE_LE_R, WEDGE_BEVEL
    prof = []                                   # (metres aft of the leading edge, half thickness), front to back
    d0 = c * a
    if a <= 0.0:
        # the nose: an arc about (r, 0) from straight ahead round to where it meets the face
        for k in range(5):
            ph = math.pi - (math.pi / 2 - WEDGE_HALF) * k / 4
            prof.append((r + r * math.cos(ph), r * math.sin(ph)))
        d0 = r * (1 - math.sin(WEDGE_HALF))
    d1 = c * b - (R if b >= 1.0 else 0.0)
    for k in range(1 if a <= 0.0 else 0, m + 1):
        d = lerp(d0, d1, k / m)
        prof.append((d, math.tan(WEDGE_HALF) * (d + WEDGE_S)))
    if b >= 1.0:
        # the base's corner: a quarter round from the face onto the base
        hb = math.tan(WEDGE_HALF) * (c + WEDGE_S)
        for k in range(1, 5):
            th = (math.pi / 2) * k / 4
            prof.append((c - R + R * math.sin(th), hb - R + R * math.cos(th)))
    right = [le + cdir * d + side * h for d, h in prof]
    left = [le + cdir * d - side * h for d, h in reversed(prof)]
    if a <= 0.0:
        left = left[:-1]                        # (the nose's front point is the right side's first)
    return right + left


# The wing (kept in step with wing_sect in src/aircraft/x15/mod.rs): a thin
# straight-tapered wing, the NACA 66005 (modified) section, 25.64° at the
# quarter chord, no dihedral, twist or incidence. Its leading edge meets the
# centreline at station 24.4 ft; 22.36 ft across, chords 14.91 ft at the
# centreline and 2.98 at the tip.
W_SPAN = 22.36 * FT / 2
W_LE0 = Y(24.4)
W_C0, W_C1 = 14.91 * FT, 2.98 * FT
W_SWEEP = math.tan(math.radians(36.75))   # its leading edge
W_Z = Z(-0.7)
W_T = 0.05
W_X0 = 0.95                                # (inside the side fairing)
# The flaps: plain, 4.5 ft of span each from the fairing outward, their hinge
# straight across at FLAP_Y; 40° down.
FLAP_X = (1.10, 1.10 + 4.5 * FT)
FLAP_Y = -1.82


def wing_le(x):
    return W_LE0 - W_SWEEP * x


def wing_chord(x):
    return lerp(W_C0, W_C1, x / W_SPAN)


def wing_sect(s):
    def f(x):
        return V((x * s, wing_le(x), W_Z)), wing_chord(x), V((0, -1, 0)), V((0, 0, 1))
    return f


def flap_frac(x):
    return (wing_le(x) - FLAP_Y) / wing_chord(x)


def wing_surface(g, sect, u0, u1, a, b, nu):
    us = [lerp(u0, u1, k / (nu - 1)) for k in range(nu)]
    g.loft([foil_ring(sect(u), W_T, a(u), b(u)) for u in us], "skin")


def wings():
    zero = lambda x: 0.0
    one = lambda x: 1.0
    for s, side in ((1, "right"), (-1, "left")):
        ws = wing_sect(s)
        g = Geo()
        wing_surface(g, ws, W_X0, FLAP_X[0], zero, one, 2)
        wing_surface(g, ws, FLAP_X[0], FLAP_X[1], zero, flap_frac, 6)
        wing_surface(g, ws, FLAP_X[1], W_SPAN, zero, one, 6)
        # The wing tip's reaction control (roll) rockets: one firing up and one
        # down through 1.40 in holes, a small unpainted panel round each.
        le, c, cdir, up = ws(W_SPAN - 0.13)
        for sgn in (1, -1):
            p = le + cdir * (c * 0.32) + up * (sgn * c * naca_t(0.32, W_T))
            port(g, p, up * sgn, RCS_R, m="port")
            g.box(p + up * (sgn * 0.0004), (0.05, 0.06, 0.0006), "bare", (V((1, 0, 0)), V((0, 1, 0)), up * sgn))
        g.finish(side + " wing")

        g = Geo()
        wing_surface(g, ws, FLAP_X[0] + 0.006, FLAP_X[1] - 0.006, flap_frac, one, 6)
        g.finish(side + " flap", pivot=V((s * FLAP_X[0], FLAP_Y, W_Z)), axis=V((1, 0, 0)))


# The horizontal tail: all-moving halves (each pivoting on a shaft through
# the side fairing at station 43.1 ft), 15° of anhedral; 18.08 ft across,
# chords 10.22 ft at the centreline and 2.11 at the tip, 50.8° at the leading
# edge (45° at the quarter chord). The exposed halves are what move (51.77 of
# its 115.34 ft²).
H_SPAN = 18.08 * FT / 2
H_LE0 = Y(36.2)   # (its tip's trailing edge square with the fins' bases, as the three-view has it)
H_C0, H_C1 = 10.22 * FT, 2.11 * FT
H_SWEEP = math.tan(math.radians(50.8))
H_ROOT_X = 1.10
H_Z0 = Z(-1.0)
H_ANHEDRAL = math.radians(15.0)
H_PIVOT_Y = Y(43.1)


def htail_sect(s):
    ca, sa = math.cos(H_ANHEDRAL), math.sin(H_ANHEDRAL)

    def f(x):
        z = H_Z0 - (x - H_ROOT_X) * math.tan(H_ANHEDRAL)
        return V((x * s, H_LE0 - H_SWEEP * x, z)), lerp(H_C0, H_C1, x / H_SPAN), V((0, -1, 0)), V((sa * s, 0, ca))
    return f


def htail():
    for s, side in ((1, "right"), (-1, "left")):
        hs = htail_sect(s)
        g = Geo()
        us = [lerp(H_ROOT_X + 0.01, H_SPAN, k / 7) for k in range(8)]
        g.loft([foil_ring(hs(u), W_T, 0.0, 1.0) for u in us], "skin")
        p0 = V((H_ROOT_X * s, H_PIVOT_Y, H_Z0))
        axis = V((math.cos(H_ANHEDRAL), 0, -math.sin(H_ANHEDRAL)))
        g.finish(side + " stabilizer", pivot=p0, axis=pair_axis(axis, 1 if s > 0 else -1))


# The vertical tails: 10° single wedges, the upper 4.58 ft tall over the
# fuselage (chords 10.21 and 7.56 ft), the lower (the ventral) 3.83 ft under
# it (10.21 and 8.0 ft); both swept 23.41° at the quarter chord, their blunt
# bases square across at station 49.4 ft. Each is a fixed stub with the speed
# brakes in its back (side panels that swing out), and an all-moving rudder
# above (or below) it. The lower rudder is jettisoned before landing: it
# stands lower than the skids.
FIN_LE_FT = 39.2
FIN_TE = Y(49.4)
FIN_ROOT_C = 10.21 * FT
UF = dict(z0=Z(2.12), z1=Z(6.70), c1=7.56 * FT, stub=Z(3.32))
LF = dict(z0=Z(-2.35), z1=Z(-6.18), c1=8.0 * FT, stub=Z(-3.50))
FIN_PIVOT_Y = Y(43.9)
BRAKE_Y = Y(45.7)


def fin_sect(f):
    """The section of a vertical tail at height z: leading edge, chord, aft, out to the right."""
    def s(z):
        u = (z - f["z0"]) / (f["z1"] - f["z0"])
        c = lerp(FIN_ROOT_C, f["c1"], u)
        return V((0, FIN_TE + c, z)), c, V((0, -1, 0)), V((1, 0, 0))
    return s


def fin_surface(g, sect, z0, z1, a, b, n=4, m="skin"):
    g.loft([wedge_ring(sect(lerp(z0, z1, k / (n - 1))), a(lerp(z0, z1, k / (n - 1))), b(lerp(z0, z1, k / (n - 1)))) for k in range(n)], m)


def fins():
    for name, f in (("upper", UF), ("lower", LF)):
        fs = fin_sect(f)
        up = f["z1"] > f["z0"]
        root = f["z0"] - (0.25 if up else -0.30)   # (down into the fuselage)
        stub = f["stub"]
        zero = lambda z: 0.0
        one = lambda z: 1.0
        # the brakes' line: a fraction of each section's chord
        bk = lambda z: (fs(z)[0].y - BRAKE_Y) / fs(z)[1]
        g = Geo()
        fin_surface(g, fs, root, stub, zero, bk, n=3)
        # Behind the brakes' hinge line, a web down the middle they close against.
        for sgn in (1,):
            wr = f["z0"] - (0.12 if up else -0.12)   # (down to the skin, clear of the nozzle)
            pts = [V((0, BRAKE_Y, wr)), V((0, FIN_TE, f["z0"] - (0.02 if up else -0.02))), V((0, FIN_TE, stub)), V((0, BRAKE_Y, stub))]
            g.plate(pts, V((1, 0, 0)), 0.01, "inside")
        # Its cap, between the brakes and the rudder.
        le, c, cdir, side = fs(stub)
        h = lambda x: wedge_half(c, x)
        b0 = bk(stub)
        g.poly([le + cdir * (c * b0) + side * h(b0), le + cdir * c + side * h(1.0), le + cdir * c - side * h(1.0), le + cdir * (c * b0) - side * h(b0)], "skin", toward=le + V((0, 0, 5.0 if up else -5.0)))
        g.finish(name + " fin", smooth=30)

        # The speed brakes: the stub's sides behind BRAKE_Y, hinged at their front edges.
        for s, sname in ((1, "right"), (-1, "left")):
            g = Geo()
            zs = [lerp(f["z0"] - (0.04 if up else -0.04), stub - (0.01 if up else -0.01), k / 2) for k in range(3)]
            rows = []
            for z in zs:
                le, c, cdir, side = fs(z)
                b0 = bk(z) + 0.004
                xs = [lerp(b0, 1.0, k / 6) for k in range(7)]
                rows.append([le + cdir * (c * x) + side * (s * wedge_half(c, x)) for x in xs])
            inner = [[p - V((s * 0.012, 0, 0)) for p in r] for r in rows]
            g.strip(rows, "skin", toward=V((s * 10.0, BRAKE_Y - 0.5, (stub + root) / 2)))
            g.strip(inner, "inside", toward=V((-s * 10.0, BRAKE_Y - 0.5, (stub + root) / 2)))
            # Close the 12 mm leaf edges exposed as the split brakes open.
            for outer, lining in ((rows[0], inner[0]), (rows[-1], inner[-1])):
                g.strip([outer, lining], "seam")
            for edge in (0, -1):
                g.strip([[r[edge] for r in rows], [r[edge] for r in inner]], "seam")
            hz = (root + stub) / 2
            g.finish(f"{name} {sname} speed brake", smooth=30, pivot=V((s * abs(rows[1][0].x), BRAKE_Y, hz)), axis=pair_axis(V((0, 0, 1)), s))

        # The rudder: all of the fin past its stub turns.
        g = Geo()
        z0 = stub + (0.006 if up else -0.006)
        fin_surface(g, fs, z0, f["z1"], zero, one, n=4)
        # Its blunt base is closed by a ribbed panel (photographs of 56-6670
        # from behind): horizontal ribs about every 2 in across it, inside a
        # frame. (Estimates.)
        zz0, zz1 = sorted((z0, f["z1"]))
        k = int((zz1 - zz0 - 0.05) / 0.05)
        for i in range(k + 1):
            z = lerp(zz0 + 0.03, zz1 - 0.03, i / k)
            w = wedge_half(fs(z)[1], 1.0) - WEDGE_BEVEL * 0.7
            g.box(V((0, FIN_TE - 0.004, z)), (w, 0.005, 0.006), "seam")
        for sx in (1, -1):
            w0, w1 = wedge_half(fs(zz0)[1], 1.0), wedge_half(fs(zz1)[1], 1.0)
            pts = [V((sx * (w0 - 0.012), FIN_TE - 0.005, zz0 + 0.01)), V((sx * (w1 - 0.012), FIN_TE - 0.005, zz1 - 0.01))]
            tube(g, pts, 0.007, "seam", n=6)
        tube(g, [V((0, FIN_TE - 0.006, zz0 + 0.01)), V((0, FIN_TE - 0.006, zz1 - 0.01))], 0.006, "seam", n=6)
        g.finish(name + " rudder", smooth=30, pivot=V((0, FIN_PIVOT_Y, z0)), axis=V((0, 0, 1)))


# ---------------------------------------------------------------- the engine
# The XLR99's nozzle: a regeneratively cooled bell of brazed tubes, 39.3 in
# across at its exit (expansion ratio 9.8), standing out of the base.
NOZZLE_EXIT_FT = 49.15
NOZZLE_R = 39.3 * 0.0254 / 2


def nozzle_r(y):
    """The bell's radius at station y (m), its throat well inside the base."""
    y0, y1 = Y(46.6), Y(NOZZLE_EXIT_FT)
    t = max(0.0, min(1.0, (y0 - y) / (y0 - y1)))
    return lerp(0.16, NOZZLE_R, t ** 0.62)


def nozzle():
    g = Geo()
    c = V((0, 0, ZC))
    y0, y1 = Y(46.6), Y(NOZZLE_EXIT_FT)
    ys = [lerp(y0, y1, k / 14) for k in range(15)]
    aft = V((0, -1, 0))
    prof = [(nozzle_r(y), y0 - y) for y in ys]
    # outside: the tubes, fluted; the lip; inside, darker.
    lathe(g, V((0, y0, ZC)), aft, prof, "exhaust", n=96, caps=(False, False), zig=[0.012] * len(prof))
    lathe(g, V((0, y0, ZC)), aft, [(NOZZLE_R + 0.012, y0 - y1 - 0.02), (NOZZLE_R + 0.016, y0 - y1), (NOZZLE_R - 0.012, y0 - y1 + 0.004)], "exhaust", n=48, caps=(False, False))
    lathe(g, V((0, y0, ZC)), aft, [(r - 0.012, a) for r, a in reversed(prof)] + [(0.0, 0.0)], "nozzle_in", n=48, caps=(False, False))
    g.finish("nozzle", smooth=25)


def plume():
    """The exhaust, drawn in the game's transparent pass: shells and discs whose
    brightness plane.wgsl works out from the chamber (material 17, `x15_plume`).
    Ammonia and liquid oxygen burn nearly clear: a faint bluish core and
    shock diamonds low down; high up it opens out wide (the shader spreads it
    as the air thins)."""
    g = Geo()
    c = V((0, Y(NOZZLE_EXIT_FT), ZC))
    aft = V((0, -1, 0))
    R = NOZZLE_R

    def shell(prof, m, n, sub):
        rows = spline_rows(prof, 0, len(prof) - 1, sub)
        lathe(g, c, aft, [(max(r, 0.0) * R, a) for a, r in rows], m, n=n, caps=(False, False))

    # (distance aft of the exit in m, radius in nozzle radii)
    shell([(-0.05, 0.98), (1.0, 1.25), (3.0, 1.6), (7.0, 1.9), (12.0, 1.8), (17.0, 1.2), (20.0, 0.0)], "haze", 18, 2)
    shell([(-0.10, 0.95), (0.8, 1.0), (2.0, 0.95), (3.6, 0.80), (5.5, 0.55), (7.5, 0.25), (8.5, 0.0)], "flame", 20, 3)
    shell([(-0.10, 0.70), (0.8, 0.62), (2.0, 0.48), (3.2, 0.30), (4.4, 0.0)], "core", 20, 3)
    for k in range(12):
        a = 0.12 + 6.5 * (k / 11) ** 1.3
        lathe(g, c, aft, [(0.0, a), (0.95 * (1.0 - 0.7 * a / 7.0) * R, a)], "disc", n=20, caps=(False, False))
    ob = g.finish("rocket plume", smooth=80, recalc=False)
    ob.hide_render = True
    ob.display_type = "WIRE"


# ---------------------------------------------------------------- landing gear (modelled down and locked)
# Nose: twin co-rotating wheels on a castering oleo leg 6.3 ft from the tip
# (23.3 ft ahead of the CG), 18 x 4.4 tyres at 185 psi; it folds aft into a
# well under the cockpit. Mains: a steel skid, 6 in by 3 ft, on each leg
# from the side fairings' undersides, 7.34 ft apart and 15.8 ft behind the
# CG; the oleos are inside the fuselage. Released by the pilot, the gear
# falls by its weight and the airload, and cannot be raised in flight. On
# its gear the aircraft sits a degree and a half nose down (the three-view's
# ground line is nearer two; photographs show more room under the nose).
GROUND = Z(-4.80)          # under the skids
NOSE_Y = Y(6.3)
SIT = 1.5               # nose down on its gear (degrees)
NOSE_R = 0.229
NOSE_HW = 0.056            # half a tyre's width
NOSE_PITCH = 0.088         # from the centreline to each wheel's middle
NOSE_PIVOT = V((0, NOSE_Y + 0.10, Z(-0.9)))
NOSE_AXLE = V((0, NOSE_Y, GROUND + 39.1 * FT * math.tan(math.radians(SIT)) + 0.203))
NOSE_STOW_AT = V((0, NOSE_Y - 0.62, -0.42))
NOSE_WELL = (0.21, NOSE_Y + 0.30, NOSE_Y - 0.80, -0.18)   # half width, from, to, roof
SKID_X = 7.34 * FT / 2
SKID_Y = Y(45.4)
SKID_LEN, SKID_W, SKID_T = 3.0 * FT, 0.5 * FT, 0.045
MAIN_PIVOT = V((SKID_X - 0.10, Y(41.8), -0.27))
MAIN_FOOT = V((SKID_X, SKID_Y, GROUND + SKID_T + 0.03))   # where the leg meets the skid
MAIN_STOW_AT = V((SKID_X - 0.08, Y(46.9), -0.28))


def wheel(g, c, r, hw):
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.85), (r * 0.55, -hw * 0.85), (r * 0.55, -hw), (r - 0.03, -hw), (r, -hw * 0.6), (r, hw * 0.6), (r - 0.03, hw), (r * 0.55, hw), (r * 0.55, hw * 0.85), (0.0, hw * 0.85)], "rubber", n=28)
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.9), (r * 0.56, -hw * 0.9), (r * 0.56, hw * 0.9), (0.0, hw * 0.9)], "hub", n=20)
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 1.02), (r * 0.16, -hw * 1.02), (r * 0.20, -hw * 0.9), (r * 0.20, hw * 0.9), (r * 0.16, hw * 1.02), (0.0, hw * 1.02)], "steel", n=12)
    for k in range(6):
        a = 2 * math.pi * k / 6
        for side in (-1, 1):
            g.box(c + V((side * hw * 0.92, math.cos(a) * r * 0.34, math.sin(a) * r * 0.34)), (0.006, 0.01, 0.01), "steel")


def nose_well_cutter():
    hw, y0, y1, roof = NOSE_WELL
    rings = []
    for y in (y0, y1):
        rings.append([V((-hw, y, roof)), V((hw, y, roof)), V((hw, y, -1.2)), V((-hw, y, -1.2))])
    return cutter("nose well cutter", rings)


def gear():
    # Nose leg: trunnion, strut, its oleo and fork carry the wheels.
    l = (NOSE_AXLE - NOSE_PIVOT).length
    ax, ang = stow(NOSE_PIVOT, NOSE_AXLE, NOSE_PIVOT + (NOSE_STOW_AT - NOSE_PIVOT).normalized() * l)
    along = (NOSE_PIVOT - NOSE_AXLE).normalized()
    low = NOSE_AXLE + along * 0.28
    g = Geo()
    tube(g, [NOSE_PIVOT + V((-0.14, 0, 0)), NOSE_PIVOT + V((0.14, 0, 0))], 0.032, "strut", n=10)
    tube(g, [NOSE_PIVOT, low], 0.045, "strut", n=14)
    # its drag brace, forward to the well's front
    tube(g, [NOSE_PIVOT + V((0, 0.28, 0.02)), NOSE_PIVOT - along * 0.20], 0.018, "strut", n=8)
    for x in (-0.025, 0.025):
        tube(g, [NOSE_PIVOT + V((x, -0.05, 0)), low + V((x, -0.05, 0))], 0.006, "steel", n=5)
    g.finish("nose leg", pivot=NOSE_PIVOT, axis=ax, angle=ang)

    g = Geo()
    tube(g, [low + along * 0.10, NOSE_AXLE + along * 0.06], 0.034, "chrome", n=12)
    g.box(NOSE_AXLE + along * 0.05, (0.05, 0.04, 0.04), "strut")
    tube(g, [NOSE_AXLE + V((-0.15, 0, 0)), NOSE_AXLE + V((0.15, 0, 0))], 0.022, "strut")
    g.finish("nose fork", pivot=NOSE_AXLE, axis=(NOSE_AXLE - NOSE_PIVOT).normalized(), parent="nose leg")

    g = Geo()
    for x in (-NOSE_PITCH, NOSE_PITCH):
        wheel(g, NOSE_AXLE + V((x, 0, 0)), NOSE_R, NOSE_HW)
    g.finish("nose wheel", pivot=NOSE_AXLE, axis=V((1, 0, 0)), parent="nose fork")

    # Its doors: two, hinged along the well's edges, open while the gear is down.
    hw, y0, y1, roof = NOSE_WELL
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        ys = [lerp(y0 - 0.01, y1 + 0.01, k / 10) for k in range(11)]
        a0 = math.pi - math.asin(min(hw / body_r(Y(7.0)), 0.99))
        rows = []
        for y in ys:
            row = []
            for k in range(5):
                a = lerp(math.pi - 0.002, a0 + 0.01, k / 4)
                p = fuse_point(y, a)
                row.append(V((s * abs(p.x) + s * 0.001, y, p.z - 0.002)))
            rows.append(row)
        g.strip(rows, "skin", toward=V((0, NOSE_Y, -5.0)))
        g.strip([[p + V((0, 0, 0.012)) for p in r] for r in rows], "well", toward=V((0, NOSE_Y, 1.0)))
        hinge = rows[len(rows) // 2][-1]
        g.finish(side + " nose door", smooth=40, pivot=V((s * abs(hinge.x), 0, hinge.z)), axis=pair_axis(V((0, 1, 0)), s), angle=-math.radians(85))

    # Mains: each leg a strut from its trunnion down and back to the skid,
    # with a brace; the skid hangs level from the foot of it (a piece of its own).
    d = MAIN_FOOT - MAIN_PIVOT
    ax, sw = stow(MAIN_PIVOT, MAIN_FOOT, MAIN_PIVOT + (MAIN_STOW_AT - MAIN_PIVOT).normalized() * d.length)
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        tube(g, [M(MAIN_PIVOT + V((-0.07, 0, 0)), s), M(MAIN_PIVOT + V((0.07, 0, 0)), s)], 0.032, "strut", n=10)
        tube(g, [M(MAIN_PIVOT, s), M(MAIN_FOOT, s)], 0.038, "strut", n=12)
        # the oleo's link from inside the fuselage, and a brace
        mid = MAIN_PIVOT + d * 0.35
        tube(g, [M(mid, s), M(mid + V((-0.08, 0.30, 0.24)), s)], 0.022, "chrome", n=8)
        tube(g, [M(MAIN_PIVOT + d * 0.6, s), M(MAIN_FOOT + V((0, 0.30, 0.04)), s)], 0.020, "strut", n=8)
        g.finish(side + " main leg", pivot=M(MAIN_PIVOT, s), axis=pair_axis(ax, s), angle=sw)

        g = Geo()
        c = M(MAIN_FOOT, s) - V((0, 0, 0.03 + SKID_T / 2))
        # the skid: a flat steel shoe, its toe turned up
        rows = []
        for k in range(9):
            t = k / 8
            y = c.y + SKID_LEN * (0.5 - t)
            z = c.z + 0.05 * smoothstep(0.12, 0.0, t)
            rows.append((y, z))
        prof = []
        for y, z in rows:
            prof.append([V((c.x - SKID_W / 2, y, z - SKID_T / 2)), V((c.x + SKID_W / 2, y, z - SKID_T / 2)), V((c.x + SKID_W / 2, y, z + SKID_T / 2)), V((c.x - SKID_W / 2, y, z + SKID_T / 2))])
        g.loft(prof, "skid")
        # its clevis to the leg
        g.box(c + V((0, 0, SKID_T / 2 + 0.03)), (0.03, 0.06, 0.03), "strut")
        for k in range(5):
            for x in (-0.045, 0.045):
                g.box(c + V((x, SKID_LEN * (0.35 - 0.17 * k), SKID_T / 2 + 0.002)), (0.006, 0.006, 0.003), "steel")
        g.finish(side + " skid", smooth=30, pivot=M(MAIN_FOOT, s), axis=pair_axis(ax, s), angle=-sw, parent=side + " main leg")
    r = Matrix.Rotation(sw, 3, ax)
    print(f"main gear: swing {math.degrees(sw):.0f} deg, foot stowed at {tuple(round(c, 2) for c in MAIN_PIVOT + r @ d)}")


# ---------------------------------------------------------------- export
EXPECTED = ["fuselage", "q-ball", "skin detail", "canopy", "nozzle", "rocket plume", "nose leg", "nose fork", "nose wheel",
            "upper fin", "upper rudder", "lower fin", "lower rudder"] + [
    f"{s} {n}" for s in ("left", "right") for n in ("wing", "flap", "stabilizer", "main leg", "skid", "nose door")] + [
    f"{f} {s} speed brake" for f in ("upper", "lower") for s in ("left", "right")]


def game_mat(m):
    if m is None:
        return "skin"
    name = m.get("game") or (m.name[4:].split(".")[0] if m.name.startswith("x15_") else None)
    return name if name in MATS else "skin"


def export(path):
    out = bytearray(b"FFAC")
    obs = [o for o in COLL.all_objects if o.type == "MESH"]
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"x15 export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
    deps = bpy.context.evaluated_depsgraph_get()
    out += struct.pack("<II", 1, len(obs))
    total = 0
    lo, hi = V((1e9, 1e9, 1e9)), V((-1e9, -1e9, -1e9))
    for ob in obs:
        ob_eval = ob.evaluated_get(deps)
        me = ob_eval.to_mesh()
        mw = ob.matrix_world
        nm = mw.to_3x3().inverted().transposed()
        pivot = mw @ V(ob.get("pivot", (0, 0, 0)))
        axis = (mw.to_3x3() @ V(ob.get("axis", (1, 0, 0)))).normalized()
        me.calc_loop_triangles()
        verts, index, idx = [], [], {}
        for tri in me.loop_triangles:
            mat = game_mat(me.materials[tri.material_index] if tri.material_index < len(me.materials) else None)
            if mat == "glass_skip":
                continue
            gid, pat, col, extra = MATS[mat]
            for k in range(3):
                vi = tri.vertices[k]
                n = (nm @ V(tri.split_normals[k])).normalized()
                key = (vi, round(n.x, 3), round(n.y, 3), round(n.z, 3), mat)
                if key not in idx:
                    p = mw @ me.vertices[vi].co
                    if ob.name != "rocket plume" and ob.name != "lower rudder":
                        for j in range(3):
                            lo[j], hi[j] = min(lo[j], p[j]), max(hi[j], p[j])
                    idx[key] = len(verts)
                    verts.append((*game(p), *game(n), *col, float(gid), float(pat), 0.3, float(extra)))
                index.append(idx[key])
        ob_eval.to_mesh_clear()
        name = ob.name.encode()
        out += struct.pack("<I", len(name)) + name
        out += struct.pack("<7f", *game(pivot), *game(axis), float(ob.get("angle", 0.0)))
        out += struct.pack("<I", len(verts))
        for v in verts:
            out += struct.pack("<13f", *v)
        out += struct.pack("<I", len(index))
        out += struct.pack("<%dI" % len(index), *index)
        total += len(index) // 3
        print(f"  {ob.name}: {len(verts)} vertices, {len(index) // 3} triangles")
    with gzip.open(path, "wb", compresslevel=9) as f:
        f.write(bytes(out))
    print("wrote", path, len(out), "bytes raw,", total, "triangles")
    print(f"bounds (no ventral rudder, no plume): length {hi.y - lo.y:.2f} m (y {lo.y:.2f} .. {hi.y:.2f}), span {hi.x - lo.x:.2f} m, height {hi.z - lo.z:.2f} m (z {lo.z:.2f} .. {hi.z:.2f})")


# ---------------------------------------------------------------- pictures
def render_previews(outdir):
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "SINGLE"
    sc.display.shading.single_color = (0.55, 0.56, 0.58)
    sc.display.shading.show_cavity = True
    sc.render.resolution_x, sc.render.resolution_y = 1280, 800
    cam_data = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", cam_data)
    sc.collection.objects.link(cam)
    sc.camera = cam
    target = V((0, 1.5, 0.0))
    views = (("three_quarter", V((12, 16, 6)), 45, target), ("side", V((26, 1.5, 0.0)), 50, target), ("top", V((0.01, 1.5, 34)), 50, target),
             ("front", V((0.01, 24, 0.5)), 70, V((0, 0, 0))), ("rear", V((5, -16, 3.0)), 50, V((0, -4, 0.2))), ("under", V((8, 8, -6)), 45, V((0, 0, -0.5))),
             ("cockpit", V((1.8, 8.4, 1.3)), 60, V((0, 5.6, 0.5))), ("gear", V((4.0, -1.0, -1.2)), 45, V((0.8, -3.6, -0.9))), ("nose_gear", V((2.2, 9.0, -0.9)), 45, V((0, 7.0, -0.6))))
    for name, eye, lens, look in views:
        cam.location = eye
        cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
        cam_data.lens = lens
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)


def main():
    global COLL, CUTS
    if EXPORT_ONLY:
        COLL = bpy.data.collections.get("X-15")
        if COLL is None:
            raise SystemExit("x15 export: no 'X-15' collection in this file (open assets/blender/x15.blend)")
        export(os.path.join(ASSETS, "x15.bin.gz"))
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("X-15")
        bpy.context.scene.collection.children.link(COLL)
        CUTS = bpy.data.collections.new("X-15 well cutters")
        bpy.context.scene.collection.children.link(CUTS)
        make_materials()
        fuselage()
        canopy()
        wings()
        htail()
        fins()
        nozzle()
        plume()
        gear()
        os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0
        export(os.path.join(ASSETS, "x15.bin.gz"))
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "x15.blend"))
    if RENDER:
        render_previews(RENDER)


# (run by Blender; x15_paint.py imports it for the geometry alone)
if __name__ == "__main__":
    main()
