"""Bake the B-2A's skin paint into assets/b2_paint.jpg (plain Python, Pillow and NumPy):

    python assets/blender/b2_paint.py

Four pictures of the aircraft, laid side by side: from straight above, from
straight below, from the left and from the right (plane.wgsl `hornet_paint`
projects them back onto the skin; GUIDE_* in b2.py: 54 m square, centred
10.515 m aft of the nose). Painted by rule, in metres on the planform: every
seam, panel, fastener row, patch and stain below is placed from the planform's
straight edges (b2.py TAN, SPAN, KINK, SURFACES) and the model's own doors,
wells, inlets and windows, so they line up with the geometry.

What the real skin shows (USAF photographs, e.g.
https://www.af.mil/News/Photos/igphoto/2000030308/mediaid/32287/ and the
Whiteman AFB galleries; DF-ST-90-07390, 030917-F-3488S-041 on Wikimedia
Commons):
- one dark grey all over, but not one tone: panels and coating repairs differ
  a little in shade and sheen, and the panels' joints are sealed with a lighter
  grey tape or caulk that outlines the doors and the leading-edge strip;
- the joints run parallel to the planform's edges (33 deg either way) or
  straight fore and aft; doors and access panels have sawtooth fore and aft
  edges, every tooth parallel to one of the planform's edges;
- fasteners are filled flush, showing only as faint dots in rows along the
  joints;
- grime streaking aft, fluid stains behind the gear wells and bays.
The layout of the individual access panels, the weapon bays' doors (two bays
side by side behind the nose gear), the radar's antenna panels under the
leading edge and every tone and width here are estimates from photographs;
the B-2's panel drawings are not public.
"""
from pathlib import Path

import numpy as np
from PIL import Image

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
XN, WN = 4.10, 1.95              # the nacelles' middle and half width
CREW_X, CREW_A, WING_X = 2.0, 7.5, 7.0
NOSE_WELL = (0.52, 1.75, 5.40)
MAIN_WELL = (5.36, 6.84, 6.85, 11.25)

BASE = 78.0                      # sRGB grey of the skin (about FS 36118)


def le_a(ax):
    return TAN * ax


def te_a(ax):
    y1, y2, y3, y4 = KINK
    return np.select([ax <= y4, ax <= y3, ax <= y2, ax <= y1],
                     [CA - TAN * ax, N2A + TAN * (ax - y4), P2A - TAN * (ax - y3), N1A + TAN * (ax - y2)],
                     P1A - TAN * (ax - y1))


def lip_a(ax):
    return np.minimum(7.35 + 0.42 * np.abs(ax - XN) / WN, le_a(ax) + 0.55 * (te_a(ax) - le_a(ax)))


def exit_a(ax):
    return np.minimum(15.55 + 0.12 * np.abs(ax - XN) / WN, le_a(ax) + 0.85 * (te_a(ax) - le_a(ax)))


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

    def __init__(self, ax0, ax1, a0, a1, sweep0=0, sweep1=0, teeth=0.0, tone=0.0, tape=0.0, rivets=0.12, centre=False, seam=11.0):
        self.ax0, self.ax1, self.a0, self.a1 = ax0, ax1, a0, a1
        self.sw = (sweep0, sweep1)
        self.teeth, self.tone, self.tape, self.rivets, self.centre, self.seam = teeth, tone, tape, rivets, centre, seam

    def edge(self, ax, k):
        base = (self.a0, self.a1)[k]
        sw = self.sw[k]
        if self.teeth > 0:
            return base + TAN * tri(ax - self.ax0, self.teeth) * (1 if k == 0 else -1), COS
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
        # Between the auxiliary inlets and the doors: small hatches.
        for x0, x1 in ((XN - 0.95, XN - 0.20), (XN + 0.20, XN + 0.95)):
            ps.append(Panel(x0, x1, 9.55, 9.95, tone=1.0, tape=6.0))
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
        # The crew's entry hatch behind the nose wheel well.
        ps.append(Panel(-0.42, 0.42, 5.62, 6.22, teeth=0.28, tone=-1.0, tape=8.0, centre=True))
        # The main gear doors (their own pieces: the joint round them) and the nose gear's door.
        xi, xo, y0, y1 = MAIN_WELL
        ps.append(Panel(xi, xo, y0, y1, tape=8.0, rivets=0.0))
        hw, y0, y1 = NOSE_WELL
        ps.append(Panel(-hw, hw, y0, y1, tape=8.0, rivets=0.0, centre=True))
        # The radar's antenna panels under the leading edge either side of the nose.
        ps.append(Panel(2.55, 4.55, le_a(2.55) + 0.65, le_a(2.55) + 2.05, sweep0=1, sweep1=1, tone=6.0, tape=6.0, rivets=0.08))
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
    table = v.rng.uniform(-3.0, 3.0, (8, 9, 2))
    v.t += table[ci, si, lr]


def grain(rng, rows, cols):
    coarse = Image.fromarray(rng.normal(128, 24, (rows, cols)).clip(0, 255).astype("uint8"))
    return (np.asarray(coarse.resize((SIZE, SIZE), Image.Resampling.BICUBIC)).astype(float) - 128) / 24


def weathering(v):
    rng = v.rng
    # Mottling at two scales, and grime streaking aft (long along the
    # stations, narrow across them).
    v.t += 1.4 * grain(rng, 36, 36) + 0.6 * grain(rng, 200, 200)
    v.t += 0.9 * grain(rng, 20, 300) * np.clip(0.3 + 0.5 * grain(rng, 10, 10), 0, 1)
    # Coating repairs: patches of fresher (darker, glossier) or sanded
    # (lighter, flatter) coating, their edges along the planform's lines.
    n = 34 if v.k < 2 else 10
    for _ in range(n):
        ax0 = rng.uniform(0.3, 20.0) * rng.choice([-1, 1])
        a0 = le_a(abs(ax0)) + rng.uniform(0.8, 9.0) if v.k < 2 else rng.uniform(2, 16)
        w, h = rng.uniform(0.25, 1.4), rng.uniform(0.2, 0.9)
        tone = rng.choice([-5.0, -3.5, 3.0, 4.5])
        x0, x1 = ax0, ax0 + w
        win = v.win(x0, x1, a0 - 1.0, a0 + h + 1.0 + TAN * w)
        if win is None:
            continue
        sl, Xw, Aw = win
        sweep = TAN * (np.abs(Xw) - abs(x0)) * rng.choice([-1, 1]) if v.k < 2 else 0.0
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
        # Boots: the walkway along the hump to the refuelling door and the
        # engine doors, scuffed lighter and flatter.
        sl, Xw, Aw = v.win(-1.4, 1.4, 5.5, 12.0)
        walk = np.clip(1.1 - np.abs(np.abs(Xw) - 0.5) / 0.6, 0, 1) * np.clip((Aw - 5.6) / 0.6, 0, 1) * np.clip((11.8 - Aw) / 1.5, 0, 1)
        v.t[sl] += 3.0 * walk * np.clip(grain(rng, 120, 120)[sl] + 0.6, 0, 1.5)
        # Faded refuelling alignment marks on the dorsal centreline.
        mark = (np.abs(np.abs(Xw) - 0.56) < 0.045) & (Aw > 5.9) & (Aw < 7.5)
        v.t[sl] += 26 * mark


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
    rgb = np.stack((t - 1.5, t, t + 1.8), axis=-1)
    return Image.fromarray(rgb.clip(0, 255).astype("uint8"))


if __name__ == "__main__":
    atlas = Image.new("RGB", (4 * SIZE, SIZE))
    for k in range(4):
        atlas.paste(layer(k), (SIZE * k, 0))
    out = Path(__file__).resolve().parents[1] / "b2_paint.jpg"
    atlas.save(out, quality=93, subsampling=0)
    print(out, atlas.size)
