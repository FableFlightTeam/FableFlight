"""Bake the B-2A's skin paint into assets/b2_paint.jpg (plain Python, Pillow and NumPy):

    python assets/blender/b2_paint.py

Four pictures of the aircraft, laid side by side: from straight above, from
straight below, from the left and from the right (plane.wgsl `hornet_paint`
projects them back onto the skin; GUIDE_* in b2.py: 54 m square, centred
10.515 m aft of the nose). Painted by rule, in metres on the planform: every
seam, panel, fastener row, patch and stain below is placed from the planform's
straight edges (b2.py TAN, SPAN, KINK, SURFACES) and the model's own doors,
wells, inlets and windows, so they line up with the geometry.

What the real skin shows (USAF photographs published at
https://www.twz.com/38479/the-b-2-bomber-looks-positively-alien-in-these-images
(from a KC-135's boom window; the nose from beside and below; head-on in the
coating bay) and
https://www.twz.com/42909/check-out-this-super-grimy-b-2-spirit-stealth-bomber-awaiting-a-deep-overhaul
(the whole upper side); https://aerospaceweb.org/aircraft/bomber/b2/pics03.shtml):
- one dark grey all over, but not one tone: panels and coating repairs differ
  a little in shade and sheen, and the panels' joints are sealed with a lighter
  grey tape or caulk that outlines the doors and the leading-edge strip;
- the joints run parallel to the planform's edges (33 deg either way) or
  straight fore and aft; doors and access panels have sawtooth fore and aft
  edges, every tooth parallel to one of the planform's edges;
- fasteners are filled flush, showing only as faint dots in rows along the
  joints;
- grime streaking aft, fluid stains behind the gear wells and bays, a tan
  stain on the trailing edge behind the exhausts;
- thin pale stencils on the top: the walkways' outlines, NO STEP, the dashed
  CUT HERE boxes over the ejection hatches, two zigzag bands of tape across the
  crew hump, red rescue triangles; the navigation system's round window on the
  left in a star of tape; dark plates with round ports ahead of the windscreen
  and under the nose. (No unit's badges or serials are drawn.)
The layout of the individual access panels, the weapon bays' doors (two bays
side by side behind the nose gear), the radar's antenna panels under the
leading edge and every tone and width here are estimates from photographs;
the B-2's panel drawings are not public.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

SIZE = 2560                      # pixels a side (2.1 cm each)
WIDTH = 54.0                     # metres a side
CENTRE_AFT = 10.515              # station (aft of the nose) of the pictures' middle
PX = WIDTH / SIZE

# The planform (b2.py).
TAN = np.tan(np.radians(33.0))
COS = np.cos(np.radians(33.0))
SPAN = 86 * 0.3048
KINK = (22.11, 13.62, 5.98, 4.45)
P1A = TAN * (2 * SPAN - KINK[0])
N1A = P1A - TAN * (KINK[0] - KINK[1])
P2A = N1A + TAN * (KINK[1] - KINK[2])
N2A = P2A - TAN * (KINK[2] - KINK[3])
CA = N2A + TAN * KINK[3]
SURFACES = [(6.25, 9.85, 1.85), (9.95, 13.45, 1.75), (13.80, 18.15, 1.55), (18.25, 21.95, 1.55)]
GLAS_HINGE = 18.40
GLAS_X = (CA - GLAS_HINGE) / TAN
XN, WN = 4.10, 1.60              # the nacelles' middle and half width
LIP_A, EXIT_A, TROUGH_W, TROUGH_L = 7.05, 15.35, 1.22, 2.70
CREW_X, CREW_A, WING_X = 2.0, 7.5, 7.0
NOSE_WELL = (0.62, 4.02, 7.42)
MAIN_WELL = (5.36, 6.84, 6.62, 11.45)
NOSE_TOOTH, MAIN_TOOTH = 0.62, 0.74

BASE = 77.0                      # sRGB grey of the skin (about FS 36118)


def le_a(ax):
    return TAN * ax


def te_a(ax):
    y1, y2, y3, y4 = KINK
    return np.select([ax <= y4, ax <= y3, ax <= y2, ax <= y1],
                     [CA - TAN * ax, N2A + TAN * (ax - y4), P2A - TAN * (ax - y3), N1A + TAN * (ax - y2)],
                     P1A - TAN * (ax - y1))


def lip_a(ax):
    d = np.abs(ax - XN)
    return LIP_A + TAN * np.where(d < WN, np.clip(np.minimum(d, WN - d), 0, None), 0.0)


def exit_a(ax):
    return np.full_like(np.asarray(ax, dtype=float), EXIT_A)


def hinge_a(ax):
    """Where the fixed skin ends: a control surface's hinge, or the trailing edge."""
    out = np.where(ax < GLAS_X, GLAS_HINGE, te_a(ax))
    for x0, x1, w in SURFACES:
        out = np.where((ax >= x0) & (ax <= x1), te_a(ax) - w, out)
    return out


def tri(t, pitch):
    """A triangle wave of slope 1 between 0 and pitch / 2."""
    return np.abs((t / pitch) % 1.0 - 0.5) * pitch


class View:
    """One picture: its tone, and the body position of each pixel."""

    def __init__(self, k):
        self.k = k
        self.rng = np.random.default_rng(509 + 17 * k)
        c = (np.arange(SIZE) + 0.5) * PX - WIDTH / 2
        # Columns: x from the left on the top view, mirrored on the bottom one
        # (`hornet_paint`); height on the side views. Rows: station aft of the nose.
        self.col = -c if k == 1 else c
        self.row = CENTRE_AFT + c
        self.t = np.full((SIZE, SIZE), BASE)
        self.warm = np.zeros((SIZE, SIZE))        # toward tan (+) or blue (-)

    def win(self, x0, x1, a0, a1, m=0.25):
        """The pixels over x in [x0, x1], stations [a0, a1], with a margin: slices, X, A."""
        cs = np.nonzero((self.col >= x0 - m) & (self.col <= x1 + m))[0]
        rs = np.nonzero((self.row >= a0 - m) & (self.row <= a1 + m))[0]
        if len(cs) == 0 or len(rs) == 0:
            return None
        sl = (slice(rs[0], rs[-1] + 1), slice(cs[0], cs[-1] + 1))
        return sl, self.col[sl[1]][None, :], self.row[sl[0]][:, None]


def soft(d, w):
    """1 on a line, falling off over w (m)."""
    return np.exp(-(d / w) ** 2)


def band(d, w):
    """1 inside a band of half width w, edges a pixel soft."""
    return np.clip((w - np.abs(d)) / PX + 0.5, 0.0, 1.0)


def dots(q, s, off, pitch, r=0.011):
    """Fastener heads in a row `off` from a joint: q across it, s along it."""
    ds = (s % pitch) - pitch / 2
    return np.exp(-(((np.abs(q) - off) ** 2) + ds * ds) / (r * r))


SEAM_W = 0.010                    # a joint's dark line: half width (m)


class Panel:
    """A panel in plan: between span stations ax0 and ax1 (each side, or
    across the centreline with `centre`), its fore and aft edges at stations
    a0 and a1, either straight across, swept with the leading edge (+1) or
    the other way (-1), or sawtooth (`teeth`: the pitch)."""

    def __init__(self, ax0, ax1, a0, a1, sweep0=0, sweep1=0, teeth=0.0, tone=0.0, tape=0.0, rivets=0.12, centre=False, seam=11.0, phase=0.0):
        self.ax0, self.ax1, self.a0, self.a1 = ax0, ax1, a0, a1
        self.sw = (sweep0, sweep1)
        self.phase = phase
        self.teeth, self.tone, self.tape, self.rivets, self.centre, self.seam = teeth, tone, tape, rivets, centre, seam

    def edge(self, ax, k):
        base = (self.a0, self.a1)[k]
        sw = self.sw[k]
        if self.teeth > 0:
            return base + TAN * tri(ax - self.ax0 + self.phase, self.teeth) * (1 if k == 0 else -1), COS
        ref = self.ax0 if sw >= 0 else self.ax1
        return base + sw * TAN * (ax - ref), (COS if sw else 1.0)

    def span_a(self):
        lo = min(self.a0, self.a1) - TAN * (self.ax1 - self.ax0) - 0.5
        hi = max(self.a0, self.a1) + TAN * (self.ax1 - self.ax0) + 0.5
        return lo, hi

    def paint(self, v):
        lo, hi = self.span_a()
        sides = [(self.ax0, self.ax1)] if self.centre else [(self.ax0, self.ax1), (-self.ax1, -self.ax0)]
        for x0, x1 in sides:
            w = v.win(x0, x1, lo, hi)
            if w is None:
                continue
            sl, X, A = w
            ax = X if self.centre else np.abs(X)
            f, cf = self.edge(ax, 0)
            b, cb = self.edge(ax, 1)
            # Distances inside: from the fore and aft edges and the sides.
            qf, qb = (A - f) * cf, (b - A) * cb
            qs0, qs1 = ax - self.ax0, self.ax1 - ax
            inner = np.minimum(np.minimum(qf, qb), np.minimum(qs0, qs1))
            inside = np.clip(inner / PX + 0.5, 0.0, 1.0)
            t = v.t[sl]
            t += self.tone * inside
            # The joint all round: a dark line, in a band of lighter sealant tape if it has one.
            ring = inner > -0.06
            if self.tape:
                t += 1.5 * self.tape * band(inner, 0.022) * ring
            t -= self.seam * soft(np.abs(inner), SEAM_W) * ring
            if self.rivets:
                # Faint filled fasteners just inside the joint, along each edge.
                ends = (qs0 > 0.03) & (qs1 > 0.03)
                sides_ = (qf > 0.03) & (qb > 0.03)
                for q, s, lim in ((qf, ax / COS, ends), (qb, ax / COS, ends), (qs0, A, sides_), (qs1, A, sides_)):
                    t += 10.0 * dots(q, s, 0.045, self.rivets) * lim * (q > 0)


def seams(v):
    """The joints that run across the whole wing."""
    t = v.t
    X, A = v.col[None, :], v.row[:, None]
    ax = np.abs(X)
    d = A - le_a(ax)                                  # behind the leading edge (fore and aft)
    hinge = hinge_a(ax)
    te = te_a(ax)
    inside = (d > 0) & (A < te)
    top = v.k == 0
    # The leading edge's strip, its joint sealed with tape.
    le_w = np.where(ax < 7.0, 0.50, 0.62)
    t += 7.5 * np.clip((le_w - d) / 0.05, 0, 1) * inside
    q = (d - le_w) * COS
    t += 12.0 * band(q - 0.012, 0.016) * inside
    t -= 10.8 * soft(q, SEAM_W) * inside
    t += 9.0 * dots(q, ax / COS, 0.05, 0.10) * (q > 0) * inside
    # Spanwise joints (parallel to the leading edge) on the outer wings: the spars.
    for c in (1.65, 3.95, 6.35, 8.9):
        qq = (d - c) * COS
        m = (ax > WING_X) & (A < hinge - 0.3) & inside
        t -= 9.0 * soft(qq, SEAM_W) * m
        t += 7.5 * dots(qq, ax / COS, 0.05, 0.14) * m
    # Joints straight fore and aft: the wing's joint to the centre body (the
    # heaviest, fastener rows either side), ribs out along the wing.
    for c, depth, rows in ((WING_X, 8.0, 2), (9.2, 5.0, 1), (KINK[1], 5.0, 1), (17.8, 4.5, 1), (KINK[0], 4.5, 1), (24.6, 4.0, 1)):
        qq = ax - c
        m = (d > le_w) & (A < hinge) & inside
        t -= 1.8 * depth * soft(qq, SEAM_W) * m
        for k in range(rows):
            t += 9.0 * dots(qq, A, 0.045 + 0.05 * k, 0.11) * m
    # The fixed skin's end ahead of each control surface: the hinge's seal.
    qh = (hinge - A) * np.where(ax < GLAS_X, 1.0, COS)
    m = (ax < KINK[0] + 3.0) & (d > 0)
    t += 9.0 * band(qh - 0.03, 0.02) * m
    t -= 12.6 * soft(qh, SEAM_W * 1.4) * m
    # Each control surface: a joint a hand ahead of its trailing edge, and
    # its ribs' fastener rows.
    qt = (te - A) * COS
    for x0, x1, w in SURFACES:
        m = (ax > x0) & (ax < x1) & (A > hinge) & (A < te)
        t -= 7.2 * soft(qt - 0.32, SEAM_W) * m
        for r in np.arange(x0 + 0.45, x1 - 0.2, 0.6):
            t += 7.5 * dots(ax - r, A, 0.0, 0.09) * m
    # The trailing edge's strip elsewhere.
    m = (A < te) & (A > te - 0.6) & (np.abs(hinge - te) < 1e-3) & (ax > 0.2)
    t -= 7.2 * soft(qt - 0.35, SEAM_W) * m
    if top:
        # The crew compartment's skin meets the centre body.
        qq = A - CREW_A
        m = ax < CREW_X
        t -= 10.8 * soft(qq, SEAM_W) * m
        t += 9.0 * dots(qq, ax, 0.05, 0.10) * m
        t -= 9.0 * soft(ax - CREW_X, SEAM_W) * (A < CREW_A) * (d > 0.5)
        # The centre body's joints, fore and aft between the hump and the nacelles.
        for c in (1.2, 2.15):
            m = (A > CREW_A) & (A < GLAS_HINGE - 0.2)
            t -= 8.1 * soft(ax - c, SEAM_W) * m
        # The nacelles: a joint round the hump's base each side, the lip's
        # treatment (lighter) behind the inlet.
        r = np.abs(ax - XN) / WN
        lip, ex = lip_a(ax), exit_a(ax)
        on = (r < 1.0) & (A > lip) & (A < ex)
        t -= 9.0 * soft((r - 0.97) * WN, SEAM_W) * on
        t += 9.0 * np.clip((lip + 0.35 - A) / 0.03, 0, 1) * on
        qq = (A - lip - 0.35) * COS
        t += 10.5 * band(qq - 0.012, 0.014) * on
        t -= 9.0 * soft(qq, SEAM_W) * on


def access_panels(v):
    """Doors and access panels."""
    k = v.k
    ps = []
    if k == 0:
        # Each nacelle's engine bay doors: two long ones, split on the
        # nacelle's middle, with sawtooth fore and aft edges and taped joints.
        for x0, x1 in ((XN - WN * 0.9, XN - 0.02), (XN + 0.02, XN + WN * 0.9)):
            ps.append(Panel(x0, x1, 10.2, 14.6, teeth=0.42, tone=-1.5, tape=9.0, rivets=0.10))
        # Behind the crew compartment on the centreline: the refuelling
        # receptacle's door, then a row of equipment bay panels.
        ps.append(Panel(-0.24, 0.24, 6.05, 7.10, teeth=0.24, tone=-2.0, tape=10.0, centre=True))
        for a0, a1 in ((7.9, 9.0), (9.1, 10.6), (10.7, 12.6), (12.7, 14.4)):
            ps.append(Panel(0.08, 0.95, a0, a1, tone=float(v.rng.uniform(-2, 2)), rivets=0.10))
        # The crew compartment round the windows.
        ps.append(Panel(0.04, 1.70, 2.85, 5.30, sweep0=1, tone=0.8, rivets=0.0, seam=4.0))
        # Outer wing: fuel tank access panels along the front and rear spars, a
        # few larger equipment doors.
        for ax0 in np.arange(8.0, 22.5, 1.55):
            for d0 in (1.85, 6.6):
                if ax0 + 0.55 > KINK[0] and d0 > 5.0:
                    continue
                a0 = le_a(ax0) + d0
                ps.append(Panel(ax0, ax0 + 0.55, a0, a0 + 0.45, sweep0=1, sweep1=1, tone=float(v.rng.uniform(-2.5, 2.5)), rivets=0.07))
        for ax0, d0, w, h in ((10.0, 4.3, 1.5, 0.9), (15.0, 4.2, 1.3, 0.8), (7.4, 4.6, 1.1, 1.2)):
            a0 = le_a(ax0) + d0
            ps.append(Panel(ax0, ax0 + w, a0, a0 + h, teeth=0.36, tone=-1.0, tape=7.0, rivets=0.10))
    elif k == 1:
        # The two weapon bays, side by side behind the nose gear: each two
        # doors, sawtooth fore and aft, taped. (b2.py's `bays`: BAY_X 1.09,
        # BAY_HW 0.92, BAY_A 7.65 .. 13.0, the teeth 0.46 across, in phase from
        # the bay's inner side.)
        for x0, x1 in ((0.17, 1.09), (1.09, 2.01)):
            ps.append(Panel(x0, x1, 7.65, 13.0, teeth=0.46, tone=-1.5, tape=9.0, rivets=0.10))
        # The main gear doors (their own pieces: the joint round them) and the nose gear's door.
        xi, xo, y0, y1 = MAIN_WELL
        ps.append(Panel(xi, xo, y0, y1, teeth=MAIN_TOOTH, phase=MAIN_TOOTH / 2, tape=8.0, rivets=0.0))
        hw, y0, y1 = NOSE_WELL
        ps.append(Panel(-hw, hw, y0, y1, teeth=NOSE_TOOTH, phase=NOSE_TOOTH / 2, tape=8.0, rivets=0.0, centre=True))
        # The radar's antenna panels under the leading edge either side of the nose.
        ps.append(Panel(1.30, 3.90, le_a(1.30) + 0.72, le_a(1.30) + 2.55, sweep0=1, sweep1=1, tone=7.0, tape=9.0, rivets=0.08))
        # Equipment and fuel access panels out along the wing.
        for ax0 in np.arange(8.3, 22.5, 1.7):
            for d0 in (2.2, 5.8):
                if ax0 + 0.6 > KINK[0] and d0 > 5.0:
                    continue
                a0 = le_a(ax0) + d0
                ps.append(Panel(ax0, ax0 + 0.6, a0, a0 + 0.5, sweep0=1, sweep1=1, tone=float(v.rng.uniform(-2.5, 2.5)), rivets=0.07))
        for ax0, a0 in ((3.0, 13.4), (3.0, 15.0), (2.5, 9.2)):
            ps.append(Panel(ax0, ax0 + 1.0, a0, a0 + 1.1, tone=float(v.rng.uniform(-2, 2)), rivets=0.09))
    for p in ps:
        p.paint(v)


def fields(v):
    """Each skin panel's own shade: the cells between the joints, offset a
    little at random (the same on both sides only by chance)."""
    X, A = v.col[None, :], v.row[:, None]
    ax = np.abs(X)
    d = A - le_a(ax)
    ci = np.digitize(d, [0.6, 1.65, 3.95, 6.35, 8.9, 12.0])
    si = np.digitize(ax, [CREW_X, WING_X, 9.2, KINK[1], 17.8, KINK[0], 24.6])
    lr = (X > 0).astype(int)
    table = v.rng.uniform(-4.5, 4.5, (8, 9, 2))
    v.t += table[ci, si, lr]
    v.warm += v.rng.uniform(-1.2, 1.2, (8, 9, 2))[ci, si, lr]


def grain(rng, rows, cols):
    coarse = Image.fromarray(rng.normal(128, 24, (rows, cols)).clip(0, 255).astype("uint8"))
    return (np.asarray(coarse.resize((SIZE, SIZE), Image.Resampling.BICUBIC)).astype(float) - 128) / 24


def weathering(v):
    rng = v.rng
    # Mottling at two scales, and grime streaking aft (long along the
    # stations, narrow across them).
    v.t += 1.8 * grain(rng, 14, 14) + 1.5 * grain(rng, 42, 42) + 0.6 * grain(rng, 200, 200)
    v.warm += 0.6 * grain(rng, 20, 20)
    v.t += 1.6 * grain(rng, 20, 300) * np.clip(0.3 + 0.5 * grain(rng, 10, 10), 0, 1)
    # Coating repairs: patches of fresher (darker, glossier) or sanded
    # (lighter, flatter) coating, their edges along the planform's lines.
    n = 64 if v.k < 2 else 10
    taken = []
    for _ in range(n):
        ax0 = rng.uniform(0.3, 20.0) * rng.choice([-1, 1])
        a0 = le_a(abs(ax0)) + rng.uniform(0.8, 9.0) if v.k < 2 else rng.uniform(2, 16)
        w, h = rng.uniform(0.25, 1.4), rng.uniform(0.2, 0.9)
        tone = rng.choice([-5.0, -3.5, 3.5, 5.0])
        x0, x1 = ax0, ax0 + w
        # (One patch never over another: crossed, two read as a letter.)
        reach = (x0 - 0.3, x1 + 0.3, a0 - TAN * w - 0.3, a0 + h + TAN * w + 0.3)
        if any(reach[0] < t[1] and t[0] < reach[1] and reach[2] < t[3] and t[2] < reach[3] for t in taken):
            continue
        taken.append(reach)
        win = v.win(x0, x1, a0 - 1.0, a0 + h + 1.0 + TAN * w)
        if win is None:
            continue
        sl, Xw, Aw = win
        sweep = TAN * (np.abs(Xw) - abs(x0)) * rng.choice([0, 1]) if v.k < 2 else 0.0
        q = np.minimum(np.minimum(Xw - x0, x1 - Xw), np.minimum(Aw - a0 - sweep, a0 + h + sweep - Aw))
        v.t[sl] += tone * np.clip(q / 0.02 + 0.5, 0, 1)
    if v.k == 1:
        # Hydraulic fluid and grime streaming aft of the gear wells and bays.
        streak = np.clip(grain(rng, 30, 300), 0, None)
        for x0, x1, a in ((MAIN_WELL[0], MAIN_WELL[1], MAIN_WELL[3]), (-MAIN_WELL[1], -MAIN_WELL[0], MAIN_WELL[3]), (-NOSE_WELL[0], NOSE_WELL[0], NOSE_WELL[2]), (-2.01, 2.01, 13.0)):
            win = v.win(x0, x1, a, a + 6.0)
            if win is None:
                continue
            sl, Xw, Aw = win
            fall = np.exp(-np.clip(Aw - a, 0, None) / 2.2) * np.clip((Aw - a) / 0.05, 0, 1)
            across = np.clip(np.minimum(Xw - x0, x1 - Xw) / 0.3 + 0.5, 0, 1)
            v.t[sl] -= 7.0 * streak[sl] * fall * across
    if v.k == 0:
        # The exhausts' heat: a tan, sooty stain on the skin beside and behind the troughs.
        X, A = v.col[None, :], v.row[:, None]
        ax = np.abs(X)
        near = np.exp(-(np.clip(np.abs(ax - XN) - TROUGH_W, 0, None) / 0.55) ** 2) * np.clip((A - EXIT_A - 0.4) / 2.2, 0, 1)
        near *= np.clip(0.75 + 0.35 * grain(rng, 14, 150), 0, 1.4)
        v.warm += 6.0 * near
        v.t += 7.0 * near * np.clip((A - 17.3) / 1.0, 0, 1) - 5.0 * near * np.clip((17.3 - A) / 1.0, 0, 1)
        # Grime drawn back over the nacelles from the lips.
        r = np.abs(ax - XN) / WN
        v.t -= 5.0 * (r < 1.0) * (A > lip_a(ax)) * np.exp(-np.clip(A - lip_a(ax), 0, None) / 1.8) * np.clip(0.6 + 0.6 * grain(rng, 24, 240), 0, 1.5)
        # Boots: the walkway along the hump to the refuelling door and the
        # engine doors, scuffed lighter and flatter.
        sl, Xw, Aw = v.win(-1.4, 1.4, 5.5, 12.0)
        walk = np.clip(1.1 - np.abs(np.abs(Xw) - 0.5) / 0.6, 0, 1) * np.clip((Aw - 5.6) / 0.6, 0, 1) * np.clip((11.8 - Aw) / 1.5, 0, 1)
        v.t[sl] += 4.0 * walk * np.clip(grain(rng, 120, 120)[sl] + 0.6, 0, 1.5)


class Marks:
    """Stencils and tape drawn over the finished tone, in metres: x to the
    right, stations aft of the nose; twice the picture's size, then reduced."""

    def __init__(self, v):
        self.v, self.sign = v, (-1 if v.k == 1 else 1)
        self.layers = {}

    def layer(self, name):
        if name not in self.layers:
            im = Image.new("L", (2 * SIZE, 2 * SIZE), 0)
            self.layers[name] = (im, ImageDraw.Draw(im))
        return self.layers[name][1]

    def at(self, x, a):
        return ((self.sign * x + WIDTH / 2) / PX * 2, (a - CENTRE_AFT + WIDTH / 2) / PX * 2)

    def line(self, name, pts, w, closed=False):
        p = [self.at(*q) for q in pts]
        if closed:
            p += p[:2]
        self.layer(name).line(p, fill=255, width=max(1, round(w / PX * 2)), joint="curve")

    def dashes(self, name, pts, w, on, off):
        for (x0, a0), (x1, a1) in zip(pts, pts[1:]):
            n = np.hypot(x1 - x0, a1 - a0)
            s = 0.0
            while s < n:
                e = min(s + on, n)
                self.line(name, [(x0 + (x1 - x0) * s / n, a0 + (a1 - a0) * s / n), (x0 + (x1 - x0) * e / n, a0 + (a1 - a0) * e / n)], w)
                s += on + off

    def poly(self, name, pts):
        self.layer(name).polygon([self.at(*q) for q in pts], fill=255)

    def disc(self, name, x, a, r, w=None):
        cx, cy = self.at(x, a)
        q = r / PX * 2
        box = (cx - q, cy - q, cx + q, cy + q)
        if w:
            self.layer(name).ellipse(box, outline=255, width=max(1, round(w / PX * 2)))
        else:
            self.layer(name).ellipse(box, fill=255)

    def text(self, name, s, x, a, h, turn=0.0):
        """Letters h tall centred on (x, a), turned by `turn` degrees (0: read with the nose up)."""
        self.layer(name)
        im = self.layers[name][0]
        f = ImageFont.load_default(size=round(h / PX * 2 * 1.35))
        b = f.getbbox(s)
        t = Image.new("L", (b[2] - b[0] + 6, b[3] - b[1] + 6), 0)
        ImageDraw.Draw(t).text((3 - b[0], 3 - b[1]), s, font=f, fill=255)
        t = t.rotate(turn, expand=True, resample=Image.Resampling.BICUBIC)
        cx, cy = self.at(x, a)
        im.paste(255, (round(cx - t.size[0] / 2), round(cy - t.size[1] / 2)), t)

    def get(self, name):
        if name not in self.layers:
            return None
        return np.asarray(self.layers[name][0].resize((SIZE, SIZE), Image.Resampling.BOX)).astype(float) / 255


SLANT = float(np.degrees(np.arctan(TAN)))


def markings(v, rgb):
    """The stencils, tapes and ports; places read off the photographs above."""
    m = Marks(v)
    both = (1, -1)
    if v.k == 0:
        for s in both:
            # The walkways' outlines: ahead of and outboard of the inlet, and back along the nacelle.
            front = [(2.55, 6.35), (3.30, 5.75), (4.75, 5.05), (7.55, 6.95), (7.30, 7.30), (6.10, 6.45), (5.75, 6.65), (5.75, 7.0)]
            m.line("white", [(s * x, a) for x, a in front], 0.034)
            aft = [(8.05, 7.35), (8.35, 7.62), (7.55, 8.35), (7.30, 11.3), (6.05, 14.6), (6.05, 15.9)]
            m.line("white", [(s * x, a) for x, a in aft], 0.034)
            m.line("white", [(s * x, a) for x, a in [(8.05, 7.35), (7.05, 8.15), (6.75, 11.1), (5.80, 13.6), (5.80, 15.9), (6.05, 15.9)]], 0.034)
            m.line("white", [(s * x, a) for x, a in ((2.28, 9.2), (2.28, 12.6), (2.52, 12.6), (2.52, 9.2))], 0.034, True)
            for x, a, t in ((3.9, 5.62, -SLANT * s), (6.35, 6.35, -SLANT * s), (7.75, 8.75, 80 * s), (6.75, 12.2, 70 * s), (5.92, 15.2, 90), (2.40, 10.9, 90)):
                m.text("white", "WALKWAY", s * x, a, 0.12, t)
            for x, a in ((2.35, 4.35), (3.3, 4.9), (2.6, 6.75), (3.5, 8.35), (4.75, 8.35), (3.35, 14.95), (4.9, 14.95), (10.6, 9.3), (14.2, 11.6), (18.0, 14.0), (8.8, 13.9), (12.0, 13.2)):
                m.text("white", "NO STEP", s * x, a, 0.085, -SLANT * s)
            for x, a in ((2.9, 3.35), (3.15, 3.75), (3.6, 4.15), (4.4, 4.55), (2.2, 7.9), (9.6, 8.2), (12.8, 10.4), (16.5, 12.4), (20.0, 14.8)):
                m.line("white", [(s * x, a), (s * (x + 0.20), a)], 0.022)
            # The dashed boxes over the ejection hatches, the rescue arrows.
            m.dashes("white", [(s * x, a) for x, a in ((0.20, 4.98), (1.02, 5.02), (1.02, 6.02), (0.20, 6.02), (0.20, 4.98))], 0.036, 0.10, 0.07)
            m.text("white", "CUT HERE", s * 0.61, 5.55, 0.07)
            m.poly("red", [(s * 1.18, 4.95), (s * 1.42, 5.02), (s * 1.28, 5.22)])
            # Jacking and tie-down rings.
            m.disc("dark", s * 8.6, 9.7, 0.05)
            m.disc("dark", s * 15.4, 13.1, 0.05)
            # Vent plates beside the nose: brown grilles with four ports.
            m.poly("plate", [(s * 1.08, 2.17), (s * 2.02, 2.17 + 0.94 * TAN), (s * 2.02, 2.43 + 0.94 * TAN), (s * 1.08, 2.43)])
            for k in range(4):
                x = 1.32 + 0.17 * k
                m.disc("port", s * x, 2.30 + (x - 1.08) * TAN, 0.075, 0.020)
        # The zigzag tapes across the hump, ahead of and behind the hatches.
        for a0, w in ((4.60, 0.20), (6.34, 0.20)):
            xs = np.arange(-1.62, 1.6201, 0.27)
            zz = [(x, a0 + 0.12 * abs(x) ** 2 * 0.6 + (0.16 if i % 2 else 0.0)) for i, x in enumerate(xs)]
            m.poly("tape", zz + [(x, a + w) for x, a in zz[::-1]])
            m.line("seam", zz, 0.03)
            m.line("seam", [(x, a + w) for x, a in zz], 0.03)
        # The plate of ports over the nose: a dark arrowhead.
        m.poly("black", [(0, 1.18), (0.92, 1.18 + 0.92 * TAN), (0.92, 1.92), (0, 1.92), (-0.92, 1.92), (-0.92, 1.18 + 0.92 * TAN)])
        m.line("seam", [(0, 1.18), (0, 1.92)], 0.03)
        for x in (-0.66, -0.25, 0.25, 0.66):
            m.disc("port", x, 1.66 + 0.08 * abs(x), 0.10, 0.022)
        # The navigation window, left of the crew, in a star of tape.
        c = (-2.85, 4.75)
        star = []
        for i in range(24):
            r = 0.74 if i % 2 else 0.55
            star.append((c[0] + r * np.cos(np.pi * i / 12), c[1] + r * np.sin(np.pi * i / 12)))
        m.poly("tape", star)
        m.disc("black", *c, 0.155)
        m.disc("white", *c, 0.165, 0.018)
        # The refuelling receptacle's guide marks.
        for x in (-0.56, 0.56):
            m.line("white", [(x, 6.75), (x, 7.55)], 0.05)
    elif v.k == 1:
        # Under the nose: the dark plate of ports, its arrowhead forward.
        m.poly("black", [(0, 1.45), (0.95, 1.45 + 0.95 * TAN), (0.95, 2.75), (0, 2.35), (-0.95, 2.75), (-0.95, 1.45 + 0.95 * TAN)])
        m.line("plate", [(0, 1.45), (0, 2.35)], 0.03)
        for s in both:
            for x in (0.30, 0.68):
                m.disc("port", s * x, 1.98 + x * 0.45, 0.10, 0.022)
            # The flush air data ports, in a row each side.
            for k in range(4):
                m.disc("white", s * (2.30 + 0.24 * k), 5.35 + 0.17 * k, 0.075, 0.020)
            # Red cautions round the gear doors and along the bays, thin and faded.
            m.dashes("red", [(s * 0.80, 4.1), (s * 0.80, 7.3)], 0.022, 0.35, 0.12)
            m.dashes("red", [(s * 2.15, 7.7), (s * 2.15, 12.9)], 0.022, 0.35, 0.12)
            for x, a in ((2.4, 7.2), (5.0, 9.3), (3.2, 12.0), (9.5, 9.2), (13.5, 12.0), (18.0, 14.6)):
                m.text("white", "NO STEP", s * x, a, 0.09, -SLANT * s * -1)
            # Drains and their stains.
            for x, a in ((3.1, 9.9), (4.6, 12.8), (7.8, 10.6), (11.0, 11.2)):
                m.disc("dark", s * x, a, 0.035)
    for name, col, k in (("tape", None, 9.0), ("seam", None, -13.0), ("dark", (38, 38, 40), 0.9), ("black", (50, 50, 52), 0.85), ("plate", (70, 66, 64), 0.8),
                         ("port", (92, 90, 86), 0.55), ("white", (160, 164, 166), 0.50), ("red", (150, 34, 28), 0.75)):
        a = m.get(name)
        if a is None:
            continue
        a = a[..., None]
        if col is None:
            rgb += a * k
        else:
            rgb += (np.array(col, dtype=float) - rgb) * a * k
    return rgb


def side(v):
    """The side views (the hump's and nacelles' steep flanks): the stations' joints."""
    A = v.row[:, None]
    for c in (CREW_A, 10.2, 14.6):
        v.t -= 4.0 * soft(A - c, SEAM_W)


def layer(k):
    v = View(k)
    if k < 2:
        fields(v)
        seams(v)
        access_panels(v)
    else:
        side(v)
    weathering(v)
    t = v.t
    # (a cold grey, near FS 36118; the stains toward tan)
    rgb = np.stack((t - 4.5 + v.warm, t + 0.3 * v.warm, t + 4.5 - v.warm), axis=-1)
    if k < 2:
        rgb = markings(v, rgb)
    return Image.fromarray(rgb.clip(0, 255).astype("uint8"))


if __name__ == "__main__":
    atlas = Image.new("RGB", (4 * SIZE, SIZE))
    for k in range(4):
        atlas.paste(layer(k), (SIZE * k, 0))
    out = Path(__file__).resolve().parents[1] / "b2_paint.jpg"
    atlas.save(out, quality=93, subsampling=0)
    print(out, atlas.size)
