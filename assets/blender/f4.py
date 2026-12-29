# The F-4E Phantom II for FableFlight, built procedurally in Blender.
#
#   blender -b --factory-startup --python assets/blender/f4.py -- <repo>/assets [--render <dir>] [--guides <dir>]
#
# Built the way the Hornet is (assets/blender/fa18.py, whose mesh toolkit this
# file carries a copy of): the airframe from lofted sections and NACA-section
# lifting surfaces, one object per piece that moves or breaks off on its own,
# saved as assets/blender/f4.blend and exported to assets/f4.bin.gz, which
# src/aircraft/f4 loads. That rebuild starts from scratch, so it throws away
# anything edited by hand in the .blend.
#
# To keep hand edits, export the .blend as it stands instead (save it first):
#
#   blender -b assets/blender/f4.blend --python assets/blender/f4.py -- <repo>/assets --export-only
#
# Edit freely: reshape meshes, add modifiers (they are applied on export),
# move or turn pieces (each carries its hinge along), assign the f4_
# materials. Keep the piece names and the "F-4E" collection: the game finds
# pieces by name (see EXPECTED below); objects with other names are ignored.
# How each piece moves is set in Rust by its name; each object records where
# its hinge is in its own frame (custom properties "pivot", "axis", "angle").
#
# The gear's wells are cut into the fuselage and the wings with boolean
# modifiers (the cutters in the "F-4E well cutters" collection, not exported)
# and their doors are patches of the skin itself. The main legs fold inward
# into the wing, as on the real aircraft: the wheel lies nearly flat in the
# root, under the swelling in the upper skin, behind a door that is a patch of
# the wing's lower skin; the strut carries its own, wider door. Every export
# ends with a gear check that names any part of the stowed gear left outside
# the skin.
#
# After an export, paint it: assets/blender/f4_paint.py draws the exported model
# itself to know what each pixel of the paint shows. --render writes preview
# pictures. --guides writes the four orthographic views with a geometry pass
# each; the paint no longer needs them. The stations where the bare metal
# starts and the nozzles are also in f4_paint.py (metal_at) and the game's
# shaders (F4_NOZZLE in plane.wgsl, metal4 in pit18.wgsl), the fuselage's
# sections in src/aircraft/f4/mod.rs (FUSE): keep them in step.
#
# Blender frame here: +X right, +Y forward (nose), +Z up, origin at the centre
# of gravity, metres. The game's body frame is +X right, +Y up, -Z forward,
# so a point (x, y, z) here is (x, z, -y) there.
import bpy, bmesh, math, struct, gzip, sys, os
from mathutils import Vector as V, Matrix

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ASSETS = os.path.abspath(argv[0]) if argv else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RENDER = argv[argv.index("--render") + 1] if "--render" in argv else None
GUIDES = argv[argv.index("--guides") + 1] if "--guides" in argv else None
EXPORT_ONLY = "--export-only" in argv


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
# Pattern 17 is the painted skin (plane.wgsl): the paint projected from the
# aircraft's paint pictures; the countershaded vertex colour shows only where
# no picture faces the surface.
# Material 11 (exhaust) extra: 0 the nozzle petals, 1 inside the nozzle, 2 the
# flame holder; material 17 (the exhaust plume, drawn in the transparent pass)
# extra: 0 heat haze, 1 the flame, 2 its core, 3 discs across it.
MATS = {
    "skin": (15, 17, (0.30, 0.32, 0.30), 0),  # countershaded on export
    "radome": (15, 17, (0.02, 0.02, 0.022), 0),
    "hook": (15, 0, (0.10, 0.10, 0.10), 0),  # the arresting hook's shank
    "duct": (15, 0, (0.46, 0.47, 0.46), 0),  # the intake ducts' white, for the first metre
    "duct_deep": (15, 0, (0.10, 0.10, 0.105), 0),
    "ring": (3, 0, (0.42, 0.40, 0.375), 2),  # the nozzles' hinge rings
    "lens": (3, 0, (0.55, 0.56, 0.58), 1),  # lamp reflectors by day
    "inlet": (10, 0, (0.02, 0.02, 0.022), 0),
    "exhaust": (11, 0, (0.30, 0.28, 0.26), 0),
    "nozzle_in": (11, 0, (0.06, 0.055, 0.05), 1),
    "burner": (11, 0, (0.10, 0.09, 0.08), 2),
    "glass": (7, 0, (0.10, 0.10, 0.10), 0),
    "frame": (15, 0, (0.07, 0.075, 0.08), 0),
    "cockpit": (10, 0, (0.03, 0.03, 0.034), 0),
    "strut": (0, 0, (0.78, 0.78, 0.76), 0),
    "door_in": (15, 0, (0.62, 0.62, 0.60), 0),
    "well": (15, 0, (0.50, 0.51, 0.49), 0),  # inside the gear wells
    "chrome": (3, 0, (0.85, 0.86, 0.88), 1),
    "steel": (3, 0, (0.32, 0.32, 0.33), 0),
    "rubber": (4, 0, (0.018, 0.018, 0.02), 0),
    "hub": (0, 0, (0.70, 0.70, 0.68), 0),
    "nav_red": (8, 0, (1.0, 0.06, 0.05), 0),
    "nav_green": (8, 0, (0.05, 1.0, 0.25), 1),
    "tail_white": (8, 0, (1.0, 1.0, 1.0), 2),
    "landing": (8, 0, (1.0, 1.0, 0.95), 5),
    "slime": (8, 0, (0.45, 1.0, 0.25), 9),  # formation light strips: pale panels by day, glowing with the navigation lights at night
    "strobe": (8, 0, (1.0, 0.10, 0.06), 4),
    "haze": (17, 0, (1.0, 1.0, 1.0), 0),
    "flame": (17, 0, (1.0, 0.6, 0.3), 1),
    "core": (17, 0, (0.7, 0.8, 1.0), 2),
    "disc": (17, 0, (1.0, 0.8, 0.6), 3),
}
SKIN_LIGHT = (0.50, 0.52, 0.52)  # light grey underneath
SKIN_DARK = (0.10, 0.13, 0.08)  # dark green on top
COCKPIT_TUB = (0.03, 0.03, 0.034)

MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("f4_" + name) or bpy.data.materials.new("f4_" + name)
        srgb = tuple(max(c, 0.0) ** (1 / 2.2) for c in col)
        m.diffuse_color = (*srgb, 0.3 if gid in (7, 17) else 1.0)
        m["game"] = name
        MAT[name] = m


# ---------------------------------------------------------------- mesh building
class Geo:
    def __init__(self):
        self.bm = bmesh.new()
        self.mats = []
        self.facing = []  # (face, point it must face): open sheets, whose outside cannot be worked out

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
        """A flat face through these points."""
        return self.face([self.bm.verts.new(p) for p in pts], m, toward)

    def loft(self, rings, m, cap0=True, cap1=True, cap_mat=None, skip=None):
        """Join closed rings of equal length; a ring that is a single point closes to it.
        `skip(row, i)`: leave out the face between ring `row` and the next at segment i."""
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
                if len(a) == 1 and len(b) == 1:
                    continue
                if len(a) == 1:
                    self.face([a[0], b[i], b[j]], m)
                elif len(b) == 1:
                    self.face([a[i], a[j], b[0]], m)
                else:
                    self.face([a[i], a[j], b[j], b[i]], m)
        if cap0 and len(vr[0]) > 2:
            self.face(vr[0], cap_mat or m)
        if cap1 and len(vr[-1]) > 2:
            self.face(vr[-1], cap_mat or m)

    def strip(self, rows, m, toward=None):
        """Join open rows of points of equal length (a sheet, not a tube), facing `toward`."""
        vr = [[self.bm.verts.new(p) for p in r] for r in rows]
        for a, b in zip(vr, vr[1:]):
            for i in range(len(a) - 1):
                self.face([a[i], a[i + 1], b[i + 1], b[i]], m, toward)

    def box(self, c, h, m, basis=None):
        ax, ay, az = basis or (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1)))
        vs = [self.bm.verts.new(c + ax * (h[0] * sx) + ay * (h[1] * sy) + az * (h[2] * sz)) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            self.face([vs[k] for k in q], m)

    def plate(self, outline, normal, t, m, m_back=None):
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
        # The hinge, in this object's own (local) frame: moving or turning the
        # object in Blender carries its hinge along.
        ob["pivot"] = list(pivot or V((0, 0, 0)))
        ob["axis"] = list((axis or V((1, 0, 0))).normalized())
        ob["angle"] = float(angle)
        if parent:
            ob["parent"] = parent  # what it hangs from (as PIECES in Rust), for previews
        return ob


def cutter(name, rings):
    """A solid lofted through closed rings that a well is cut with: kept in its
    own collection, out of the export. What it cuts takes its finish (well)."""
    g = Geo()
    g.loft(rings, "well")
    ob = g.finish(name, smooth=30, coll=CUTS)
    ob.hide_render = True
    ob.display_type = "WIRE"
    return ob


def carve(ob, cutters, smooth=38.0):
    """Cut these solids out of a piece's skin, leaving their walls inside it (the wells)."""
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
    """Revolve (radius, distance along axis) about the axis through c. `zig`, one
    value for each point of the profile: every other point round that ring sits
    this fraction further in (overlapping petals)."""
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


def table_at(table, y):
    """Linear interpolation of a station table (stations by descending y)."""
    if y >= table[0][0]:
        return table[0]
    for a, b in zip(table, table[1:]):
        if a[0] >= y >= b[0]:
            t = (a[0] - y) / (a[0] - b[0])
            return tuple(lerp(a[k], b[k], t) for k in range(len(a)))
    return table[-1]



def paint_faces(g, inside, m):
    """Give the faces built so far whose centres `inside` accepts the finish m."""
    k = g.mi(m)
    for f in g.bm.faces:
        if inside(f.calc_center_median()):
            f.material_index = k


# ---------------------------------------------------------------- fuselage
# station y, half width, top, height of the widest point, bottom, superellipse exponent
# (kept in step with FUSE in src/aircraft/f4/mod.rs). The nose droops: its
# underside runs almost level to the short radome while the top falls away. Aft
# of the cockpits this is the wide body over the two engines and its shoulders;
# the spine (SPINE) stands on it, flowing into it. The body ends round the two
# nozzles (station -4.70), the tail boom carrying on above and between them.
#
# Proportions (nose, spine as high as the canopies, body's end, boom, fin) from
# the public domain three-view on Wikimedia Commons (File:McDonnell Douglas F-4E
# Phantom II 3-view line drawing.png), scaled to the 11.7 m span, and photographs
# of late F-4Es at https://www.net-maquettes.com/pictures/mcdonnell-douglas-f-4-phantom-ii/
# (QF-4E walk rounds, V. Yakubov and D. Busack). Read off by eye: good to about
# 5 cm, estimates all. The cockpits (stations 6.5 to 2.6) are as they were, for
# the pit built in Rust is fitted to them; they sit some 0.3 m high and forward.
FUSE = [
    (9.45, 0.000, -0.52, -0.52, -0.52, 2.0),
    (9.30, 0.088, -0.428, -0.515, -0.605, 2.0),
    (9.00, 0.195, -0.312, -0.495, -0.705, 2.0),
    (8.60, 0.302, -0.190, -0.465, -0.805, 2.0),
    (8.10, 0.395, -0.055, -0.420, -0.872, 2.05),
    (7.50, 0.455, 0.112, -0.355, -0.902, 2.1),
    (7.00, 0.482, 0.262, -0.300, -0.900, 2.15),
    (6.50, 0.500, 0.420, -0.250, -0.880, 2.2),
    (5.80, 0.540, 0.520, -0.220, -0.920, 2.3),
    (5.00, 0.580, 0.600, -0.200, -0.950, 2.4),
    (4.20, 0.620, 0.660, -0.180, -0.960, 2.5),
    (3.40, 0.660, 0.720, -0.160, -0.960, 2.6),
    (2.60, 0.720, 0.780, -0.150, -0.960, 2.8),
    (1.80, 1.020, 0.725, -0.120, -0.960, 3.2),
    (0.80, 1.300, 0.700, -0.120, -0.960, 3.4),
    (-0.50, 1.360, 0.690, -0.120, -0.950, 3.4),
    (-1.80, 1.320, 0.680, -0.120, -0.930, 3.4),
    (-3.00, 1.225, 0.680, -0.110, -0.905, 3.4),
    (-4.00, 1.125, 0.690, -0.100, -0.885, 3.5),
    (-4.70, 1.045, 0.710, -0.080, -0.875, 3.6),
    (-4.74, 0.680, 0.780, 0.300, -0.300, 2.7),
    (-5.40, 0.620, 0.850, 0.360, -0.165, 2.6),
    (-6.20, 0.550, 0.890, 0.430, -0.055, 2.5),
    (-7.00, 0.475, 0.910, 0.500, 0.065, 2.4),
    (-7.80, 0.390, 0.915, 0.560, 0.190, 2.3),
    (-8.50, 0.300, 0.895, 0.610, 0.315, 2.2),
    (-9.00, 0.205, 0.840, 0.630, 0.420, 2.0),
    (-9.30, 0.105, 0.745, 0.632, 0.520, 2.0),
    (-9.40, 0.000, 0.632, 0.632, 0.632, 2.0),
]
# The spine from the rear canopy to the fin: station y, half width, top. Nearly level,
# as high as the canopies.
SPINE = [(2.60, 0.515, 1.366), (2.20, 0.520, 1.352), (1.50, 0.515, 1.322), (0.60, 0.495, 1.282), (-0.60, 0.465, 1.232), (-1.80, 0.430, 1.182), (-3.00, 0.395, 1.135), (-4.20, 0.350, 1.092), (-5.40, 0.300, 1.050), (-6.60, 0.245, 1.005), (-7.80, 0.200, 0.955), (-8.50, 0.160, 0.890), (-8.80, 0.150, 0.850)]
RING_N = 64
# Round the cockpit opening the ring is laid out so that vertex TUB_K (and its
# mirror image) lies exactly on the opening's edge.
TUB_K = 9
ENGINE_X = 0.50  # the engines' centrelines
ENGINE_Z = -0.36
NOZZLE_Y = -4.70  # where the nozzles leave the body
NOZZLE_LEN = 0.70  # and how far aft of that they end (plane.wgsl F4_NOZZLE)
NOZZLE_R = 0.505


def trough(y):
    """How deep the valley between the two engines is at station y: on top, underneath."""
    return 0.0, 0.13 * smoothstep(-1.5, -4.0, y) * smoothstep(-4.74, -4.70, y)


def p_lower(y, p):
    """The lower half's superellipse exponent (the same as the upper's here)."""
    return p


def tub_cut(y):
    """Half width of the cockpit opening at station y."""
    return table_at(CANOPY, y)[1] - 0.03


def spine_z(y, x, z):
    """The deck at x out, station y: the spine standing on the body (height z
    there), round behind the canopy, then flaring out into the shoulders."""
    if y > 2.601 or y < -8.8:
        return z
    _, w, top = table_at(SPINE_ROWS, y)
    x = abs(x)
    f = max(0.0, 1.0 - (x / w) ** 2.0) ** 0.5
    hoop = max(z, 0.72 + (top - 0.72) * f)
    base = table_at(FUSE, y)[2]
    flare = z + max(top - base, 0.0) / (1.0 + (x / (w * 0.92)) ** 4) * smoothstep(1.12, 0.70, x)
    return lerp(hoop, flare, smoothstep(2.6, 1.9, y))


def jet_arch(y, x):
    """The tail boom's underside over the nozzles and their jets, at x out: an
    arch round each jet, dying away aft."""
    r = 0.545 * smoothstep(-7.9, -5.3, y)
    d = r * r - (abs(x) - ENGINE_X) ** 2
    return ENGINE_Z - 0.12 * smoothstep(-4.9, -7.2, y) + math.sqrt(d) if d > 0 and y < -4.72 else -9.0


def resample(pts, n):
    """n + 1 points spaced evenly along a polyline, its ends kept."""
    d = [0.0]
    for a, b in zip(pts, pts[1:]):
        d.append(d[-1] + (b - a).length)
    out, j = [], 0
    for k in range(n + 1):
        t = d[-1] * k / n
        while j < len(pts) - 2 and d[j + 1] < t:
            j += 1
        seg = d[j + 1] - d[j]
        out.append(pts[j].lerp(pts[j + 1], (t - d[j]) / seg if seg > 1e-9 else 0.0))
    return out


def aft_ring(y, hw, top, mid, bot, p, n=RING_N + 16):
    """A ring of the body or boom: superellipse, spine, the valley under it, and
    (boom) the arches over the jets; its points evenly spread."""
    if hw < 1e-6:
        return [V((0, y, mid)) for _ in range(n)]

    def upper(x):
        return V((x, y, spine_z(y, x, mid + (top - mid) * max(0.0, 1.0 - (x / hw) ** p) ** (1 / p))))

    def side(x):
        f = max(0.0, 1.0 - (x / hw) ** p) ** (1 / p)
        return mid - (mid - bot) * f + trough(y)[1] * math.exp(-(x / 0.22) ** 2) * f

    N = 200
    xs = [hw * abs(math.sin(math.pi / 2 * k / N)) ** (2 / p) for k in range(N + 1)]
    m, foot = n // 2, 16
    if y > -4.72:
        half = resample([upper(x) for x in xs] + [V((x, y, side(x))) for x in reversed(xs[:-1])], m)
    else:
        # The edge where the boom's side meets the arch is one line of points from ring to ring.
        lo, hi = 0.0, hw
        cross = [k for k in range(N) if jet_arch(y, xs[k]) > side(xs[k])]
        if cross:
            lo, hi = xs[cross[-1]], xs[cross[-1] + 1]
            for _ in range(30):
                c = (lo + hi) / 2
                lo, hi = (c, hi) if jet_arch(y, c) > side(c) else (lo, c)
        edge = lo if cross else hw * 0.66

        def at(x):
            lo_, hi_ = sorted((side(x), jet_arch(y, x)))
            k = 0.05 * smoothstep(-5.5, -6.0, y) * smoothstep(edge, edge * 0.85, x)
            return V((x, y, hi_ + 0.25 * max(k - (hi_ - lo_), 0.0) ** 2 / k if k > 1e-6 else hi_))

        flank = [V((x, y, side(x))) for x in (hw - (hw - edge) * (k / 60) ** 2 for k in range(61))]
        half = resample([upper(x) for x in xs], m - foot - 7) + resample(flank, 7)[1:] + resample([at(edge * (1 - k / 160)) for k in range(161)], foot)[1:]
    half[0].x = half[-1].x = 0.0
    return half + [V((-v.x, v.y, v.z)) for v in half[-2:0:-1]]


def fuse_ring(y, hw, top, mid, bot, p, n=RING_N, tub=0.0):
    hw = max(hw, 0.0)
    q = n // 4
    angs = [2 * math.pi * k / n for k in range(n)]
    if tub > 0.0 and hw > 1e-6:
        # x = hw cos(a)^(2/p) = the opening's edge
        a0 = math.acos(min(tub_cut(y) / hw, 0.98) ** (p / 2))
        for i in range(q + 1):
            a = a0 * i / TUB_K if i <= TUB_K else a0 + (math.pi / 2 - a0) * (i - TUB_K) / (q - TUB_K)
            angs[i] = lerp(angs[i], a, tub)
            angs[2 * q - i] = math.pi - angs[i]
    pts = []
    for a in angs:
        c, s = math.cos(a), math.sin(a)
        x = hw * math.copysign(abs(c) ** (2 / p), c)
        f = abs(s) ** (2 / p)
        pts.append(V((x, y, mid + (top - mid) * f if s >= 0 else mid - (mid - bot) * f)))
    return pts


def fuse_top(y):
    return table_at(FUSE, y)[2]


def fuse_z(y, x, upper=True):
    """Height of the fuselage skin at station y, x out from the centreline."""
    _, hw, top, mid, bot, p = table_at(FUSE, y)
    f = max(0.0, 1.0 - (min(abs(x), hw) / max(hw, 1e-6)) ** p) ** (1 / p)
    if upper:
        return spine_z(y, x, mid + (top - mid) * f)
    return max(mid - (mid - bot) * f + trough(y)[1] * math.exp(-(x / 0.22) ** 2) * f, jet_arch(y, x))


def fuse_hw(y, z):
    """Half width of the fuselage at station y, height z."""
    _, hw, top, mid, bot, p = table_at(FUSE, y)
    f = min(1.0, abs(z - mid) / max((top - mid) if z >= mid else (mid - bot), 1e-6))
    return hw * max(0.0, 1.0 - f ** p) ** (1 / p)


SPINE_ROWS = spline_rows(SPINE, 0, len(SPINE) - 1, 6)


def blade(g, base, chord, height, t, down=False, m="skin"):
    """A swept blade antenna standing on `base`, thin at its edges."""
    s = -1.0 if down else 1.0
    rows = []
    for f in (0.0, 0.5, 0.92, 1.0):
        c = chord * lerp(1.0, 0.62, f) * (0.86 if f == 1.0 else 1.0)
        y0 = base.y + chord / 2 - chord * 0.42 * f
        z = base.z + s * height * f
        tt = t * lerp(1.0, 0.6, f)
        rows.append([V((base.x + sx * tt * w, y0 - c * u, z)) for sx, w, u in ((0, 0, 0.0), (1, 0.8, 0.15), (1, 1.0, 0.4), (1, 0.6, 0.75), (0, 0, 1.0), (-1, 0.6, 0.75), (-1, 1.0, 0.4), (-1, 0.8, 0.15))])
    g.loft(rows, m)
    g.box(V((base.x, base.y, base.z)), (t * 2.2, chord * 0.56, 0.005), m)


def patch(g, fn, m, toward):
    """A sheet: fn(i, j) for a grid given as fn.nu, fn.nv."""
    g.strip([[fn(i / fn.nu, j / fn.nv) for i in range(fn.nu + 1)] for j in range(fn.nv + 1)], m, toward=toward)


def skin_strip(g, s, y0, z0, y1, z1, hh, at, m="slime", n=10, proud=0.003):
    """A thin strip lying on the side skin along (y0, z0)-(y1, z1), 2 hh tall; at(y, z): the skin's x there."""
    rows = []
    d = V((0, y1 - y0, z1 - z0)).normalized()
    up = V((0, -d.z, d.y))
    for k in range(n + 1):
        p = V((0, lerp(y0, y1, k / n), lerp(z0, z1, k / n)))
        row = []
        for h, o in ((-hh, 0.0), (-hh, proud), (0.0, proud), (hh, proud), (hh, 0.0)):
            q = p + up * h
            row.append(V((s * (at(q.y, q.z) + o), q.y, q.z)))
        rows.append(row)
    g.strip(rows, m, toward=V((s * 9.0, (y0 + y1) / 2, (z0 + z1) / 2)))


# ---------------------------------------------------------------- the airframe
# The cockpits (front and rear, one opening): rows of the nose section the
# opening runs between, its floor.
TUB_Y = (6.2, 2.75)
TUB_FLOOR = 0.22
TUB_RIM = []  # per row of the opening: the ring's points from its right edge over the top to its left edge


def fuselage():
    idx = {round(r[0], 2): i for i, r in enumerate(FUSE)}
    for name, y0, y1 in (("radome", 9.45, 8.10), ("nose section", 8.10, 2.60), ("fuselage", 2.60, -3.00), ("tail cone", -3.00, -9.40)):
        g = Geo()
        if name == "tail cone":
            rows = spline_rows(FUSE, idx[y0], idx[-4.70], 4) + spline_rows(FUSE[idx[-4.74]:], 0, len(FUSE) - 1 - idx[-4.74], 4)
        else:
            rows = spline_rows(FUSE, idx[y0], idx[y1], 5 if name == "radome" else 4)
        if name == "nose section":
            weight = lambda y: smoothstep(6.8, 6.3, y) * smoothstep(2.6, 2.85, y)
            rings = [fuse_ring(*r, tub=weight(r[0])) for r in rows]
            inside = [TUB_Y[1] < r[0] < TUB_Y[0] for r in rows]
            TUB_RIM.extend(rings[i][TUB_K:RING_N // 2 - TUB_K + 1] for i in range(len(rows)) if inside[i])
            g.loft(rings, "skin", skip=lambda row, i: inside[row] and inside[row + 1] and TUB_K <= i < RING_N // 2 - TUB_K)
            nose_details(g)
        elif name == "radome":
            g.loft([fuse_ring(*r) for r in rows], "radome")
            # The pitot head on the radome's tip.
            tube(g, [V((0, 9.38, -0.515)), V((0, 9.48, -0.525)), V((0, 9.56, -0.531)), V((0, 9.84, -0.545))], lambda t: 0.034 - 0.022 * smoothstep(0.0, 0.6, t), "radome", n=12)
        else:
            rings = [aft_ring(*r) for r in rows]
            end = [k for k, r in enumerate(rows) if r[0] == -4.70]
            # (the flat end of the body round the nozzles is made below, with holes for them)
            g.loft(rings, "skin", skip=(lambda row, i: row == end[0]) if end else None)
        if name == "fuselage":
            belly_details(g)
        if name == "tail cone":
            tail_details(g)
        ob = g.finish(name)
        if name == "nose section":
            carve(ob, [nose_well()])

    # What stands on the spine: blade antennas, the upper anti-collision light,
    # the refuelling receptacle's fairing, and the raised vent box ahead of the fin.
    g = Geo()
    top = lambda y: table_at(SPINE_ROWS, y)[2]
    blade(g, V((0, 1.55, top(1.55) - 0.004)), 0.24, 0.17, 0.012)
    blade(g, V((0, -2.75, top(-2.75) - 0.004)), 0.20, 0.20, 0.011)
    lathe(g, V((0, -1.2, top(-1.2) - 0.012)), V((0, 0, 1)), [(0.052, 0.0), (0.052, 0.014), (0.046, 0.018)], "steel", n=20, caps=(False, False))
    lathe(g, V((0, -1.2, top(-1.2) - 0.012)), V((0, 0, 1)), [(0.045, 0.016), (0.043, 0.040), (0.030, 0.056), (0.0, 0.061)], "strobe", n=20, caps=(False, False))
    rows = []
    for y, w, h in ((-1.42, 0.02, 0.0), (-1.50, 0.12, 0.030), (-1.62, 0.17, 0.045), (-2.10, 0.17, 0.045), (-2.32, 0.12, 0.028), (-2.45, 0.02, 0.0)):
        rows.append([V((x, y, fuse_z(y, x) + (h * (1 - (abs(x) / w) ** 6) if abs(x) < w else 0.0) - 0.003)) for x in (w * 1.02 * math.sin(math.pi / 2 * (k / 6 - 1)) for k in range(13))])
    g.strip(rows, "skin", toward=V((0, -1.9, 9.0)))
    g.finish("spine")


# The nose gear well under the front cockpit: half width, aft end, front end, roof.
NOSE_WELL = (0.24, 4.80, 6.62, -0.30)


def nose_well():
    hw, y0, y1, zt = NOSE_WELL
    return cutter("nose well", [[V((-hw, y, -1.4)), V((hw, y, -1.4)), V((hw, y, zt)), V((-hw, y, zt))] for y in (y1, y0)])


def round_box(y, w, z0, z1, n=28, e=0.55):
    """A round-cornered closed section at station y."""
    zc, hh = (z0 + z1) / 2, (z1 - z0) / 2
    out = []
    for k in range(n):
        a = 2 * math.pi * k / n
        c, s = math.cos(a), math.sin(a)
        out.append(V((w * math.copysign(abs(c) ** e, c), y, zc + hh * math.copysign(abs(s) ** e, s))))
    return out


def nose_details(g):
    # The gun: the M61's long fairing under the nose, its flat front with the
    # muzzle's opening standing out under the radome.
    st = [(8.74, 0.088, -1.075, -0.875), (8.70, 0.104, -1.095, -0.86), (8.55, 0.118, -1.110, -0.80), (8.20, 0.150, -1.130, -0.78), (7.80, 0.176, -1.140, -0.74), (7.40, 0.186, -1.130, -0.72), (7.05, 0.176, -1.085, -0.70), (6.85, 0.150, -1.020, -0.70), (6.70, 0.100, -0.925, -0.72)]
    rings = [round_box(*r) for r in spline_rows(st, 0, len(st) - 1, 3)]
    g.loft(rings, "skin", False, True)
    y, w, z0, z1 = st[0]
    inner = [round_box(y + 0.004, w * 0.80, z0 + 0.018, z1 - 0.022), round_box(y - 0.05, w * 0.74, z0 + 0.026, z1 - 0.030), round_box(y - 0.35, w * 0.70, z0 + 0.03, z1 - 0.035)]
    g.loft([rings[0], inner[0]], "steel", False, False)
    g.loft(inner, "inlet", False, True)
    for k in range(3):  # three of the barrels, seen in it
        a = math.pi / 2 + 2 * math.pi * k / 3
        p = V((0.034 * math.cos(a), y - 0.10, (z0 + z1) / 2 + 0.034 * math.sin(a)))
        tube(g, [p, p - V((0, 0.2, 0))], 0.017, "steel", n=8)
    # Gun gas vents along the fairing's sides.
    for s in (1, -1):
        for y in (7.80, 7.70, 7.60, 7.50, 7.40):
            g.box(V((s * 0.181, y, -0.985)), (0.006, 0.030, 0.014), "inlet")
    for s in (1, -1):
        # Total temperature probe and the angle-of-attack vane on the sides.
        y, z = 7.62, -0.36
        x = fuse_hw(y, z)
        lathe(g, V((s * (x - 0.004), y, z)), V((s, 0, 0)), [(0.0, 0.004), (0.045, 0.004), (0.045, 0.0)], "steel", n=20, caps=(False, False))
        if s < 0:
            tube(g, [V((s * x, y, z)), V((s * (x + 0.05), y, z)), V((s * (x + 0.055), y + 0.04, z))], 0.010, "steel", n=8)
        else:
            tube(g, [V((s * x, y, z)), V((s * (x + 0.09), y, z))], lambda t: 0.013 - 0.006 * t, "steel", n=8)
        # Formation light strip.
        skin_strip(g, s, 7.42, -0.13, 6.72, -0.09, 0.024, fuse_hw)


def belly_details(g):
    # Blade antennas and the lower anti-collision light.
    blade(g, V((0, 1.75, fuse_z(1.75, 0, upper=False) + 0.004)), 0.22, 0.15, 0.012, down=True)
    z = fuse_z(0.9, 0, upper=False)
    lathe(g, V((0, 0.9, z + 0.012)), V((0, 0, -1)), [(0.050, 0.0), (0.050, 0.014), (0.044, 0.018)], "steel", n=20, caps=(False, False))
    lathe(g, V((0, 0.9, z + 0.012)), V((0, 0, -1)), [(0.043, 0.016), (0.040, 0.038), (0.028, 0.052), (0.0, 0.057)], "strobe", n=20, caps=(False, False))
    for s in (1, -1):
        # Formation light strip on the body's side, aft.
        skin_strip(g, s, -1.10, 0.20, -1.95, 0.17, 0.026, fuse_hw)


def tail_details(g):
    # The flat end of the body round the nozzles.
    ye = -4.705
    n = 32
    row = table_at(FUSE, -4.70)
    ring = aft_ring(*row)
    zs = [lerp(-0.90, 1.08, k / n) for k in range(n + 1)]

    def half_at(z):
        best = 0.0
        for a, b in zip(ring, ring[1:]):
            if a.x >= 0 and b.x >= 0 and (a.z - z) * (b.z - z) <= 0 and abs(a.z - b.z) > 1e-9:
                best = max(best, lerp(a.x, b.x, (z - a.z) / (b.z - a.z)))
        return best

    for z0, z1 in zip(zs, zs[1:]):
        w0, w1 = half_at(z0), half_at(z1)
        m = 36
        for k in range(m):
            u0, u1 = 2 * k / m - 1, 2 * (k + 1) / m - 1
            q = [V((u0 * w0, ye, z0)), V((u1 * w0, ye, z0)), V((u1 * w1, ye, z1)), V((u0 * w1, ye, z1))]
            c = (q[0] + q[1] + q[2] + q[3]) / 4
            if math.hypot(abs(c.x) - ENGINE_X, c.z - ENGINE_Z) < NOZZLE_R - 0.075 or (w0 < 1e-6 and w1 < 1e-6):
                continue
            g.poly(q, "skin", toward=c + V((0, -5, 0)))
    # The arresting hook, stowed along the keel between the jets.
    a, b = V((0, -4.95, fuse_z(-4.95, 0.0, False) - 0.045)), V((0, -7.62, 0.005))
    d = (b - a).normalized()
    g.box(a + V((0, 0.02, 0.05)), (0.085, 0.13, 0.065), "steel")
    tube(g, [a, a + d * 0.35, a.lerp(b, 0.6), b], lambda t: 0.058 - 0.018 * t, "hook", n=14)
    lathe(g, b, d, [(0.046, -0.06), (0.052, -0.04), (0.052, 0.03), (0.044, 0.05)], "steel", n=16, caps=(False, False))
    g.box(b + d * 0.10 + V((0, 0, -0.012)), (0.044, 0.085, 0.030), "steel")
    g.box(b + d * 0.17 + V((0, 0, -0.045)), (0.040, 0.030, 0.050), "steel")
    # The fuel dump mast over the parachute door at the boom's tip, the drain under it.
    tube(g, [V((0, -9.20, 0.80)), V((0, -9.41, 0.80))], 0.020, "steel", n=10)
    tube(g, [V((0.10, -8.4, 0.34)), V((0.10, -8.52, 0.30)), V((0.10, -8.60, 0.29))], 0.010, "steel", n=8)
    for s in (1, -1):
        # The plate over the stabilator's shaft.
        c = V((s * 0.405, S_PIVOT_Y, 0.66))
        n_ = V((s, 0, 0.18)).normalized()
        lathe(g, c, n_, [(0.0, 0.020), (0.10, 0.020), (0.12, 0.010), (0.125, -0.03)], "skin", n=24, caps=(False, False))


def intakes():
    # station y, centre x, half width, half height, centre height: a tall box with
    # rounded corners standing off the fuselage's side at the lip, carrying on aft
    # as the body's side; from about station 0.4 it sinks into the body.
    T = [(3.90, 1.020, 0.320, 0.655, -0.060), (3.50, 1.005, 0.348, 0.690, -0.070), (3.00, 0.980, 0.382, 0.715, -0.085), (2.40, 0.955, 0.415, 0.735, -0.095), (1.60, 0.925, 0.450, 0.752, -0.105), (0.90, 0.905, 0.468, 0.745, -0.110), (0.20, 0.890, 0.462, 0.690, -0.115), (-0.60, 0.860, 0.440, 0.560, -0.125), (-1.40, 0.830, 0.360, 0.380, -0.130)]
    N = 60

    def ring(s, y, cx, hw, hh, zc, inset=0.0, ahead=0.0):
        # The lip is raked: its top is further forward than its bottom.
        rake = 0.15 * smoothstep(2.9, 3.85, y)
        out = []
        for k in range(N):
            a = 2 * math.pi * k / N
            c, sn = math.cos(a), math.sin(a)
            e = 0.52 if c > 0 else 0.34
            dz = (hh - inset) * math.copysign(abs(sn) ** 0.55, sn)
            out.append(V(((cx + (hw - inset) * math.copysign(abs(c) ** e, c)) * s, y + ahead + rake * dz / hh, zc + dz)))
        return out

    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        rows = spline_rows(T, 0, len(T) - 1, 4)
        y, cx, hw, hh, zc = T[0]
        lip = [(0.026, -0.05), (0.022, -0.014), (0.016, 0.006), (0.009, 0.012), (0.002, 0.006)]
        # The duct, pale for its first metre and then dark; its inner wall is the
        # variable ramp, closing the throat; at the end the compressor's face.
        deep = [ring(s, y - 2.3, cx - 0.10, hw * 0.98, hh * 0.72, zc - 0.03, 0.03), ring(s, y - 1.6, cx + 0.00, hw * 0.86, hh * 0.86, zc - 0.02, 0.03), ring(s, y - 1.0, cx + 0.050, hw * 0.84, hh * 0.96, zc, 0.03)]
        g.loft(deep, "duct_deep", True, False, cap_mat="inlet")
        g.loft([deep[-1], ring(s, y - 0.55, cx + 0.045, hw * 0.85, hh * 0.99, zc, 0.028), ring(s, y - 0.25, cx + 0.020, hw * 0.93, hh, zc, 0.027), ring(s, *T[0], 0.026, -0.05)], "duct", False, False)
        n0 = len(g.bm.faces)
        g.loft([ring(s, *T[0], i, f) for i, f in lip] + [ring(s, *r) for r in rows], "skin", False, True)
        # The ramp: the fixed fore part standing off the fuselage, as tall as the
        # duct, its raked edge sharp; then the hinged part, with its bleed holes, into the duct.
        zt, zb = zc + hh - 0.012, zc - hh + 0.030
        xi = cx - hw
        front = lambda z: 4.80 + 0.17 * (z - zc) / hh
        rr = []
        for f, x, th in ((0.0, xi - 0.045, 0.0008), (0.06, xi - 0.040, 0.006), (0.30, xi - 0.022, 0.011), (0.55, xi - 0.004, 0.012), (0.56, xi - 0.004, 0.009), (0.80, xi + 0.030, 0.012), (1.0, xi + 0.075, 0.012)):
            row = []
            for z in (zb, zb + 0.02, zc, zt - 0.02, zt):
                yy = lerp(front(z), 3.42, f)
                row.append(V(((x + th) * s, yy, z)))
            for z in (zt, zt - 0.02, zc, zb + 0.02, zb):
                yy = lerp(front(z), 3.42, f)
                row.append(V(((x - th) * s, yy, z)))
            rr.append(row)
        g.loft(rr, "skin", True, True)
        # The struts across the gap to the fuselage, and the wedge that turns its air away.
        for zz in (zc + 0.40, zc + 0.02, zc - 0.36):
            x0 = fuse_hw(4.05, zz) - 0.02
            g.box(V(((x0 + xi) / 2 * s, 4.02, zz)), (abs(xi - x0) / 2 + 0.005, 0.16, 0.007), "skin")
        g.strip([[V((s * (fuse_hw(3.9, z) - 0.02), 3.95, z)) for z in (zb, zc, zt)], [V((s * (xi + 0.02), 3.45, z)) for z in (zb, zc, zt)]], "inlet", toward=V((s * 2.0, 9.0, zc)))
        g.finish(side + " intake")


PETALS = 24


def petal_ring(c, r, a, sunk=0.0, gap=0.10):
    """A ring of the nozzle at radius r, distance a aft: PETALS flat flaps, the
    seals between them `sunk` further in."""
    out = []
    step = 2 * math.pi / PETALS
    for k in range(PETALS):
        for f, low in ((-0.5 + gap, 0), (0.0, 0), (0.5 - gap, 0), (0.5 - gap * 0.85, 1), (0.5 + gap * 0.85, 1)):
            t = (k + f) * step
            rr = r - sunk if low else r * math.cos((0.5 - gap) * step) / math.cos(f * step)
            out.append(c + V((math.cos(t) * rr, -a, math.sin(t) * rr)))
    return out


def nozzles():
    L = NOZZLE_LEN
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        c = V((ENGINE_X * s, NOZZLE_Y, ENGINE_Z))
        aft = V((0, -1, 0))
        P = lambda r, a, sunk=0.0: petal_ring(c, r, a, sunk)
        # The bright ring the flaps are hinged to, with its bolts.
        lathe(g, c, aft, [(0.44, 0.0), (0.496, 0.0), (NOZZLE_R, 0.012), (NOZZLE_R, 0.085), (0.500, 0.096), (0.484, 0.098)], "ring", n=64, caps=(False, False))
        for k in range(PETALS):
            t = 2 * math.pi * k / PETALS
            d = V((math.cos(t), 0, math.sin(t)))
            g.box(c + aft * 0.092 + d * 0.499, (0.007, 0.022, 0.016), "ring", (d, aft, d.cross(aft)))
        # The outer flaps ("turkey feathers"), long and nearly parallel, drawing in a little to the lip.
        g.loft([P(0.486, 0.095, 0.010), P(0.494, 0.13, 0.013), P(0.496, 0.28, 0.013), P(0.490, 0.45, 0.013), P(0.474, 0.61, 0.012), P(0.459, L - 0.005, 0.011), P(0.455, L, 0.009), P(0.449, L - 0.002, 0.007)], "exhaust", False, False)
        # Inside them the divergent flaps, then a step to the inner nozzle's own flaps and the liner.
        g.loft([P(0.449, L - 0.002, 0.007), P(0.444, L - 0.06, -0.006), P(0.418, 0.43, -0.007), P(0.392, 0.25, -0.006)], "nozzle_in", False, False)
        g.loft([P(0.392, 0.25, -0.006), P(0.372, 0.17), P(0.355, 0.20)], "nozzle_in", False, False)
        g.loft([P(0.355, 0.20), P(0.345, 0.285, 0.004), P(0.333, 0.29, 0.004), P(0.335, 0.20, -0.003), P(0.352, 0.05), P(0.365, -0.10)], "nozzle_in", False, False)
        lathe(g, c, aft, [(0.365, -0.10), (0.385, -0.45), (0.385, -0.78)], "nozzle_in", n=48, caps=(False, False))
        # The flame holder's gutters on their struts, and the turbine's exit cone behind them.
        for r in (0.30, 0.215, 0.135):
            lathe(g, c, aft, [(r - 0.024, -0.62), (r, -0.655), (r + 0.024, -0.62), (r + 0.018, -0.618), (r, -0.640), (r - 0.018, -0.618), (r - 0.024, -0.62)], "burner", n=40, caps=(False, False))
        lathe(g, c, aft, [(0.385, -0.78), (0.17, -0.78), (0.15, -0.74), (0.09, -0.66), (0.0, -0.60)], "burner", n=32, caps=(False, False))
        for k in range(8):
            a = 2 * math.pi * (k + 0.5) / 8
            d = V((math.cos(a), 0, math.sin(a)))
            g.box(c - aft * 0.66 + d * 0.235, (0.15, 0.03, 0.008), "burner", (d, aft, d.cross(aft)))
        g.finish(side + " nozzle", smooth=24)


def plume():
    """The exhaust, drawn in the game's transparent pass: shells and discs whose
    brightness plane.wgsl works out from the engines (material 17, `plume`).
    Haze first, then the flames, their cores and the discs: they are drawn in
    this order."""
    g = Geo()
    aft = V((0, -1, 0))
    exit_y = NOZZLE_Y - NOZZLE_LEN

    def shell(prof, m, n, sub):
        for s in (1, -1):
            rows = spline_rows(prof, 0, len(prof) - 1, sub)
            lathe(g, V((ENGINE_X * s, exit_y, ENGINE_Z)), aft, [(max(r, 0.0), a) for a, r in rows], m, n=n, caps=(False, False))

    # distance aft of the nozzle exit, radius
    shell([(-0.05, 0.36), (1.0, 0.52), (3.0, 0.66), (6.0, 0.74), (9.0, 0.64), (11.0, 0.34), (12.0, 0.0)], "haze", 16, 2)
    shell([(-0.14, 0.325), (0.4, 0.37), (1.2, 0.36), (2.2, 0.32), (3.4, 0.26), (4.8, 0.18), (6.0, 0.09), (6.9, 0.0)], "flame", 20, 3)
    shell([(-0.14, 0.26), (0.5, 0.25), (1.3, 0.21), (2.3, 0.155), (3.4, 0.09), (4.5, 0.0)], "core", 20, 3)
    # Discs across the jet: what is seen of the flame looking up it from behind, where the shells are edge on.
    for s in (1, -1):
        for k in range(12):
            a = 0.12 + 5.2 * (k / 11) ** 1.3
            lathe(g, V((ENGINE_X * s, exit_y, ENGINE_Z)), aft, [(0.0, a), (0.36 * (1.0 - 0.75 * a / 5.6), a)], "disc", n=20, caps=(False, False))
    ob = g.finish("afterburner", smooth=80, recalc=False)
    ob.hide_render = True
    ob.display_type = "WIRE"


# ---------------------------------------------------------------- canopy
# (Everything inside the cockpits is built in Rust: src/aircraft/f4/pit.rs.)
# station y, half width at the sill, height of the top: the windscreen, the
# front canopy, the rear canopy, ending at the spine.
CANOPY = [(6.55, 0.36, 0.48), (6.25, 0.42, 0.80), (5.90, 0.47, 1.06), (5.55, 0.50, 1.22), (5.10, 0.52, 1.31), (4.60, 0.53, 1.35), (4.10, 0.54, 1.38), (3.60, 0.54, 1.39), (3.10, 0.53, 1.38), (2.70, 0.50, 1.36), (2.40, 0.46, 1.34)]
CANOPY_ROWS = spline_rows(CANOPY, 0, len(CANOPY) - 1, 6)
# The frames: the windscreen's arch; each canopy's fore and aft hoops, and the
# fixed deck between the two canopies (middle station, half its width, how
# proud of the glass it stands).
FRAME_WS = 5.72
HOOPS = ((FRAME_WS, 0.032, 0.016), (5.656, 0.030, 0.021), (4.575, 0.052, 0.024), (4.400, 0.112, 0.014), (4.218, 0.058, 0.024), (2.785, 0.075, 0.022), (2.655, 0.046, 0.012))


def canopy_arc(y, w, zt, grow=0.0, n=20):
    z0 = fuse_top(y) - 0.04
    return [V(((w + grow) * math.cos(a), y, z0 + (zt + grow - z0) * math.sin(a))) for a in (math.pi * k / n for k in range(n + 1))]


def glass_at(y, a, grow=0.0):
    """A point of the canopy at station y, angle a up from the right sill."""
    _, w, zt = table_at(CANOPY_ROWS, y)
    z0 = fuse_top(y) - 0.04
    return V(((w + grow) * math.cos(a), y, z0 + (zt + grow - z0) * math.sin(a)))


def canopy():
    g = Geo()
    g.loft([canopy_arc(*r, n=44) for r in CANOPY_ROWS if r[0] > 2.63], "glass", False, False)
    g.finish("canopy", smooth=60)

    g = Geo()
    n = 44
    angs = [math.pi * k / n for k in range(n + 1)]
    for y, half, outer in HOOPS:
        # A flat-faced hoop, its corners eased, black inside.
        e = min(0.006, outer * 0.5)
        rows = [[glass_at(y + dy, a, gr) for a in angs] for dy, gr in ((-half, -0.014), (-half, outer - e), (-half + e, outer), (0.0, outer + 0.001), (half - e, outer), (half, outer - e), (half, -0.014))]
        # (the front hoop's rear face is before the pilot's eyes: black, like its inside)
        g.strip(rows if y < 5.0 else rows[1:], "skin", toward=None)
        if y > 5.0:
            g.strip(rows[:2], "cockpit", toward=V((0, y - 3.0, 0.75)))
        g.strip([rows[-1], rows[0]], "cockpit", toward=V((0, y, 0.75)))
    # The windscreen's posts either side of its flat centre panel.
    for s in (1, -1):
        a0 = math.pi * 7 / 20
        rows = []
        for j in range(9):
            y = lerp(FRAME_WS, 6.47, j / 8)
            _, w, zt = table_at(CANOPY_ROWS, y)
            da = 0.026 / max(math.hypot(w * math.sin(a0), (zt - fuse_top(y) + 0.04) * math.cos(a0)), 0.05)
            row = [glass_at(y, a0 + k * da, gr) for k, gr in ((-1.15, -0.008), (-1.0, 0.010), (0.0, 0.013), (1.0, 0.010), (1.15, -0.008))]
            rows.append([M(p, s) for p in row])
        g.strip(rows, "skin", toward=V((s * 3, 7.5, 5.0)))
        g.strip([[r[0], r[-1]] for r in rows], "cockpit", toward=V((0, 5.0, 0.6)))
    for s in (1, -1):
        # The canopies' and windscreen's lower rails: a band along the glass's foot.
        for y0, y1, tall, proud in ((6.50, FRAME_WS, 0.060, 0.013), (5.676, 4.528, 0.105, 0.021), (4.27, 2.72, 0.105, 0.021)):
            rows = []
            m = max(4, int((y0 - y1) / 0.10))
            for k in range(m + 1):
                y = lerp(y0, y1, k / m)
                _, w, zt = table_at(CANOPY_ROWS, y)
                z0 = fuse_top(y) - 0.04
                a1 = math.asin(min((tall * smoothstep(6.56, 6.2, y) + 0.045) / (zt - z0), 0.95))
                row = [glass_at(y, a, gr) for a, gr in ((0.0, proud), (a1 * 0.5, proud), (a1 * 0.92, proud), (a1, proud * 0.6), (a1, -0.012), (0.0, -0.012))]
                rows.append([M(p, s) for p in row])
            g.strip([r[:5] for r in rows], "skin", toward=V((s * 8, (y0 + y1) / 2, 2.0)))
            g.strip([r[4:] for r in rows], "cockpit", toward=V((0, (y0 + y1) / 2, 0.9)))
            for r in (rows[0], rows[-1]):
                g.poly(r, "skin", toward=r[0] + V((0, 5 if r is rows[0] else -5, 0)))
        # (the seal along the canopies' foot)
        tube(g, [V((s * (r[1] + 0.017), r[0], fuse_top(r[0]) - 0.010)) for r in CANOPY_ROWS[1::2] if r[0] > 2.63], 0.008, "frame", n=8)
        # The sill: the canopy's rail standing on the fuselage, painted outside, black inside.
        rows = [r for r in CANOPY_ROWS[::2] if r[0] > 2.55]
        outer = [[V((s * (w + 0.075), y, fuse_z(y, w + 0.075) - 0.012)), V((s * (w + 0.050), y, lerp(fuse_z(y, w + 0.050), fuse_top(y) - 0.02, 0.35))), V((s * (w + 0.030), y, fuse_top(y) - 0.030)), V((s * (w + 0.018), y, fuse_top(y) - 0.018)), V((s * (w - 0.022), y, fuse_top(y) - 0.018))] for y, w, _ in rows]
        inner = [[V((s * (w - 0.022), y, fuse_top(y) - 0.02)), V((s * (w - 0.022), y, fuse_z(y, w) - 0.04))] for y, w, _ in rows]
        g.strip(outer, "skin", toward=V((s * 8.0, 4.5, 6.0)))
        g.strip(inner, "cockpit", toward=V((0, 4.5, 0.8)))
    g.finish("canopy frame", smooth=50)


def naca_t(x, t):
    x = max(0.0, min(1.0, x))
    return 5 * t * (0.2969 * math.sqrt(x) - 0.1260 * x - 0.3516 * x * x + 0.2843 * x ** 3 - 0.1036 * x ** 4)


def foil_ring(sect, t, a, b, m=18):
    """A closed section from chord fraction a to b; t the thickness ratio, or a
    function of the chord fraction (a root fillet)."""
    le, c, cdir, up = sect
    tt = t if callable(t) else (lambda x: t)
    xs = [a + (b - a) * (1 - math.cos(math.pi * k / m)) / 2 for k in range(m + 1)]
    # (a leading edge has a radius, not a flat face; a trailing edge is 5 mm thick)
    thin = lambda x: 0.0025 * min(1.0, x * c / 0.01)
    upper = [le + cdir * (c * x) + up * max(c * naca_t(x, tt(x)), thin(x)) for x in xs]
    lower = [le + cdir * (c * x) - up * max(c * naca_t(x, tt(x)), thin(x)) for x in reversed(xs)]
    return upper + lower


def surface(g, sect, u0, u1, a, b, t, m="skin", nu=6, tk=None):
    """`tk(u, x)`: how much thicker than t the section at u is at chord fraction x."""
    rings = []
    for k in range(nu):
        u = lerp(u0, u1, k / (nu - 1))
        rings.append(foil_ring(sect(u), (lambda x, u=u: t * tk(u, x)) if tk else t, a, b))
    g.loft(rings, m)


def hinge(sect, u, xc):
    le, c, cdir, _ = sect(u)
    return le + cdir * (c * xc)


def wick(g, p, aft=V((0, -1, 0)), up=V((0, 0, 1))):
    """A static discharger trailing from point p: a fine rod on a little base."""
    g.box(p + aft * 0.02, (0.006, 0.025, 0.004), "skin", (up.cross(aft).normalized(), aft, up))
    tube(g, [p + aft * 0.03, p + aft * 0.14], 0.0035, "rubber", n=5)


def pair_axis(right_axis, s):
    """The axis a mirrored piece turns about so equal angles move both sides alike (as Builder::pair)."""
    return right_axis if s > 0 else -M(right_axis, -1)


def wheel(g, c, r, hw, rim=0.47, holes=9, n=48):
    """A tyre with its ribbed tread and round shoulders on a dished, white wheel
    with lightening holes, tie bolts and a hub cap (both faces alike)."""
    X = V((1, 0, 0))
    b = r * rim
    # The tyre: bead, sidewall, shoulder, then the tread with its grooves.
    half = [(b - 0.004, hw * 0.70), (b + 0.004, hw * 0.80), (b + (r - b) * 0.22, hw * 0.965), (b + (r - b) * 0.45, hw), (b + (r - b) * 0.66, hw * 0.965), (b + (r - b) * 0.83, hw * 0.86), (b + (r - b) * 0.94, hw * 0.73), (r - 0.0035, hw * 0.62)]
    tread = []
    for x in (0.44, 0.15):
        w = 0.0045 / hw
        tread += [(r - 0.0008, hw * (x + w * 1.6)), (r - 0.008, hw * (x + w)), (r - 0.008, hw * (x - w)), (r - 0.0004, hw * (x - w * 1.6))]
    right = half + tread
    prof = [(rr, -x) for rr, x in right] + [(rr, x) for rr, x in reversed(right)]
    lathe(g, c, X, prof, "rubber", n=n, caps=(False, False))
    for side in (-1, 1):
        ax = X * side
        # rim flange, the dished web, the hub boss and its cap
        lathe(g, c, ax, [(b + 0.002, hw * 0.60), (b + 0.006, hw * 0.80), (b - 0.002, hw * 0.86), (b - 0.012, hw * 0.84), (b - 0.020, hw * 0.60), (b * 0.80, hw * 0.52), (b * 0.52, hw * 0.60), (b * 0.44, hw * 0.74), (b * 0.36, hw * 0.78)], "hub", n=32, caps=(False, False))
        lathe(g, c, ax, [(b * 0.36, hw * 0.78), (b * 0.33, hw * 0.84), (b * 0.24, hw * 0.90), (b * 0.10, hw * 0.92), (0.0, hw * 0.92)], "hub", n=24, caps=(False, False))
        for k in range(holes):
            a = 2 * math.pi * k / holes
            d = V((0, math.cos(a), math.sin(a)))
            p = c + ax * (hw * 0.535) + d * (b * 0.72)
            lathe(g, p, ax, [(b * 0.135, -0.004), (b * 0.135, 0.004), (b * 0.112, 0.005)], "hub", n=10, caps=(False, False))
            lathe(g, p, ax, [(b * 0.114, 0.0045), (0.0, 0.0042)], "inlet", n=10, caps=(False, False))
            a += math.pi / holes
            d = V((0, math.cos(a), math.sin(a)))
            lathe(g, c + ax * (hw * 0.52) + d * (b * 0.80), ax, [(0.0085, 0.0), (0.0085, 0.010), (0.0045, 0.011), (0.0045, 0.016), (0.0, 0.016)], "steel", n=6, caps=(False, False))


def stow(pivot, down, up):
    d0, d1 = down - pivot, up - pivot
    return d0.cross(d1).normalized(), d0.angle(d1)


def link(g, a, b, wide, w0, w1, t, m="strut"):
    """A forged link from a to b: a flat arm `wide` across at its ends (half
    widths w0, w1), t thick, with an eye at each end."""
    d = (b - a).normalized()
    wide = (wide - d * wide.dot(d)).normalized()
    n = d.cross(wide)
    sec = lambda p, w: [p + wide * w + n * t * 0.6, p + wide * w * 0.8 + n * t, p - wide * w * 0.8 + n * t, p - wide * w + n * t * 0.6, p - wide * w - n * t * 0.6, p - wide * w * 0.8 - n * t, p + wide * w * 0.8 - n * t, p + wide * w - n * t * 0.6]
    g.loft([sec(a, w0), sec(a.lerp(b, 0.5), (w0 + w1) * 0.42), sec(b, w1)], m)
    for p, w in ((a, w0), (b, w1)):
        tube(g, [p - wide * (w + 0.008), p + wide * (w + 0.008)], t * 1.5, m, n=10)


def scissors(g, top, bottom, back, m="strut"):
    """Torque links: two arms from the strut's ends meeting behind it."""
    knee = (top + bottom) / 2 + back
    side = (bottom - top).cross(back)
    link(g, top, knee, side, 0.036, 0.020, 0.010, m)
    link(g, knee, bottom, side, 0.020, 0.036, 0.010, m)
    side = side.normalized()
    tube(g, [knee - side * 0.034, knee + side * 0.034], 0.008, "steel", n=8)


def skin_door(name, s, x0, x1, y0, y1, hinge_x, open_angle, nx=10, ny=12, t=0.014):
    """A gear door cut from the skin itself (x0..x1 out from the centreline on
    side s, stations y0..y1), so that shut it lies flush in its opening; hinged
    along the line x = hinge_x. Modelled open: it turns by open_angle about the
    hinge, its free edge going down. x1 may be a function of y (the edge of an
    opening that widens)."""
    xe = x1 if callable(x1) else (lambda y: x1)
    ys = [lerp(y0, y1, k / ny) for k in range(ny + 1)]
    outer = [[V((s * x, y, fuse_z(y, x, upper=False) - 0.002)) for x in (lerp(x0, xe(y), (1 - math.cos(math.pi * k / nx)) / 2) for k in range(nx + 1))] for y in ys]

    def inward(p):
        mid = table_at(FUSE, p.y)[3]
        return p + (V((0, p.y, mid)) - p).normalized() * t

    inner = [[inward(p) for p in row] for row in outer]
    g = Geo()
    vo = [[g.bm.verts.new(p) for p in row] for row in outer]
    vi = [[g.bm.verts.new(p) for p in row] for row in inner]
    for j in range(ny):
        for i in range(nx):
            g.face([vo[j][i], vo[j][i + 1], vo[j + 1][i + 1], vo[j + 1][i]], "skin")
            g.face([vi[j][i], vi[j + 1][i], vi[j + 1][i + 1], vi[j][i + 1]], "door_in")
    rim = [(j, 0) for j in range(ny)] + [(ny, i) for i in range(nx)] + [(j, nx) for j in range(ny, 0, -1)] + [(0, i) for i in range(nx, 0, -1)]
    for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
        g.face([vo[ja][ia], vo[jb][ib], vi[jb][ib], vi[ja][ia]], "door_in")
    h0 = V((s * hinge_x, y0, fuse_z(y0, hinge_x, upper=False)))
    h1 = V((s * hinge_x, y1, fuse_z(y1, hinge_x, upper=False)))
    axis = (h1 - h0).normalized()
    xf = x0 + xe((y0 + y1) / 2) - hinge_x
    free = V((s * xf, (y0 + y1) / 2, fuse_z((y0 + y1) / 2, xf, upper=False)))
    rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
    if (rot @ free).z > free.z:
        axis = -axis
        rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
    for v in g.bm.verts:
        v.co = rot @ v.co
    if s < 0:
        bmesh.ops.reverse_faces(g.bm, faces=g.bm.faces)  # mirrored: wound the other way
    # A hinge bracket or two along the hinge line, inside.
    for f in (0.2, 0.8):
        hp = h0.lerp(h1, f)
        g.box(hp + V((0, 0, 0.03)), (0.02, 0.03, 0.03), "well")
    g.finish(name, smooth=30, pivot=h0, axis=axis, angle=-open_angle, recalc=False)


# ---------------------------------------------------------------- lifting surfaces
# Wing (kept in step with wing_sect in src/aircraft/f4/mod.rs): the tip's span
# station; the leading edge at the centreline and its sweep (m back per m
# out: 51.4 degrees, 45 at the quarter chord); the chords at the centreline
# and the tip; its height; the thickness ratio (times wing_tk). Outboard of
# W_FOLD the panel rises at W_DIH and its leading edge is W_DOG of the chord
# further forward (the dogtooth).
W_X1, W_LE0, W_SWEEP, W_C0, W_C1, W_Z0, W_T = 5.85, 4.30, 1.2526, 7.00, 1.40, -0.78, 0.05
W_FOLD, W_DIH, W_DOG = 4.05, math.radians(12.0), 0.10
FLAP = (1.40, 2.78)
AIL = (2.82, 4.05)
ILEF = (2.60, 4.05)  # the inner panel's leading-edge flap
OLEF = (4.05, 5.75)  # the outer panel's
TE_HINGE, ILEF_C, OLEF_C = 0.82, 0.10, 0.12
PYLON_X = 2.08  # the inboard pylons (butt line 81.5 in: three-view)
BRAKE = (1.45, 2.35, -1.38, -2.20)  # the speedbrake under each wing: span stations, front (its hinge) and back


def wing_sect(s, outer=None):
    def f(x):
        out = x > W_FOLD + 1e-6 if outer is None else outer
        c = lerp(W_C0, W_C1, x / W_X1)
        y = W_LE0 - W_SWEEP * x
        if out:
            return V((x * s, y + W_DOG * c, W_Z0 + (x - W_FOLD) * math.tan(W_DIH))), c * (1 + W_DOG), V((0, -1, 0)), V((-math.sin(W_DIH) * s, 0, math.cos(W_DIH)))
        return V((x * s, y, W_Z0)), c, V((0, -1, 0)), V((0, 0, 1))
    return f


def wing_tk(u, x):
    """The wing thins from 6.4% at the root to 3% at the tip."""
    return lerp(1.28, 0.62, abs(u) / W_X1)


def wing_z(x, y, top):
    """Height of the (right) inner wing's upper or lower surface at (x, y)."""
    le, c, _, _ = wing_sect(1, False)(x)
    xc = min(max((le.y - y) / c, 0.0), 1.0)
    h = c * max(naca_t(xc, W_T * wing_tk(x, xc)), 0.004)
    return le.z + (h if top else -h)


def wing_plate(g, s, x0, x1, y0, y1, drop, t, m, m_in, nx=6, ny=6):
    """A patch of the wing's lower skin `drop` below it, t thick (a door, shut);
    y0 and y1 may be functions of x. Returns its vertices."""
    f0, f1 = (y0 if callable(y0) else (lambda x: y0)), (y1 if callable(y1) else (lambda x: y1))
    pt = lambda i, j: (lerp(x0, x1, i / nx), lerp(f0(lerp(x0, x1, i / nx)), f1(lerp(x0, x1, i / nx)), j / ny))
    lo = [[g.bm.verts.new(V((s * pt(i, j)[0], pt(i, j)[1], wing_z(*pt(i, j), False) - (drop(*pt(i, j)) if callable(drop) else drop)))) for i in range(nx + 1)] for j in range(ny + 1)]
    hi = [[g.bm.verts.new(v.co + V((0, 0, t))) for v in row] for row in lo]
    for j in range(ny):
        for i in range(nx):
            g.face([lo[j][i], lo[j][i + 1], lo[j + 1][i + 1], lo[j + 1][i]], m)
            g.face([hi[j][i], hi[j + 1][i], hi[j + 1][i + 1], hi[j][i + 1]], m_in)
    rim = [(j, 0) for j in range(ny)] + [(ny, i) for i in range(nx)] + [(j, nx) for j in range(ny, 0, -1)] + [(0, i) for i in range(nx, 0, -1)]
    for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
        g.face([lo[ja][ia], lo[jb][ib], hi[jb][ib], hi[ja][ia]], m_in)
    return [v for row in lo + hi for v in row]


def bulge(x, y):
    """How far the wing's upper skin swells over the stowed main wheel."""
    sx, rx, ry, h = BULGE
    return h * max(0.0, 1.0 - ((abs(x) - sx) / rx) ** 2 - ((y - MAIN_AXLE.y) / ry) ** 2) ** 1.5


def door_bulge(x, y):
    """How far the shut main doors bulge below the wing, round the strut's foot and the wheel."""
    return 0.055 * max(0.0, 1.0 - ((abs(x) - 2.03) / 0.52) ** 2 - ((y - MAIN_AXLE.y) / 0.40) ** 2) ** 1.5


def main_well(s):
    """What the main gear's well is cut out of the wing with: the doors' openings, up to just under the upper skin."""
    rings = []
    xs = sorted({MAIN_DOOR[0], MAIN_DOOR[1], LEG_DOOR[1]} | {lerp(MAIN_DOOR[0], LEG_DOOR[1], k / 14) for k in range(15)})
    for x in xs:
        y0, y1 = (MAIN_DOOR[2], MAIN_DOOR[3]) if x <= MAIN_DOOR[1] + 1e-6 else (LEG_DOOR[2](x), LEG_DOOR[3](x))
        top = [V((s * x, lerp(y0, y1, k / 6), wing_z(x, lerp(y0, y1, k / 6), True) - 0.016 + bulge(x, lerp(y0, y1, k / 6)) * 0.8)) for k in range(7)]
        rings.append(top + [V((s * x, y1, -1.3)), V((s * x, y0, -1.3))])
    return cutter(f"main well {s:+d}", rings)


def cut_part(g, build, cut):
    """Build one closed solid with `build(geo)`, cut the well out of it and add it to g."""
    p = Geo()
    build(p)
    ob = p.finish("cut", smooth=30, coll=CUTS)
    carve(ob, [cut])
    me = ob.data
    vs = [g.bm.verts.new(v.co) for v in me.vertices]
    names = {MAT[n].name: n for n in MATS}
    for f in me.polygons:
        slot = me.materials[f.material_index] if f.material_index < len(me.materials) else None
        g.face([vs[i] for i in f.vertices], names.get(slot.name, "skin") if slot else "skin")
    bpy.data.objects.remove(ob, do_unlink=True)


def pylon(g, s, x):
    """The inboard stores pylon, a swept wedge standing forward of the wing, empty."""
    st = [(2.12, -0.985, -1.045, 0.004), (2.06, -0.955, -1.090, 0.022), (1.92, -0.905, -1.140, 0.036), (1.66, -0.830, -1.185, 0.046), (1.30, None, -1.215, 0.052), (0.60, None, -1.225, 0.053), (0.05, None, -1.215, 0.050), (-0.14, None, -1.130, 0.036), (-0.27, None, -1.000, 0.018), (-0.33, None, -0.930, 0.005)]
    rings = []
    for y, zt, zb, w in st:
        zt = wing_z(x, y, False) + 0.03 if zt is None else zt
        e = min(0.014, w * 0.6)
        rings.append([V((x * s - w, y, zt)), V((x * s + w, y, zt)), V((x * s + w, y, zb + e)), V((x * s + w - e, y, zb)), V((x * s - w + e, y, zb)), V((x * s - w, y, zb + e))])
    g.loft(rings, "skin")
    for y in (1.02, 0.30):  # sway braces and hook openings along its foot
        for k in (1, -1):
            g.box(V((x * s + k * 0.054, y, -1.196)), (0.018, 0.034, 0.014), "steel")
            tube(g, [V((x * s + k * 0.064, y, -1.20)), V((x * s + k * 0.068, y, -1.245))], 0.010, "steel", n=8)
    for y in (0.84, 0.48):
        g.box(V((x * s, y, -1.2235)), (0.015, 0.036, 0.003), "inlet")


def slat_track(g, s, sect, x, a, b):
    """The small fairing over a slat's track, under the wing's leading edge."""
    le, c, cdir, up = sect(x)
    at = lambda xc, d: le + cdir * (c * xc) - up * (max(c * naca_t(xc, W_T * wing_tk(x, xc)), 0.003) + d)
    tube(g, [at(lerp(a, b, f), d) for f, d in ((0.0, -0.012), (0.18, 0.012), (0.45, 0.022), (0.75, 0.012), (1.0, -0.010))], lambda t: 0.005 + 0.026 * math.sin(math.pi * min(t * 1.05, 1.0)) ** 0.7, "skin", n=10)


def wings():
    for s, side in ((1, "right"), (-1, "left")):
        wi, wo = wing_sect(s, False), wing_sect(s, True)
        g = Geo()
        surface(g, wi, 0.0, FLAP[0], 0.0, 1.0, W_T, nu=4, tk=wing_tk)
        cut = main_well(s)
        cut_part(g, lambda p: surface(p, wi, FLAP[0], ILEF[0], 0.0, TE_HINGE, W_T, nu=6, tk=wing_tk), cut)
        cut_part(g, lambda p: surface(p, wi, ILEF[0], W_FOLD, ILEF_C, TE_HINGE, W_T, nu=6, tk=wing_tk), cut)
        surface(g, wi, FLAP[1], AIL[0], TE_HINGE, 1.0, W_T, nu=2, tk=wing_tk)
        surface(g, wo, W_FOLD, OLEF[1], OLEF_C, 1.0, W_T, nu=7, tk=wing_tk)
        surface(g, wo, OLEF[1], W_X1, 0.0, 1.0, W_T, nu=3, tk=wing_tk)
        # The rounded tip.
        rings = []
        for f in (0.0, 0.5, 0.85, 1.0):
            le, c, cdir, up = wo(W_X1 + 0.022 * f)
            rings.append(foil_ring((le - V((0, 0.06 * f * f, 0)), c * (1 - 0.05 * f * f), cdir, up), 0.031 * math.sqrt(max(1 - f * f, 0.03)), 0.0, 1.0))
        g.loft(rings, "skin")
        # The swelling in the upper skin over the stowed main wheel.
        sx, rx, ry, h = BULGE
        n = 20
        def lump(i, j):
            a, r = 2 * math.pi * i / 32, 1.02 * math.sin(math.pi / 2 * j / n)
            x, y = sx + rx * r * math.cos(a), MAIN_AXLE.y + ry * r * math.sin(a)
            return V((s * x, y, wing_z(x, y, True) + bulge(x, y) + 0.0016 - 0.006 * smoothstep(0.96, 1.02, r)))
        g.strip([[lump(i, j) for i in range(33)] for j in range(n + 1)][1:], "skin", toward=V((s * sx, MAIN_AXLE.y, 9)))
        g.poly([lump(i, 1) for i in range(32)], "skin", toward=V((s * sx, MAIN_AXLE.y, 9)))
        # (and its inside, the well's roof there)
        g.strip([[lump(i * 2, j) - V((0, 0, 0.012)) for i in range(17)] for j in (3, 7, 11, 15, 19)], "well", toward=V((s * sx, MAIN_AXLE.y, -9)))
        g.poly([lump(i * 2, 3) - V((0, 0, 0.012)) for i in range(16)], "well", toward=V((s * sx, MAIN_AXLE.y, -9)))
        pylon(g, s, PYLON_X)
        for x in (2.85, 3.72):
            slat_track(g, s, wi, x, 0.075, 0.20)
        for x in (4.45, 5.30):
            slat_track(g, s, wo, x, 0.09, 0.32)
        for x in (1.75, 2.45, 3.05, 3.80):  # over the flap's and aileron's hinges
            slat_track(g, s, wi, x, 0.72, 0.87)
        g.finish(side + " wing")

        for name, sect, (x0, x1), (a, b) in (("inner le flap", wi, ILEF, (0.0, ILEF_C)), ("le flap", wo, OLEF, (0.0, OLEF_C)), ("flap", wi, FLAP, (TE_HINGE, 1.0)), ("aileron", wi, AIL, (TE_HINGE, 1.0))):
            g = Geo()
            # (a few millimetres short of what they lie against: the gaps round them)
            back = name.endswith("le flap")
            surface(g, sect, x0 + 0.006, x1 - 0.006, a if back else a + 0.0022, b - 0.0022 if back else b, W_T, nu=8, tk=wing_tk)
            if name == "aileron":
                for xw in (3.3, 3.9):
                    wick(g, hinge(wi, xw, 1.0))
            xc = b if name.endswith("le flap") else a
            right = wing_sect(1, name == "le flap")
            p0, p1 = hinge(right, x0, xc), hinge(right, x1, xc)
            g.finish(side + " " + name, pivot=M(p0, s), axis=pair_axis((p1 - p0).normalized(), s))

        # The speedbrake: a panel of the lower skin ahead of the flap, hinged along its front edge.
        g = Geo()
        x0, x1, y0, y1 = BRAKE
        wing_plate(g, s, x0, x1, y0, y1, 0.004, 0.022, "skin", "door_in", nx=4, ny=4)
        g.finish(side + " speedbrake", smooth=30, pivot=V((s * (x0 + x1) / 2, y0, wing_z((x0 + x1) / 2, y0, False))), axis=V((1, 0, 0)))

        g = Geo()
        le, c, _, _ = wo(W_X1)
        g.box(V(((W_X1 - 0.03) * s, le.y - 0.25, le.z)), (0.03, 0.06, 0.02), "nav_green" if s > 0 else "nav_red")
        g.finish(side + " nav light", smooth=10)


# The stabilator: all-moving, drooping 23 degrees. Root and tip stations (x out
# from the centreline, measured level), leading edge and chord at each, the
# root's height.
S_X0, S_X1, S_ANH = 0.12, 2.70, math.radians(23.0)
S_LE, S_C, S_Z0 = (-6.10, -8.72), (2.80, 0.68), 0.60
S_PIVOT_Y = -7.45


def stab_sect(s):
    def f(x):
        k = (x - S_X0) / (S_X1 - S_X0)
        le = V((x * s, lerp(S_LE[0], S_LE[1], k), S_Z0 - math.tan(S_ANH) * (x - S_X0)))
        return le, lerp(S_C[0], S_C[1], k), V((0, -1, 0)), V((math.sin(S_ANH) * s, 0, math.cos(S_ANH)))
    return f


# The fin: its root on the tail boom and its tip (leading edge station, chord, height).
F_LE, F_C, F_Z = (-3.95, -7.72), (5.10, 1.33), (0.88, 2.885)  # (the tip fairing takes it to 2.95)
RUDDER = (0.02, 0.72, 0.775)  # from, to (fractions of the fin's height), hinge line (of the chord)


def fin_sect(u):
    le = V((0, lerp(F_LE[0], F_LE[1], u), lerp(F_Z[0], F_Z[1], u)))
    return le, lerp(F_C[0], F_C[1], u), V((0, -1, 0)), V((1, 0, 0))


def tail():
    for s, side in ((1, "right"), (-1, "left")):
        ss = stab_sect(s)
        g = Geo()
        surface(g, ss, S_X0, S_X1, 0.0, 1.0, 0.04, nu=10)
        # The slot: a fixed, inverted slat held under and ahead of the leading edge.
        rings = []
        for k in range(9):
            x = lerp(0.98, 2.60, k / 8)
            le, c, cdir, up = ss(x)
            cc = 0.055 + 0.075 * c
            rings.append(foil_ring((le - cdir * (0.42 * cc) - up * (0.012 + 0.016 * c), cc, (cdir + up * 0.10).normalized(), up), 0.075, 0.0, 1.0, m=8))
        g.loft(rings, "skin")
        for x in (1.0, 1.55, 2.10, 2.58):
            le, c, cdir, up = ss(x)
            g.box(le - up * 0.012 + cdir * 0.015, (0.004, 0.030, 0.014), "skin", (V((s, 0, 0)), cdir, up))
        for xw in (1.4, 1.9):
            wick(g, hinge(ss, xw, 1.0))
        # The two halves are one slab on one shaft across the tail boom: they
        # turn about that level shaft, not each about its own drooping span.
        pv = V((S_X0, S_PIVOT_Y, S_Z0))
        g.finish(side + " stabilator", pivot=M(pv, s), axis=pair_axis(V((1, 0, 0)), s))

    g = Geo()
    u0, u1, xc = RUDDER
    # Thickened toward its root ahead of the rudder: a fillet into the tail boom.
    root = lambda u, x: 1.0 + 2.0 * smoothstep(0.14, -0.04, u) ** 2 * (1.0 - smoothstep(0.25, 0.68, x))
    surface(g, fin_sect, -0.05, u1, 0.0, xc, 0.04, nu=10, tk=root)
    surface(g, fin_sect, u1, 1.0, 0.0, 1.0, 0.04, nu=5)
    # The ram air probe on the fin's leading edge, the dielectric cap along its
    # tip, and at its back the warning receiver's twin pods.
    le, c, cdir, out = fin_sect(0.47)
    tube(g, [le + cdir * 0.06, le - cdir * 0.02, le - cdir * 0.30], lambda t: 0.020 - 0.009 * t, "steel", n=10)
    le, c, cdir, out = fin_sect(1.0)
    up = V((0, 0, 1))
    rows = []
    for k in range(15):
        f = k / 14
        w = 0.040 * math.sin(math.pi * min(1.0, 0.02 + f * 1.25) / 2) * (1.0 - 0.5 * smoothstep(0.8, 1.0, f)) + 0.002
        h = 0.052 * math.sin(math.pi / 2 * min(1.0, 0.05 + f * 3.0)) * (1.0 - 0.6 * smoothstep(0.93, 1.0, f))
        p = le + cdir * (c * lerp(0.02, 1.0, f))
        rows.append([p + V((w * math.cos(t), 0, (h if math.sin(t) > 0 else 0.05) * math.sin(t))) for t in (2 * math.pi * j / 16 for j in range(16))])
    g.loft(rows, "skin")
    for zz, r in ((2.80, 0.058),):
        for k in (1, -1):
            tube(g, [V((k * 0.030, y, zz)) for y in (-8.18, -8.24, -8.36, -8.60, -8.98, -9.06, -9.10)], lambda t, r=r: r * math.sqrt(max(0.02, 1 - (2 * max(t - 0.84, 0) / 0.33) ** 2 if t > 0.84 else min(1.0, (t + 0.03) * 3.2))), "skin", n=16)
    lathe(g, V((0, -8.02, 2.925)), up, [(0.075, 0.0), (0.075, 0.030), (0.066, 0.040), (0.0, 0.042)], "skin", n=20, caps=(False, False))
    tube(g, [V((0, -9.05, 2.88)), V((0, -9.22, 2.90))], 0.008, "steel", n=6)
    wick(g, V((0, -9.05, 2.70)), up=up)
    # Formation light strips, slanting as the fin does.
    def fin_x(y, z):
        le, c, _, _ = fin_sect((z - F_Z[0]) / (F_Z[1] - F_Z[0]))
        return c * naca_t((le.y - y) / c, 0.04)
    for k in (1, -1):
        skin_strip(g, k, -6.55, 1.88, -7.30, 2.27, 0.026, fin_x)
    g.finish("fin")

    g = Geo()
    surface(g, fin_sect, u0 + 0.004, u1 - 0.004, xc + 0.002, 1.0, 0.04, nu=6)
    for z in (1.2, 1.75):
        wick(g, V((0, hinge(fin_sect, (z - F_Z[0]) / (F_Z[1] - F_Z[0]), 1.0).y, z)), up=V((0, 0, 1)))
    p0, p1 = hinge(fin_sect, u0, xc), hinge(fin_sect, u1, xc)
    g.finish("rudder", pivot=p0, axis=(p1 - p0).normalized())

    g = Geo()
    lathe(g, V((0, -9.36, 0.72)), V((0, -1, 0.25)), [(0.034, 0.0), (0.032, 0.016), (0.020, 0.028), (0.0, 0.032)], "tail_white", n=16, caps=(True, False))
    g.finish("tail light", smooth=40)


# ---------------------------------------------------------------- landing gear (modelled down and locked)
# The nose leg swings aft into its well under the front cockpit. Each main
# leg hangs from the wing and swings inward, the wheel ending up level with
# its pivot, lying nearly flat in the wing's root (see `anim` in Rust).
NOSE_PIVOT = V((0, 6.42, -0.52))
NOSE_AXLE = V((0, 6.30, -1.82))
NOSE_R = 0.23
NOSE_STOWED_Z = -0.62  # height of the nose axle with the gear up
MAIN_PIVOT = V((2.87, -0.80, -0.74))
MAIN_AXLE = V((2.72, -0.80, -1.67))  # the wheel's centre, inboard of the strut
MAIN_R = 0.38
MAIN_HW = 0.095
_d = MAIN_AXLE - MAIN_PIVOT
MAIN_SWING = math.atan2(-_d.z, -_d.x)  # about the fore-and-aft axis: brings the wheel's centre level with the pivot
MAIN_STOWED = MAIN_PIVOT + Matrix.Rotation(MAIN_SWING, 3, V((0, 1, 0))) @ _d
# The doors, as patches of the wing's lower skin (span stations, front, back):
# over the wheel, hinged along its inboard edge; over the strut, carried by the leg.
# The leg's door is as wide as the wheel over half of it and narrows up the strut.
MAIN_DOOR = (MAIN_STOWED.x - 0.41, MAIN_STOWED.x + 0.015, -0.385, -1.215)
_dw = lambda x: lerp(0.415, 0.165, smoothstep(MAIN_STOWED.x + 0.26, MAIN_PIVOT.x - 0.12, x))
LEG_DOOR = (MAIN_STOWED.x + 0.015, MAIN_PIVOT.x + 0.10, lambda x: MAIN_AXLE.y + _dw(x), lambda x: MAIN_AXLE.y - _dw(x))
BULGE = (MAIN_STOWED.x + 0.04, 0.62, 0.78, 0.100)  # the swelling in the wing's upper skin over the wheel: span station, half width, half length, height


def gear():
    X = V((1, 0, 0))
    # Nose: swings aft into the well under the front cockpit.
    l = (NOSE_AXLE - NOSE_PIVOT).length
    dz = NOSE_STOWED_Z - NOSE_PIVOT.z
    ax, ang = stow(NOSE_PIVOT, NOSE_AXLE, NOSE_PIVOT + V((0, -math.sqrt(l * l - dz * dz), dz)))
    along = (NOSE_PIVOT - NOSE_AXLE).normalized()
    low = NOSE_AXLE + along * 0.36
    fwd = (V((0, 1, 0)) - along * along.y).normalized()
    B = (X, fwd, along)
    at = lambda d, f=0.0, x=0.0: NOSE_PIVOT - along * d + fwd * f + X * x
    L = (low - NOSE_PIVOT).length
    g = Geo()
    # The trunnion across the top, the strut's stepped forging, the steering collar.
    tube(g, [at(0, 0, -0.17), at(0, 0, 0.17)], 0.045, "strut", n=16)
    for x in (-0.12, 0.12):
        tube(g, [at(0.02, 0, x), at(0.26, 0, x * 0.35)], 0.026, "strut", n=10)
    lathe(g, NOSE_PIVOT, -along, [(0.0, 0.03), (0.060, 0.03), (0.060, 0.24), (0.071, 0.255), (0.071, 0.33), (0.062, 0.345), (0.062, 0.56), (0.080, 0.575), (0.088, 0.59), (0.088, 0.70), (0.080, 0.715), (0.072, 0.73), (0.072, L - 0.03), (0.064, L), (0.0, L)], "strut", n=22)
    for k in range(8):
        a = 2 * math.pi * k / 8
        d = X * math.cos(a) + fwd * math.sin(a)
        g.box(at(0.645) + d * 0.089, (0.005, 0.008, 0.008), "steel", (d, d.cross(along), along))
    g.box(at(0.645, -0.085), (0.045, 0.025, 0.042), "strut", B)  # the steering motor
    lathe(g, at(0.455), -along, [(0.062, 0.0), (0.066, 0.0), (0.066, 0.016), (0.062, 0.016)], "steel", n=20, caps=(False, False))
    # The little door carried ahead of the strut, with the landing and taxi lights through it.
    dn = (fwd + along * 0.10).normalized()
    g.plate([at(0.30, 0.125, -0.125), at(0.30, 0.125, 0.125), at(0.72, 0.150, 0.105), at(0.72, 0.150, -0.105)], dn, 0.006, "skin", "door_in")
    for d, r in ((0.40, 0.066), (0.58, 0.060)):
        p = at(d, 0.142)
        lathe(g, p, dn, [(r, -0.03), (r + 0.004, 0.0), (r + 0.004, 0.012), (r - 0.003, 0.014), (r - 0.004, 0.006), (r * 0.6, -0.010), (r * 0.2, -0.018), (0.0, -0.018)], "lens", n=22, caps=(False, False))
        ball(g, p + dn * -0.006, 0.016, "landing", n=8)
        g.box(at(d, 0.095), (0.012, 0.045, 0.012), "strut", B)
    # Hydraulic lines down the back of the strut, with their clips.
    for x, r, m in ((-0.030, 0.007, "steel"), (-0.010, 0.005, "rubber"), (0.012, 0.006, "steel"), (0.032, 0.008, "rubber")):
        tube(g, [at(0.05, -0.050, x), at(0.24, -0.074, x), at(0.33, -0.084, x), at(0.50, -0.070, x), at(0.60, -0.108, x)], r, m, n=6)
    for d in (0.20, 0.42, 0.50):
        g.box(at(d, -0.072), (0.042, 0.012, 0.006), "steel", B)
    g.finish("nose leg", pivot=NOSE_PIVOT, axis=ax, angle=ang)

    down = (NOSE_AXLE - NOSE_PIVOT).normalized()
    g = Geo()
    tube(g, [low + along * 0.10, NOSE_AXLE + along * 0.05], 0.044, "chrome", n=20)
    lathe(g, NOSE_AXLE + along * 0.115, -along, [(0.0, 0.0), (0.050, 0.0), (0.055, 0.012), (0.055, 0.07), (0.045, 0.15), (0.0, 0.155)], "strut", n=18)
    tube(g, [NOSE_AXLE + X * -0.185, NOSE_AXLE + X * -0.05, NOSE_AXLE + X * 0.05, NOSE_AXLE + X * 0.185], lambda t: 0.024 + 0.014 * math.sin(math.pi * t), "strut", n=14)
    scissors(g, low + fwd * 0.055, NOSE_AXLE + along * 0.06 + fwd * 0.045, fwd * 0.115)
    g.finish("nose fork", pivot=NOSE_AXLE, axis=down, parent="nose leg")

    g = Geo()
    for x in (-0.115, 0.115):
        wheel(g, NOSE_AXLE + V((x, 0, 0)), NOSE_R, 0.066, rim=0.50, holes=8, n=30)
    g.finish("nose wheel", pivot=NOSE_AXLE, axis=V((1, 0, 0)), parent="nose fork")

    # Mains.
    knee = V((MAIN_PIVOT.x, MAIN_PIVOT.y, MAIN_AXLE.z + 0.05))
    mid = MAIN_PIVOT.lerp(knee, 0.60)
    unstow = Matrix.Translation(MAIN_PIVOT) @ Matrix.Rotation(-MAIN_SWING, 4, V((0, 1, 0))) @ Matrix.Translation(-MAIN_PIVOT)
    sd = V((0, 0, -1))
    L = (mid - MAIN_PIVOT).length
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        p = lambda d, x=0.0, y=0.0: M(MAIN_PIVOT + V((x, y, -d)), s)
        # The trunnion it swings on, the strut's stepped cylinder and its oleo.
        tube(g, [p(0, 0, 0.17), p(0, 0, -0.17)], 0.046, "strut", n=16)
        lathe(g, p(0), sd, [(0.0, -0.05), (0.055, -0.045), (0.060, 0.0), (0.060, 0.18), (0.070, 0.20), (0.070, 0.30), (0.061, 0.32), (0.061, L - 0.10), (0.074, L - 0.085), (0.074, L - 0.01), (0.066, L), (0.0, L)], "strut", n=24)
        for d in (0.24, L - 0.06):
            lathe(g, p(d), sd, [(0.069, 0.0), (0.0765, 0.0), (0.0765, 0.014), (0.069, 0.014)], "steel", n=22, caps=(False, False))
        tube(g, [M(mid, s), M(knee, s)], 0.043, "chrome", n=18)
        # The axle's forging at the foot, the axle and the brake behind the wheel.
        lathe(g, M(knee + V((0, 0, 0.055)), s), sd, [(0.043, 0.0), (0.054, 0.006), (0.058, 0.03), (0.056, 0.11), (0.040, 0.15), (0.0, 0.155)], "strut", n=20, caps=(False, False))
        tube(g, [M(knee + V((0.03, 0, -0.05)), s), M(MAIN_AXLE + V((-0.02, 0, 0)), s)], 0.036, "steel", n=14)
        lathe(g, M(MAIN_AXLE + V((MAIN_HW + 0.030, 0, 0)), s), V((-s, 0, 0)), [(0.0, 0.0), (0.125, 0.0), (0.132, 0.006), (0.132, 0.026), (0.155, 0.030), (0.155, 0.085), (0.0, 0.085)], "steel", n=28, caps=(False, False))
        for k in range(7):
            a = 2 * math.pi * k / 7
            lathe(g, M(MAIN_AXLE + V((MAIN_HW + 0.030, math.cos(a) * 0.095, math.sin(a) * 0.095)), s), V((s, 0, 0)), [(0.022, 0.0), (0.022, 0.012), (0.016, 0.016), (0.0, 0.016)], "strut", n=10, caps=(False, False))
        scissors(g, M(mid + V((0, 0.07, 0.05)), s), M(knee + V((0, 0.055, 0.02)), s), M(V((0, 0.13, 0)), s))
        # Lines and hoses down it to the brake.
        for y, r, m in ((-0.075, 0.009, "steel"), (-0.095, 0.007, "rubber")):
            tube(g, [p(0.03, -0.02, y), p(0.20, -0.02, y - 0.012), p(L - 0.12, -0.02, y - 0.004), p(L + 0.06, -0.03, y - 0.05), M(knee + V((-0.03, y - 0.03, 0.05)), s), M(MAIN_AXLE + V((MAIN_HW + 0.03, y + 0.02, 0.07)), s)], r, m, n=7)
        for d in (0.12, L - 0.13):
            g.box(p(d, -0.02, -0.086), (0.016, 0.022, 0.007), "steel")
        # The strut's door: a patch of the wing's lower skin, laid out shut and
        # swung down with the leg, with its stiffeners and the links that hold it.
        x0, x1, y0, y1 = LEG_DOOR
        vs = wing_plate(g, 1, x0 + 0.004, x1, lambda x: y0(x) - 0.005, lambda x: y1(x) + 0.005, lambda x, y: 0.004 + door_bulge(x, y), 0.012, "skin", "door_in", nx=12, ny=8)
        for v in vs:
            v.co = M(unstow @ v.co, s)
        for xx in (lerp(x0, x1, 0.12), lerp(x0, x1, 0.40), lerp(x0, x1, 0.66)):
            w = y0(xx) - MAIN_AXLE.y - 0.05
            q = [M(unstow @ V((xx, MAIN_AXLE.y + k * w, wing_z(xx, MAIN_AXLE.y + k * w, False) + 0.018)), s) for k in (-1, -0.5, 0, 0.5, 1)]
            tube(g, q, 0.011, "door_in", n=6)
        for d, xx in ((0.22, lerp(x0, x1, 0.76)), (L - 0.05, lerp(x0, x1, 0.42))):
            for y in (0.05, -0.05):
                tube(g, [p(d, 0.055, y), M(unstow @ V((xx, MAIN_AXLE.y + y * 1.6, wing_z(xx, MAIN_AXLE.y, False) + 0.012)), s)], 0.009, "strut", n=7)
        g.finish(side + " main leg", pivot=M(MAIN_PIVOT, s), axis=pair_axis(V((0, 1, 0)), s), angle=MAIN_SWING)

        g = Geo()
        wheel(g, M(MAIN_AXLE, s), MAIN_R, MAIN_HW, rim=0.47, holes=10)
        g.finish(side + " main wheel", pivot=M(MAIN_AXLE, s), axis=V((1, 0, 0)), parent=side + " main leg")
    print(f"main gear: swing {math.degrees(MAIN_SWING):.0f} deg, wheel stowed at {tuple(round(c, 3) for c in MAIN_STOWED)}")


def doors():
    hw, ny0, ny1, _ = NOSE_WELL
    gap = 0.005
    for s, side in ((1, "right"), (-1, "left")):
        # Nose: a pair meeting on the centreline, hinged at the well's sides.
        skin_door(side + " nose door", s, gap, hw - gap, ny1 - gap, ny0 + gap, hw, math.radians(86))
        # Main: over the wheel, hinged along its inboard edge; modelled open.
        x0, x1, y0, y1 = MAIN_DOOR
        g = Geo()
        vs = wing_plate(g, s, x0 + gap, x1 - gap, y0 - gap, y1 + gap, lambda x, y: 0.004 + door_bulge(x, y), 0.012, "skin", "door_in", nx=8, ny=8)
        h0 = V((s * x0, y0, wing_z(x0, y0, False) - 0.006))
        axis = pair_axis(V((0, 1, 0)), s)
        open_angle = math.radians(84)
        rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
        for v in vs:
            v.co = rot @ v.co
        g.finish(side + " main door", smooth=30, pivot=h0, axis=axis, angle=-open_angle)


def check_gear():
    """Sweep the gear from up to down (as Rust `anim` moves it: the legs over
    0.15..0.85) and report any nose gear vertex inside the fuselage's skin but
    outside its well, and, stowed, any vertex not tucked in: the nose gear
    behind its doors, the main gear inside the wing. Run on every export: a
    hand edit that makes the gear poke through the skin shows up here."""
    obs = {o.name: o for o in COLL.all_objects}

    def local(n, g):
        o = obs[n]
        a = o.get("angle", 0.0)
        if abs(a) < 1e-6 or not n.endswith(" leg"):
            return Matrix.Identity(4)
        a *= 1 - smoothstep(0.15, 0.85, g)
        p = V(o["pivot"])
        return Matrix.Translation(p) @ Matrix.Rotation(a, 4, V(o["axis"])) @ Matrix.Translation(-p)

    def world(n, g):
        par = obs[n].get("parent")
        return (world(par, g) if par else Matrix.Identity(4)) @ local(n, g)

    def depth(p):
        """How far inside the fuselage's skin p is (negative: outside)."""
        if not FUSE[-1][0] < p.y < FUSE[0][0]:
            return -1.0
        return min(p.z - fuse_z(p.y, p.x, False), fuse_z(p.y, p.x, True) - p.z, fuse_hw(p.y, p.z) - abs(p.x))

    def in_well(p):
        hw, y0, y1, zt = NOSE_WELL
        return abs(p.x) < hw and y0 < p.y < y1 and p.z < zt

    def out_of_wing(p):
        """How far outside the wing's skin (and the bulge over the wheel) p is."""
        x = abs(p.x)
        out = bulge(x, p.y)
        return max(wing_z(x, p.y, False) - 0.02 - door_bulge(x, p.y) - p.z, p.z - wing_z(x, p.y, True) - out, 0.0)

    gear = [n for n in obs if "door" not in n and any(k in n for k in ("leg", "wheel", "fork"))]
    bad = 0
    for k in range(21):
        g = k / 20
        for n in gear:
            m = world(n, g) @ obs[n].matrix_world
            worst, at = 0.0, None
            for v in obs[n].data.vertices:
                p = m @ v.co
                d = depth(p)
                e = 0.0
                if "main" in n:
                    if g == 0.0:
                        e = out_of_wing(p)  # stowed: inside the wing
                else:
                    if d > 0.0 and not in_well(p):
                        e = 1.0  # inside the fuselage, out of its well
                    if g == 0.0 and d < 0.018:
                        e = max(e, 0.018 - d)  # stowed: inside the skin, clear of the shut doors
                if e > worst:
                    worst, at = e, v.co
            if worst > 0.005:
                bad += 1
                what = "out of its well" if worst >= 1.0 else f"{worst * 100:.0f} cm outside the skin"
                print(f"  gear check: {n} at gear {g:.2f}: {what} (vertex at {tuple(round(c, 2) for c in at)} as modelled)")
    print("gear check:", "clear of the skin all the way up and down" if not bad else f"{bad} clashes")


# ---------------------------------------------------------------- export
# Every piece the game looks for (PIECES in src/aircraft/f4/mod.rs); other objects are ignored.
EXPECTED = ["radome", "nose section", "fuselage", "tail cone", "spine", "canopy", "canopy frame", "fin", "rudder", "tail light", "nose leg", "nose fork", "nose wheel", "afterburner"] + [
    f"{s} {n}" for s in ("left", "right") for n in ("intake", "nozzle", "wing", "inner le flap", "le flap", "flap", "aileron", "speedbrake", "nav light", "stabilator", "main leg", "main wheel", "nose door", "main door")]


def game_mat(m):
    """Which game material a Blender material is: its "game" property, its f4_ name, or else the skin."""
    if m is None:
        return "skin"
    name = m.get("game") or (m.name[3:].split(".")[0] if m.name.startswith("f4_") else None)
    return name if name in MATS else "skin"


def export(path):
    out = bytearray(b"FFAC")
    obs = [o for o in COLL.all_objects if o.type == "MESH"]
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"f4 export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
    deps = bpy.context.evaluated_depsgraph_get()
    out += struct.pack("<II", 1, len(obs))
    total = 0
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
                    c = col
                    if mat == "skin":
                        t = smoothstep(-0.15, 0.45, n.z)
                        c = tuple(lerp(SKIN_LIGHT[j], SKIN_DARK[j], t) for j in range(3))
                        if 2.4 < p.y < 6.5 and p.z > 0.3 and abs(p.x) < table_at(CANOPY, p.y)[1] - 0.021:
                            c = COCKPIT_TUB  # under the canopy
                    idx[key] = len(verts)
                    verts.append((*game(p), *game(n), *c, float(gid), float(pat), 0.3, float(extra)))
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


# ---------------------------------------------------------------- pictures
def camera():
    sc = bpy.context.scene
    cam_data = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", cam_data)
    sc.collection.objects.link(cam)
    sc.camera = cam
    return cam, cam_data


def render_previews(outdir):
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "MATERIAL"
    sc.display.shading.show_cavity = True
    sc.render.resolution_x, sc.render.resolution_y = 1280, 800
    sc.render.film_transparent = False
    cam, cam_data = camera()
    target = V((0, 0, 0.3))
    views = (("three_quarter", V((15, 17, 8)), 50, target), ("side", V((30, 0.01, 0.6)), 50, target), ("top", V((0.01, 0.3, 50)), 50, target), ("front", V((0.01, 30, 1.0)), 50, target), ("rear_low", V((-11, -16, -2.5)), 50, target),
             ("rear", V((4.0, -17, 2.6)), 60, V((0, -6, 0.2))), ("nozzles", V((2.6, -9.0, -1.7)), 60, V((0, -5.6, 0.0))), ("cockpit", V((3.2, 8.4, 2.9)), 75, V((0, 4.6, 0.9))), ("under", V((8, 10, -5.5)), 50, V((0, 0.5, -0.3))))
    for name, eye, lens, look in views:
        cam.location = eye
        cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
        cam_data.lens = lens
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)


# The paint is projected straight down, straight up and from each side: these
# are the rectangles (m) those pictures cover, the same as the Hornet's
# (assets/blender/fa18.py), so plane.wgsl projects both the same way.
GUIDE_SPAN = 13.2   # across the top and bottom views; up the side views
GUIDE_LEN = 19.8    # fore and aft in all of them
GUIDE_Y = 0.4       # station at the middle of the pictures
GUIDE_Z = 1.0       # height at the middle of the side views
GUIDE_PX = 1536     # pixels fore and aft


def render_guides(outdir):
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.render.film_transparent = False
    sc.view_settings.view_transform = "Standard"
    world = sc.world or bpy.data.worlds.new("guide")
    sc.world = world
    sh = sc.display.shading
    # Gear up: only what the paint goes on.
    hidden = [o for o in COLL.all_objects if any(k in o.name for k in ("leg", "wheel", "fork", "door", "afterburner"))]
    for o in hidden:
        o.hide_render = True
    cam, cam_data = camera()
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = GUIDE_LEN
    short = round(GUIDE_PX * GUIDE_SPAN / GUIDE_LEN)
    # (The left side is seen nose to the left, the right side nose to the right.)
    views = (("top", V((0, GUIDE_Y, 40)), V((0, 0, -1)), V((0, 1, 0)), (short, GUIDE_PX)),
             ("bottom", V((0, GUIDE_Y, -40)), V((0, 0, 1)), V((0, 1, 0)), (short, GUIDE_PX)),
             ("side", V((-40, GUIDE_Y, GUIDE_Z)), V((1, 0, 0)), V((0, 0, 1)), (GUIDE_PX, short)),
             ("right", V((40, GUIDE_Y, GUIDE_Z)), V((-1, 0, 0)), V((0, 0, 1)), (GUIDE_PX, short)))
    for name, eye, look, up, (w, h) in views:
        cam.location = eye
        right = look.cross(up)
        cam.rotation_euler = Matrix((right, up, -look)).transposed().to_euler()
        sc.render.resolution_x, sc.render.resolution_y = w, h
        for kind in ("guide", "mask"):
            if kind == "guide":
                sh.light, sh.color_type, sh.single_color = "STUDIO", "SINGLE", (0.62, 0.64, 0.66)
                sh.show_cavity, sh.cavity_type, sh.show_object_outline = True, "BOTH", True
                world.color = (1, 1, 1)
            else:
                sh.light, sh.color_type, sh.single_color = "FLAT", "SINGLE", (1, 1, 1)
                sh.show_cavity, sh.show_object_outline = False, False
                world.color = (0, 0, 0)
            sc.render.filepath = os.path.join(outdir, f"{name}_{kind}.png")
            bpy.ops.render.render(write_still=True)
    geometry_pass(outdir, views)
    for o in hidden:
        o.hide_render = o.name == "afterburner"


def geometry_pass(outdir, views):
    """What each pixel of a guide is a picture of, for assets/blender/f4_paint.py
    (which paints by where on the aircraft a pixel is, not by hand):
    <view>_geo.npz with, for each pixel, the point of the model seen there
    (`depth`: its height seen from above or below, its x seen from a side, NaN
    off the model; the picture's own grid gives the rest), the surface's normal (`nrm`),
    and which piece and material it is (`piece`, `mat`: indices into `pieces`
    and `mats`). Rays are cast through the pixel centres of the renders above."""
    import numpy as np
    from mathutils.bvhtree import BVHTree
    deps = bpy.context.evaluated_depsgraph_get()
    obs = sorted((o for o in COLL.all_objects if o.type == "MESH" and not o.hide_render), key=lambda o: o.name)
    mats = sorted(MATS)
    verts, polys, owner = [], [], []
    for k, ob in enumerate(obs):
        me = ob.evaluated_get(deps).to_mesh()
        base = len(verts)
        verts += [ob.matrix_world @ v.co for v in me.vertices]
        for p in me.polygons:
            polys.append([base + i for i in p.vertices])
            owner.append((k, mats.index(game_mat(me.materials[p.material_index] if p.material_index < len(me.materials) else None))))
        ob.evaluated_get(deps).to_mesh_clear()
    tree = BVHTree.FromPolygons(verts, polys)
    for name, eye, look, up, (w, h) in views:
        right = look.cross(up)
        step = GUIDE_LEN / GUIDE_PX
        pos = np.full((h, w, 3), np.nan, np.float16)  # (to 5 mm: a pixel is 13)
        nrm = np.zeros((h, w, 3), np.int8)
        piece = np.full((h, w), 255, np.uint8)
        mat = np.full((h, w), 255, np.uint8)
        for j in range(h):
            row = eye + up * ((h / 2 - j - 0.5) * step)
            for i in range(w):
                hit, n, f, _ = tree.ray_cast(row + right * ((i + 0.5 - w / 2) * step), look)
                if hit is not None:
                    if n.dot(look) > 0:
                        n = -n
                    pos[j, i] = hit
                    nrm[j, i] = (round(n.x * 127), round(n.y * 127), round(n.z * 127))
                    piece[j, i], mat[j, i] = owner[f]
        np.savez_compressed(os.path.join(outdir, name + "_geo.npz"), depth=pos[..., 2 if abs(look.z) > 0.5 else 0], nrm=nrm, piece=piece, mat=mat, pieces=np.array([o.name for o in obs]), mats=np.array(mats))
        print(f"  {name}: geometry pass, {int((piece < 255).sum())} pixels on the model")


def main():
    global COLL, CUTS
    if EXPORT_ONLY:
        # Export the .blend that is open, edits and all, without rebuilding anything.
        COLL = bpy.data.collections.get("F-4E")
        if COLL is None:
            raise SystemExit("f4 export: no 'F-4E' collection in this file (open assets/blender/f4.blend)")
        export(os.path.join(ASSETS, "f4.bin.gz"))
        check_gear()
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("F-4E")
        bpy.context.scene.collection.children.link(COLL)
        CUTS = bpy.data.collections.new("F-4E well cutters")
        bpy.context.scene.collection.children.link(CUTS)
        make_materials()
        fuselage()
        intakes()
        nozzles()
        canopy()
        wings()
        tail()
        gear()
        doors()
        plume()
        os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0  # no f4.blend1 beside it
        export(os.path.join(ASSETS, "f4.bin.gz"))
        check_gear()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "f4.blend"))
    if RENDER:
        render_previews(RENDER)
    if GUIDES:
        render_guides(GUIDES)


main()
