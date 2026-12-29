# The B-2A Spirit for FableFlight, built procedurally in Blender.
#
#   blender -b --factory-startup --python assets/blender/b2.py -- <repo>/assets [--render <dir>] [--guides <dir>]
#
# Builds the flying wing from analytic surfaces (the planform's twelve
# straight edges, a thickness and camber distribution, the centre body and
# crew hump over it, a hump over each pair of engines), one object per piece
# that moves or breaks off on its own, saves it as assets/blender/b2.blend
# and exports assets/b2.bin.gz, which src/aircraft/b2 loads. That rebuild
# starts from scratch, so it throws away anything edited by hand in the .blend.
#
# To keep hand edits, export the .blend as it stands instead (save it first):
#
#   blender -b assets/blender/b2.blend --python assets/blender/b2.py -- <repo>/assets --export-only
#
# Edit freely: reshape meshes, add modifiers (they are applied on export),
# move or turn pieces (each carries its hinge along), assign the b2_
# materials. Keep the piece names and the "B-2A" collection: the game finds
# pieces by name (see EXPECTED below); objects with other names are ignored.
# How each piece moves is set in Rust by its name; each object records where
# its hinge is in its own frame (custom properties "pivot", "axis", "angle").
#
# The toolkit (Geo and what follows it) is the Raptor's (f22.py).
#
# Bake the four projected skin views with python assets/blender/b2_paint.py.
#
# References and figures (also in src/aircraft/b2/mod.rs):
# - USAF and Northrop Grumman fact sheets: span 172 ft (52.43 m), length
#   69 ft (21.03 m), height 17 ft (5.18 m); four F118-GE-100 of 17,300 lbf.
# - Wing area 5,140 sq ft (477.5 m2): the widely published figure.
# - The planform: twelve straight edges, every one parallel to one of the two
#   leading edges (swept 33 deg: Sweetman, "Inside the Stealth Bomber");
#   the trailing edge's kinks are at the span stations measured from the
#   USAF schematic by Cross, Faber and Telles (Virginia Tech AOE 4124, 2009:
#   72.6, 43.84, 21.34 and 13.0 ft), moved by up to half a metre so that the
#   33 deg edges give the published length and area together (their drawing's
#   35 deg sweep gives the length with a 34.7 deg leading edge).
#   This planform: 477.7 m2, mean chord 12.49 m.
# - The control surfaces (VT AOE 4124 after Chudoba, "Stability and Control
#   of Conventional and Unconventional Aircraft Configurations", p. 201): a
#   split drag rudder outboard, one elevon on the outer wing, two on the inner
#   wing, and the gust load alleviation surface (the "beaver tail") between.
#   They are flat plates (Bowers/On the 'Wing): here their chords are
#   estimates from photographs.
# - Sharp leading edge, drooped across the centre body; about 2 deg of
#   washout in the outer panel (On the 'Wing, measured from the USAF 4-view;
#   3 deg here at the tip).
# - Thickness, the crew hump, the nacelles, inlets, nozzles, windows and the
#   landing gear: estimates from photographs (USAF, Wikimedia Commons:
#   DF-ST-90-07390, 030917-F-3488S-041, 060707-F-3961R-003). The main gear
#   track (12.2 m) and the tyre sizes are estimates; none are published.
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


def tab(table, x):
    """Linear interpolation in a table of (x, value), x ascending."""
    if x <= table[0][0]:
        return table[0][1]
    for (x0, y0), (x1, y1) in zip(table, table[1:]):
        if x <= x1:
            return lerp(y0, y1, (x - x0) / (x1 - x0))
    return table[-1][1]


# ---------------------------------------------------------------- materials
# name: (game material id, surface pattern, linear colour, extra); ids as airframe::mat.
MATS = {
    "skin": (15, 17, (0.080, 0.086, 0.090), 0),   # the B-2's dark grey, projected paint
    "deck": (15, 17, (0.080, 0.086, 0.090), 3),  # the exhaust troughs behind the nozzles: heat-stained liners (skinb2.wgsl)
    "edge": (15, 0, (0.075, 0.080, 0.085), 0),   # lips and frames, painted
    "seal": (10, 0, (0.022, 0.022, 0.024), 0),   # the hinge lines' and cut-outs' faces, dark in their gaps
    "inlet": (10, 0, (0.030, 0.031, 0.034), 0),
    "fan": (3, 0, (0.20, 0.20, 0.21), 0),
    "exhaust": (11, 0, (0.30, 0.28, 0.26), 0),
    "nozzle_in": (11, 0, (0.06, 0.055, 0.05), 1),
    "glass": (7, 0, (0.10, 0.10, 0.10), 0),
    "frame": (15, 0, (0.066, 0.070, 0.075), 0),
    "strut": (0, 0, (0.70, 0.70, 0.67), 0),
    "line": (5, 0, (0.03, 0.03, 0.032), 0),      # hoses and wiring
    "brake": (3, 0, (0.20, 0.19, 0.18), 2),
    "door_in": (0, 0, (0.62, 0.62, 0.59), 0),
    "aux_in": (15, 0, (0.10, 0.105, 0.11), 0),   # the auxiliary inlet doors' insides
    "well": (0, 0, (0.62, 0.63, 0.60), 0),
    "chrome": (3, 0, (0.85, 0.86, 0.88), 1),
    "steel": (3, 0, (0.32, 0.32, 0.33), 0),
    "rubber": (4, 0, (0.018, 0.018, 0.02), 0),
    "hub": (0, 0, (0.70, 0.70, 0.68), 0),
    "nav_red": (8, 0, (1.0, 0.06, 0.05), 0),
    "nav_green": (8, 0, (0.05, 1.0, 0.25), 1),
    "tail_white": (8, 0, (1.0, 1.0, 1.0), 2),
    "landing": (8, 0, (1.0, 1.0, 0.95), 5),
    "strobe": (8, 0, (1.0, 0.10, 0.06), 4),
    "bomb": (3, 0, (0.62, 0.64, 0.66), 0),          # B83-1 brushed aluminum/silver casing
    "bomb_tail": (3, 0, (0.24, 0.25, 0.27), 0),     # B83-1 aft parachute housing and fins: dark satin metal
    "bomb_nose": (15, 0, (0.04, 0.042, 0.045), 0),  # B83-1 dark nose radome/band accent
    "band": (0, 0, (0.86, 0.58, 0.02), 0),          # yellow tactical nuclear band
}
MAT = {}


def make_materials():
    for name, (gid, _pat, col, _x) in MATS.items():
        m = bpy.data.materials.get("b2_" + name) or bpy.data.materials.new("b2_" + name)
        srgb = tuple(max(c, 0.0) ** (1 / 2.2) for c in col)
        m.diffuse_color = (*srgb, 0.3 if gid in (7, 17) else 1.0)
        m["game"] = name
        MAT[name] = m


# ---------------------------------------------------------------- mesh building
class Geo:
    def __init__(self):
        self.bm = bmesh.new()
        self.mats = []
        self.facing = []  # (face, point it must face)

    def mi(self, m):
        if m not in self.mats:
            self.mats.append(m)
        return self.mats.index(m)

    def vert(self, p):
        return self.bm.verts.new(p)

    def face(self, vs, m, toward=None):
        if len(vs) >= 3:
            # (leave out slivers: the zero-height steps where a lip or an exit fades out)
            area = 0.0
            for k in range(1, len(vs) - 1):
                area += (vs[k].co - vs[0].co).cross(vs[k + 1].co - vs[0].co).length
            if area < 1e-7:
                return None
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

    def loft(self, rings, m, cap0=True, cap1=True, cap_mat=None):
        vr = []
        for r in rings:
            if max((p - r[0]).length for p in r) < 1e-5:
                vr.append([self.bm.verts.new(r[0])])
            else:
                vr.append([self.bm.verts.new(p) for p in r])
        n = len(rings[0])
        for a, b in zip(vr, vr[1:]):
            for i in range(n):
                j = (i + 1) % n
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
        vr = [[self.bm.verts.new(p) for p in r] for r in rows]
        for a, b in zip(vr, vr[1:]):
            for i in range(len(a) - 1):
                self.face([a[i], a[i + 1], b[i + 1], b[i]], m, toward)

    def box(self, c, h, m, basis=None):
        ax, ay, az = basis or (V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1)))
        vs = [self.bm.verts.new(c + ax * (h[0] * sx) + ay * (h[1] * sy) + az * (h[2] * sz)) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            mid = sum((vs[k].co for k in q), V((0, 0, 0))) / 4
            self.face([vs[k] for k in q], m, mid + (mid - c))

    def finish(self, name, smooth=38.0, pivot=None, axis=None, angle=0.0, recalc=True, parent=None, coll=None, weld=0.0, closed=False):
        bm = self.bm
        if weld > 0.0:
            bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=weld)
        if recalc:
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if closed and bm.calc_volume(signed=True) < 0.0:
            # (thin, sharp-edged solids can come out of that inside out)
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
        for f, toward in self.facing:
            if not f.is_valid:
                continue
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


def cutter_solid(name, rings, m="well"):
    """A solid lofted through closed rings that a hole is cut with: kept in its
    own collection, out of the export. What it cuts takes its finish."""
    g = Geo()
    g.loft(rings, m)
    ob = g.finish(name, smooth=30, coll=CUTS)
    ob.hide_render = True
    ob.display_type = "WIRE"
    return ob


def carve(ob, cutters, smooth=38.0):
    for c in cutters:
        md = ob.modifiers.new("cut", "BOOLEAN")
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


def lathe(g, c, axis, prof, m, n=24, cap_mat=None, caps=(True, True)):
    """Revolve (radius, distance along axis) about the axis through c."""
    axis = axis.normalized()
    u, w = frame_at(axis)
    rings = [[c + axis * a + (u * math.cos(t) + w * math.sin(t)) * r for t in (2 * math.pi * k / n for k in range(n))] for (r, a) in prof]
    g.loft(rings, m, caps[0], caps[1], cap_mat)


def pair_axis(right_axis, s):
    """The axis a mirrored piece turns about so equal angles move both sides alike (as Builder::pair)."""
    return right_axis if s > 0 else -M(right_axis, -1)


# ---------------------------------------------------------------- the planform
# Span stations (m out from the centreline) and stations aft of the nose. Every
# edge is swept 33 degrees one way or the other.
TAN = math.tan(math.radians(33.0))
SPAN = 86 * 0.3048           # the half span, 26.21 m
KINK = (22.11, 13.62, 5.98, 4.45)   # the trailing edge's kinks: outer point, outer notch, inner point, inner notch
P1A = TAN * (2 * SPAN - KINK[0])
N1A = P1A - TAN * (KINK[0] - KINK[1])
P2A = N1A + TAN * (KINK[1] - KINK[2])
N2A = P2A - TAN * (KINK[2] - KINK[3])
CA = N2A + TAN * KINK[3]     # the centre chord: 21.03 m, the overall length
NOSE = 10.0                  # the nose is this far ahead of the centre of gravity


def Y(ya):
    """Blender y of a station `ya` aft of the nose."""
    return NOSE - ya


def P(x, ya, z):
    return V((x, NOSE - ya, z))


def le_a(ax):
    return TAN * ax


def te_a(ax):
    y1, y2, y3, y4 = KINK
    if ax <= y4:
        return CA - TAN * ax
    if ax <= y3:
        return N2A + TAN * (ax - y4)
    if ax <= y2:
        return P2A - TAN * (ax - y3)
    if ax <= y1:
        return N1A + TAN * (ax - y2)
    return P1A - TAN * (ax - y1)


def chord(ax):
    return te_a(ax) - le_a(ax)


# Control surfaces, flat plates hinged ahead of the trailing edge: span from,
# to, chord (m). The gust load alleviation surface spans the centre between
# the inner notches, hinged on a line straight across.
SURFACES = [("inner elevon", 6.25, 9.85, 1.85), ("middle elevon", 9.95, 13.45, 1.75), ("outer elevon", 13.80, 18.15, 1.55), ("drag rudder", 18.25, 21.95, 1.55)]
GLAS_HINGE = 18.40
GLAS_X = (CA - GLAS_HINGE) / TAN   # 4.05: where its hinge meets the trailing edge
GAP = 0.012


def skin_end(ax):
    """Where the fixed skin ends at a span station: the trailing edge, or a control surface's hinge."""
    if ax < GLAS_X:
        return GLAS_HINGE
    for _, x0, x1, w in SURFACES:
        if x0 <= ax <= x1:
            return te_a(ax) - w
    return te_a(ax)


# ---------------------------------------------------------------- the sections
# Thickness ratio along the span, washout (deg), the leading edge's droop over
# the centre body (m), the chord plane's height.
TAU = [(0.0, 0.100), (3.0, 0.104), (6.0, 0.105), (9.0, 0.100), (13.6, 0.090), (20.0, 0.084), (26.2, 0.076)]
TWIST = [(0.0, 0.0), (7.0, 0.0), (13.6, 1.2), (26.2, 3.0)]
DROOP = [(0.0, 0.32), (4.5, 0.30), (7.5, 0.12), (10.0, 0.0)]
Z_W = -0.15
UPPER = 0.58   # share of the thickness above the camber line


def le_pow(ax):
    """The nose of the section: a sharp beak on the centreline growing into the
    wing's rounded, blunt leading edge (photograph: the leading edge seen from
    beside the nose, twz.com 38479, 82-1069)."""
    return lerp(0.62, 0.50, smoothstep(2.5, 7.0, ax))


def fthick(u, ax=0.0):
    """Thickness distribution, 1 at its thickest."""
    if u <= 0.0 or u >= 1.0:
        return 0.0
    p = le_pow(ax)
    um = p / (p + 1.1)
    k = 3.083 if p == 0.62 else 1.0019 / (um ** p * (1 - um) ** 1.1)
    return k * u ** p * (1 - u) ** 1.1


def mean(ax, u):
    c = chord(ax)
    m = Z_W + (u - 0.25) * c * math.tan(math.radians(tab(TWIST, ax)))
    m -= tab(DROOP, ax) * max(0.0, 1 - u / 0.22) ** 2
    m += 0.04 * smoothstep(0.7, 1.0, u)
    return m


def wing_t(ax, u):
    return chord(ax) * tab(TAU, ax) * fthick(u, ax)


# The centre body over the wing: how much thicker it is above and below at
# the centreline (by station aft of the nose), and how far out it reaches. The
# crew compartment is the hump at its front, the windscreen on its face.
D_U = [(0, 0.0), (0.8, 0.10), (1.8, 0.18), (2.6, 0.24), (3.1, 0.36), (3.6, 0.55), (4.1, 0.74), (4.6, 0.86), (5.3, 0.94), (6.2, 0.95), (8.0, 0.84), (10.0, 0.66), (12.0, 0.50), (14.0, 0.35), (16.0, 0.22), (18.0, 0.10), (19.6, 0.03), (21.1, 0.0)]
W_U = [(0, 0.05), (1.0, 0.9), (2.5, 1.40), (4.0, 1.62), (6.0, 1.78), (8.0, 1.95), (11.0, 2.25), (14.0, 2.35), (17.0, 2.1), (19.5, 1.7), (21.1, 1.4)]
D_L = [(0, 0.0), (1.5, 0.05), (4.0, 0.12), (7.0, 0.18), (10.0, 0.18), (13.0, 0.14), (16.0, 0.08), (19.0, 0.02), (21.1, 0.0)]
W_L = [(0, 0.4), (2.0, 2.0), (4.0, 2.8), (8.0, 3.3), (16.0, 3.3), (21.1, 2.6)]


def closing(ax, ya):
    """0 at the leading edge, 1 a little behind it: the bulges close onto the sharp edge."""
    return smoothstep(0.0, 0.35, ya - le_a(ax))


def body_u(ax, ya):
    w = tab(W_U, ya)
    r = ax / max(w, 1e-3)
    if r >= 1.0:
        return 0.0
    return tab(D_U, ya) * (1 - r ** 2.2) ** 0.62 * smoothstep(1.0, 0.7, r) * closing(ax, ya)


def body_l(ax, ya):
    w = tab(W_L, ya)
    r = ax / max(w, 1e-3)
    if r >= 1.0:
        return 0.0
    return tab(D_L, ya) * (1 - r ** 3.5) ** 0.5 * smoothstep(1.0, 0.8, r) * closing(ax, ya)


# The engine nacelles: a hump over each pair of F118s with full shoulders, the
# inlet's upper lip a W in plan (every edge parallel to one of the leading
# edges), its height running down behind the engines to the exhaust: a trough
# sunk into the skin, deepest at the nozzles' exit, its floor coming up to the
# skin just ahead of the trailing edge (photographs: twz.com 38479 and 42909).
XN, WN = 4.10, 1.60
LIP_H, HUMP_H, EXIT_H = 0.60, 0.68, 0.17
LIP_A, EXIT_A = 7.05, 15.35
TROUGH_W, TROUGH_D, TROUGH_L = 1.22, 0.40, 2.70   # half width, depth at the exit, length


def lip_a(ax):
    d = abs(ax - XN)
    return LIP_A + TAN * max(0.0, min(d, WN - d)) if d < WN else LIP_A


def exit_a(ax):
    return EXIT_A


def nac_r(ax):
    return abs(ax - XN) / WN


def nacelle(ax, ya, lip_in=True, exit_in=True):
    """How high the hump stands over the wing (0 outside it). At the lip's own
    station the flag says which side of the step to take."""
    r = nac_r(ax)
    if r >= 1.0:
        return 0.0
    l, e = lip_a(ax), exit_a(ax)
    if ya < l or (ya == l and not lip_in):
        return 0.0
    if ya <= e:
        t = (ya - LIP_A) / (e - LIP_A)
        h = lerp(LIP_H, HUMP_H, smoothstep(0.0, 0.22, t)) if t < 0.22 else lerp(HUMP_H, EXIT_H, smoothstep(0.30, 1.0, t))
    else:
        h = EXIT_H * (1 - smoothstep(e, e + TROUGH_L * 0.9, ya))
    return h * (1 - r ** 2.8) ** 0.80 * smoothstep(1.0, 0.90, r)


def in_trough(ax):
    return max(0.0, min(1.0, (TROUGH_W - abs(ax - XN)) / 0.012))


def trough_d(ya):
    t = max(0.0, min(1.0, (ya - EXIT_A) / TROUGH_L))
    return TROUGH_D * (1 - t) ** 1.15


def deck(ax, ya, exit_in=False):
    """How far the trough's floor lies under the skin round it."""
    e = exit_a(ax)
    if ya < e or (ya == e and exit_in):
        return 0.0
    return in_trough(ax) * (trough_d(ya) + nacelle(ax, ya))


def smax(a, b, k=0.08):
    h = max(k - abs(a - b), 0.0) / k
    return max(a, b) + h * h * k * 0.25


def zu(ax, ya, lip_in=True, exit_in=True):
    """Height of the upper skin."""
    u = (ya - le_a(ax)) / chord(ax)
    base = mean(ax, u) + UPPER * wing_t(ax, u)
    nb = body_u(ax, ya)
    nn = nacelle(ax, ya, lip_in, exit_in)
    ex = smax(nb, nn, min(0.20, 2.0 * min(nb, nn)) + 1e-6)
    return base + ex - deck(ax, ya, exit_in)


def zl(ax, ya):
    """Height of the lower skin."""
    u = (ya - le_a(ax)) / chord(ax)
    return mean(ax, u) - (1 - UPPER) * wing_t(ax, u) - body_l(ax, ya)


def zm(ax, ya):
    """Height of the camber line."""
    return mean(ax, (ya - le_a(ax)) / chord(ax))


# ---------------------------------------------------------------- the skin
# Span stations, two at each place where a control surface starts or ends
# (the skin is cut back to the hinge on one side and runs to the edge on the other).
CREW_X, CREW_A = 2.0, 7.5   # the crew compartment: inside this span station, ahead of this station
WING_X = 7.0                # the wings break off outboard of this
NA, NB, NC, ND = 24, 5, 18, 11   # rows of the skin: to the crew compartment's end, to the lip, to the exit, to the edge


def stations():
    xs = [0.1 * k for k in range(21)] + [CREW_X]
    x = XN - WN
    while x < XN + WN - 1e-6:
        xs.append(x)
        x += WN / 12
    xs.append(XN + WN)
    xs += [XN + s * WN * r for s in (-1, 1) for r in (0.95, 0.985)]
    xs += [XN + s * (TROUGH_W - d) for s in (-1, 1) for d in (0.0, 0.012)]
    xs += [GLAS_X, KINK[3], KINK[2], WING_X, KINK[1], KINK[0]]
    for a, b, n in ((WING_X, KINK[1], 10), (KINK[1], KINK[0], 12), (KINK[0], SPAN - 0.04, 7)):
        xs += [lerp(a, b, k / n) for k in range(1, n)]
    xs.append(SPAN - 0.04)
    out = []
    for x in sorted(set(round(v, 5) for v in xs)):
        if any(abs(x - b) < 1e-4 for _, x0, x1, _ in SURFACES for b in (x0, x1)):
            continue
        out.append((x, x))
    for _, x0, x1, _ in SURFACES:
        out += [(x0, x0 - 1e-4), (x0, x0 + 1e-4), (x1, x1 - 1e-4), (x1, x1 + 1e-4)]
    out.sort(key=lambda t: (t[0], t[1]))
    return out


def breaks(ax, at):
    """Where the skin's rows break at this station: the crew compartment's end,
    the lip, the exit, the skin's end."""
    le, c = le_a(ax), chord(ax)
    end = skin_end(at)
    if nac_r(ax) < 1.0 + 1e-6:
        yl, ye = lip_a(ax), exit_a(ax)
    else:
        # (away from the nacelles the breaks are just rows: keep them inside the chord, in order)
        yl = max(min(lip_a(ax), le + 0.52 * (end - le)), le + 0.35 * (end - le))
        ye = max(min(exit_a(ax), le + 0.86 * (end - le)), yl + 0.4 * (end - yl))
        # (just outboard of a nacelle they part from its lip and exit gradually, or the skin there is all slivers)
        w = smoothstep(XN + WN, XN + WN + 1.6, ax) if ax > XN else 1.0
        yl, ye = lerp(lip_a(ax), yl, w), lerp(exit_a(ax), ye, w)
    ye = max(min(ye, end - 0.02 * (end - le)), yl + 0.01)
    # (the crew compartment ends at CREW_A; elsewhere the first rows just reach most of the way to the lip)
    ycc = le + 0.8 * (yl - le)
    if ax <= CREW_X + 1e-6:
        ycc = min(CREW_A, ycc)
    return le, ycc, yl, ye, end


def rows_at(ax, at):
    """The skin's rows at a station: (ya, lip flag, exit flag, upper only)."""
    le, ycc, yl, ye, end = breaks(ax, at)
    rs = []
    for k in range(NA + 1):
        rs.append((le + (ycc - le) * (1 - math.cos(math.pi / 2 * k / NA)), True, True, False))
    for k in range(1, NB + 1):
        rs.append((lerp(ycc, yl, k / NB), False, True, False))
    rs[-1] = (yl, False, True, False)
    rs.append((yl, True, True, True))        # the lip's top (upper skin only)
    for k in range(1, NC + 1):
        t = (k / NC) ** 1.15
        rs.append((ye if k == NC else lerp(yl, ye, t), True, True, False))
    rs.append((ye, True, False, True))       # the deck under the exit (upper skin only)
    for k in range(1, ND + 1):
        rs.append((lerp(ye, end, k / ND), True, False, False))
    return rs


def skin():
    """The airframe's skin, in pieces: the crew compartment, the centre body
    (with the nacelles), the two wings. Returns the pieces' objects."""
    sts = stations()
    geos = {"crew compartment": Geo(), "centre body": Geo(), "left wing": Geo(), "right wing": Geo()}
    for s in (1, -1):
        rings = []
        for ax, at in sts:
            rs = rows_at(ax, at)
            up = [(ya, P(s * ax, ya, zu(ax, ya, li, ei)), k) for k, (ya, li, ei, _) in enumerate(rs)]
            lo = [(ya, P(s * ax, ya, zl(ax, ya)), k) for k, (ya, li, ei, uo) in enumerate(rs) if not uo]
            rings.append((ax, at, up, lo))

        for (ax0, at0, up0, lo0), (ax1, at1, up1, lo1) in zip(rings, rings[1:]):
            if abs(ax1 - ax0) < 1e-6:
                continue
            mid = (ax0 + ax1) / 2
            if mid < CREW_X:
                piece = lambda k: "crew compartment" if k < NA else "centre body"
            elif mid < WING_X:
                piece = lambda k: "centre body"
            else:
                piece = lambda k, s=s: ("right" if s > 0 else "left") + " wing"
            for sheet, a, b, upper in ((0, up0, up1, True), (1, lo0, lo1, False)):
                for i in range(len(a) - 1):
                    k = a[i][2]
                    # The inlet's mouth and the nozzles' exit: openings, filled by their own pieces.
                    if upper and (rows_at(ax0, at0)[a[i + 1][2]][3]):
                        continue
                    g = geos[piece(k)]
                    vs = [g.vert(a[i][1]), g.vert(b[i][1]), g.vert(b[i + 1][1]), g.vert(a[i + 1][1])]
                    # (counter-clockwise seen from outside)
                    if upper:
                        vs.reverse()
                    if s < 0:
                        vs.reverse()
                    ya = (a[i][0] + a[i + 1][0]) / 2
                    m = "skin"
                    if upper and ya > exit_a(mid) and (deck(mid, ya) > 0.004 or (in_trough(mid) > 0.0 and ya < EXIT_A + TROUGH_L)):
                        m = "deck"
                    g.face(vs, m)
            # The hinge face across the end of the skin (where it is cut back), or the edge.
            g = geos[piece(NA + 1)]
            ua, ub, la, lb = up0[-1][1], up1[-1][1], lo0[-1][1], lo1[-1][1]
            vs = [g.vert(ua), g.vert(la), g.vert(lb), g.vert(ub)]
            g.face(vs, "skin" if (ua - la).length < 0.05 else "seal", (ua + lb) / 2 + V((0, -5, 0)))

        # The side walls of the cut-outs for the control surfaces, at their ends.
        for (ax0, at0, up0, lo0), (ax1, at1, up1, lo1) in zip(rings, rings[1:]):
            if abs(ax1 - ax0) > 1e-6:
                continue
            e0, e1 = skin_end(at0), skin_end(at1)
            if abs(e0 - e1) < 1e-4:
                continue
            ax = ax0
            short, long_ = (e0, e1) if e0 < e1 else (e1, e0)
            n = 8
            pts = [P(s * ax, lerp(short, long_, k / n), zu(ax, lerp(short, long_, k / n), True, False)) for k in range(n + 1)]
            pts += [P(s * ax, lerp(short, long_, k / n), zl(ax, lerp(short, long_, k / n))) for k in range(n, -1, -1)]
            side = ax0 if e0 < e1 else ax1
            out = s * (ax - 0.5) if at0 == (at0 if e0 < e1 else at1) else s * (ax + 0.5)
            # (it faces the side the skin is cut back on)
            cut_side = -1.0 if e1 < e0 else 1.0
            toward = P(s * (ax + cut_side * 0.5), (short + long_) / 2, zm(ax, (short + long_) / 2))
            g = geos["centre body" if ax < WING_X else ("right" if s > 0 else "left") + " wing"]
            g.poly(pts, "seal", toward)

        # The wing tip: a little cap where the edges meet.
        ax, at, up, lo = rings[-1]
        g = geos[("right" if s > 0 else "left") + " wing"]
        pts = [p for _, p, _ in up] + [p for _, p, _ in reversed(lo[1:-1])]
        g.poly(pts, "skin", P(s * (SPAN + 1.0), le_a(SPAN), 0.0))

    obs = {}
    for name, g in geos.items():
        details(name, g)
        obs[name] = g.finish(name, smooth=75, recalc=False, weld=1e-5)
    return obs


def details(name, g):
    """Lights and small things on the skin."""
    if name == "centre body":
        # The upper and lower anti-collision beacons, aft of the crew compartment.
        g.box(P(0, 9.0, zu(0, 9.0) + 0.012), (0.035, 0.06, 0.02), "strobe")
        g.box(P(0, 12.0, zl(0, 12.0) - 0.012), (0.035, 0.06, 0.02), "strobe")
    if name.endswith(" wing"):
        s = 1 if name.startswith("right") else -1
        # Navigation lights under the leading edge near the tip.
        ax = 24.6
        ya = le_a(ax) + 0.35
        g.box(P(s * ax, ya, zl(ax, ya) - 0.01), (0.06, 0.09, 0.012), "nav_green" if s > 0 else "nav_red")


# ---------------------------------------------------------------- control surfaces
def surface_rings(x0, x1, hinge, te, top, bot, n=8, nu=7):
    """Closed sections of a control surface from span station x0 to x1 (right
    side): chordwise from hinge(ax) to te(ax), between top(ax, ya) and bot(ax, ya)."""
    rings = []
    for k in range(n + 1):
        ax = lerp(x0, x1, k / n)
        h, t = hinge(ax), te(ax)
        yas = [lerp(h, t, j / nu) for j in range(nu + 1)]
        ring = [P(ax, ya, top(ax, ya)) for ya in yas] + [P(ax, ya, bot(ax, ya)) for ya in reversed(yas)]
        rings.append(ring)
    return rings


def control_surfaces():
    for s, side in ((1, "right"), (-1, "left")):
        for name, x0, x1, w in SURFACES:
            hinge = lambda ax, w=w: te_a(ax) - w + 0.006
            up = lambda ax, ya: zu(ax, ya, True, False)
            parts = [("", up, zl)]
            if name == "drag rudder":
                # Split: the upper half opens up, the lower half down.
                parts = [(" upper", up, lambda ax, ya: zm(ax, ya) + 0.004), (" lower", lambda ax, ya: zm(ax, ya) - 0.004, zl)]
            for suffix, top, bot in parts:
                g = Geo()
                rings = surface_rings(x0 + GAP, x1 - GAP, hinge, te_a, top, bot)
                if s < 0:
                    rings = [[M(p, -1) for p in r] for r in rings]
                g.loft(rings, "skin")
                h0 = P(x0 + GAP, hinge(x0 + GAP), zm(x0 + GAP, hinge(x0 + GAP)))
                h1 = P(x1 - GAP, hinge(x1 - GAP), zm(x1 - GAP, hinge(x1 - GAP)))
                g.finish(f"{side} {name}{suffix}", smooth=30, pivot=M(h0, s), axis=pair_axis((h1 - h0).normalized(), s), closed=True)

    # The gust load alleviation surface: the "beaver tail" between the inner notches.
    g = Geo()
    x1 = GLAS_X - 0.12
    rings = surface_rings(-x1, x1, lambda ax: GLAS_HINGE + 0.006, lambda ax: te_a(abs(ax)), lambda ax, ya: zu(abs(ax), ya), lambda ax, ya: zl(abs(ax), ya), n=24, nu=6)
    g.loft(rings, "skin")
    # Its tail light, under the tip.
    g.box(P(0, CA - 0.25, zl(0, CA - 0.25) - 0.01), (0.03, 0.05, 0.012), "tail_white")
    g.finish("beaver tail", smooth=30, pivot=P(-x1, GLAS_HINGE, zm(0, GLAS_HINGE)), axis=V((1, 0, 0)), closed=True)


# ---------------------------------------------------------------- inlets and nozzles
def nacelle_xs(n, rmax=0.995):
    return [XN - WN * rmax + 2 * WN * rmax * k / n for k in range(n + 1)]


PLATE_GAP = 0.15     # the splitter plate stands this far off the wing
DUCT = 3.6           # the ducts, from the lip back to the engines' faces


def plate_a(ax):
    """The splitter plate's front edge: smaller teeth, ahead of the lip."""
    d = XN + WN - ax
    p = WN * 2 / 4
    return LIP_A - 0.42 + TAN * (p / 2 - abs((d / p) % 1.0 - 0.5) * p) * 0.9


def plate_z(ax, ya):
    """Its top: level with the mouth's floor, coming down to the skin at its ends."""
    return zu(ax, ya, False, True) + PLATE_GAP * (1 - nac_r(ax) ** 6)


def inlets():
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        n = 32
        xs = nacelle_xs(n)
        up = V((0, 0, 1))
        # The mouth: the lip over the splitter plate's level; its inside a
        # lip's thickness in from the skin.
        top = [P(ax, lip_a(ax), zu(ax, lip_a(ax), True, True)) for ax in xs]
        bot = [P(ax, lip_a(ax), min(plate_z(ax, lip_a(ax)), zu(ax, lip_a(ax), True, True) - 0.004)) for ax in xs]
        cz = [max(0.0, t.z - b.z) for t, b in zip(top, bot)]
        rings = []
        for d in (0.0, 0.05, 0.25, 0.7, 1.3, 2.0, 2.8, DUCT):
            f = d / DUCT
            ring = []
            lip = 0.045 * min(1.0, d / 0.05)
            for row, sg in ((top, -1), (bot, 1)):
                for i in range(n + 1):
                    p = row[i]
                    # (the lip's teeth die out along the duct; the section closes up toward the engines)
                    ya = lerp(NOSE - p.y + d, LIP_A + 0.3 + d, smoothstep(0.0, 0.5, f))
                    e = min(lip, cz[i] * 0.3) if sg < 0 else 0.0
                    z = p.z + sg * e - 0.62 * smoothstep(0.05, 1.0, f) - (0.10 * smoothstep(0.3, 1.0, f) if sg < 0 else 0.0)
                    ring.append(P(XN + (p.x - XN) * (1 - 0.16 * f), ya, z))
            rings.append(ring[:n + 1] + ring[n + 1:][::-1])
        cen = [sum(r, V((0, 0, 0))) / len(r) for r in rings]
        vr = [[g.vert(M(p, s)) for p in r] for r in rings]
        m = len(rings[0])
        for j in range(len(rings) - 1):
            for i in range(m):
                k = (i + 1) % m
                mat = "edge" if j < 1 else "inlet"
                g.face([vr[j][i], vr[j][k], vr[j + 1][k], vr[j + 1][i]], mat, M((cen[j] + cen[j + 1]) / 2, s))
        # The engines' faces at its end, side by side: fan blades round a spinner.
        g.face(vr[-1], "inlet", M(cen[-1] + V((0, 1, 0)), s))
        for dx in (-0.66, 0.66):
            c = cen[-1] + V((dx, 0.03, 0.0))
            lathe(g, M(c, s), V((0, 1, 0)), [(0.0, 0.24), (0.07, 0.20), (0.12, 0.10), (0.14, 0.0)], "steel", n=14, caps=(False, False))
            for b in range(22):
                a = 2 * math.pi * b / 22
                u, w = V((math.cos(a), 0, math.sin(a))), V((-math.sin(a), 0, math.cos(a)))
                q = [c + u * 0.13 - w * 0.02 + V((0, 0.05, 0)), c + u * 0.40 - w * 0.05 + V((0, 0.06, 0)), c + u * 0.40 + w * 0.05, c + u * 0.13 + w * 0.02]
                g.poly([M(p, s) for p in q], "fan", M(c + V((0, 5, 0)), s))
        # The wall between the two engines' ducts, set back behind the lip.
        c0, c1 = LIP_A + 0.45, LIP_A + 0.3 + DUCT
        mid = n // 2
        f0 = 0.45 / DUCT
        zt = lambda f: top[mid].z - 0.03 - 0.62 * smoothstep(0.05, 1.0, f)
        zb = lambda f: bot[mid].z - 0.62 * smoothstep(0.05, 1.0, f)
        wall = [[P(XN + dx, lerp(c0, c1, f), z(lerp(f0, 1.0, f))) for f in (0.0, 0.25, 0.5, 0.75, 1.0) for z in (zt,)] + [P(XN + dx, lerp(c0, c1, f), zb(lerp(f0, 1.0, f))) for f in (1.0, 0.75, 0.5, 0.25, 0.0)] for dx in (-0.025, 0.025)]
        for w, sx in ((wall[0], -1), (wall[1], 1)):
            for k in range(4):
                g.poly([M(p, s) for p in (w[k], w[k + 1], w[8 - k], w[9 - k])], "inlet", M(P(XN + sx * 2, 9.0, 0.5), s))
        g.poly([M(p, s) for p in (wall[0][0], wall[1][0], wall[1][9], wall[0][9])], "edge", M(P(XN, 0.0, 0.8), s))
        # The boundary-layer splitter: a plate over the skin, its front edge
        # sawtoothed, the slot under it dark.
        pn = 48
        pxs = nacelle_xs(pn, 0.999)
        ny = 5
        tops, bots, floor = [], [], []
        for ax in pxs:
            a0, a1 = plate_a(ax), lip_a(ax) + 0.02
            col = [lerp(a0, a1, (j / ny)) for j in range(ny + 1)]
            tops.append([P(ax, ya, plate_z(ax, ya)) for ya in col])
            bots.append([P(ax, ya, plate_z(ax, ya) - (0.012 + 0.02 * min(1.0, j / 2)) * (1 - nac_r(ax) ** 6)) for j, ya in enumerate(col)])
            floor.append([P(ax, ya, zu(ax, min(ya, lip_a(ax)), False, True) - 0.002) for ya in (a1 - 0.03, a1 + 0.5)])
        for i in range(pn):
            for j in range(ny):
                c = tops[i][j]
                g.poly([M(p, s) for p in (tops[i][j], tops[i + 1][j], tops[i + 1][j + 1], tops[i][j + 1])], "edge", M(c + up * 5, s))
                g.poly([M(p, s) for p in (bots[i][j], bots[i + 1][j], bots[i + 1][j + 1], bots[i][j + 1])], "inlet", M(c - up * 5, s))
            g.poly([M(p, s) for p in (tops[i][0], tops[i + 1][0], bots[i + 1][0], bots[i][0])], "edge", M(tops[i][0] + V((0, 5, 0)), s))
            g.poly([M(p, s) for p in (floor[i][0], floor[i + 1][0], floor[i + 1][1], floor[i][1])], "inlet", M(floor[i][0] + up * 5, s))
            b0, b1 = bots[i][-1], bots[i + 1][-1]
            back = V((0, -0.5, 0))
            g.poly([M(p, s) for p in (b0, b1, b1 + back, b0 + back)], "inlet", M(b0 - up * 5, s))
            g.poly([M(p, s) for p in (b0 + back, b1 + back, floor[i + 1][1], floor[i][1])], "inlet", M(b0 + V((0, 5, 0)), s))
        # The lip's edge: a rounded bead along it.
        tube(g, [M(p, s) + V((0, -0.010, -0.018)) for p in top], 0.020, "edge", n=8)
        # Under the auxiliary inlet doors: their openings, dark.
        for k, (ya0, ya1, x0, x1) in enumerate(aux_doors()):
            nx, ny2 = 6, 4
            grid = [[M(P(lerp(x0, x1, i / nx), lerp(ya0, ya1, j / ny2), zu(lerp(x0, x1, i / nx), lerp(ya0, ya1, j / ny2)) + 0.010), s) for i in range(nx + 1)] for j in range(ny2 + 1)]
            g.strip(grid, "inlet", M(P((x0 + x1) / 2, (ya0 + ya1) / 2, 50.0), s))
        g.finish(side + " inlet", smooth=50, recalc=False)


def aux_doors():
    """The auxiliary inlet doors on top of each nacelle, aft of the lip (open
    on the ground and at low speed): station from, to; span from, to."""
    out = []
    for x0, x1 in ((XN - 0.95, XN - 0.20), (XN + 0.20, XN + 0.95)):
        ya0 = LIP_A + 1.75
        out.append((ya0, ya0 + 0.80, x0, x1))
    return out


def aux_door_pieces():
    for s, side in ((1, "right"), (-1, "left")):
        for k, (ya0, ya1, x0, x1) in enumerate(aux_doors()):
            g = Geo()
            rows = []
            for j in range(5):
                ya = lerp(ya0, ya1, j / 4)
                rows.append([P(lerp(x0, x1, i / 4), ya, zu(lerp(x0, x1, i / 4), ya) + 0.022) for i in range(5)])
            top = [[M(p, s) for p in r] for r in rows]
            bot = [[M(p - V((0, 0, 0.018)), s) for p in r] for r in rows]
            vt = [[g.vert(p) for p in r] for r in top]
            vb = [[g.vert(p) for p in r] for r in bot]
            up = M(V((0, 0, 1)), s)
            for j in range(4):
                for i in range(4):
                    c = (top[j][i] + top[j + 1][i + 1]) / 2
                    g.face([vt[j][i], vt[j][i + 1], vt[j + 1][i + 1], vt[j + 1][i]], "skin", c + V((0, 0, 1)))
                    g.face([vb[j][i], vb[j][i + 1], vb[j + 1][i + 1], vb[j + 1][i]], "aux_in", c - V((0, 0, 1)))
            rim = [(0, i) for i in range(4)] + [(j, 4) for j in range(4)] + [(4, i) for i in range(4, 0, -1)] + [(j, 0) for j in range(4, 0, -1)]
            ctr = (top[2][2] + bot[2][2]) / 2
            for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
                mid = (top[ja][ia] + top[jb][ib]) / 2
                g.face([vt[ja][ia], vt[jb][ib], vb[jb][ib], vb[ja][ia]], "aux_in", mid + (mid - ctr))
            h0 = P(x0, ya0, zu(x0, ya0))
            h1 = P(x1, ya0, zu(x1, ya0))
            g.finish(f"{side} aux door {k + 1}", smooth=30, recalc=False, pivot=M(h0, s), axis=pair_axis((h1 - h0).normalized(), s))


def nozzles():
    """The exhausts: a wide slot at the head of each trough, the two engines'
    pipes merging behind it, dark a little way in."""
    for s, side in ((1, "right"), (-1, "left")):
        g = Geo()
        n = 28
        w = TROUGH_W - 0.012
        xs = [XN - w + 2 * w * k / n for k in range(n + 1)]
        top = [P(ax, EXIT_A, zu(ax, EXIT_A, True, True)) for ax in xs]
        bot = [P(ax, EXIT_A, zu(ax, EXIT_A, True, False)) for ax in xs]
        rings = []
        for d in (0.0, 0.04, 0.3, 0.8, 1.5, 2.4):
            f = d / 2.4
            lip = 0.04 * min(1.0, d / 0.04)
            r = [V((XN + (p.x - XN) * (1 - 0.10 * f), p.y + d, p.z - lip - 0.10 * f)) for p in top]
            r += [V((XN + (p.x - XN) * (1 - 0.10 * f), p.y + d, p.z - 0.02 * f)) for p in bot[::-1]]
            rings.append(r)
        cen = [sum(r, V((0, 0, 0))) / len(r) for r in rings]
        vr = [[g.vert(M(p, s)) for p in r] for r in rings]
        m = len(rings[0])
        for j in range(len(rings) - 1):
            for i in range(m):
                k = (i + 1) % m
                g.face([vr[j][i], vr[j][k], vr[j + 1][k], vr[j + 1][i]], "exhaust" if j < 3 else "nozzle_in", M((cen[j] + cen[j + 1]) / 2, s))
        g.face(vr[-1], "nozzle_in", M(cen[-1] - V((0, 1, 0)), s))
        # The wall between the two pipes, well inside.
        g.box(M(cen[4], s), (0.03, 0.8, 0.22), "nozzle_in")
        # The slot's upper lip.
        tube(g, [M(p, s) + V((0, 0, -0.012)) for p in top], 0.014, "exhaust", n=6)
        g.finish(side + " nozzle", smooth=50, recalc=False)


# ---------------------------------------------------------------- the windows
# Four wide panes wrapped round the front of the crew hump: a big one ahead of
# each crew member, its lower edge curving round the hump's foot, and one
# beside each narrowing aft. Corners (span station, station aft of the nose),
# right side, estimated from photographs (twz.com 38479, KC-135 view from
# above; aerospaceweb.org b2_21).
WINDOWS = {
    "front": [(0.07, 3.02), (0.62, 3.08), (1.00, 3.32), (1.12, 3.62), (0.94, 4.33), (0.07, 4.26)],
    "side": [(1.25, 3.78), (1.46, 4.30), (1.53, 4.84), (1.38, 5.04), (1.14, 4.94), (0.99, 4.50)],
}


def outline(corners, n=10):
    pts = []
    for a, b in zip(corners, corners[1:] + corners[:1]):
        for k in range(n):
            pts.append((lerp(a[0], b[0], k / n), lerp(a[1], b[1], k / n)))
    return pts


def grow(pts, d):
    """An outline (2D, counter-clockwise or not) moved out by d."""
    cx = sum(p[0] for p in pts) / len(pts)
    cy = sum(p[1] for p in pts) / len(pts)
    out = []
    for x, y in pts:
        dx, dy = x - cx, y - cy
        l = math.hypot(dx, dy)
        out.append((x + dx / l * d, y + dy / l * d))
    return out


def windows(crew):
    cutters = []
    glass, frames = Geo(), Geo()
    for s in (1, -1):
        for name, corners in WINDOWS.items():
            ol = outline(corners)
            # The hole: a prism through the skin along its outline.
            # (a little outside it, so that its walls lie behind the cockpit's own trim, pit.rs `lining`)
            hole = grow(ol, 0.008)
            rings = [[P(s * x, ya, zu(x, ya) + dz) for x, ya in hole] for dz in (-0.045, 0.12)]
            cutters.append(cutter_solid(f"{name} window cutter", rings, "seal"))
            # The pane: a little larger than the hole, just under the skin:
            # rings of its outline drawn in to its middle.
            big = grow(outline(corners, 5), 0.02)
            cx, cy = sum(p[0] for p in big) / len(big), sum(p[1] for p in big) / len(big)
            rows = []
            for j in range(6):
                f = 1 - j / 5
                rows.append([P(s * x, ya, zu(x, ya) - 0.010) for x, ya in ((cx + (p[0] - cx) * f, cy + (p[1] - cy) * f) for p in big + big[:1])])
            glass.strip(rows, "glass", P(0, 4.6, -40.0) + V((0, 0, 80)))
            # The frame round it, on the skin.
            inner = ol
            outer = grow(ol, 0.05)
            vi = [frames.vert(P(s * x, ya, zu(x, ya) + 0.003)) for x, ya in inner]
            vo = [frames.vert(P(s * x, ya, zu(x, ya) + 0.006)) for x, ya in outer]
            for k in range(len(vi)):
                j = (k + 1) % len(vi)
                frames.face([vi[k], vi[j], vo[j], vo[k]], "frame", vi[k].co + V((0, 0, 1)))
        # The post between the front pane's outer edge and the side pane's, one
        # smooth piece over the narrow strip of skin there.
        (f0, f1), (s0, s1) = ((1.132, 3.615), (0.952, 4.345)), ((1.238, 3.772), (0.978, 4.492))
        rows = []
        for j in range(17):
            t = j / 16
            a, b = (lerp(f0[0], f1[0], t), lerp(f0[1], f1[1], t)), (lerp(s0[0], s1[0], t), lerp(s0[1], s1[1], t))
            row = [(lerp(a[0], b[0], i / 4), lerp(a[1], b[1], i / 4)) for i in range(5)]
            rows.append([P(s * x, ya, zu(x, ya) + 0.012) for x, ya in row])
        frames.strip(rows, "frame", P(0, 4.6, -40.0) + V((0, 0, 80)))
    # The frames face outward (up): the strip winding is set per face above.
    glass.finish("windows", smooth=60, recalc=False)
    frames.finish("window frames", smooth=60, recalc=False)
    carve(crew, cutters, smooth=75)
    # Right through: the cutters' floors, left as the bottoms of pockets, go
    # (their walls, the panes' dark edges, are upright: the prisms are).
    me = crew.data
    seal = [i for i, m in enumerate(me.materials) if m and m.get("game") == "seal"]
    bm = bmesh.new()
    bm.from_mesh(me)
    floors = [f for f in bm.faces if f.material_index in seal and abs(f.normal.z) > 0.02]
    assert floors, "no window floors to open"
    bmesh.ops.delete(bm, geom=floors, context="FACES")
    bm.to_mesh(me)
    bm.free()


# ---------------------------------------------------------------- landing gear (modelled down and locked)
# The twin-wheel nose gear swings aft into its well under the crew
# compartment, a plate on its front following it in (photographs: the plate
# hangs ahead of the leg, the long side doors run back from it; twz.com 38479);
# the real one stands some 2 m further forward, this one where the flight
# model's wheels are (mod.rs `gear`). Each main gear, a four-wheel bogie,
# swings forward into the wing outboard of the engines, the bogie staying
# level. Wheel bottoms with the oleos fully extended at GROUND.
GROUND = -3.25
NOSE_PIVOT = P(0.0, 4.35, -0.30)
NOSE_AXLE = P(0.0, 4.80, GROUND + 0.43)
NOSE_R, NOSE_W, NOSE_TRACK = 0.43, 0.14, 0.25
NOSE_STOWED_Z = -0.47
MAIN_X = 6.10
# The bogie's pivot 10.75 m aft of the nose, 0.63 m behind the centre of
# gravity (10.12 m): about 11° tip-back from 3.25 m up, enough for the
# lift-off attitude, and close enough behind it for the elevons to lift the
# nose (an estimate: photographs put the legs under the wing outboard of the
# inlets, a little behind the middle of the centre chord).
MAIN_PIVOT = P(MAIN_X, 10.90, -0.10)
MAIN_AXLE = P(MAIN_X, 10.75, GROUND + 0.56)   # the bogie's pivot
MAIN_R, MAIN_W = 0.56, 0.19
BOGIE = (0.70, 0.50)   # the axles fore and aft of the pivot, the wheels either side
# The wells: (half width / inner edge, outer edge), stations from, to, roof height.
NOSE_WELL = (0.62, 4.02, 7.42, 0.20)
MAIN_WELL = (5.36, 6.84, 6.62, 11.45, 0.50)
# The doors' fore and aft edges are sawtoothed (each tooth parallel to one of
# the leading edges); the teeth of the skin between them are fixed.
NOSE_TOOTH, MAIN_TOOTH = 0.62, 0.74


def tooth(t, pitch):
    """How far a door's edge stands in from its well's end, t across from the well's side."""
    return TAN * (pitch / 2 - abs((t / pitch) % 1.0 - 0.5) * pitch)


def wheel(g, c, r, hw, out=1.0):
    """A tyre with rounded shoulders and four grooves on a forged wheel: a deep
    dish with its spokes' hand holes on the outside (toward `out`), the brake's
    stack on the inside."""
    ax = V((1, 0, 0))
    profile = [(0.60, -0.86), (0.64, -0.97), (0.74, -1.0),
               (0.85, -0.95), (0.94, -0.80), (0.985, -0.62), (1.0, -0.46)]
    for groove in (-0.27, 0.0, 0.27):
        profile.extend([(1.0, groove - 0.05), (0.982, groove - 0.025),
                        (0.982, groove + 0.025), (1.0, groove + 0.05)])
    profile.extend([(radius, -width) for radius, width in reversed(profile[:7])])
    lathe(g, c, ax, [(r * radius, hw * width) for radius, width in profile], "rubber", n=28, caps=(False, False))
    lathe(g, c, ax * out, [(r * 0.61, -hw * 0.84), (r * 0.625, hw * 0.60), (r * 0.625, hw * 0.88), (r * 0.575, hw * 0.88), (r * 0.54, hw * 0.52), (r * 0.40, hw * 0.34), (r * 0.27, hw * 0.44), (r * 0.25, hw * 0.92), (r * 0.17, hw * 1.0), (0.0, hw * 1.0)], "hub", n=24, caps=(False, False))
    lathe(g, c, ax * out, [(r * 0.61, -hw * 0.84), (r * 0.55, -hw * 0.80), (r * 0.53, -hw * 1.05), (r * 0.20, -hw * 1.05), (0.0, -hw * 0.9)], "brake", n=20, caps=(False, False))
    for k in range(9):
        a = 2 * math.pi * k / 9
        u = V((0, math.cos(a), math.sin(a)))
        w = V((0, -math.sin(a), math.cos(a)))
        # The hand holes, dark, and a bolt between each pair.
        q = c + ax * (out * hw * 0.452) + u * (r * 0.455)
        g.poly([q + (u * math.cos(t) * 0.055 + w * math.sin(t) * 0.075) * r for t in (2 * math.pi * j / 8 for j in range(8))], "inlet", q + ax * out)
        b = c + u.lerp(w, 0.364).normalized() * (r * 0.33) + ax * (out * hw * 0.42)
        g.box(b, (hw * 0.06, r * 0.022, r * 0.022), "steel")


def stow(pivot, down, up):
    d0, d1 = down - pivot, up - pivot
    return d0.cross(d1).normalized(), d0.angle(d1)


def scissors(g, top, bottom, back, m="strut"):
    knee = (top + bottom) / 2 + back
    for a, b in ((top, knee), (knee, bottom)):
        tube(g, [a, b], 0.02, m, n=6)
    g.box(knee, (0.04, 0.03, 0.03), m)


def gear():
    # Nose: aft into the well under the crew compartment.
    l = (NOSE_AXLE - NOSE_PIVOT).length
    dz = NOSE_STOWED_Z - NOSE_PIVOT.z
    ax, ang = stow(NOSE_PIVOT, NOSE_AXLE, NOSE_PIVOT + V((0, -math.sqrt(l * l - dz * dz), dz)))
    along = (NOSE_PIVOT - NOSE_AXLE).normalized()
    low = NOSE_AXLE + along * 0.70
    g = Geo()
    fwd = (V((0, 1, 0)) - along * along.y).normalized()
    X = V((1, 0, 0))
    at = lambda h, f=0.0, x=0.0: NOSE_PIVOT - along * h + fwd * f + X * x
    tube(g, [at(0, 0, -0.42), at(0, 0, 0.42)], 0.065, "strut", n=12)
    tube(g, [NOSE_PIVOT, low], 0.105, "strut", n=20)
    for h, r, d in ((0.55, 0.125, 0.05), (1.02, 0.135, 0.16), (1.55, 0.125, 0.05), (1.80, 0.130, 0.07)):
        lathe(g, at(h), -along, [(0.0, 0.0), (r - 0.01, 0.0), (r, 0.01), (r, d - 0.01), (r - 0.01, d), (0.0, d)], "strut", n=20)
    # The A-frame from the strut out to the hinge's ends, its cross-tube.
    for x in (-0.38, 0.38):
        tube(g, [at(1.08, 0, x * 0.25), at(0, 0, x)], 0.036, "strut", n=8)
    tube(g, [at(0.52, 0, -0.23), at(0.52, 0, 0.23)], 0.024, "strut", n=8)
    # The steering actuators either side of the collar and the steering collar itself.
    for x in (-0.15, 0.15):
        tube(g, [at(1.60, 0.10, x), at(1.60, -0.14, x)], 0.035, "steel", n=10)
        tube(g, [at(1.60, 0.10, x), at(1.60, 0.20, x * 0.8)], 0.018, "chrome", n=8)
    # Landing and taxi lights on a bracket ahead of the strut.
    for h, x in ((1.20, -0.17), (1.20, 0.17), (1.42, 0.17)):
        c = at(h, 0.10, x)
        lathe(g, c, fwd, [(0.0, -0.05), (0.05, -0.045), (0.082, -0.01), (0.085, 0.035), (0.078, 0.035)], "strut", n=16, caps=(False, False))
        g.poly([c + fwd * 0.03 + (X * math.cos(t) + along * math.sin(t)) * 0.079 for t in (2 * math.pi * j / 14 for j in range(14))], "landing", c + fwd)
        tube(g, [c, at(h, 0.02, x * 0.4)], 0.016, "strut", n=6)
    # Hoses and wiring clipped down the back.
    for x, r in ((-0.05, 0.011), (-0.02, 0.008), (0.03, 0.013), (0.06, 0.008)):
        tube(g, [at(0.05, -0.12, x), at(0.5, -0.125, x), at(1.0, -0.155, x * 1.2), at(1.5, -0.14, x), at(1.85, -0.135, x * 1.6)], r, "line", n=5)
    for h in (0.35, 0.8, 1.35, 1.7):
        g.box(at(h, -0.115), (0.085, 0.018, 0.010), "steel", (X, fwd, along))
    # The tow and jacking fittings low on the strut.
    tube(g, [at(1.93, 0.0, -0.15), at(1.93, 0.0, 0.15)], 0.022, "steel", n=8)
    g.finish("nose leg", pivot=NOSE_PIVOT, axis=ax, angle=ang)

    # The plate on the leg's front: drawn where it lies with the leg stowed,
    # just inside the shut doors, then turned down with the leg.
    g = Geo()
    hw = 0.50
    a0, a1 = 5.02, 6.75
    rows, inner = [], []
    nx, ny = 12, 8
    for j in range(ny + 1):
        ro, ri = [], []
        for i in range(nx + 1):
            x = lerp(-hw, hw, i / nx)
            # (a W at its head, a V at its foot)
            f = a0 + TAN * (0.25 - abs(abs(x) - 0.25)) * 1.2
            b = a1 - TAN * abs(x) * 1.1
            ya = lerp(f, b, j / ny)
            z = zl(abs(x), ya) + 0.045
            ro.append(P(x, ya, z))
            ri.append(P(x, ya, z + 0.03))
        rows.append(ro)
        inner.append(ri)
    g.strip(rows, "skin", P(0, 6, -50))
    g.strip(inner, "door_in", P(0, 6, 50))
    rim = [(0, i) for i in range(nx)] + [(j, nx) for j in range(ny)] + [(ny, i) for i in range(nx, 0, -1)] + [(j, 0) for j in range(ny, 0, -1)]
    mid = rows[ny // 2][nx // 2]
    for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
        e = (rows[ja][ia] + rows[jb][ib]) / 2
        g.poly([rows[ja][ia], rows[jb][ib], inner[jb][ib], inner[ja][ia]], "door_in", e + (e - mid))
    # Ribs on its back.
    for ya in (5.55, 5.95, 6.30):
        g.box(P(0, ya, zl(0, ya) + 0.10), (0.36, 0.015, 0.03), "door_in")
    for x in (-0.30, 0.30):
        g.box(P(x, 5.9, zl(0.3, 5.9) + 0.095), (0.012, 0.50, 0.022), "door_in")
    turn = Matrix.Translation(NOSE_PIVOT) @ Matrix.Rotation(-ang, 4, ax) @ Matrix.Translation(-NOSE_PIVOT)
    for v in g.bm.verts:
        v.co = turn @ v.co
    g.facing = [(f, turn @ t) for f, t in g.facing]
    # The links that hold it off the leg.
    for h in (0.75, 1.30):
        for x in (-0.28, 0.28):
            tube(g, [at(h, 0.04, x * 0.3), at(h + 0.05, 0.66, x)], 0.020, "strut", n=6)
    g.finish("nose leg plate", pivot=NOSE_PIVOT, axis=ax, parent="nose leg", recalc=False)

    down = (NOSE_AXLE - NOSE_PIVOT).normalized()
    g = Geo()
    tube(g, [low + along * 0.10, NOSE_AXLE + along * 0.16], 0.08, "chrome", n=14)
    g.box(NOSE_AXLE + along * 0.12, (0.12, 0.08, 0.08), "strut")
    tube(g, [NOSE_AXLE + V((-NOSE_TRACK - 0.02, 0, 0)), NOSE_AXLE + V((NOSE_TRACK + 0.02, 0, 0))], 0.045, "steel")
    scissors(g, low + V((0, 0.10, 0)), NOSE_AXLE + along * 0.20 + V((0, 0.09, 0)), V((0, 0.20, 0)))
    g.finish("nose fork", pivot=NOSE_AXLE, axis=down, parent="nose leg")

    g = Geo()
    for dx in (-NOSE_TRACK, NOSE_TRACK):
        wheel(g, NOSE_AXLE + V((dx, 0, 0)), NOSE_R, NOSE_W, 1.0 if dx > 0 else -1.0)
    g.finish("nose wheels", pivot=NOSE_AXLE, axis=V((1, 0, 0)), parent="nose fork")

    # Mains: each leg swings forward about a lateral axis; the bogie turns back
    # by as much about its own pivot (Rust `anim`), so it stows level.
    for s, side in ((1, "right"), (-1, "left")):
        piv, axl = M(MAIN_PIVOT, s), M(MAIN_AXLE, s)
        l = (axl - piv).length
        dz = -0.13 - piv.z
        target = piv + V((0, math.sqrt(l * l - dz * dz), dz))
        axis, sw = stow(piv, axl, target)
        g = Geo()
        tube(g, [piv + V((-0.58, 0, 0)), piv + V((0.58, 0, 0))], 0.09, "strut", n=12)
        mid = piv.lerp(axl, 0.55)
        tube(g, [piv, mid], 0.16, "strut", n=16)
        lathe(g, mid, (axl - piv).normalized(), [(0.0, 0.0), (0.19, 0.0), (0.19, 0.10), (0.0, 0.10)], "strut", n=16)
        tube(g, [mid, axl + V((0, 0, 0.18))], 0.115, "chrome", n=14)
        # The side braces from the strut out to the trunnion's ends (on the hinge line).
        for x in (-0.55, 0.55):
            tube(g, [piv.lerp(axl, 0.42), piv + V((x, 0, 0))], 0.05, "strut", n=8)
        scissors(g, mid + V((0, -0.16, 0)), axl + V((0, -0.17, 0.26)), V((0, -0.24, 0)))
        dn = (axl - piv).normalized()
        for h, r, d in ((0.30, 0.185, 0.07), (0.78, 0.180, 0.05), (1.10, 0.190, 0.09)):
            lathe(g, piv + dn * h, dn, [(0.0, 0.0), (r - 0.012, 0.0), (r, 0.012), (r, d - 0.012), (r - 0.012, d), (0.0, d)], "strut", n=20)
        # The drag brace, forward and up to the well's roof, with its lock links and actuator.
        for x in (-0.17, 0.17):
            tube(g, [piv + dn * 1.05 + V((x * 0.7, 0.12, 0)), piv + V((x * 2.6, 0.30, 0.0))], 0.036, "strut", n=8)
        tube(g, [piv + dn * 0.70 + V((0.0, -0.17, 0)), piv + V((0.0, -0.30, 0.05))], 0.050, "strut", n=10)
        # Brake and retraction lines down the leg, clipped to it.
        for x, r in ((-0.08, 0.014), (-0.045, 0.010), (0.05, 0.014), (0.085, 0.010)):
            tube(g, [piv + V((x, -0.17, 0)), piv.lerp(axl, 0.3) + V((x, -0.185, 0)), mid + V((x, -0.20, 0)), piv.lerp(axl, 0.68) + V((x * 1.8, -0.21, 0)), axl + V((x * 2.2, -0.16, 0.24))], r, "line", n=5)
        for f in (0.15, 0.33, 0.5):
            g.box(piv.lerp(axl, f) + V((0, -0.172, 0)), (0.12, 0.022, 0.014), "steel")
        g.finish(side + " main leg", pivot=piv, axis=axis, angle=sw)

        g = Geo()
        # The bogie beam and its two axles.
        tube(g, [axl + V((0, BOGIE[0] + 0.12, 0)), axl - V((0, BOGIE[0] + 0.12, 0))], 0.09, "strut", n=12)
        lathe(g, axl + V((-0.16, 0, 0)), V((1, 0, 0)), [(0.0, 0.0), (0.14, 0.0), (0.14, 0.32), (0.0, 0.32)], "strut", n=14)
        for dy in (BOGIE[0], -BOGIE[0]):
            tube(g, [axl + V((-BOGIE[1] - 0.04, dy, 0)), axl + V((BOGIE[1] + 0.04, dy, 0))], 0.06, "steel", n=10)
            lathe(g, axl + V((-0.20, dy, 0)), V((1, 0, 0)), [(0.0, 0.0), (0.105, 0.0), (0.115, 0.02), (0.115, 0.38), (0.105, 0.40), (0.0, 0.40)], "strut", n=16)
            # The brakes' torque bars and lines, along the beam.
            for x in (-0.16, 0.16):
                tube(g, [axl + V((x * 1.55, dy, -0.12)), axl + V((x * 1.2, dy * 0.25, -0.15))], 0.016, "strut", n=6)
                tube(g, [axl + V((x * 1.4, dy, 0.10)), axl + V((x * 0.8, dy * 0.5, 0.13)), axl + V((x * 0.6, 0.0, 0.17))], 0.010, "line", n=5)
        # The pitch damper from the beam's front up to the strut.
        tube(g, [axl + V((0, BOGIE[0] * 0.8, 0.06)), axl + V((0, 0.12, 0.42))], 0.035, "chrome", n=8)
        g.finish(side + " main bogie", pivot=axl, axis=axis, parent=side + " main leg")
        for k, dy in enumerate((BOGIE[0], -BOGIE[0])):
            g = Geo()
            for dx in (-BOGIE[1], BOGIE[1]):
                wheel(g, axl + V((dx, dy, 0)), MAIN_R, MAIN_W, 1.0 if dx > 0 else -1.0)
            g.finish(f"{side} main wheels {'fwd' if k == 0 else 'aft'}", pivot=axl + V((0, dy, 0)), axis=V((1, 0, 0)), parent=side + " main bogie")


def wells(crew, centre):
    hw, y0, y1, zt = NOSE_WELL
    nose = cutter_solid("nose well", [[P(-hw, ya, -2.0), P(hw, ya, -2.0), P(hw, ya, zt), P(-hw, ya, zt)] for ya in (y1, y0)])
    carve(crew, [nose], smooth=75)
    cuts = []
    xi, xo, y0, y1, zt = MAIN_WELL
    for s in (1, -1):
        cuts.append(cutter_solid(("right" if s > 0 else "left") + " main well", [[P(s * xi, ya, -2.0), P(s * xo, ya, -2.0), P(s * xo, ya, zt), P(s * xi, ya, zt)] for ya in (y1, y0)]))
    carve(centre, cuts, smooth=75)


def skin_door(name, s, x0, x1, lo, hi, hinge_x, open_angle, xs, ny=14, t=0.022):
    """A gear door cut from the lower skin (x0..x1 out from the centreline on
    side s, at the span stations xs; stations lo(x)..hi(x)), hinged
    along x = hinge_x. Modelled open: turned by open_angle about the hinge, its
    free edge going down."""
    sg = s if s != 0 else 1
    nx = len(xs) - 1
    ya0, ya1 = lo(hinge_x), hi(hinge_x)
    outer = [[P(sg * x, ya, zl(abs(x), ya) - 0.002) for x in xs for ya in (lerp(lo(x), hi(x), k / ny),)] for k in range(ny + 1)]
    inner = [[p + V((0, 0, t)) for p in row] for row in outer]
    g = Geo()
    vo = [[g.vert(p) for p in row] for row in outer]
    vi = [[g.vert(p) for p in row] for row in inner]
    for j in range(ny):
        for i in range(nx):
            c = outer[j][i]
            g.face([vo[j][i], vo[j][i + 1], vo[j + 1][i + 1], vo[j + 1][i]], "skin", c - V((0, 0, 1)))
            g.face([vi[j][i], vi[j][i + 1], vi[j + 1][i + 1], vi[j + 1][i]], "door_in", c + V((0, 0, 1)))
    rim = [(j, 0) for j in range(ny)] + [(ny, i) for i in range(nx)] + [(j, nx) for j in range(ny, 0, -1)] + [(0, i) for i in range(nx, 0, -1)]
    ctr = outer[ny // 2][nx // 2]
    for (ja, ia), (jb, ib) in zip(rim, rim[1:] + rim[:1]):
        mid = (outer[ja][ia] + outer[jb][ib]) / 2
        g.face([vo[ja][ia], vo[jb][ib], vi[jb][ib], vi[ja][ia]], "door_in", mid + (mid - ctr))
    h0 = P(sg * hinge_x, ya0, zl(abs(hinge_x), ya0))
    h1 = P(sg * hinge_x, ya1, zl(abs(hinge_x), ya1))
    axis = (h1 - h0).normalized()
    free_x = x0 if abs(x0 - hinge_x) > abs(x1 - hinge_x) else x1
    free = P(sg * free_x, (ya0 + ya1) / 2, zl(abs(free_x), (ya0 + ya1) / 2))
    rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
    if (rot @ free).z > free.z:
        axis = -axis
        rot = Matrix.Translation(h0) @ Matrix.Rotation(open_angle, 4, axis) @ Matrix.Translation(-h0)
    for v in g.bm.verts:
        v.co = rot @ v.co
    for f, toward in g.facing:
        g.facing[g.facing.index((f, toward))] = (f, rot @ toward)
    # Its goose-neck hinges, and stiffening ribs across its inside.
    rw = abs(x1 - x0)
    into = -1.0 if abs(x0 - hinge_x) > abs(x1 - hinge_x) else 1.0
    q3 = rot.to_3x3()
    nf = 6
    for k in range(nf):
        ya = lerp(lo(hinge_x) + 0.35, hi(hinge_x) - 0.35, k / (nf - 1))
        hp = P(sg * hinge_x, ya, zl(abs(hinge_x), ya))
        g.box(hp + V((0, 0, 0.05)), (0.025, 0.05, 0.05), "strut")
        a = P(sg * (hinge_x + into * 0.05), ya, zl(abs(hinge_x + into * 0.05), ya))
        b = P(sg * (hinge_x + into * (rw - 0.10)), ya, zl(abs(hinge_x + into * (rw - 0.10)), ya))
        c = rot @ ((a + b) / 2 + V((0, 0, t + 0.018)))
        d = (q3 @ (b - a)).normalized()
        g.box(c, ((b - a).length / 2, 0.012, 0.020), "door_in", (d, V((0, 1, 0)), d.cross(V((0, 1, 0)))))
    g.finish(name, smooth=30, pivot=h0, axis=axis, angle=-open_angle, recalc=False)


def tooth_xs(a, b, x0, pitch, per=2):
    """Span stations from a to b through every corner of the teeth that start at x0."""
    cuts = [a] + [x0 + k * pitch / 2 for k in range(1, 20) if a + 1e-4 < x0 + k * pitch / 2 < b - 1e-4] + [b]
    xs = []
    for u, v in zip(cuts, cuts[1:]):
        xs += [lerp(u, v, k / per) for k in range(per)]
    return xs + [b]


def doors():
    """The gear's doors, open; the fixed skin's teeth between them and the
    wells' ends, and what lines the wells ("gear bays")."""
    g2 = GAP / 2
    trim = Geo()
    hw, y0, y1, zt = NOSE_WELL
    # A long door either side of the nose leg, hinged along the well's sides.
    lo = lambda x: y0 + tooth(hw - abs(x), NOSE_TOOTH)
    hi = lambda x: y1 - tooth(hw - abs(x), NOSE_TOOTH)
    for s, name in ((-1, "nose door"), (1, "right nose door")):
        xs = tooth_xs(g2, hw - g2, hw - 2 * NOSE_TOOTH, NOSE_TOOTH, 4)
        skin_door(name, s, g2, hw - g2, lambda x: lo(x) + g2, lambda x: hi(x) - g2, hw, math.radians(93), xs)
        xs = tooth_xs(0.0, hw, hw - 2 * NOSE_TOOTH, NOSE_TOOTH, 3)
        skin_patch(trim, s, xs, lambda x: y0 - 0.001, lo, ny=2)
        skin_patch(trim, s, xs, hi, lambda x: y1 + 0.001, ny=2)
    # Frames and lines in the nose well.
    for k in range(6):
        ya = lerp(y0 + 0.25, y1 - 0.25, k / 5)
        z0 = zl(hw, ya) + 0.10
        tube(trim, [P(-hw + 0.02, ya, z0), P(-hw + 0.02, ya, zt - 0.03), P(hw - 0.02, ya, zt - 0.03), P(hw - 0.02, ya, z0)], 0.022, "well", n=4)
    for x, z, r in ((-0.50, -0.30, 0.014), (-0.50, -0.38, 0.010), (0.52, -0.25, 0.016), (0.50, -0.42, 0.010)):
        tube(trim, [P(x, y0 + 0.05, z), P(x, y1 - 0.05, z)], r, "line", n=5)
    for s in (1, -1):
        g2s = s
        xi, xo, a0, a1, zt = MAIN_WELL
        lo = lambda x: a0 + tooth(x - xi, MAIN_TOOTH)
        hi = lambda x: a1 - tooth(x - xi, MAIN_TOOTH)
        side = "right" if s > 0 else "left"
        # One long door each side, hinged outboard: it hangs outside the wheels.
        xs = tooth_xs(xi + g2, xo - g2, xi, MAIN_TOOTH, 2)
        skin_door(side + " main door", s, xi + g2, xo - g2, lambda x: lo(x) + g2, lambda x: hi(x) - g2, xo, math.radians(96), xs)
        xs = tooth_xs(xi, xo, xi, MAIN_TOOTH, 2)
        skin_patch(trim, s, xs, lambda x: a0 - 0.001, lo, ny=2)
        skin_patch(trim, s, xs, hi, lambda x: a1 + 0.001, ny=2)
        for k in range(7):
            ya = lerp(a0 + 0.3, a1 - 0.3, k / 6)
            tube(trim, [P(s * (xi + 0.03), ya, zl(xi, ya) + 0.08), P(s * (xi + 0.03), ya, zt - 0.04), P(s * (xo - 0.03), ya, zt - 0.04), P(s * (xo - 0.03), ya, zl(xo, ya) + 0.08)], 0.030, "well", n=4)
        for x, z, r in ((xi + 0.07, 0.10, 0.020), (xi + 0.07, 0.0, 0.014), (xo - 0.07, 0.15, 0.020), (xo - 0.07, 0.05, 0.012), (xi + 0.45, zt - 0.09, 0.016), (xi + 0.95, zt - 0.09, 0.022)):
            tube(trim, [P(s * x, a0 + 0.05, z), P(s * x, a1 - 0.05, z)], r, "line", n=5)
        # A reservoir and valve blocks up in the roof.
        lathe(trim, P(s * (xi + 0.70), a0 + 0.55, zt - 0.22), V((0, -1, 0)), [(0.0, 0.0), (0.10, 0.03), (0.13, 0.10), (0.13, 0.55), (0.10, 0.62), (0.0, 0.65)], "steel", n=14)
        trim.box(P(s * (xi + 0.30), a1 - 0.45, zt - 0.10), (0.12, 0.16, 0.07), "strut")
    trim.finish("gear bays", smooth=35, recalc=False)


# ---------------------------------------------------------------- the weapon bays
# Two bays side by side in the centre body, behind the crew compartment and
# between the inlets, each with a rotary launcher assembly (RLA) of eight
# weapons and two doors hinged along the bay's sides that swing down, their
# fore and aft edges sawtoothed like every door on the aircraft (each tooth
# parallel to one of the planform's edges). Loaded with sixteen B83-1
# strategic thermonuclear gravity bombs, eight to a launcher, the B-2A's
# flagship nuclear payload (USAF fact sheet; National Museum of the USAF:
# 3.67 m (12 ft) long, 0.457 m (18 in) body diameter, ~1,100 kg (2,400 lb),
# variable yield up to 1.2 Mt). The bays' size and place, the launcher's
# radius and the doors' teeth are estimates from photographs: the bays'
# drawings are not public. The bays are cut here as deep as the centre body
# allows, the launcher carried low so its weapons clear the closed doors.
BAY_X = 1.09            # each bay's middle (span station)
BAY_HW = 0.92           # its half width
BAY_A = (7.65, 13.0)    # stations of the cavity's straight ends (the doors' teeth inside them)
BAY_TOOTH = 0.46        # the teeth's pitch across: four half teeth to a door
BAY_ZC = -0.11          # the launchers' axis
BAY_R = 0.92            # the roof: an arch about the axis
BAY_OPEN = math.radians(95)
RLA_R = 0.62            # the weapons' axes out from the launcher's
RLA_A = 10.2            # station of the weapons' middles
BOMB_LEN, BOMB_R = 3.67, 0.2285


def bay_tooth(ax):
    """How far a door's fore edge stands behind the cavity's front (its aft edge ahead of the back)."""
    t = ax - (BAY_X - BAY_HW)
    return TAN * abs((t / BAY_TOOTH) % 1.0 - 0.5) * BAY_TOOTH


def bay_front(ax):
    return BAY_A[0] + bay_tooth(ax)


def bay_back(ax):
    return BAY_A[1] - bay_tooth(ax)


def skin_patch(g, s, xs, lo, hi, ny=12, t=0.016, dz=-0.002):
    """A panel in the lower skin over span stations xs (right side, mirrored
    to side s) between stations lo(ax) and hi(ax): its outside on the skin, its
    inside t above, edged all round."""
    rows = lambda x: [lerp(lo(x), hi(x), j / ny) for j in range(ny + 1)]
    outer = [[P(s * x, ya, zl(x, ya) + dz) for ya in rows(x)] for x in xs]
    inner = [[p + V((0, 0, t)) for p in col] for col in outer]
    vo = [[g.vert(p) for p in col] for col in outer]
    vi = [[g.vert(p) for p in col] for col in inner]
    n = len(xs) - 1
    for i in range(n):
        for j in range(ny):
            c = (outer[i][j] + outer[i + 1][j + 1]) / 2
            g.face([vo[i][j], vo[i + 1][j], vo[i + 1][j + 1], vo[i][j + 1]], "skin", c - V((0, 0, 1)))
            g.face([vi[i][j], vi[i + 1][j], vi[i + 1][j + 1], vi[i][j + 1]], "door_in", c + V((0, 0, 1)))
    rim = [(0, j) for j in range(ny)] + [(i, ny) for i in range(n)] + [(n, j) for j in range(ny, 0, -1)] + [(i, 0) for i in range(n, 0, -1)]
    ctr = sum((outer[i][ny // 2] for i in range(n + 1)), V((0, 0, 0))) / (n + 1)
    for (ia, ja), (ib, jb) in zip(rim, rim[1:] + rim[:1]):
        mid = (outer[ia][ja] + outer[ib][jb]) / 2
        g.face([vo[ia][ja], vo[ib][jb], vi[ib][jb], vi[ia][ja]], "door_in", mid + (mid - ctr))


def bay_columns(a, b, per=3):
    """Span stations from a to b through every corner of the teeth, `per` to each half tooth."""
    x0 = BAY_X - BAY_HW
    cuts = [a] + [x0 + k * BAY_TOOTH / 2 for k in range(1, 9) if a < x0 + k * BAY_TOOTH / 2 < b] + [b]
    xs = []
    for u, v in zip(cuts, cuts[1:]):
        xs += [lerp(u, v, k / per) for k in range(per)]
    return xs + [b]


def bomb(g, c, fwd, radial):
    """A B83-1 thermonuclear gravity bomb round its middle c, nose along fwd;
    `radial` points away from the launcher (the lugs are on the other side)."""
    tail = c - fwd * (BOMB_LEN / 2)
    r = BOMB_R
    # Aft parachute housing and boat-tail fairing (0.0 .. 0.85 m)
    lathe(g, tail, fwd, [(0.0, 0.0), (0.14, 0.0), (0.165, 0.06), (0.195, 0.35), (r, 0.82), (r, 0.88)], "bomb_tail", n=16, caps=(False, False))
    # Brushed aluminum cylindrical warhead body and sleek ogive nose (0.88 .. 3.48 m)
    lathe(g, tail, fwd, [(r, 0.88), (r, 2.52), (0.222, 2.75), (0.200, 3.00), (0.162, 3.22), (0.112, 3.40), (0.068, 3.52)], "bomb", n=16, caps=(False, False))
    # Hardened steel impact nose tip / radar fuze probe (3.52 .. 3.67 m)
    lathe(g, tail, fwd, [(0.068, 3.52), (0.042, 3.61), (0.020, 3.67), (0.0, 3.67)], "bomb_nose", n=14, caps=(False, False))
    # Distinctive yellow and black nuclear casing bands
    lathe(g, tail, fwd, [(r + 0.0014, 2.24), (r + 0.0014, 2.33)], "band", n=16, caps=(False, False))
    lathe(g, tail, fwd, [(r + 0.0014, 2.15), (r + 0.0014, 2.21)], "bomb_nose", n=16, caps=(False, False))
    lathe(g, tail, fwd, [(r + 0.0014, 1.38), (r + 0.0014, 1.43)], "bomb_nose", n=16, caps=(False, False))
    # Four swept clipped-delta stabilizing tail fins in an X to the launcher.
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        e0 = radial.cross(fwd).normalized()
        d = (radial * math.cos(a) + e0 * math.sin(a)).normalized()
        e = fwd.cross(d).normalized()
        g.box(tail + fwd * 0.24 + d * 0.245, (0.006, 0.22, 0.095), "bomb_tail", (e, fwd, d))
    # The suspension lugs, 30 in apart, toward the launcher.
    side = radial.cross(fwd).normalized()
    for k in (-0.381, 0.381):
        g.box(c + fwd * k - radial * (r + 0.010), (0.022, 0.030, 0.012), "steel", (side, fwd, radial))


def bays(centre):
    x0, x1 = BAY_X - BAY_HW, BAY_X + BAY_HW
    xm = BAY_X
    g2 = GAP / 2
    cuts = []
    fwd = V((0, 1, 0))
    for s, side in ((1, "right"), (-1, "left")):
        # The cavity: straight walls up to the launcher's axis, an arch over it.
        arch = [(BAY_X + BAY_R * math.cos(a), BAY_ZC + BAY_R * math.sin(a)) for a in (math.pi * (1 - k / 16) for k in range(17))]
        sec = [(x0, -2.0)] + arch + [(x1, -2.0)]
        cuts.append(cutter_solid(side + " weapon bay cutter", [[P(s * x, ya, z) for x, z in sec] for ya in (BAY_A[1], BAY_A[0])]))

        # The fixed parts: the skin's teeth between the doors and the cavity's
        # ends, the frames round the arch, the launcher's mounts.
        g = Geo()
        half = BAY_TOOTH / 2
        zeros = [x0 + half + k * BAY_TOOTH for k in range(-1, 5)]
        for u, v in zip(zeros, zeros[1:]):
            a, b = max(u, x0), min(v, x1)
            if b - a < 1e-3:
                continue
            xs = [lerp(a, b, k / 6) for k in range(7)]
            skin_patch(g, s, xs, lambda ax: BAY_A[0], bay_front, ny=3)
            skin_patch(g, s, xs, bay_back, lambda ax: BAY_A[1], ny=3)
        ya = BAY_A[0] + 0.40
        while ya < BAY_A[1] - 0.3:
            ri = BAY_R - 0.03
            pts = [P(s * (x0 + 0.03), ya, zl(x0, ya) + 0.06)] + [P(s * (BAY_X + ri * math.cos(a)), ya, BAY_ZC + ri * math.sin(a)) for a in (math.pi * (1 - k / 12) for k in range(13))] + [P(s * (x1 - 0.03), ya, zl(x1, ya) + 0.06)]
            tube(g, pts, 0.028, "well", n=4)
            ya += 0.75
        for ya in (BAY_A[0] + 0.10, BAY_A[1] - 0.10):
            g.box(P(s * BAY_X, ya, BAY_ZC + BAY_R / 2), (0.08, 0.07, BAY_R / 2 - 0.01), "strut")
            lathe(g, P(s * BAY_X, ya, BAY_ZC), fwd, [(0.0, -0.08), (0.13, -0.08), (0.13, 0.08), (0.0, 0.08)], "steel", n=12)
        g.finish(side + " weapon bay", smooth=40)

        # The doors, modelled shut: each turns BAY_OPEN about its hinge to open.
        for name, a, b, hinge in (("inner", x0 + g2, xm - g2, x0), ("outer", xm + g2, x1 - g2, x1)):
            g = Geo()
            skin_patch(g, s, bay_columns(a, b), lambda ax: bay_front(ax) + g2, lambda ax: bay_back(ax) - g2, ny=16)
            h0 = P(s * hinge, BAY_A[0] + 0.3, zl(hinge, BAY_A[0] + 0.3))
            h1 = P(s * hinge, BAY_A[1] - 0.3, zl(hinge, BAY_A[1] - 0.3))
            axis = (h1 - h0).normalized()
            free_x = b if hinge == x0 else a
            free = P(s * free_x, sum(BAY_A) / 2, zl(free_x, sum(BAY_A) / 2))
            if (Matrix.Translation(h0) @ Matrix.Rotation(BAY_OPEN, 4, axis) @ Matrix.Translation(-h0) @ free).z > free.z:
                axis = -axis
            # Its hinges along the hinge line, inside.
            for k in (0.15, 0.5, 0.85):
                hp = h0.lerp(h1, k)
                g.box(hp + V((0, 0, 0.035)) + V((s * (0.03 if hinge == x0 else -0.03), 0, 0)), (0.025, 0.05, 0.03), "well")
            g.finish(f"{side} bay door {name}", smooth=30, pivot=h0, axis=axis, angle=BAY_OPEN, recalc=False)

        # The rotary launcher: a beam along the axis, a frame at each pair of
        # lugs and at its ends, and its eight weapons, the first at the bottom.
        g = Geo()
        piv = P(s * BAY_X, RLA_A, BAY_ZC)
        tube(g, [P(s * BAY_X, BAY_A[0] + 0.16, BAY_ZC), P(s * BAY_X, BAY_A[1] - 0.16, BAY_ZC)], 0.085, "steel", n=12)
        for da in (-1.55, -0.381, 0.381, 1.55):
            lathe(g, piv + fwd * (da - 0.02), fwd, [(0.0, 0.0), (0.40, 0.0), (0.40, 0.04), (0.0, 0.04)], "strut", n=8)
        g.finish(side + " launcher", smooth=30, pivot=piv, axis=fwd)
        for k in range(8):
            th = -math.pi / 2 + k * math.pi / 4
            radial = V((s * math.cos(th), 0, math.sin(th)))
            c = piv + radial * RLA_R
            g = Geo()
            bomb(g, c, fwd, radial)
            g.finish(f"{side} bomb {k + 1}", smooth=40, pivot=c, axis=fwd, parent=side + " launcher")
    carve(centre, cuts, smooth=75)


def check_bays():
    """How far the weapons and launchers keep from the closed doors and the arch."""
    obs = {o.name: o for o in COLL.all_objects}
    worst_door, worst_roof = 9.0, 9.0
    for n, o in obs.items():
        if not (" bomb " in n or n.endswith("launcher")):
            continue
        for v in o.data.vertices:
            p = o.matrix_world @ v.co
            ax, ya = abs(p.x), NOSE - p.y
            worst_door = min(worst_door, p.z - (zl(ax, ya) + 0.014))
            worst_roof = min(worst_roof, BAY_R - math.hypot(ax - BAY_X, max(p.z - BAY_ZC, 0.0)) if abs(ax - BAY_X) < BAY_HW else 9.0)
    print(f"bay check: the weapons clear the shut doors by {worst_door * 100:.1f} cm, the arch by {worst_roof * 100:.1f} cm")


def check_gear():
    """Sweep the gear from up to down (as Rust `anim` moves it) and report any
    gear vertex inside the skin but outside the wells, or stowed, not tucked in."""
    obs = {o.name: o for o in COLL.all_objects}

    def local(n, g):
        o = obs[n]
        if n.endswith(" leg"):
            a = o.get("angle", 0.0) * (1 - smoothstep(0.15, 0.85, g))
        elif n.endswith(" bogie"):
            leg = obs[o["parent"]]
            a = -leg.get("angle", 0.0) * (1 - smoothstep(0.15, 0.85, g))
        else:
            return Matrix.Identity(4)
        p = V(o["pivot"])
        return Matrix.Translation(p) @ Matrix.Rotation(a, 4, V(o["axis"])) @ Matrix.Translation(-p)

    def world(n, g):
        par = obs[n].get("parent")
        return (world(par, g) if par else Matrix.Identity(4)) @ local(n, g)

    def depth(p):
        ax, ya = abs(p.x), NOSE - p.y
        if ax >= SPAN - 0.1 or not le_a(ax) < ya < skin_end(ax):
            return -1.0
        return min(p.z - zl(ax, ya), zu(ax, ya) - p.z)

    def in_well(p):
        ax, ya = abs(p.x), NOSE - p.y
        hw, y0, y1, zt = NOSE_WELL
        if ax < hw and y0 < ya < y1 and p.z < zt:
            return True
        xi, xo, y0, y1, zt = MAIN_WELL
        return xi < ax < xo and y0 < ya < y1 and p.z < zt

    gear_obs = [n for n in obs if "door" not in n and any(k in n for k in (" leg", "wheel", "fork", "bogie"))]
    bad = 0
    for k in range(21):
        g = k / 20
        for n in gear_obs:
            m = world(n, g) @ obs[n].matrix_world
            worst, at = 0.0, None
            for v in obs[n].data.vertices:
                p = m @ v.co
                d = depth(p)
                e = 0.0
                if d > 0.0 and not in_well(p):
                    e = 1.0
                if g == 0.0 and d < 0.018:
                    e = max(e, 0.018 - d)
                if e > worst:
                    worst, at = e, v.co
            if worst > 0.005:
                bad += 1
                what = "out of its well" if worst >= 1.0 else f"{worst * 100:.0f} cm outside the skin"
                print(f"  gear check: {n} at gear {g:.2f}: {what} (vertex at {tuple(round(c, 2) for c in at)} as modelled)")
    print("gear check:", "clear of the skin all the way up and down" if not bad else f"{bad} clashes")


# ---------------------------------------------------------------- export
EXPECTED = ["crew compartment", "centre body", "left wing", "right wing", "windows", "window frames", "beaver tail", "nose leg", "nose leg plate", "nose fork", "nose wheels", "nose door", "right nose door", "gear bays"] + [
    f"{s} {n}" for s in ("left", "right") for n in ("inner elevon", "middle elevon", "outer elevon", "drag rudder upper", "drag rudder lower", "inlet", "nozzle", "aux door 1", "aux door 2",
                                                  "main leg", "main bogie", "main wheels fwd", "main wheels aft", "main door",
                                                  "weapon bay", "bay door inner", "bay door outer", "launcher")] + [
    f"{s} bomb {k}" for s in ("left", "right") for k in range(1, 9)]


def game_mat(m):
    if m is None:
        return "skin"
    name = m.get("game") or (m.name[3:].split(".")[0] if m.name.startswith("b2_") else None)
    return name if name in MATS else "skin"


def export(path):
    out = bytearray(b"FFAC")
    obs = [o for o in COLL.all_objects if o.type == "MESH"]
    names = {o.name for o in obs}
    missing = [n for n in EXPECTED if n not in names]
    if missing:
        raise SystemExit(f"b2 export: the game needs these pieces, missing from the '{COLL.name}' collection: {', '.join(missing)}")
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
            gid, pat, col, extra = MATS[mat]
            for k in range(3):
                vi = tri.vertices[k]
                n = (nm @ V(tri.split_normals[k])).normalized()
                key = (vi, round(n.x, 3), round(n.y, 3), round(n.z, 3), mat)
                if key not in idx:
                    p = mw @ me.vertices[vi].co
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
    sc.render.resolution_x, sc.render.resolution_y = 1600, 900
    sc.render.film_transparent = False
    cam, cam_data = camera()
    target = V((0, 0, 0.0))
    views = (("three_quarter", V((-34, 36, 18)), 40, target), ("side", V((-60, 0.01, 0.0)), 50, V((0, 0, 0))), ("top", V((0.01, 0.0, 95)), 40, target),
             ("front", V((0.01, 60, 1.0)), 50, target), ("rear", V((22, -40, 12)), 40, target), ("under", V((20, 26, -16)), 40, V((0, 0, -0.5))),
             ("nose", V((-5.5, 12.5, 3.2)), 50, V((0, 5.6, 0.8))), ("inlet", V((7.5, 2.0, 3.5)), 40, V((4.1, -1.0, 0.6))), ("deck", V((7.0, -13.5, 4.0)), 40, V((4.1, -6.5, 0.0))),
             ("gear", V((-12, 9, -2.2)), 40, V((-3, 0, -2.0))))
    for name, eye, lens, look in views:
        cam.location = eye
        cam.rotation_euler = (look - eye).to_track_quat("-Z", "Y").to_euler()
        cam_data.lens = lens
        sc.render.filepath = os.path.join(outdir, name + ".png")
        bpy.ops.render.render(write_still=True)


# The paint (when it comes) is projected straight down, straight up and from
# each side: the rectangles (m) those four pictures cover. plane.wgsl and a
# paint script would use the same numbers (aircraft::Paint).
GUIDE_SPAN = 54.0   # across the top and bottom views; up the side views
GUIDE_LEN = 54.0    # fore and aft in all four (square: the wing is wider than it is long)
GUIDE_Y = NOSE - CA / 2   # station at the middle of the pictures
GUIDE_Z = 0.0       # height at the middle of the side views
GUIDE_PX = 2048


def render_guides(outdir):
    os.makedirs(outdir, exist_ok=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_WORKBENCH"
    sc.render.film_transparent = False
    sc.view_settings.view_transform = "Standard"
    world = sc.world or bpy.data.worlds.new("guide")
    sc.world = world
    sh = sc.display.shading
    hidden = [o for o in COLL.all_objects if any(k in o.name for k in (" leg", "wheel", "fork", "bogie", "door", "gear bays"))]
    for o in hidden:
        o.hide_render = True
    cam, cam_data = camera()
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = max(GUIDE_LEN, GUIDE_SPAN)
    short = round(GUIDE_PX * GUIDE_SPAN / GUIDE_LEN)
    views = (("top", V((0, GUIDE_Y, 40)), V((0, 0, -1)), V((0, 1, 0)), (short, GUIDE_PX)),
             ("bottom", V((0, GUIDE_Y, -40)), V((0, 0, 1)), V((0, 1, 0)), (short, GUIDE_PX)),
             ("side", V((-60, GUIDE_Y, GUIDE_Z)), V((1, 0, 0)), V((0, 0, 1)), (GUIDE_PX, short)),
             ("right", V((60, GUIDE_Y, GUIDE_Z)), V((-1, 0, 0)), V((0, 0, 1)), (GUIDE_PX, short)))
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
    for o in hidden:
        o.hide_render = False


def main():
    global COLL, CUTS
    if EXPORT_ONLY:
        COLL = bpy.data.collections.get("B-2A")
        if COLL is None:
            raise SystemExit("b2 export: no 'B-2A' collection in this file (open assets/blender/b2.blend)")
        export(os.path.join(ASSETS, "b2.bin.gz"))
        check_gear()
    else:
        for ob in list(bpy.data.objects):
            bpy.data.objects.remove(ob, do_unlink=True)
        for c in list(bpy.data.collections):
            bpy.data.collections.remove(c)
        COLL = bpy.data.collections.new("B-2A")
        bpy.context.scene.collection.children.link(COLL)
        CUTS = bpy.data.collections.new("B-2A cutters")
        bpy.context.scene.collection.children.link(CUTS)
        make_materials()
        obs = skin()
        windows(obs["crew compartment"])
        wells(obs["crew compartment"], obs["centre body"])
        control_surfaces()
        inlets()
        aux_door_pieces()
        nozzles()
        gear()
        doors()
        bays(obs["centre body"])
        os.makedirs(os.path.join(ASSETS, "blender"), exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0
        export(os.path.join(ASSETS, "b2.bin.gz"))
        check_gear()
        check_bays()
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ASSETS, "blender", "b2.blend"))
    if RENDER:
        render_previews(RENDER)
    if GUIDES:
        render_guides(GUIDES)


main()
