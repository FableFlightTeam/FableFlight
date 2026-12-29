# The SR-71A Blackbird for FableFlight, built procedurally in Blender.
#
#   blender -b --factory-startup --python assets/blender/sr71.py -- <repo>/assets [--render <dir>] [--guides <dir>]
#
# Builds the airframe from lofted sections and thin lifting surfaces, one
# object per piece that moves or breaks off on its own, saves it as
# assets/blender/sr71.blend and exports assets/sr71.bin.gz, which
# src/aircraft/sr71 loads. That rebuild starts from scratch, so it throws
# away anything edited by hand in the .blend.
#
# To keep hand edits, export the .blend as it stands instead (save it first):
#
#   blender -b assets/blender/sr71.blend --python assets/blender/sr71.py -- <repo>/assets --export-only
#
# Edit freely: reshape meshes, add modifiers (they are applied on export),
# move or turn pieces (each carries its hinge along), assign the sr71_
# materials. Keep the piece names and the "SR-71A" collection: the game finds
# pieces by name (see EXPECTED below); objects with other names are ignored.
# How each piece moves is set in Rust by its name; each object records where
# its hinge is in its own frame (custom properties "pivot", "axis", "angle").
#
# The toolkit (Geo and what follows it) is the Hornet's (fa18.py). What is the
# Blackbird's own: a round body flowing out into a broad, sharp-edged chine
# each side that runs from the nose into the delta wing's leading edge, the
# two nacelles half way out the wing with their inlet spikes (which slide),
# their own chines, blow-in doors and ejector nozzles, one opaque teardrop of
# a canopy with small windows, the all-moving fins on top of the nacelles
# leaning in, elevons inboard and outboard of them, and main legs with three
# wheels abreast that swing inboard into the fuselage.
#
# What the flight model stands on was left where it was: the wing's outline,
# the fins', the gear, the belly's and the tail's heights. (The real inner
# elevons reach some 1.5 m further aft, its fins about 1.2 m, its nose lies a
# little lower and its front cockpit about 1 m further forward: from the same
# drawings, see FUSE.)
#
# The gear wells are cut into the fuselage and the wings with boolean
# modifiers (cutters in the "SR-71A well cutters" collection, not exported);
# the fuselage's gear doors are patches of the skin itself, and the door
# under each wing rides on its leg. Every export ends with a gear check: a
# sweep of the legs from up to down that names any part passing through the
# skin.
#
# --render writes preview pictures. --guides writes the four orthographic
# views (top, bottom, left side, right side) the paint is projected from, each
# with its silhouette mask and what each of its pixels is a picture of.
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
# Pattern 17 is the painted skin (plane.wgsl P_HORNET): the paint projected
# from the aircraft's pictures; the vertex colour shows only where no picture
# faces the surface.
# Material 11 (exhaust) extra: 0 the nozzle petals outside, 1 inside the
# nozzle, 2 the flame holder; material 17 (the exhaust plume, drawn in the
# transparent pass) extra: 0 heat haze, 1 the flame, 2 its core, 3 discs across it.
MATS = {
    "skin": (15, 17, (0.032, 0.032, 0.035), 0),  # the black of its heat-shedding paint, a shade lighter underneath on export
    "radome": (15, 17, (0.028, 0.028, 0.030), 0),
    "skin_in": (15, 0, (0.032, 0.032, 0.034), 0),  # the fins' inner faces: plain paint (seen from the side they would show the other fin's serial)
    "inlet": (10, 0, (0.02, 0.02, 0.022), 0),
    "exhaust": (11, 0, (0.30, 0.28, 0.26), 0),
    "nozzle_in": (11, 0, (0.06, 0.055, 0.05), 1),
    "burner": (11, 0, (0.10, 0.09, 0.08), 2),
    "glass": (7, 0, (0.10, 0.10, 0.10), 0),
    "frame": (15, 0, (0.018, 0.018, 0.019), 0),
    "lining": (15, 18, (0.20, 0.21, 0.225), 0),  # inside the canopies: grey, as the cockpits
    "cockpit": (10, 0, (0.03, 0.03, 0.034), 0),
    "strut": (0, 0, (0.42, 0.43, 0.43), 0),  # its gear legs: silver-grey enamel
    "door_in": (0, 0, (0.30, 0.31, 0.31), 0),
    "well": (0, 0, (0.26, 0.27, 0.27), 0),  # inside the gear wells
    "hotring": (3, 0, (0.34, 0.31, 0.28), 2),  # heat-stained steel: the ejector's throat, the seams of its flaps
    "chrome": (3, 0, (0.85, 0.86, 0.88), 1),
    "steel": (3, 0, (0.32, 0.32, 0.33), 0),
    "rubber": (4, 0, (0.36, 0.37, 0.375), 0),  # the tyres' sides: silvered with aluminium powder against the heat
    "tread": (4, 0, (0.030, 0.030, 0.031), 0),  # where they run it wears off black
    "seal": (4, 0, (0.016, 0.016, 0.017), 0),
    "hub": (0, 0, (0.23, 0.235, 0.24), 0),
    "brake": (3, 0, (0.20, 0.19, 0.18), 2),
    "nav_red": (8, 0, (1.0, 0.06, 0.05), 0),
    "nav_green": (8, 0, (0.05, 1.0, 0.25), 1),
    "tail_white": (8, 0, (1.0, 1.0, 1.0), 2),
    "landing": (8, 0, (1.0, 1.0, 0.95), 5),
    "strobe": (8, 0, (1.0, 0.10, 0.06), 4),
    "haze": (17, 0, (1.0, 1.0, 1.0), 0),
    "flame": (17, 0, (1.0, 0.6, 0.3), 1),
    "core": (17, 0, (0.7, 0.8, 1.0), 2),
    "disc": (17, 0, (1.0, 0.8, 0.6), 3),
    "chute_white": (6, 0, (0.78, 0.78, 0.74), 0),  # the drag chute's ribbons, its lines
    "chute_orange": (6, 0, (0.80, 0.22, 0.03), 0),
}
SKIN_LIGHT = (0.034, 0.034, 0.036)  # underneath
SKIN_DARK = (0.030, 0.030, 0.033)  # on top
COCKPIT_TUB = (0.03, 0.03, 0.034)

MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("sr71_" + name) or bpy.data.materials.new("sr71_" + name)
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

def circle(c, r, y, n=28):
    """A ring of radius r about the fore-aft line through c, at station y."""
    return [V((c.x + r * math.cos(t), y, c.z + r * math.sin(t))) for t in (2 * math.pi * k / n for k in range(n))]


def tube_skin(g, rings, m, c, out=True):
    """An open tube lofted through rings about the fore-aft line through c, its
    faces made to face away from that line (or, the inside of a duct, in toward
    it): the outside of an open tube cannot be worked out from the mesh."""
    vr = [[g.bm.verts.new(p) for p in r] for r in rings]
    n = len(rings[0])
    for a, b in zip(vr, vr[1:]):
        for i in range(n):
            j = (i + 1) % n
            f = g.face([a[i], a[j], b[j], b[i]], m)
            if f is not None:
                fc = f.calc_center_median()
                r = V((fc.x - c.x, 0, fc.z - c.z))
                g.facing.append((f, fc + r.normalized() * (10.0 if out else -10.0)))


# ---------------------------------------------------------------- fuselage
# station y, half width (out to the chine's edge), top, height of the chine,
# bottom, half width of the round body the chines stand out from, above and
# below. Kept in step with FUSE in src/aircraft/sr71/mod.rs. From station 1.2
# aft the chine has become the wing's leading edge and the table is the body
# inside the wing root; round the main wheels (station -4.2) the body is a
# little fuller than the real one, to take them.
# (Measured off NASA Dryden's three-view of March 1998, EG-0075-04, and the
# one of the SR-71A drawn from it, https://commons.wikimedia.org/wiki/File:EG-0075-04.gif and
# File:Lockheed_SR-71A_3view.png, at 25.8 and 46.9 pixels a metre: the chines
# reach their full width, 3.7 m, eight metres behind the nose and lie below the
# body's middle; good to about 5 cm. The drawings' nose lies 5 to 10 cm lower
# still: this one stays by the model's contact points.)
FUSE = [
    (16.70, 0.00, -0.26, -0.26, -0.26, 0.00, 0.00),
    (16.40, 0.17, -0.14, -0.26, -0.33, 0.12, 0.12),
    (15.80, 0.45, 0.01, -0.26, -0.41, 0.29, 0.28),
    (15.00, 0.78, 0.17, -0.26, -0.49, 0.50, 0.40),
    (14.00, 1.10, 0.33, -0.25, -0.58, 0.72, 0.52),
    (13.00, 1.35, 0.47, -0.25, -0.65, 0.90, 0.60),
    (12.00, 1.53, 0.60, -0.24, -0.71, 1.04, 0.66),
    (11.00, 1.66, 0.70, -0.23, -0.75, 1.10, 0.70),
    (10.00, 1.75, 0.77, -0.22, -0.78, 1.07, 0.74),
    (9.00, 1.81, 0.82, -0.21, -0.80, 1.00, 0.77),
    (8.00, 1.845, 0.86, -0.20, -0.81, 0.94, 0.79),
    (6.50, 1.855, 0.88, -0.18, -0.81, 0.88, 0.81),
    (5.00, 1.855, 0.88, -0.15, -0.81, 0.85, 0.81),
    (3.20, 1.855, 0.88, -0.12, -0.81, 0.84, 0.81),
    (1.20, 1.83, 0.87, -0.10, -0.81, 0.84, 0.81),
    (-2.00, 1.76, 0.86, -0.10, -0.83, 0.86, 0.86),
    (-4.20, 1.72, 0.85, -0.10, -0.86, 0.88, 0.90),
    (-6.40, 1.70, 0.81, -0.10, -0.83, 0.85, 0.86),
    (-9.00, 1.50, 0.72, -0.10, -0.70, 0.75, 0.76),
    (-11.00, 1.05, 0.54, -0.10, -0.48, 0.60, 0.58),
    (-13.00, 0.46, 0.28, -0.10, -0.28, 0.36, 0.32),
    (-14.74, 0.045, -0.07, -0.10, -0.13, 0.035, 0.03),
]
# The section's form by station: the body above the chines is
# (1 - (x / its half width) ^ b) ^ a: a bell round the cockpits, flowing out
# into the chines, a round tube further back; c, how high the hollow between
# it and the chine is filled; d, how much of the underside is one shallow
# curve from edge to edge (1) and how much the round body (0). (By eye, from
# the front view of the drawings and the photographs in sr71_paint.py.)
SHAPE = [
    (16.70, 1.00, 2.0, 0.05, 1.00), (14.00, 1.00, 2.0, 0.11, 1.00), (12.50, 1.10, 2.0, 0.16, 1.00), (11.00, 1.10, 2.0, 0.20, 1.00),
    (9.50, 0.90, 2.0, 0.25, 1.00), (8.00, 0.70, 2.1, 0.29, 1.00), (6.00, 0.55, 2.3, 0.32, 0.90), (4.00, 0.50, 2.4, 0.34, 0.60),
    (1.20, 0.50, 2.4, 0.34, 0.15), (-1.50, 0.50, 2.4, 0.33, 0.00), (-6.40, 0.50, 2.3, 0.31, 0.00), (-9.00, 0.50, 2.1, 0.24, 0.00),
    (-11.00, 0.50, 2.0, 0.14, 0.00), (-14.74, 0.50, 2.0, 0.02, 0.00),
]
# A ring: NU segments from the chine's edge over the top to the centreline, NL
# likewise underneath, spread along the section by its length and how much it turns.
NU, NL = 24, 18
# Round the cockpit opening the ring is laid out so that vertex TUB_K (and its
# mirror image) lies exactly on the opening's edge.
TUB_K = 15
CHINE_T = 0.11  # how thick the chine is where it leaves the round body underneath
ENGINE_X = 4.12  # the engines' centrelines
ENGINE_Z = -0.10


def tub_cut(y):
    """Half width of the cockpit opening at station y."""
    return table_at(CANOPY, y)[1] - 0.03


def section_h(row, ax, upper=True):
    """How far above (or below) the chine's height a section's skin is, ax out
    from the centreline: the body, and the chine running out from it to a sharp
    edge, faired together (SHAPE)."""
    y, hw, top, mid, bot, rb, rbl = row
    if hw < 1e-6:
        return 0.0
    ax = min(abs(ax), hw)
    _, a, b, c, d = table_at(SHAPE, y)
    if upper:
        e = top - mid
        body = e * max(0.0, 1.0 - (ax / rb) ** b) ** a if rb > 1e-6 and ax < rb else 0.0
        fill = min(c, 0.8 * e) * (1.0 - ax / hw) ** 1.15 * smoothstep(0.0, 0.6 * max(rb, 1e-6), ax)
        return math.hypot(body, fill)
    e = mid - bot
    body = e * math.sqrt(max(0.0, 1.0 - (ax / rbl) ** 2)) if rbl > 1e-6 and ax < rbl else 0.0
    chine = min(CHINE_T, e) * (1.0 - ax / hw) ** 0.75
    t = (ax / hw) ** 2
    return lerp((body ** 3 + chine ** 3) ** (1 / 3), e * (1.0 - t) * (1.0 - 0.25 * t), d)


def section_z(row, x, upper=True):
    return row[3] + section_h(row, x, upper) * (1.0 if upper else -1.0)


def spread(row, upper, x0, x1, n, m=160):
    """n + 1 points across the section from x0 in to x1, evenly by its length and by how much it turns."""
    xs = [x0 + (x1 - x0) * (1 - math.cos(math.pi * k / m)) / 2 for k in range(m + 1)]
    p = [(x, section_h(row, x, upper)) for x in xs]
    at, last = [0.0], None
    for a, b in zip(p, p[1:]):
        ang = math.atan2(b[1] - a[1], a[0] - b[0])
        at.append(at[-1] + math.hypot(b[0] - a[0], b[1] - a[1]) + (0.16 * abs(ang - last) if last is not None else 0.0))
        last = ang
    out, k = [], 0
    for i in range(n + 1):
        w = at[-1] * i / n
        while k < m - 1 and at[k + 1] < w:
            k += 1
        out.append(lerp(xs[k], xs[k + 1], min(1.0, (w - at[k]) / max(at[k + 1] - at[k], 1e-12))))
    out[0], out[-1] = x0, x1
    return out


def fuse_ring(row):
    y, hw = row[0], max(row[1], 0.0)
    if hw < 1e-6:
        return [V((0, y, row[3]))] * (2 * (NU + NL))
    near = smoothstep(13.6, 12.4, y) * smoothstep(6.6, 8.2, y)
    cut = min(lerp(0.5 * row[5], tub_cut(y), near), hw * 0.95)
    xs = spread(row, True, hw, cut, TUB_K) + spread(row, True, cut, 0.0, NU - TUB_K)[1:]
    pts = [V((x, y, section_z(row, x))) for x in xs]
    pts += [V((-x, y, section_z(row, x))) for x in reversed(xs[:-1])]
    xl = spread(row, False, hw, 0.0, NL)[1:]
    pts += [V((-x, y, section_z(row, x, False))) for x in xl]
    pts += [V((x, y, section_z(row, x, False))) for x in reversed(xl[:-1])]
    return pts


def fuse_top(y):
    return table_at(FUSE, y)[2]


def fuse_z(y, x, upper=True):
    """Height of the fuselage skin at station y, x out from the centreline."""
    return section_z(table_at(FUSE, y), x, upper)


def fuse_hw(y, z):
    """Half width of the fuselage at station y, height z."""
    row = table_at(FUSE, y)
    upper = z >= row[3]
    want = abs(z - row[3])
    if want >= section_h(row, 0.0, upper):
        return 0.0
    lo, hi = 0.0, row[1]
    for _ in range(30):
        m = (lo + hi) / 2
        if section_h(row, m, upper) >= want:
            lo = m
        else:
            hi = m
    return lo


# The cockpits (the pilot's, and the reconnaissance systems officer's behind
# it) share one opening in the skin: rows of the nose section it runs between,
# its floor.
TUB_Y = (12.0, 9.0)
TUB_FLOOR = 0.02
TUB_RIM = []  # per row of the opening: the ring's points from its right edge over the top to its left edge
WELLS = {}


def fuselage():
    idx = {round(r[0], 2): i for i, r in enumerate(FUSE)}
    WELLS["nose"] = nose_well()
    for s in (1, -1):
        WELLS[s] = main_well(s)
    for name, y0, y1 in (("radome", 16.70, 14.00), ("nose section", 14.00, 6.50), ("fuselage", 6.50, -11.00), ("tail cone", -11.00, -14.74)):
        g = Geo()
        rows = spline_rows(FUSE, idx[y0], idx[y1], 4)
        if name == "nose section":
            rings = [fuse_ring(r) for r in rows]
            inside = [TUB_Y[1] < r[0] < TUB_Y[0] for r in rows]
            TUB_RIM.extend(rings[i][TUB_K:2 * NU - TUB_K + 1] for i in range(len(rows)) if inside[i])
            g.loft(rings, "skin", skip=lambda row, i: inside[row] and inside[row + 1] and TUB_K <= i < 2 * NU - TUB_K)
            # The upper anti-collision light, behind the cockpits.
            ball(g, V((0, 7.2, fuse_top(7.2) + 0.004)), 0.042, "strobe", squash=(0.75, 1.1, 0.8))
        else:
            g.loft([fuse_ring(r) for r in rows], "radome" if name == "radome" else "skin")
        if name == "radome":
            # The pitot boom.
            zn = FUSE[0][3]
            tube(g, [V((0, y, zn)) for y in (16.50, 16.75, 17.00, 17.30, 17.65, 18.00)], lambda t: 0.052 - 0.041 * min(1.0, t * 1.5), "steel", n=16)
            # and the bent probe under it that feels angle of attack and sideslip
            tube(g, [V((0.0, 17.28, zn - 0.01)), V((0.035, 17.30, zn - 0.055)), V((0.040, 17.42, zn - 0.065)), V((0.040, 17.52, zn - 0.065))], 0.010, "steel", n=8)
        if name == "fuselage":
            # The lower anti-collision light.
            ball(g, V((0, 2.0, fuse_z(2.0, 0, upper=False) - 0.004)), 0.042, "strobe", squash=(0.75, 1.1, 0.8))
            # Blade antennas under the forebody.
            for y in (5.9, 4.6):
                z = fuse_z(y, 0, upper=False)
                g.loft([[V((x * w, y - 0.5 * c + c * f + dy, z + 0.01 - h)) for f, x in ((0.0, 0.0), (0.3, 1.0), (1.0, 0.0), (0.3, -1.0))] for h, c, w, dy in ((0.0, 0.24, 0.014, 0.0), (0.16, 0.13, 0.008, -0.05))], "skin_in")
        ob = g.finish(name)
        if name == "nose section":
            carve(ob, [WELLS["nose"]])
        if name == "fuselage":
            carve(ob, [WELLS[1], WELLS[-1]])

    g = Geo()
    g.box(V((0, -14.72, -0.10)), (0.04, 0.03, 0.025), "tail_white")
    g.finish("tail light", smooth=10)


# The gear wells: the nose well behind the cockpits (half width, aft end, front
# end, roof), and a main well each side that runs from the fuselage out under
# the wing to the leg's hinge (inboard edge, outboard edge, front, back; its
# roof in the fuselage, as far out as MAIN_WELL_IN, and under the wing).
NOSE_WELL = (0.30, 7.20, 9.60, -0.12)
MAIN_WELL = (0.02, 2.46, -3.76, -4.64)
MAIN_WELL_IN = 0.78
MAIN_WELL_ROOF = (0.36, 0.05)


def nose_well():
    hw, y0, y1, zt = NOSE_WELL
    return cutter("nose well", [[V((-hw, y, -1.4)), V((hw, y, -1.4)), V((hw, y, zt)), V((-hw, y, zt))] for y in (y1, y0)])


def main_well(s):
    xi, xo, y0, y1 = MAIN_WELL
    zi, zo = MAIN_WELL_ROOF
    ring = lambda y: [V((xi * s, y, -1.5)), V((xo * s, y, -1.5)), V((xo * s, y, zo)), V((MAIN_WELL_IN * s, y, zo)), V((MAIN_WELL_IN * s, y, zi)), V((xi * s, y, zi))]
    return cutter(("right" if s > 0 else "left") + " main well", [ring(y0), ring(y1)])


# ---------------------------------------------------------------- nacelles
# station y, radius: from the inlet's sharp lip back to where the ejector
# nozzle starts. (Stations and radii from the same drawings as FUSE: the lip
# stands where the wing's leading edge meets the nacelle, the spike 1.4 m
# ahead of it, the nozzle ends 11.5 m behind it.)
NACELLE = [(-0.36, 0.775), (-0.55, 0.800), (-1.00, 0.836), (-1.80, 0.868), (-3.00, 0.884), (-5.00, 0.886), (-7.00, 0.886), (-8.30, 0.888), (-9.00, 0.886)]
# The chine along a nacelle's outboard side, its edge (station, x): a long
# ogive that runs into the outer wing's leading edge; how far it stands above
# and below the wing's plane where it leaves the nacelle.
NAC_CHINE = [(-0.42, 4.90, 0.02), (-0.70, 5.04, 0.10), (-1.20, 5.25, 0.19), (-1.70, 5.43, 0.26), (-2.30, 5.62, 0.31), (-2.96, 5.79, 0.34), (-3.60, 5.90, 0.35), (-4.30, 5.98, 0.35), (-5.20, 6.04, 0.34), (-6.20, 6.05, 0.32), (-7.20, 5.92, 0.29), (-8.20, 5.70, 0.25), (-9.00, 5.45, 0.20)]
SPIKE_TIP = 1.06   # the inlet spike's point, forward (subsonic); it slides SPIKE_TRAVEL aft by Mach 3.2
SPIKE_TRAVEL = 0.66
SPIKE = [(0.13, 0.031), (0.60, 0.139), (1.10, 0.254), (1.45, 0.336), (1.80, 0.430), (2.15, 0.513), (2.50, 0.570), (2.80, 0.594), (3.05, 0.597), (3.35, 0.575), (3.80, 0.500), (4.40, 0.380)]  # distance aft of the tip, radius
NOZZLE_Y0, NOZZLE_Y = -9.00, -11.85  # the ejector nozzle: where it starts, its exit
NOZZLE_K = 0.88 / 0.475               # how much wider than the Hornet's its plume is
FLAPS = 14                            # the ejector's free-floating trailing-edge flaps, and as many blow-in doors ahead of them


def nac_r(y):
    return table_at(NACELLE, y)[1]


def fillet(g, s, side, y0, y1, up, size=0.17, n=30, m=5):
    """The hollow fairing between a nacelle and the wing beside it: side +1
    outboard, -1 inboard; `up`: over the wing or under it."""
    rows = []
    for k in range(n + 1):
        y = lerp(y0, y1, k / n)
        f = size * math.sqrt(max(0.0, math.sin(math.pi * min(max(k / n, 0.004), 0.996)))) + 0.004
        r = nac_r(y)
        xw = r + 0.55 * f
        h = wing_half(ENGINE_X + side * xw, y)
        zw = h + 0.001
        zt = zw + f
        a = V((math.sqrt(max(r * r - zt * zt, 0.0)) - 0.006, 0, zt))
        b = V((math.sqrt(max(r * r - zw * zw, 0.0)) + 0.2 * f, 0, zw + 0.12 * f))
        xc = r + 1.3 * f
        c = V((xc, 0, wing_half(ENGINE_X + side * xc, y) - 0.002))
        row = []
        for j in range(m + 1):
            t = j / m
            p = a * (1 - t) ** 2 + b * (2 * t * (1 - t)) + c * t * t
            row.append(V((s * (ENGINE_X + side * p.x), y, ENGINE_Z + (p.z if up else -p.z))))
        rows.append(row)
    g.strip(rows, "skin", toward=V((s * (ENGINE_X + side * 3.0), (y0 + y1) / 2, 40.0 if up else -40.0)))


def nacelles():
    for s, side in ((1, "right"), (-1, "left")):
        c = V((ENGINE_X * s, 0, ENGINE_Z))
        g = Geo()
        tube_skin(g, [circle(c, r, y, 72) for y, r in spline_rows(NACELLE, 0, len(NACELLE) - 1, 2)], "skin", c)
        # The lip, the duct running back from it past the spike into the dark, and its end.
        y, r = NACELLE[0]
        a, m_, b = [[g.bm.verts.new(p) for p in circle(c, rr, yy, 72)] for rr, yy in ((r, y), (r - 0.006, y + 0.010), (r - 0.018, y - 0.004))]
        for p, q in ((a, m_), (m_, b)):
            for i in range(len(a)):
                j = (i + 1) % len(a)
                f = g.face([p[i], p[j], q[j], q[i]], "skin_in")
                g.facing.append((f, f.calc_center_median() + V((0, 10, 0))))
        tube_skin(g, [circle(c, rr, yy, 72) for yy, rr in ((y - 0.004, r - 0.018), (y - 0.20, r - 0.012), (y - 0.45, r - 0.012))], "skin_in", c, out=False)
        tube_skin(g, [circle(c, rr, yy, 48) for yy, rr in ((y - 0.45, r - 0.012), (y - 1.6, 0.745), (y - 2.6, 0.69), (-4.4, 0.64))], "inlet", c, out=False)
        g.poly(circle(c, 0.64, -4.4, 48), "inlet", toward=c + V((0, 20, 0)))
        # The chine carried on along the nacelle's outboard side, into the outer wing's leading edge.
        rows = spline_rows(NAC_CHINE, 0, len(NAC_CHINE) - 1, 3)
        for sg in (1, -1):
            sheet = []
            for y, xe, t in rows:
                rn = nac_r(y)
                t = max(t, 0.004)
                x0 = ENGINE_X + math.sqrt(max(rn * rn - t * t, 0.0)) - 0.012
                sheet.append([V((s * lerp(x0, xe, q), y, ENGINE_Z + sg * t * (1.0 - q) ** 1.45)) for q in (k / 9 for k in range(10))])
            g.strip(sheet, "skin", toward=V((s * 5.4, -4.5, 40.0 * sg)))
        # Its inboard side and what is left of the outboard faired into the wing.
        for up in (True, False):
            fillet(g, s, -1, -1.05, -10.4, up)
            fillet(g, s, 1, -8.2, -10.5, up, n=14)
        # The stub the fin turns on.
        fs = fin_sect(s)
        n0 = len(g.bm.faces)
        surface(g, fs, -0.07, FIN_SPLIT, 0.0, 1.0, FIN_T, nu=4)
        inner_faces(g, s, n0)
        g.finish(side + " nacelle")

        # The spike: a cone of 13 degrees that slides aft as the speed rises, keeping the shock on the lip; its point bare metal.
        g = Geo()
        tip = V((ENGINE_X * s, SPIKE_TIP, ENGINE_Z))
        aft = V((0, -1, 0))
        lathe(g, tip, aft, [(0.0, 0.0), (0.013, 0.055), (0.031, 0.13)], "steel", n=40, caps=(False, False))
        lathe(g, tip, aft, [(r, a) for a, r in spline_rows(SPIKE, 0, len(SPIKE) - 1, 2)], "skin", n=56, caps=(False, True))
        g.finish(side + " spike", smooth=40, pivot=tip, axis=aft)


def flap_r(d):
    """The ejector's outside, d m behind NOZZLE_Y0: the shroud, then the flaps drawing in to the exit."""
    t = max(0.0, (d - 1.72) / 1.13)
    return lerp(0.886, 0.872, smoothstep(0.0, 1.72, d)) - 0.022 * t - 0.080 * t * t


def nozzles():
    """The ejector: the nacelle carries on as a painted shroud with a ring of
    blow-in doors round it (open, on the ground and at low speed, to feed the
    ejector), and ends in a ring of free-floating flaps that the stream holds
    half shut until it goes supersonic. Inside, the flaps' corrugated liners
    draw in to a throat; ahead of that, across the gap the doors feed, stands
    the engine's own nozzle, and down its liner the four rings of the flame
    holder. (From the Commons photographs "Blackbird SR-71 engine nozzle",
    "SR-71 Engine from the rear (48929708383)", "SR-71 Engine and Tail
    (48930432282)": the count of the flaps and every depth are estimates.)"""
    aft = V((0, -1, 0))
    L = NOZZLE_Y0 - NOZZLE_Y
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        c = V((ENGINE_X * s, NOZZLE_Y0, ENGINE_Z))
        ax0 = V((ENGINE_X * s, 0, ENGINE_Z))
        at = lambda r, a, d: V((ENGINE_X * s + r * math.cos(a), NOZZLE_Y0 - d, ENGINE_Z + r * math.sin(a)))
        n = FLAPS * 6
        D0, D1 = 0.17, 0.74
        ds = (0.0, D0, D1, 0.98, 1.30, 1.70)
        for row, (d0, d1) in enumerate(zip(ds, ds[1:])):
            for i in range(n):
                if row == 1 and i % 6 not in (0, 5):
                    continue
                a0, a1 = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
                g.poly([at(flap_r(d0), a0, d0), at(flap_r(d0), a1, d0), at(flap_r(d1), a1, d1), at(flap_r(d1), a0, d1)], "skin", toward=at(5.0, (a0 + a1) / 2, (d0 + d1) / 2))
        for k in range(FLAPS):
            a0, a1 = 2 * math.pi * (6 * k + 1) / n, 2 * math.pi * (6 * k + 5) / n
            am = (a0 + a1) / 2
            ro, ri = flap_r(D0), flap_r(D0) - 0.07
            for a, b in ((a0, am), (a1, am)):
                g.poly([at(ro, a, D0), at(ro, a, D1), at(ri, a, D1), at(ri, a, D0)], "skin_in", toward=at(ro, b, (D0 + D1) / 2))
            for d, dd in ((D0, D1), (D1, D0)):
                for i in range(4):
                    q0, q1 = lerp(a0, a1, i / 4), lerp(a0, a1, (i + 1) / 4)
                    g.poly([at(ro, q0, d), at(ro, q1, d), at(ri, q1, d), at(ri, q0, d)], "skin_in", toward=at(ro, am, dd))
            # Its door, hinged at the front edge and sucked in.
            for i in range(4):
                q0, q1 = lerp(a0, a1, 0.03 + 0.94 * i / 4), lerp(a0, a1, 0.03 + 0.94 * (i + 1) / 4)
                g.poly([at(ro - 0.012, q0, D0 + 0.01), at(ro - 0.012, q1, D0 + 0.01), at(ro - 0.19, q1, D1 - 0.06), at(ro - 0.19, q0, D1 - 0.06)], "skin_in", toward=at(5.0, am, D1))
        tube_skin(g, [circle(ax0, 0.67, NOZZLE_Y0 - d, 48) for d in (0.05, 1.0)], "inlet", ax0)
        # The flaps: plates with a narrow gap from one to the next, and a seal behind the gaps.
        da = 2 * math.pi / FLAPS
        gap = 0.009 / 0.82
        dd = [lerp(1.715, L, (k / 6) ** 0.9) for k in range(7)]
        inner = lambda d: table_at([(-1.85, 0.560), (-1.95, 0.575), (-2.15, 0.622), (-2.45, 0.692), (-2.70, 0.734), (-2.85, 0.752)], -d)[1]
        for k in range(FLAPS):
            a0, a1 = da * k + gap, da * (k + 1) - gap
            am = (a0 + a1) / 2
            q = [lerp(a0, a1, i / 5) for i in range(6)]
            out = lambda a: am + (a - am)
            g.strip([[at(flap_r(d), a, d) for a in q] for d in dd], "exhaust", toward=at(6.0, am, 2.3))
            g.strip([[at(flap_r(L) - 0.002, a, L), ] + [at(inner(L), a, L + 0.0)] for a in q], "hotring", toward=at(0.8, am, 9.0))
            g.strip([[at(inner(d), a, d) for a in q] for d in (2.85, 2.72, 2.56, 2.40, 2.24, 2.08, 1.94, 1.85)], "nozzle_in", toward=at(0.0, 0.0, 2.6))
            for a, w in ((a0, -1.0), (a1, 1.0)):
                g.strip([[at(flap_r(d), a, d), at(max(flap_r(d) - 0.10, inner(max(d, 1.85))), a, d)] for d in dd], "hotring", toward=at(0.82, a + 0.5 * w, 2.3))
        tube_skin(g, [circle(ax0, flap_r(d) - 0.030, NOZZLE_Y0 - d, 56) for d in (1.66, 2.0, 2.4, L - 0.06)], "burner", ax0)
        lathe(g, c, aft, [(0.860, 1.700), (0.872, 1.690), (0.872, 1.712), (0.835, 1.712)], "hotring", n=56, caps=(False, False))
        # The throat's ring; the gap ahead of it; the engine's nozzle with its own ring of leaves.
        lathe(g, c, aft, [(0.560, 1.85), (0.546, 1.835), (0.546, 1.76), (0.580, 1.70), (0.66, 1.66), (0.84, 1.60)], "hotring", n=56, caps=(False, False))
        lathe(g, c, aft, [(0.485, 0.95), (0.505, 1.20), (0.500, 1.42), (0.515, 1.425), (0.535, 1.20), (0.55, 0.90)], "hotring", n=56, caps=(False, False), zig=[0.0, 0.0, 0.012, 0.012, 0.0, 0.0])
        rs = [circle(ax0, r, NOZZLE_Y0 - 0.90, 40) for r in (0.545, 0.86)]
        for i in range(40):
            g.poly([rs[0][i], rs[0][(i + 1) % 40], rs[1][(i + 1) % 40], rs[1][i]], "inlet", toward=c + aft * 9.0)
        tube_skin(g, [circle(ax0, r, NOZZLE_Y0 - d, 56) for d, r in ((1.00, 0.487), (0.80, 0.478), (0.60, 0.478), (0.40, 0.478), (0.20, 0.478), (0.02, 0.478))], "nozzle_in", ax0, out=False)
        # Down it: the flame holder's four rings on their struts, the turbine's cone in the dark behind them.
        g.poly(circle(ax0, 0.478, NOZZLE_Y0 - 0.02, 40), "inlet", toward=c + aft * 9.0)
        lathe(g, c, aft, [(0.185, 0.03), (0.185, 0.10), (0.15, 0.20), (0.07, 0.26), (0.0, 0.27)], "nozzle_in", n=28, caps=(False, False))
        for r in (0.425, 0.350, 0.280, 0.215):
            lathe(g, c, aft, [(r + 0.014 * math.cos(t), 0.22 + 0.014 * math.sin(t)) for t in (2 * math.pi * k / 7 for k in range(8))], "burner", n=44, caps=(False, False))
        for k in range(8):
            a = 2 * math.pi * (k + 0.5) / 8
            d = V((math.cos(a), 0, math.sin(a)))
            g.box(c + aft * 0.18 + d * 0.325, (0.15, 0.015, 0.007), "nozzle_in", (d, aft, d.cross(aft)))
        g.finish(side + " nozzle", smooth=28, recalc=True)


def plume():
    """The exhaust, drawn in the game's transparent pass: shells and discs whose
    brightness plane.wgsl works out from the engines (material 17, `plume`).
    Haze first, then the flames, their cores and the discs: they are drawn in
    this order. The Hornet's, wider by the nozzles' size and two and a half
    times as long: a J58's flame is a long one, full of shock diamonds."""
    g = Geo()
    aft = V((0, -1, 0))
    kr, kl = NOZZLE_K, 2.5

    def shell(prof, m, n, sub):
        for s in (1, -1):
            rows = spline_rows(prof, 0, len(prof) - 1, sub)
            lathe(g, V((ENGINE_X * s, NOZZLE_Y, ENGINE_Z)), aft, [(max(r, 0.0) * kr, a * kl) for a, r in rows], m, n=n, caps=(False, False))

    # distance aft of the nozzle exit, radius (the Hornet's, before scaling)
    shell([(-0.05, 0.36), (1.0, 0.52), (3.0, 0.66), (6.0, 0.74), (9.0, 0.64), (11.0, 0.34), (12.0, 0.0)], "haze", 16, 2)
    shell([(-0.14, 0.325), (0.4, 0.37), (1.2, 0.36), (2.2, 0.32), (3.4, 0.26), (4.8, 0.18), (6.0, 0.09), (6.9, 0.0)], "flame", 20, 3)
    shell([(-0.14, 0.26), (0.5, 0.25), (1.3, 0.21), (2.3, 0.155), (3.4, 0.09), (4.5, 0.0)], "core", 20, 3)
    # Discs across the jet: what is seen of the flame looking up it from behind, where the shells are edge on.
    for s in (1, -1):
        for k in range(12):
            a = 0.12 + 5.2 * (k / 11) ** 1.3
            lathe(g, V((ENGINE_X * s, NOZZLE_Y, ENGINE_Z)), aft, [(0.0, a * kl), (0.36 * (1.0 - 0.75 * a / 5.6) * kr, a * kl)], "disc", n=20, caps=(False, False))
    ob = g.finish("afterburner", smooth=80, recalc=False)
    ob.hide_render = True
    ob.display_type = "WIRE"


# The drag chute, streamed: a ribbon canopy CHUTE_D across on its lines, from
# the bay on top of the rear fuselage. It rides high, clear of the runway.
# (The game draws this piece only while the chute is out.)
CHUTE_BAY = -11.6
CHUTE_D, CHUTE_DEPTH = 12.0, 3.4
CHUTE_AT = V((0, -30.2, 4.45))   # the middle of the canopy's mouth
CHUTE_LINES = 13.5


def chute():
    g = Geo()
    a = V((0, CHUTE_BAY, fuse_top(CHUTE_BAY) - 0.02))
    axis = (CHUTE_AT - a).normalized()
    u, w = frame_at(axis)
    R = CHUTE_D / 2
    # The ribbons: rings round the canopy with slots between them, a vent at the top.
    n = 11
    for k in range(n):
        f0, f1 = math.radians(lerp(90.0, 11.0, k / n)), math.radians(lerp(90.0, 11.0, (k + 0.72) / n))
        prof = [(R * math.sin(f), CHUTE_DEPTH * math.cos(f)) for f in (f0, (f0 + f1) / 2, f1)]
        prof += [(r - 0.03, d - 0.012) for r, d in reversed(prof)] + prof[:1]
        lathe(g, CHUTE_AT, axis, prof, "chute_orange" if k % 2 else "chute_white", n=36, caps=(False, False))
    # The lines from the mouth in to where they meet, and the riser from there to the bay.
    meet = CHUTE_AT - axis * math.sqrt(CHUTE_LINES ** 2 - R ** 2)
    for k in range(18):
        t = 2 * math.pi * (k + 0.5) / 18
        tube(g, [meet, CHUTE_AT + (u * math.cos(t) + w * math.sin(t)) * (R - 0.02)], 0.014, "chute_white", n=3)
    tube(g, [a, meet], 0.035, "chute_white", n=6)
    ob = g.finish("drag chute", smooth=60, pivot=a, axis=V((0, -1, 0)))
    ob.hide_render = True


# ---------------------------------------------------------------- canopies
# (Everything inside the cockpits is built in Rust: src/aircraft/sr71/pit.rs.)
# station y, half width at the sill, height of the top. The canopies are one
# opaque teardrop with small windows let into it: a V of two panes raked back
# from a knife edge in front of the pilot, a window each side of each cockpit.
# (Shapes by eye from the Commons photographs "SR71 closeup" and "SR-71
# Blackbird Cockpit Windows (48906494182)"; the height is the model's, set by
# the pilot's eye.) Kept in step with CANOPY in src/aircraft/sr71/pit.rs.
CANOPY = [(12.55, 0.02, 0.56), (12.35, 0.17, 0.62), (12.00, 0.28, 0.80), (11.80, 0.345, 0.92), (11.60, 0.40, 1.05), (11.20, 0.43, 1.14), (10.70, 0.44, 1.16), (10.20, 0.44, 1.16), (9.70, 0.44, 1.15), (9.20, 0.43, 1.11), (8.80, 0.41, 1.06), (8.40, 0.36, 0.99), (8.00, 0.28, 0.93), (7.60, 0.16, 0.885)]
BOW = (11.72, 11.52)       # the windscreen's bow: where it stands on the sill, its top
WS_APEX = 12.55            # where the windscreen's knife edge starts
CANOPY_SPLIT = 10.46       # the joint between the two canopies
PANE = (0.17, 0.95)        # the windscreen's panes: from, to along it (0 the apex, 1 the bow)
WINDOWS = ((11.54, 10.80, 0.17, 0.65), (10.00, 9.52, 0.19, 0.53))  # the side windows: front, back, lower and upper edge (0 the sill, 1 the top)


def sill_z(y, w):
    """Height of the canopy's edge: on the skin, which falls away either side of the top."""
    return fuse_z(y, w) - 0.02


CANOPY_ROWS = spline_rows(CANOPY, 0, len(CANOPY) - 1, 6)


def canopy_pt(ys, a):
    """The canopy behind the bow: ys the station at the sill, a from the sill (0) to the top (1)."""
    q = math.sin(math.pi / 2 * a)
    y = ys + (BOW[1] - BOW[0]) * smoothstep(10.7, BOW[0], ys) * q
    w = table_at(CANOPY_ROWS, ys)[1]
    z0 = sill_z(ys, w)
    return V((w * math.cos(math.pi / 2 * a), y, z0 + (table_at(CANOPY_ROWS, y)[2] - z0) * q))


def screen_pt(t, a):
    """The windscreen: t from its apex (0) to the bow (1), a from the skin (0) to
    the knife edge in the middle (1); flat but for its last part, which rounds
    out into the bow."""
    end = canopy_pt(BOW[0], a)
    c, b = canopy_pt(BOW[0], 0.0), canopy_pt(BOW[0], 1.0)
    y = lerp(WS_APEX, BOW[0], t)
    x = max(c.x * t ** 0.7, 0.004)
    lo = V((x, y, sill_z(y, x)))
    hi = V((0, WS_APEX, fuse_z(WS_APEX, 0) - 0.01)).lerp(b, t)
    return lo.lerp(hi, a) + (end - c.lerp(b, a)) * t ** 2.5


def shell(g, glass, s, pt, us, bounds, windows, skirt):
    """One side of the canopy: the skin, 22 mm thick, lined inside; its
    windows' glass (into `glass`) a little sunk in their frames. `us` the rows
    along it; `bounds(u)` the lower and upper edge of the windows there;
    `windows` (from row, to row)."""
    NA_, NW, NB_ = 3, 7, 7
    rows = []
    for u in us:
        a0, a1 = bounds(u)
        av = [a0 * k / NA_ for k in range(NA_)] + [lerp(a0, a1, k / NW) for k in range(NW)] + [lerp(a1, 1.0, k / NB_) for k in range(NB_ + 1)]
        rows.append([pt(u, a) for a in av])
    nr, nc = len(rows), len(rows[0])
    nrm = []
    for i in range(nr):
        r = []
        for j in range(nc):
            du = rows[min(i + 1, nr - 1)][j] - rows[max(i - 1, 0)][j]
            dv = rows[i][min(j + 1, nc - 1)] - rows[i][max(j - 1, 0)]
            n = du.cross(dv)
            n = n.normalized() if n.length > 1e-9 else V((0, 0, 1))
            r.append(n if n.z > 0 or (abs(n.z) < 1e-3 and n.x > 0) else -n)
        nrm.append(r)

    def sheet(h, m, geo, take, out=1.0):
        vs = {}
        def vert(i, j):
            if (i, j) not in vs:
                vs[i, j] = geo.bm.verts.new(M(rows[i][j] + nrm[i][j] * h, s))
            return vs[i, j]
        for i in range(nr - 1):
            for j in range(nc - 1):
                if take(i, j):
                    f = geo.face([vert(i, j), vert(i, j + 1), vert(i + 1, j + 1), vert(i + 1, j)], m)
                    if f is not None:
                        geo.facing.append((f, f.calc_center_median() + M(nrm[i][j], s) * (10.0 * out)))

    pane = lambda i, j: any(i0 <= i < i1 for i0, i1 in windows) and NA_ <= j < NA_ + NW
    sheet(0.0, "skin", g, lambda i, j: not pane(i, j))
    sheet(-0.022, "lining", g, lambda i, j: not pane(i, j), -1.0)
    sheet(-0.007, "glass", glass, pane)
    for i0, i1 in windows:
        loop = [(i, NA_) for i in range(i0, i1)] + [(i1, j) for j in range(NA_, NA_ + NW)] + [(i, NA_ + NW) for i in range(i1, i0, -1)] + [(i0, j) for j in range(NA_ + NW, NA_, -1)]
        mid = rows[(i0 + i1) // 2][NA_ + NW // 2]
        for (ia, ja), (ib, jb) in zip(loop, loop[1:] + loop[:1]):
            pa, pb, na, nb_ = rows[ia][ja], rows[ib][jb], nrm[ia][ja], nrm[ib][jb]
            g.poly([M(p, s) for p in (pa + na * 0.004, pb + nb_ * 0.004, pb - nb_ * 0.022, pa - na * 0.022)], "seal", toward=M(mid, s))
            # The frame round it: a strip standing a little proud of the skin.
            def outw(p, n, i, j):
                d = p - mid
                d = (d - n * d.dot(n)).normalized()
                return p + d * 0.030 + n * 0.0035
            g.poly([M(p, s) for p in (pa + na * 0.004, pb + nb_ * 0.004, outw(pb, nb_, ib, jb), outw(pa, na, ia, ja))], "frame", toward=M(pa + na * 10.0, s))
            g.poly([M(p, s) for p in (outw(pa, na, ia, ja), outw(pb, nb_, ib, jb), outw(pb, nb_, ib, jb) - nb_ * 0.006, outw(pa, na, ia, ja) - na * 0.006)], "frame", toward=M(pa + (pa - mid) * 9.0, s))
    # Its foot, faired out into the skin.
    foot = []
    for i, u in enumerate(us):
        k = skirt(u)
        p0 = pt(u, 0.11 * k + 0.001) + nrm[i][0] * 0.001
        b = pt(u, 0.0)
        x1 = b.x + 0.12 * k + 0.004
        p1 = V((b.x + 0.012 * k, b.y, fuse_z(b.y, b.x) + 0.012 * k))
        p2 = V((x1, b.y, fuse_z(b.y, x1) - 0.004))
        foot.append([M(p0 * (1 - q) ** 2 + p1 * (2 * q * (1 - q)) + p2 * q * q, s) for q in (j / 5 for j in range(6))])
    g.strip(foot, "skin", toward=V((s * 6.0, 10.5, 12.0)))


def canopy():
    glass, g = Geo(), Geo()
    ts = [0.0, 0.06, 0.12, PANE[0]] + [lerp(*PANE, k / 9) for k in range(1, 10)] + [0.975, 1.0]
    width = lambda t: (screen_pt(t, 1.0) - screen_pt(t, 0.0)).length
    (f0, f1, a0, a1), (r0, r1, b0, b1) = WINDOWS
    ys = [BOW[0], 11.63] + [lerp(f0, f1, k / 7) for k in range(8)] + [10.62, CANOPY_SPLIT + 0.004, CANOPY_SPLIT - 0.004, 10.30, 10.14] + [lerp(r0, r1, k / 5) for k in range(6)] + [9.35, 9.15, 8.95, 8.75, 8.55, 8.35, 8.15, 7.95, 7.75, 7.60]
    edge = lambda y: (lerp(a0, b0, smoothstep(10.7, 10.1, y)), lerp(a1, b1, smoothstep(10.7, 10.1, y)))
    for s in (1, -1):
        shell(g, glass, s, screen_pt, ts, lambda t: (min(0.36, 0.055 / width(t)), max(0.60, 1.0 - 0.030 / width(t))), ((3, 12),), lambda t: max(0.02, t))
        shell(g, glass, s, canopy_pt, ys, edge, ((2, 9), (15, 20)), lambda y: smoothstep(7.4, 8.4, y))
        inner = [[V((s * (w - 0.03), y, sill_z(y, w) + 0.03)), V((s * (w - 0.03), y, sill_z(y, w) - 0.10))] for y, w, _ in spline_rows(CANOPY, 1, 9, 2)]
        g.strip(inner, "cockpit", toward=V((0, 10.5, 0.8)))
    glass.finish("canopy", smooth=25, recalc=False)
    # The knife edge down the middle of the windscreen, and the splitter ahead of it.
    edge_ = [screen_pt(t, 1.0) for t in (0.0, 0.2, 0.4, 0.6, 0.8, 1.0)]
    g.loft([[p + V((x, 0, z)) for x, z in ((-0.018, -0.012), (0.0, 0.012), (0.018, -0.012))] for p in edge_], "frame")
    zs = lambda y: fuse_z(y, 0)
    g.loft([[V((x, y, z)) for x, z in ((-w, zs(y) - 0.02), (0.0, zs(y) + h), (w, zs(y) - 0.02))] for y, w, h in ((12.84, 0.002, 0.0), (12.70, 0.008, 0.035), (12.50, 0.012, 0.045), (12.38, 0.012, 0.055))], "frame")
    # The periscope's window, let into the top just behind the bow.
    p = canopy_pt(11.45, 1.0)
    g.box(p + V((0, 0, 0.004)), (0.035, 0.05, 0.006), "frame")
    g.finish("canopy frame", smooth=35, recalc=False)


# ---------------------------------------------------------------- lifting surfaces
def naca_t(x, t):
    x = max(0.0, min(1.0, x))
    return 5 * t * (0.2969 * math.sqrt(x) - 0.1260 * x - 0.3516 * x * x + 0.2843 * x ** 3 - 0.1036 * x ** 4)


def foil_ring(sect, t, a, b, m=14):
    """A closed section from chord fraction a to b; t the thickness ratio, or a
    function of the chord fraction (a root fillet)."""
    le, c, cdir, up = sect
    tt = t if callable(t) else (lambda x: t)
    xs = [a + (b - a) * (1 - math.cos(math.pi * k / m)) / 2 for k in range(m + 1)]
    upper = [le + cdir * (c * x) + up * max(c * naca_t(x, tt(x)), 0.004) for x in xs]
    lower = [le + cdir * (c * x) - up * max(c * naca_t(x, tt(x)), 0.004) for x in reversed(xs)]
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


# Wing (kept in step with wing_sect in src/aircraft/sr71/mod.rs): a delta
# whose leading edge, swept 60 degrees, carries on from the chines. Span
# stations of its root (inside the fuselage) and tip; the leading edge on the
# centreline and its sweep (m back per m out); the trailing edge: straight
# across out to W_KINK (just outboard of the nacelle), then swept forward to
# the tip; height (it is flat: no dihedral); thickness (a fraction of the
# chord, but no more than W_MAX m: the long chords inboard would make a slab of it).
W_X0, W_X1, W_LE0, W_SWEEP, W_TE0, W_TE1, W_KINK, W_Z, W_T, W_MAX = 0.7, 8.47, 4.2, 1.732, -11.6, -10.9, 4.95, -0.10, 0.035, 0.36
IN_ELEVON = (1.76, 3.22)   # between the fuselage and the nacelle
OUT_ELEVON = (5.02, 8.20)  # outboard of the nacelle
ELEVON_C = (1.25, 0.50)    # the elevons' chord: inboard, and at the outer one's tip


def wing_te(x):
    return W_TE0 if x <= W_KINK else lerp(W_TE0, W_TE1, (x - W_KINK) / (W_X1 - W_KINK))


def wing_chord(x):
    return W_LE0 - W_SWEEP * x - wing_te(x)


def wing_t(x):
    """The wing's thickness ratio at span station x."""
    return min(W_T, W_MAX / wing_chord(x))


def wing_surface(g, sect, u0, u1, a, b, nu):
    """The wing between span stations u0 and u1, from chord fraction a(u) to b(u)."""
    us = [lerp(u0, u1, k / (nu - 1)) for k in range(nu)]
    g.loft([foil_ring(sect(u), wing_t(u), a(u), b(u)) for u in us], "skin")


def tef_frac(x):
    """Chord fraction of the elevons' hinge."""
    c = ELEVON_C[0] if x <= W_KINK else lerp(ELEVON_C[0], ELEVON_C[1], (x - OUT_ELEVON[0]) / (OUT_ELEVON[1] - OUT_ELEVON[0]))
    return 1.0 - c / wing_chord(x)


def wing_sect(s):
    def f(x):
        return V((x * s, W_LE0 - W_SWEEP * x, W_Z)), wing_chord(x), V((0, -1, 0)), V((0, 0, 1))
    return f


def well_surface(g, sect, us, b, y0, y1):
    """As `wing_surface` from the leading edge to chord fraction b(u), through the
    span stations us, but with the lower skin left open between stations y0
    and y1: a gear well's mouth."""
    n1, n2, n3 = 5, 2, 8
    rings = []
    for u in us:
        le, c, cdir, up = sect(u)
        f0, f1 = (le.y - y0) / c, (le.y - y1) / c
        xs = [f0 * (1 - math.cos(math.pi * k / n1)) / 2 for k in range(n1)] + [lerp(f0, f1, k / n2) for k in range(n2)] + [lerp(f1, b(u), k / n3) for k in range(n3 + 1)]
        t = wing_t(u)
        upper = [le + cdir * (c * x) + up * max(c * naca_t(x, t), 0.004) for x in xs]
        lower = [le + cdir * (c * x) - up * max(c * naca_t(x, t), 0.004) for x in reversed(xs)]
        rings.append(upper + lower)
    k = n1 + n2 + n3 + 1  # points along each skin; the lower skin's segment from xs[j] to xs[j + 1] is segment 2k - 2 - j of the ring
    g.loft(rings, "skin", skip=lambda row, i: n1 <= 2 * k - 2 - i < n1 + n2)


def wing_half(x, y):
    """Half the wing's thickness at span station x, station y (0 off the wing)."""
    if not W_X0 <= abs(x) <= W_X1:
        return 0.0
    c = wing_chord(abs(x))
    xc = (W_LE0 - W_SWEEP * abs(x) - y) / c
    return max(c * naca_t(xc, wing_t(abs(x))), 0.004) if 0.0 <= xc <= 1.0 else 0.0


def wick(g, p, aft=V((0, -1, 0)), up=V((0, 0, 1))):
    """A static discharger trailing from point p: a fine rod on a little base."""
    g.box(p + aft * 0.02, (0.006, 0.025, 0.004), "skin", (up.cross(aft).normalized(), aft, up))
    tube(g, [p + aft * 0.03, p + aft * 0.14], 0.0035, "steel", n=5)


def pair_axis(right_axis, s):
    """The axis a mirrored piece turns about so equal angles move both sides alike (as Builder::pair)."""
    return right_axis if s > 0 else -M(right_axis, -1)


def wings():
    zero = lambda x: 0.0
    one = lambda x: 1.0
    for s, side in ((1, "right"), (-1, "left")):
        ws = wing_sect(s)
        g = Geo()
        # Over the main gear's well the lower skin is left open, and the well
        # is given its roof and its end walls.
        xi, xo, y0, y1 = MAIN_WELL
        zr = MAIN_WELL_ROOF[1]
        wing_surface(g, ws, W_X0, MAIN_WELL_IN, zero, one, 2)
        well_surface(g, ws, [MAIN_WELL_IN, 1.27, IN_ELEVON[0] - 0.001, IN_ELEVON[0] + 0.001, 2.19, xo], lambda x: 1.0 if x < IN_ELEVON[0] else tef_frac(x), y0, y1)
        wing_surface(g, ws, xo, IN_ELEVON[1], zero, tef_frac, 3)
        inside = V((1.7 * s, (y0 + y1) / 2, -0.4))
        g.poly([V((MAIN_WELL_IN * s, y0, zr)), V((xo * s, y0, zr)), V((xo * s, y1, zr)), V((MAIN_WELL_IN * s, y1, zr))], "well", toward=inside)
        for y in (y0, y1):
            g.poly([V((x * s, y, W_Z - wing_half(x, y) if k == 0 else zr)) for k, x in ((0, MAIN_WELL_IN), (0, 1.7), (0, xo), (1, xo), (1, MAIN_WELL_IN))], "well", toward=inside)
        # (nothing between the elevons: that is all inside the nacelle, and would show up its nozzle)
        wing_surface(g, ws, OUT_ELEVON[0], OUT_ELEVON[1], zero, tef_frac, 9)
        # (the tip rounded off in plan)
        tip = lambda x: 1.0 - math.sqrt(max(0.0, 1.0 - ((x - OUT_ELEVON[1]) / (W_X1 - OUT_ELEVON[1])) ** 2))
        wing_surface(g, ws, OUT_ELEVON[1], W_X1, lambda x: 0.36 * tip(x), lambda x: 1.0 - 0.46 * tip(x), 7)
        g.finish(side + " wing")

        for name, (x0, x1) in (("inner elevon", IN_ELEVON), ("outer elevon", OUT_ELEVON)):
            g = Geo()
            wing_surface(g, ws, x0, x1, tef_frac, one, 8)
            if name == "outer elevon":
                for xw in (6.2, 7.6):
                    wick(g, hinge(ws, xw, 1.0))
            p0, p1 = hinge(wing_sect(1), x0, tef_frac(x0)), hinge(wing_sect(1), x1, tef_frac(x1))
            g.finish(side + " " + name, pivot=M(p0, s), axis=pair_axis((p1 - p0).normalized(), s))

        g = Geo()
        le, c, cdir, up = ws(W_X1 - 0.03)
        ball(g, le + cdir * (c * 0.25), 0.045, "nav_green" if s > 0 else "nav_red", squash=(0.8, 1.5, 0.42))
        g.finish(side + " nav light", smooth=60)


# The fins: one on each nacelle, leaning in 15 degrees. All of a fin above
# FIN_SPLIT (a fraction of its height) turns, about the line up it at FIN_HINGE
# of its chord; below is a stub fixed to the nacelle.
FIN_CANT = math.radians(15.0)
FIN_BASE = V((ENGINE_X, 0.0, 0.66))
FIN_LEN = 2.775
FIN_LE0, FIN_SWEEP, FIN_C0, FIN_C1, FIN_T = -6.40, 2.80, 5.00, 2.20, 0.035
FIN_SPLIT, FIN_HINGE = 0.16, 0.45


def fin_sect(s):
    ca, sa = math.cos(FIN_CANT), math.sin(FIN_CANT)
    def f(u):
        p = FIN_BASE + V((-sa, 0, ca)) * (FIN_LEN * u)
        le = V((p.x * s, FIN_LE0 - FIN_SWEEP * u, p.z))
        return le, lerp(FIN_C0, FIN_C1, u), V((0, -1, 0)), V((ca * s, 0, sa))
    return f


def inner_faces(g, s, first=0):
    """Give a fin's inboard face (of the faces from `first` on) the plain finish.
    The paint is projected from each side, so a fin's inner face would show
    what the other fin has on its outer one: its serial."""
    out = V((math.cos(FIN_CANT) * s, 0, math.sin(FIN_CANT)))
    base = V((FIN_BASE.x * s, 0, FIN_BASE.z))
    g.bm.faces.ensure_lookup_table()
    for f in list(g.bm.faces)[first:]:
        if (f.calc_center_median() - base).dot(out) < -1e-4:
            f.material_index = g.mi("skin_in")


def fins():
    ca, sa = math.cos(FIN_CANT), math.sin(FIN_CANT)
    for s, side in ((1, "right"), (-1, "left")):
        fs = fin_sect(s)
        g = Geo()
        surface(g, fs, FIN_SPLIT + 0.003, 1.0, 0.0, 1.0, FIN_T, nu=9)
        inner_faces(g, s)
        up = V((-sa * s, 0, ca))
        le, c, cdir, out = fs(1.0)
        wick(g, le + cdir * c - up * 0.05, up=up)
        # Both fins swing the same way for the same command: no pair flip here.
        g.finish(side + " fin", pivot=hinge(fs, FIN_SPLIT, FIN_HINGE), axis=up)


# ---------------------------------------------------------------- landing gear (modelled down and locked)
# The nose leg swings forward into its well behind the cockpits. Each main leg
# hangs from the wing between the fuselage and the nacelle and swings inboard,
# its three wheels ending up standing one above another inside the fuselage.
# The door under the wing rides on the leg; the fuselage's doors open first
# and shut last (see `anim` in Rust).
GROUND = -2.30
NOSE_PIVOT = V((0, 7.60, -0.45))
NOSE_AXLE = V((0, 7.45, -2.06))
NOSE_R = 0.24
NOSE_STOWED_Z = -0.40  # height of the nose axle with the gear up
MAIN_Y = -4.20
MAIN_PIVOT = V((2.34, MAIN_Y, -0.02))
MAIN_KNEE = V((2.55, MAIN_Y, -1.52))  # bottom of the strut, over the wheels
MAIN_AXLE = V((2.55, MAIN_Y, -1.95))
MAIN_R = 0.35
MAIN_HW = 0.09      # half a main tyre's width
MAIN_PITCH = 0.26   # from one main wheel to the next along the axle
MAIN_STOW_AT = V((0.40, MAIN_Y, -0.13))  # where the middle wheel stows


def wheel(g, c, r, hw):
    """A wheel: a tyre with a rounded shoulder and two grooves in its tread, on
    a forged hub sunk in it with its bolts, the brakes behind."""
    X = V((1, 0, 0))
    tread = [(0.955, 0.86), (0.985, 0.70), (0.997, 0.45), (0.998, 0.38), (0.976, 0.355), (0.976, 0.285), (1.0, 0.26), (1.0, 0.0)]
    tread = tread + [(a, -b) for a, b in reversed(tread[:-1])]
    lathe(g, c, X, [(r * a, hw * b) for a, b in tread], "tread", n=40, caps=(False, False))
    for sg in (-1, 1):
        lathe(g, c, X, [(r * a, sg * hw * b) for a, b in ((0.955, 0.86), (0.90, 0.965), (0.80, 1.0), (0.69, 0.97), (0.60, 0.86), (0.57, 0.80))], "rubber", n=40, caps=(False, False))
        lathe(g, c, X, [(r * a, sg * hw * b) for a, b in ((0.585, 0.80), (0.575, 0.90), (0.545, 0.90), (0.525, 0.72), (0.50, 0.50), (0.32, 0.42), (0.24, 0.60), (0.22, 0.84), (0.0, 0.88))], "hub", n=32, caps=(False, False))
        for k in range(10):
            a = 2 * math.pi * k / 10
            g.box(c + V((sg * hw * 0.50, math.cos(a) * r * 0.41, math.sin(a) * r * 0.41)), (hw * 0.09, r * 0.026, r * 0.026), "steel")
        lathe(g, c, X, [(r * 0.10, sg * hw * 0.86), (r * 0.10, sg * hw * 0.98), (0.0, sg * hw * 0.99)], "steel", n=12, caps=(False, False))


def stow(pivot, down, up):
    d0, d1 = down - pivot, up - pivot
    return d0.cross(d1).normalized(), d0.angle(d1)


def scissors(g, top, bottom, back, m="strut"):
    """Torque links: two arms from the strut's ends meeting behind it."""
    knee = (top + bottom) / 2 + back
    for a, b in ((top, knee), (knee, bottom)):
        tube(g, [a, b], 0.014, m, n=6)
    g.box(knee, (0.03, 0.02, 0.02), m)

def main_stow():
    """How a (right) main leg stows: the axis and angle of the one swing that takes its axle to MAIN_STOW_AT."""
    d = MAIN_AXLE - MAIN_PIVOT
    return stow(MAIN_PIVOT, MAIN_AXLE, MAIN_PIVOT + (MAIN_STOW_AT - MAIN_PIVOT).normalized() * d.length)


def gear():
    # Nose: swings forward into the well behind the cockpits.
    l = (NOSE_AXLE - NOSE_PIVOT).length
    dz = NOSE_STOWED_Z - NOSE_PIVOT.z
    ax, ang = stow(NOSE_PIVOT, NOSE_AXLE, NOSE_PIVOT + V((0, math.sqrt(l * l - dz * dz), dz)))
    along = (NOSE_PIVOT - NOSE_AXLE).normalized()
    low = NOSE_AXLE + along * 0.40
    g = Geo()
    # The trunnion across the top, the strut, the steering collar.
    tube(g, [NOSE_PIVOT + V((-0.17, 0, 0)), NOSE_PIVOT + V((0.17, 0, 0))], 0.04, "strut", n=10)
    tube(g, [NOSE_PIVOT, low], 0.060, "strut", n=20)
    lathe(g, NOSE_PIVOT - along * 0.60, -along, [(0.0, 0.0), (0.08, 0.0), (0.08, 0.12), (0.0, 0.12)], "strut", n=20)
    for f in (0.20, 0.42, 1.10):
        lathe(g, NOSE_PIVOT - along * f, -along, [(0.055, 0.0), (0.070, 0.0), (0.070, 0.04), (0.055, 0.04)], "strut", n=20, caps=(False, False))
    for x in (-0.15, 0.15):
        tube(g, [NOSE_PIVOT + V((x, 0, 0)), NOSE_PIVOT - along * 0.58], 0.022, "strut", n=10)
    fwd = (V((0, 1, 0)) - along * along.y).normalized()
    # Landing and taxi lights on a bracket ahead of the strut.
    g.box(NOSE_PIVOT - along * 0.78 + fwd * 0.095, (0.055, 0.03, 0.04), "strut", (V((1, 0, 0)), fwd, along))
    g.box(NOSE_PIVOT - along * 0.78 + fwd * 0.127, (0.045, 0.004, 0.032), "landing", (V((1, 0, 0)), fwd, along))
    # Hydraulic lines down the back of the strut.
    for x in (-0.03, 0.03):
        tube(g, [NOSE_PIVOT + V((x, -0.065, 0)) - along * 0.05, low + V((x, -0.065, 0))], 0.008, "steel", n=5)
    g.finish("nose leg", pivot=NOSE_PIVOT, axis=ax, angle=ang)

    down = (NOSE_AXLE - NOSE_PIVOT).normalized()
    g = Geo()
    tube(g, [low + along * 0.10, NOSE_AXLE], 0.045, "chrome", n=18)
    g.box(NOSE_AXLE + along * 0.04, (0.06, 0.05, 0.05), "strut")
    tube(g, [NOSE_AXLE + V((-0.20, 0, 0)), NOSE_AXLE + V((0.20, 0, 0))], 0.028, "strut")
    scissors(g, low + V((0, -0.055, 0)), NOSE_AXLE + along * 0.06 + V((0, -0.05, 0)), V((0, -0.12, 0)))
    g.finish("nose fork", pivot=NOSE_AXLE, axis=down, parent="nose leg")

    g = Geo()
    for x in (-0.125, 0.125):
        wheel(g, NOSE_AXLE + V((x, 0, 0)), NOSE_R, 0.065)
    g.finish("nose wheel", pivot=NOSE_AXLE, axis=V((1, 0, 0)), parent="nose fork")

    # Mains.
    ax, sw = main_stow()
    up_rot = Matrix.Translation(MAIN_PIVOT) @ Matrix.Rotation(-sw, 4, ax) @ Matrix.Translation(-MAIN_PIVOT)  # from stowed to down
    s_dir = (MAIN_KNEE - MAIN_PIVOT).normalized()
    mid = MAIN_PIVOT + (MAIN_KNEE - MAIN_PIVOT) * 0.50
    arm = MAIN_PITCH / 2
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        # The trunnion, the strut and its oleo, the yoke whose two arms come
        # down between the wheels to the axle, the brakes.
        tube(g, [M(MAIN_PIVOT + V((0, 0.36, 0)), s), M(MAIN_PIVOT + V((0, -0.36, 0)), s)], 0.04, "strut", n=14)
        tube(g, [M(MAIN_PIVOT, s), M(mid, s)], 0.070, "strut", n=22)
        for f in (0.18, 0.62):
            lathe(g, M(MAIN_PIVOT + s_dir * f, s), M(s_dir, s), [(0.066, 0.0), (0.080, 0.0), (0.080, 0.05), (0.066, 0.05)], "strut", n=22, caps=(False, False))
        lathe(g, M(mid, s), M(-s_dir, s), [(0.0, 0.0), (0.082, 0.0), (0.082, 0.05), (0.074, 0.06), (0.074, 0.09), (0.0, 0.09)], "strut", n=22)
        # The braces from the trunnion's ends to the bottom of the cylinder.
        for y in (0.32, -0.32):
            tube(g, [M(MAIN_PIVOT + V((0, y, 0)), s), M(mid - s_dir * 0.10, s)], 0.026, "strut", n=10)
            lathe(g, M(MAIN_PIVOT + V((0, y - 0.03, 0)), s), V((0, 1, 0)), [(0.0, 0.0), (0.050, 0.0), (0.050, 0.06), (0.0, 0.06)], "strut", n=16)
        tube(g, [M(mid - s_dir * 0.05, s), M(MAIN_KNEE, s)], 0.052, "chrome", n=18)
        lathe(g, M(MAIN_KNEE - s_dir * 0.07, s), M(s_dir, s), [(0.0, 0.0), (0.066, 0.0), (0.066, 0.10), (0.0, 0.10)], "strut", n=20)
        tube(g, [M(MAIN_KNEE + V((-arm, 0, 0)), s), M(MAIN_KNEE + V((arm, 0, 0)), s)], 0.03, "strut", n=10)
        for x in (-arm, arm):
            tube(g, [M(MAIN_KNEE + V((x, 0, 0)), s), M(MAIN_AXLE + V((x, 0, 0)), s)], 0.026, "strut", n=8)
        tube(g, [M(MAIN_AXLE + V((-MAIN_PITCH - 0.02, 0, 0)), s), M(MAIN_AXLE + V((MAIN_PITCH + 0.02, 0, 0)), s)], 0.028, "steel", n=10)
        # The brakes, stacked discs in the hubs' inner faces.
        for x in (-arm, arm):
            lathe(g, M(MAIN_AXLE + V((x - 0.034, 0, 0)), s), V((s, 0, 0)), [(0.03, 0.0), (0.150, 0.0), (0.150, 0.022), (0.135, 0.026), (0.135, 0.042), (0.150, 0.046), (0.150, 0.068), (0.03, 0.068)], "brake", n=24, caps=(False, False))
        scissors(g, M(mid + s_dir * 0.08 + V((0, 0.055, 0)), s), M(MAIN_KNEE + V((0, 0.05, 0.02)), s), M(V((0.0, 0.11, 0)), s))
        for x in (-0.025, 0.025):
            tube(g, [M(MAIN_PIVOT + V((x, -0.062, -0.05)), s), M(mid + V((x, -0.068, 0)), s)], 0.008, "steel", n=5)
        g.finish(side + " main leg", pivot=M(MAIN_PIVOT, s), axis=pair_axis(ax, s), angle=sw)

        g = Geo()
        for k in (-1, 0, 1):
            wheel(g, M(MAIN_AXLE + V((k * MAIN_PITCH, 0, 0)), s), MAIN_R, MAIN_HW)
        g.finish(side + " main wheel", pivot=M(MAIN_AXLE, s), axis=V((1, 0, 0)), parent=side + " main leg")

        # The door under the wing, on the leg: built where it lies shut, flush
        # with the wing's lower skin, then swung down with the leg.
        g = Geo()
        xi, xo, y0, y1 = MAIN_WELL
        gap = 0.006
        xs = [lerp(MAIN_WELL_IN + 0.02, xo - 0.03, k / 6) for k in range(7)]
        ys = [lerp(y0 - gap, y1 + gap, k / 4) for k in range(5)]
        for dz, m, t in ((-0.003, "skin", -9.0), (0.011, "door_in", 9.0)):
            rows = [[up_rot @ V((x, y, W_Z - wing_half(x, y) + dz)) for x in xs] for y in ys]
            g.strip([[M(p, s) for p in r] for r in rows], m, toward=M(up_rot @ V((1.7, MAIN_Y, W_Z + t)), s))
        g.finish(side + " strut door", smooth=30, pivot=M(MAIN_PIVOT, s), axis=pair_axis(ax, s), recalc=False, parent=side + " main leg")
    r = Matrix.Rotation(sw, 3, ax)
    a1 = MAIN_PIVOT + r @ (MAIN_AXLE - MAIN_PIVOT)
    print(f"main gear: swing {math.degrees(sw):.0f} deg about {tuple(round(c, 2) for c in ax)}, middle wheel stowed at {tuple(round(c, 3) for c in a1)}, axle {tuple(round(c, 2) for c in r @ V((1, 0, 0)))}")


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


def doors():
    hw, ny0, ny1, _ = NOSE_WELL
    xi, xo, my0, my1 = MAIN_WELL
    gap = 0.005
    for s, side in ((1, "right"), (-1, "left")):
        # Nose: a pair meeting on the centreline, hinged at the well's sides.
        skin_door(side + " nose door", s, gap, hw - gap, ny1 - gap, ny0 + gap, hw, math.radians(86))
        # Mains: the fuselage's door, hinged beside the centreline, which shuts
        # again once the leg is down (Rust `anim`).
        skin_door(side + " main door", s, xi + gap, MAIN_WELL_IN - gap, my0 - gap, my1 + gap, xi + gap, math.radians(84), nx=12, ny=6)


def check_gear():
    """Sweep the gear from up to down (as Rust `anim` moves it: the legs over
    0.15..0.85) and report any gear vertex inside the skin (the fuselage's or
    the wing's) but outside the wells, or, stowed, not tucked in behind the
    doors. Run on every export: a hand edit that makes the gear poke through
    the skin shows up here."""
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
        """How far inside the skin p is (negative: outside)."""
        d = -1.0
        if FUSE[-1][0] < p.y < FUSE[0][0]:
            d = min(p.z - fuse_z(p.y, p.x, False), fuse_z(p.y, p.x, True) - p.z, fuse_hw(p.y, p.z) - abs(p.x))
        h = wing_half(p.x, p.y)
        return max(d, h - abs(p.z - W_Z)) if h > 0.0 else d

    def in_well(p):
        hw, y0, y1, zt = NOSE_WELL
        if abs(p.x) < hw and y0 < p.y < y1 and p.z < zt:
            return True
        xi, xo, y0, y1 = MAIN_WELL
        return xi < abs(p.x) < xo and y1 < p.y < y0 and p.z < MAIN_WELL_ROOF[0 if abs(p.x) < MAIN_WELL_IN else 1] + 0.005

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
                if d > 0.0 and not in_well(p):
                    e = 1.0  # inside the skin, out of its well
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
# Every piece the game looks for (PIECES in src/aircraft/sr71/mod.rs); other objects are ignored.
EXPECTED = ["radome", "nose section", "fuselage", "tail cone", "canopy", "canopy frame", "tail light", "nose leg", "nose fork", "nose wheel", "afterburner", "drag chute"] + [
    f"{s} {n}" for s in ("left", "right") for n in ("nacelle", "spike", "nozzle", "wing", "inner elevon", "outer elevon", "nav light", "fin", "main leg", "main wheel", "strut door", "nose door", "main door")]


def game_mat(m):
    """Which game material a Blender material is: its "game" property, its sr71_ name, or else the skin."""
    if m is None:
        return "skin"
    name = m.get("game") or (m.name[5:].split(".")[0] if m.name.startswith("sr71_") else None)
    return name if name in MATS else "skin"


def export(path):
    out = bytearray(b"FFAC")
    obs = [o for o in COLL.all_objects if o.type == "MESH"]
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"sr71 export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
    deps = bpy.context.evaluated_depsgraph_get()
    out += struct.pack("<II", 1, len(obs))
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
                    c = col
                    if mat == "skin":
                        t = smoothstep(-0.15, 0.45, n.z)
                        c = tuple(lerp(SKIN_LIGHT[j], SKIN_DARK[j], t) for j in range(3))
                        if CANOPY[-1][0] < p.y < CANOPY[0][0] and p.z > 0.3 and abs(p.x) < table_at(CANOPY, p.y)[1] - 0.021:
                            c = COCKPIT_TUB  # under the canopy
                    if ob.name not in ("afterburner", "drag chute"):
                        for j in range(3):
                            lo[j], hi[j] = min(lo[j], p[j]), max(hi[j], p[j])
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
    print(f"bounds: length {hi.y - lo.y:.2f} m (y {lo.y:.2f} .. {hi.y:.2f}), span {hi.x - lo.x:.2f} m, height {hi.z - lo.z:.2f} m (z {lo.z:.2f} .. {hi.z:.2f})")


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
    target = V((0, 1.0, 0.3))
    views = (("three_quarter", V((26, 30, 13)), 50, target), ("side", V((52, 1.0, 0.6)), 50, target), ("top", V((0.01, 1.3, 86)), 50, target), ("front", V((0.01, 44, 1.5)), 70, V((0, 0, 0.5))), ("rear_low", V((-18, -30, -3.0)), 50, target),
             ("rear", V((7.5, -28, 5.0)), 60, V((0, -9, 0.4))), ("nozzles", V((7.0, -19.0, 1.4)), 70, V((3.0, -11.5, 0.0))), ("cockpit", V((3.4, 14.4, 2.6)), 75, V((0, 10.6, 0.7))), ("under", V((13, 16, -9)), 50, V((0, 0.5, -0.3))),
             ("inlet", V((7.5, 6.5, 1.4)), 70, V((4.1, 0.0, -0.1))), ("front_quarter", V((9, 26, 3.4)), 55, V((0.8, 6.0, 0.0))), ("nose_side", V((14, 12.5, 0.9)), 45, V((0, 12.0, 0.2))), ("gear", V((9.0, 2.0, -1.6)), 60, V((1.5, -4.0, -1.2))))
    for name, eye, lens, look in views:
        cam.location = eye
        cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
        cam_data.lens = lens
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)
    # And with the drag chute out.
    ch = bpy.data.objects["drag chute"]
    ch.hide_render = False
    eye, look = V((30, -44, 9)), V((0, -18, 2.5))
    cam.location = eye
    cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
    cam_data.lens = 50
    sc.render.filepath = os.path.join(outdir, "chute.png")
    bpy.ops.render.render(write_still=True)
    ch.hide_render = True


# The paint is projected straight down, straight up and from each side: these
# are the rectangles (m) those four pictures cover (the Blackbird is far longer
# than the Hornet, so they are larger than fa18.py's). plane.wgsl and the paint
# script use the same numbers.
GUIDE_SPAN = 33.0 * 1440 / 2688  # across the top and bottom views; up the side views
GUIDE_LEN = 33.0    # fore and aft in all four
GUIDE_Y = 1.10      # station at the middle of the pictures
GUIDE_Z = 1.0       # height at the middle of the side views
GUIDE_PX = 2688     # pixels fore and aft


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
    hidden = [o for o in COLL.all_objects if any(k in o.name for k in ("leg", "wheel", "fork", "door", "afterburner", "chute"))]
    for o in hidden:
        o.hide_render = True
    cam, cam_data = camera()
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = GUIDE_LEN
    short = round(GUIDE_PX * GUIDE_SPAN / GUIDE_LEN)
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
        o.hide_render = o.name in ("afterburner", "drag chute")


def geometry_pass(outdir, views):
    """What each pixel of a guide is a picture of, for assets/blender/sr71_paint.py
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
        img = bpy.data.images.load(os.path.join(outdir, name + "_mask.png"))
        on = np.empty(w * h * img.channels, np.float32)
        img.pixels.foreach_get(on)
        on = on.reshape(h, w, img.channels)[::-1, :, 0] > 0.02  # (only where the mask shows the model: a cast takes a while)
        bpy.data.images.remove(img)
        for j in range(h):
            row = eye + up * ((h / 2 - j - 0.5) * step)
            for i in np.flatnonzero(on[j]).tolist():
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
        COLL = bpy.data.collections.get("SR-71A")
        if COLL is None:
            raise SystemExit("sr71 export: no 'SR-71A' collection in this file (open assets/blender/sr71.blend)")
        export(os.path.join(ASSETS, "sr71.bin.gz"))
        check_gear()
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("SR-71A")
        bpy.context.scene.collection.children.link(COLL)
        CUTS = bpy.data.collections.new("SR-71A well cutters")
        bpy.context.scene.collection.children.link(CUTS)
        make_materials()
        fuselage()
        nacelles()
        nozzles()
        canopy()
        wings()
        fins()
        gear()
        doors()
        plume()
        chute()
        os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0  # no sr71.blend1 beside it
        export(os.path.join(ASSETS, "sr71.bin.gz"))
        check_gear()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "sr71.blend"))
    if RENDER:
        render_previews(RENDER)
    if GUIDES:
        render_guides(GUIDES)


main()
