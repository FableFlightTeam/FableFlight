# The Airbus A350-941 (A350-900 with Rolls-Royce Trent XWB-84, weight variant
# WV000, standard winglet) for FableFlight, built procedurally in Blender.
#
#   blender -b --factory-startup --python assets/blender/a350.py -- <repo>/assets [--render <dir>] [--only <view,...>] [--eye <dir>] [--guides <dir>] [--still <png>] [--no-save]
#
# Built the way the G650 is (assets/blender/g650.py, whose copy of Concorde's
# mesh toolkit this file carries): the airframe from lofted sections, one
# object per piece that moves or breaks off on its own, saved as
# assets/blender/a350.blend and exported to assets/a350.bin.gz, which
# src/aircraft/a350 loads. That rebuild starts from scratch, so it throws away
# anything edited by hand in the .blend. To keep hand edits, export the .blend
# as it stands instead (save it first):
#
#   blender -b assets/blender/a350.blend --python assets/blender/a350.py -- <repo>/assets --export-only
#
# Edit freely: reshape meshes, add modifiers (they are applied on export), move
# or turn pieces (each carries its hinge along), assign the a350_ materials.
# Keep the piece names and the "A350" collection: the game finds pieces by name
# (see EXPECTED below); objects with other names are ignored. How each piece
# moves is set in Rust (src/aircraft/a350/mod.rs) by its name; each object
# records where its hinge is in its own frame (custom properties "pivot",
# "axis", "angle": the angle a hinge turns through, or how far, in metres, a
# slide moves).
#
# Openings in the skin (the flight deck's six windows, door 1L) are cut with
# boolean modifiers whose cutters' faces are then deleted, so the skin is left
# with a clean hole; the glass and the door are the skin inside the same
# cutters. The gear bays are cut the same way but keep the cutters' walls
# (finish "well"). Every export ends with a gear check, as the G650's: a sweep
# of the gear from up to down that names any part of the nose gear passing
# through the skin outside its well, any part of the stowed gear left outside
# the skin, and any door meeting the gear.
#
# --no-save builds and checks without exporting or saving (a trial); --eye
# <dir> renders what the captain's design eye sees of the airframe through
# the windows (the glass hidden, no flight deck). --render writes preview
# pictures (gear down as the game has it, and part way up; flaps, slats,
# spoilers and reversers out; --only picks some by name), --still <png> an
# unpainted clay still. The start screen's painted still (assets/aircraft/a350.png) is
# made from the saved .blend afterwards with assets/blender/a350_still.py.
# --guides writes the orthographic views the paint (a350_paint.py) is
# projected from (top, bottom, left side, right side, and each side again
# seeing only the body and the roots next to it: side_body, right_body), each
# with its silhouette mask and a geometry pass (<view>_geo.npz).
#
# Dimensions and where they come from: docs/a350-airframe.md and
# src/aircraft/a350/mod.rs. In short: Airbus's A350 Aircraft Characteristics
# (AC, rev. 16, https://mediaassets.airbus.com/pm_38_787_787482-4sir0n2x4f.pdf):
# length 66.80 m (65.26 m to the tail cone), span 64.75 m, fuselage 5.96 x 6.09
# m, wheelbase 28.665 m, main track 10.60 m, bogie 1.735 x 2.040 m, tailplane
# span 18.79 m, engines 10.50 m out with their inlet lips 21.97 m aft of the
# nose, heights at MRW / forward CG (fuselage 2.40-8.50 m, belly fairing 1.96
# m, fin 17.26 m, winglet 9.45 m, nacelle 0.76 m above the ground), doors at
# 6.82 / 18.86 / 37.93 / 52.55 m, the pilot's eye 3.04 m aft of the nose and
# 0.53 m out. EASA TCDS EASA.A.151: tyres 1050x395R16 (nose) and 1400x530R23
# (main). EASA TCDS EASA.E.111: fan 3.00 m. Profiles, the wing's planform, the
# tail, the nacelles and the flight deck's windows were measured off the AC's
# scaled drawings (estimates, about +-2-3%); the wing's twist and incidence,
# the gear's pivots and the slats' and flaps' angles are estimates.
#
# Two frames are used here: drawing positions `d` (m aft of the radome's tip)
# and `h` (m above the ground with the aircraft at rest), and Blender's: +X
# right, +Y forward (nose), +Z up, origin at the reference centre of gravity
# (d = CG_D, h = CG_H), metres. The game's body frame is +X right, +Y up, -Z
# forward, so a point (x, y, z) here is (x, z, -y) there.

import bpy, bmesh, math, struct, gzip, sys, os
from mathutils import Vector as V, Matrix

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ASSETS = os.path.abspath(argv[0]) if argv else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RENDER = argv[argv.index("--render") + 1] if "--render" in argv else None
GUIDES = argv[argv.index("--guides") + 1] if "--guides" in argv else None
STILL = argv[argv.index("--still") + 1] if "--still" in argv else None
EXPORT_ONLY = "--export-only" in argv
EYE_DIR = argv[argv.index("--eye") + 1] if "--eye" in argv else None
ONLY = argv[argv.index("--only") + 1].split(",") if "--only" in argv else None
NO_SAVE = "--no-save" in argv   # (a trial build: no export, no .blend)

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
# aircraft's paint pictures (a350_paint.py); the vertex colour shows only where
# no picture faces the surface. Material 11 (exhaust) extra: 0 outside a
# nozzle, 1 inside it.
MATS = {
    "skin": (15, 17, (0.80, 0.80, 0.78), 0),       # painted (white)
    "lip": (2, 0, (0.72, 0.73, 0.75), 0),          # the intakes' aluminium lips, bare
    "inlet": (10, 0, (0.05, 0.05, 0.055), 0),      # inside the intakes
    "fan": (3, 0, (0.30, 0.31, 0.33), 0),          # the fan's blades, titanium
    "spinner": (10, 0, (0.03, 0.03, 0.032), 0),
    "cascade": (10, 0, (0.02, 0.02, 0.022), 0),    # the reversers' cascades
    "core": (2, 0, (0.46, 0.47, 0.48), 0),         # the core cowl (grey), seen in the bypass duct
    "exhaust": (11, 0, (0.34, 0.32, 0.30), 0),
    "nozzle_in": (11, 0, (0.07, 0.065, 0.06), 1),
    "window lip": (10, 0, (0.20, 0.21, 0.22), 0),
    "glass": (7, 0, (0.10, 0.10, 0.10), 0),
    "frame": (10, 0, (0.03, 0.03, 0.032), 0),      # the windows' seals, the wipers
    "cabin": (15, 0, (0.62, 0.62, 0.60), 0),       # the vestibule's lining, seen through door 1L
    "carpet": (6, 0, (0.10, 0.10, 0.11), 0),
    "strut": (0, 0, (0.74, 0.75, 0.75), 0),        # the gear's paint (light grey)
    "door_in": (15, 0, (0.70, 0.70, 0.68), 0),
    "well": (15, 0, (0.58, 0.60, 0.60), 0),        # inside the gear bays
    "chrome": (3, 0, (0.85, 0.86, 0.88), 1),
    "steel": (3, 0, (0.32, 0.32, 0.33), 0),
    "rubber": (4, 0, (0.018, 0.018, 0.02), 0),
    "hub": (2, 0, (0.66, 0.67, 0.68), 0),
    "nav_red": (8, 0, (1.0, 0.06, 0.05), 0),
    "nav_green": (8, 0, (0.05, 1.0, 0.25), 1),
    "tail_white": (8, 0, (1.0, 1.0, 1.0), 2),
    "strobe": (8, 0, (1.0, 1.0, 1.0), 3),
    "beacon": (8, 0, (1.0, 0.10, 0.06), 4),
    "landing": (8, 0, (1.0, 1.0, 0.95), 5),
    "cut": (10, 0, (1.0, 0.0, 1.0), 0),            # cutters' faces: deleted after a cut
}


MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("a350_" + name) or bpy.data.materials.new("a350_" + name)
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


def join(ob, other, smooth=38.0):
    """Take another object's mesh into ob's, and remove it."""
    names = [m.name for m in ob.data.materials]
    for m in other.data.materials:
        if m.name not in names:
            ob.data.materials.append(m)
            names.append(m.name)
    remap = [names.index(m.name) for m in other.data.materials]
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    n0 = len(bm.faces)
    bm.from_mesh(other.data)
    bm.faces.ensure_lookup_table()
    for f in bm.faces[n0:]:
        f.material_index = remap[f.material_index]
    bm.to_mesh(ob.data)
    bm.free()
    bpy.data.objects.remove(other, do_unlink=True)
    for p in ob.data.polygons:
        p.use_smooth = True
    ob.data.set_sharp_from_angle(angle=math.radians(smooth))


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

def blade(g, base, chord, height, t, down=False, m="skin"):
    """A swept blade antenna standing on `base`."""
    s = -1.0 if down else 1.0
    out = [base + V((0, chord / 2, 0)), base + V((0, -chord / 2, 0)), base + V((0, -chord / 2 - 0.02, s * height)), base + V((0, chord * 0.05, s * height))]
    g.plate(out, V((1, 0, 0)), t, m)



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


def wick(g, p, aft=V((0, -1, 0)), up=V((0, 0, 1))):
    """A static discharger trailing from point p: a fine rod on a little base."""
    g.box(p + aft * 0.02, (0.006, 0.025, 0.004), "skin", (up.cross(aft).normalized(), aft, up))
    tube(g, [p + aft * 0.03, p + aft * 0.14], 0.0035, "rubber", n=5)


def pair_axis(right_axis, s):
    """The axis a mirrored piece turns about so equal angles move both sides alike (as Builder::pair)."""
    return right_axis if s > 0 else -M(right_axis, -1)


def wheel(g, c, r, hw):
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.85), (r * 0.55, -hw * 0.85), (r * 0.55, -hw), (r - 0.04, -hw), (r, -hw * 0.6), (r, hw * 0.6), (r - 0.04, hw), (r * 0.55, hw), (r * 0.55, hw * 0.85), (0.0, hw * 0.85)], "rubber", n=28)
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.9), (r * 0.56, -hw * 0.9), (r * 0.56, hw * 0.9), (0.0, hw * 0.9)], "hub", n=20)
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 1.02), (r * 0.16, -hw * 1.02), (r * 0.20, -hw * 0.9), (r * 0.20, hw * 0.9), (r * 0.16, hw * 1.02), (0.0, hw * 1.02)], "steel", n=12)
    # Hub bolts round the flange.
    for k in range(8):
        a = 2 * math.pi * k / 8
        for side in (-1, 1):
            p = c + V((side * hw * 0.92, math.cos(a) * r * 0.36, math.sin(a) * r * 0.36))
            g.box(p, (0.008, 0.012, 0.012), "steel")


def stow(pivot, down, up):
    d0, d1 = down - pivot, up - pivot
    return d0.cross(d1).normalized(), d0.angle(d1)


def scissors(g, top, bottom, back, m="strut"):
    """Torque links: two arms from the strut's ends meeting behind it."""
    knee = (top + bottom) / 2 + back
    for a, b in ((top, knee), (knee, bottom)):
        tube(g, [a, b], 0.014, m, n=6)
    g.box(knee, (0.03, 0.02, 0.02), m)


def hermite(table, x, col):
    """Column `col` of a station table at x (its first column, rising or
    falling): a cubic through the stations with finite-difference slopes."""
    n = len(table)
    lo, hi = min(table[0][0], table[-1][0]), max(table[0][0], table[-1][0])
    x = max(lo, min(hi, x))
    for i in range(n - 1):
        x0, x1 = table[i][0], table[i + 1][0]
        if min(x0, x1) <= x <= max(x0, x1):
            v0, v1 = table[i][col], table[i + 1][col]
            a, d = table[max(i - 1, 0)], table[min(i + 2, n - 1)]
            m0 = (v1 - a[col]) / (x1 - a[0])
            m1 = (d[col] - v0) / (d[0] - x0)
            h = x1 - x0
            t = (x - x0) / h
            t2, t3 = t * t, t * t * t
            return (2 * t3 - 3 * t2 + 1) * v0 + (t3 - 2 * t2 + t) * h * m0 + (-2 * t3 + 3 * t2) * v1 + (t3 - t2) * h * m1
    return table[-1][col]


def aim(g, n0, toward):
    """Make the faces added since n0 look toward `toward(centre)`: for open
    sheets and funnels, which recalc_face_normals may turn inside out."""
    g.bm.faces.ensure_lookup_table()
    for f in g.bm.faces[n0:]:
        g.facing.append((f, toward(f.calc_center_median())))


def stations(x0, x1, step):
    n = max(1, round(abs(x1 - x0) / step))
    return [lerp(x0, x1, k / n) for k in range(n + 1)]




def pl(table, x):
    """Piecewise-linear interpolation of a (x, value) table (x rising)."""
    if x <= table[0][0]:
        return table[0][1]
    for (x0, v0), (x1, v1) in zip(table, table[1:]):
        if x <= x1:
            return lerp(v0, v1, (x - x0) / (x1 - x0))
    return table[-1][1]


def fillet(corners, r, n=5):
    """A closed outline through these 2D corners, each rounded off to radius
    r (one for all, or one each). (src/aircraft/a350/mod.rs `fillet`, alike.)"""
    out = []
    m = len(corners)
    for i in range(m):
        p, a, b = V(corners[i]), V(corners[i - 1]), V(corners[(i + 1) % m])
        u, w = (a - p).normalized(), (b - p).normalized()
        th = u.angle(w) / 2
        rr = r[i] if isinstance(r, (list, tuple)) else r
        t = min(rr / math.tan(th), (a - p).length * 0.45, (b - p).length * 0.45)
        rr = t * math.tan(th)
        c = p + (u + w).normalized() * (rr / math.sin(th))
        t1, t2 = p + u * t, p + w * t
        a1, a2 = math.atan2(t1.y - c.y, t1.x - c.x), math.atan2(t2.y - c.y, t2.x - c.x)
        da = (a2 - a1 + math.pi) % (2 * math.pi) - math.pi
        for k in range(n + 1):
            ang = a1 + da * k / n
            out.append((c.x + rr * math.cos(ang), c.y + rr * math.sin(ang)))
    return out


def densify(pts, step):
    out = []
    for i in range(len(pts)):
        a, b = pts[i], pts[(i + 1) % len(pts)]
        n = max(1, round(math.hypot(b[0] - a[0], b[1] - a[1]) / step))
        for k in range(n):
            out.append((lerp(a[0], b[0], k / n), lerp(a[1], b[1], k / n)))
    return out


# ---------------------------------------------------------------- the two frames
# (kept in step with src/aircraft/a350/mod.rs: CG_D, CG_H)
CG_D = 30.93  # the reference centre of gravity aft of the radome's tip: 27% of the 9.1 m MAC (its leading edge 28.47 m aft)
CG_H = 5.00   # its height above the ground, at rest


def Y(d):
    return CG_D - d


def Z(h):
    return h - CG_H


def P(x, d, h):
    return V((x, Y(d), Z(h)))


# ---------------------------------------------------------------- fuselage
# (kept in step with FUSE in src/aircraft/a350/mod.rs)
# d, half width, top, height of the widest point, bottom (h), superellipse
# exponents of the upper and the lower half. Half widths, tops and bottoms
# traced off the AC's side and plan views (docs/a350-airframe.md 1.3); the
# constant section 5.96 m wide, 6.09 m high, its widest line 2.99 m above the
# keel; the nose a blunt beak, its tip 1.6 m above the keel line, the upper
# half a little full over the flight deck. The belly fairing (d 20..43) is a
# flat-bottomed box under the lower lobe, 1.96 m above the ground at its
# lowest (AC "BF2"), squaring the lower half; the tail cone sweeps up 13
# degrees to the APU's exhaust (6.70 m up, 65.26 m aft).
FUSE_DH = [
    (0.00, 0.000, 4.020, 4.020, 4.020, 2.0, 2.0),
    (0.03, 0.130, 4.110, 4.020, 3.920, 2.0, 2.0),
    (0.10, 0.290, 4.270, 4.030, 3.770, 2.0, 2.0),
    (0.25, 0.470, 4.510, 4.050, 3.580, 2.0, 2.0),
    (0.50, 0.660, 4.790, 4.080, 3.380, 2.0, 2.0),
    (0.75, 0.810, 5.010, 4.110, 3.240, 2.05, 2.0),
    (1.00, 0.940, 5.210, 4.150, 3.130, 2.1, 2.0),
    (1.40, 1.150, 5.550, 4.220, 3.000, 2.2, 2.0),
    (2.00, 1.380, 6.060, 4.350, 2.820, 2.25, 2.0),
    (2.50, 1.550, 6.550, 4.460, 2.710, 2.25, 2.0),
    (3.00, 1.710, 7.000, 4.580, 2.610, 2.25, 2.0),
    (3.50, 1.860, 7.300, 4.690, 2.550, 2.25, 2.0),
    (4.00, 2.000, 7.550, 4.800, 2.500, 2.25, 2.0),
    (5.00, 2.250, 7.890, 4.980, 2.440, 2.2, 2.0),
    (6.00, 2.470, 8.150, 5.120, 2.400, 2.15, 2.0),
    (7.00, 2.650, 8.300, 5.220, 2.400, 2.1, 2.0),
    (8.00, 2.800, 8.400, 5.300, 2.400, 2.05, 2.0),
    (9.00, 2.900, 8.460, 5.350, 2.400, 2.0, 2.0),
    (10.0, 2.960, 8.490, 5.380, 2.400, 2.0, 2.0),
    (11.0, 2.980, 8.490, 5.390, 2.400, 2.0, 2.0),
    (19.0, 2.980, 8.490, 5.390, 2.400, 2.0, 2.0),
    (21.0, 2.980, 8.490, 5.390, 2.360, 2.0, 2.2),
    (23.0, 2.980, 8.490, 5.390, 2.230, 2.0, 2.8),
    (25.0, 2.980, 8.490, 5.390, 2.090, 2.0, 3.8),
    (27.0, 2.980, 8.490, 5.390, 2.000, 2.0, 4.8),
    (29.0, 2.980, 8.490, 5.390, 1.965, 2.0, 5.4),
    (34.5, 2.980, 8.490, 5.390, 1.960, 2.0, 5.4),
    (36.5, 2.980, 8.490, 5.390, 1.990, 2.0, 4.8),
    (38.5, 2.980, 8.490, 5.390, 2.080, 2.0, 3.8),
    (40.5, 2.980, 8.490, 5.390, 2.230, 2.0, 2.8),
    (42.5, 2.980, 8.490, 5.390, 2.360, 2.0, 2.2),
    (44.0, 2.980, 8.490, 5.390, 2.400, 2.0, 2.0),
    (46.0, 2.970, 8.490, 5.400, 2.450, 2.0, 2.0),
    (48.0, 2.950, 8.490, 5.460, 2.600, 2.0, 2.0),
    (50.0, 2.910, 8.490, 5.600, 2.870, 2.0, 2.0),
    (52.0, 2.720, 8.400, 5.800, 3.290, 2.0, 2.0),
    (54.0, 2.430, 8.280, 6.000, 3.720, 2.0, 2.0),
    (56.0, 2.040, 8.150, 6.170, 4.190, 2.0, 2.0),
    (58.0, 1.540, 7.990, 6.330, 4.660, 2.0, 2.0),
    (60.0, 1.200, 7.760, 6.450, 5.170, 2.0, 2.0),
    (62.0, 0.920, 7.390, 6.520, 5.640, 2.0, 2.0),
    (63.5, 0.680, 7.080, 6.570, 6.020, 2.0, 2.0),
    (64.5, 0.480, 6.950, 6.620, 6.280, 2.0, 2.0),
    (65.0, 0.340, 6.900, 6.660, 6.420, 2.0, 2.0),
    (65.26, 0.260, 6.880, 6.700, 6.520, 2.0, 2.0),
]
FUSE = [(Y(d), hw, Z(t), Z(m), Z(b), pu, plo) for d, hw, t, m, b, pu, plo in FUSE_DH]
RING_N = 112
D_RADOME = 1.40   # the radome's joint (the forward pressure bulkhead)
D_DECK = 5.00     # the flight deck's aft bulkhead: the nose section ends here
D_CONE = 58.00    # where the tail cone (the APU's bay) joins the fuselage
D_TAIL = 65.26    # the tail cone's end (the APU's exhaust)
FLOOR_H = 5.05    # the flight deck's and the cabin's floor (door 1's sill, 5.04 m)


def fuse_row(y):
    return (y,) + tuple(hermite(FUSE, y, k) for k in range(1, 7))


def fuse_ring(y, hw, top, mid, bot, pu, plo, n=RING_N):
    hw = max(hw, 0.0)
    pts = []
    for k in range(n):
        a = 2 * math.pi * k / n
        c, s = math.cos(a), math.sin(a)
        p = pu if s >= 0 else plo
        f = abs(s) ** (2 / p)
        pts.append(V((hw * math.copysign(abs(c) ** (2 / p), c), y, mid + (top - mid) * f if s >= 0 else mid - (mid - bot) * f)))
    return pts


def ring_at(y, n=RING_N):
    return fuse_ring(*fuse_row(y), n=n)


def fuse_z(y, x, upper=True):
    """Height of the fuselage skin at station y, x out from the centreline."""
    _, hw, top, mid, bot, pu, plo = fuse_row(y)
    p = pu if upper else plo
    f = max(0.0, 1.0 - (min(abs(x), hw) / max(hw, 1e-6)) ** p) ** (1 / p)
    return mid + (top - mid) * f if upper else mid - (mid - bot) * f


def fuse_hw(y, z):
    """Half width of the fuselage at station y, height z."""
    _, hw, top, mid, bot, pu, plo = fuse_row(y)
    p = pu if z >= mid else plo
    f = min(1.0, abs(z - mid) / max((top - mid) if z >= mid else (mid - bot), 1e-6))
    return hw * max(0.0, 1.0 - f ** p) ** (1 / p)


def fuse_depth(p):
    """How far inside the fuselage's skin p is (negative: outside)."""
    if not FUSE[-1][0] < p.y < FUSE[0][0]:
        return -1.0
    return min(p.z - fuse_z(p.y, p.x, False), fuse_z(p.y, p.x, True) - p.z, fuse_hw(p.y, p.z) - abs(p.x))


def fuse_axis(y):
    return V((0, y, fuse_row(y)[3]))


def fuse_out(c):
    """A point well outside the fuselage's skin from c on it."""
    r = V((c.x, 0, c.z - fuse_row(c.y)[3]))
    return c + (r.normalized() if r.length > 1e-4 else V((0, 0, 1))) * 40.0


def to_skin(p, lift=0.0):
    """The point of the skin straight out from the fuselage's axis through p (lifted off it by `lift`)."""
    c = fuse_axis(p.y)
    r = V((p.x, 0, p.z - c.z))
    if r.length < 1e-6:
        r = V((0, 0, 1))
    r.normalize()
    lo, hi = 0.0, 4.0
    for _ in range(44):
        m = (lo + hi) / 2
        if fuse_depth(c + r * m) > 0:
            lo = m
        else:
            hi = m
    return c + r * (lo + lift)


def side_pt(d, h, s):
    y, z = Y(d), Z(h)
    return V((s * fuse_hw(y, z), y, z))


def top_pt(d, x):
    y = Y(d)
    return V((x, y, fuse_z(y, x, True)))


def top_d(x, h):
    """The station on the nose's rising crown where the upper skin, x out, is h high."""
    lo, hi = 0.2, 9.0
    for _ in range(50):
        m = (lo + hi) / 2
        if fuse_z(Y(m), x, True) < Z(h):
            lo = m
        else:
            hi = m
    return (lo + hi) / 2


def outline(pts, step=0.03):
    """A closed outline through these points of the skin, every `step` metres, lying on it."""
    out = []
    for a, b in zip(pts, pts[1:] + pts[:1]):
        n = max(1, round((b - a).length / step))
        for k in range(n):
            out.append(to_skin(a.lerp(b, k / n)))
    return out


def window_cutter(name, pts, out=0.25, inn=0.10):
    """A prism through the skin along this outline (points on the skin), for cutting an opening."""
    rings = []
    for k in (out, -inn):
        rings.append([p + V((p.x, 0, p.z - fuse_axis(p.y).z)).normalized() * k for p in pts])
    g = Geo()
    g.loft(rings, "cut")
    ob = g.finish(name, smooth=10, coll=CUTS)
    ob.hide_render = True
    ob.display_type = "WIRE"
    return ob


def boolean(ob, cutters, op="DIFFERENCE", smooth=38.0):
    for c in cutters:
        md = ob.modifiers.new("cut", "BOOLEAN")
        md.operation, md.solver, md.object = op, "EXACT", c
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


def drop_faces(ob, mat="cut"):
    """Delete the faces of this finish (what the cutters left behind)."""
    me = ob.data
    idx = [i for i, m in enumerate(me.materials) if m and m.name.startswith("a350_" + mat)]
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in idx], context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bm.to_mesh(me)
    bm.free()


def set_mat(ob, mat):
    me = ob.data
    me.materials.clear()
    me.materials.append(MAT[mat])
    for p in me.polygons:
        p.material_index = 0


def copy_ob(ob, name):
    o = ob.copy()
    o.data = ob.data.copy()
    o.name = name
    for k in ("pivot", "axis", "angle", "parent"):
        if k in o:
            del o[k]
    COLL.objects.link(o)
    return o


def inset(ob, k):
    """Move every vertex k along its normal (k < 0: in)."""
    me = ob.data
    for v in me.vertices:
        v.co += v.normal * k


def keep_outer_skin(ob):
    """Of a skin patch cut out with a cutter, keep only the faces that look outward."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bad = []
    for f in bm.faces:
        c = f.calc_center_median()
        r = V((c.x, 0, c.z - fuse_axis(c.y).z))
        if f.normal.dot(r) < 0:
            bad.append(f)
    bmesh.ops.delete(bm, geom=bad, context="FACES")
    bm.to_mesh(ob.data)
    bm.free()


# ---------------------------------------------------------------- root fillets
# Where the wing, the fin and the tailplane meet the fuselage, their skins
# flare into its skin on a fillet: a ball of radius R rolled along the
# corner, in the plane across the fuselage (y constant), touching both. A
# point of the surface's skin within R of where the ball touches it is moved
# out along its normal onto the ball. The ball is let into the fuselage by
# FILLET_SINK, so that the fillet goes into the skin at an angle (met
# tangentially, the two would flicker where they lie on each other). Each
# surface tapers its R to nothing at its leading and trailing edges, where its
# two sides meet: flared there, they would split apart.
FILLET_SINK = 0.06
_OUTLINES = {}


def body_outline(y):
    """The fuselage's right half at station y, as (x, z) points from keel to crown (numpy)."""
    import numpy as np
    key = round(y, 4)
    if key not in _OUTLINES:
        if len(_OUTLINES) > 4096:
            _OUTLINES.clear()
        ring = fuse_ring(*fuse_row(y), n=240)
        half = [(p.x, p.z) for p in ring[180:]] + [(p.x, p.z) for p in ring[:61]]
        _OUTLINES[key] = np.array(half)
    return _OUTLINES[key]


def body_gap(c, contact=False):
    """How far the point c is outside the fuselage's skin (negative inside), in
    the plane across it; with `contact`, also the nearest point of the skin."""
    import numpy as np
    pts = body_outline(c.y)
    a, b = pts[:-1], pts[1:]
    q = np.array((abs(c.x), c.z))
    ab = b - a
    t = np.clip(((q - a) * ab).sum(1) / np.maximum((ab * ab).sum(1), 1e-12), 0.0, 1.0)
    near = a + ab * t[:, None]
    dd = np.sqrt(((near - q) ** 2).sum(1))
    i = int(dd.argmin())
    d = -float(dd[i]) if fuse_depth(V((abs(c.x), c.y, c.z))) > 0 else float(dd[i])
    if contact:
        return d, V((math.copysign(float(near[i][0]), c.x), c.y, float(near[i][1])))
    return d


def flare(p, n, u, R):
    """Point p of a surface's skin moved onto its root fillet: n the skin's
    outward normal, u the direction along the skin away from the fuselage
    (both across the fuselage, y constant), R the fillet's radius there."""
    if R < 1e-3:
        return p
    if body_gap(p + n * R) >= R:
        return p  # (beyond the fillet)
    lo, hi = 0.0, 3.0 * R
    if body_gap(p + u * hi + n * R) < R:
        lam = hi
    else:
        for _ in range(30):
            m = (lo + hi) / 2
            if body_gap(p + u * m + n * R) < R:
                lo = m
            else:
                hi = m
        lam = (lo + hi) / 2
    # The ball touches the skin lam along u from p, and the fuselage's skin
    # w_k along -u from its centre (R where that skin is square to the
    # surface, less where it curves away); let into the fuselage.
    a = lam - FILLET_SINK
    if a <= 0.0:
        return p
    c = p + u * lam + n * R
    _, k = body_gap(c, contact=True)
    w_k = min(R, max(0.0, (c - k).dot(u)) + 0.02)
    if a <= w_k:
        return p + n * (R - math.sqrt(R * R - a * a))
    # Past where the ball meets the fuselage, inside it and out of sight:
    # kept level with that, and inside the fuselage's skin.
    q = p + n * (R - math.sqrt(R * R - w_k * w_k))
    dp, dq = fuse_depth(p), fuse_depth(q)
    if dp > 0.0 and dq < 0.03:
        want = min(0.03, 0.8 * dp)
        lo, hi = 0.0, 1.0
        for _ in range(20):
            m = (lo + hi) / 2
            if fuse_depth(p.lerp(q, m)) >= want:
                lo = m
            else:
                hi = m
        q = p.lerp(q, lo)
    return q


def across(n, s):
    """n made to lie across the fuselage (y = 0), and the direction along the skin
    away from the fuselage on side s (+1 right, -1 left) for a surface whose
    span runs out sideways."""
    n = V((n.x, 0.0, n.z)).normalized()
    u = V((n.z, 0.0, -n.x))
    return n, (u if u.x * s > 0 else -u)


# ---------------------------------------------------------------- the flight deck's six windows
# (kept in step with WINDSHIELD and SIDE_WINDOWS in src/aircraft/a350/mod.rs)
# The right side's (the left is its mirror image). Each windshield pane is
# given by its corners (x out, h) on the nose's upper skin: inner bottom (by
# the centre post, 13 cm wide), outer bottom, outer top (the A-post's top),
# inner top. Its sill, 5.80-5.86 m up (the AC's "CP1": 5.82 m), lets the
# design eye see 20 degrees down over the nose. The two lateral windows are
# given by their corners (d, h) on the side: forward bottom, aft bottom, aft
# top, forward top; their forward edges lean aft with the A-post and the
# B-post. Measured off the AC's side and front views and photographs of the
# nose (estimates): the band from d 1.9 to 3.9, the panes 0.88 m wide each
# seen from ahead. The black "mask" painted round them is the paint's.
WINDSHIELD = ((0.065, 5.80), (0.94, 5.86), (0.98, 6.68), (0.065, 6.71))
WS_R = (0.05, 0.10, 0.10, 0.05)
SIDE_WINDOWS = (((2.26, 5.88), (3.16, 6.02), (3.40, 6.86), (3.14, 6.70)),
                ((3.30, 6.04), (3.82, 6.12), (3.98, 6.98), (3.56, 6.89)))
SW_R = ((0.06, 0.08, 0.08, 0.08), (0.06, 0.08, 0.08, 0.08))


def windshield_pts(s, step=0.03):
    """The opening of the windshield pane on side s, on the skin (densified)."""
    ring = densify(fillet(WINDSHIELD, list(WS_R), 4), step)
    pts = [top_pt(top_d(x, h), s * x) for x, h in ring]
    return pts if s > 0 else pts[::-1]


def side_window_pts(s, k, step=0.03):
    ring = densify(fillet(SIDE_WINDOWS[k], list(SW_R[k]), 4), step)
    pts = [side_pt(d, h, s) for d, h in ring]
    return pts if s < 0 else pts[::-1]


# Door 1L, the forward left passenger door (type A, a plug door): its
# outline (d from, to; h from, to; corner radius). It opens outward and
# forward on its arm (the canopy key works it); behind it, the forward
# galley's vestibule.
DOOR = (6.27, 7.37, 5.10, 7.12)
DOOR_R = 0.20
DOOR_OPEN = (V((-0.42, 1.25, 0.04)), 1.34)   # the way it slides out and forward (Blender frame), how far


def door_pts(d0, d1, h0, h1, r, s=-1):
    pts = []
    for (cd, ch, a0) in ((d0 + r, h0 + r, 180), (d1 - r, h0 + r, 270), (d1 - r, h1 - r, 0), (d0 + r, h1 - r, 90)):
        for k in range(6):
            a = math.radians(a0 + 90 * k / 5)
            pts.append(side_pt(cd + r * math.cos(a), ch + r * math.sin(a), s))
    return pts


# The cabin windows: tall ovals 0.28 by 0.42 m at the 0.63 m (25 in) frame
# pitch, their middles 5.95 m up; rows run continuously between the doors,
# leaving room ahead of and behind each one (estimate; the AC's drawing shows
# fewer, 15 / 19 / 21-22 / 2 a stretch).
WIN_H = 5.95
WIN_SIZE = (0.28, 0.42)
WIN_PITCH = 0.63


def win_row(d0, d1):
    n = int((d1 - d0) / WIN_PITCH) + 1
    off = d0 + ((d1 - d0) - (n - 1) * WIN_PITCH) / 2
    return [off + WIN_PITCH * k for k in range(n)]


WIN_D = win_row(7.95, 17.95) + win_row(19.85, 37.05) + win_row(38.80, 51.75) + win_row(53.45, 54.20)
PAX_DOORS = (6.82, 18.86, 37.93, 52.55)
DOOR_W, DOOR_HT = 1.10, 2.02

# The gear bays (cut into the skin, their walls left as the well's finish).
NOSE_WELL = (1.55, 6.00, 0.72, 4.45)          # d from, to; half width; roof (h)
MAIN_BAY = (0.12, 2.62, 31.55, 35.05, 4.98)   # x from, to; d from, to; roof
# (The slot ends just outboard of the leg at its pivot, 5.20 m out: its door,
# swinging down with the leg, would otherwise rise through the wing's upper
# skin outboard of the pivot.)
LEG_SLOT = (2.50, 5.45, 32.40, 33.62)         # x from, to; d from, to (through the wing's lower skin, under its upper; meeting the bay)


_CUTTERS = {}


def once(name, make):
    if name not in _CUTTERS:
        _CUTTERS[name] = make()
    return _CUTTERS[name]


def box_cutter(name, x0, x1, d0, d1, h0, h1, mat="well"):
    def make():
        g = Geo()
        g.loft([[P(x0, d, h0), P(x1, d, h0), P(x1, d, h1), P(x0, d, h1)] for d in (d0, d1)], mat)
        ob = g.finish(name, smooth=30, coll=CUTS)
        ob.hide_render = True
        ob.display_type = "WIRE"
        return ob
    return once(name, make)


def nose_well():
    d0, d1, hw, roof = NOSE_WELL
    return box_cutter("nose well", -hw, hw, d0, d1, 1.0, roof)


def main_bay(s):
    x0, x1, d0, d1, roof = MAIN_BAY
    a, b = sorted((x0 * s, x1 * s))
    return box_cutter(("right" if s > 0 else "left") + " main bay", a, b, d0, d1, 0.5, roof)


def leg_slot(s):
    """The main leg's slot: up through the wing's lower skin, its roof 10 cm
    under the upper skin (a flat roof broke through the upper skin and the
    body's side above the wing's trailing edge)."""
    x0, x1, d0, d1 = LEG_SLOT

    def make():
        rings = []
        for x in stations(x0, x1, 0.25):
            roof = min(4.72, min(wing_z(x, Y(d), True) for d in (d0, d1)) + CG_H - 0.10)
            rings.append([P(x * s, d0, 0.5), P(x * s, d1, 0.5), P(x * s, d1, roof), P(x * s, d0, roof)])
        return cutter(("right" if s > 0 else "left") + " leg slot", rings)
    return once(("right" if s > 0 else "left") + " leg slot", make)


def windshield_frame():
    # Their seals, and the two wipers parked upright by the centre post.
    g = Geo()
    for s in (1, -1):
        for pts in [windshield_pts(s, 0.04)] + [side_window_pts(s, k, 0.04) for k in range(2)]:
            # A shallow grey lip around the glazing. Close the loop with shared
            # vertices so its highlight stays continuous across the seam.
            rows = []
            for i, p in enumerate(pts):
                tangent = (pts[(i + 1) % len(pts)] - pts[i - 1]).normalized()
                radial = (p - fuse_axis(p.y)).normalized()
                across = tangent.cross(radial).normalized()
                rows.append([g.bm.verts.new(to_skin(p + across * width, lift))
                             for width, lift in ((-0.013, 0.003), (0, 0.009), (0.013, 0.003))])
            for i, row in enumerate(rows):
                prev = rows[i - 1]
                for j in range(2):
                    g.face([prev[j], row[j], row[j + 1], prev[j + 1]], "window lip", fuse_out(pts[i]))
        # (Parked, each lies up the centre post's edge, its blade just on
        # the glass beside the post (P6, the -1000's nose: the same
        # windshield), so from the seats it hides mostly behind the post.
        # Arm and blade about 0.55 m, est.)
        x0 = 0.088 * s
        a, b = top_pt(top_d(abs(x0), 5.84), x0), top_pt(top_d(abs(x0) - 0.012, 6.40), x0 - 0.012 * s)
        a, b = to_skin(a, 0.022), to_skin(b, 0.018)
        joint = a + (b - a) * 0.12
        tube(g, [joint, b], 0.007, "frame", n=6)
        tube(g, [to_skin(a, -0.01), a, joint], 0.014, "frame", n=8)
    g.finish("windshield frame", smooth=80)


def fuselage():
    # The radome (quartz/glass composite), to its joint ring.
    g = Geo()
    ds = [0.0, 0.01, 0.03, 0.06, 0.10, 0.16, 0.25, 0.36, 0.50, 0.66, 0.84, 1.04, 1.24, D_RADOME]
    g.loft([ring_at(Y(d)) for d in ds], "skin")
    g.finish("radome")

    # The nose section and the flight deck (aluminium): a closed loft, then
    # the windows cut out of it and the nose well into it.
    ds = stations(D_RADOME, 1.75, 0.07) + stations(1.80, 4.10, 0.04)[1:] + stations(4.2, D_DECK, 0.1)[1:]
    g = Geo()
    g.loft([ring_at(Y(d)) for d in ds], "skin")
    for s in (1, -1):
        # The multifunction probes (pitot-static and angle of attack together)
        # low on each side, an angle-of-attack vane and the total air
        # temperature probe ahead of them, the ice detector.
        for d, h in ((2.95, 4.70), (3.45, 4.95)):
            p = side_pt(d, h, s)
            tube(g, [p - V((0.03 * s, 0, 0)), p + V((0.10 * s, 0.03, -0.01)), p + V((0.11 * s, 0.24, -0.01))], lambda t: 0.020 - 0.008 * t, "steel", n=8)
        p = side_pt(2.30, 5.25, s)
        g.plate([p, p + V((0.0, -0.16, 0.0)), p + V((0.10 * s, -0.19, 0.0)), p + V((0.10 * s, -0.08, 0.0))], V((0, 0, 1)), 0.005, "steel")
        p = side_pt(3.80, 4.30, s)
        tube(g, [p - V((0.02 * s, 0, 0)), p + V((0.09 * s, -0.03, 0))], 0.014, "steel", n=6)
    nose = g.finish("nose section")
    clean = copy_ob(nose, "glass source")
    boolean(nose, [nose_well()])
    cut = []
    for s, side in ((1, "right"), (-1, "left")):
        cut.append(window_cutter(side + " windshield cut", windshield_pts(s)))
        for k in range(2):
            cut.append(window_cutter(f"{side} side window {k + 1} cut", side_window_pts(s, k)))
    boolean(nose, cut)
    drop_faces(nose)
    # The glass: the skin inside the same cutters, a few millimetres in.
    one = copy_ob(cut[0], "glazing cutter")
    for c in cut[1:]:
        tmp = copy_ob(c, "tmp")
        join(one, tmp)
    one.hide_render = True
    COLL.objects.unlink(one)
    CUTS.objects.link(one)
    set_mat(clean, "glass")
    boolean(clean, [one], op="INTERSECT", smooth=60)
    drop_faces(clean)
    inset(clean, -0.008)
    clean.name = "windshield"
    clean.data.name = "windshield"
    clean["pivot"], clean["axis"], clean["angle"] = [0, 0, 0], [1, 0, 0], 0.0
    windshield_frame()

    # The cabin: from the flight deck's bulkhead back to the tail cone, door
    # 1L cut out of it, the main gear's bays under it.
    ds = stations(D_DECK, 6.0, 0.1) + stations(6.2, 7.6, 0.05)[1:] + stations(8.0, 11.0, 0.5) + stations(12.0, 20.0, 1.0)[1:] + stations(20.25, 40.0, 0.25) + stations(40.5, 44.0, 0.5) + stations(44.5, D_CONE, 0.5)[1:]
    g = Geo()
    g.loft([ring_at(Y(d)) for d in sorted(set(round(d, 4) for d in ds))], "skin")
    # Blade antennas on the crown (TCAS, VHF 1 and 3, the GNSS and satcom
    # fairing) and underneath (VHF 2, DME, transponders, radio altimeters'
    # flush plates aside); the red beacons above and below.
    blade(g, top_pt(8.6, 0) - V((0, 0, 0.01)), 0.42, 0.10, 0.012)
    blade(g, top_pt(12.4, 0) - V((0, 0, 0.01)), 0.62, 0.40, 0.016)
    blade(g, top_pt(30.5, 0) - V((0, 0, 0.01)), 0.62, 0.40, 0.016)
    blade(g, top_pt(46.0, 0) - V((0, 0, 0.01)), 0.42, 0.24, 0.014)
    g.loft([[c + V((0, 0, -0.02)) + V((math.cos(a) * 0.55 * w, 0, math.sin(a) * 0.12 * w)) for a in (2 * math.pi * k / 16 for k in range(16))] for c, w in ((top_pt(39.2, 0), 0.0), (top_pt(39.5, 0), 0.6), (top_pt(40.2, 0), 1.0), (top_pt(41.0, 0), 0.9), (top_pt(41.5, 0), 0.0))], "skin")
    for d, ht in ((9.0, 0.30), (15.5, 0.18), (45.5, 0.30), (47.5, 0.16)):
        blade(g, V((0, Y(d), fuse_z(Y(d), 0, False) + 0.01)), 0.48, ht, 0.014, down=True)
    g.box(top_pt(25.5, 0) + V((0, 0, 0.03)), (0.07, 0.16, 0.045), "beacon")
    g.box(V((0, Y(44.6), fuse_z(Y(44.6), 0, False) - 0.03)), (0.07, 0.16, 0.045), "beacon")
    ob = g.finish("fuselage")
    d0, d1, h0, h1 = DOOR
    door_cut = window_cutter("door cut", outline(door_pts(d0, d1, h0, h1, DOOR_R), 0.03), out=0.3, inn=0.15)
    door = copy_ob(ob, "door 1L")
    boolean(ob, [door_cut])
    drop_faces(ob)
    boolean(ob, [main_bay(1), main_bay(-1), leg_slot(1), leg_slot(-1)])
    # The vestibule, seen through the open door: its floor, the walls fore
    # and aft, the wall opposite and the lining under the roof.
    g = Geo()
    da, db, xi, fl = d0 - 0.45, d1 + 0.45, 0.9, FLOOR_H

    def lining(d, h):
        return side_pt(d, h, -1) + V((0.08, 0, 0))

    hs = stations(fl, 7.70, 0.12)
    tow = P(-3.0, (d0 + d1) / 2, 6.2)
    g.poly([P(xi, da, fl), lining(da, fl), lining(db, fl), P(xi, db, fl)], "carpet", toward=tow)
    for dd in (da, db):
        pts = [P(xi, dd, fl)] + [lining(dd, h) for h in hs] + [P(xi, dd, hs[-1])]
        g.poly(pts, "cabin", toward=P(-1.0, (d0 + d1) / 2, 6.2))
    g.poly([P(xi, da, fl), P(xi, db, fl), P(xi, db, hs[-1]), P(xi, da, hs[-1])], "cabin", toward=tow)
    g.strip([[lining(dd, h) for h in hs if h > 7.0] + [P(xi, dd, hs[-1])] for dd in (da, db)], "cabin", toward=P(-1.0, (d0 + d1) / 2, 5.5))
    join(ob, g.finish("vestibule"))

    # Door 1L: the skin inside the cutter, given its thickness.
    boolean(door, [door_cut], op="INTERSECT", smooth=30)
    drop_faces(door)
    keep_outer_skin(door)
    set_mat(door, "skin")
    md = door.modifiers.new("thick", "SOLIDIFY")
    md.thickness, md.offset, md.use_rim = 0.08, -1.0, True
    door.data.materials.append(MAT["door_in"])
    md.material_offset, md.material_offset_rim = 1, 1
    deps = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(door.evaluated_get(deps))
    door.modifiers.clear()
    door.data = me
    door["pivot"], door["axis"], door["angle"] = list(side_pt(d0, h0, -1)), list(DOOR_OPEN[0].normalized()), DOOR_OPEN[1]

    # The cabin windows: tinted acrylic a few millimetres proud of the skin (their reveals are painted).
    g = Geo()
    for s in (1, -1):
        for d in WIN_D:
            ring = []
            for k in range(24):
                a = 2 * math.pi * k / 24
                ca, sa = math.cos(a), math.sin(a)
                # (a rounded rectangle rather than an ellipse: a superellipse)
                ex, ez = math.copysign(abs(ca) ** 0.7, ca), math.copysign(abs(sa) ** 0.7, sa)
                ring.append(to_skin(side_pt(d + WIN_SIZE[0] / 2 * ex, WIN_H + WIN_SIZE[1] / 2 * ez, s), 0.004))
            c = to_skin(side_pt(d, WIN_H, s), 0.005)
            vc = g.bm.verts.new(c)
            vr = [g.bm.verts.new(p) for p in ring]
            for a, b in zip(vr, vr[1:] + vr[:1]):
                g.face([vc, a, b], "glass", toward=fuse_out(c))
    g.finish("cabin windows", smooth=60, recalc=False)

    # The tail cone, with the APU's exhaust at its end.
    g = Geo()
    ds = stations(D_CONE, 64.5, 0.25) + [64.75, 65.0, 65.15, D_TAIL]
    rings = [ring_at(Y(d)) for d in ds]
    g.loft(rings, "skin", True, False)
    aim(g, 0, fuse_out)
    end = rings[-1]
    c = sum(end, V()) / len(end)
    inner = [c + (p - c) * 0.78 for p in end]
    deep = [c + (p - c) * 0.72 + V((0, 0.45, 0)) for p in end]
    n0 = len(g.bm.faces)
    g.loft([end, inner], "exhaust", False, False)
    aim(g, n0, lambda q: q + V((0, -20, 0)))
    n0 = len(g.bm.faces)
    g.loft([inner, deep], "nozzle_in", False, True)
    aim(g, n0, lambda q: V((0, q.y, c.z)) if q.y < c.y + 0.44 else q + V((0, -20, 0)))
    g.finish("tail cone", recalc=False)
    g = Geo()
    g.box(P(0, D_TAIL - 0.55, 6.86), (0.04, 0.06, 0.025), "tail_white")
    g.box(P(0, D_TAIL - 0.75, 6.86), (0.035, 0.05, 0.022), "strobe")
    g.finish("tail light", smooth=10)



# ---------------------------------------------------------------- wing
# (kept in step with wing_sect in src/aircraft/a350/mod.rs)
# The planform traced off the AC's plan view (docs/a350-airframe.md 1.5): the
# leading edge swept 37 degrees inboard of the engine, 35 outboard; the
# trailing edge unswept inboard of the kink 10.2 m out (the big inboard chord
# extension), 22 degrees outboard; 13.5 m of chord at the side of the body,
# 2.4 m at 29.5 m out, where the winglet takes over. Gross area to there
# about 448 m2 (442 m2 reference). The chord plane (taken at 40% of the chord)
# rises 7.7 degrees inboard and 5 outboard, blended between 8 and 12 m out
# (fitted to the root's lower surface 1.2 m above the keel, the nacelle's
# 0.76 m clearance under its pylon and the wingtip 7.02 m up); symmetric
# sections 10.5% thick at the root, 8.2% at the tip; incidence 2.5 degrees at
# the root washing out to -1.5 at the tip. (Section shapes, twist and
# incidence are estimates: none is published.)
WING_LE = [(0.0, 20.1), (2.98, 22.4), (7.75, 26.0), (10.2, 27.7), (29.5, 41.4)]
WING_TE = [(0.0, 35.9), (10.2, 35.9), (29.5, 43.8)]
W_ROOT, W_X1 = 2.98, 29.5
W_H0 = 3.957
W_DIH_IN, W_DIH_OUT = math.tan(math.radians(7.7)), math.tan(math.radians(5.0))
W_BLEND = (8.0, 12.0)
W_INC = (2.5, -1.5)
W_T = [(0.0, 0.105), (2.98, 0.105), (10.2, 0.095), (20.0, 0.086), (29.5, 0.082)]


def wing_le(x):
    return pl(WING_LE, x)


def wing_te(x):
    return pl(WING_TE, x)


def wing_c(x):
    return wing_te(x) - wing_le(x)


def wing_t(x):
    return pl(W_T, min(x, W_X1))


def wing_h(x):
    """Height of the chord plane (at 40% of the chord) x out."""
    a, b = W_BLEND
    if x <= a:
        return W_H0 + W_DIH_IN * x
    t = min(x, b) - a
    h = W_H0 + W_DIH_IN * a + W_DIH_IN * t - (W_DIH_IN - W_DIH_OUT) * t * t / (2 * (b - a))
    return h + W_DIH_OUT * max(x - b, 0.0)


def wing_slope(x):
    a, b = W_BLEND
    return W_DIH_IN if x <= a else W_DIH_OUT if x >= b else lerp(W_DIH_IN, W_DIH_OUT, (x - a) / (b - a))


def wing_inc(x):
    return math.radians(lerp(W_INC[0], W_INC[1], min(max((x - W_ROOT) / (W_X1 - W_ROOT), 0.0), 1.0)))


def wing_sect(x, s=1):
    """Leading edge, chord, chord direction, up: the section at span station x (side s)."""
    x = min(max(x, 0.0), W_X1)
    i, c = wing_inc(x), wing_c(x)
    le = P(x * s, wing_le(x), wing_h(x) + 0.4 * c * math.sin(i))
    return le, c, V((0, -math.cos(i), -math.sin(i))), V((-wing_slope(x) * s, -math.sin(i), math.cos(i))).normalized()


def wing_ring(s, x, a, b, m=18):
    return foil_ring(wing_sect(x, s), wing_t(x), a, b, m)


def wing_pt(x, xc, side, s=1):
    le, c, cdir, up = wing_sect(x, s)
    return le + cdir * (c * xc) + up * (side * max(c * naca_t(xc, wing_t(x)), 0.004))


def wing_z(x, y, top):
    """Height of the wing's upper or lower surface at (x, y), Blender frame."""
    x = min(max(abs(x), 0.0), W_X1)
    xc = min(max(((CG_D - y) - wing_le(x)) / wing_c(x), 0.0), 1.0)
    return wing_pt(x, xc, 1 if top else -1).z


def in_wing(p, tol=0.0):
    x = abs(p.x)
    d = CG_D - p.y
    return 0.0 <= x <= W_X1 and wing_le(x) < d < wing_te(x) and wing_z(x, p.y, False) + tol < p.z < wing_z(x, p.y, True) - tol


def hinge_pt(x, xc, s=1):
    le, c, cdir, _ = wing_sect(x, s)
    return le + cdir * (c * xc)


# The wing's root fairing (estimates, from photographs: the A350's wing-to-body
# fairing is not dimensioned in the AC). The upper skin flares up into the
# body's side on a fillet (see "root fillets") of 0.32 m radius by the leading
# and trailing edge devices, 0.55 m between them, 0.17 m by the inner flap.
# The fillet stays clear of the droop nose, the droop panel (3.25 m out) and
# the inner flap (3.10 m out), which move. The lower skin flares into the
# belly fairing on 0.30 m, but not by the main leg's slot and door (d 32-34).
# The leading edge sweeps forward into the body (up to 0.35 m ahead of it, the
# root's nose drawn out) and the trailing edge runs 0.8 m aft along it, both
# meeting it tangentially in plan: within WR_LE and WR_TE (less the sink) of
# its side. (d is metres aft of the radome's tip.)
WR_UP = [(24.0, 0.32), (25.6, 0.55), (30.8, 0.55), (32.3, 0.32), (33.3, 0.32), (33.55, 0.17)]
WR_LOW = [(30.5, 0.30), (32.0, 0.0), (34.0, 0.0), (34.8, 0.17)]
WR_LE, WR_LE_D, WR_NOSE = 0.32, 0.35, 2.0      # in-plan width, how far forward, the length of chord drawn out
WR_TE, WR_TE_D, WR_TAIL = 0.17, 0.80, 2.0      # in-plan width, how far aft, the length of chord drawn out
WR_X = 3.60                                    # no fillet beyond this far out


def quarter(e, w):
    """A quarter circle's rise, 1 at e = 0 falling to 0 (and flat) at e = w."""
    s = min(max(e / w, 0.0), 1.0)
    return 1.0 - math.sqrt(max(0.0, 1.0 - (1.0 - s) ** 2))


def wing_root_ring(s, x, a, b, m=18):
    """wing_ring with the root fairing: from chord fraction a to b, at x out on side s."""
    if x >= WR_X:
        return wing_ring(s, x, a, b, m)
    le, c, cdir, up = wing_sect(x, s)
    t = wing_t(x)

    def wall_gap(p):
        return x - fuse_hw(p.y, p.z) + FILLET_SINK

    dl = WR_LE_D * quarter(wall_gap(le), WR_LE) if a <= 0.0 else 0.0
    te = le + cdir * c
    dt = WR_TE_D * quarter(wall_gap(te), WR_TE) if b >= 1.0 else 0.0
    xa = -dl if a <= 0.0 else a * c
    xb = c + dt if b >= 1.0 else b * c
    xs = [xa + (xb - xa) * (1 - math.cos(math.pi * k / m)) / 2 for k in range(m + 1)]

    def half(xi):
        # The section's half thickness xi along its chord: its nose and tail
        # drawn out over the extensions (the same section, stretched there).
        ph = xi + dl * (1.0 - smoothstep(-dl, WR_NOSE, xi)) - dt * smoothstep(c - WR_TAIL, c + dt, xi)
        return max(c * naca_t(ph / c, t), 0.004)

    def taper(xi):
        return smoothstep(-dl, -dl + 0.9, xi) * (1.0 - smoothstep(c - WR_TAIL, c + dt, xi))

    n_up, u = across(up, s)
    upper, lower = [], []
    for xi in xs:
        p = le + cdir * xi + up * half(xi)
        upper.append(flare(p, n_up, u, pl(WR_UP, CG_D - p.y) * taper(xi)))
    for xi in reversed(xs):
        p = le + cdir * xi - up * half(xi)
        lower.append(flare(p, -n_up, u, pl(WR_LOW, CG_D - p.y) * taper(xi)))
    return upper + lower


# The moving surfaces, each side (docs/a350-airframe.md 1.5; [LUL], [STR]):
# one droop nose device inboard of the engine (1.0 m of chord, drooping 25
# degrees about its lower edge, gapless), six slats outboard of it; the inner
# flap from the body to the pylon and the outer flap to 20 m out, adaptive
# dropped-hinge flaps on hinges well below the wing (35 degrees at FULL); a
# droop panel and seven spoilers ahead of them (they droop with the flaps), two
# ailerons outboard; the flap support fairings 7.86, 12.75 and 17.02 m out.
DND = (3.25, 9.55)
SLATS = [(11.45, 14.40), (14.50, 17.45), (17.55, 20.50), (20.60, 23.55), (23.65, 26.55), (26.65, 29.35)]
FLAP_D = 33.60          # the inner flap's leading edge (the trailing edge is unswept there)
FLAP_OUT = 0.72         # the outer flap's leading edge at its tip (chord fraction)
FLAPS = (("inboard flap", 3.10, 10.00), ("outboard flap", 10.40, 20.00))
AILERONS = (("inboard aileron", 20.10, 24.50), ("outboard aileron", 24.60, 29.00))
AIL_XC = 0.77
SPOILERS = (("droop panel", 3.25, 5.45), ("spoiler 1", 5.55, 7.75), ("spoiler 2", 7.85, 9.95), ("spoiler 3", 10.50, 12.35),
            ("spoiler 4", 12.45, 14.30), ("spoiler 5", 14.40, 16.25), ("spoiler 6", 16.35, 18.20), ("spoiler 7", 18.30, 19.95))
FTF = (7.86, 12.75, 17.02)
FLAP_FULL = math.radians(35.0)   # FULL (lever 0/1/2/3/FULL: about 0/10/15/22/35, estimates)
SLAT_FULL = math.radians(24.0)
DND_FULL = math.radians(25.0)
SPOILER_UP = math.radians(50.0)


def le_cut(x):
    """Where the leading-edge device at x ends (chord fraction)."""
    if DND[0] - 0.01 <= x <= DND[1] + 0.01:
        return 1.0 / wing_c(x)
    return lerp(0.095, 0.16, min(max((x - SLATS[0][0]) / (SLATS[-1][1] - SLATS[0][0]), 0.0), 1.0))


def te_cut(x):
    """The flaps' (or ailerons') leading edge at x (chord fraction)."""
    if x <= 10.2:
        return (FLAP_D - wing_le(x)) / wing_c(x)
    if x <= 20.05:
        a = (FLAP_D + 0.10 - wing_le(10.4)) / wing_c(10.4)
        return lerp(a, FLAP_OUT, (x - 10.4) / (20.0 - 10.4))
    return AIL_XC


def le_device(x):
    return DND[0] <= x <= DND[1] or any(a <= x <= b for a, b in SLATS)


def te_device(x):
    return any(a <= x <= b for _, a, b in FLAPS + AILERONS)


# The winglet: blended up from the tip (29.5 m out) on a circular arc, from
# the wing's 5 degrees to about 15 degrees short of upright, its top 32.375 m
# out and 9.45 m up (the AC's W1), its trailing point 46.68 m aft of the
# nose (the AC), 1.3 m of chord at its tip; the leading edge sweeping back
# into it.
WL_LAT, WL_TOP_H = 32.375 - 29.5, 9.45
WL_TIP_LE, WL_TIP_C = 45.38, 1.30


def winglet_arc():
    h0 = wing_h(W_X1)
    ratio = (WL_TOP_H - h0) / WL_LAT
    ph0 = math.atan(W_DIH_OUT)
    lo, hi = ph0 + 0.01, math.radians(89.0)
    for _ in range(60):
        m = (lo + hi) / 2
        if (math.cos(ph0) - math.cos(m)) / (math.sin(m) - math.sin(ph0)) < ratio:
            lo = m
        else:
            hi = m
    ph1 = (lo + hi) / 2
    return ph0, ph1, WL_LAT / (math.sin(ph1) - math.sin(ph0))


def winglet_sects(s, n=18):
    ph0, ph1, R = winglet_arc()
    le0, c0 = wing_le(W_X1), wing_c(W_X1)
    _, _, cd0, _ = wing_sect(W_X1, s)
    base = wing_sect(W_X1, s)[0]
    out = []
    for k in range(n + 1):
        u = k / n
        ph = lerp(ph0, ph1, u)
        x = W_X1 + R * (math.sin(ph) - math.sin(ph0))
        dz = R * (math.cos(ph0) - math.cos(ph))
        le = V((x * s, Y(lerp(le0, WL_TIP_LE, u ** 1.1)), base.z + dz))
        c = lerp(c0, WL_TIP_C, u)
        cdir = V((0, -1, cd0.z * (1 - u))).normalized()
        out.append(((le, c, cdir, V((-math.sin(ph) * s, 0, math.cos(ph))).normalized()), lerp(wing_t(W_X1), 0.080, u)))
    return out


def wing_low(x, d):
    """The lower surface's height (Blender z) x out at station d (carried on behind the trailing edge)."""
    xc = min(max((d - wing_le(x)) / wing_c(x), 0.0), 1.0)
    return wing_pt(x, xc, -1).z


def fairing_rings(s, x, d0, d1, depth, half, n=26):
    """A flap support fairing x out: a canoe hung under the wing from d0 to d1."""
    rings = []
    for k in range(n + 1):
        t = k / n
        d = lerp(d0, d1, t)
        prof = math.sin(math.pi * min(t / 0.62, 1.0) * 0.5) if t < 0.62 else math.cos(math.pi * 0.5 * (t - 0.62) / 0.38) ** 0.8
        dep = depth * max(prof, 0.02)
        w = half * max(math.sin(math.pi * min(t / 0.12, 1.0) * 0.5) * (1.0 - 0.80 * smoothstep(0.62, 1.0, t)), 0.04)
        top = wing_low(x, d) + 0.06
        ring = []
        for j in range(16):
            a = 2 * math.pi * j / 16
            ca, sa = math.cos(a), math.sin(a)
            zz = top - 0.06 * (1 - sa) if sa > 0 else top - 0.06 - dep * (-sa) ** 0.9
            ring.append(V((s * x + w * ca, Y(d), zz)))
        rings.append(ring)
    return rings


def wings():
    area, mom = 0.0, 0.0
    xs = stations(0.0, W_X1, 0.05)
    for a, b in zip(xs, xs[1:]):
        c = (wing_c(a) + wing_c(b)) / 2
        area += 2 * c * (b - a)
        mom += 2 * c * c * (b - a)
    print(f"wing: {area:.1f} m2 to the tips with the root's extension (442 m2 reference), mean chord {mom / area:.2f} m")
    ph0, ph1, R = winglet_arc()
    print(f"winglet: arc radius {R:.2f} m, from {math.degrees(ph0):.1f} to {math.degrees(ph1):.1f} deg")
    breaks = {0.0, W_ROOT, W_X1, 6.4}
    for a, b in [DND] + SLATS:
        breaks |= {a, b}
    for _, a, b in FLAPS + AILERONS:
        breaks |= {a, b}
    breaks = sorted(breaks)
    for s, side in ((1, "right"), (-1, "left")):
        segs = [(a, b) for a, b in zip(breaks, breaks[1:]) if b - a > 1e-3]
        # The root's segments (to 6.4 m out) are cut for the main gear's bay
        # and leg each on its own: each is a closed solid, as the exact
        # boolean needs. Cut as one, their caps touching inside it, the
        # boolean lost the root's upper skin (holes beside the body).
        rest, roots = Geo(), []
        for a, b in segs:
            m = (a + b) / 2
            lec = le_cut if le_device(m) else (lambda x: 0.0)
            tec = te_cut if te_device(m) else (lambda x: 1.0)
            if b <= 6.4 + 1e-6:
                roots.append(Geo())
                g = roots[-1]
            else:
                g = rest
            # (finely through the root fairing's fillets, 2.7 to 3.6 m out)
            xs = sorted(set([round(x, 4) for x in stations(a, b, 0.25)] + [round(x, 4) for x in stations(2.7, WR_X, 0.02) if a < x < b]))
            res = 48 if b <= DND[0] + 1e-6 else 18
            g.loft([wing_root_ring(s, x, lec(x), tec(x), res) for x in xs], "skin", True, True)
        # The flap support fairings' forward parts, fixed under the wing.
        for x in FTF:
            dh = wing_le(x) + te_cut(x) * wing_c(x)
            d0, d1 = wing_le(x) + 0.52 * wing_c(x), wing_te(x) + (1.7 if x < 10 else 1.4)
            rings = fairing_rings(s, x, d0, d1, 0.62 if x < 10 else 0.52, 0.30 if x < 10 else 0.26)
            k = next(i for i, r in enumerate(rings) if CG_D - r[0].y > dh)
            rest.loft(rings[:k + 1], "skin", True, True)
        # The winglet, carried on from the tip.
        secs = winglet_sects(s)
        rest.loft([foil_ring(sc, t, 0.0, 1.0) for sc, t in secs], "skin", True, True)
        for u in (0.55, 0.95):
            sc, _ = secs[round(u * (len(secs) - 1))]
            wick(rest, sc[0] + sc[2] * sc[1], aft=V((0, -1, 0)), up=sc[3])
        ob = rest.finish(side + " wing", smooth=30)
        for k, g in enumerate(roots):
            rt = g.finish(f"{side} wing root {k}", smooth=30)
            boolean(rt, [main_bay(s), leg_slot(s)], smooth=30)
            join(ob, rt, smooth=30)

        # The droop nose device and the slats.
        def lead(name, x0, x1, full, slat):
            g = Geo()
            g.loft([wing_ring(s, x, 0.0, le_cut(x) - 0.004, m=12) for x in stations(x0 + 0.01, x1 - 0.01, 0.25)], "skin")
            if slat:
                cs = wing_c((x0 + x1) / 2) * le_cut((x0 + x1) / 2)
                piv = [hinge_pt(x, 0.0, s) + wing_sect(x, s)[2] * (1.35 * cs) - wing_sect(x, s)[3] * (1.6 * cs) for x in (x0, x1)]
            else:
                piv = [wing_pt(x, le_cut(x) - 0.004, -1, s) for x in (x0, x1)]
            axis = pair_axis(-M((piv[1] - piv[0]), s).normalized(), s)
            g.finish(f"{side} {name}", smooth=30, pivot=piv[0], axis=axis, angle=full)
        lead("droop nose", DND[0], DND[1], DND_FULL, False)
        for k, (x0, x1) in enumerate(SLATS):
            lead(f"slat {k + 1}", x0, x1, SLAT_FULL, True)

        # Flaps: dropped hinges well below the wing, so that they run back
        # as they go down; each carries the aft parts of its support fairings.
        for name, x0, x1 in FLAPS:
            g = Geo()
            g.loft([wing_ring(s, x, te_cut(x) + 0.006, 1.0, m=12) for x in stations(x0 + 0.01, x1 - 0.01, 0.3)], "skin")
            for x in FTF:
                if not x0 < x < x1:
                    continue
                dh = wing_le(x) + te_cut(x) * wing_c(x)
                d0, d1 = wing_le(x) + 0.52 * wing_c(x), wing_te(x) + (1.7 if x < 10 else 1.4)
                rings = fairing_rings(s, x, d0, d1, 0.62 if x < 10 else 0.52, 0.30 if x < 10 else 0.26)
                k = next(i for i, r in enumerate(rings) if CG_D - r[0].y > dh)
                g.loft(rings[k:], "skin", True, False)
            cf = wing_c((x0 + x1) / 2) * (1 - te_cut((x0 + x1) / 2))
            xh = lambda x: te_cut(x) + 0.12 * (1 - te_cut(x))
            p0, p1 = hinge_pt(x0, xh(x0), s), hinge_pt(x1, xh(x1), s)
            down = V((0, 0, -0.40 * cf))
            g.finish(f"{side} {name}", smooth=30, pivot=p0 + down, axis=pair_axis(M((p1 - p0), s).normalized(), s), angle=FLAP_FULL)
        # The ailerons, with their static wicks.
        for name, x0, x1 in AILERONS:
            g = Geo()
            g.loft([wing_ring(s, x, AIL_XC + 0.008, 1.0, m=10) for x in stations(x0 + 0.01, x1 - 0.01, 0.3)], "skin")
            for xw in (lerp(x0, x1, 0.3), lerp(x0, x1, 0.8)):
                wick(g, hinge_pt(xw, 1.0, s))
            p0, p1 = hinge_pt(x0, AIL_XC, s), hinge_pt(x1, AIL_XC, s)
            g.finish(f"{side} {name}", smooth=30, pivot=p0, axis=pair_axis(M((p1 - p0), s).normalized(), s))
        # The droop panel and the spoilers: panels lying on the upper skin
        # ahead of the flaps, hinged along their front edges, rising trailing edge up.
        for name, x0, x1 in SPOILERS:
            g = Geo()
            xs = stations(x0, x1, 0.3)
            span_c = 1.0 if x0 < 10.2 else 0.9
            rows = []
            for x in xs:
                b = te_cut(x) - 0.004
                a = b - span_c / wing_c(x)
                rows.append([wing_pt(x, lerp(a, b, k / 6), 1, s) + V((0, 0, 0.008)) for k in range(7)])
            bot = [[p - V((0, 0, 0.018)) for p in row] for row in rows]
            g.strip(rows, "skin", toward=V((0, 0, 60)))
            g.strip(bot, "door_in", toward=V((0, 0, -60)))
            pc = sum((p for r in rows for p in r), V()) / (len(rows) * len(rows[0]))
            for ra, rb in ((rows[0], bot[0]), (rows[-1], bot[-1]), ([r[0] for r in rows], [r[0] for r in bot]), ([r[-1] for r in rows], [r[-1] for r in bot])):
                em = sum(ra, V()) / len(ra)
                g.strip([ra, rb], "door_in", toward=em + (em - pc) * 10)
            p0, p1 = rows[0][0], rows[-1][0]
            g.finish(f"{side} {name}", smooth=30, pivot=p0, axis=pair_axis(-M((p1 - p0), s).normalized(), s), angle=SPOILER_UP, recalc=False)
        # Lights at the tip: navigation (red left, green right) in the
        # leading edge at the winglet's foot, the white strobe and the aft
        # navigation light at its trailing edge.
        g = Geo()
        le = wing_sect(W_X1 - 0.08, s)[0]
        g.box(le + V((0, -0.06, 0.0)), (0.06, 0.10, 0.035), "nav_green" if s > 0 else "nav_red")
        te = hinge_pt(W_X1 - 0.10, 1.0, s)
        g.box(te + V((0, 0.08, 0.0)), (0.05, 0.08, 0.025), "strobe")
        g.finish(side + " nav light", smooth=10)
        # Landing light in the wing root's leading edge, the runway turn-off light beside it.
        g = Geo()
        for x, sz in ((3.6, 0.13), (4.2, 0.08)):
            p = wing_pt(x, 0.004, 0, s)
            g.box(p + V((0, 0.005, 0)), (sz, 0.010, sz * 0.5), "landing")
        g.finish(side + " landing light", smooth=10)



# ---------------------------------------------------------------- engines
# Two Rolls-Royce Trent XWB-84s (3.00 m fan, 22 blades: EASA TCDS E.111) in
# their nacelles (Collins, ex-Goodrich), 10.50 m out with the inlet lips
# 21.97 m aft of the nose (the AC), close-coupled under the wing on titanium
# pylons. The nacelle, about 3.98 m across at its widest (measured), its
# bottom 0.76 m above the ground (the AC's N1): the engine's centreline 2.75 m
# up. The fan cowl's aft part is the cascade reverser's translating sleeve,
# which slides 0.62 m aft to open the cascades; the bypass leaves at its
# trailing edge (27.9 m), smooth (no chevrons); the core cowl, the core
# nozzle and the plug behind it. Station (d) and radius of the cowl.
NAC_X, NAC_H = 10.50, 2.75
NAC_PROFILE = [(21.97, 1.665), (22.02, 1.735), (22.12, 1.795), (22.32, 1.860), (22.65, 1.915), (23.10, 1.955), (23.70, 1.982),
               (24.40, 1.990), (25.10, 1.982), (25.75, 1.958), (26.28, 1.930)]
SLEEVE = [(26.30, 1.929), (26.75, 1.885), (27.25, 1.800), (27.65, 1.715), (27.90, 1.650)]
SLEEVE_TRAVEL = 0.62
LIP_IN = 1.555   # the intake's throat
FAN_D = 23.15
FAN_R, HUB_R = 1.49, 0.45
CORE = [(26.90, 1.335), (27.40, 1.305), (27.90, 1.258), (28.40, 1.170), (28.90, 1.040), (29.30, 0.930)]
CORE_IN = 0.80   # the core nozzle's inner radius at its exit
PLUG = (28.95, 30.45, 0.66)   # the plug: from, its point; its radius
# The pylon: sections (h, leading edge, trailing edge, half thickness), from
# the core's top through the fan cowl to inside the wing; its aft fairing
# runs under the wing to 32 m.
PYLON = [(3.80, 25.00, 30.10, 0.15), (4.55, 23.70, 30.90, 0.19), (5.00, 25.90, 31.90, 0.20), (5.48, 27.90, 32.30, 0.18)]


def nac_ring(s, d, r, n=48):
    c = P(NAC_X * s, d, NAC_H)
    return [c + V((r * math.cos(2 * math.pi * k / n), 0, r * math.sin(2 * math.pi * k / n))) for k in range(n)]


def nacelles():
    for s, side in ((1, "right"), (-1, "left")):
        c = P(NAC_X * s, 0, NAC_H)
        out = lambda q: q + V((q.x - c.x, 0, q.z - c.z)).normalized() * 20
        inward = lambda q: V((c.x, q.y, c.z))
        g = Geo()
        # The fan cowl.
        g.loft([nac_ring(s, d, r) for d, r in NAC_PROFILE], "skin", False, False)
        aim(g, 0, out)
        # The lip, bare aluminium, rolling in to the throat, and the intake back to the fan.
        n0 = len(g.bm.faces)
        lip = [(21.97, 1.665), (21.935, 1.645), (21.92, 1.615), (21.935, 1.585), (21.99, 1.565), (22.10, LIP_IN)]
        g.loft([nac_ring(s, d, r) for d, r in lip], "lip", False, False)
        aim(g, n0, lambda q: q + (q - (V((c.x, q.y, c.z)) + V((q.x - c.x, 0, q.z - c.z)).normalized() * 1.61)) * 20)
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, d, r) for d, r in ((22.10, LIP_IN), (22.60, 1.525), (FAN_D, 1.505))], "inlet", False, False)
        aim(g, n0, inward)
        # The dark fan face behind the blades.
        g.poly(nac_ring(s, FAN_D + 0.22, 1.51, n=48), "inlet", toward=P(NAC_X * s, 0.0, NAC_H))
        # Fasteners round the lip's joint and the fan cowl's hinge line (small heads).
        for k in range(40):
            a = 2 * math.pi * (k + 0.5) / 40
            u = V((math.cos(a), 0, math.sin(a)))
            g.box(P(NAC_X * s, 22.36, NAC_H) + u * 1.866, (0.010, 0.010, 0.010), "steel", (u.cross(V((0, 1, 0))).normalized(), V((0, 1, 0)), u))
        # The reverser's cascades, under the sleeve, and the bypass duct's inner wall.
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, 26.28, 1.928), nac_ring(s, 26.34, 1.800), nac_ring(s, 26.95, 1.760)], "cascade", False, False)
        aim(g, n0, out)
        for k in range(30):
            a = 2 * math.pi * k / 30
            u = V((math.cos(a), 0, math.sin(a)))
            g.box(P(NAC_X * s, 26.62, NAC_H) + u * 1.80, (0.014, 0.30, 0.03), "cascade", (u.cross(V((0, 1, 0))).normalized(), V((0, 1, 0)), u))
        # The core cowl, from inside the bypass duct to the core nozzle, the nozzle and the plug.
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, d, r) for d, r in CORE], "core", False, False)
        aim(g, n0, out)
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, CORE[-1][0], CORE[-1][1]), nac_ring(s, CORE[-1][0] + 0.005, CORE_IN), nac_ring(s, CORE[-1][0] - 0.6, CORE_IN + 0.06)], "nozzle_in", False, False)
        aim(g, n0, inward)
        lathe(g, P(NAC_X * s, PLUG[0], NAC_H), V((0, -1, 0)), [(PLUG[2], 0.0), (PLUG[2] * 0.97, 0.30), (PLUG[2] * 0.78, 0.75), (PLUG[2] * 0.40, 1.20), (0.0, PLUG[1] - PLUG[0])], "exhaust", n=28, caps=(True, False))
        # The pylon to the wing.
        def pylon(u):
            k = min(int(u * (len(PYLON) - 1)), len(PYLON) - 2)
            t = u * (len(PYLON) - 1) - k
            a, b = PYLON[k], PYLON[k + 1]
            h, le, te = lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)
            return P(NAC_X * s, le, h), te - le, V((0, -1, 0)), V((1, 0, 0))
        rings = []
        for k in range(13):
            u = k / 12
            sc = pylon(u)
            kk = min(int(u * (len(PYLON) - 1)), len(PYLON) - 2)
            t = u * (len(PYLON) - 1) - kk
            ht = lerp(PYLON[kk][3], PYLON[kk + 1][3], t)
            rings.append(foil_ring(sc, 2 * ht / sc[1], 0.0, 1.0, 16))
        g.loft(rings, "skin")
        # The inboard nacelle strake: its vortex keeps the flow on the wing behind the pylon at high angles of attack.
        a = math.radians(32)
        u = V((-s * math.cos(a), 0, math.sin(a)))
        b0, b1 = P(NAC_X * s, 23.05, NAC_H) + u * 1.95, P(NAC_X * s, 24.85, NAC_H) + u * 1.985
        g.plate([b0, b1, b1 + u * 0.05 + V((0, 0.05, 0)), b0 + u * 0.24 + V((0, -0.40, 0))], u.cross(V((0, 1, 0))).normalized(), 0.008, "skin")
        g.finish(side + " nacelle", smooth=35, recalc=False)

        # The fan: a conical spinner and 22 wide-chord swept blades.
        g = Geo()
        lathe(g, P(NAC_X * s, FAN_D + 0.05, NAC_H), V((0, -1, 0)), [(0.0, -0.78), (0.06, -0.70), (0.20, -0.48), (0.34, -0.25), (0.44, -0.06), (HUB_R, 0.0), (HUB_R, 0.18)], "spinner", n=28, caps=(False, False))
        for k in range(22):
            a = 2 * math.pi * (k + 0.5) / 22
            u = V((math.cos(a), 0, math.sin(a)))
            t = V((-math.sin(a), 0, math.cos(a)))
            ctr = P(NAC_X * s, FAN_D, NAC_H)
            tw = V((0, 1, 0))
            base, tip = ctr + u * HUB_R, ctr + u * (FAN_R - 0.01)
            sweep = tw * -0.12
            g.plate([base + t * 0.10 + tw * 0.17, tip + t * 0.27 + tw * 0.07 + sweep, tip - t * 0.27 - tw * 0.07 + sweep, base - t * 0.10 - tw * 0.17],
                    u.cross(t * 0.10 + tw * 0.17).normalized(), 0.008, "fan")
        g.finish(side + " fan", smooth=35, pivot=P(NAC_X * s, FAN_D, NAC_H), axis=V((0, -1, 0)))

        # The translating sleeve: slides aft along the engine's axis.
        g = Geo()
        g.loft([nac_ring(s, d, r) for d, r in SLEEVE], "skin", False, False)
        aim(g, 0, out)
        n0 = len(g.bm.faces)
        thick = lambda d: lerp(0.10, 0.018, (d - SLEEVE[0][0]) / (SLEEVE[-1][0] - SLEEVE[0][0]))
        g.loft([nac_ring(s, d, r - thick(d)) for d, r in SLEEVE], "nozzle_in", False, False)
        aim(g, n0, inward)
        last = SLEEVE[-1]
        g.loft([nac_ring(s, last[0], last[1]), nac_ring(s, last[0], last[1] - thick(last[0]))], "skin", False, False)
        g.loft([nac_ring(s, SLEEVE[0][0], SLEEVE[0][1] - 0.07), nac_ring(s, SLEEVE[0][0], SLEEVE[0][1])], "door_in", False, False)
        g.finish(side + " reverser", smooth=35, pivot=P(NAC_X * s, SLEEVE[0][0], NAC_H), axis=V((0, -1, 0)), angle=SLEEVE_TRAVEL, recalc=False)


# ---------------------------------------------------------------- tail
# The tailplane (the AC, docs/a350-airframe.md 1.7): its leading edge from
# 57.18 m on the centreline swept 37.3 degrees to the tips 9.395 m out
# (span 18.79 m), 6.21 m of chord on the centreline, 2.46 m at the tip, whose
# trailing edge is the aircraft's aftmost point (66.80 m); 6 degrees of
# dihedral, the tips 7.75 m up. The elevators 30% of the chord. The fin: its
# root reference line 7.84 m up from 54.48 to 62.27 m, its tip 17.26 m up
# (the AC's VT) from 63.57 to 66.61 m; a dorsal fillet ahead of it; the
# rudder 30% of the chord, full height.
STAB_APEX, STAB_TAN = 57.18, (64.34 - 57.18) / 9.395
STAB_X1, STAB_C0, STAB_C1 = 9.395, 6.21, 2.46
STAB_H0, STAB_DIH = 7.75 - 9.395 * math.tan(math.radians(6.0)), math.tan(math.radians(6.0))
ELEVATOR = (1.30, 9.20, 0.70)
FIN_ROOT, FIN_TOP = 7.84, 17.26
FIN_LE = (54.48, 63.57)
FIN_TE = (62.27, 66.61)
FIN_T = (0.75, 0.28)
RUDDER = (8.10, 16.95, 0.70)


def fin_main_le(h):
    return FIN_LE[0] + (h - FIN_ROOT) * (FIN_LE[1] - FIN_LE[0]) / (FIN_TOP - FIN_ROOT)


def fin_le(h):
    return min(fin_main_le(h), 52.60 + (h - 8.38) * 4.84)


def fin_te(h):
    return FIN_TE[0] + (h - FIN_ROOT) * (FIN_TE[1] - FIN_TE[0]) / (FIN_TOP - FIN_ROOT)


def fin_sect(h):
    le = P(0, fin_le(h), h)
    return le, fin_te(h) - fin_le(h), V((0, -1, 0)), V((1, 0, 0))


def fin_hinge(h):
    """The rudder's hinge line (a straight line): 30% of the fin's chord (without the fillet) ahead of its trailing edge."""
    xd = fin_te(h) - (1 - RUDDER[2]) * (fin_te(h) - fin_main_le(h))
    return (xd - fin_le(h)) / (fin_te(h) - fin_le(h))


def fin_t(h):
    c = fin_te(h) - fin_le(h)
    th = lerp(FIN_T[0], FIN_T[1], min(max((h - FIN_ROOT) / (FIN_TOP - FIN_ROOT), 0.0), 1.0))
    return min(0.11, th / c)


# The fin's root fillet (see "root fillets"): its sides (and the dorsal
# fillet's) flare into the crown on 0.55 m (estimate, from photographs),
# tapering away over the first 0.8 m of the chord and the last 4 m, so that
# the edges stay sharp and the fillet keeps clear of the rudder (from 8.10 m
# up). Below FIN_FILLET_TOP the fin is built finer (sections 0.05 m apart,
# 49 points a side) so that the blend is smooth.
FIN_FILLET_R = 0.55
FIN_FILLET_TOP = 9.6
FIN_M = 48


def fin_ring(h, a, b):
    ring = foil_ring(fin_sect(h), fin_t(h), a, b, FIN_M)
    if h > FIN_FILLET_TOP:
        return ring
    # (The ring's first half is the right side, the second the left; foil_ring's chord fractions.)
    n = len(ring) // 2
    xs = [a + (b - a) * (1 - math.cos(math.pi * k / FIN_M)) / 2 for k in range(FIN_M + 1)]
    xs = xs + xs[::-1]
    c = fin_te(h) - fin_le(h)
    out = []
    for k, p in enumerate(ring):
        sgn = 1 if k < n else -1
        p = V((abs(p.x) * sgn, p.y, p.z))
        xi = xs[k] * c
        R = FIN_FILLET_R * smoothstep(0.0, 0.8, xi) * (1.0 - smoothstep(c - 4.0, c, xi))
        out.append(flare(p, V((sgn, 0, 0)), V((0, 0, 1)), R))
    return out


def stab_sect(x):
    ax = abs(x)
    return P(x, STAB_APEX + STAB_TAN * ax, STAB_H0 + STAB_DIH * ax), lerp(STAB_C0, STAB_C1, ax / STAB_X1), V((0, -1, 0)), V((-STAB_DIH * (1 if x >= 0 else -1), 0, 1)).normalized()


def stab_t(x):
    return lerp(0.10, 0.09, abs(x) / STAB_X1)


# The tailplane's root fillet (see "root fillets"; estimate, from photographs:
# the trimming tailplane's root seal fairing): 0.40 m, tapering away over the
# first 0.7 m of the chord and its aft half, so that it keeps clear of the
# elevators (from 1.30 m out). No fillet beyond STAB_FILLET_X out.
STAB_FILLET_R, STAB_FILLET_X = 0.40, 2.2


def stab_ring(x, a, b, m=16):
    ring = foil_ring(stab_sect(x), stab_t(x), a, b, m)
    if abs(x) > STAB_FILLET_X:
        return ring
    s = 1 if x >= 0 else -1
    _, c, _, up = stab_sect(x)
    n_up, u = across(up, s)
    xs = [a + (b - a) * (1 - math.cos(math.pi * k / m)) / 2 for k in range(m + 1)]
    xs = xs + xs[::-1]
    out = []
    for k, p in enumerate(ring):
        xi = xs[k] * c
        R = STAB_FILLET_R * smoothstep(0.0, 0.7, xi) * (1.0 - smoothstep(0.5 * c, c, xi))
        out.append(flare(p, n_up if k <= m else -n_up, u, R))
    return out


def tail():
    g = Geo()
    hs = [7.10, 7.5, 7.84, RUDDER[0], FIN_FILLET_TOP] + stations(8.4, RUDDER[1], 0.6) + [FIN_TOP - 0.10, FIN_TOP]
    hs = sorted(set(round(h, 4) for h in hs))
    for a, b in zip(hs, hs[1:]):
        rud = RUDDER[0] <= a and b <= RUDDER[1]
        sub = stations(a, b, 0.05) if a < FIN_FILLET_TOP else [a, b]
        g.loft([fin_ring(h, 0.0, fin_hinge(h) if rud else 1.0) for h in sub], "skin")
    # The VOR antenna's cap on the fin's tip.
    le, c, cdir, _ = fin_sect(FIN_TOP)
    lathe(g, le + cdir * (c * 0.10) + V((0, 0, -0.04)), V((0, -1, 0)), [(0.0, -0.35), (0.06, -0.25), (0.10, 0.0), (0.10, c * 0.55), (0.06, c * 0.75), (0.0, c * 0.85)], "skin", n=16, caps=(False, False))
    g.finish("fin")
    g = Geo()
    g.loft([foil_ring(fin_sect(h), fin_t(h), fin_hinge(h) + 0.006, 1.0, 10) for h in stations(RUDDER[0] + 0.01, RUDDER[1] - 0.01, 0.4)], "skin")
    for hw in (lerp(RUDDER[0], RUDDER[1], 0.45), lerp(RUDDER[0], RUDDER[1], 0.75), lerp(RUDDER[0], RUDDER[1], 0.97)):
        le, c, cdir, _ = fin_sect(hw)
        wick(g, le + cdir * c, up=V((1, 0, 0)))
    p0, p1 = hinge(fin_sect, RUDDER[0], fin_hinge(RUDDER[0])), hinge(fin_sect, RUDDER[1], fin_hinge(RUDDER[1]))
    g.finish("rudder", pivot=p0, axis=(p1 - p0).normalized())

    g = Geo()
    x0, x1, xh = ELEVATOR
    cuts = [-STAB_X1, -x1, -x0, x0, x1, STAB_X1]
    for k, (a, b) in enumerate(zip(cuts, cuts[1:])):
        xb = xh if k in (1, 3) else 1.0
        # (finely through the root fillets, 0.4 to STAB_FILLET_X out either side)
        xs = sorted(set([round(x, 4) for x in stations(a, b, 0.35)] + [round(x * sg, 4) for x in stations(0.4, STAB_FILLET_X, 0.04) for sg in (1, -1) if a < x * sg < b]))
        g.loft([stab_ring(x, 0.0, xb, 32) for x in xs], "skin", k == 0, k == 4)
    # The logo lights on the tailplane's upper surface, either side, lighting the fin.
    for s in (1, -1):
        le, c, cdir, up = stab_sect(2.6 * s)
        g.box(le + cdir * (c * 0.25) + up * (c * 0.055), (0.05, 0.08, 0.02), "landing")
    g.finish("stabiliser")
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        g.loft([foil_ring(stab_sect(x * s), stab_t(x), xh + 0.008, 1.0, 10) for x in stations(x0 + 0.01, x1 - 0.01, 0.4)], "skin")
        for xw in (lerp(x0, x1, 0.4), lerp(x0, x1, 0.75), lerp(x0, x1, 0.97)):
            le, c, cdir, _ = stab_sect(xw * s)
            wick(g, le + cdir * c)
        p0, p1 = hinge(stab_sect, x0, xh), hinge(stab_sect, x1, xh)
        g.finish(side + " elevator", pivot=M(p0, s), axis=pair_axis((p1 - p0).normalized(), s))



# ---------------------------------------------------------------- landing gear (modelled down and locked, the oleos extended)
# The tyres meet the ground with the oleos fully extended at h = GROUND_H (25
# cm below the ground at rest, where they settle under the aircraft's weight:
# an estimate). Nose: twin 1050x395R16 tyres 0.748 m apart on a steerable leg,
# its axle 4.63 m aft of the nose (the AC), retracting forward into its well
# under the flight deck. Mains: four 1400x530R23 tyres on each twin-tandem
# bogie (axles 2.040 m apart, wheels 1.735 m apart on each: the AC), the
# bogies' middles 5.30 m either side (the 10.60 m track) and 33.295 m aft of
# the nose (the 28.665 m wheelbase); hung from the wing just outboard of the
# body, behind its rear spar, retracting inboard about a fore-and-aft axis,
# the wheels lying nearly flat in bays under the cabin's floor in the belly
# fairing. In the air the bogie hangs rear axle down; its pitch trimmer
# levels it before it folds. (Pivots, leg lengths and angles: estimates.)
GROUND_H = -0.25
NOSE_R, NOSE_HW, NOSE_RIM = 0.525, 0.1975, 0.39
NOSE_PIVOT_DH = (5.20, 3.30)
NOSE_AXLE_D = 4.63
NOSE_STOW_H = 3.65
NOSE_TRACK = 0.374          # each tyre's middle from the leg's
MAIN_R, MAIN_HW, MAIN_RIM = 0.70, 0.265, 0.42
MAIN_PIVOT = (5.20, 33.10, 4.52)   # x, d, h
MAIN_AXLE = (5.30, 33.295)         # the bogie's middle: x, d
MAIN_SWING = math.radians(80.0)    # the main legs swing in about a fore-and-aft axis through their pivots
BOGIE_X, BOGIE_D = 0.8675, 1.020   # each wheel's middle from the bogie's: across, fore and aft
BOGIE_TILT = math.radians(12.0)    # the bogie's tilt in the air, rear axle down


def wheel(g, c, r, hw, rim=0.42):
    """A tyre on its wheel, across x."""
    rr = r * rim
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.80), (rr, -hw * 0.80), (rr, -hw * 0.96), (r - 0.06, -hw), (r - 0.012, -hw * 0.82), (r, -hw * 0.55), (r, hw * 0.55), (r - 0.012, hw * 0.82), (r - 0.06, hw), (rr, hw * 0.96), (rr, hw * 0.80), (0.0, hw * 0.80)], "rubber", n=32)
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.86), (rr * 1.02, -hw * 0.86), (rr * 1.02, hw * 0.86), (0.0, hw * 0.86)], "hub", n=24)
    lathe(g, c, V((1, 0, 0)), [(0.0, -hw * 0.95), (rr * 0.32, -hw * 0.95), (rr * 0.38, -hw * 0.86), (rr * 0.38, hw * 0.86), (rr * 0.32, hw * 0.95), (0.0, hw * 0.95)], "steel", n=14)
    for k in range(10):
        a = 2 * math.pi * k / 10
        for side in (-1, 1):
            p = c + V((side * hw * 0.87, math.cos(a) * rr * 0.62, math.sin(a) * rr * 0.62))
            g.box(p, (0.012, 0.018, 0.018), "steel")


def nose_points():
    pivot = P(0, *NOSE_PIVOT_DH)
    axle = P(0, NOSE_AXLE_D, GROUND_H + NOSE_R)
    l = (axle - pivot).length
    dz = Z(NOSE_STOW_H) - pivot.z
    stowed = pivot + V((0, math.sqrt(max(l * l - dz * dz, 0.0)), dz))
    return pivot, axle, stowed


def main_points(s=1):
    x, d, h = MAIN_PIVOT
    pivot = P(x * s, d, h)
    axle = P(MAIN_AXLE[0] * s, MAIN_AXLE[1], GROUND_H + MAIN_R)
    axis = V((0, s, 0))
    stowed = pivot + Matrix.Rotation(MAIN_SWING, 3, axis) @ (axle - pivot)
    return pivot, axle, stowed, axis


def skin_patch(g, s, x0, x1, y0, y1, zf, drop, t, nx, ny):
    """A patch of the underside's skin (x0..x1 out from the centreline on side
    s, stations y0 back to y1, at height zf(x, y) less `drop`), t thick: a
    door, shut. Returns its vertices."""
    n0 = len(g.bm.faces)
    ys = [lerp(y0, y1, k / ny) for k in range(ny + 1)]
    lo = [[g.bm.verts.new(V((s * x, y, zf(x, y) - drop))) for x in (lerp(x0, x1, (1 - math.cos(math.pi * k / nx)) / 2) for k in range(nx + 1))] for y in ys]
    hi = [[g.bm.verts.new(v.co + V((0, 0, t))) for v in row] for row in lo]
    for j in range(ny):
        for i in range(nx):
            g.face([lo[j][i], lo[j][i + 1], lo[j + 1][i + 1], lo[j + 1][i]], "skin")
            g.face([hi[j][i], hi[j + 1][i], hi[j + 1][i + 1], hi[j][i + 1]], "door_in")
    rim = [(j, 0) for j in range(ny)] + [(ny, i) for i in range(nx)] + [(j, nx) for j in range(ny, 0, -1)] + [(0, i) for i in range(nx, 0, -1)]
    for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
        g.face([lo[ja][ia], lo[jb][ib], hi[jb][ib], hi[ja][ia]], "door_in")
    if (s < 0) != (y1 > y0):
        g.bm.faces.ensure_lookup_table()
        bmesh.ops.reverse_faces(g.bm, faces=g.bm.faces[n0:])
    return [v for row in lo + hi for v in row]


def patch_door(name, s, x0, x1, y0, y1, hinge_x, open_angle, zf, nx=10, ny=12, t=0.03, brackets=(0.2, 0.8)):
    """A gear door cut from the skin itself, hinged along x = hinge_x; modelled
    open (turned by open_angle about the hinge, its free edge going down),
    hung on two brackets at those fractions of its length."""
    g = Geo()
    vs = skin_patch(g, s, x0, x1, y0, y1, zf, 0.003, t, nx, ny)
    h0 = V((s * hinge_x, y0, zf(hinge_x, y0)))
    h1 = V((s * hinge_x, y1, zf(hinge_x, y1)))
    axis = (h1 - h0).normalized()
    xf = x0 + x1 - hinge_x
    free = V((s * xf, (y0 + y1) / 2, zf(xf, (y0 + y1) / 2)))
    rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
    if (rot @ free).z > free.z:
        axis = -axis
        rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
    for v in vs:
        v.co = rot @ v.co
    for f in brackets:
        g.box(rot @ (h0.lerp(h1, f) + V((0, 0, 0.06))), (0.04, 0.07, 0.06), "well")
    g.finish(name, smooth=30, pivot=h0, axis=axis, angle=-open_angle, recalc=True)


def belly(x, y):
    """The underside's height at (x, y): the fuselage's or the wing's, whichever is lower."""
    zs = [fuse_z(y, x, False)] if abs(x) < fuse_row(y)[1] else []
    if abs(x) <= W_X1 and wing_le(abs(x)) < CG_D - y < wing_te(abs(x)):
        zs.append(wing_z(x, y, False))
    return min(zs) if zs else fuse_z(y, x, False)


def gear():
    # Nose: the leg on its trunnion, its forward drag stay, the taxi, take-off and turn-off lights.
    pivot, axle, stowed = nose_points()
    ax, ang = stow(pivot, axle, stowed)
    along = (pivot - axle).normalized()
    low = axle + along * 1.05
    g = Geo()
    tube(g, [pivot + V((-0.36, 0, 0)), pivot + V((0.36, 0, 0))], 0.09, "strut", n=12)
    tube(g, [pivot, low], 0.135, "strut", n=16)
    lathe(g, low + along * 0.16, -along, [(0.0, 0.0), (0.17, 0.0), (0.17, 0.18), (0.0, 0.18)], "strut", n=16)
    knee = pivot.lerp(low, 0.45)
    brace_top = pivot + V((0, 0.75, 0.30))
    tube(g, [knee + V((0, 0.10, 0)), brace_top], 0.055, "strut", n=10)
    tube(g, [brace_top + V((-0.18, 0, 0)), brace_top + V((0.18, 0, 0))], 0.05, "strut", n=8)
    for x in (-0.11, 0.11):
        g.box(low + along * 0.42 + V((x, 0.16, 0)), (0.07, 0.05, 0.06), "strut")
        g.box(low + along * 0.42 + V((x, 0.212, 0)), (0.055, 0.004, 0.045), "landing")
    for x in (-0.05, 0.05):
        tube(g, [pivot + V((x, -0.14, 0)) - along * 0.05, low + V((x, -0.14, 0))], 0.012, "steel", n=5)
    g.finish("nose leg", pivot=pivot, axis=ax, angle=ang)

    down = (axle - pivot).normalized()
    g = Geo()
    tube(g, [low + along * 0.12, axle], 0.10, "chrome", n=14)
    g.box(axle + along * 0.06, (0.11, 0.09, 0.10), "strut")
    tube(g, [axle + V((-NOSE_TRACK - NOSE_HW, 0, 0)), axle + V((NOSE_TRACK + NOSE_HW, 0, 0))], 0.055, "strut")
    scissors(g, low + V((0, -0.12, 0)), axle + along * 0.10 + V((0, -0.09, 0)), V((0, -0.26, 0)))
    g.finish("nose fork", pivot=axle, axis=down, parent="nose leg")
    g = Geo()
    for x in (-NOSE_TRACK, NOSE_TRACK):
        wheel(g, axle + V((x, 0, 0)), NOSE_R, NOSE_HW, NOSE_RIM)
    g.finish("nose wheel", pivot=axle, axis=V((1, 0, 0)), parent="nose fork")

    # Mains.
    for s, side in ((1, "right"), (-1, "left")):
        pivot, axle, stowed, ax = main_points(s)
        ang = MAIN_SWING
        along = (pivot - axle).normalized()
        low = axle + along * 1.55
        unstow = Matrix.Translation(pivot) @ Matrix.Rotation(-ang, 4, ax) @ Matrix.Translation(-pivot)
        g = Geo()
        tube(g, [pivot + V((0, 0.55, 0)), pivot + V((0, -0.55, 0))], 0.14, "strut", n=12)
        tube(g, [pivot - along * 0.1, low], 0.19, "strut", n=18)
        lathe(g, low + along * 0.20, -along, [(0.0, 0.0), (0.26, 0.0), (0.26, 0.22), (0.0, 0.22)], "strut", n=18)
        for t in (0.25, 0.55, 0.8):
            p = pivot.lerp(low, t)
            lathe(g, p, -along, [(0.195, -0.03), (0.225, -0.02), (0.225, 0.02), (0.195, 0.03)], "strut", n=18, caps=(False, False))
        # The double side stay (forward and aft) up and inboard to the wing's gear beam, and the lock stays.
        mid = pivot.lerp(low, 0.42)
        for dy in (1.0, -1.0):
            top = pivot + V((0.0, dy * 1.05, 0.02))
            tube(g, [mid + V((0, dy * 0.18, 0)), top], 0.07, "strut", n=10)
            tube(g, [mid.lerp(top, 0.55), pivot.lerp(mid, 0.25) + V((0, dy * 0.12, 0))], 0.035, "steel", n=8)
        for y in (-0.08, 0.08):
            tube(g, [pivot + V((0.20 * s, y, -0.12)), low + V((0.20 * s, y, 0.12))], 0.014, "steel", n=5)
        # The leg's door: the wing's (and the belly fairing's) lower skin over its slot, laid out shut and swung down with the leg.
        x0, x1, d0, d1 = LEG_SLOT
        for v in skin_patch(g, s, MAIN_BAY[1] + 0.01, x1 - 0.01, Y(d0 + 0.01), Y(d1 - 0.01), lambda x, y: belly(x, y), 0.005, 0.03, 14, 4):
            v.co = unstow @ v.co
        g.finish(side + " main leg", pivot=pivot, axis=ax, angle=ang)

        # The oleo's sliding tube, carrying the bogie: it rides up the leg as the oleo compresses.
        g = Geo()
        tube(g, [low + along * 0.15, axle + along * 0.12], 0.16, "chrome", n=16)
        g.box(axle + along * 0.08, (0.16, 0.20, 0.14), "strut")
        scissors(g, low + V((0, 0.20, 0)), axle + along * 0.22 + V((0, 0.18, 0)), V((0, 0.40, 0)))
        # The pitch trimmer from the oleo down to the bogie's aft end.
        tube(g, [low + along * 0.10 + V((0, -0.22, 0)), axle + V((0, -0.85, 0.10))], 0.045, "steel", n=8)
        g.finish(side + " main oleo", pivot=axle, axis=along, parent=side + " main leg")
        # The bogie: its beam, the two axles, the brakes.
        g = Geo()
        tube(g, [axle + V((0, BOGIE_D + 0.22, 0)), axle + V((0, -BOGIE_D - 0.22, 0))], 0.15, "strut", n=14)
        for dy in (BOGIE_D, -BOGIE_D):
            a = axle + V((0, dy, 0))
            tube(g, [a + V((-BOGIE_X - MAIN_HW * 0.6, 0, 0)), a + V((BOGIE_X + MAIN_HW * 0.6, 0, 0))], 0.075, "steel", n=12)
            for k in (-1, 1):
                lathe(g, a + V((k * (BOGIE_X - MAIN_HW * 0.80), 0, 0)), V((k, 0, 0)), [(0.0, 0.0), (MAIN_R * MAIN_RIM * 0.92, 0.0), (MAIN_R * MAIN_RIM * 0.92, MAIN_HW * 1.5), (0.0, MAIN_HW * 1.5)], "steel", n=18)
            lathe(g, a + V((0, 0, 0)), V((1, 0, 0)), [(0.11, -0.30), (0.11, 0.30)], "strut", n=10, caps=(False, False))
        g.finish(side + " main bogie", pivot=axle, axis=V((1, 0, 0)), angle=BOGIE_TILT, parent=side + " main oleo")
        for name, dy in (("front", BOGIE_D), ("rear", -BOGIE_D)):
            g = Geo()
            a = axle + V((0, dy, 0))
            for k in (-1, 1):
                wheel(g, a + V((k * BOGIE_X, 0, 0)), MAIN_R, MAIN_HW, MAIN_RIM)
            g.finish(f"{side} main {name} wheels", pivot=a, axis=V((1, 0, 0)), parent=side + " main bogie")
        print(f"{side} main gear: leg {(axle - pivot).length:.2f} m, swings {math.degrees(ang):.0f} deg, bogie stowed at {tuple(round(c, 2) for c in stowed)} (d {CG_D - stowed.y:.2f} h {stowed.z + CG_H:.2f})")
    p, a, st = nose_points()
    print(f"nose gear: leg {(a - p).length:.2f} m, swings {math.degrees(stow(p, a, st)[1]):.0f} deg, axle stowed at d {CG_D - st.y:.2f} h {st.z + CG_H:.2f}")


# The nose well's doors are split where the leg comes out of it: the forward
# pair (over the wheels' way in and out, 2.5 m long, opening 62 degrees) is
# shut again once the gear is down; the aft pair, either side of the strut
# (2.0 m, 70 degrees), is linked to the leg and stays open while it is down
# (the AC, 2-9-0 and fig. 991-131). The main bays' doors, hinged by the keel
# and opening 81 degrees, are shut except while the gear moves.
NOSE_DOOR_SPLIT = 4.05


def doors():
    d0, d1, hw, _ = NOSE_WELL
    bx0, bx1, by0, by1, _ = MAIN_BAY
    gap = 0.010
    for s, side in ((1, "right"), (-1, "left")):
        patch_door(side + " nose gear door", s, gap, hw - gap, Y(d0 + gap), Y(NOSE_DOOR_SPLIT - gap), hw, math.radians(84), lambda x, y: fuse_z(y, x, False), ny=14, brackets=(0.45, 0.9))
        patch_door(side + " aft nose gear door", s, gap, hw - gap, Y(NOSE_DOOR_SPLIT + gap), Y(d1 - gap), hw, math.radians(86), lambda x, y: fuse_z(y, x, False), ny=8)
        patch_door(side + " main gear door", s, bx0 + gap, bx1 - gap, Y(by0 + gap), Y(by1 - gap), bx0, math.radians(81), belly, nx=14, ny=12)


def gear_local(obs, n, g):
    """How far a piece is turned out of its modelled pose (gear down, doors
    open) at gear position g (0 up, 1 down), as `anim` in
    src/aircraft/a350/mod.rs moves it in the air: the legs over 0.15..0.85,
    the nose well's forward doors and the main bays' doors open only while
    the gear moves, the nose well's aft doors open while it is down; the
    bogies tilted in the air, levelled before they fold."""
    o = obs[n]
    a = o.get("angle", 0.0)
    if abs(a) < 1e-6:
        return Matrix.Identity(4)
    if n.endswith(" leg"):
        a *= 1 - smoothstep(0.15, 0.85, g)
    elif n.endswith("aft nose gear door"):
        a *= 1 - smoothstep(0.0, 0.15, g)
    elif n.endswith("nose gear door"):
        a *= 1 - smoothstep(0.0, 0.15, g) * (1 - smoothstep(0.88, 1.0, g))
    elif n.endswith("main gear door"):
        a *= 1 - smoothstep(0.0, 0.15, g) * (1 - smoothstep(0.88, 1.0, g))
    elif n.endswith(" bogie"):
        a *= smoothstep(0.86, 0.98, g)
    else:
        return Matrix.Identity(4)
    p = V(o["pivot"])
    return Matrix.Translation(p) @ Matrix.Rotation(a, 4, V(o["axis"])) @ Matrix.Translation(-p)


def gear_world(obs, n, g):
    """gear_local with what the piece hangs from (its "parent")."""
    par = obs[n].get("parent")
    return (gear_world(obs, par, g) if par else Matrix.Identity(4)) @ gear_local(obs, n, g)


def check_gear():
    """Sweep the gear from up to down (as Rust `anim` moves it: the legs over
    0.15..0.85) and report any nose gear vertex inside the fuselage's skin but
    outside its well, any vertex of the stowed gear left outside the skin
    (the fuselage's or the wing's), and any door meeting the gear."""
    obs = {o.name: o for o in COLL.all_objects}

    def world(n, g):
        return gear_world(obs, n, g)

    def in_well(p):
        d0, d1, hw, roof = NOSE_WELL
        return abs(p.x) < hw + 0.01 and Y(d1) < p.y < Y(d0) and p.z < Z(roof)

    gear = [n for n in obs if "door" not in n and any(k in n for k in ("leg", "oleo", "wheel", "fork", "bogie"))]
    bad = 0
    for k in range(21):
        g = k / 20
        for n in gear:
            m = world(n, g) @ obs[n].matrix_world
            worst, at, w = 0.0, None, None
            for v in obs[n].data.vertices:
                p = m @ v.co
                d = fuse_depth(p)
                e = 0.0
                if "main" in n:
                    if g == 0.0 and d < -0.01 and not in_wing(p, -0.01):
                        # (measured out from the fuselage's axis: fuse_depth is
                        # poor at the sides, where the wing's root meets them)
                        c = fuse_axis(p.y)
                        rd = (to_skin(p) - c).length - (p - c).length
                        if rd < -0.01:
                            e = -rd
                else:
                    if d > 0.0 and not in_well(p):
                        e = 1.0
                    if g == 0.0 and d < 0.03:
                        e = max(e, 0.03 - d)
                if e > worst:
                    worst, at, w = e, v.co, p
            if worst > 0.005:
                bad += 1
                what = "out of its well" if worst >= 1.0 else f"{worst * 100:.0f} cm outside the skin"
                print(f"  gear check: {n} at gear {g:.2f}: {what} (vertex at d {CG_D - w.y:.2f} h {w.z + CG_H:.2f} x {w.x:.2f})")
    print("gear check:", "clear of the skin all the way up and down" if not bad else f"{bad} clashes")
    from mathutils.bvhtree import BVHTree

    def tree(n, g):
        m = world(n, g) @ obs[n].matrix_world
        me = obs[n].data
        return BVHTree.FromPolygons([m @ v.co for v in me.vertices], [list(f.vertices) for f in me.polygons])

    pairs = [(d, n) for d in obs if "gear door" in d for n in gear if ("nose" in d) == ("nose" in n) and (d.split()[0] == n.split()[0] or "nose" in d)]
    hits = 0
    for k in range(41):
        g = k / 40
        for d, n in pairs:
            if tree(d, g).overlap(tree(n, g)):
                hits += 1
                print(f"  door check: {d} meets {n} at gear {g:.3f}")
    print("door check:", "the doors clear the gear all the way up and down" if not hits else f"{hits} clashes")
    return bad + hits



# ---------------------------------------------------------------- export
# Every piece the game looks for (PIECES in src/aircraft/a350/mod.rs); other objects are ignored.
SIDE_PIECES = ["wing", "droop nose"] + [f"slat {k}" for k in range(1, 7)] + ["inboard flap", "outboard flap", "inboard aileron", "outboard aileron", "droop panel"] + [f"spoiler {k}" for k in range(1, 8)] + [
    "nav light", "landing light", "nacelle", "fan", "reverser", "main leg", "main oleo", "main bogie", "main front wheels", "main rear wheels", "nose gear door", "aft nose gear door", "main gear door"]
EXPECTED = ["radome", "nose section", "windshield", "windshield frame", "fuselage", "door 1L", "cabin windows", "tail cone", "tail light", "fin", "rudder", "stabiliser", "left elevator", "right elevator", "nose leg", "nose fork", "nose wheel"] + [
    f"{s} {n}" for s in ("left", "right") for n in SIDE_PIECES]



def game_mat(m):
    """Which game material a Blender material is: its "game" property, its a350_ name, or else the skin."""
    if m is None:
        return "skin"
    name = m.get("game") or (m.name[5:].split(".")[0] if m.name.startswith("a350_") else None)
    return name if name in MATS else "skin"


def livery_uvs():
    from importlib.util import spec_from_file_location, module_from_spec
    spec = spec_from_file_location("a350_layout", os.path.join(os.path.dirname(__file__), "a350_art", "layout.py"))
    layout = module_from_spec(spec)
    spec.loader.exec_module(layout)
    for ob in COLL.all_objects:
        if ob.name not in EXPECTED or ob.type != "MESH":
            continue
        mesh = ob.data
        layer = mesh.uv_layers.get("Airline paint")
        if layer is not None and "--rebuild-uvs" not in sys.argv:
            continue
        if layer is None:
            layer = mesh.uv_layers.new(name="Airline paint")
        world = ob.matrix_world
        normal = world.to_3x3().inverted().transposed()
        for face in mesh.polygons:
            right = (world @ face.center).x > 0
            underside = (normal @ face.normal).z < 0
            for k in face.loop_indices:
                pos = world @ mesh.vertices[mesh.loops[k].vertex_index].co
                layer.data[k].uv = layout.coordinates(ob.name, pos, right, underside)


def export(path):
    livery_uvs()
    out = bytearray(b"FFAC")
    obs = [o for o in COLL.all_objects if o.type == "MESH" and o.name in EXPECTED]
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"a350 export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
    deps = bpy.context.evaluated_depsgraph_get()
    out += struct.pack("<II", 2, len(obs))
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
        volume = 0.0
        for tri in me.loop_triangles:
            mat = game_mat(me.materials[tri.material_index] if tri.material_index < len(me.materials) else None)
            gid, pat, col, extra = MATS[mat]
            a, b, c = (mw @ me.vertices[i].co for i in tri.vertices)
            volume += a.dot(b.cross(c)) / 6
            for k in range(3):
                vi = tri.vertices[k]
                n = (nm @ V(tri.split_normals[k])).normalized()
                uv = tuple(me.uv_layers["Airline paint"].data[tri.loops[k]].uv) if mat == "skin" else (0.0, 1.0)
                key = (vi, uv, round(n.x, 3), round(n.y, 3), round(n.z, 3), mat)
                if key not in idx:
                    p = mw @ me.vertices[vi].co
                    idx[key] = len(verts)
                    verts.append((*game(p), *game(n), *col, float(gid), float(pat), 0.3, float(extra), uv[0], 1 - uv[1]))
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
        # (The signed volume: negative for a closed piece wound inside out.)
        print(f"  {ob.name}: {len(verts)} vertices, {len(index) // 3} triangles, volume {volume:.3f}")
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
    cam_data.clip_end = 2000.0
    cam_data.clip_start = 0.05
    return cam, cam_data


def turn(o, f):
    """Pose a flap, slat, spoiler, reverser or door at fraction f of its travel."""
    p = V(o["pivot"])
    if "reverser" in o.name or o.name == "door 1L":
        o.matrix_world = Matrix.Translation(V(o["axis"]) * o["angle"] * f)
    else:
        o.matrix_world = Matrix.Translation(p) @ Matrix.Rotation(o["angle"] * f, 4, V(o["axis"])) @ Matrix.Translation(-p)


def render_previews(outdir, only=None):
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "MATERIAL"
    sc.display.shading.show_cavity = True
    sc.render.resolution_x, sc.render.resolution_y = 1280, 800
    sc.render.film_transparent = False
    cam, cam_data = camera()
    T = V((0, 0, 1.0))
    views = (("three_quarter", V((58, 72, 24)), 50, V((0, 0, 0))), ("side", V((-125, -2.0, 2.0)), 50, V((0, -2.0, 1.5))), ("top", V((0.01, -2.0, 165)), 50, V((0, -2.0, 0))),
             ("front", V((0.01, 100, 1.5)), 45, V((0, 0, 1.0))), ("rear_low", V((-38, -62, -6)), 50, T), ("rear", V((22, -62, 10)), 55, V((0, -24, 2.0))),
             ("engines", V((24, -10, -0.5)), 45, V((10.5, 5.5, -2.0))), ("engine_front", V((18, 24, -2.0)), 45, V((10.5, 7.0, -2.2))),
             ("cockpit", V((-10, 42, 2.8)), 45, V((0, 28.0, 1.0))), ("cockpit_side", V((-14, 28.0, 1.5)), 45, V((0, 28.0, 1.2))), ("nose_front", V((-3.0, 46, 1.4)), 50, V((0, 28.5, 1.0))),
             ("under", V((32, 32, -20)), 50, V((0, 0, -2.0))), ("gear", V((16, 5, -3.2)), 45, V((3.0, -2.4, -3.6))), ("nose_gear", V((-8, 33, -3.2)), 45, V((0, 26.3, -3.4))),
             ("wing", V((32, 4, 15)), 45, V((16, -6, 1.0))), ("tail", V((-24, -52, 6)), 50, V((0, -30, 4.0))), ("winglet", V((44, -4, 7)), 45, V((31, -13, 3.0))))

    def shoot(name, eye, lens, look):
        if only and name not in only:
            return
        cam.location = eye
        cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
        cam_data.lens = lens
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)

    obs = {o.name: o for o in COLL.all_objects}

    def pose_gear(g):
        # (children follow their parents by parenting only in the game: here, by hand)
        for o in obs.values():
            if o.name in EXPECTED and (o.get("parent") or "gear door" in o.name or o.name.endswith(" leg")):
                o.matrix_world = gear_world(obs, o.name, g)

    # The gear down as it is in flight and on the ground: the nose well's forward doors shut.
    pose_gear(1.0)
    for v in views:
        shoot(*v)
    # The gear on its way up (and down: the same poses).
    for g in (0.92, 0.75, 0.5, 0.25, 0.08):
        pose_gear(g)
        shoot(f"gear_cycle_{round(g * 100):02d}", V((16, 5, -3.2)), 45, V((3.0, -2.4, -3.6)))
        shoot(f"gear_front_{round(g * 100):02d}", V((0.01, 40, -3.0)), 50, V((0, -2.4, -2.5)))
        shoot(f"nose_cycle_{round(g * 100):02d}", V((-8, 33, -3.2)), 45, V((0, 26.3, -3.4)))
        # (the right main leg and its side stays close up, from ahead, outboard and below)
        shoot(f"main_close_{round(g * 100):02d}", V((9.0, 6.0, -5.0)), 30, V((4.0, -2.0, -1.0)))
    pose_gear(1.0)
    # Configured to land: flaps full, slats out, spoilers up, reversers out, the door open.
    moved = [o for o in obs.values() if any(k in o.name for k in ("flap", "spoiler", "droop", "slat", "reverser", "door 1L"))]
    for o in moved:
        turn(o, 1.0)
    shoot("landing", V((44, -6, 16)), 40, V((13, -6, -0.5)))
    shoot("landing_low", V((30, 16, -4)), 40, V((13, -4, -1.0)))
    shoot("landing_side", V((-60, -6, -1.0)), 50, V((-14, -5, -0.5)))
    shoot("door_open", V((-16, 30, 1.0)), 45, V((-2.5, 24.0, 1.0)))
    shoot("reverser", V((22, -14, 0.0)), 45, V((10.5, 3.5, -2.0)))
    for o in moved:
        o.matrix_world = Matrix.Identity(4)
    pose_gear(0.0)
    shoot("gear_up_under", V((32, 32, -20)), 50, V((0, 0, -2.0)))
    shoot("gear_up_side", V((-125, -2.0, -2.0)), 50, V((0, -2.0, 1.5)))
    for o in obs.values():
        o.matrix_world = Matrix.Identity(4)


def render_eye(outdir):
    """What the captain's eye sees of the exterior through the six windows
    (no flight deck inside: only the airframe, the glass hidden)."""
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "MATERIAL"
    sc.display.shading.show_backface_culling = False
    sc.render.resolution_x, sc.render.resolution_y = 1280, 800
    cam, cam_data = camera()
    eye = P(-0.53, 3.04, 6.27)
    glass = bpy.data.objects.get("windshield")
    if glass:
        glass.hide_render = True
    for name, yaw, pitch in (("eye_ahead", 0, -8), ("eye_left", -70, -5), ("eye_right", 55, -5), ("eye_up", 0, 25), ("eye_down", 0, -25)):
        d = V((math.sin(math.radians(yaw)) * math.cos(math.radians(pitch)), math.cos(math.radians(yaw)) * math.cos(math.radians(pitch)), math.sin(math.radians(pitch))))
        cam.location = eye
        cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
        cam_data.lens = 14
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)
    if glass:
        glass.hide_render = False


def render_still(path):
    """An unpainted clay still, 680 x 392, on a clear background (the start
    screen's painted one is a350_still.py's)."""
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "MATERIAL"
    sc.display.shading.show_cavity = True
    sc.render.film_transparent = True
    sc.render.resolution_x, sc.render.resolution_y = 680, 392
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    cam, cam_data = camera()
    eye, look = V((64, 56, 15.0)), V((-1.0, -5.0, 0.6))
    cam.location = eye
    cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
    cam_data.lens = 38
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)


# The paint is projected straight down, straight up and from each side: these
# are the rectangles (m) those pictures cover. src/aircraft/a350/mod.rs (its
# `Paint`) must be given the same numbers.
GUIDE_SPAN = 66.0   # across the top and bottom views (the 64.75 m span); up the side views
GUIDE_LEN = 68.4    # fore and aft in all of them (the 66.80 m length)
GUIDE_Y = Y(33.4)   # station at the middle of the pictures
GUIDE_Z = Z(8.6)    # height at the middle of the side views
GUIDE_PX = 2200     # pixels fore and aft: 31 mm each
GUIDE_EYE = 200.0   # how far off the cameras stand
# Two more side views see only the body and what is close to it (the wing's
# and the tailplane's roots and their fillets): seen whole from a side, the
# outer wing, the nacelles and the outer tailplane stand in front of the
# fuselage, and the fillets and the skin behind them, which face sideways too,
# would take their paint. Their reach out from the centreline at a station
# d (m): past the wing root's fillet (WR_X) along the cabin, then in with the
# tail cone to past the tailplane's (STAB_FILLET_X). plane.wgsl
# (`a350_body_x`) uses the same numbers to pick these pictures.
BODY_X0, BODY_X1, BODY_D0, BODY_D1 = 3.8, 2.3, 48.0, 58.0


def body_x(d):
    return BODY_X0 + (BODY_X1 - BODY_X0) * min(max((d - BODY_D0) / (BODY_D1 - BODY_D0), 0.0), 1.0)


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
    hidden = [o for o in COLL.all_objects if o.name not in EXPECTED or any(k in o.name for k in ("leg", "wheel", "fork", "oleo", "bogie", "gear door", "light", " fan"))]
    for o in hidden:
        o.hide_render = True
    cam, cam_data = camera()
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = GUIDE_LEN
    short = round(GUIDE_PX * GUIDE_SPAN / GUIDE_LEN)
    # (The left side is seen nose to the left, the right side nose to the right.)
    views = (("top", V((0, GUIDE_Y, GUIDE_EYE)), V((0, 0, -1)), V((0, 1, 0)), (short, GUIDE_PX)),
             ("bottom", V((0, GUIDE_Y, -GUIDE_EYE)), V((0, 0, 1)), V((0, 1, 0)), (short, GUIDE_PX)),
             ("side", V((-GUIDE_EYE, GUIDE_Y, GUIDE_Z)), V((1, 0, 0)), V((0, 0, 1)), (GUIDE_PX, short)),
             ("right", V((GUIDE_EYE, GUIDE_Y, GUIDE_Z)), V((-1, 0, 0)), V((0, 0, 1)), (GUIDE_PX, short)))
    views += tuple((name + "_body", *rest) for name, *rest in views[2:])
    for name, eye, look, up, (w, h) in views:
        cam.location = eye
        right = look.cross(up)
        cam.rotation_euler = Matrix((right, up, -look)).transposed().to_euler()
        sc.render.resolution_x, sc.render.resolution_y = w, h
        # (The body views' own guide: what lies within BODY_X0 of the centreline.
        # Their masks are made from the geometry pass, which follows body_x.)
        cam_data.clip_start = GUIDE_EYE - BODY_X0 if name.endswith("_body") else 0.05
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
    cam_data.clip_start = 0.05
    geometry_pass(outdir, views)
    for o in hidden:
        o.hide_render = o.name not in EXPECTED



def geometry_pass(outdir, views):
    """What each pixel of a guide is a picture of, for a paint script that
    paints by where on the aircraft a pixel is (as assets/blender/f4_paint.py):
    <view>_geo.npz with, for each pixel, the point of the model seen there
    (`depth`: its height seen from above or below, its x seen from a side, NaN
    off the model; the picture's own grid gives the rest), the surface's normal
    (`nrm`), and which piece and material it is (`piece`, `mat`: indices into
    `pieces` and `mats`). Rays are cast through the pixel centres of the renders above;
    a body view's pass through what lies farther out than body_x."""
    import numpy as np
    from mathutils.bvhtree import BVHTree
    deps = bpy.context.evaluated_depsgraph_get()
    obs = sorted((o for o in COLL.all_objects if o.type == "MESH" and not o.hide_render and o.name in EXPECTED), key=lambda o: o.name)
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
        body = name.endswith("_body")
        pos = np.full((h, w, 3), np.nan, np.float32)
        nrm = np.zeros((h, w, 3), np.int8)
        piece = np.full((h, w), 255, np.uint8)
        mat = np.full((h, w), 255, np.uint8)
        for j in range(h):
            row = eye + up * ((h / 2 - j - 0.5) * step)
            for i in range(w):
                hit, n, f, _ = tree.ray_cast(row + right * ((i + 0.5 - w / 2) * step), look)
                # (A body view's ray, passing through something cut off at
                # body_x and meeting the body's skin inside it, sees a point
                # nothing in the game shows: the cut-off part's own surfaces
                # near it take their paint from there, so it is taken as that part.)
                inside = None
                while body and hit is not None and abs(hit.x) > body_x(CG_D - hit.y):
                    inside = owner[f] if n.dot(look) < 0 else None
                    hit, n, f, _ = tree.ray_cast(hit + look * 1e-3, look)
                if hit is not None:
                    entering = n.dot(look) < 0
                    if not entering:
                        n = -n
                    pos[j, i] = hit
                    nrm[j, i] = (round(n.x * 127), round(n.y * 127), round(n.z * 127))
                    piece[j, i], mat[j, i] = inside if inside is not None and entering and inside[0] != owner[f][0] else owner[f]
        np.savez_compressed(os.path.join(outdir, name + "_geo.npz"), depth=pos[..., 2 if abs(look.z) > 0.5 else 0].astype(np.float16), nrm=nrm, piece=piece, mat=mat, pieces=np.array([o.name for o in obs]), mats=np.array(mats))
        print(f"  {name}: geometry pass, {int((piece < 255).sum())} pixels on the model")




def main():
    global COLL, CUTS
    if EXPORT_ONLY:
        # Export the .blend that is open, edits and all, without rebuilding anything.
        COLL = bpy.data.collections.get("A350")
        if COLL is None:
            raise SystemExit("a350 export: no 'A350' collection in this file (open assets/blender/a350.blend)")
        export(os.path.join(ASSETS, "a350.bin.gz"))
        check_gear()
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("A350")
        bpy.context.scene.collection.children.link(COLL)
        CUTS = bpy.data.collections.new("A350 cutters")
        bpy.context.scene.collection.children.link(CUTS)
        CUTS.hide_render = True
        make_materials()
        fuselage()
        wings()
        nacelles()
        tail()
        gear()
        doors()
        for o in list(COLL.objects):
            if o.name not in EXPECTED:
                bpy.data.objects.remove(o, do_unlink=True)
        os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0  # no a350.blend1 beside it
        if not NO_SAVE:
            export(os.path.join(ASSETS, "a350.bin.gz"))
        check_gear()
        if not NO_SAVE:
            bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "a350.blend"))
    if RENDER:
        render_previews(RENDER, ONLY)
    if EYE_DIR:
        render_eye(EYE_DIR)
    if STILL:
        render_still(STILL)
    if GUIDES:
        render_guides(GUIDES)


main()
