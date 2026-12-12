# The Airbus A320neo (A320-251N, two CFM LEAP-1A26, sharklets) for FableFlight,
# built procedurally in Blender: the airframe and everything that moves on it,
# the flight deck and the whole passenger cabin.
#
#   blender -b --factory-startup --python assets/blender/a320.py -- <repo>/assets [--render <dir>] [--only <view,...>] [--no-save]
#
# Built the way the A350 is (assets/blender/a350.py, whose mesh toolkit this
# file carries): lofted sections, one object per piece that moves or breaks off
# on its own, saved as assets/blender/a320.blend and exported to
# assets/a320.bin.gz, which src/aircraft/a320 loads. To keep edits made by hand
# in the .blend, export it as it stands:
#
#   blender -b assets/blender/a320.blend --python assets/blender/a320.py -- <repo>/assets --export-only
#
# The game finds pieces by name (EXPECTED); each carries its hinge (custom
# properties "pivot", "axis", "angle"). How they move is set in Rust by name.
# The flight deck's printed legends are objects named "label|<style>|<text>",
# which Rust turns into the shader's legend strings; its screens are quads of
# the "scr<n>" materials (n: the display number in deck350.wgsl).
#
# Sources: Airbus, A320 Aircraft Characteristics - Airport and Maintenance
# Planning, rev. Jul 01/26 (the "AC"):
# https://mediaassets.airbus.com/pm_38_916_916266-iujedqawwy.pdf?fileName=aca32001-jul-2026-2.pdf
# Its dimensioned drawings give the overall figures (37.57 m long, span 35.80
# m, fuselage 3.95 x 4.14 m, wheelbase 12.64 m, track 7.59 m, tailplane 12.45
# m, engines 5.75 m out, lips 11.14 m aft of the nose, sharklets, doors, gear
# legs, tyres 46x17R20 and 30x8.8R15, the pilot's eye 2.41 m aft of the nose,
# 4.56 m up and 0.53 m out); outlines were traced off its scaled vector
# drawings of the A320neo (about +-2 cm). UK CAA TCDS UK.TC.E.00073: LEAP-1A
# size and N1. Sections, incidence, dihedral, twist, the cabin's and the
# flight deck's inside are estimates from photographs unless docs/a320-airframe.md
# says otherwise.
#
# Drawing positions are `d` (m aft of the radome's tip) and `h` (m above the
# ground at rest). Blender's frame: +X right, +Y forward, +Z up, origin at the
# reference centre of gravity (d = CG_D, h = CG_H).

import bpy, bmesh, math, struct, gzip, sys, os
from mathutils import Vector as V, Matrix

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ASSETS = os.path.abspath(argv[0]) if argv else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RENDER = argv[argv.index("--render") + 1] if "--render" in argv else None
EXPORT_ONLY = "--export-only" in argv
EYE_DIR = argv[argv.index("--eye") + 1] if "--eye" in argv else None
ONLY = argv[argv.index("--only") + 1].split(",") if "--only" in argv else None
NO_SAVE = "--no-save" in argv   # (a trial build: no export, no .blend)
PARTS = argv[argv.index("--parts") + 1].split(",") if "--parts" in argv else None   # (only these steps: a trial)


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
WHITE = (0.80, 0.80, 0.78)
NAVY = (0.010, 0.030, 0.085)
CORAL = (0.72, 0.13, 0.055)
MATS = {
    "skin": (0, 17, WHITE, 0),
    "navy": (0, 17, NAVY, 0),
    "coral": (0, 17, CORAL, 0),
    "grey": (0, 17, (0.42, 0.44, 0.46), 0),        # the wing's and the belly's light grey
    "seam": (10, 0, (0.10, 0.10, 0.11), 0),        # door and panel outlines
    "lip": (2, 0, (0.72, 0.73, 0.75), 0),
    "inlet": (10, 0, (0.16, 0.16, 0.17), 0),
    "fan": (3, 0, (0.22, 0.23, 0.25), 0),
    "spinner": (10, 0, (0.03, 0.03, 0.032), 0),
    "swirl": (0, 0, (0.75, 0.75, 0.73), 0),
    "cascade": (10, 0, (0.02, 0.02, 0.022), 0),
    "core": (2, 0, (0.46, 0.47, 0.48), 0),
    "exhaust": (11, 0, (0.34, 0.32, 0.30), 0),
    "nozzle_in": (11, 0, (0.07, 0.065, 0.06), 1),
    "window lip": (10, 0, (0.20, 0.21, 0.22), 0),
    "glass": (7, 0, (0.10, 0.10, 0.10), 0),
    "frame": (10, 0, (0.03, 0.03, 0.032), 0),
    "strut": (0, 0, (0.74, 0.75, 0.75), 0),
    "door_in": (15, 0, (0.60, 0.61, 0.60), 0),
    "well": (15, 0, (0.50, 0.53, 0.50), 0),
    "chrome": (3, 0, (0.85, 0.86, 0.88), 1),
    "steel": (3, 0, (0.32, 0.32, 0.33), 0),
    "brake": (3, 0, (0.10, 0.10, 0.105), 0),
    "pipe": (10, 0, (0.03, 0.03, 0.03), 0),
    "rubber": (4, 0, (0.018, 0.018, 0.02), 0),
    "hub": (2, 0, (0.66, 0.67, 0.68), 0),
    "nav_red": (8, 0, (1.0, 0.06, 0.05), 0),
    "nav_green": (8, 0, (0.05, 1.0, 0.25), 1),
    "tail_white": (8, 0, (1.0, 1.0, 1.0), 2),
    "strobe": (8, 0, (1.0, 1.0, 1.0), 3),
    "beacon": (8, 0, (1.0, 0.10, 0.06), 4),
    "landing": (8, 0, (1.0, 1.0, 0.95), 5),
    "gear_dn": (8, 0, (0.1, 1.0, 0.25), 6),
    "gear_up": (8, 0, (1.0, 0.08, 0.04), 7),
    "cut": (10, 0, (1.0, 0.0, 1.0), 0),
    # the flight deck
    "panel": (5, 10, (0.135, 0.165, 0.190), 0),    # Airbus's blue-grey panels
    "panel_dk": (5, 10, (0.060, 0.072, 0.086), 0),
    "plate": (5, 10, (0.165, 0.197, 0.224), 0),    # the integrally lit plates on them
    "glare": (6, 0, (0.020, 0.021, 0.024), 0),
    "bezel": (5, 10, (0.028, 0.031, 0.036), 0),
    "mask": (5, 0, (0.008, 0.008, 0.009), 0),
    "key": (5, 0, (0.030, 0.034, 0.041), 0),
    "knob": (5, 0, (0.42, 0.44, 0.46), 0),
    "knob_dk": (5, 0, (0.05, 0.055, 0.06), 0),
    "handle": (5, 0, (0.022, 0.022, 0.024), 0),
    "white": (5, 0, (0.70, 0.70, 0.68), 0),
    "red": (0, 0, (0.45, 0.025, 0.02), 0),
    "yellow": (0, 0, (0.62, 0.42, 0.03), 0),
    "green": (0, 0, (0.04, 0.30, 0.10), 0),
    "lining": (15, 18, (0.36, 0.385, 0.40), 0),
    "lining_dk": (15, 18, (0.20, 0.225, 0.245), 0),
    "trim": (5, 0, (0.28, 0.30, 0.32), 0),
    "seal": (4, 0, (0.02, 0.02, 0.022), 0),
    "floor": (6, 9, (0.040, 0.042, 0.048), 0),
    "crew_fab": (6, 8, (0.030, 0.042, 0.075), 0),
    "fleece": (6, 15, (0.11, 0.12, 0.14), 0),
    "crew_shell": (5, 0, (0.27, 0.30, 0.33), 0),
    "belt": (6, 20, (0.05, 0.055, 0.07), 0),
    "screw": (12, 0, (0.26, 0.28, 0.31), 0),
    # the cabin
    "cabin": (15, 0, (0.60, 0.595, 0.57), 0),      # sidewalls, ceiling
    "cabin_dk": (15, 0, (0.44, 0.45, 0.46), 0),
    "bin": (15, 0, (0.64, 0.635, 0.61), 0),
    "carpet": (6, 9, (0.030, 0.036, 0.062), 0),
    "aisle": (6, 9, (0.050, 0.056, 0.085), 0),
    "vinyl": (5, 0, (0.22, 0.225, 0.23), 0),
    "seat": (6, 0, (0.020, 0.034, 0.080), 0),      # dark blue leatherette
    "seat_hi": (6, 0, (0.60, 0.11, 0.045), 0),     # the headrests' coral covers
    "seat_shell": (5, 0, (0.20, 0.21, 0.23), 0),
    "seat_frame": (2, 0, (0.45, 0.46, 0.47), 0),
    "tray": (5, 0, (0.42, 0.43, 0.44), 0),
    "pocket": (6, 0, (0.06, 0.062, 0.07), 0),
    "card": (0, 0, (0.70, 0.70, 0.66), 0),
    "galley": (2, 0, (0.50, 0.505, 0.51), 0),
    "galley_dk": (5, 0, (0.12, 0.125, 0.135), 0),
    "reading": (8, 0, (1.0, 0.95, 0.85), 8),
    "strip": (8, 0, (0.95, 0.97, 1.0), 8),
    "exit_sign": (8, 0, (0.10, 1.0, 0.35), 8),
    "belt_sign": (8, 0, (1.0, 0.72, 0.25), 8),
    "path": (8, 0, (0.55, 1.0, 0.45), 8),
}
for _k in list(range(100, 114)) + list(range(120, 127)):
    MATS[f"scr{_k}"] = (14, 0, (0.01, 0.01, 0.012), _k)


MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("a320_" + name) or bpy.data.materials.new("a320_" + name)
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
    r (one for all, or one each). (src/aircraft/a320/mod.rs `fillet`, alike.)"""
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


# ---------------------------------------------------------------- the two frames
# (kept in step with src/aircraft/a320/mod.rs: CG_D, CG_H)
# The AC's main gear figure puts the main wheels at X = 20.2525 m, 58.40% of
# the mean chord, and the plan 17.71 m aft of the nose; with the 4.1935 m MAC
# its leading edge is at d 15.261, and the AC's pavement loads (39.87% AFT CG:
# 93.9% on the mains) come out with it. The reference CG is 27%.
CG_D = 16.393
CG_H = 3.30


def Y(d):
    return CG_D - d


def Z(h):
    return h - CG_H


def P(x, d, h):
    return V((x, Y(d), Z(h)))


# ---------------------------------------------------------------- fuselage
# (kept in step with FUSE in src/aircraft/a320/mod.rs)
# d, half width, top, height of the widest point, bottom (h), superellipse
# exponents of the upper and the lower half: traced off the AC's side and plan
# views; 3.95 m wide, 4.14 m high (h 1.78 to 5.92 at rest). The belly fairing
# (d 10.6 to 22) squares the lower half, 1.62 m up at its lowest.
FUSE_DH = [
    (0.00, 0.000, 3.110, 3.110, 3.110, 2.0, 2.0),
    (0.008, 0.075, 3.183, 3.110, 3.038, 2.0, 2.0),
    (0.03, 0.143, 3.250, 3.110, 2.975, 2.0, 2.0),
    (0.10, 0.258, 3.375, 3.112, 2.850, 2.0, 2.0),
    (0.20, 0.362, 3.510, 3.120, 2.705, 2.0, 2.0),
    (0.30, 0.455, 3.618, 3.130, 2.595, 2.0, 2.0),
    (0.45, 0.585, 3.740, 3.145, 2.490, 2.0, 2.0),
    (0.60, 0.700, 3.850, 3.160, 2.410, 2.0, 2.0),
    (0.80, 0.830, 3.975, 3.185, 2.320, 2.0, 2.0),
    (1.00, 0.945, 4.080, 3.215, 2.250, 2.05, 2.0),
    (1.25, 1.080, 4.205, 3.260, 2.165, 2.12, 2.0),
    (1.50, 1.185, 4.400, 3.310, 2.100, 2.20, 2.0),
    (1.75, 1.275, 4.650, 3.365, 2.030, 2.25, 2.0),
    (2.00, 1.362, 4.880, 3.420, 1.978, 2.25, 2.0),
    (2.25, 1.448, 5.055, 3.475, 1.938, 2.22, 2.0),
    (2.50, 1.525, 5.195, 3.525, 1.890, 2.20, 2.0),
    (2.75, 1.595, 5.315, 3.570, 1.860, 2.18, 2.0),
    (3.00, 1.655, 5.405, 3.615, 1.830, 2.15, 2.0),
    (3.50, 1.765, 5.560, 3.690, 1.800, 2.10, 2.0),
    (4.00, 1.855, 5.690, 3.750, 1.785, 2.05, 2.0),
    (4.50, 1.915, 5.785, 3.800, 1.780, 2.0, 2.0),
    (5.00, 1.950, 5.860, 3.830, 1.780, 2.0, 2.0),
    (5.50, 1.970, 5.895, 3.845, 1.780, 2.0, 2.0),
    (6.00, 1.975, 5.915, 3.850, 1.780, 2.0, 2.0),
    (7.00, 1.975, 5.920, 3.850, 1.780, 2.0, 2.0),
    (10.5, 1.975, 5.920, 3.850, 1.780, 2.0, 2.0),
    (11.2, 1.975, 5.920, 3.850, 1.740, 2.0, 2.3),
    (12.0, 1.975, 5.920, 3.850, 1.670, 2.0, 3.0),
    (13.0, 1.975, 5.920, 3.850, 1.630, 2.0, 4.0),
    (14.5, 1.975, 5.920, 3.850, 1.620, 2.0, 4.8),
    (18.6, 1.975, 5.920, 3.850, 1.620, 2.0, 4.8),
    (19.6, 1.975, 5.920, 3.850, 1.640, 2.0, 4.0),
    (20.6, 1.975, 5.920, 3.850, 1.690, 2.0, 3.0),
    (21.6, 1.975, 5.920, 3.850, 1.750, 2.0, 2.3),
    (22.3, 1.975, 5.920, 3.850, 1.780, 2.0, 2.0),
    (23.5, 1.975, 5.920, 3.850, 1.790, 2.0, 2.0),
    (24.5, 1.975, 5.920, 3.852, 1.825, 2.0, 2.0),
    (25.5, 1.975, 5.920, 3.865, 1.890, 2.0, 2.0),
    (26.5, 1.975, 5.920, 3.900, 1.985, 2.0, 2.0),
    (27.5, 1.972, 5.920, 3.965, 2.130, 2.0, 2.0),
    (28.5, 1.920, 5.920, 4.060, 2.325, 2.0, 2.0),
    (29.5, 1.780, 5.915, 4.180, 2.550, 2.0, 2.0),
    (30.5, 1.620, 5.895, 4.310, 2.770, 2.0, 2.0),
    (31.5, 1.435, 5.860, 4.430, 2.980, 2.0, 2.0),
    (32.5, 1.260, 5.810, 4.540, 3.220, 2.0, 2.0),
    (33.5, 1.090, 5.750, 4.640, 3.500, 2.0, 2.0),
    (34.5, 0.925, 5.700, 4.730, 3.790, 2.0, 2.0),
    (35.5, 0.760, 5.620, 4.820, 4.060, 2.0, 2.0),
    (36.0, 0.680, 5.565, 4.870, 4.190, 2.0, 2.0),
    (36.5, 0.530, 5.515, 4.915, 4.340, 2.0, 2.0),
    (37.0, 0.380, 5.430, 4.960, 4.490, 2.0, 2.0),
    (37.4, 0.250, 5.340, 4.995, 4.665, 2.0, 2.0),
    (37.57, 0.190, 5.270, 5.010, 4.750, 2.0, 2.0),
]
FUSE = [(Y(d), hw, Z(t), Z(m), Z(b), pu, plo) for d, hw, t, m, b, pu, plo in FUSE_DH]
RING_N = 128
D_RADOME = 0.95
D_DECK = 4.40     # the flight deck's aft bulkhead
D_CONE = 35.20    # where the tail cone (the APU's bay) joins the fuselage
D_TAIL = 37.57
FLOOR_H = 3.46    # the flight deck's and the cabin's floor (AC: door 1's sill)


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
    idx = [i for i, m in enumerate(me.materials) if m and m.name.startswith("a320_" + mat)]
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
# (kept in step with src/aircraft/a320/mod.rs) The right side's; the left is
# its mirror image. Traced off the AC's side and front views.
WINDSHIELD = ((0.045, 4.215), (0.88, 4.275), (0.925, 4.725), (0.045, 4.800))
WS_R = (0.04, 0.08, 0.08, 0.04)
SIDE_WINDOWS = (((1.91, 4.250), (2.600, 4.150), (2.600, 4.715), (2.270, 4.710)),
                ((2.690, 4.150), (3.260, 4.160), (3.205, 4.700), (2.690, 4.715)))
SW_R = ((0.05, 0.06, 0.05, 0.06), (0.05, 0.07, 0.10, 0.05))


def windshield_pts(s, step=0.03):
    ring = densify(fillet(WINDSHIELD, list(WS_R), 4), step)
    pts = [top_pt(top_d(x, h), s * x) for x, h in ring]
    return pts if s > 0 else pts[::-1]


def side_window_pts(s, k, step=0.03):
    ring = densify(fillet(SIDE_WINDOWS[k], list(SW_R[k]), 4), step)
    pts = [side_pt(d, h, s) for d, h in ring]
    return pts if s < 0 else pts[::-1]


# Passenger doors (AC 2-7-0: centres 5.04 and 29.53 m aft; clear openings 0.81
# x 1.85 m): name, d from, to, h from, to, side.
PAX_DOORS = (("door 1L", 4.58, 5.50, 3.42, 5.34, -1), ("door 1R", 4.58, 5.50, 3.42, 5.34, 1),
             ("door 4L", 29.08, 29.98, 3.42, 5.32, -1), ("door 4R", 29.08, 29.98, 3.42, 5.32, 1))
DOOR_R = 0.14
DOOR_OPEN = (V((1.0, 1.15, 0.03)), 1.28)   # out and forward (right side's)
# Cargo doors, right side (AC: centres 8.16 and 22.69 m, 1.82 x 1.24 m).
CARGO_DOORS = (("forward cargo door", 7.25, 9.07, 2.04, 3.28), ("aft cargo door", 21.78, 23.60, 2.06, 3.28))
BULK_DOOR = (25.82, 26.76, 2.28, 3.22)
OVERWING = (14.43, 15.28)      # the overwing exits' middles (AC), 0.51 x 1.02 m


def rrect_pts(d0, d1, h0, h1, r, s, n=6):
    pts = []
    for (cd, ch, a0) in ((d0 + r, h0 + r, 180), (d1 - r, h0 + r, 270), (d1 - r, h1 - r, 0), (d0 + r, h1 - r, 90)):
        for k in range(n):
            a = math.radians(a0 + 90 * k / (n - 1))
            pts.append(side_pt(cd + r * math.cos(a), ch + r * math.sin(a), s))
    return pts


# The cabin windows: 0.23 x 0.33 m at the 0.533 m (21 in) frame pitch (the AC's side view).
WIN_H = 4.335
WIN_SIZE = (0.235, 0.335)
WIN_D = [6.19 + 0.5376 * k for k in range(15)] + [14.43, 15.28] + [15.95 + 0.5365 * k for k in range(23)]

NOSE_WELL = (2.55, 5.80, 0.45, 3.36)
MAIN_BAY = (0.10, 2.10, 16.92, 18.50, 3.38)
LEG_SLOT = (2.05, 4.02, 17.08, 17.75)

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
    return box_cutter("nose well", -hw, hw, d0, d1, 0.8, roof)


def main_bay(s):
    x0, x1, d0, d1, roof = MAIN_BAY
    a, b = sorted((x0 * s, x1 * s))

    def make():
        # (the roof comes down outboard with the wing's upper skin)
        rings = []
        for x in stations(x0, x1, 0.15):
            r = min(roof, min(wing_z(x, Y(d), True) for d in (d0, min(d1, wing_te(x) - 0.02))) + CG_H - 0.07) if x > 1.80 else roof
            rings.append([P(x * s, d0, 0.5), P(x * s, d1, 0.5), P(x * s, d1, r), P(x * s, d0, r)])
        return cutter(("right" if s > 0 else "left") + " main bay", rings)
    return once(("right" if s > 0 else "left") + " main bay", make)


def leg_slot(s):
    x0, x1, d0, d1 = LEG_SLOT

    def make():
        rings = []
        for x in stations(x0, x1, 0.15):
            roof = min(wing_z(x, Y(d), True) for d in (d0, d1)) + CG_H - 0.05
            rings.append([P(x * s, d0, 0.5), P(x * s, d1, 0.5), P(x * s, d1, roof), P(x * s, d0, roof)])
        return cutter(("right" if s > 0 else "left") + " leg slot", rings)
    return once(("right" if s > 0 else "left") + " leg slot", make)


def seam(g, pts, w=0.006, lift=0.002, mat="seam"):
    """A thin dark line along this closed outline of the skin (a door's gap)."""
    n = len(pts)
    rows = []
    for i, p in enumerate(pts):
        t = (pts[(i + 1) % n] - pts[i - 1]).normalized()
        r = (p - fuse_axis(p.y)).normalized()
        a = t.cross(r).normalized()
        rows.append([g.bm.verts.new(to_skin(p + a * k, lift)) for k in (-w, w)])
    for i, row in enumerate(rows):
        prev = rows[i - 1]
        g.face([prev[0], row[0], row[1], prev[1]], mat, fuse_out(pts[i]))


def hoop(g, d, w=0.004, a0=0.0, a1=2 * math.pi, n=96, lift=0.0015):
    """A panel joint round the skin at station d."""
    y = Y(d)
    ring = []
    for k in range(n + 1):
        a = lerp(a0, a1, k / n)
        _, hw, top, mid, bot, pu, plo = fuse_row(y)
        c, s = math.cos(a), math.sin(a)
        p = pu if s >= 0 else plo
        f = abs(s) ** (2 / p)
        q = V((hw * math.copysign(abs(c) ** (2 / p), c), y, mid + (top - mid) * f if s >= 0 else mid - (mid - bot) * f))
        ring.append(to_skin(q, lift))
    g.strip([[p + V((0, w, 0)) for p in ring], [p - V((0, w, 0)) for p in ring]], "seam", None)


def inner(p, k):
    """The point k inside the skin's point p, toward the fuselage's axis."""
    return p - (p - fuse_axis(p.y)).normalized() * k


def windshield_frame():
    g = Geo()
    for s in (1, -1):
        for pts in [windshield_pts(s, 0.03)] + [side_window_pts(s, k, 0.03) for k in range(2)]:
            rows = []
            for i, p in enumerate(pts):
                tangent = (pts[(i + 1) % len(pts)] - pts[i - 1]).normalized()
                radial = (p - fuse_axis(p.y)).normalized()
                ac = tangent.cross(radial).normalized()
                rows.append([g.bm.verts.new(to_skin(p + ac * width, lift)) for width, lift in ((-0.016, 0.002), (0, 0.007), (0.012, 0.002))])
            for i, row in enumerate(rows):
                prev = rows[i - 1]
                for j in range(2):
                    g.face([prev[j], row[j], row[j + 1], prev[j + 1]], "window lip", fuse_out(pts[i]))
            # retaining screws round each pane
            for i in range(0, len(pts), 3):
                p = to_skin(pts[i], 0.006)
                r = (p - fuse_axis(p.y)).normalized()
                u, w = frame_at(r)
                g.box(p, (0.005, 0.005, 0.0015), "steel", (u, w, r))
        # The wipers, parked along the windshield's foot by the centre post.
        a = to_skin(top_pt(top_d(0.10, 4.235), 0.10 * s), 0.020)
        b = to_skin(top_pt(top_d(0.62, 4.300), 0.62 * s), 0.016)
        joint = a + (b - a) * 0.12
        tube(g, [joint, b], 0.006, "frame", n=6)
        tube(g, [to_skin(a, -0.01), a, joint], 0.012, "frame", n=8)
    g.finish("windshield frame", smooth=80)


def fuselage():
    g = Geo()
    ds = [0.0, 0.008, 0.02, 0.04, 0.07, 0.11, 0.17, 0.25, 0.34, 0.45, 0.57, 0.70, 0.83, D_RADOME]
    g.loft([ring_at(Y(d)) for d in ds], "skin")
    for k in range(8):
        # the radome's lightning diverter strips
        a = 2 * math.pi * (k + 0.5) / 8
        pts = []
        for d in stations(0.30, 0.90, 0.10):
            r = ring_at(Y(d), 160)
            pts.append(to_skin(r[round(a / (2 * math.pi) * 160) % 160], 0.002))
        tube(g, pts, 0.004, "steel", n=4)
    g.finish("radome")

    ds = stations(D_RADOME, 1.20, 0.06) + stations(1.22, 3.5, 0.04)[1:] + stations(3.6, D_DECK, 0.1)[1:]
    g = Geo()
    g.loft([ring_at(Y(d)) for d in ds], "skin")
    for s in (1, -1):
        # pitot probes (three: two captain's side, one first officer's), the
        # angle-of-attack vanes, TAT probes, ice detector, static port plates
        for d, h in ((1.62, 3.10), (1.98, 2.92)) if s < 0 else ((1.62, 3.10), (1.98, 2.92)):
            p = side_pt(d, h, s)
            tube(g, [p - V((0.02 * s, 0, 0)), p + V((0.075 * s, 0.01, -0.005)), p + V((0.085 * s, 0.17, -0.005))], lambda t: 0.014 - 0.006 * t, "steel", n=8)
        p = side_pt(2.05, 3.32, s)
        g.plate([p, p + V((0, -0.10, 0)), p + V((0.075 * s, -0.125, 0)), p + V((0.075 * s, -0.06, 0))], V((0, 0, 1)), 0.004, "steel")
        for d, h in ((2.35, 3.55), (2.75, 2.75)):
            p = side_pt(d, h, s)
            tube(g, [p - V((0.015 * s, 0, 0)), p + V((0.07 * s, -0.02, 0))], 0.011, "steel", n=6)
        p = side_pt(3.75, 3.05, s)
        lathe(g, p, V((s, 0, 0)), [(0.0, 0.004), (0.06, 0.004), (0.065, 0.0)], "steel", n=20, caps=(False, False))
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
    one = copy_ob(cut[0], "glazing cutter")
    for c in cut[1:]:
        join(one, copy_ob(c, "tmp"))
    one.hide_render = True
    COLL.objects.unlink(one)
    CUTS.objects.link(one)
    set_mat(clean, "glass")
    boolean(clean, [one], op="INTERSECT", smooth=60)
    drop_faces(clean)
    keep_outer_skin(clean)
    inset(clean, -0.008)
    clean.name = clean.data.name = "windshield"
    clean["pivot"], clean["axis"], clean["angle"] = [0, 0, 0], [1, 0, 0], 0.0
    windshield_frame()
    g = Geo()
    hoop(g, D_RADOME, a0=0.0)
    hoop(g, 3.80)
    for pts in ((2.20, 2.62, 2.35, 2.72), (3.05, 3.75, 2.30, 2.90)):
        for s in (1, -1):
            seam(g, outline(rrect_pts(*pts, 0.05, s), 0.04), w=0.003)
    join(nose, g.finish("nose seams", recalc=False))

    # The fuselage, back to the tail cone.
    ds = stations(D_DECK, 5.6, 0.1) + stations(5.8, 7.0, 0.2) + stations(7.2, 10.4, 0.4) + stations(10.6, 22.4, 0.2) + stations(22.8, 28.4, 0.4) + stations(28.6, 30.6, 0.2) + stations(31.0, D_CONE, 0.35)
    g = Geo()
    ds = sorted(set(round(d, 4) for d in ds))
    g.loft([ring_at(Y(d)) for d in ds], "skin")
    blade(g, top_pt(6.4, 0) - V((0, 0, 0.01)), 0.30, 0.26, 0.012)
    blade(g, top_pt(9.6, 0) - V((0, 0, 0.01)), 0.36, 0.30, 0.012)
    blade(g, top_pt(21.2, 0) - V((0, 0, 0.01)), 0.34, 0.28, 0.012)
    for d in (7.6, 8.1):
        g.box(top_pt(d, 0) + V((0, 0, 0.006)), (0.06, 0.10, 0.010), "skin")
    blade(g, V((0, Y(8.4), fuse_z(Y(8.4), 0, False) + 0.01)), 0.34, 0.26, 0.012, down=True)
    for d in (5.9, 6.5, 9.4, 23.2, 24.1):
        blade(g, V((0, Y(d), fuse_z(Y(d), 0, False) + 0.01)), 0.20, 0.09, 0.010, down=True)
    g.loft([[c + V((0, 0, -0.02)) + V((math.cos(a) * 0.42 * w, 0, math.sin(a) * 0.15 * w)) for a in (2 * math.pi * k / 18 for k in range(18))]
            for c, w in ((top_pt(22.4, 0), 0.0), (top_pt(22.6, 0), 0.55), (top_pt(23.1, 0), 0.95), (top_pt(23.7, 0), 1.0), (top_pt(24.3, 0), 0.8), (top_pt(24.9, 0), 0.0))], "skin")
    g.box(top_pt(13.8, 0) + V((0, 0, 0.025)), (0.05, 0.12, 0.035), "beacon")
    g.box(V((0, Y(19.2), fuse_z(Y(19.2), 0, False) - 0.025)), (0.05, 0.12, 0.035), "beacon")
    # drain masts, the outflow valve's grille
    for d in (9.1, 26.2):
        blade(g, V((0.25, Y(d), fuse_z(Y(d), 0.25, False) + 0.01)), 0.16, 0.18, 0.010, down=True, m="steel")
    ob = g.finish("fuselage")
    # Windows, doors and cargo doors cut out of it; the gear's bays under it.
    cutters, parts = [], []
    for name, d0, d1, h0, h1, s in PAX_DOORS:
        c = window_cutter(name + " cut", outline(rrect_pts(d0, d1, h0, h1, DOOR_R, s), 0.03), out=0.3, inn=0.30)
        cutters.append(c)
        parts.append((name, c, s, "pax", (d0, d1, h0, h1)))
    for name, d0, d1, h0, h1 in CARGO_DOORS:
        c = window_cutter(name + " cut", outline(rrect_pts(d0, d1, h0, h1, 0.10, 1), 0.04), out=0.25, inn=0.14)
        cutters.append(c)
        parts.append((name, c, 1, "cargo", (d0, d1, h0, h1)))
    win = None
    for s in (1, -1):
        for k, d in enumerate(WIN_D):
            c = window_cutter(f"window cut {s} {k}", window_ring(d, s), out=0.10, inn=0.22)
            win = c if win is None else win
            if c is not win:
                join(win, c)
    win.name = "cabin window cutter"
    bodies = {}
    for name, c, s, kind, _ in parts:
        bodies[name] = copy_ob(ob, name)
    glass = copy_ob(ob, "cabin windows")
    boolean(ob, cutters + [win])
    drop_faces(ob)
    boolean(ob, [main_bay(1), main_bay(-1), leg_slot(1), leg_slot(-1)])
    set_mat(glass, "glass")
    boolean(glass, [win], op="INTERSECT", smooth=60)
    drop_faces(glass)
    keep_outer_skin(glass)
    inset(glass, -0.018)
    glass["pivot"], glass["axis"], glass["angle"] = [0, 0, 0], [1, 0, 0], 0.0

    cut_skin = {}
    for name, c, s, kind, (d0, d1, h0, h1) in parts:
        o = bodies[name]
        if kind == "pax" and s > 0:
            # (the mirror image of the left side's)
            bm = bmesh.new()
            bm.from_mesh(cut_skin[name[:-1] + "L"])
            for v in bm.verts:
                v.co.x = -v.co.x
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
            bm.to_mesh(o.data)
            bm.free()
        else:
            boolean(o, [c], op="INTERSECT", smooth=30)
            drop_faces(o)
            keep_outer_skin(o)
            cut_skin[name] = o.data.copy()
        if len(o.data.vertices) > 5000:
            raise SystemExit(f"a320: the cut of {name} failed")
        set_mat(o, "skin")
        md = o.modifiers.new("thick", "SOLIDIFY")
        md.thickness, md.offset, md.use_rim = 0.09, -1.0, True
        o.data.materials.append(MAT["door_in"])
        md.material_offset, md.material_offset_rim = 1, 1
        deps = bpy.context.evaluated_depsgraph_get()
        me = bpy.data.meshes.new_from_object(o.evaluated_get(deps))
        o.modifiers.clear()
        o.data = me
        g = Geo()
        dm = (d0 + d1) / 2
        if kind == "pax":
            # its small window, its handle flush outside, its handle and slide bustle inside
            ring = [to_skin(side_pt(dm + 0.085 * math.cos(a), 4.50 + 0.13 * math.sin(a), s), 0.003) for a in (2 * math.pi * k / 20 for k in range(20))]
            vc = g.bm.verts.new(to_skin(side_pt(dm, 4.50, s), 0.003))
            vr = [g.bm.verts.new(p) for p in ring]
            for a, b in zip(vr, vr[1:] + vr[:1]):
                g.face([vc, a, b], "frame", fuse_out(ring[0]))
            seam(g, outline(rrect_pts(dm - 0.16, dm + 0.16, 4.02, 4.14, 0.03, s), 0.03), w=0.003)
            q = inner(side_pt(dm, 3.72, s), 0.16)
            g.box(q, (0.07, (d1 - d0) * 0.42, 0.24), "cabin_dk")
            q = inner(side_pt(dm + 0.18, 4.28, s), 0.14)
            g.box(q, (0.02, 0.13, 0.022), "knob")
            q = inner(side_pt(dm, 4.50, s), 0.10)
            g.box(q, (0.012, 0.10, 0.14), "cabin")
            o["pivot"] = list(side_pt(d0, h0, s))
            o["axis"] = list(M(DOOR_OPEN[0], s).normalized())
            o["angle"] = DOOR_OPEN[1]
        else:
            seam(g, outline(rrect_pts(dm - 0.10, dm + 0.10, h0 + 0.10, h0 + 0.17, 0.02, 1), 0.03), w=0.003)
            for dd in (d0 + 0.3, dm, d1 - 0.3):
                g.box(inner(side_pt(dd, (h0 + h1) / 2, 1), 0.12), (0.03, 0.03, 0.42), "well")
            p0, p1 = side_pt(d0, h1, 1), side_pt(d1, h1, 1)
            p1.x = p0.x
            o["pivot"], o["axis"], o["angle"] = list(p0), list((p1 - p0).normalized()), math.radians(95)
        join(o, g.finish("tmp", recalc=False), smooth=30)
    # Outlines of what does not open: overwing exits, bulk door, service panels; the door frames' paint bands.
    g = Geo()
    for s in (1, -1):
        for d in OVERWING:
            seam(g, outline(rrect_pts(d - 0.255, d + 0.255, 3.66, 4.68, 0.10, s), 0.03), w=0.005)
        for d, w0, w1, hh0, hh1 in ((6.45, 0.25, 0.25, 2.35, 2.65), (25.0, 0.2, 0.2, 2.40, 2.70), (27.4, 0.3, 0.3, 2.70, 3.05)):
            seam(g, outline(rrect_pts(d - w0, d + w1, hh0, hh1, 0.05, s), 0.04), w=0.003)
        for name, d0, d1, h0, h1, sd in PAX_DOORS:
            if sd == s:
                seam(g, outline(rrect_pts(d0 - 0.06, d1 + 0.06, h0 - 0.05, h1 + 0.06, 0.18, s), 0.04), w=0.011, mat="grey")
    seam(g, outline(rrect_pts(*BULK_DOOR, 0.08, 1), 0.03), w=0.004)
    for d in (5.95, 11.0, 16.0, 21.4, 25.4, 30.4, 33.0):
        hoop(g, d, w=0.003, a0=-0.25 if 10 < d < 20 else -math.pi / 2, a1=math.pi + 0.25 if 10 < d < 20 else 1.5 * math.pi)
    join(ob, g.finish("seams", recalc=False))

    # The tail cone, the APU's intake and exhaust.
    g = Geo()
    ds = stations(D_CONE, 37.2, 0.2) + [37.4, 37.5, D_TAIL]
    rings = [ring_at(Y(d)) for d in ds]
    g.loft(rings, "skin", True, False)
    aim(g, 0, fuse_out)
    end = rings[-1]
    c = sum(end, V()) / len(end)
    inn = [c + (p - c) * 0.80 for p in end]
    deep = [c + (p - c) * 0.72 + V((0, 0.40, 0)) for p in end]
    n0 = len(g.bm.faces)
    g.loft([end, inn], "exhaust", False, False)
    aim(g, n0, lambda q: q + V((0, -20, 0)))
    n0 = len(g.bm.faces)
    g.loft([inn, deep], "nozzle_in", False, True)
    aim(g, n0, lambda q: V((0, q.y, c.z)) if q.y < c.y + 0.39 else q + V((0, -20, 0)))
    n0 = len(g.bm.faces)
    seam(g, outline([to_skin(V((x, Y(d), Z(3.0)))) for d, x in ((35.55, -0.2), (36.35, -0.16), (36.35, 0.16), (35.55, 0.2))], 0.05), w=0.003)
    seam(g, outline([to_skin(V((x, Y(d), Z(3.0)))) for d, x in ((35.55, 0.22), (36.35, 0.18), (36.35, 0.30), (35.55, 0.38))], 0.05), w=0.003)
    g.finish("tail cone", recalc=False)
    g = Geo()
    g.box(P(0, D_TAIL - 0.10, 5.36), (0.03, 0.05, 0.022), "tail_white")
    g.box(P(0, D_TAIL - 0.24, 5.40), (0.028, 0.045, 0.02), "strobe")
    g.finish("tail light", smooth=10)
    # The APU's intake flap, under the tail cone's right side: it opens with the battery master.
    g = Geo()
    c = side_pt(35.75, 4.15, 1)
    r = (c - fuse_axis(c.y)).normalized()
    u = V((0, 1, 0))
    w = r.cross(u).normalized()
    g.box(c + r * 0.006, (0.17, 0.13, 0.006), "skin", (u, w, r))
    g.finish("APU flap", smooth=20, pivot=c - u * 0.17, axis=w, angle=0.75)


def window_ring(d, s, k=0.0, grow=1.0, n=20):
    out = []
    for i in range(n):
        a = 2 * math.pi * i / n
        ca, sa = math.cos(a), math.sin(a)
        ex, ez = math.copysign(abs(ca) ** 0.72, ca), math.copysign(abs(sa) ** 0.72, sa)
        p = to_skin(side_pt(d + grow * WIN_SIZE[0] / 2 * ex, WIN_H + grow * WIN_SIZE[1] / 2 * ez, s))
        out.append(inner(p, k) if k else p)
    return out


# ---------------------------------------------------------------- wing
# (kept in step with wing_sect in src/aircraft/a320/mod.rs)
# The planform traced off the AC's plan view: the leading edge swept 27.3
# degrees, the trailing edge unswept inboard of the kink 6.42 m out, 17.3
# degrees outboard; 1.65 m of chord 16.29 m out (the AC), where the sharklet
# starts. The chord plane rises 5.1 degrees; sections 15% thick at the root,
# 11% at the tip; incidence 4 degrees at the root to -0.5 (estimates).
WING_LE = [(0.0, 11.885), (16.29, 20.283)]
WING_TE = [(0.0, 18.87), (6.42, 18.87), (16.29, 21.945)]
W_ROOT, W_X1 = 1.975, 16.29
W_H0 = 2.72
W_DIH_IN = W_DIH_OUT = math.tan(math.radians(5.1))
W_BLEND = (6.0, 8.0)
W_INC = (4.0, -0.5)
W_T = [(0.0, 0.150), (1.975, 0.150), (6.42, 0.118), (16.29, 0.108)]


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
# The root fairing (estimates, from photographs): fillets on the upper and
# lower skins, the leading edge drawn forward into the body (the AC's plan
# shows it from d 12 on), the trailing edge aft along it.
WR_UP = [(12.0, 0.16), (13.2, 0.30), (16.0, 0.30), (17.2, 0.18), (18.2, 0.10)]
WR_LOW = [(13.0, 0.12), (15.6, 0.14), (16.6, 0.0), (18.6, 0.0)]
WR_LE, WR_LE_D, WR_NOSE = 0.40, 0.80, 1.4
WR_TE, WR_TE_D, WR_TAIL = 0.10, 0.35, 1.0
WR_X = 2.45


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


# The moving surfaces, each side: five slats (one inboard of the pylon), an
# inner and an outer single-slotted flap, one aileron, five spoilers; the
# flaps' track fairings 4.87, 8.30 and 11.91 m out (the AC).
SLATS = [(2.75, 5.20), (6.30, 8.75), (8.80, 11.25), (11.30, 13.75), (13.80, 16.20)]
FLAP_D = 17.78
FLAP_OUT = 0.74
FLAPS = (("inboard flap", 2.12, 6.38), ("outboard flap", 6.46, 13.36))
AILERONS = (("aileron", 13.44, 16.18),)
AIL_XC = 0.76
SPOILERS = (("spoiler 1", 4.30, 6.28), ("spoiler 2", 6.60, 8.20), ("spoiler 3", 8.25, 9.90), ("spoiler 4", 9.95, 11.60), ("spoiler 5", 11.65, 13.28))
FTF = (4.87, 8.30, 11.91)
FLAP_FULL = math.radians(35.0)   # FULL (the A320's 0/10/15/20/35 for 1+F/2/3/FULL)
SLAT_FULL = math.radians(27.0)
SPOILER_UP = math.radians(50.0)


def le_cut(x):
    return lerp(0.13, 0.17, min(max((x - SLATS[0][0]) / (SLATS[-1][1] - SLATS[0][0]), 0.0), 1.0))


def te_cut(x):
    if x <= 6.42:
        return (FLAP_D - wing_le(x)) / wing_c(x)
    if x <= 13.40:
        return lerp((FLAP_D + 0.02 - wing_le(6.42)) / wing_c(6.42), FLAP_OUT, (x - 6.42) / (13.40 - 6.42))
    return AIL_XC


def le_device(x):
    return any(a <= x <= b for a, b in SLATS)


def te_device(x):
    return any(a <= x <= b for _, a, b in FLAPS + AILERONS)


# The sharklet: on from the tip 16.29 m out, a short straight lead, an arc up
# to 83 degrees and a straight blade to its top, 17.90 m out (the AC's 35.80 m
# span) and 6.76 m up; its tip's trailing edge 23.45 m aft (the AC).
WL_LAT, WL_TOP_H = 17.90 - 16.29, 6.76
WL_TIP_LE, WL_TIP_C = 22.93, 0.52
WL_PH1, WL_BLADE = math.radians(83.0), 1.55


def winglet_path():
    """Points (lateral, up, cant angle) along the sharklet from the tip."""
    ph0 = math.atan(W_DIH_OUT)
    h0 = wing_h(W_X1)
    R = (WL_TOP_H - h0 - WL_BLADE * math.sin(WL_PH1)) / (math.cos(ph0) - math.cos(WL_PH1) + 0.0)
    lead = WL_LAT - R * (math.sin(WL_PH1) - math.sin(ph0)) - WL_BLADE * math.cos(WL_PH1)
    R -= lead * math.tan(ph0) / (math.cos(ph0) - math.cos(WL_PH1))
    lead = WL_LAT - R * (math.sin(WL_PH1) - math.sin(ph0)) - WL_BLADE * math.cos(WL_PH1)
    lead = max(lead, 0.0)
    out = []
    for k in range(5):
        t = lead * k / 4
        out.append((t, t * math.tan(ph0), ph0))
    for k in range(1, 15):
        ph = lerp(ph0, WL_PH1, k / 14)
        out.append((lead + R * (math.sin(ph) - math.sin(ph0)), lead * math.tan(ph0) + R * (math.cos(ph0) - math.cos(ph)), ph))
    x0, z0, _ = out[-1]
    for k in range(1, 11):
        t = WL_BLADE * k / 10
        out.append((x0 + t * math.cos(WL_PH1), z0 + t * math.sin(WL_PH1), WL_PH1))
    return out, R, lead


def winglet_sects(s):
    path, _, _ = winglet_path()
    le0, c0 = wing_le(W_X1), wing_c(W_X1)
    base, _, cd0, _ = wing_sect(W_X1, s)
    arc = [0.0]
    for a, b in zip(path, path[1:]):
        arc.append(arc[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
    out = []
    for (x, z, ph), q in zip(path, arc):
        u = q / arc[-1]
        # (the leading edge curves back first, then runs straight; the tip rounded off)
        le = lerp(le0, WL_TIP_LE, u ** 1.12)
        te = lerp(le0 + c0, WL_TIP_LE + WL_TIP_C, u ** 1.35)
        if u > 0.94:
            le += 0.10 * ((u - 0.94) / 0.06) ** 2
        cdir = V((0, -1, cd0.z * (1 - u))).normalized()
        out.append(((V(((W_X1 + x) * s, Y(le), base.z + z)), te - le, cdir, V((-math.sin(ph) * s, 0, math.cos(ph))).normalized()), lerp(wing_t(W_X1), 0.085, u)))
    return out


def wing_low(x, d):
    xc = min(max((d - wing_le(x)) / wing_c(x), 0.0), 1.0)
    return wing_pt(x, xc, -1).z


def fairing_rings(s, x, d0, d1, depth, half, n=26):
    rings = []
    for k in range(n + 1):
        t = k / n
        d = lerp(d0, d1, t)
        prof = math.sin(math.pi * min(t / 0.62, 1.0) * 0.5) if t < 0.62 else math.cos(math.pi * 0.5 * (t - 0.62) / 0.38) ** 0.8
        dep = depth * max(prof, 0.02)
        w = half * max(math.sin(math.pi * min(t / 0.12, 1.0) * 0.5) * (1.0 - 0.80 * smoothstep(0.62, 1.0, t)), 0.04)
        top = wing_low(x, d) + 0.04
        ring = []
        for j in range(16):
            a = 2 * math.pi * j / 16
            ca, sa = math.cos(a), math.sin(a)
            zz = top - 0.04 * (1 - sa) if sa > 0 else top - 0.04 - dep * (-sa) ** 0.9
            ring.append(V((s * x + w * ca, Y(d), zz)))
        rings.append(ring)
    return rings


def ftf_span(x):
    """A track fairing: from, to (d), depth, half width."""
    return wing_le(x) + 0.50 * wing_c(x), wing_te(x) + (0.75 if x < 6 else 0.62), 0.36 if x < 6 else 0.30, 0.155 if x < 6 else 0.135


def wings():
    area, mom = 0.0, 0.0
    xs = stations(0.0, W_X1, 0.05)
    for a, b in zip(xs, xs[1:]):
        c = (wing_c(a) + wing_c(b)) / 2
        area += 2 * c * (b - a)
        mom += 2 * c * c * (b - a)
    _, R, lead = winglet_path()
    print(f"wing: {area:.1f} m2 to 16.29 m (122.6 m2 reference), mean chord {mom / area:.2f} m; sharklet radius {R:.2f} m, lead {lead:.2f} m")
    breaks = {0.0, W_ROOT, W_X1, 4.10}
    for a, b in SLATS:
        breaks |= {a, b}
    for _, a, b in FLAPS + AILERONS:
        breaks |= {a, b}
    breaks = sorted(breaks)
    for s, side in ((1, "right"), (-1, "left")):
        segs = [(a, b) for a, b in zip(breaks, breaks[1:]) if b - a > 1e-3]
        rest, roots = Geo(), []
        for a, b in segs:
            m = (a + b) / 2
            lec = le_cut if le_device(m) else (lambda x: 0.0)
            tec = te_cut if te_device(m) else (lambda x: 1.0)
            if b <= 4.10 + 1e-6:
                roots.append(Geo())
                g = roots[-1]
            else:
                g = rest
            xs = sorted(set([round(x, 4) for x in stations(a, b, 0.2)] + [round(x, 4) for x in stations(1.8, WR_X, 0.02) if a < x < b]))
            res = 44 if b <= SLATS[0][0] + 1e-6 else 18
            g.loft([wing_root_ring(s, x, lec(x), tec(x), res) for x in xs], "grey", True, True)
        for x in FTF:
            dh = wing_le(x) + te_cut(x) * wing_c(x)
            d0, d1, dep, half = ftf_span(x)
            rings = fairing_rings(s, x, d0, d1, dep, half)
            k = next(i for i, r in enumerate(rings) if CG_D - r[0].y > dh)
            rest.loft(rings[:k + 1], "grey", True, True)
        # The slats' noses' bay (dark) shows when they are out: the fixed nose behind each.
        secs = winglet_sects(s)
        rest.loft([foil_ring(sc, t, 0.0, 1.0) for sc, t in secs[:9]], "grey", True, False)
        rest.loft([foil_ring(sc, t, 0.0, 1.0) for sc, t in secs[8:]], "navy", False, True)
        for u in (0.60, 0.80, 0.97):
            sc, _ = secs[round(u * (len(secs) - 1))]
            wick(rest, sc[0] + sc[2] * sc[1], aft=V((0, -1, 0)), up=sc[3])
        # fuel panels' outlines on the lower skin, the dump/vent scoop, the walkway lines on the upper
        for x in [2.9 + 0.62 * k for k in range(21)]:
            if x < 4.15 or any(abs(x - f) < 0.35 for f in FTF) or abs(x - 5.75) < 0.5:
                continue
            c = V(wing_pt(x, 0.40, -1, s))
            pts = [wing_pt(x + 0.20 * math.cos(a), 0.40 + 0.13 / wing_c(x) * 1.0 * math.sin(a), -1, s) - V((0, 0, 0.003)) for a in (2 * math.pi * j / 20 for j in range(20))]
            ins = [c + (p - c) * 0.96 for p in pts]
            vo, vi = [rest.bm.verts.new(p) for p in pts], [rest.bm.verts.new(p) for p in ins]
            for j in range(20):
                rest.face([vo[j], vo[(j + 1) % 20], vi[(j + 1) % 20], vi[j]], "seam", c - V((0, 0, 20)))
        ob = rest.finish(side + " wing", smooth=30)
        for k, g in enumerate(roots):
            rt = g.finish(f"{side} wing root {k}", smooth=30)
            boolean(rt, [main_bay(s), leg_slot(s)], smooth=30)
            join(ob, rt, smooth=30)

        for k, (x0, x1) in enumerate(SLATS):
            g = Geo()
            xs = stations(x0 + 0.01, x1 - 0.01, 0.2)
            g.loft([wing_ring(s, x, 0.0, le_cut(x) - 0.004, m=14) for x in xs], "lip")
            # its tracks, running back into the wing
            for f in (0.25, 0.75):
                x = lerp(x0, x1, f)
                le, c, cd, up = wing_sect(x, s)
                a = le + cd * (c * le_cut(x) * 0.6)
                tube(g, [a, a + cd * 0.35 - up * 0.01], 0.022, "steel", n=6)
            cs = wing_c((x0 + x1) / 2) * le_cut((x0 + x1) / 2)
            piv = [hinge_pt(x, 0.0, s) + wing_sect(x, s)[2] * (1.35 * cs) - wing_sect(x, s)[3] * (1.6 * cs) for x in (x0, x1)]
            axis = pair_axis(-M((piv[1] - piv[0]), s).normalized(), s)
            g.finish(f"{side} slat {k + 1}", smooth=30, pivot=piv[0], axis=axis, angle=SLAT_FULL)

        for name, x0, x1 in FLAPS:
            g = Geo()
            g.loft([wing_ring(s, x, te_cut(x) + 0.006, 1.0, m=14) for x in stations(x0 + 0.01, x1 - 0.01, 0.25)], "grey")
            for x in FTF:
                if not x0 < x < x1:
                    continue
                dh = wing_le(x) + te_cut(x) * wing_c(x)
                d0, d1, dep, half = ftf_span(x)
                rings = fairing_rings(s, x, d0, d1, dep, half)
                k = next(i for i, r in enumerate(rings) if CG_D - r[0].y > dh)
                g.loft(rings[k:], "grey", True, False)
            cf = wing_c((x0 + x1) / 2) * (1 - te_cut((x0 + x1) / 2))
            xh = lambda x: te_cut(x) + 0.12 * (1 - te_cut(x))
            p0, p1 = hinge_pt(x0, xh(x0), s), hinge_pt(x1, xh(x1), s)
            down = V((0, 0, -0.62 * cf))
            g.finish(f"{side} {name}", smooth=30, pivot=p0 + down, axis=pair_axis(M((p1 - p0), s).normalized(), s), angle=FLAP_FULL)
        for name, x0, x1 in AILERONS:
            g = Geo()
            g.loft([wing_ring(s, x, AIL_XC + 0.010, 1.0, m=10) for x in stations(x0 + 0.01, x1 - 0.01, 0.25)], "grey")
            for xw in (lerp(x0, x1, 0.2), lerp(x0, x1, 0.55), lerp(x0, x1, 0.9)):
                wick(g, hinge_pt(xw, 1.0, s))
            p0, p1 = hinge_pt(x0, AIL_XC, s), hinge_pt(x1, AIL_XC, s)
            g.finish(f"{side} {name}", smooth=30, pivot=p0, axis=pair_axis(M((p1 - p0), s).normalized(), s))
        for name, x0, x1 in SPOILERS:
            g = Geo()
            xs = stations(x0, x1, 0.2)
            rows = []
            for x in xs:
                b = te_cut(x) + 0.02
                a = b - (0.62 if x < 6.4 else 0.56) / wing_c(x)
                rows.append([wing_pt(x, lerp(a, b, k / 6), 1, s) + V((0, 0, 0.006)) for k in range(7)])
            bot = [[p - V((0, 0, 0.016)) for p in row] for row in rows]
            g.strip(rows, "grey", toward=V((0, 0, 60)))
            g.strip(bot, "door_in", toward=V((0, 0, -60)))
            pc = sum((p for r in rows for p in r), V()) / (len(rows) * len(rows[0]))
            for ra, rb in ((rows[0], bot[0]), (rows[-1], bot[-1]), ([r[0] for r in rows], [r[0] for r in bot]), ([r[-1] for r in rows], [r[-1] for r in bot])):
                em = sum(ra, V()) / len(ra)
                g.strip([ra, rb], "seam", toward=em + (em - pc) * 10)
            p0, p1 = rows[0][0], rows[-1][0]
            # its actuator's rod
            m0 = (p0 + p1) / 2
            tube(g, [m0 + V((0, -0.30, -0.012)), m0 + V((0, 0.02, -0.06))], 0.016, "chrome", n=6)
            g.finish(f"{side} {name}", smooth=30, pivot=p0, axis=pair_axis(-M((p1 - p0), s).normalized(), s), angle=SPOILER_UP, recalc=False)
        g = Geo()
        le = wing_sect(W_X1 - 0.05, s)[0]
        g.box(le + V((0, -0.04, 0.0)), (0.07, 0.07, 0.026), "nav_green" if s > 0 else "nav_red")
        g.box(le + V((-0.14 * s, -0.06, 0.0)), (0.04, 0.06, 0.024), "strobe")
        te = hinge_pt(W_X1 - 0.05, 1.0, s)
        g.box(te + V((0, 0.05, 0.0)), (0.04, 0.05, 0.018), "tail_white")
        g.finish(side + " nav light", smooth=10)
        # The wing root's fixed leading edge lights (runway turn-off is on the nose leg), and the
        # A320's landing light: retracted into the wing's lower skin, swinging down when switched on.
        g = Geo()
        x = 2.50
        p = wing_pt(x, 0.010, -1, s) + V((0, 0, 0.05))
        g.box(p + V((0, 0.0, 0)), (0.09, 0.02, 0.05), "landing")
        g.finish(side + " wing light", smooth=10)
        g = Geo()
        x, dd = 4.45, 16.35
        c = V((x * s, Y(dd), wing_low(x, dd) - 0.004))
        lathe(g, c, V((0, 0, -1)), [(0.0, 0.0), (0.115, 0.0), (0.115, 0.012), (0.0, 0.012)], "skin", n=20)
        lathe(g, c + V((0, 0, 0.004)), V((0, 0, 1)), [(0.0, 0.0), (0.105, 0.0), (0.09, 0.05), (0.0, 0.06)], "landing", n=20)
        g.finish(side + " landing light", smooth=25, pivot=c + V((0, 0.115, 0)), axis=V((1, 0, 0)), angle=math.radians(85))


# ---------------------------------------------------------------- engines
# CFM LEAP-1A26: 1.98 m (78 in) fan, 18 blades, 5.75 m out, the inlet lip 11.14 m aft of the
# nose (the AC); the nacelle 0.47 m off the ground, 2.69 m across at its
# widest, its cowl ending at d 14.87, the core nozzle at 15.73, the plug at
# 16.37 (traced). The axis droops aft, 2.5 degrees. The aft cowl is the
# one-piece "O-duct" reverser: it slides aft and uncovers the cascades.
NAC_X, NAC_H = 5.75, 1.815
NAC_TILT = 0.040
NAC_PROFILE = [(11.17, 1.105), (11.21, 1.150), (11.30, 1.195), (11.45, 1.235), (11.70, 1.275), (12.05, 1.315), (12.45, 1.338), (12.85, 1.345), (13.25, 1.335), (13.42, 1.325)]
SLEEVE = [(13.44, 1.323), (13.80, 1.285), (14.15, 1.225), (14.50, 1.145), (14.75, 1.070), (14.87, 1.030)]
SLEEVE_TRAVEL = 0.52
LIP_IN = 1.000
FAN_D = 12.02
FAN_R, HUB_R = 0.985, 0.30
CORE = [(13.75, 0.745), (14.20, 0.755), (14.60, 0.735), (14.87, 0.700), (15.25, 0.610), (15.55, 0.525), (15.73, 0.475)]
CORE_IN = 0.40
PLUG = (15.50, 16.37, 0.30)
PYLON = [(2.50, 13.60, 15.95, 0.13), (3.02, 12.55, 16.60, 0.17), (3.20, 13.60, 16.95, 0.17), (3.42, 15.00, 17.20, 0.15)]


def nac_c(s, d):
    return P(NAC_X * s, d, NAC_H - NAC_TILT * (d - 12.4))


def nac_ring(s, d, r, n=56, squash=0.0):
    c = nac_c(s, d)
    return [c + V((r * math.cos(2 * math.pi * k / n), 0, r * math.sin(2 * math.pi * k / n) * (1 - squash * (math.sin(2 * math.pi * k / n) < 0)))) for k in range(n)]


def nacelles():
    for s, side in ((1, "right"), (-1, "left")):
        out = lambda q: q + (q - nac_c(s, CG_D - q.y)).normalized() * 20
        inward = lambda q: nac_c(s, CG_D - q.y)
        g = Geo()
        # the fan cowl, its flattened foot (the gearbox is in it), white forward and coral aft
        sq = lambda d: 0.015
        g.loft([nac_ring(s, d, r) for d, r in NAC_PROFILE], "navy", False, False)
        aim(g, 0, out)
        n0 = len(g.bm.faces)
        lip = [(11.17, 1.105), (11.145, 1.085), (11.138, 1.065), (11.145, 1.045), (11.18, 1.020), (11.27, LIP_IN)]
        g.loft([nac_ring(s, d, r) for d, r in lip], "lip", False, False)
        aim(g, n0, lambda q: q + (q - (nac_c(s, CG_D - q.y) + V((q.x - nac_c(s, 0).x, 0, q.z - nac_c(s, CG_D - q.y).z)).normalized() * 1.062)) * 20)
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, d, r) for d, r in ((11.27, LIP_IN), (11.65, 0.995), (FAN_D + 0.02, 0.993))], "inlet", False, False)
        aim(g, n0, inward)
        g.poly(nac_ring(s, FAN_D + 0.18, 0.995), "pipe", toward=nac_c(s, 0.0))
        # outlet guide vanes behind the fan
        ctr = nac_c(s, FAN_D + 0.16)
        for k in range(24):
            a = 2 * math.pi * k / 24
            u, t = V((math.cos(a), 0, math.sin(a))), V((-math.sin(a), 0, math.cos(a)))
            g.plate([ctr + u * HUB_R + t * 0.02, ctr + u * 0.99 + t * 0.02, ctr + u * 0.99 - t * 0.02 + V((0, 0.05, 0)), ctr + u * HUB_R - t * 0.02 + V((0, 0.05, 0))], u.cross(t).normalized(), 0.004, "core")
        for d0, r0 in ((11.46, 1.238), (13.43, 1.3255)):
            ring0, ring1 = nac_ring(s, d0 - 0.004, r0 + 0.0015), nac_ring(s, d0 + 0.004, r0 + 0.0015)
            n0 = len(g.bm.faces)
            g.loft([ring0, ring1], "seam", False, False)
            aim(g, n0, out)
        # the fan cowls' split lines (top and bottom), latches, the oil service door
        for a in (math.pi / 2, -math.pi / 2):
            for d0, d1 in zip(stations(11.48, 13.40, 0.2), stations(11.48, 13.40, 0.2)[1:]):
                q = []
                for d, w in ((d0, -0.004), (d0, 0.004), (d1, 0.004), (d1, -0.004)):
                    r = pl(NAC_PROFILE, d) + 0.003
                    q.append(nac_c(s, d) + V((w, 0, math.sin(a) * r)))
                g.poly(q, "seam", toward=nac_c(s, d0) + V((0, 0, math.sin(a) * 30)))
        for k in range(44):
            a = 2 * math.pi * (k + 0.5) / 44
            u = V((math.cos(a), 0, math.sin(a)))
            g.box(nac_c(s, 11.50) + u * 1.2435, (0.006, 0.006, 0.004), "steel", (u.cross(V((0, 1, 0))).normalized(), V((0, 1, 0)), u))
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, 13.42, 1.323), nac_ring(s, 13.47, 1.235), nac_ring(s, 14.02, 1.195)], "cascade", False, False)
        aim(g, n0, out)
        for k in range(34):
            a = 2 * math.pi * k / 34
            u = V((math.cos(a), 0, math.sin(a)))
            g.box(nac_c(s, 13.74) + u * 1.225, (0.010, 0.24, 0.022), "core", (u.cross(V((0, 1, 0))).normalized(), V((0, 1, 0)), u))
        for d in (13.56, 13.66, 13.76, 13.86, 13.96):
            n0 = len(g.bm.faces)
            g.loft([nac_ring(s, d, 1.228, 48), nac_ring(s, d + 0.02, 1.243, 48)], "core", False, False)
            aim(g, n0, out)
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, d, r) for d, r in CORE], "core", False, False)
        aim(g, n0, out)
        n0 = len(g.bm.faces)
        g.loft([nac_ring(s, CORE[-1][0], CORE[-1][1]), nac_ring(s, CORE[-1][0] + 0.004, CORE_IN), nac_ring(s, CORE[-1][0] - 0.45, CORE_IN + 0.05)], "nozzle_in", False, False)
        aim(g, n0, inward)
        lathe(g, nac_c(s, PLUG[0]), V((0, -1, -NAC_TILT)), [(PLUG[2], 0.0), (PLUG[2] * 0.98, 0.18), (PLUG[2] * 0.80, 0.42), (PLUG[2] * 0.42, 0.68), (0.05, 0.82), (0.0, PLUG[1] - PLUG[0])], "exhaust", n=28, caps=(True, False))

        def pylon(u):
            k = min(int(u * (len(PYLON) - 1)), len(PYLON) - 2)
            t = u * (len(PYLON) - 1) - k
            a, b = PYLON[k], PYLON[k + 1]
            h, le, te = lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)
            return (P(NAC_X * s, le, h), te - le, V((0, -1, 0)), V((1, 0, 0))), lerp(a[3], b[3], t)
        rings = []
        for k in range(16):
            sc, ht = pylon(k / 15)
            rings.append(foil_ring(sc, 2 * ht / sc[1], 0.0, 1.0, 16))
        g.loft(rings, "skin")
        # the pylon's aft fairing under the wing
        a = math.radians(38)
        for sd in (-s,):
            u = V((sd * math.cos(a), 0, math.sin(a)))
            b0, b1 = nac_c(s, 11.95) + u * 1.29, nac_c(s, 13.05) + u * 1.335
            g.plate([b0, b1, b1 + u * 0.035 + V((0, 0.04, 0)), b0 + u * 0.18 + V((0, -0.35, 0))], u.cross(V((0, 1, 0))).normalized(), 0.006, "skin")
        g.finish(side + " nacelle", smooth=35, recalc=False)

        # The fan: 18 wide-chord composite blades, swept and twisted, on a conical spinner with its swirl.
        g = Geo()
        fc = nac_c(s, FAN_D)
        lathe(g, fc + V((0, -0.02, 0)), V((0, -1, 0)), [(0.0, -0.50), (0.05, -0.45), (0.14, -0.31), (0.22, -0.17), (0.28, -0.05), (HUB_R, 0.0), (HUB_R, 0.14)], "spinner", n=28, caps=(False, False))
        sw = []
        for k in range(22):
            t = k / 21
            r = lerp(0.03, 0.21, t)
            cone = [(0.0, -0.50), (0.05, -0.45), (0.14, -0.31), (0.22, -0.17), (0.28, -0.05)]
            a, pair = 4.2 * t, []
            for rr, aa in ((r, a), (r + 0.012 + 0.02 * t, a + 0.05)):
                pair.append(fc + V((rr * math.cos(aa), -0.016 - pl(cone, rr), rr * math.sin(aa))))
            sw.append(pair)
        g.strip([[p for p, _ in sw], [q for _, q in sw]], "swirl", toward=fc + V((0, 30, 0)))
        for k in range(18):
            a = 2 * math.pi * (k + 0.5) / 18
            rows_a, rows_b = [], []
            for j in range(9):
                t = j / 8
                r = lerp(HUB_R - 0.01, FAN_R, t)
                tw = math.radians(lerp(28, 64, t ** 0.8))      # stagger from the axis
                chord = lerp(0.23, 0.34, smoothstep(0.0, 0.6, t)) * (1.0 - 0.10 * smoothstep(0.85, 1.0, t))
                sweep = 0.05 * math.sin(math.pi * min(t / 0.65, 1.0)) - 0.09 * smoothstep(0.6, 1.0, t)
                lean = 0.05 * smoothstep(0.5, 1.0, t)
                row_f, row_b = [], []
                for i in range(6):
                    f = i / 5 - 0.5
                    camber = 0.020 * (1 - 4 * f * f)
                    ax = f * chord * math.cos(tw) + sweep * 1.0
                    tn = f * chord * math.sin(tw) + camber
                    ang = a + (tn + lean) / r
                    th = 0.010 * (1 - 4 * f * f) * lerp(1.4, 0.5, t) + 0.0012
                    c = V((r * math.cos(ang), 0, r * math.sin(ang)))
                    tdir = V((-math.sin(ang), 0, math.cos(ang)))
                    q = fc + c + V((0, -ax, 0))
                    row_f.append(q + tdir * th * 0.5)
                    row_b.append(q - tdir * th * 0.5)
                rows_a.append(row_f + row_b[::-1])
            g.loft(rows_a, "fan", True, True)
        g.finish(side + " fan", smooth=35, pivot=fc, axis=V((0, -1, 0)))

        g = Geo()
        g.loft([nac_ring(s, d, r) for d, r in SLEEVE], "navy", False, False)
        aim(g, 0, out)
        n0 = len(g.bm.faces)
        thick = lambda d: lerp(0.075, 0.012, (d - SLEEVE[0][0]) / (SLEEVE[-1][0] - SLEEVE[0][0]))
        g.loft([nac_ring(s, d, r - thick(d)) for d, r in SLEEVE], "nozzle_in", False, False)
        aim(g, n0, inward)
        last = SLEEVE[-1]
        g.loft([nac_ring(s, last[0], last[1]), nac_ring(s, last[0], last[1] - thick(last[0]))], "lip", False, False)
        g.loft([nac_ring(s, SLEEVE[0][0], SLEEVE[0][1] - 0.06), nac_ring(s, SLEEVE[0][0], SLEEVE[0][1])], "door_in", False, False)
        g.finish(side + " reverser", smooth=35, pivot=nac_c(s, SLEEVE[0][0]), axis=V((0, -1, -NAC_TILT)), angle=SLEEVE_TRAVEL, recalc=False)


# ---------------------------------------------------------------- tail
# Traced off the AC: the tailplane's leading edge swept 33 degrees, 12.45 m
# span, 3.81 m of chord on the centreline, 1.12 m at the tips, whose height
# is 5.35 m; it trims about its hinge near the spar. The fin 5.87 m tall over
# the fuselage, its tip 11.78 m up, its leading edge swept 40 degrees.
STAB_APEX, STAB_TAN = 31.52, 0.6525
STAB_X1, STAB_C0, STAB_C1 = 6.225, 3.81, 1.12
STAB_DIH = math.tan(math.radians(6.0))
STAB_H0 = 5.35 - 6.225 * STAB_DIH
STAB_PIVOT = (34.55, 4.74)
ELEVATOR = (0.98, 5.95, 0.69)
FIN_ROOT, FIN_TOP = 5.80, 11.78
FIN_LE = (29.89, 35.00)
FIN_TE = (35.38, 36.71)
FIN_T = (0.56, 0.20)
RUDDER = (6.02, 11.55, 0.70)


def fin_main_le(h):
    return FIN_LE[0] + (h - FIN_ROOT) * (FIN_LE[1] - FIN_LE[0]) / (FIN_TOP - FIN_ROOT)


def fin_le(h):
    return min(fin_main_le(h), 28.75 + (h - 5.90) * 3.0) + 0.35 * smoothstep(11.55, FIN_TOP, h) ** 2


def fin_te(h):
    return FIN_TE[0] + (h - FIN_ROOT) * (FIN_TE[1] - FIN_TE[0]) / (FIN_TOP - FIN_ROOT)


def fin_sect(h):
    return P(0, fin_le(h), h), fin_te(h) - fin_le(h), V((0, -1, 0)), V((1, 0, 0))


def fin_hinge(h):
    xd = fin_te(h) - (1 - RUDDER[2]) * (fin_te(h) - fin_main_le(h))
    return (xd - fin_le(h)) / (fin_te(h) - fin_le(h))


def fin_t(h):
    c = fin_te(h) - fin_le(h)
    th = lerp(FIN_T[0], FIN_T[1], min(max((h - FIN_ROOT) / (FIN_TOP - FIN_ROOT), 0.0), 1.0))
    return min(0.11, th / c)


FIN_FILLET_R = 0.28
FIN_FILLET_TOP = 6.75
FIN_M = 48


def fin_ring(h, a, b):
    ring = foil_ring(fin_sect(h), fin_t(h), a, b, FIN_M)
    if h > FIN_FILLET_TOP:
        return ring
    n = len(ring) // 2
    xs = [a + (b - a) * (1 - math.cos(math.pi * k / FIN_M)) / 2 for k in range(FIN_M + 1)]
    xs = xs + xs[::-1]
    c = fin_te(h) - fin_le(h)
    out = []
    for k, p in enumerate(ring):
        sgn = 1 if k < n else -1
        p = V((abs(p.x) * sgn, p.y, p.z))
        xi = xs[k] * c
        R = FIN_FILLET_R * smoothstep(0.0, 0.5, xi) * (1.0 - smoothstep(c - 2.2, c, xi))
        out.append(flare(p, V((sgn, 0, 0)), V((0, 0, 1)), R))
    return out


def stab_sect(x):
    ax = abs(x)
    tip = 0.30 * smoothstep(5.95, STAB_X1, ax) ** 2
    c = lerp(STAB_C0, STAB_C1, ax / STAB_X1)
    return P(x, STAB_APEX + STAB_TAN * ax + tip, STAB_H0 + STAB_DIH * ax), c - tip, V((0, -1, 0)), V((-STAB_DIH * (1 if x >= 0 else -1), 0, 1)).normalized()


def stab_t(x):
    return lerp(0.105, 0.09, abs(x) / STAB_X1)


def stab_ring(x, a, b, m=16):
    return foil_ring(stab_sect(x), stab_t(x), a, b, m)


def tail():
    g = Geo()
    hs = [5.40, 5.65, 5.80, RUDDER[0], FIN_FILLET_TOP] + stations(6.10, RUDDER[1], 0.45) + [FIN_TOP - 0.14, FIN_TOP - 0.06, FIN_TOP]
    hs = sorted(set(round(h, 4) for h in hs))
    for a, b in zip(hs, hs[1:]):
        rud = RUDDER[0] <= a and b <= RUDDER[1]
        sub = stations(a, b, 0.05) if a < FIN_FILLET_TOP else [a, b]
        g.loft([fin_ring(h, 0.0, fin_hinge(h) if rud else 1.0) for h in sub], "navy")
    # the HF antenna's strip along the leading edge
    for h0, h1 in zip(stations(7.2, 11.2, 0.5), stations(7.2, 11.2, 0.5)[1:]):
        a, b = fin_sect(h0)[0], fin_sect(h1)[0]
        tube(g, [a + V((0, -0.01, 0)), b + V((0, -0.01, 0))], 0.012, "lip", n=6)
    g.finish("fin")
    g = Geo()
    g.loft([foil_ring(fin_sect(h), fin_t(h), fin_hinge(h) + 0.008, 1.0, 12) for h in stations(RUDDER[0] + 0.01, RUDDER[1] - 0.01, 0.3)], "navy")
    for t in (0.40, 0.60, 0.80, 0.97):
        le, c, cdir, _ = fin_sect(lerp(RUDDER[0], RUDDER[1], t))
        wick(g, le + cdir * c, up=V((1, 0, 0)))
    p0, p1 = hinge(fin_sect, RUDDER[0], fin_hinge(RUDDER[0])), hinge(fin_sect, RUDDER[1], fin_hinge(RUDDER[1]))
    g.finish("rudder", pivot=p0, axis=(p1 - p0).normalized())
    # The trimming tailplane, in one piece through the tail cone.
    g = Geo()
    x0, x1, xh = ELEVATOR
    cuts = [-STAB_X1, -x1, -x0, x0, x1, STAB_X1]
    for k, (a, b) in enumerate(zip(cuts, cuts[1:])):
        xb = xh if k in (1, 3) else 1.0
        xs = sorted(set(round(x, 4) for x in stations(a, b, 0.25 if k in (1, 2, 3) else 0.05)))
        g.loft([stab_ring(x, 0.0, xb, 24) for x in xs], "skin", k == 0, k == 4)
    for s in (1, -1):
        # the sealing plate at the root (it slides on the tail cone's side), the logo lights
        pts = [P(0.02 * s, d, 0) for d in (0,)]
        g.box(P(0.93 * s, 33.9, STAB_H0 + 0.93 * STAB_DIH), (0.006, 1.25, 0.16), "grey")
        le, c, cdir, up = stab_sect(1.9 * s)
        g.box(le + cdir * (c * 0.22) + up * (c * 0.055), (0.04, 0.06, 0.016), "landing")
    g.finish("stabiliser", pivot=P(0, *STAB_PIVOT), axis=V((1, 0, 0)))
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        g.loft([foil_ring(stab_sect(x * s), stab_t(x), xh + 0.010, 1.0, 10) for x in stations(x0 + 0.01, x1 - 0.01, 0.3)], "skin")
        for t in (0.4, 0.7, 0.95):
            le, c, cdir, _ = stab_sect(lerp(x0, x1, t) * s)
            wick(g, le + cdir * c)
        p0, p1 = hinge(stab_sect, x0, xh), hinge(stab_sect, x1, xh)
        g.finish(side + " elevator", pivot=M(p0, s), axis=pair_axis((p1 - p0).normalized(), s), parent="stabiliser")


# ---------------------------------------------------------------- landing gear (modelled down and locked, the oleos extended)
# (AC 2-9-0.) Mains: twin 46x17R20 tyres 0.927 m apart on a single leg, 2.869 m
# from trunnion to axle with the oleo out, raked 7 degrees, retracting inboard
# 80.5 degrees; stroke 0.470 m. Nose: twin 30x8.8R15, 0.500 m apart, 2.338 m,
# raked 9 degrees, retracting forward 92 degrees; stroke 0.430 m. At rest the
# mains sit 0.36 m and the nose 0.25 m into their strokes (estimates).
NOSE_GROUND, MAIN_GROUND = -0.25, -0.36
NOSE_R, NOSE_HW, NOSE_RIM = 0.381, 0.112, 0.52
MAIN_R, MAIN_HW, MAIN_RIM = 0.584, 0.208, 0.46
NOSE_AXLE_D = 5.03
NOSE_L, NOSE_RAKE, NOSE_SWING = 2.338, math.radians(9.0), math.radians(92.0)
NOSE_TRACK = 0.250
MAIN_X, MAIN_AXLE_D = 3.795, 17.754
MAIN_L, MAIN_RAKE, MAIN_SWING = 2.869, math.radians(7.0), math.radians(80.5)
MAIN_TRACK = 0.46355


def wheel(g, c, r, hw, rim=0.42, fans=False):
    """A tyre (its grooves, its sidewall) on its wheel, across x."""
    rr = r * rim
    prof = [(0.0, -hw * 0.80), (rr, -hw * 0.80), (rr, -hw * 0.92), (r * 0.80, -hw), (r * 0.93, -hw * 0.94), (r * 0.985, -hw * 0.78), (r, -hw * 0.60)]
    for x in (-0.42, 0.0, 0.42):
        prof += [(r, hw * (x - 0.05)), (r - 0.010, hw * (x - 0.04)), (r - 0.010, hw * (x + 0.04)), (r, hw * (x + 0.05))]
    prof += [(r, hw * 0.60), (r * 0.985, hw * 0.78), (r * 0.93, hw * 0.94), (r * 0.80, hw), (rr, hw * 0.92), (rr, hw * 0.80), (0.0, hw * 0.80)]
    lathe(g, c, V((1, 0, 0)), prof, "rubber", n=40)
    for sd in (-1, 1):
        lathe(g, c, V((sd, 0, 0)), [(rr * 1.02, hw * 0.60), (rr * 1.02, hw * 0.93), (rr * 0.95, hw * 0.95), (rr * 0.90, hw * 0.70), (rr * 0.55, hw * 0.62), (rr * 0.45, hw * 0.80), (rr * 0.34, hw * 0.96), (0.0, hw * 0.98)], "hub", n=28, caps=(False, False))
        for k in range(9):
            a = 2 * math.pi * k / 9
            u = V((0, math.cos(a), math.sin(a)))
            lathe(g, c + u * rr * 0.72 + V((sd * hw * 0.645, 0, 0)), V((sd, 0, 0)), [(rr * 0.085, 0.0), (rr * 0.085, 0.012), (0.0, 0.012)], "pipe", n=8, caps=(False, False))
            lathe(g, c + u * rr * 0.26 + V((sd * hw * 0.93, 0, 0)), V((sd, 0, 0)), [(0.010, 0.0), (0.010, 0.016), (0.0, 0.016)], "steel", n=6, caps=(False, False))


def nose_points():
    axle = P(0, NOSE_AXLE_D, NOSE_GROUND + NOSE_R)
    pivot = axle + V((0, -math.sin(NOSE_RAKE), math.cos(NOSE_RAKE))) * NOSE_L
    axis = V((1, 0, 0))
    # (forward and up: the axle swings toward +Y)
    stowed = pivot + Matrix.Rotation(NOSE_SWING, 3, axis) @ (axle - pivot)
    return pivot, axle, stowed, axis


def main_points(s=1):
    axle = P(MAIN_X * s, MAIN_AXLE_D, MAIN_GROUND + MAIN_R)
    pivot = axle + V((0, math.sin(MAIN_RAKE), math.cos(MAIN_RAKE))) * MAIN_L
    axis = V((0, s, 0))
    stowed = pivot + Matrix.Rotation(MAIN_SWING, 3, axis) @ (axle - pivot)
    return pivot, axle, stowed, axis


def fold(a_down, b, pivot, axis, swing, l1, l2, bend):
    """A two-part stay from b (fixed) to a point of the leg: its knee with the
    gear down, the angles its upper arm turns through (about b) and its lower
    arm (about its foot, relative to the leg) to stow."""
    a_up = pivot + Matrix.Rotation(swing, 3, axis) @ (a_down - pivot)

    def knee(a):
        d = a - b
        L = min(d.length, l1 + l2 - 1e-4)
        x = (l1 * l1 - l2 * l2 + L * L) / (2 * L)
        y = math.sqrt(max(l1 * l1 - x * x, 0.0))
        u = d.normalized()
        return b + u * x + u.cross(axis) * (y * bend)

    def ang(p, q):
        """Signed angle about the axis turning p onto q."""
        p = p - axis * p.dot(axis)
        q = q - axis * q.dot(axis)
        return math.atan2(axis.dot(p.cross(q)), p.dot(q))
    k0, k1 = knee(a_down), knee(a_up)
    up = ang(k0 - b, k1 - b)
    low = ang(k0 - a_down, k1 - a_up) - swing
    low = (low + math.pi) % (2 * math.pi) - math.pi
    return k0, up, low


def torque_links(name, leg, oleo, top, foot, out, width, static):
    """Scissors between the strut's collar and the axle: two arms meeting on
    the `out` side, each a piece of its own; `angle` is how far each turns per
    metre the oleo is compressed (fitted at rest, `static` m in)."""
    D = (top - foot).length
    l = D * 0.525
    along = (top - foot).normalized()
    ax = V((1, 0, 0))
    th = lambda c: math.acos(min((D - c) / (2 * l), 1.0))
    knee = foot + along * (D / 2) + out * (l * math.sin(th(0.0)))
    gain = (th(static) - th(0.0)) / static
    for nm, a, b, par in (("upper", top, knee, leg), ("lower", foot, knee, oleo)):
        g = Geo()
        d = (b - a).normalized()
        n = ax.cross(d).normalized()
        for sx in (-1, 1):
            g.plate([a + ax * (sx * width) - n * 0.035, a + ax * (sx * width) + n * 0.035, b + ax * (sx * 0.020) + n * 0.022, b + ax * (sx * 0.020) - n * 0.022], (ax + d * 0.01).normalized(), 0.008, "strut")
        tube(g, [a - ax * (width + 0.02), a + ax * (width + 0.02)], 0.022, "steel", n=8)
        tube(g, [b - ax * 0.035, b + ax * 0.035], 0.018, "steel", n=8)
        g.box(a.lerp(b, 0.45), (width * 0.55, 0.012, 0.012), "strut")
        # (the knee opens outward as the oleo shortens)
        t = Matrix.Rotation(0.05, 3, ax) @ (b - a)
        sg = 1 if t.dot(out) > (b - a).dot(out) else -1
        g.finish(f"{name} {nm} link", pivot=a, axis=ax * sg, angle=gain, parent=par)


def skin_patch(g, s, x0, x1, y0, y1, zf, drop, t, nx, ny, mat="skin"):
    n0 = len(g.bm.faces)
    ys = [lerp(y0, y1, k / ny) for k in range(ny + 1)]
    lo = [[g.bm.verts.new(V((s * x, y, zf(x, y) - drop))) for x in (lerp(x0, x1, (1 - math.cos(math.pi * k / nx)) / 2) for k in range(nx + 1))] for y in ys]
    hi = [[g.bm.verts.new(v.co + V((0, 0, t))) for v in row] for row in lo]
    for j in range(ny):
        for i in range(nx):
            g.face([lo[j][i], lo[j][i + 1], lo[j + 1][i + 1], lo[j + 1][i]], mat)
            g.face([hi[j][i], hi[j + 1][i], hi[j + 1][i + 1], hi[j][i + 1]], "door_in")
    rim = [(j, 0) for j in range(ny)] + [(ny, i) for i in range(nx)] + [(j, nx) for j in range(ny, 0, -1)] + [(0, i) for i in range(nx, 0, -1)]
    for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
        g.face([lo[ja][ia], lo[jb][ib], hi[jb][ib], hi[ja][ia]], "door_in")
    if (s < 0) != (y1 > y0):
        g.bm.faces.ensure_lookup_table()
        bmesh.ops.reverse_faces(g.bm, faces=g.bm.faces[n0:])
    return [v for row in lo + hi for v in row]


def patch_door(name, s, x0, x1, y0, y1, hinge_x, open_angle, zf, nx=10, ny=12, t=0.025, brackets=(0.2, 0.8)):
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
        g.box(rot @ (h0.lerp(h1, f) + V((0, 0, 0.05))), (0.025, 0.05, 0.045), "well")
    g.finish(name, smooth=30, pivot=h0, axis=axis, angle=-open_angle, recalc=True)


def belly(x, y):
    zs = [fuse_z(y, x, False)] if abs(x) < fuse_row(y)[1] else []
    if abs(x) <= W_X1 and wing_le(abs(x)) < CG_D - y < wing_te(abs(x)):
        zs.append(wing_z(x, y, False))
    return min(zs) if zs else fuse_z(y, x, False)


def arm(g, a, b, r0, r1, m="strut", n=10):
    tube(g, [a, a.lerp(b, 0.08), a.lerp(b, 0.92), b], lambda t: lerp(r0, r1, t) * (1.0 if 0.02 < t < 0.98 else 1.15), m, n=n)


def gear():
    pivot, axle, stowed, ax = nose_points()
    along = (pivot - axle).normalized()
    fwd = V((1, 0, 0)).cross(along).normalized()
    if fwd.y < 0:
        fwd = -fwd
    low = axle + along * 0.92
    ang = NOSE_SWING
    g = Geo()
    tube(g, [pivot + V((-0.34, 0, 0)), pivot + V((0.34, 0, 0))], 0.055, "strut", n=12)
    for sx in (-1, 1):
        arm(g, pivot + V((0.30 * sx, 0, 0)), pivot.lerp(low, 0.55) + V((0.05 * sx, 0, 0)), 0.050, 0.045)
    tube(g, [pivot - along * 0.25, low], 0.085, "strut", n=18)
    lathe(g, low + along * 0.14, -along, [(0.0, 0.0), (0.115, 0.0), (0.115, 0.14), (0.0, 0.14)], "strut", n=18)
    # the steering collar and its two actuators
    c = low + along * 0.30
    lathe(g, c, along, [(0.0, -0.07), (0.125, -0.07), (0.125, 0.07), (0.0, 0.07)], "strut", n=18)
    tube(g, [c + V((-0.30, 0, 0)) + fwd * 0.10, c + V((0.30, 0, 0)) + fwd * 0.10], 0.042, "steel", n=10)
    # the take-off, taxi and runway turn-off lights
    for x, h, r in ((-0.12, 0.62, 0.075), (0.12, 0.62, 0.075), (-0.22, 0.46, 0.055), (0.22, 0.46, 0.055)):
        q = low + along * h + V((x, 0, 0)) + fwd * 0.13
        lathe(g, q - fwd * 0.05, fwd, [(0.0, 0.0), (r * 0.7, 0.0), (r, 0.05), (r, 0.06)], "strut", n=16, caps=(False, False))
        lathe(g, q, fwd, [(r * 0.94, 0.0), (r * 0.5, 0.010), (0.0, 0.014)], "landing", n=16, caps=(False, False))
    for x in (-0.045, 0.045):
        tube(g, [pivot + V((x, 0, 0)) - fwd * 0.09 - along * 0.1, low + V((x, 0, 0)) - fwd * 0.10, axle + along * 0.55 + V((x, 0, 0)) - fwd * 0.11], 0.010, "pipe", n=6)
    # the leg's own door, on its front
    q0, q1 = pivot - along * 0.10 + fwd * 0.16, low + along * 0.75 + fwd * 0.16
    g.finish("nose leg", pivot=pivot, axis=ax, angle=ang)
    a = pivot.lerp(low, 0.60) + fwd * 0.06
    b = P(0, 4.48, 3.02)
    d = (a - b).length
    k0, up, lw = fold(a, b, pivot, ax, ang, d * 0.52, d * 0.485, 1)
    g = Geo()
    for sx in (-1, 1):
        arm(g, b + V((0.22 * sx, 0, 0)), k0 + V((0.05 * sx, 0, 0)), 0.034, 0.032)
    tube(g, [b + V((-0.26, 0, 0)), b + V((0.26, 0, 0))], 0.035, "steel", n=8)
    tube(g, [k0 + V((-0.08, 0, 0)), k0 + V((0.08, 0, 0))], 0.030, "steel", n=8)
    g.finish("nose upper stay", pivot=b, axis=ax, angle=up)
    g = Geo()
    arm(g, a, k0, 0.045, 0.038)
    tube(g, [a + V((-0.09, 0, 0)), a + V((0.09, 0, 0))], 0.035, "steel", n=8)
    g.finish("nose lower stay", pivot=a, axis=ax, angle=lw, parent="nose leg")
    g = Geo()
    tube(g, [low + along * 0.35, axle], 0.062, "chrome", n=16)
    g.box(axle + along * 0.05, (0.075, 0.07, 0.09), "strut")
    tube(g, [axle + V((-NOSE_TRACK - NOSE_HW * 0.8, 0, 0)), axle + V((NOSE_TRACK + NOSE_HW * 0.8, 0, 0))], 0.038, "steel")
    tube(g, [axle + fwd * 0.05, axle + fwd * 0.20], 0.022, "steel", n=8)
    tube(g, [axle + fwd * 0.20 + V((-0.07, 0, 0)), axle + fwd * 0.20 + V((0.07, 0, 0))], 0.020, "steel", n=8)
    g.finish("nose fork", pivot=axle, axis=-along, parent="nose leg")
    torque_links("nose", "nose fork", "nose fork", low + along * 0.10 - fwd * 0.12, axle + along * 0.10 - fwd * 0.08, -fwd, 0.055, 0.25)
    g = Geo()
    for x in (-NOSE_TRACK, NOSE_TRACK):
        wheel(g, axle + V((x, 0, 0)), NOSE_R, NOSE_HW, NOSE_RIM)
    g.finish("nose wheel", pivot=axle, axis=V((1, 0, 0)), parent="nose fork")

    for s, side in ((1, "right"), (-1, "left")):
        pivot, axle, stowed, ax = main_points(s)
        along = (pivot - axle).normalized()
        fwd = V((1, 0, 0)).cross(along).normalized()
        if fwd.y < 0:
            fwd = -fwd
        inb = V((-s, 0, 0))
        ang = MAIN_SWING
        low = axle + along * 0.98
        unstow = Matrix.Translation(pivot) @ Matrix.Rotation(-ang, 4, ax) @ Matrix.Translation(-pivot)
        g = Geo()
        tube(g, [pivot + V((0, 0.34, -0.01)), pivot + V((0, -0.06, -0.01))], 0.065, "strut", n=14)
        # the main fitting: the strut and its forward brace to the trunnion (an A frame)
        tube(g, [pivot - along * 0.06, pivot.lerp(low, 0.35), low], lambda t: pl([(0.0, 0.070), (0.5, 0.100), (1.0, 0.108)], t), "strut", n=20)
        arm(g, pivot + V((0, 0.30, -0.02)), pivot.lerp(low, 0.52) + fwd * 0.04, 0.055, 0.055)
        lathe(g, low + along * 0.16, -along, [(0.0, 0.0), (0.152, 0.0), (0.160, 0.02), (0.160, 0.15), (0.150, 0.18), (0.0, 0.18)], "strut", n=20)
        for t in (0.38, 0.62, 0.8):
            lathe(g, pivot.lerp(low, t), -along, [(0.095, -0.02), (0.112, -0.015), (0.112, 0.015), (0.095, 0.02)], "strut", n=20, caps=(False, False))
        # hydraulic lines down its back, the retraction actuator's horn, the uplock roller
        for dx in (-0.05, 0.0, 0.05):
            tube(g, [pivot + V((dx, 0, 0)) - fwd * 0.13 - along * 0.15, pivot.lerp(low, 0.5) + V((dx, 0, 0)) - fwd * 0.14, low + V((dx, 0, 0)) - fwd * 0.17], 0.011, "pipe", n=6)
        g.box(pivot - along * 0.16 + V((0.10 * s, 0.08, 0.0)), (0.05, 0.05, 0.06), "strut")
        tube(g, [low + along * 0.35 + V((0, 0.05, 0)) - fwd * 0.12, low + along * 0.35 - fwd * 0.20], 0.022, "steel", n=8)
        # the leg's fairing door: the wing's lower skin over its slot, swung down with the leg
        x0, x1, d0, d1 = LEG_SLOT
        for v in skin_patch(g, s, MAIN_BAY[1] + 0.01, x1 - 0.01, Y(d0 + 0.01), Y(d1 - 0.01), belly, 0.005, 0.022, 14, 4, mat="grey"):
            v.co = unstow @ v.co
        for f in (0.45, 0.75):
            q = pivot.lerp(low, f)
            tube(g, [q, q + V((0.20 * s, 0, 0))], 0.020, "strut", n=6)
        g.finish(side + " main leg", pivot=pivot, axis=ax, angle=ang)

        # The folding side stay, inboard, and its lock stay.
        a = pivot.lerp(low, 0.66)
        b = P(2.50 * s, 17.42, 2.74)
        d = (a - b).length
        k0, up, lw = fold(a, b, pivot, ax, ang, d * 0.50, d * 0.505, 1)
        g = Geo()
        arm(g, b, k0, 0.055, 0.050)
        tube(g, [b + V((0, 0.12, 0)), b - V((0, 0.12, 0))], 0.05, "steel", n=8)
        tube(g, [k0 + V((0, 0.07, 0)), k0 - V((0, 0.07, 0))], 0.042, "steel", n=8)
        g.finish(side + " main upper stay", pivot=b, axis=ax, angle=up)
        g = Geo()
        arm(g, a, k0, 0.055, 0.050)
        tube(g, [a + V((0, 0.09, 0)), a - V((0, 0.09, 0))], 0.045, "steel", n=8)
        g.finish(side + " main lower stay", pivot=a, axis=ax, angle=lw, parent=side + " main leg")

        g = Geo()
        tube(g, [low + along * 0.50, axle + along * 0.08], 0.088, "chrome", n=18)
        g.box(axle + along * 0.05, (0.11, 0.10, 0.11), "strut")
        tube(g, [axle + V((-MAIN_TRACK - MAIN_HW * 0.75, 0, 0)), axle + V((MAIN_TRACK + MAIN_HW * 0.75, 0, 0))], 0.060, "steel", n=14)
        for k in (-1, 1):
            # the brake: torque plate, carbon stack, its pistons and its line
            lathe(g, axle + V((k * (MAIN_TRACK - MAIN_HW * 1.10), 0, 0)), V((k, 0, 0)), [(0.0, 0.0), (0.225, 0.0), (0.235, 0.02), (0.235, 0.30), (0.0, 0.30)], "brake", n=26)
            for j in range(7):
                th = 2 * math.pi * j / 7
                lathe(g, axle + V((k * (MAIN_TRACK - MAIN_HW * 1.10), math.cos(th) * 0.165, math.sin(th) * 0.165)), V((-k, 0, 0)), [(0.034, 0.0), (0.034, 0.05), (0.0, 0.055)], "steel", n=10, caps=(False, False))
            tube(g, [axle + V((k * 0.12, 0, 0)) + along * 0.16 - fwd * 0.10, axle + V((k * 0.20, -0.16, 0.10)), axle + V((k * (MAIN_TRACK - MAIN_HW * 1.15), -0.14, 0.06))], 0.010, "pipe", n=6)
        g.finish(side + " main oleo", pivot=axle, axis=along, parent=side + " main leg")
        torque_links(side + " main", side + " main leg", side + " main oleo", low + along * 0.06 + fwd * 0.16, axle + along * 0.12 + fwd * 0.10, fwd, 0.075, 0.36)
        g = Geo()
        for k in (-1, 1):
            wheel(g, axle + V((k * MAIN_TRACK, 0, 0)), MAIN_R, MAIN_HW, MAIN_RIM)
        g.finish(side + " main wheels", pivot=axle, axis=V((1, 0, 0)), parent=side + " main oleo")
        print(f"{side} main gear: pivot d {CG_D - pivot.y:.2f} h {pivot.z + CG_H:.2f}, axle stowed at x {stowed.x:.2f} d {CG_D - stowed.y:.2f} h {stowed.z + CG_H:.2f}")
    p, a, st, _ = nose_points()
    print(f"nose gear: pivot d {CG_D - p.y:.2f} h {p.z + CG_H:.2f}, axle stowed at d {CG_D - st.y:.2f} h {st.z + CG_H:.2f}")


NOSE_DOOR_SPLIT = 4.45


def doors():
    d0, d1, hw, _ = NOSE_WELL
    bx0, bx1, by0, by1, _ = MAIN_BAY
    gap = 0.008
    for s, side in ((1, "right"), (-1, "left")):
        zf = lambda x, y: fuse_z(y, x, False)
        patch_door(side + " nose gear door", s, gap, hw - gap, Y(d0 + gap), Y(NOSE_DOOR_SPLIT - gap), hw, math.radians(95), zf, ny=14, brackets=(0.3, 0.9))
        patch_door(side + " aft nose gear door", s, gap, hw - gap, Y(NOSE_DOOR_SPLIT + gap), Y(d1 - gap), hw, math.radians(88), zf, ny=10)
        patch_door(side + " main gear door", s, bx0 + gap, bx1 - gap, Y(by0 + gap), Y(by1 - gap), bx0, math.radians(84), belly, nx=14, ny=12)


def gear_local(obs, n, g):
    o = obs[n]
    a = o.get("angle", 0.0)
    if abs(a) < 1e-6:
        return Matrix.Identity(4)
    if n.endswith(" leg") or n.endswith(" stay"):
        a *= 1 - smoothstep(0.15, 0.85, g)
    elif n.endswith("aft nose gear door"):
        a *= 1 - smoothstep(0.0, 0.15, g)
    elif n.endswith("gear door"):
        a *= 1 - smoothstep(0.0, 0.15, g) * (1 - smoothstep(0.88, 1.0, g))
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

    gear = [n for n in obs if "door" not in n and not n.startswith("ctl ") and any(k in n for k in ("leg", "oleo", "wheel", "fork", "stay", "link"))]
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


# ---------------------------------------------------------------- the flight deck
# Laid out from photographs of the A320's (estimates throughout but the
# pilot's eye, the AC's: 2.41 m aft of the nose, 4.56 m up, 0.53 m out).
# Everything static is one of a few pieces ("instrument panel",
# "glareshield", "pedestal", "overhead panel", "flight deck lining", "crew
# seats"); everything that moves or is a mouse target is a piece of its own
# ("ctl ..."), its pivot where the hand takes it.
DECK_FLOOR = FLOOR_H
EYE = P(-0.53, 2.41, 4.56)
LEG_H, TITLE_HH = 0.0034, 0.0042
LABELS = {}
SMALL = {}


class Face:
    """A panel's face: an origin, right, up, out."""

    def __init__(self, o, up, ax=V((1, 0, 0))):
        self.o, self.ax, self.ay = o, ax.normalized(), up.normalized()
        self.n = self.ax.cross(self.ay).normalized()

    def at(self, u, v, h=0.0):
        return self.o + self.ax * u + self.ay * v + self.n * h

    def basis(self, rot=0.0):
        c, s = math.cos(rot), math.sin(rot)
        return (self.ax * c + self.ay * s, self.ay * c - self.ax * s, self.n)


def uv_quad(g, c, ax, ay, hx, hy, mat, uvs):
    lay = g.bm.loops.layers.uv.get("uv") or g.bm.loops.layers.uv.new("uv")
    vs = [g.bm.verts.new(c + ax * (u * hx) + ay * (v * hy)) for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    f = g.face(vs, mat)
    for l, (u, v) in zip(f.loops, ((-1, -1), (1, -1), (1, 1), (-1, 1))):
        l[lay].uv = (u * uvs, v)


def legend(c, ax, ay, hx, hy, style, text, dark=False):
    """A printed legend: a quad of the object "label|style|text" (uv.x = its aspect)."""
    key = ("label|%s|%s" % (style, text), dark)
    g = LABELS.setdefault(key, Geo())
    uv_quad(g, c, ax, ay, hx, hy, "key" if dark else "plate", hx / hy)


def word(f, u, v, hh, s, dark=False, style="TEXT", lift=0.0048):
    if not s:
        return
    n = len(s)
    if n > 15:
        a, b = s[:n // 2].rsplit(" ", 1)[0] if " " in s[:n // 2] else s[:15], None
        b = s[len(a):].strip()
        word(f, u, v + hh * 0.75, hh * 0.8, a, dark, style, lift)
        word(f, u, v - hh * 0.75, hh * 0.8, b, dark, style, lift)
        return
    hw = (n * 1.45 - 0.45) * hh * 0.25 + hh * 0.3
    legend(f.at(u, v, lift), f.ax, f.ay, hw, hh * 0.72, style, s, dark)


def label(f, u, v, room, s, hmax=LEG_H, lift=0.0048):
    if s:
        n = min(len(s), 15)
        word(f, u, v, min(room * 0.47 / ((n * 1.45 - 0.45) * 0.25 + 0.3), hmax), s, lift=lift)


def rbox(g, c, h, m, basis, r=None):
    """A box with its upper edges chamfered."""
    ax, ay, az = basis
    r = min(h[0], h[1], h[2]) * 0.45 if r is None else r
    rings = []
    for z, k in ((-h[2], 0.0), (h[2] - r, 0.0), (h[2], r)):
        rings.append([c + ax * (sx * (h[0] - k)) + ay * (sy * (h[1] - k)) + az * z for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    g.loft(rings, m, False, True)


def plate_on(g, f, u0, v0, u1, v1, m="plate", t=0.004, screws=True):
    """A panel plate standing proud, a quarter-turn fastener in each corner."""
    rbox(g, f.at((u0 + u1) / 2, (v0 + v1) / 2, t / 2), ((u1 - u0) / 2 - 0.0012, (v1 - v0) / 2 - 0.0012, t / 2), m, f.basis(), 0.0015)
    if screws:
        for u in (u0 + 0.006, u1 - 0.006):
            for v in (v0 + 0.006, v1 - 0.006):
                lathe(g, f.at(u, v, t), f.n, [(0.0028, 0.0), (0.0024, 0.0008), (0.0, 0.0008)], "screw", n=8, caps=(False, False))


def pb(g, f, u, v, hw, top="", bot="", base=0.004):
    """An Airbus square pushbutton: bezel, dark cap, its two legends."""
    rbox(g, f.at(u, v, base + 0.002), (hw + 0.0018, hw + 0.0018, 0.002), "bezel", f.basis(), 0.0008)
    rbox(g, f.at(u, v, base + 0.005), (hw, hw, 0.003), "key", f.basis(), 0.0010)
    for s, dv in ((top, 0.45), (bot, -0.45)):
        if s:
            legend(f.at(u, v + dv * hw, base + 0.0083), f.ax, f.ay, hw * 0.92, hw * 0.42, "PB", s, True)


def keycap(g, f, u, v, hw, hh, s="", base=0.0, m="key"):
    rbox(g, f.at(u, v, base + 0.002), (hw, hh, 0.002), m, f.basis(), 0.0008)
    if s:
        legend(f.at(u, v, base + 0.0043), f.ax, f.ay, hw * 0.88, hh * 0.8, "KEY", s, True)


def knob(g, f, u, v, r, ang=0.0, m="knob", base=0.004, hgt=1.5):
    c = f.at(u, v, base)
    lathe(g, c, f.n, [(r * 1.25, 0.0), (r * 1.25, r * 0.25), (r, r * 0.38), (r * 0.94, r * hgt * 0.9), (r * 0.8, r * hgt), (0.0, r * hgt)], m, n=18, caps=(False, False))
    b = f.basis(ang)
    g.box(c + f.n * (r * hgt + 0.0002) + b[1] * (r * 0.45), (r * 0.09, r * 0.40, 0.0003), "mask" if m == "knob" else "white", b)


def selector(g, f, u, v, r, ang=0.0, base=0.004):
    c = f.at(u, v, base)
    lathe(g, c, f.n, [(r * 1.25, 0.0), (r * 1.25, r * 0.25), (r * 1.05, r * 0.32), (0.0, r * 0.34)], "knob", n=18, caps=(False, False))
    b = f.basis(ang)
    rbox(g, c + f.n * (r * 0.75), (r * 0.36, r * 1.12, r * 0.42), "knob", b, r * 0.15)
    g.box(c + f.n * (r * 1.18) + b[1] * (r * 0.6), (r * 0.07, r * 0.42, 0.0003), "mask", b)


def toggle(g, f, u, v, ang=0.35, base=0.004, r=0.006):
    c = f.at(u, v, base)
    lathe(g, c, f.n, [(r, 0.0), (r, 0.0025), (r * 0.55, 0.004), (0.0, 0.004)], "steel", n=12, caps=(False, False))
    d = (f.n + f.ay * math.tan(ang)).normalized()
    tube(g, [c, c + d * 0.012, c + d * 0.021], lambda t: 0.0022 + 0.0016 * t, "knob", n=8)


def guard(g, f, u, v, hw, m="red", base=0.004):
    b = f.basis()
    for s in (-1, 1):
        g.box(f.at(u + s * hw, v, base + 0.008), (0.0012, hw * 1.2, 0.008), m, b)
    g.box(f.at(u, v, base + 0.0165), (hw + 0.0012, hw * 1.2, 0.0008), m, b)


def screen(g, f, u, v, hx, hy, num, lift=0.0005):
    uv_quad(g, f.at(u, v, lift), f.ax, f.ay, hx, hy, f"scr{num}", 1.0)


def du(g, f, u, v, num, half=0.079, rim=0.013):
    """A display unit: its bezel with rounded corners and its sunken glass."""
    b = f.basis()
    o, i = half + rim, half
    ring = lambda k, h: [f.at(u + x, v + y, h) for x, y in fillet([(-k, -k), (k, -k), (k, k), (-k, k)], 0.010, 4)]
    g.loft([ring(o, -0.02), ring(o, 0.006), ring(o - 0.003, 0.009), ring(i + 0.002, 0.009), ring(i, 0.003)], "bezel", False, False)
    g.poly(ring(i + 0.001, 0.0028), "mask", f.at(u, v, 1.0))
    screen(g, f, u, v, half, half, num, 0.0032)
    for s in (-1, 1):
        lathe(g, f.at(u + s * (o - 0.006), v + o - 0.006, 0.009), f.n, [(0.0022, 0.0), (0.0, 0.0006)], "screw", n=8, caps=(False, False))


def ctl(name, g, pivot, axis=V((1, 0, 0)), angle=0.0, parent=None, smooth=38.0):
    g.finish("ctl " + name, smooth=smooth, pivot=pivot, axis=axis, angle=angle, parent=parent)


def prism(g, x0, x1, prof, m):
    """A block between x0 and x1 with this (d, h) profile."""
    g.loft([[P(x, d, h) for d, h in prof] for x in (x0, x1)], m)


# The inside of the nose's skin, INSET in from it, and what it is lined with.
DECK_IN = 0.085
D_FWD, D_AFT = 1.32, 4.36


def deck_ring(d, k=DECK_IN, n=RING_N):
    out = []
    for p in ring_at(Y(d), n):
        q = inner(p, k)
        if q.z < Z(DECK_FLOOR):
            # (cut off flat at the floor)
            w = inner_hw(d, DECK_FLOOR, k)
            q = V((max(-w, min(w, q.x * 1.6)), q.y, Z(DECK_FLOOR)))
        out.append(q)
    return out


def inner_hw(d, h, k=DECK_IN):
    return max(fuse_hw(Y(d), Z(h)) - k * 1.02, 0.02)


def lining():
    g = Geo()
    ds = stations(D_FWD, D_AFT, 0.06)
    g.loft([deck_ring(d) for d in ds], "lining", True, False)
    ob = g.finish("flight deck lining", recalc=False)
    cut = []
    for s in (1, -1):
        cut.append(window_cutter("lining cut", windshield_pts(s), out=0.05, inn=0.30))
        for k in range(2):
            cut.append(window_cutter("lining cut", side_window_pts(s, k), out=0.05, inn=0.30))
    boolean(ob, cut)
    drop_faces(ob)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bm.normal_update()
    for f in bm.faces:
        c = f.calc_center_median()
        if f.normal.dot(P(0, min(max(CG_D - c.y, 1.8), 3.8), 4.2) - c) < 0:
            f.normal_flip()
    bm.to_mesh(ob.data)
    bm.free()
    # the reveals from the lining to the panes, and their dark seals
    g = Geo()
    for s in (1, -1):
        for pts in [windshield_pts(s, 0.03)] + [side_window_pts(s, k, 0.03) for k in range(2)]:
            n = len(pts)
            c = sum(pts, V()) / n
            rows = [[], [], []]
            for p in pts:
                q = inner(p, DECK_IN + 0.004)
                rows[0].append(inner(p, 0.012))
                rows[1].append(q)
                rows[2].append(q + (q - inner(c, DECK_IN)).normalized() * 0.022 - (p - fuse_axis(p.y)).normalized() * 0.004)
            for a, b, m in ((rows[0], rows[1], "trim"), (rows[1], rows[2], "lining_dk")):
                n0 = len(g.bm.faces)
                g.loft([a, b], m, False, False)
                aim(g, n0, (lambda q, c=c: inner(c, 0.05)) if m == "trim" else (lambda q: q + (fuse_axis(q.y) - q)))
    # grab handles by the windshield posts, the sliding windows' cranks
    for s in (1, -1):
        a, b = inner(side_pt(1.88, 4.78, s), 0.12), inner(side_pt(2.10, 4.83, s), 0.12)
        tube(g, [inner(a, -0.04), a, b, inner(b, -0.04)], 0.011, "handle", n=8)
        c = inner(side_pt(2.36, 4.07, s), DECK_IN + 0.02)
        g.box(c, (0.018, 0.085, 0.035), "lining_dk")
        c2 = inner(c, 0.03)
        lathe(g, c, V((-s, 0, 0)), [(0.016, 0.0), (0.016, 0.03), (0.0, 0.03)], "steel", n=14, caps=(False, False))
        tube(g, [c2, c2 + V((-0.012 * s, 0.075, 0.0)), c2 + V((-0.045 * s, 0.078, 0.0))], 0.008, "handle", n=8)
        # sun visor on its rail
        a, b = inner(top_pt(top_d(0.30, 4.93), 0.30 * s), 0.115), inner(top_pt(top_d(0.78, 4.90), 0.78 * s), 0.115)
        tube(g, [a, b], 0.006, "steel", n=6)
        a2, b2 = (inner(top_pt(CG_D - q.y + 0.19, q.x), 0.115) for q in (a, b))
        g.plate([a, b, b2, a2], (b - a).cross(a2 - a), 0.0025, "mask")
        # air gasper, map light, oxygen mask box, headset hook on the side wall
        c = inner(side_pt(3.05, 4.02, s), DECK_IN + 0.012)
        g.box(c, (0.02, 0.10, 0.07), "lining_dk")
        g.box(inner(c, 0.018), (0.004, 0.08, 0.05), "trim")
        c = inner(side_pt(2.95, 4.92, s), DECK_IN + 0.02)
        ball(g, c, 0.028, "trim", n=12)
        lathe(g, inner(c, 0.02), (fuse_axis(c.y) - c), [(0.018, 0.0), (0.018, 0.012), (0.0, 0.010)], "reading", n=12, caps=(False, False))
        for dd in (2.62, 3.4):
            c = inner(side_pt(dd, 3.95, s), DECK_IN + 0.006)
            lathe(g, c, V((-s, 0, 0)), [(0.034, 0.0), (0.034, 0.012), (0.024, 0.018), (0.0, 0.012)], "mask", n=16, caps=(False, False))
    join(ob, g.finish("tmp", recalc=False))
    # centre post cover, floor, aft bulkhead with its door, coat locker, jump seats, steps
    g = Geo()
    g.plate([P(x, d, DECK_FLOOR) for x, d in ((-inner_hw(1.5, 3.46), 1.40), (inner_hw(1.5, 3.46), 1.40), (inner_hw(2.6, 3.46), 2.6), (inner_hw(4.36, 3.46), 4.36), (-inner_hw(4.36, 3.46), 4.36), (-inner_hw(2.6, 3.46), 2.6))], V((0, 0, 1)), 0.004, "floor")
    # the bulkhead as a frame round the doorway (0.60 wide, 1.86 high)
    d = D_AFT
    ring = [p for p in deck_ring(d, DECK_IN - 0.01, 96)]
    cen = P(0, d, 4.4)
    door = [(-0.31, 0.0), (0.31, 0.0), (0.31, 1.87), (-0.31, 1.87)]
    import mathutils
    outer2 = [(p.x, p.z) for p in ring]
    hole = [(x, Z(DECK_FLOOR + y)) for x, y in door]
    tris = mathutils.geometry.delaunay_2d_cdt([V(q) for q in outer2 + hole], [], [list(range(len(outer2))), list(range(len(outer2), len(outer2) + 4))], 0, 1e-5)
    for side_y, m, toward in ((Y(d) + 0.02, "lining", 30.0), (Y(d) - 0.04, "cabin", -30.0)):
        for tri in tris[2]:
            q = [tris[0][k] for k in tri]
            c = sum(q, V((0, 0))) / 3
            if abs(c.x) < 0.31 and c.y < Z(DECK_FLOOR + 1.87):
                continue
            g.poly([V((p.x, side_y, p.y)) for p in q], m, V((0, toward, 0)))
    for x in (-0.325, 0.325):
        g.box(P(x, d, DECK_FLOOR + 0.94), (0.016, 0.045, 0.94), "trim")
    g.box(P(0, d, DECK_FLOOR + 1.885), (0.34, 0.045, 0.016), "trim")
    # fire extinguisher, axe, the escape rope stowage, circuit breaker panels behind the seats
    c = P(-0.62, d - 0.10, 3.75)
    lathe(g, c, V((0, 0, 1)), [(0.0, -0.16), (0.045, -0.15), (0.048, 0.10), (0.02, 0.14), (0.0, 0.16)], "red", n=14)
    g.box(P(0.60, d - 0.05, 4.1), (0.015, 0.02, 0.22), "red")
    for s in (-1, 1):
        x = 0.78 * s
        f = Face(P(x, d - 0.03, 4.62), V((0, 0, 1)), V((-1, 0, 0)))
        plate_on(g, Face(P(x, d - 0.03, 4.62), V((0, 0, 1)), V((1, 0, 0))), -0.24, -0.30, 0.24, 0.30, "panel")
        ff = Face(P(x, d - 0.03, 4.62), V((0, 0, 1)), V((1, 0, 0)))
        for j in range(9):
            for i in range(9):
                if (i * 7 + j * 5) % 11 == 0:
                    continue
                lathe(g, ff.at(-0.19 + i * 0.0475, -0.24 + j * 0.06, 0.004), ff.n, [(0.0045, 0.0), (0.0045, 0.010), (0.0035, 0.013), (0.0, 0.013)], "knob_dk", n=8, caps=(False, False))
    # folding third occupant's seat (stowed against the right wall) and fourth's
    for x, dd in ((0.98, 3.70), (-0.98, 3.75)):
        g.box(P(x, dd, 3.86), (0.06, 0.20, 0.22), "crew_fab")
        g.box(P(x, dd, 4.32), (0.05, 0.19, 0.24), "crew_fab")
        g.box(P(x * 1.05, dd, 4.10), (0.02, 0.21, 0.50), "crew_shell")
    ob2 = g.finish("flight deck aft")
    # the cockpit door, hinged on its left, opening toward the cabin
    g = Geo()
    g.box(P(0, d, DECK_FLOOR + 0.935), (0.303, 0.018, 0.925), "lining")
    for h0 in (0.5, 1.35):
        g.box(P(0, d - 0.02, DECK_FLOOR + h0), (0.24, 0.004, 0.33), "lining_dk")
    lathe(g, P(0.0, d - 0.018, DECK_FLOOR + 1.52), V((0, 1, 0)), [(0.012, 0.0), (0.012, 0.01), (0.0, 0.012)], "mask", n=12, caps=(False, False))
    g.box(P(0.26, d - 0.04, DECK_FLOOR + 1.0), (0.014, 0.02, 0.05), "steel")
    tube(g, [P(0.26, d - 0.055, DECK_FLOOR + 1.02), P(0.20, d - 0.06, DECK_FLOOR + 1.02)], 0.008, "steel", n=8)
    ctl("cockpit door", g, P(-0.305, d, DECK_FLOOR), V((0, 0, 1)), -1.45)


PANEL = Face(P(0, 1.700, 3.973), V((0, math.sin(math.radians(15)), math.cos(math.radians(15)))))
PANEL_V = (-0.245, 0.225)
PFD_X, ND_X, DU_V = 0.655, 0.445, 0.020
ED_V, SD_V = 0.062, -0.130


def instrument_panel():
    g, f = Geo(), PANEL
    # its backing plate, to the side walls
    hw = lambda v: inner_hw(CG_D - f.at(0, v).y, f.at(0, v).z + CG_H, DECK_IN - 0.01)
    # (cut off higher either side, over the pedals)
    vs = stations(-0.180, PANEL_V[1], 0.05)
    g.strip([[f.at(-hw(v), v), f.at(hw(v), v)] for v in vs], "panel", toward=P(0, 2.4, 4.4))
    g.strip([[f.at(-0.340, v), f.at(0.340, v)] for v in (PANEL_V[0], -0.180)], "panel", toward=P(0, 2.4, 4.4))
    for s, (pfd, nd, sn) in ((-1, (100, 101, "L")), (1, (104, 103, "R"))):
        plate_on(g, f, min(s * 0.335, s * 0.76), DU_V - 0.13, max(s * 0.335, s * 0.76), DU_V + 0.125, "panel_dk", 0.002, False)
        du(g, f, s * PFD_X, DU_V, pfd)
        du(g, f, s * ND_X, DU_V, nd)
        # the outer strip: PFD/ND brightness, XFR, loudspeaker, console light
        a, b = sorted((s * 0.770, s * 0.895))
        plate_on(g, f, a, DU_V - 0.125, b, DU_V + 0.10)
        u = s * 0.832
        knob(g, f, u, DU_V + 0.062, 0.0085, 0.7)
        label(f, u, DU_V + 0.086, 0.05, "PFD")
        knob(g, f, u, DU_V + 0.010, 0.0085, 0.7)
        label(f, u, DU_V + 0.034, 0.05, "ND")
        pb(g, f, u - s * 0.034, DU_V - 0.034, 0.0075)
        label(f, u - s * 0.034, DU_V - 0.020, 0.04, "XFR")
        knob(g, f, u + s * 0.022, DU_V - 0.036, 0.0075, 0.2)
        label(f, u + s * 0.022, DU_V - 0.018, 0.05, "LOUDSPEAKER", lift=0.0048)
        toggle(g, f, u - s * 0.030, DU_V - 0.088)
        label(f, u - s * 0.030, DU_V - 0.068, 0.045, "CONSOLE LT")
        toggle(g, f, u + s * 0.022, DU_V - 0.088)
        label(f, u + s * 0.022, DU_V - 0.068, 0.045, "FOOT VENT")
        # the folding table under the screens, its pull strap; the foot warmer's grille
        rbox(g, f.at(s * 0.55, -0.150, 0.006), (0.20, 0.030, 0.008), "panel_dk", f.basis(), 0.003)
        g.box(f.at(s * 0.55, -0.168, 0.016), (0.045, 0.006, 0.004), "handle", f.basis())
    # the middle: E/WD over SD
    plate_on(g, f, -0.105, SD_V - 0.098, 0.105, ED_V + 0.098, "panel_dk", 0.002, False)
    du(g, f, 0.0, ED_V, 102)
    du(g, f, 0.0, SD_V, 105)
    # left of them: ISIS, the DDRMI, the brake pressure gauge, A/SKID & N/W STRG
    plate_on(g, f, -0.335, -0.215, -0.110, 0.180)
    u = -0.222
    rbox(g, f.at(u, 0.105, 0.008), (0.052, 0.052, 0.005), "bezel", f.basis(), 0.002)
    screen(g, f, u, 0.108, 0.038, 0.038, 106, 0.0135)
    for k, t in enumerate(("BUGS", "LS", "+", "-", "RST")):
        rbox(g, f.at(u - 0.040 + k * 0.020, 0.059, 0.014), (0.006, 0.0035, 0.002), "key", f.basis(), 0.001)
    knob(g, f, u + 0.046, 0.059, 0.0055, 0.0, "knob_dk", 0.012)
    c = f.at(u, -0.006, 0.004)
    rbox(g, f.at(u, -0.006, 0.006), (0.052, 0.052, 0.006), "bezel", f.basis(), 0.002)
    lathe(g, f.at(u, -0.006, 0.012), f.n, [(0.046, 0.0), (0.046, 0.003), (0.043, 0.003), (0.042, 0.0005), (0.0, 0.0005)], "mask", n=36, caps=(False, False))
    for k in range(36):
        a = 2 * math.pi * k / 36
        b = f.basis(-a)
        g.box(f.at(u + math.sin(a) * 0.0385, -0.006 + math.cos(a) * 0.0385, 0.0128), (0.0005, 0.0030 if k % 3 == 0 else 0.0017, 0.0002), "white", b)
    for a, l, m in ((0.6, 0.030, "white"), (-2.2, 0.028, "green")):
        b = f.basis(-a)
        g.box(f.at(u, -0.006, 0.0135), (0.0011, l, 0.0003), m, b)
        g.box(f.at(u + math.sin(a) * l, -0.006 + math.cos(a) * l, 0.0136), (0.0032, 0.0032, 0.0003), m, f.basis(-a + 0.785))
    label(f, u, -0.063, 0.05, "VOR 1")
    c = f.at(u, -0.118, 0.004)
    lathe(g, c, f.n, [(0.047, 0.0), (0.047, 0.006), (0.042, 0.006), (0.041, 0.001), (0.0, 0.001)], "mask", n=32, caps=(False, False))
    label(f, u, -0.076, 0.06, "BRAKES", lift=0.0062)
    label(f, u, -0.160, 0.06, "PSI X 1000")
    for k in range(13):
        a = -2.0 + 4.0 * k / 12
        g.box(f.at(u + math.sin(a) * 0.036, -0.118 + math.cos(a) * 0.036, 0.0055), (0.0006, 0.0030, 0.0002), "green" if k > 8 else "white", f.basis(-a))
    toggle(g, f, u, -0.193, 0.35)
    label(f, u, -0.174, 0.09, "ANTI SKID")
    label(f, u - 0.030, -0.193, 0.03, "ON")
    label(f, u + 0.030, -0.193, 0.03, "OFF")
    # right of them: gear indications, autobrake, the gear lever, clock
    plate_on(g, f, 0.110, -0.215, 0.335, 0.180)
    u = 0.222
    label(f, u, 0.162, 0.10, "LDG GEAR", TITLE_HH)
    for k in range(3):
        uu = u + (k - 1) * 0.040
        rbox(g, f.at(uu, 0.133, 0.0055), (0.016, 0.017, 0.003), "bezel", f.basis(), 0.001)
        rbox(g, f.at(uu, 0.133, 0.0095), (0.0135, 0.0145, 0.002), "key", f.basis(), 0.001)
        # the green triangle (gear down and locked) and the red UNLK bar over it
        q = [f.at(uu + x, 0.133 + y, 0.0118) for x, y in ((0.0075, -0.0015), (0.0, -0.0105), (-0.0075, -0.0015))]
        g.poly(q[::-1], "gear_dn", f.at(uu, 0.133, 1.0))
        g.poly([f.at(uu + x, 0.133 + y, 0.0118) for x, y in ((-0.008, 0.004), (0.008, 0.004), (0.008, 0.009), (-0.008, 0.009))], "gear_up", f.at(uu, 0.133, 1.0))
    label(f, u, 0.100, 0.10, "AUTOBRAKES", TITLE_HH)
    for k, s in enumerate(("LO", "MED", "MAX")):
        pb(g, f, u + (k - 1) * 0.040, 0.068, 0.0115, "MAX" if s == "MAX" else "", "ON")
        label(f, u + (k - 1) * 0.040, 0.087, 0.03, {"LO": "1", "MED": "2", "MAX": "MAX"}[s])
    pb(g, f, u - 0.048, 0.022, 0.0115, "HOT", "ON")
    label(f, u - 0.048, 0.042, 0.045, "BRK FAN")
    # the clock
    c = (u - 0.052, -0.155)
    rbox(g, f.at(c[0], c[1], 0.007), (0.040, 0.040, 0.004), "bezel", f.basis(), 0.002)
    g.box(f.at(c[0], c[1] + 0.014, 0.0115), (0.026, 0.008, 0.0005), "mask", f.basis())
    g.box(f.at(c[0], c[1] - 0.006, 0.0115), (0.026, 0.008, 0.0005), "mask", f.basis())
    for x in (-0.026, 0.026):
        knob(g, f, c[0] + x, c[1] - 0.028, 0.005, 0.0, "knob_dk", 0.011)
    label(f, c[0], c[1] + 0.029, 0.05, "CHR", lift=0.0117)
    pb(g, f, u - 0.065, -0.060, 0.010, "", "ON")
    label(f, u - 0.065, -0.038, 0.05, "TERR")
    # the gear lever's slot and gate
    gu = u + 0.045
    rbox(g, f.at(gu, -0.085, 0.006), (0.030, 0.100, 0.003), "bezel", f.basis(), 0.002)
    g.box(f.at(gu, -0.085, 0.0095), (0.006, 0.075, 0.0006), "mask", f.basis())
    label(f, gu, 0.000, 0.05, "UP", TITLE_HH, lift=0.0095)
    label(f, gu, -0.172, 0.05, "DOWN", TITLE_HH, lift=0.0095)
    for s in (1, -1):
        # a red arrow either side
        q = [f.at(gu + s * 0.022 + x, -0.085 + y, 0.0098) for x, y in ((0.005, 0.010), (-0.005, 0.010), (0.0, -0.014))]
        g.poly(q, "gear_up", f.at(gu, 0, 1.0))
    ob = g.finish("instrument panel", smooth=30)
    g = Geo()
    a, b = f.at(gu, -0.035, 0.0), f.at(gu, -0.035, 0.085)
    tube(g, [a, b], 0.0055, "steel", n=10)
    lathe(g, b - f.ax * 0.014, f.ax, [(0.0, -0.002), (0.022, -0.002), (0.026, 0.004), (0.026, 0.024), (0.022, 0.030), (0.0, 0.030)], "white", n=24)
    lathe(g, b - f.ax * 0.0165, f.ax, [(0.0, 0.0), (0.011, 0.0), (0.011, 0.034), (0.0, 0.034)], "knob", n=14)
    ctl("gear lever", g, f.at(gu, -0.035, 0.085), f.ay, 0.095)


GLARE_LIP = (1.80, 4.285)


def glareshield():
    g = Geo()
    # the hood: from under the windshield aft to the lip, a soft rounded edge
    prof = [(1.40, 4.215), (1.55, 4.285), (1.70, 4.315), (1.77, 4.315), (1.795, 4.306), (1.803, 4.290), (1.795, 4.276), (1.77, 4.272), (1.66, 4.215), (1.45, 4.17)]
    xs = stations(-0.96, 0.96, 0.08)
    rows = []
    for x in xs:
        k = 0.12 * (abs(x) / 0.96) ** 3
        rows.append([P(math.copysign(min(abs(x), fuse_hw(Y(d), Z(h - k * 0.35)) - 0.06), x), d, h - k * 0.35) for d, h in prof])
    g.loft(rows, "glare")
    f = Face(P(0, 1.785, 4.234), V((0, math.sin(math.radians(12)), math.cos(math.radians(12)))))
    # the control face under the hood's lip
    for u0, u1 in ((-0.90, 0.90),):
        g.box(f.at(0, 0.0, -0.030), (0.90, 0.041, 0.028), "panel_dk", f.basis())
    # FCU and the EFIS control panels
    plate_on(g, f, -0.172, -0.038, 0.172, 0.038)
    for a, sx in ((-0.268, -1), (0.268, 1)):
        plate_on(g, f, a - 0.094, -0.038, a + 0.094, 0.038)
    fw = lambda u, v, h, s: word(f, u, v, h, s)
    for (u, hx, num, t1, t2) in ((-0.108, 0.046, 107, "SPD", "HDG"), (0.104, 0.048, 108, "ALT", "V/S")):
        rbox(g, f.at(u, 0.020, 0.0055), (hx + 0.004, 0.0145, 0.0020), "mask", f.basis(), 0.001)
        screen(g, f, u, 0.020, hx, 0.0115, num, 0.0078)
    # FCU pushbuttons with their green bars
    def fcu_pb(u, v, s, light, action):
        k = Geo()
        rbox(k, f.at(u, v, 0.0062), (0.0100, 0.0085, 0.0022), "bezel", f.basis(), 0.0008)
        rbox(k, f.at(u, v, 0.0085), (0.0085, 0.0070, 0.0025), "key", f.basis(), 0.0010)
        legend(f.at(u, v + 0.0020, 0.0113), f.ax, f.ay, 0.0078, 0.0030, "PB", s, True)
        if light is not None:
            screen(k, f, u, v - 0.0035, 0.0055, 0.0011, 120 + light, 0.0113)
        if action:
            ctl("fcu " + action, k, f.at(u, v, 0.011), f.n)
        else:
            join_later.append(k)
    join_later = []
    fcu_pb(-0.0135, 0.012, "AP1", 0, "ap1")
    fcu_pb(0.0135, 0.012, "AP2", 1, "ap2")
    fcu_pb(0.0, -0.010, "A/THR", 2, "athr")
    fcu_pb(-0.088, -0.026, "LOC", 3, "loc")
    fcu_pb(0.062, -0.026, "ALT", None, "alt button")
    fcu_pb(0.132, -0.026, "APPR", 4, "appr")
    rbox(g, f.at(0.0, 0.030, 0.006), (0.005, 0.004, 0.003), "key", f.basis(), 0.001)
    fw(0.0, -0.030, 0.0018, "HDG V/S")
    for name, u, star in (("spd", -0.137, False), ("hdg", -0.088, True), ("altitude", 0.062, True), ("vs", 0.132, False)):
        k = Geo()
        v = -0.006
        if star:
            for i in range(14):
                a = 2 * math.pi * i / 14
                b = f.basis(a)
                k.box(f.at(u - math.sin(a) * 0.0125, v + math.cos(a) * 0.0125, 0.0065), (0.0014, 0.0024, 0.0025), "knob", b)
        knob(k, f, u, v, 0.0092, 0.0, "knob", 0.004, 1.5)
        ctl("fcu " + name + " knob", k, f.at(u, v, 0.016), f.n)
    for u, v, s in ((-0.137, -0.027, "PUSH"), (0.152, 0.004, "UP"), (0.152, -0.014, "DN"), (0.043, -0.004, "100"), (0.084, -0.004, "1000")):
        fw(u, v, 0.0017, s)
    # the EFIS panels
    for sx, ids in ((-1, 109), (1, 110)):
        o = lambda a: sx * (0.362 - a)
        side = "left" if sx < 0 else "right"
        rbox(g, f.at(o(0.030), 0.019, 0.0055), (0.024, 0.0130, 0.0020), "mask", f.basis(), 0.001)
        screen(g, f, o(0.030), 0.019, 0.020, 0.0090, ids, 0.0078)
        k = Geo()
        knob(k, f, o(0.028), -0.014, 0.0090, 0.4)
        ctl(side + " baro knob", k, f.at(o(0.028), -0.014, 0.014), f.n)
        fw(o(0.028), -0.0305, 0.0016, "PUSH STD")
        for i, s in enumerate(("CSTR", "WPT", "VORD", "NDB", "ARPT")):
            j = i if sx < 0 else 4 - i
            u = sx * 0.262 + (i - 2) * 0.0215
            pb(g, f, sx * 0.246 + (i - 2) * 0.0205, 0.027, 0.0060)
            fw(sx * 0.246 + (i - 2) * 0.0205, 0.0155, 0.0016, ("CSTR", "WPT", "VORD", "NDB", "ARPT")[j])
        modes, ranges = ("LS", "VOR", "NAV", "ARC", "PLAN"), ("10", "20", "40", "80", "160", "320")
        for kk, (u, lst, sel) in enumerate(((sx * 0.290, modes, 3), (sx * 0.214, ranges, 2))):
            v = -0.014
            for i, s in enumerate(lst):
                a = -1.9 + 3.8 * i / (len(lst) - 1)
                fw(u + math.sin(a) * 0.0185, v + math.cos(a) * 0.0165, 0.0014, s)
            k = Geo()
            selector(k, f, u, v, 0.0078, 1.9 - 3.8 * sel / (len(lst) - 1) if kk == 0 else 0.0)
            if kk == 1:
                ctl(side + " nd range", k, f.at(u, v, 0.010), f.n, 3.8 / 5)
            else:
                join_later.append(k)
        for i, s in enumerate(("FD", "LS")):
            pb(g, f, o(0.010 + 0.020 * i), -0.0285, 0.0052)
        pb(g, f, sx * 0.185, 0.005, 0.0052)
        # MASTER WARN / CAUT, side stick priority, autoland, ATC message
        u = sx * 0.425
        for v, st, w1, m in ((0.016, "WARN", "WARN", "red"), (-0.016, "CAUT", "CAUT", "yellow")):
            rbox(g, f.at(u, v, 0.004), (0.024, 0.0145, 0.004), "bezel", f.basis(), 0.001)
            rbox(g, f.at(u, v, 0.009), (0.0215, 0.0120, 0.002), "key", f.basis(), 0.001)
            legend(f.at(u, v + 0.0052, 0.0113), f.ax, f.ay, 0.019, 0.0042, st, "MASTER", True)
            legend(f.at(u, v - 0.0052, 0.0113), f.ax, f.ay, 0.019, 0.0042, st, w1, True)
        pb(g, f, sx * 0.495, 0.0, 0.0150, "SIDESTICK", "PRIORITY", 0.0)
        pb(g, f, sx * 0.560, 0.0, 0.0150, "ATC MSG", "", 0.0)
        pb(g, f, sx * 0.625, 0.0, 0.0150, "AUTO", "LAND", 0.0)
        word(f, sx * 0.700, 0.016, 0.003, "CHRONO", lift=0.0006)
        rbtn = f.at(sx * 0.700, -0.004, 0.0)
        lathe(g, rbtn, f.n, [(0.011, 0.0), (0.011, 0.004), (0.008, 0.005), (0.0, 0.005)], "key", n=18, caps=(False, False))
        knob(g, f, sx * 0.760, 0.0, 0.0085, 0.5, base=0.0)
        word(f, sx * 0.760, 0.020, 0.0026, "MAP LT", lift=0.0006)
    ob = g.finish("glareshield", smooth=40)
    for k in join_later:
        join(ob, k.finish("tmp"), 38)


PED_A = Face(P(0, 1.890, 3.738), V((0, math.cos(math.radians(12.4)), math.sin(math.radians(12.4)))))
PED_B = Face(P(0, 2.500, 3.693), V((0, math.cos(math.radians(1)), math.sin(math.radians(1)))))
PED_HW = 0.268
THR_PIVOT = P(0, 2.235, 3.635)


def mcdu(g, f, u, v):
    rbox(g, f.at(u, v, 0.005), (0.073, 0.112, 0.006), "bezel", f.basis(), 0.003)
    b = f.basis()
    g.box(f.at(u, v + 0.058, 0.0115), (0.054, 0.042, 0.0006), "mask", b)
    screen(g, f, u, v + 0.058, 0.052, 0.040, 113, 0.0124)
    for s in (-1, 1):
        for i in range(6):
            rbox(g, f.at(u + s * 0.0635, v + 0.085 - i * 0.0125, 0.0125), (0.0045, 0.0030, 0.002), "key", b, 0.0008)
    rows = ((("DIR", "PROG", "PERF", "INIT", "DATA", "OFF"), 0.004), (("F-PLN", "RAD", "FUEL", "SEC", "ATC", "MENU"), -0.010))
    names = {"F-PLN": "FPLN", "RAD": "NAV RAD", "FUEL": "FUEL", "SEC": "SEC INDEX"}
    for keys, dv in rows:
        for i, s in enumerate(keys):
            keycap(g, f, u - 0.052 + i * 0.0208, v + dv, 0.0090, 0.0055, names.get(s, s), 0.011)
    for i, s in enumerate(("ARPT", "", "", "")):
        keycap(g, f, u - 0.052 + (i % 2) * 0.0208, v - 0.026 - (i // 2) * 0.014, 0.0090, 0.0052, s, 0.011)
    for i in range(12):
        s = ("1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "0", "+/-")[i]
        c = f.at(u - 0.054 + (i % 3) * 0.0145, v - 0.056 - (i // 3) * 0.0135, 0.011)
        lathe(g, c, f.n, [(0.0052, 0.0), (0.0052, 0.003), (0.0042, 0.004), (0.0, 0.004)], "key", n=12, caps=(False, False))
        legend(c + f.n * 0.0043, f.ax, f.ay, 0.0040, 0.0034, "KEY", s, True)
    for i, s in enumerate("ABCDEFGHIJKLMNOPQRSTUVWXYZ"):
        keycap(g, f, u - 0.004 + (i % 5) * 0.0143, v - 0.026 - (i // 5) * 0.0140, 0.0060, 0.0055, s, 0.011)
    for i, s in enumerate(("/", "SP", "CLR")):
        keycap(g, f, u - 0.004 + (2 + i) * 0.0143 - 0.0143, v - 0.096, 0.0060, 0.0055, s, 0.011)


def rmp(g, f, u, v, num):
    plate_on(g, f, u - 0.073, v - 0.052, u + 0.073, v + 0.052)
    rbox(g, f.at(u, v + 0.026, 0.0055), (0.062, 0.016, 0.0020), "mask", f.basis(), 0.001)
    screen(g, f, u - 0.033, v + 0.026, 0.026, 0.0130, num, 0.0078)
    for i, s in enumerate(("VHF1", "VHF2", "VHF3", "HF1", "SEL", "HF2", "ATC")):
        keycap(g, f, u - 0.058 + (i % 4) * 0.022, v + 0.000 - (i // 4) * 0.018, 0.0085, 0.0060, s, 0.004)
    lathe(g, f.at(u + 0.048, v - 0.010, 0.004), f.n, [(0.017, 0.0), (0.017, 0.010), (0.016, 0.012), (0.011, 0.012), (0.011, 0.020), (0.0, 0.020)], "knob", n=22, caps=(False, False))
    for i, s in enumerate(("NAV", "VOR", "ILS", "ADF")):
        keycap(g, f, u - 0.058 + i * 0.022, v - 0.038, 0.0085, 0.0055, s, 0.004)
    toggle(g, f, u + 0.050, v - 0.040)
    word(f, u + 0.032, v - 0.040, 0.0024, "ON")


def acp(g, f, u, v):
    plate_on(g, f, u - 0.073, v - 0.060, u + 0.073, v + 0.060)
    for j in range(2):
        for i in range(8):
            uu = u - 0.061 + i * 0.0174
            if j == 0:
                keycap(g, f, uu, v + 0.040, 0.0070, 0.0068, ("VHF1", "VHF2", "VHF3", "HF1", "HF2", "INT", "CAB", "PA")[i], 0.004)
            vv = v + 0.014 - j * 0.038
            lathe(g, f.at(uu, vv, 0.004), f.n, [(0.0062, 0.0), (0.0062, 0.010), (0.0050, 0.012), (0.0, 0.012)], "knob", n=12, caps=(False, False))
            word(f, uu, vv - 0.013, 0.0018, (("VHF1", "VHF2", "VHF3", "HF1", "HF2", "INT", "CAB", "PA"), ("VOR1", "VOR 2", "LS", "ADF", "ADF", "ON", "RESET", "SEL"))[j][i])
    toggle(g, f, u - 0.058, v - 0.048, 0.2)
    word(f, u - 0.030, v - 0.048, 0.0024, "INT")


def pedestal():
    g = Geo()
    a, b = PED_A, PED_B
    top = [(1.70, 3.779), (1.720, 3.775), (2.060, 3.700), (2.95, 3.685), (2.98, 3.65), (2.98, DECK_FLOOR), (1.70, DECK_FLOOR)]
    prism(g, -PED_HW, PED_HW, top, "panel")
    for s in (-1, 1):
        g.box(P(s * (PED_HW + 0.004), 2.45, 3.60), (0.004, 0.50, 0.10), "panel_dk")
    mcdu(g, a, -0.185, -0.010)
    mcdu(g, a, 0.185, -0.010)
    # between the MCDUs: the ECAM display brightness, switching and the ECAM control panel
    plate_on(g, a, -0.108, 0.045, 0.108, 0.125)
    label(a, 0.0, 0.114, 0.10, "SWITCHING", TITLE_HH)
    for i, s in enumerate(("ATT", "AIR DATA", "EFIS", "EICAS")):
        u = -0.078 + i * 0.052
        selector(g, a, u, 0.074, 0.0078, 0.0)
        label(a, u, 0.097, 0.048, s)
        word(a, u, 0.054, 0.0022, "NORM")
    plate_on(g, a, -0.108, -0.155, 0.108, 0.040)
    for i, s in enumerate(("UPR", "LWR")):
        knob(g, a, -0.085, 0.012 - i * 0.050, 0.0090, 0.6)
        word(a, -0.085, 0.030 - i * 0.050, 0.0026, s)
    pages = ("ENG", "BLEED", "PRESS", "ELEC", "HYD", "FUEL", "APU", "COND", "DOOR", "WHEEL", "F/CTL", "ALL")
    for i, s in enumerate(pages):
        keycap(g, a, -0.050 + (i % 4) * 0.032, 0.020 - (i // 4) * 0.034, 0.0130, 0.0105, s, 0.004)
    for i, (s, u) in enumerate((("CLR", -0.050), ("STS", -0.018), ("RCL", 0.014), ("CLR", 0.046))):
        keycap(g, a, u, -0.092, 0.0130, 0.0105, s, 0.004)
    keycap(g, a, -0.070, -0.130, 0.0180, 0.0105, "T.O CONFIG", 0.004)
    rbox(g, a.at(-0.018, -0.130, 0.008), (0.014, 0.0115, 0.004), "red", a.basis(), 0.001)
    keycap(g, a, 0.046, -0.130, 0.0130, 0.0105, "EMER", 0.004)
    # the thrust quadrant
    rbox(g, P(0, 2.235, 3.712), (0.100, 0.150, 0.020), "panel_dk", (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))), 0.010)
    for x in (-0.042, 0.042):
        arc = [P(x, 2.235 - 0.105 * math.sin(t), 3.670 + 0.072 * math.cos(t)) for t in stations(-1.1, 1.1, 0.1)]
        rows = [[p + V((s * 0.028, 0, 0)) for p in arc] for s in (-1, 1)]
        g.strip(rows, "panel", toward=P(x, 2.235, 8.0))
        rows = [[p + V((s * 0.0045, 0, 0.0006)) for p in arc] for s in (-1, 1)]
        g.strip(rows, "mask", toward=P(x, 2.235, 8.0))
        for s in (-1, 1):
            side = [p + V((s * 0.028, 0, 0)) for p in arc]
            g.strip([side, [V((p.x, p.y, Z(3.67))) for p in side]], "panel", toward=P(x + s * 5, 2.235, 3.7))
    for t, s in ((0.82, "TOGA"), (0.55, "FLX MCT"), (0.25, "CL"), (-0.42, "IDLE"), (-0.85, "REV")):
        p = P(0.0, 2.235 - 0.105 * math.sin(t), 3.6705 + 0.072 * math.cos(t) + 0.001)
        tang = V((0, math.cos(t), -math.sin(t))).normalized()
        ff = Face(p, tang)
        word(ff, 0.0, 0.0, 0.0034, s, lift=0.001)
    # below the quadrant's sides: RMPs, ACPs, light panels
    for s, num in ((-1, 111), (1, 112)):
        u = s * 0.187
        rmp(g, b, u, 0.300, num)
        acp(g, b, u, 0.180)
        plate_on(g, b, u - 0.073, 0.068, u + 0.073, 0.118)
        knob(g, b, u - 0.045, 0.092, 0.0080, 0.5)
        word(b, u - 0.045, 0.109, 0.0026, "FLOOD")
        knob(g, b, u + 0.005, 0.092, 0.0080, 0.5)
        word(b, u + 0.005, 0.109, 0.0026, "PANEL")
        pb(g, b, u + 0.050, 0.092, 0.0080)
        word(b, u + 0.050, 0.109, 0.0026, "ATC")
    # centre: engine masters and mode selector
    plate_on(g, b, -0.108, 0.030, 0.108, 0.108)
    word(b, 0.0, 0.100, 0.0042, "ENG")
    for n, x in ((1, -0.068), (2, 0.068)):
        word(b, x, 0.092, 0.0040, f"ENG {n}")
        word(b, x - 0.026, 0.070, 0.0028, "ON")
        word(b, x - 0.026, 0.046, 0.0028, "OFF")
        for s in (-1, 1):
            g.box(b.at(x + s * 0.0145, 0.058, 0.011), (0.0016, 0.020, 0.0075), "bezel", b.basis())
        rbox(g, b.at(x + 0.032, 0.058, 0.0055), (0.0065, 0.013, 0.002), "key", b.basis(), 0.001)
        legend(b.at(x + 0.032, 0.063, 0.0078), b.ax, b.ay, 0.0060, 0.0028, "PB", "FIRE", True)
        legend(b.at(x + 0.032, 0.053, 0.0078), b.ax, b.ay, 0.0060, 0.0028, "PB", "FAULT", True)
    for u, s in ((-0.022, "CRANK"), (0.0, "NORM"), (0.024, "IGN START")):
        word(b, u, 0.087 if s == "NORM" else 0.079, 0.0022, s)
    # SPD BRK, FLAPS, park brake, rudder trim, transponder, weather radar, cockpit door, gravity gear
    plate_on(g, b, -0.262, -0.115, -0.112, 0.062)
    plate_on(g, b, 0.112, -0.115, 0.262, 0.062)
    plate_on(g, b, -0.108, -0.115, 0.108, 0.026)
    word(b, -0.187, 0.052, 0.0040, "SPEED BRAKE")
    for v, s in ((0.030, "RET"), (-0.030, "HALF"), (-0.092, "FULL")):
        word(b, -0.145, v, 0.0030, s)
    word(b, 0.187, 0.052, 0.0040, "FLAPS")
    for i, s in enumerate(("0", "1", "2", "3", "FULL")):
        word(b, 0.150, 0.032 - i * 0.031, 0.0036, s)
        word(b, 0.224, 0.032 - i * 0.031, 0.0036, s)
    for x in (-0.187, 0.187):
        g.box(b.at(x, -0.030, 0.0046), (0.006, 0.072, 0.0006), "mask", b.basis())
    word(b, 0.0, 0.016, 0.0036, "RUD TRIM")
    selector(g, b, 0.0, -0.016, 0.0135, 0.0)
    word(b, -0.034, -0.016, 0.0028, "L")
    word(b, 0.034, -0.016, 0.0028, "R")
    pb(g, b, 0.075, -0.016, 0.0070, "", "")
    word(b, 0.075, -0.002, 0.0024, "RESET")
    word(b, 0.0, -0.052, 0.0036, "PARK BRK")
    word(b, -0.046, -0.082, 0.0030, "OFF")
    word(b, 0.046, -0.082, 0.0030, "ON")
    lathe(g, b.at(0.0, -0.082, 0.004), b.n, [(0.024, 0.0), (0.024, 0.003), (0.0, 0.003)], "bezel", n=22, caps=(False, False))
    plate_on(g, b, -0.262, -0.245, -0.112, -0.118)
    plate_on(g, b, 0.112, -0.245, 0.262, -0.118)
    plate_on(g, b, -0.108, -0.245, 0.108, -0.118)
    word(b, -0.187, -0.130, 0.0034, "WX")
    for i in range(2):
        knob(g, b, -0.225 + i * 0.076, -0.165, 0.0090, 0.4 - i)
        word(b, -0.225 + i * 0.076, -0.147, 0.0026, ("GAIN", "TILT")[i])
        toggle(g, b, -0.225 + i * 0.076, -0.212, 0.3)
        word(b, -0.225 + i * 0.076, -0.195, 0.0026, ("SYS", "TERR")[i])
    word(b, 0.187, -0.130, 0.0034, "ATC")
    for i in range(8):
        keycap(g, b, 0.155 + (i % 4) * 0.0215, -0.170 - (i // 4) * 0.022, 0.0090, 0.0085, str(i), 0.004)
    selector(g, b, 0.232, -0.225, 0.0085, 0.5)
    word(b, 0.150, -0.225, 0.0030, "TCAS")
    word(b, 0.0, -0.130, 0.0034, "CKPT DOOR")
    toggle(g, b, -0.060, -0.165, 0.3)
    for i, s in enumerate(("OPEN", "FAULT")):
        keycap(g, b, -0.015, -0.155 - i * 0.022, 0.0140, 0.0080, s, 0.004)
    # the printer, aft; the gravity gear extension's crank folded in its well; the handset
    rbox(g, b.at(0.0, -0.335, 0.006), (0.105, 0.070, 0.006), "bezel", b.basis(), 0.002)
    g.box(b.at(0.0, -0.310, 0.0125), (0.085, 0.004, 0.0006), "mask", b.basis())
    g.box(b.at(0.0, -0.302, 0.020), (0.078, 0.010, 0.0006), "card", b.basis())
    for s in (-1, 1):
        rbox(g, b.at(s * 0.187, -0.335, 0.006), (0.066, 0.070, 0.004), "panel_dk", b.basis(), 0.002)
    tube(g, [b.at(0.145, -0.375, 0.022), b.at(0.145, -0.300, 0.022), b.at(0.16, -0.285, 0.022)], 0.011, "handle", n=8)
    lathe(g, b.at(-0.187, -0.335, 0.008), b.n, [(0.034, 0.0), (0.030, 0.006), (0.0, 0.006)], "red", n=20, caps=(False, False))
    ob = g.finish("pedestal", smooth=30)

    # the levers
    for side, x in (("left", -0.042), ("right", 0.042)):
        g = Geo()
        pv = THR_PIVOT + V((x, 0, 0))
        dirn = V((0, 0.0, 1.0))
        top_p = pv + dirn * 0.172
        g.plate([pv + V((0, -0.012, 0.06)), pv + V((0, 0.012, 0.06)), top_p + V((0, 0.010, -0.01)), top_p + V((0, -0.012, -0.01))], V((1, 0, 0)), 0.0035, "handle")
        rbox(g, top_p, (0.026, 0.017, 0.015), "handle", (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))), 0.008)
        s = -1 if x < 0 else 1
        # the instinctive disconnect button on its outer side
        lathe(g, top_p + V((s * 0.026, 0.0, 0.0)), V((s, 0, 0)), [(0.0075, 0.0), (0.0075, 0.004), (0.0, 0.0045)], "red", n=14, caps=(False, False))
        ctl(side + " thrust lever", g, pv, V((1, 0, 0)))
        g = Geo()
        # the reverser latch lever ahead of it
        tube(g, [pv + V((0, 0.018, 0.10)), pv + V((0, 0.048, 0.150))], 0.004, "steel", n=6)
        rbox(g, pv + V((0, 0.052, 0.156)), (0.019, 0.006, 0.010), "handle", (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))), 0.003)
        ctl(side + " reverser lever", g, pv, V((1, 0, 0)), parent="ctl " + side + " thrust lever")
        g = Geo()
        # the pitch trim wheel beside the quadrant
        c = P(x * 2.62, 2.235, 3.638)
        lathe(g, c - V((0.009, 0, 0)), V((1, 0, 0)), [(0.0, 0.0), (0.112, 0.0), (0.116, 0.003), (0.116, 0.015), (0.112, 0.018), (0.0, 0.018)], "handle", n=48)
        for k in range(24):
            a = 2 * math.pi * k / 24
            g.box(c + V((0, math.cos(a) * 0.1165, math.sin(a) * 0.1165)), (0.009, 0.003, 0.0015), "white" if k % 6 == 0 else "knob_dk", (V((1, 0, 0)), V((0, -math.sin(a), math.cos(a))), V((0, math.cos(a), math.sin(a)))))
        ctl(side + " trim wheel", g, c, V((1, 0, 0)))
    for nm, x, sh in (("speed brake lever", -0.187, "spd"), ("flap lever", 0.187, "flap")):
        g = Geo()
        pv = b.at(x, -0.030, -0.075)
        top_p = pv + b.n * 0.145
        tube(g, [pv + b.n * 0.05, top_p], 0.0055, "steel", n=8)
        if sh == "spd":
            rbox(g, top_p, (0.024, 0.012, 0.014), "handle", b.basis(), 0.006)
        else:
            lathe(g, top_p - b.ax * 0.022, b.ax, [(0.0, 0.0), (0.014, 0.0), (0.016, 0.004), (0.016, 0.040), (0.014, 0.044), (0.0, 0.044)], "handle", n=18)
            g.box(top_p + b.ay * 0.016, (0.012, 0.004, 0.006), "knob", b.basis())
        ctl(nm, g, pv, V((1, 0, 0)))
    g = Geo()
    c = b.at(0.0, -0.082, 0.007)
    lathe(g, c, b.n, [(0.014, 0.0), (0.014, 0.010), (0.0, 0.010)], "knob_dk", n=18, caps=(False, False))
    rbox(g, c + b.n * 0.017, (0.030, 0.0075, 0.007), "handle", b.basis(), 0.003)
    ctl("parking brake", g, c, b.n)
    for n, x in ((1, -0.068), (2, 0.068)):
        g = Geo()
        c = b.at(x, 0.058, 0.004)
        tube(g, [c, c + b.n * 0.020], 0.0042, "steel", n=8)
        rbox(g, c + b.n * 0.026, (0.0095, 0.0075, 0.008), "knob", b.basis(), 0.003)
        ctl(f"engine master {n}", g, c, V((1, 0, 0)))
    g = Geo()
    c = b.at(0.0, 0.056, 0.004)
    selector(g, b, 0.0, 0.056, 0.0125, 0.0)
    ctl("engine mode", g, c, b.n)


OVH_D = ((2.12, 4.800), (2.62, 5.050), (3.10, 5.220))


def overhead():
    g = Geo()
    (d0, h0), (d1, h1), (d2, h2) = OVH_D
    f1 = Face((P(0, d0, h0) + P(0, d1, h1)) / 2, P(0, d1, h1) - P(0, d0, h0))
    f2 = Face((P(0, d1, h1) + P(0, d2, h2)) / 2, P(0, d2, h2) - P(0, d1, h1))
    L1, L2 = (P(0, d1, h1) - P(0, d0, h0)).length / 2, (P(0, d2, h2) - P(0, d1, h1)).length / 2
    HW = 0.40
    g.box(f1.at(0, 0, -0.02), (HW + 0.02, L1, 0.02), "panel_dk", f1.basis())
    g.box(f2.at(0, 0, -0.02), (HW + 0.02, L2, 0.02), "panel_dk", f2.basis())
    g.box(P(0, d0 - 0.015, h0 - 0.005), (HW + 0.02, 0.02, 0.025), "lining_dk")

    def grid(f, u0, v0, u1, v1, title, items, cols, hw=0.0095, rows=None):
        """A plate with its title and a grid of (label, upper, lower) pushbuttons; "~" a selector, "!" a guarded one, "^" a toggle."""
        plate_on(g, f, u0, v0, u1, v1)
        t = 0.010 if title else 0.0
        if title:
            label(f, (u0 + u1) / 2, v1 - 0.0075, u1 - u0, title, TITLE_HH)
        rows = rows or math.ceil(len(items) / cols)
        cw, ch = (u1 - u0 - 0.006) / cols, (v1 - v0 - t - 0.004) / rows
        for i, it in enumerate(items):
            if it is None:
                continue
            nm, a, bb = it if isinstance(it, tuple) else (it, "", "OFF")
            u = u0 + 0.003 + cw * (i % cols + 0.5)
            v = v1 - t - 0.002 - ch * (i // cols + 0.5) - 0.004
            kind = nm[0] if nm and nm[0] in "~!^*" else ""
            nm = nm.lstrip("~!^*")
            s = min(hw, ch * 0.24, cw * 0.34)
            if kind == "~":
                selector(g, f, u, v, s * 0.95, 0.0)
            elif kind == "^":
                toggle(g, f, u, v, 0.35)
            elif kind == "*":
                knob(g, f, u, v, s, 0.4)
            else:
                pb(g, f, u, v, s, a, bb)
                if kind == "!":
                    guard(g, f, u, v, s + 0.003)
            label(f, u, v + s + 0.0075, cw, nm)
    A, B = -L1, L1
    # ---- the forward panel: three columns
    c0, c1 = -0.135, 0.135
    # centre column (aft to forward): fire, hydraulic, fuel, electrics, air conditioning, anti ice, cabin press, lights, signs
    y = B
    def band(h):
        nonlocal y
        y -= h
        return y, y + h
    v0, v1 = band(0.075)
    plate_on(g, f1, c0, v0, c1, v1)
    for k, (u, s) in enumerate(((-0.088, "ENG 1"), (0.0, "APU"), (0.088, "ENG 2"))):
        vv = (v0 + v1) / 2
        word(f1, u, v1 - 0.009, 0.0038, s)
        rbox(g, f1.at(u, vv, 0.008), (0.024, 0.013, 0.005), "red", f1.basis(), 0.002)
        guard(g, f1, u, vv, 0.027, "red", 0.004)
        legend(f1.at(u, vv, 0.0135), f1.ax, f1.ay, 0.019, 0.008, "PB", "FIRE", True)
        for j, t in ((-0.012, "1"), (0.012, "2")):
            pb(g, f1, u + j, v0 + 0.013, 0.0070, "AGENT", "DISCH")
    v0, v1 = band(0.060)
    grid(f1, c0, v0, c1, v1, "HYD", [("ENG 1", "FAULT", "OFF"), ("!RAT", "", ""), ("ELEC PUMPS", "FAULT", "ON"), ("!PTU", "FAULT", "OFF"), ("ENG 2", "FAULT", "OFF")], 5)
    v0, v1 = band(0.066)
    grid(f1, c0, v0, c1, v1, "FUEL", [("L TK MAIN", "FAULT", "OFF"), ("L TK STBY", "FAULT", "OFF"), ("CTR TK L", "FAULT", "OFF"), ("X FEED", "ON", "OPEN"), ("CTR TK R", "FAULT", "OFF"), ("R TK MAIN", "FAULT", "OFF"), ("R TK STBY", "FAULT", "OFF")], 7)
    v0, v1 = band(0.110)
    plate_on(g, f1, c0, v0, c1, v1)
    label(f1, 0.0, v1 - 0.0075, 0.2, "ELEC", TITLE_HH)
    for i, (u, vv, nm, a, bb) in enumerate(((-0.112, 0.075, "COMMERCIAL", "", "OFF"), (0.112, 0.075, "GALLEY", "FAULT", "OFF"), (-0.112, 0.028, "GEN 1", "FAULT", "OFF"), (0.112, 0.028, "GEN 2", "FAULT", "OFF"),
                                             (-0.060, 0.028, "APU GEN", "FAULT", "OFF"), (0.0, 0.028, "BUS TIE", "", "OFF"), (0.060, 0.028, "EXT PWR", "AVAIL", "ON"), (0.0, 0.075, "AC ESS FEED", "FAULT", "ALTN"))):
        pb(g, f1, u, v0 + vv - 0.006, 0.0095, a, bb)
        label(f1, u, v0 + vv + 0.0105, 0.05, nm)
    for u in (-0.112, -0.060, 0.0, 0.060):
        legend(f1.at(u + 0.026, v0 + 0.022, 0.0047), f1.ax, f1.ay, 0.012, 0.0009, "MIMIC", "", False) if u < 0.06 else None
    for n, u in ((1, -0.040), (2, 0.040)):
        k = Geo()
        rbox(g, f1.at(u * 1.35, v0 + 0.069, 0.006), (0.0115, 0.0115, 0.002), "bezel", f1.basis(), 0.0008)
        rbox(k, f1.at(u * 1.35, v0 + 0.069, 0.009), (0.0097, 0.0097, 0.003), "key", f1.basis(), 0.0010)
        ctl(f"battery {n}", k, f1.at(u * 1.35, v0 + 0.069, 0.010), f1.n)
        k = Geo()
        uv_quad(k, f1.at(u * 1.35, v0 + 0.0645, 0.0126), f1.ax, f1.ay, 0.0088, 0.0040, "key", 2.2)
        k.finish(f"ctl battery {n} off", pivot=f1.at(u * 1.35, v0 + 0.0645, 0.0126), axis=f1.n)
        label(f1, u * 1.35, v0 + 0.0855, 0.05, f"BAT {n}")
    v0, v1 = band(0.082)
    grid(f1, c0, v0, c1, v1, "AIR", [("PACK 1", "FAULT", "OFF"), ("ENG 1 BLEED", "FAULT", "OFF"), ("APU BLEED", "FAULT", "ON"), ("ENG 2 BLEED", "FAULT", "OFF"), ("PACK 2", "FAULT", "OFF"),
                                        "*CKPT", "*FWD CABIN", "~X BLEED", "*AFT CABIN", ("HOT AIR", "FAULT", "OFF")], 5, 0.0088)
    v0, v1 = band(0.052)
    grid(f1, c0, v0, 0.020, v1, "ANTI ICE", [("WING", "FAULT", "ON"), ("ENG 1", "FAULT", "ON"), ("ENG 2", "FAULT", "ON")], 3, 0.0085)
    grid(f1, 0.022, v0, c1, v1, "CABIN PRESS", ["~LDG ALT", ("MODE", "FAULT", "MAN"), ("!DITCHING", "", "ON")], 3, 0.0085)
    v0, v1 = (A, y)
    # exterior lights, APU, interior lights, signs: the forward edge
    mid = (v0 + v1) / 2 + 0.006
    plate_on(g, f1, c0, mid, c1, v1)
    label(f1, 0.0, v1 - 0.0070, 0.2, "EXT LT", TITLE_HH)
    for i, s in enumerate(("STROBE", "BEACON", "WING", "NAV", "RWY TURN OFF", "LAND", "NOSE")):
        u = c0 + 0.022 + i * 0.0378
        vv = (mid + v1) / 2 - 0.009
        label(f1, u, vv + 0.0185, 0.036, s)
        if s == "LAND":
            k = Geo()
            c = f1.at(u, vv, 0.004)
            lathe(k, c, f1.n, [(0.006, 0.0), (0.006, 0.0025), (0.0, 0.004)], "steel", n=12, caps=(False, False))
            tube(k, [c, c + f1.n * 0.014, c + f1.n * 0.023], lambda t: 0.0024 + 0.0022 * t, "knob", n=8)
            ctl("landing lights", k, c, f1.ax)
        else:
            toggle(g, f1, u, vv, -0.35)
    grid(f1, c0, v0, -0.020, mid, "", [("~OVHD INTEG LT", "", ""), ("~STBY", "", ""), ("~DOME", "", ""), ("^ANN LT", "", "")], 4, 0.0075)
    grid(f1, -0.018, v0, 0.060, mid, "", [("MASTER SW", "FAULT", "ON"), ("START", "AVAIL", "ON")], 2, 0.0085)
    grid(f1, 0.062, v0, c1, mid, "", [("^SEAT BELTS", "", ""), ("^NO SMOKING", "", "")], 2, 0.0075)
    # left column
    l0, l1 = -HW, -0.138
    y = B
    for h, ttl, items, cols in ((0.120, "ADIRS", ["~IR 1", "~IR 3", "~IR 2", ("IR 1", "FAULT", "OFF"), ("IR 3", "FAULT", "OFF"), ("IR 2", "FAULT", "OFF"), ("AIR DATA", "FAULT", "OFF"), ("AIR DATA", "FAULT", "OFF"), ("AIR DATA", "FAULT", "OFF")], 3),
                                (0.062, "FLT CTL", [("ELAC 1", "FAULT", "OFF"), ("SEC 1", "FAULT", "OFF"), ("FAC 1", "FAULT", "OFF")], 3),
                                (0.060, "EVAC", [("!COMMAND", "EVAC", "ON"), ("^CAPT", "", ""), ("HORN SHUT OFF", "", "")], 3),
                                (0.058, "EMER", [("!GEN 1", "", "ON"), ("GEN 2", "FAULT", ""), ("!RAT", "", "ON")], 3),
                                (0.056, "GND PROX", [("SYS", "FAULT", "OFF"), ("G/S", "", "OFF"), ("FLAP", "", "OFF"), ("TERR", "FAULT", "OFF")], 4),
                                (0.050, "RCDR", [("RCDR", "", "ON"), ("ERASE", "", ""), ("TEST", "", "")], 3),
                                (0.050, "OXYGEN", [("!MAN", "", "ON"), ("CREW SUPPLY", "", "OFF"), ("PASS OXYGEN", "", "")], 3),
                                (0.050, "CALLS", [("MECH", "", ""), ("FWD", "", ""), ("AFT", "", ""), ("!EMER", "CALL", "ON")], 4)):
        y -= h
        if y < A - 0.001:
            break
        fixed = []
        for it in items:
            nm = it[0] if isinstance(it, tuple) else it
            nm2 = nm.replace("ELAC 1", "PRIM 1").replace("FAC 1", "PRIM 2")
            fixed.append((nm2,) + it[1:] if isinstance(it, tuple) else nm2)
        grid(f1, l0, y, l1, y + h, "F/CTL" if ttl == "FLT CTL" else "SUPPLY" if ttl == "EMER" and False else ttl, fixed, cols)
    if y > A + 0.03:
        grid(f1, l0, A, l1, y, "WIPER", ["~CAPT", ("RAIN RPLNT", "", "")], 2)
    r0, r1 = 0.138, HW
    y = B
    for h, ttl, items, cols in ((0.100, "F/CTL", [("PRIM 3", "FAULT", "OFF"), ("SEC 2", "FAULT", "OFF"), ("SEC 3", "FAULT", "OFF"), ("PRIM 2", "FAULT", "OFF")], 4),
                                (0.064, "CARGO AIR COND", ["~AFT", ("HOT AIR", "FAULT", "OFF"), ("ISOLATION", "FAULT", "OFF")], 3),
                                (0.062, "CARGO SMOKE", [("!DISCH", "AGENT", "DISCH"), ("TEST", "", ""), ("!DISCH", "AGENT", "DISCH")], 3),
                                (0.058, "AIR", [("FWD", "FAULT", "OVRD"), ("AFT", "FAULT", "OVRD"), ("CAB", "", "OFF")], 3),
                                (0.056, "ENG", [("!MAN", "", "ON"), ("!MAN", "", "ON"), ("ENG 1", "", "ON"), ("ENG 2", "", "ON")], 4),
                                (0.050, "CVR TEST", [("CKPT DOOR", "FAULT", "OFF"), ("TEST", "", "")], 2),
                                (0.056, "INT LT", ["*STORM", "*DOME", "^ANN LT"], 3)):
        y -= h
        if y < A - 0.001:
            break
        grid(f1, r0, y, r1, y + h, ttl, items, cols)
    if y > A + 0.03:
        grid(f1, r0, A, r1, y, "WIPER", ["~F/O", ("RAIN RPLNT", "", "")], 2)
    # ---- the aft panel: circuit breakers and maintenance
    for u0, u1 in ((-HW, -0.14), (-0.135, 0.135), (0.14, HW)):
        for v0, v1 in ((-L2 + 0.004, -0.005), (0.0, L2 - 0.004)):
            plate_on(g, f2, u0, v0, u1, v1)
            nx = round((u1 - u0 - 0.03) / 0.030)
            ny = round((v1 - v0 - 0.05) / 0.036)
            for j in range(ny):
                for i in range(nx):
                    if (i * 5 + j * 3) % 13 == 6:
                        continue
                    lathe(g, f2.at(u0 + 0.022 + i * 0.030, v0 + 0.022 + j * 0.036, 0.004), f2.n, [(0.0050, 0.0), (0.0050, 0.008), (0.0036, 0.011), (0.0, 0.011)], "knob_dk", n=8, caps=(False, False))
                    if j < 3 and i % 2 == 0:
                        word(f2, u0 + 0.022 + i * 0.030, v0 + 0.038 + j * 0.036, 0.0022, ("FUEL", "HYD", "ELEC", "AIR", "NAV", "COND", "APU", "DOOR")[(i + j * 3) % 8])
            label(f2, (u0 + u1) / 2, v1 - 0.012, 0.2, ("MAINTENANCE", "C/B", "AVNCS")[int((u0 + 0.5) / 0.3) % 3], TITLE_HH)
    # its side returns up to the ceiling, dome lights, the standby compass on the centre post
    for s in (-1, 1):
        x = s * (HW + 0.022)
        pts = [P(x, d0, h0), P(x, d1, h1), P(x, d2, h2)]
        up = [V((s * (HW + 0.10), p.y, min(p.z + 0.11, fuse_z(p.y, HW + 0.12, True) - 0.10))) for p in pts]
        g.strip([pts, up], "lining_dk", toward=P(s * 5, 2.6, 4.4))
        c = P(s * 0.62, 2.95, 5.10)
        c.z = fuse_z(c.y, c.x, True) - 0.10
        lathe(g, c, V((0, 0, -1)), [(0.055, 0.0), (0.055, 0.012), (0.046, 0.016), (0.0, 0.016)], "reading", n=20, caps=(False, False))
        # loudspeakers, reading light goosenecks
    c = P(0, 1.99, 4.735)
    g.box(c + V((0, 0.0, 0.035)), (0.006, 0.02, 0.03), "handle")
    rbox(g, c, (0.028, 0.030, 0.022), "handle", (V((1, 0, 0)), V((0, 0, 1)), V((0, -1, 0))), 0.004)
    g.box(c + V((0, -0.031, 0.0)), (0.020, 0.001, 0.010), "white")
    g.finish("overhead panel", smooth=30)


def consoles():
    """The side consoles: sidesticks, tillers, the bins and the armrests; the rudder pedals."""
    g = Geo()
    for s in (-1, 1):
        xi = 0.790
        rows_top, rows_in = [], []
        for d in stations(1.46, 3.35, 0.09):
            top = 3.93 if d > 1.75 else 3.93 + (1.75 - d) * 0.1
            xo = max(inner_hw(d, top), xi + 0.02)
            xin = min(xi, xo - 0.02)
            rows_top.append([P(s * xo, d, top), P(s * (xin + 0.015), d, top), P(s * xin, d, top - 0.015)])
            rows_in.append([P(s * xin, d, top - 0.015), P(s * xin, d, DECK_FLOOR)])
        g.strip(rows_top, "lining_dk", toward=P(0, 2.4, 6.0))
        g.strip(rows_in, "lining_dk", toward=P(0, 2.4, 3.7))
        f = Face(P(s * 0.93, 2.02, 3.930), V((0, 1, 0)))
        rbox(g, f.at(0, 0.0, 0.004), (0.085, 0.115, 0.004), "panel_dk", f.basis(), 0.003)
        # stowage lids, cup holder, the oxygen mask's box, the ash tray
        f2 = Face(P(s * 0.98, 2.75, 3.930), V((0, 1, 0)))
        rbox(g, f2.at(0, 0.0, 0.004), (0.11, 0.22, 0.004), "lining", f2.basis(), 0.003)
        rbox(g, f2.at(0, 0.38, 0.004), (0.11, 0.10, 0.004), "lining", f2.basis(), 0.003)
        lathe(g, P(s * 0.90, 2.42, 3.931), V((0, 0, 1)), [(0.042, 0.0), (0.042, 0.004), (0.037, 0.004), (0.036, -0.03), (0.0, -0.03)], "mask", n=22, caps=(False, False))
        # the sidestick: its gaiter's base, then the two gimbals
        c = P(s * 0.93, 2.02, 3.938)
        lathe(g, c, V((0, 0, 1)), [(0.055, 0.0), (0.055, 0.006), (0.048, 0.012), (0.0, 0.012)], "handle", n=24, caps=(False, False))
        # the adjustable arm rest behind it
    g.finish("consoles", smooth=40)
    for s, side in ((-1, "left"), (1, "right")):
        c = P(s * 0.93, 2.02, 3.945)
        g = Geo()
        for k in range(5):
            r0 = 0.044 - 0.006 * k
            lathe(g, c + V((0, 0, 0.004 + 0.009 * k)), V((0, 0, 1)), [(r0, 0.0), (r0 + 0.003, 0.004), (r0 - 0.003, 0.009)], "rubber", n=18, caps=(False, False))
        ctl(side + " sidestick gimbal", g, c, V((0, 1, 0)))
        g = Geo()
        top = c + V((0, 0.012, 0.165))
        pts = [c + V((0, 0, 0.040)), c + V((0, 0.002, 0.070)), c + V((0, 0.0, 0.100)), c + V((0, 0.004, 0.135)), top]
        rr = [0.016, 0.019, 0.0205, 0.0215, 0.0185]
        tube(g, pts, lambda t: pl([(k / 4, r) for k, r in enumerate(rr)], t), "handle", n=14)
        ball(g, top, 0.0185, "handle", n=12)
        # the finger ledge, the take-over button (red), the trigger
        rbox(g, c + V((0, -0.006, 0.062)), (0.024, 0.026, 0.006), "handle", (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))), 0.003)
        lathe(g, top + V((-s * 0.006, -0.010, 0.013)), V((0, -0.5, 1)), [(0.0065, 0.0), (0.0065, 0.005), (0.0, 0.006)], "red", n=12, caps=(False, False))
        g.box(top + V((0, 0.020, -0.022)), (0.006, 0.006, 0.012), "handle")
        ctl(side + " sidestick", g, c, V((1, 0, 0)), parent="ctl " + side + " sidestick gimbal")
        g = Geo()
        c = P(s * 0.90, 1.80, 3.937)
        lathe(g, c, V((0, 0, 1)), [(0.030, 0.0), (0.030, 0.010), (0.014, 0.014), (0.014, 0.040), (0.0, 0.040)], "handle", n=20, caps=(False, False))
        rbox(g, c + V((0, 0.0, 0.045)), (0.016, 0.052, 0.009), "handle", (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))), 0.005)
        tube(g, [c + V((0, 0.045, 0.045)), c + V((0, 0.045, 0.085))], 0.010, "handle", n=10)
        ctl(side + " tiller", g, c, V((0, 0, 1)))
        for sx, nm in ((-1, "left"), (1, "right")):
            g = Geo()
            x = s * 0.53 + sx * 0.085
            pv = P(x, 1.60, 3.92)
            foot = P(x, 1.64, 3.56)
            tube(g, [pv, foot], 0.012, "steel", n=8)
            b = Face(foot + V((0, -0.01, 0.02)), V((0, 0.42, 0.9)))
            rbox(g, b.at(0, 0.0, 0.004), (0.055, 0.075, 0.006), "handle", b.basis(), 0.004)
            for k in range(5):
                g.box(b.at(0, -0.052 + k * 0.026, 0.0105), (0.048, 0.0025, 0.0015), "rubber", b.basis())
            ctl(f"{side} {nm} pedal", g, pv, V((1, 0, 0)))


def crew_seats():
    g = Geo()
    for s in (-1, 1):
        x = s * 0.53
        c = P(x, 2.52, 3.86)
        B3 = (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1)))

        def pad(pts, w, m, t=0.5):
            """A cushion: a section (d, h) outline swept across its width, rounded off at the sides."""
            cd = sum(p[0] for p in pts) / len(pts)
            ch = sum(p[1] for p in pts) / len(pts)
            rings = []
            for u, k in ((-1.0, 0.72), (-0.94, 0.92), (-0.85, 1.0), (0.85, 1.0), (0.94, 0.92), (1.0, 0.72)):
                rings.append([P(x + u * w, cd + (d - cd) * k, ch + (h - ch) * k) for d, h in pts])
            g.loft(rings, m)
        # cushion, its thigh pads, back with lumbar, headrest, side bolsters
        pad(fillet([(2.16, 3.735), (2.66, 3.715), (2.68, 3.800), (2.50, 3.815), (2.24, 3.850), (2.14, 3.815)], 0.03, 4), 0.225, "fleece")
        pad(fillet([(2.60, 3.79), (2.70, 3.79), (2.90, 4.46), (2.82, 4.47), (2.71, 4.20), (2.66, 4.00)], 0.03, 4), 0.225, "fleece")
        pad(fillet([(2.815, 4.50), (2.895, 4.50), (2.93, 4.72), (2.86, 4.72)], 0.025, 4), 0.135, "fleece")
        for sx in (-1, 1):
            g.plate([P(x + sx * 0.235, d, h) for d, h in ((2.64, 3.82), (2.74, 3.82), (2.92, 4.42), (2.80, 4.40))], V((1, 0, 0)), 0.018, "crew_fab")
        # shell, pedestal, rails
        pad(fillet([(2.71, 3.70), (2.755, 3.70), (2.955, 4.48), (2.925, 4.49)], 0.012, 3), 0.215, "crew_shell")
        pad(fillet([(2.90, 4.46), (2.945, 4.46), (2.975, 4.74), (2.945, 4.74)], 0.012, 3), 0.12, "crew_shell")
        rbox(g, P(x, 2.45, 3.66), (0.21, 0.25, 0.05), "crew_shell", B3, 0.02)
        for sx in (-1, 1):
            g.box(P(x + sx * 0.13, 2.45, 3.53), (0.03, 0.18, 0.09), "seat_frame")
            g.box(P(x + sx * 0.13, 2.62, 3.465), (0.018, 0.55, 0.012), "seat_frame")
        # armrests: outer with its side-stick adjuster, inner folded up
        tube(g, [P(x + s * 0.27, 2.74, 4.06), P(x + s * 0.28, 2.56, 4.06), P(x + s * 0.29, 2.36, 4.045)], 0.030, "crew_fab", n=10)
        tube(g, [P(x - s * 0.265, 2.84, 4.08), P(x - s * 0.265, 2.89, 4.28), P(x - s * 0.265, 2.93, 4.46)], 0.026, "crew_fab", n=10)
        lathe(g, P(x + s * 0.315, 2.60, 4.04), V((s, 0, 0)), [(0.016, 0.0), (0.016, 0.012), (0.0, 0.012)], "knob_dk", n=12, caps=(False, False))
        # the harness: shoulder straps down the back to the buckle, lap and crotch straps
        for sx in (-1, 1):
            pts = [P(x + sx * 0.07, 2.845, 4.52), P(x + sx * 0.085, 2.775, 4.36), P(x + sx * 0.075, 2.66, 4.06), P(x + sx * 0.03, 2.52, 3.855)]
            g.strip([[p + V((-0.022, 0, 0)) for p in pts], [p + V((0.022, 0, 0)) for p in pts]], "belt", toward=P(x, 1.0, 5.2))
            pts = [P(x + sx * 0.215, 2.60, 3.83), P(x + sx * 0.12, 2.545, 3.855), P(x + sx * 0.03, 2.515, 3.86)]
            g.strip([[p + V((0, 0.02, 0)) for p in pts], [p - V((0, 0.02, 0)) for p in pts]], "belt", toward=P(x, 2.4, 6.0))
        lathe(g, P(x, 2.515, 3.855), V((0, 0.3, 1)), [(0.032, 0.0), (0.032, 0.012), (0.026, 0.016), (0.0, 0.016)], "steel", n=18, caps=(False, False))
    g.finish("crew seats", smooth=50)


def flight_deck():
    lining()
    instrument_panel()
    glareshield()
    pedestal()
    overhead()
    consoles()
    crew_seats()
    for (name, dark), g in sorted(LABELS.items()):
        g.finish(name + ("|k" if dark else ""), recalc=False)


# ---------------------------------------------------------------- the passenger cabin
# A single-class cabin of 30 rows of 3 + 3 (180 seats): the aisle 0.64 m wide
# and the lining 0.105 m in from the skin (3.74 m between them; the AC gives
# 3.70). Galleys, lavatories, rows' positions: estimates.
CAB_IN = 0.105
D_CAB0, D_CAB1 = 4.46, 30.95
BIN_D = (6.10, 28.28)
WALL_TOP = 5.00
CEIL_H = 5.62
ROW_D = [7.06 + 0.715 * k + (0.11 if k >= 11 else 0.0) + (0.11 if k >= 12 else 0.0) for k in range(30)]
SEAT_X = (0.60, 1.07, 1.54)
PAX_EYE = (-1.42, ROW_D[18] - 0.10, FLOOR_H + 1.04)


def lin(d, h, s, k=CAB_IN):
    """The lining's point at (d, h) on side s."""
    return P(s * (fuse_hw(Y(d), Z(h)) - k), d, h)


def wall_patch(g, s, d0, d1, h0, h1, m, nd=None, nh=None):
    nd = nd or max(1, round((d1 - d0) / 0.6))
    nh = nh or max(1, round((h1 - h0) / 0.16))
    rows = [[lin(lerp(d0, d1, i / nd), lerp(h0, h1, j / nh), s) for i in range(nd + 1)] for j in range(nh + 1)]
    g.strip(rows, m, toward=P(0, (d0 + d1) / 2, 4.4))


def window_bay(g, s, d0, d1, dw, h0, h1):
    """A sidewall panel round a window: its hole, and the reveal out to the pane."""
    n = 24
    hole, out, pane = [], [], []
    for i in range(n):
        a = 2 * math.pi * i / n
        ca, sa = math.cos(a), math.sin(a)
        ex, ez = math.copysign(abs(ca) ** 0.72, ca), math.copysign(abs(sa) ** 0.72, sa)
        hole.append(lin(dw + 0.150 * ex, WIN_H + 0.200 * ez, s))
        pane.append(lin(dw + 0.112 * ex, WIN_H + 0.163 * ez, s, 0.024))
        # (the bay's rim in the same direction)
        k = min((d1 - dw if ca > 0 else dw - d0) / max(abs(ca), 1e-6), (h1 - WIN_H if sa > 0 else WIN_H - h0) / max(abs(sa), 1e-6))
        out.append(lin(dw + ca * k, WIN_H + sa * k, s))
    n0 = len(g.bm.faces)
    g.loft([out, hole], "cabin", False, False)
    aim(g, n0, lambda q: P(0, CG_D - q.y, 4.4))
    n0 = len(g.bm.faces)
    g.loft([hole, [h.lerp(p, 0.55) for h, p in zip(hole, pane)], pane], "cabin", False, False)
    aim(g, n0, lambda q: P(s * 1.7, dw, WIN_H))
    # corners of the bay (the radial mapping leaves them to the neighbours: filled)
    for cd in (d0, d1):
        for ch in (h0, h1):
            c = lin(cd, ch, s)
            ne = sorted(out, key=lambda p: (p - c).length)[:2]
            g.poly([c] + ne, "cabin", P(0, cd, 4.4))
    # its shade, some pulled part of the way
    f = (0.10, 0.10, 0.32, 0.10, 0.55, 0.10, 0.16)[int(dw * 7.3 + (s > 0) * 3) % 7]
    top = WIN_H + 0.165
    hh = top - f * 0.33
    g.poly([lin(dw - 0.125, top, s, 0.050), lin(dw + 0.125, top, s, 0.050), lin(dw + 0.125, hh, s, 0.050), lin(dw - 0.125, hh, s, 0.050)], "bin", P(0, dw, WIN_H))
    g.box(lin(dw, hh, s, 0.053), (0.004, 0.10, 0.007), "cabin_dk")


def sidewalls():
    g = Geo()
    h0, h1 = WIN_H - 0.30, WIN_H + 0.30
    for s in (1, -1):
        holes = [(d0 - 0.05, d1 + 0.05) for _, d0, d1, _, _, sd in PAX_DOORS if sd == s]
        # the plain runs between the doors
        spans = [(D_CAB0, holes[0][0]), (holes[0][1], holes[1][0]), (holes[1][1], D_CAB1)]
        for a, b in spans:
            wins = [d for d in WIN_D if a < d < b]
            wall_patch(g, s, a, b, FLOOR_H, FLOOR_H + 0.30, "cabin_dk")
            # the return air grilles along the floor
            for d in stations(a + 0.15, b - 0.15, 0.55):
                if b - a < 0.5:
                    continue
                g.box(lin(d, FLOOR_H + 0.15, s, CAB_IN + 0.004), (0.004, 0.20, 0.045), "mask")
                for k in (-0.02, 0.0, 0.02):
                    g.box(lin(d, FLOOR_H + 0.15 + k, s, CAB_IN + 0.010), (0.003, 0.20, 0.003), "cabin_dk")
            wall_patch(g, s, a, b, FLOOR_H + 0.30, h0, "cabin")
            wall_patch(g, s, a, b, h1, WALL_TOP + 0.02, "cabin")
            if not wins:
                wall_patch(g, s, a, b, h0, h1, "cabin")
                continue
            lim = [a] + [(p + q) / 2 for p, q in zip(wins, wins[1:])] + [b]
            lim[0], lim[-1] = max(a, wins[0] - 0.27), min(b, wins[-1] + 0.27)
            if lim[0] > a + 1e-3:
                wall_patch(g, s, a, lim[0], h0, h1, "cabin")
            if lim[-1] < b - 1e-3:
                wall_patch(g, s, lim[-1], b, h0, h1, "cabin")
            for w, p, q in zip(wins, lim, lim[1:]):
                window_bay(g, s, p, q, w, h0, h1)
                # the panel's joint
                g.strip([[lin(q + e, h, s, CAB_IN + 0.0015) for h in stations(FLOOR_H + 0.30, WALL_TOP, 0.2)] for e in (-0.002, 0.002)], "cabin_dk", toward=P(0, q, 4.4))
        # the doorways' frames
        for name, d0, d1, dh0, dh1, sd in PAX_DOORS:
            if sd != s:
                continue
            rings = []
            for k, grow in ((0.012, 0.0), (CAB_IN, 0.05)):
                rings.append([P(s * (fuse_hw(p.y, p.z) - k), CG_D - p.y, max(p.z + CG_H, FLOOR_H - 0.01)) for p in rrect_pts(d0 - grow, d1 + grow, dh0 - grow * 0.6, dh1 + grow, DOOR_R, s)])
            n0 = len(g.bm.faces)
            g.loft(rings, "cabin_dk", False, False)
            c = P(s * 1.7, (d0 + d1) / 2, 4.4)
            aim(g, n0, lambda q, c=c: c)
            # the wall over the doorway, the corners
            wall_patch(g, s, d0 - 0.05, d1 + 0.05, dh1 + 0.05, dh1 + 0.22, "cabin")
            g.box(P(s * 1.18, (d0 + d1) / 2, 5.34), (0.015, 0.14, 0.055), "mask")
            g.box(P(s * 1.164, (d0 + d1) / 2, 5.34), (0.002, 0.12, 0.040), "exit_sign")
        # the overwing exits: their panels' edges, handle covers, signs over them
        for d in OVERWING:
            pts = [lin(q[0], q[1], s, CAB_IN + 0.003) for q in densify(fillet([(d - 0.26, 3.80), (d + 0.26, 3.80), (d + 0.26, 4.78), (d - 0.26, 4.78)], 0.08, 4), 0.06)]
            c = sum(pts, V()) / len(pts)
            inn = [p + (c - p).normalized() * 0.008 for p in pts]
            n0 = len(g.bm.faces)
            g.loft([pts, inn], "cabin_dk", False, False)
            aim(g, n0, lambda q: P(0, CG_D - q.y, 4.4))
            g.box(lin(d, 4.66, s, CAB_IN + 0.012), (0.012, 0.075, 0.035), "red")
            g.box(lin(d, 4.66, s, CAB_IN + 0.026), (0.003, 0.060, 0.022), "white")
            g.box(P(s * 1.09, d, 5.015), (0.004, 0.10, 0.030), "exit_sign")
            tube(g, [lin(d - 0.10, 3.98, s, CAB_IN + 0.01), lin(d - 0.09, 3.98, s, CAB_IN + 0.04), lin(d + 0.09, 3.98, s, CAB_IN + 0.04), lin(d + 0.10, 3.98, s, CAB_IN + 0.01)], 0.010, "cabin_dk", n=6)
    g.finish("cabin sidewalls", recalc=False, smooth=30)


def ceiling():
    g = Geo()
    # over the seats: the ceiling between the bins, its two light coves
    prof = [(-1.06, 5.505), (-0.93, 5.56), (-0.80, 5.585), (-0.78, 5.605), (-0.55, CEIL_H), (0.0, CEIL_H + 0.015), (0.55, CEIL_H), (0.78, 5.605), (0.80, 5.585), (0.93, 5.56), (1.06, 5.505)]
    ds = stations(BIN_D[0], BIN_D[1], 0.8)
    g.strip([[P(x, d, h) for x, h in prof] for d in ds], "cabin", toward=P(0, 17, 3.0))
    for s in (-1, 1):
        g.strip([[P(s * x, d, h) for x, h in ((0.80, 5.583), (0.925, 5.556))] for d in ds], "strip", toward=P(0, 17, 3.0))
    for d in stations(BIN_D[0] + 0.8, BIN_D[1] - 0.8, 1.6):
        g.box(P(0, d, CEIL_H + 0.010), (0.55, 0.0025, 0.004), "cabin_dk")
    for d in (8.0, 14.85, 21.5, 27.2):
        # the exit signs hung over the aisle, loudspeaker grilles
        g.box(P(0, d, CEIL_H - 0.055), (0.15, 0.018, 0.055), "mask")
        for e in (-1, 1):
            g.box(P(0, d + e * 0.019, CEIL_H - 0.058), (0.125, 0.0012, 0.038), "exit_sign")
        lathe(g, P(0, d + 1.0, CEIL_H + 0.012), V((0, 0, -1)), [(0.09, 0.0), (0.09, 0.006), (0.0, 0.006)], "cabin_dk", n=20, caps=(False, False))
    # over the vestibules: a flat panel from wall to wall
    for a, b in ((D_CAB0, BIN_D[0]), (BIN_D[1], D_CAB1)):
        rows = []
        for d in stations(a, b, 0.3):
            row = []
            for h in (WALL_TOP, 5.18, 5.36, 5.50):
                row.append((min(fuse_hw(Y(d), Z(h)) - CAB_IN, 9), h))
            row += [(0.60, CEIL_H - 0.03)]
            top = min(fuse_z(Y(d), 0.6, True) + CG_H - 0.10, CEIL_H - 0.03)
            row[-1] = (0.60, top)
            rows.append([P(-x, d, min(h, top)) for x, h in row] + [P(x, d, min(h, top)) for x, h in row[::-1]])
        g.strip(rows, "cabin", toward=P(0, (a + b) / 2, 3.0))
        for x in (-0.38, 0.38):
            g.box(P(x, (a + b) / 2, CEIL_H - 0.036), (0.05, (b - a) / 2 - 0.1, 0.003), "strip")
    # the end walls between the vestibule's ceiling and the seats'
    g.finish("cabin ceiling", recalc=False, smooth=30)


BIN_SEC = ((1.535, 4.990), (1.16, 4.985), (1.06, 5.010), (0.985, 5.075), (0.955, 5.165), (0.965, 5.280), (1.010, 5.400), (1.065, 5.500))


def bins():
    g = Geo()
    n = round((BIN_D[1] - BIN_D[0]) / 1.008)
    w = (BIN_D[1] - BIN_D[0]) / n
    for s in (-1, 1):
        for k in range(n):
            a, b = BIN_D[0] + w * k, BIN_D[0] + w * (k + 1)
            # the door's curved face between narrow gaps; the gap's dark floor
            sec = BIN_SEC[2:]
            g.strip([[P(s * x, d, h) for x, h in sec] for d in (a + 0.004, b - 0.004)], "bin", toward=P(0, (a + b) / 2, 5.2))
            g.strip([[P(s * (x + 0.006), d, h) for x, h in sec] for d in (b - 0.006, b + 0.006)], "mask", toward=P(0, b, 5.2))
            # its latch
            g.box(P(s * 0.975, (a + b) / 2, 5.085), (0.012, 0.055, 0.012), "cabin_dk")
            g.box(P(s * 0.962, (a + b) / 2, 5.088), (0.004, 0.040, 0.007), "seat_frame")
        for d, e in ((BIN_D[0], 1), (BIN_D[1], -1)):
            pts = [P(s * x, d, h) for x, h in BIN_SEC] + [P(s * 1.06, d, 5.505)]
            pts += [P(s * (fuse_hw(Y(d), Z(h)) - CAB_IN), d, h) for h in (5.45, 5.30, 5.15)]
            g.poly(pts, "cabin_dk", P(0, d - e * 3, 5.2))
        g.strip([[P(s * x, d, h) for x, h in BIN_SEC[:3]] for d in stations(BIN_D[0], BIN_D[1], 2.0)], "cabin", toward=P(0, 17, 3.5))
        # the passenger service units, one over each half row
        for r, rd in enumerate(ROW_D):
            d = rd - 0.16
            rbox(g, P(s * 1.36, d, 4.982), (0.17, 0.115, 0.012), "cabin_dk", (V((1, 0, 0)), V((0, -1, 0)), V((0, 0, -1))), 0.004)
            for i in range(3):
                x = s * (1.26 + i * 0.075)
                lathe(g, P(x, d + 0.045, 4.970), V((0, 0, -1)), [(0.020, 0.0), (0.020, 0.005), (0.014, 0.007), (0.0, 0.003)], "cabin", n=10, caps=(False, False))
                lathe(g, P(x, d + 0.045, 4.966), V((0, 0, -1)), [(0.011, 0.0), (0.0, 0.0005)], "reading", n=8, caps=(False, False))
                lathe(g, P(x, d - 0.015, 4.970), V((0, 0, -1)), [(0.022, 0.0), (0.022, 0.006), (0.012, 0.014), (0.0, 0.014)], "seat_shell", n=10, caps=(False, False))
            g.box(P(s * 1.335, d - 0.075, 4.9695), (0.050, 0.016, 0.0015), "belt_sign")
            g.box(P(s * 1.465, d - 0.060, 4.9695), (0.016, 0.014, 0.0015), "seat_shell")
    g.finish("cabin bins", recalc=False, smooth=40)


def triple(g, rd, s, row):
    """Three seats, their frame and what is on their backs: rd the cushions' back edge."""
    for i, x0 in enumerate(SEAT_X):
        x = s * x0

        def pad(pts, w, m, mb=None):
            cd, ch = sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts)
            g.loft([[P(x + u * w, rd + cd + (d - cd) * k, FLOOR_H + ch + (h - ch) * k) for d, h in pts] for u, k in ((-1.0, 0.80), (-0.93, 1.0), (0.93, 1.0), (1.0, 0.80))], m)
        pad(fillet([(-0.475, 0.335), (0.02, 0.315), (0.03, 0.430), (-0.40, 0.462), (-0.475, 0.425)], 0.03, 2), 0.218, "seat")
        pad(fillet([(-0.045, 0.42), (0.035, 0.40), (0.150, 0.98), (0.055, 0.98), (0.035, 0.72)], 0.025, 2), 0.222, "seat")
        pad(fillet([(0.045, 0.955), (0.150, 0.955), (0.172, 1.150), (0.085, 1.155)], 0.025, 2), 0.200, "seat_hi")
        # the shell behind, its tray table, pocket, safety card and magazine
        g.plate([P(x, rd + d, FLOOR_H + h) for d, h in ((0.036, 0.36), (0.050, 0.36), (0.168, 0.96), (0.152, 0.96))], V((1, 0, 0)), 0.205, "seat_shell")
        b = Face(P(x, rd + 0.139, FLOOR_H + 0.80), V((0, -0.19, 1.0)).normalized(), V((-1, 0, 0)))
        rbox(g, b.at(0, 0.0, 0.010), (0.195, 0.125, 0.009), "tray", b.basis(), 0.004)
        g.box(b.at(0, 0.135, 0.016), (0.020, 0.008, 0.006), "seat_frame", b.basis())
        b = Face(P(x, rd + 0.082, FLOOR_H + 0.50), V((0, -0.19, 1.0)).normalized(), V((-1, 0, 0)))
        rbox(g, b.at(0, -0.01, 0.016), (0.180, 0.085, 0.012), "pocket", b.basis(), 0.004)
        g.box(b.at(0.02 * ((row + i) % 3 - 1), 0.085, 0.014), (0.085, 0.030, 0.002), "card", b.basis())
        # the belt across the cushion and its buckle
        for sx in (-1, 1):
            g.strip([[P(x + sx * 0.205, rd - 0.05 + e, FLOOR_H + 0.440), P(x + sx * 0.10, rd - 0.15 + e, FLOOR_H + 0.456), P(x, rd - 0.19 + e, FLOOR_H + 0.455)] for e in (-0.022, 0.022)], "belt", toward=P(x, rd, 9))
        g.box(P(x, rd - 0.19, FLOOR_H + 0.460), (0.030, 0.024, 0.007), "seat_frame")
    B3 = (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1)))
    for k, x0 in enumerate((0.365, 0.835, 1.305, 1.775)):
        x = s * x0
        rbox(g, P(x, rd - 0.20, FLOOR_H + 0.625), (0.026, 0.19, 0.020), "seat_shell", B3, 0.010)
        g.plate([P(x, rd + d, FLOOR_H + h) for d, h in ((-0.05, 0.36), (0.03, 0.36), (0.075, 0.62), (0.00, 0.62))], V((1, 0, 0)), 0.016, "seat_shell")
    # beams, legs on the floor tracks, the baggage bar, the life vest boxes
    for dd, h in ((-0.33, 0.31), (-0.04, 0.30)):
        tube(g, [P(s * 0.37, rd + dd, FLOOR_H + h), P(s * 1.77, rd + dd, FLOOR_H + h)], 0.020, "seat_frame", n=6)
    for x0 in (0.62, 1.42):
        x = s * x0
        for pts in (((-0.33, 0.31), (-0.36, 0.02)), ((-0.04, 0.30), (0.10, 0.02)), ((-0.33, 0.30), (0.06, 0.05))):
            tube(g, [P(x, rd + pts[0][0], FLOOR_H + pts[0][1]), P(x, rd + pts[1][0], FLOOR_H + pts[1][1])], 0.015, "seat_frame", n=6)
        g.box(P(x, rd - 0.13, FLOOR_H + 0.012), (0.02, 0.26, 0.010), "seat_frame")
    tube(g, [P(s * 0.42, rd - 0.40, FLOOR_H + 0.10), P(s * 1.72, rd - 0.40, FLOOR_H + 0.10)], 0.010, "seat_frame", n=6)


def seats():
    g = Geo()
    for r, d in enumerate(ROW_D):
        for s in (-1, 1):
            triple(g, d, s, r)
    g.finish("cabin seats", smooth=45)


def monument(g, x0, x1, d0, d1, top=5.50, m="cabin"):
    """A box from the floor: a galley's or a lavatory's walls."""
    a, b = sorted((x0, x1))
    hs = stations(FLOOR_H, top, 0.2)
    lim = lambda d, h, x: math.copysign(min(abs(x), fuse_hw(Y(d), Z(h)) - CAB_IN - 0.005), x)
    rings = []
    for d in (d0, d1):
        rings.append([P(lim(d, h, a), d, h) for h in hs[::-1]] + [P(lim(d, h, b), d, h) for h in hs])
    g.loft(rings, m)


def galley_front(g, f, w, h, cols):
    """A galley's working face: carts below the counter, ovens, boxes and the coffee makers over it."""
    b = f.basis()
    g.box(f.at(0, 0.0, 0.003), (w, h, 0.004), "galley_dk", b)
    cw = 2 * w / cols
    for i in range(cols):
        u = -w + cw * (i + 0.5)
        rbox(g, f.at(u, -h + 0.52, 0.012), (cw / 2 - 0.008, 0.48, 0.012), "galley", b, 0.004)
        g.box(f.at(u, -h + 0.93, 0.028), (cw * 0.30, 0.012, 0.006), "seat_frame", b)
        g.box(f.at(u, -h + 0.11, 0.026), (cw * 0.35, 0.02, 0.002), "red" if i % 2 else "green", b)
        for k, (dv, hv) in enumerate(((1.30, 0.13), (1.60, 0.14), (1.87, 0.10))):
            if -h + dv + hv > h:
                continue
            rbox(g, f.at(u, -h + dv, 0.010), (cw / 2 - 0.010, hv, 0.010), "galley" if k != 1 else "cabin_dk", b, 0.004)
            g.box(f.at(u + cw * 0.28, -h + dv, 0.023), (0.008, 0.035, 0.005), "red", b)
        if i % 2 == 0:
            rbox(g, f.at(u, -h + 1.28, 0.020), (cw * 0.34, 0.10, 0.015), "mask", b, 0.004)
            g.box(f.at(u, -h + 1.33, 0.036), (cw * 0.2, 0.012, 0.001), "belt_sign", b)
    g.box(f.at(0, -h + 1.08, 0.06), (w, 0.012, 0.06), "galley", b)
    g.box(f.at(0, -h + 1.095, 0.06), (w, 0.002, 0.055), "galley_dk", b)


def lav_door(g, f):
    b = f.basis()
    rbox(g, f.at(0, 0, 0.006), (0.27, 0.93, 0.008), "cabin", b, 0.004)
    g.box(f.at(0, 0, 0.0146), (0.0025, 0.92, 0.0008), "cabin_dk", b)
    g.box(f.at(0.06, 0.02, 0.017), (0.035, 0.018, 0.005), "seat_frame", b)
    g.box(f.at(0.06, 0.065, 0.0150), (0.030, 0.012, 0.001), "green", b)
    g.box(f.at(0.0, 0.55, 0.0150), (0.05, 0.05, 0.001), "mask", b)
    g.box(f.at(0.0, -0.75, 0.0150), (0.14, 0.05, 0.002), "cabin_dk", b)


def jump_seat(g, c, n):
    """A folded cabin crew seat on a wall facing n, its harness on it."""
    f = Face(c, V((0, 0, 1)), V((0, 0, 1)).cross(n))
    b = f.basis()
    rbox(g, f.at(0, 0.30, 0.03), (0.21, 0.34, 0.03), "crew_fab", b, 0.015)
    rbox(g, f.at(0, 0.72, 0.03), (0.16, 0.08, 0.03), "crew_fab", b, 0.015)
    rbox(g, f.at(0, -0.28, 0.05), (0.21, 0.21, 0.05), "crew_fab", b, 0.015)
    for sx in (-1, 1):
        g.box(f.at(sx * 0.09, 0.28, 0.063), (0.022, 0.34, 0.002), "red", b)
    g.box(f.at(0, 0.0, 0.066), (0.03, 0.03, 0.006), "seat_frame", b)


def floor_and_monuments():
    g = Geo()
    ds = stations(D_CAB0 - 0.06, D_CAB1, 0.5)
    g.strip([[P(-(fuse_hw(Y(d), Z(FLOOR_H)) - 0.09), d, FLOOR_H), P(-0.33, d, FLOOR_H)] for d in ds], "carpet", toward=P(0, 17, 9))
    g.strip([[P(0.33, d, FLOOR_H), P(fuse_hw(Y(d), Z(FLOOR_H)) - 0.09, d, FLOOR_H)] for d in ds], "carpet", toward=P(0, 17, 9))
    g.strip([[P(-0.33, d, FLOOR_H), P(0.33, d, FLOOR_H)] for d in stations(BIN_D[0], BIN_D[1], 1.0)], "aisle", toward=P(0, 17, 9))
    for a, b in ((D_CAB0 - 0.06, BIN_D[0]), (BIN_D[1], D_CAB1)):
        g.strip([[P(-0.33, d, FLOOR_H), P(0.33, d, FLOOR_H)] for d in (a, b)], "vinyl", toward=P(0, 17, 9))
        g.strip([[P(-1.2, d, FLOOR_H + 0.002), P(1.2, d, FLOOR_H + 0.002)] for d in (a + 0.08, b - 0.1)], "vinyl", toward=P(0, 17, 9))
    for s in (-1, 1):
        # seat tracks, the photoluminescent path either side of the aisle
        for x in (0.62, 1.42):
            g.box(P(s * x, 17.2, FLOOR_H + 0.002), (0.016, 11.0, 0.003), "seat_frame")
        g.box(P(s * 0.335, 17.2, FLOOR_H + 0.0015), (0.010, 11.0, 0.002), "path")
    # forward: the galley right, the lavatory left, behind the door zone; partitions ahead of row 1
    monument(g, 0.40, 1.80, 5.60, 6.08)
    monument(g, -0.40, -1.80, 5.60, 6.08)
    galley_front(g, Face(P(0.93, 5.596, FLOOR_H + 0.83), V((0, 0, 1)), V((-1, 0, 0))), 0.52, 0.83, 4)
    lav_door(g, Face(P(-0.90, 5.596, FLOOR_H + 0.96), V((0, 0, 1)), V((-1, 0, 0))))
    jump_seat(g, P(-0.62, D_CAB0 + 0.02, FLOOR_H + 0.80), V((0, -1, 0)))
    jump_seat(g, P(-1.12, D_CAB0 + 0.02, FLOOR_H + 0.80), V((0, -1, 0)))
    # the cabin crew's panel by door 1L
    g.box(P(-0.55, D_CAB0 + 0.012, 5.05), (0.10, 0.012, 0.08), "mask")
    g.box(P(-0.55, D_CAB0 + 0.026, 5.06), (0.085, 0.002, 0.055), "belt_sign")
    for s in (-1, 1):
        g.box(P(s * 1.05, 6.12, FLOOR_H + 0.60), (0.70, 0.015, 0.60), "cabin")
        g.box(P(s * 1.05, 6.137, FLOOR_H + 0.62), (0.60, 0.002, 0.42), "seat_hi")
    # aft: two lavatories behind the last row, the galley across the back, crew seats on the lavatories' walls
    for s in (-1, 1):
        monument(g, s * 0.36, s * 1.78, 28.32, 29.00)
        f = Face(P(s * 0.357, 28.66, FLOOR_H + 0.96), V((0, 0, 1)), V((0, s, 0)))
        lav_door(g, f)
        jump_seat(g, P(s * 0.80, 29.005, FLOOR_H + 0.80), V((0, -1, 0)))
    f = Face(P(0, 30.15, FLOOR_H + 0.83), V((0, 0, 1)), V((-1, 0, 0)))
    galley_front(g, f, 1.22, 0.83, 7)
    monument(g, -1.5, 1.5, 30.16, 30.90, 5.45)
    g.finish("cabin floor", smooth=30)


def cabin_fit():
    sidewalls()
    ceiling()
    bins()
    seats()
    floor_and_monuments()


# ---------------------------------------------------------------- export
# Every piece the game looks for by name (PIECES in src/aircraft/a320/mod.rs);
# every other object of the collection is exported too (labels, the cabin).
SIDE_PIECES = ["wing"] + [f"slat {k}" for k in range(1, 6)] + ["inboard flap", "outboard flap", "aileron"] + [f"spoiler {k}" for k in range(1, 6)] + [
    "nav light", "wing light", "landing light", "nacelle", "fan", "reverser", "main leg", "main upper stay", "main lower stay", "main oleo", "main upper link", "main lower link",
    "main wheels", "nose gear door", "aft nose gear door", "main gear door", "elevator"]
EXPECTED = ["radome", "nose section", "windshield", "windshield frame", "fuselage", "door 1L", "door 1R", "door 4L", "door 4R", "forward cargo door", "aft cargo door", "cabin windows",
            "tail cone", "tail light", "APU flap", "fin", "rudder", "stabiliser", "nose leg", "nose upper stay", "nose lower stay", "nose fork", "nose upper link", "nose lower link", "nose wheel"] + [
    f"{s} {n}" for s in ("left", "right") for n in SIDE_PIECES]


def game_mat(m):
    if m is None:
        return "skin"
    name = m.get("game") or (m.name[5:].split(".")[0] if m.name.startswith("a320_") else None)
    return name if name in MATS else "skin"


def export(path):
    out = bytearray(b"FFAC")
    obs = sorted((o for o in COLL.all_objects if o.type == "MESH" and o.data.polygons), key=lambda o: o.name)
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"a320 export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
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
        uvl = me.uv_layers.get("uv")
        verts, index, idx = [], [], {}
        for tri in me.loop_triangles:
            mat = game_mat(me.materials[tri.material_index] if tri.material_index < len(me.materials) else None)
            gid, pat, col, extra = MATS[mat]
            for k in range(3):
                vi = tri.vertices[k]
                n = (nm @ V(tri.split_normals[k])).normalized()
                uv = tuple(uvl.data[tri.loops[k]].uv) if uvl else (0.0, 0.0)
                key = (vi, round(uv[0], 3), round(uv[1], 3), round(n.x, 2), round(n.y, 2), round(n.z, 2), mat)
                if key not in idx:
                    p = mw @ me.vertices[vi].co
                    idx[key] = len(verts)
                    verts.append((*game(p), *game(n), *col, float(gid), float(pat), 0.0 if gid == 14 else 0.3, float(extra), uv[0], uv[1]))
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
        if not ob.name.startswith("label|"):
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
    cam_data.clip_end = 2000.0
    cam_data.clip_start = 0.05
    return cam, cam_data


def turn(o, f):
    """Pose a flap, slat, spoiler, reverser or door at fraction f of its travel."""
    p = V(o["pivot"])
    if "reverser" in o.name or o.name in [n[0] for n in PAX_DOORS]:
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
    cam, cam_data = camera()
    views = (("three_quarter", P(19, -8, 9), 50, P(0, 17, 3.5)), ("side", P(-70, 18.5, 5), 50, P(0, 18.5, 4.5)), ("top", P(0.01, 18.5, 90), 50, P(0, 18.5, 0)),
             ("front", P(0.01, -45, 4.5), 45, P(0, 5, 4.5)), ("rear_low", P(-18, 48, 1.5), 50, P(0, 20, 4)), ("rear", P(12, 50, 9), 50, P(0, 30, 5)),
             ("engines", P(12, 20, 3.0), 45, P(5.75, 13.5, 2.0)), ("engine_front", P(9.5, 5.5, 2.4), 45, P(5.75, 12, 1.9)),
             ("nose", P(-7, -4, 4.6), 45, P(0, 3.0, 3.7)), ("nose_side", P(-9, 3, 4.4), 45, P(0, 3, 4.0)), ("nose_front", P(-1.5, -8, 4.6), 50, P(0, 3, 3.8)),
             ("under", P(16, -2, -6), 45, P(0, 15, 2.5)), ("gear", P(10, 10, 1.5), 45, P(2.2, 17.6, 1.6)), ("main_close", P(6.6, 13.5, 1.3), 40, P(3.5, 17.6, 1.6)), ("nose_gear", P(-4.0, 1.2, 1.2), 45, P(0, 5.0, 1.2)),
             ("wing", P(21, 12, 10), 45, P(9, 18, 3.5)), ("tail", P(-14, 46, 8), 45, P(0, 34, 6)), ("winglet", P(24, 17, 7), 45, P(17, 22, 5.0)), ("windows", P(-6, 7, 4.6), 45, P(-1.9, 9, 4.2)))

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
        for o in obs.values():
            if o.name in EXPECTED and (o.get("parent") or "gear door" in o.name or o.name.endswith((" leg", " stay"))):
                o.matrix_world = gear_world(obs, o.name, g)

    pose_gear(1.0)
    for v in views:
        shoot(*v)
    for g in (0.9, 0.5, 0.2):
        pose_gear(g)
        shoot(f"gear_cycle_{round(g * 100):02d}", P(10, 8, 0.6), 40, P(2.0, 17.6, 2.0))
        shoot(f"nose_cycle_{round(g * 100):02d}", P(-4.0, 1.2, 1.2), 45, P(0, 4.6, 1.6))
    pose_gear(1.0)
    moved = [o for o in obs.values() if any(k in o.name for k in ("flap", "spoiler", "slat", "reverser")) or o.name in [n[0] for n in PAX_DOORS] or "cargo door" in o.name]
    for o in moved:
        turn(o, 1.0)
    shoot("landing", P(19, 28, 9), 40, P(6, 17, 2.5))
    shoot("landing_low", P(13, 6, 1.5), 40, P(6, 16, 2.5))
    shoot("landing_side", P(-22, 22, 2.0), 40, P(-5, 17, 2.5))
    shoot("door_open", P(-9, -1, 4.6), 45, P(-1.5, 5.0, 4.2))
    shoot("door_aft", P(-8, 24, 5.6), 45, P(-1.5, 29.5, 4.2))
    shoot("cargo", P(10, 3, 2.6), 45, P(1.5, 8.2, 2.8))
    shoot("reverser", P(11, 22, 3.0), 45, P(5.75, 13.5, 2.0))
    for o in moved:
        o.matrix_world = Matrix.Identity(4)
    pose_gear(0.0)
    shoot("gear_up_under", P(16, -2, -6), 45, P(0, 15, 2.5))
    for o in obs.values():
        o.matrix_world = Matrix.Identity(4)


def look_from(outdir, name, eye, yaw, pitch, lens=14):
    sc = bpy.context.scene
    d = V((math.sin(math.radians(yaw)) * math.cos(math.radians(pitch)), math.cos(math.radians(yaw)) * math.cos(math.radians(pitch)), math.sin(math.radians(pitch))))
    cam = sc.camera
    cam.location = eye
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = lens
    sc.render.filepath = os.path.join(outdir, name + ".png")
    bpy.ops.render.render(write_still=True)


def render_eye(outdir):
    """What the captain's and a passenger's eyes see inside (the glass hidden)."""
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.display.shading.light = "STUDIO"
    sc.display.shading.color_type = "MATERIAL"
    sc.display.shading.show_cavity = True
    sc.render.resolution_x, sc.render.resolution_y = 1280, 800
    camera()
    for n in ("windshield", "cabin windows"):
        if n in bpy.data.objects:
            bpy.data.objects[n].hide_render = True
    eye = P(-0.53, 2.41, 4.56)
    for name, yaw, pitch, lens in (("eye_ahead", 0, -12, 16), ("eye_left", -65, -12, 14), ("eye_right", 50, -20, 14), ("eye_up", 10, 45, 14), ("eye_down", 25, -52, 16), ("eye_panel", 10, -24, 28), ("eye_mid", 32, -20, 26)):
        look_from(outdir, name, eye, yaw, pitch, lens)
    look_from(outdir, "deck_aft", P(0, 4.2, 4.95), 0, -22, 14)
    look_from(outdir, "deck_back", P(0, 2.0, 4.75), 180, -15, 14)
    look_from(outdir, "cabin_aisle", P(0, 7.2, 5.0), 180, -6, 18)
    look_from(outdir, "cabin_fwd", P(0, 14.0, 5.0), 0, -6, 18)
    look_from(outdir, "cabin_seat", P(-1.35, 12.9, 4.62), -35, -8, 16)
    look_from(outdir, "cabin_window", P(-0.9, 12.9, 4.62), -90, -10, 16)
    look_from(outdir, "cabin_galley", P(0, 6.2, 4.9), 0, -5, 14)
    look_from(outdir, "cabin_aft", P(0, 26.5, 4.95), 180, -5, 14)


def main():
    global COLL, CUTS
    if EXPORT_ONLY:
        COLL = bpy.data.collections.get("A320")
        if COLL is None:
            raise SystemExit("a320 export: no 'A320' collection in this file (open assets/blender/a320.blend)")
        export(os.path.join(ASSETS, "a320.bin.gz"))
        check_gear()
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("A320")
        bpy.context.scene.collection.children.link(COLL)
        CUTS = bpy.data.collections.new("A320 cutters")
        bpy.context.scene.collection.children.link(CUTS)
        CUTS.hide_render = True
        make_materials()
        steps = [fuselage, wings, nacelles, tail, gear, doors, flight_deck, cabin_fit]
        if PARTS:
            steps = [f for f in steps if f.__name__ in PARTS]
        for f in steps:
            f()
        if not NO_SAVE:
            os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
            bpy.context.preferences.filepaths.save_version = 0
            export(os.path.join(ASSETS, "a320.bin.gz"))
        if not PARTS:
            check_gear()
        if not NO_SAVE:
            bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "a320.blend"), compress=True)
    if RENDER:
        render_previews(RENDER, ONLY)
    if EYE_DIR:
        render_eye(EYE_DIR)


main()
