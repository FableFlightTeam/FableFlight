//! From where an analogue axis is to what it gives: its calibration, dead
//! zone and curve, the same for a joystick's axis (bind.rs) and a gamepad's
//! stick (padmap.rs). Settings › Controls › Adjust edits all three on one
//! graph, and `Measure` finds the first two by watching the axis moved.

/// The most a dead zone can take, of the travel.
pub const DEAD_MAX: f32 = 0.5;

/// What a device's axis really reads (its own way round, before the sign)
/// at its two ends and at rest.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Calibration {
    pub min: f32,
    /// at rest; only an axis with a centre uses it
    pub centre: f32,
    pub max: f32,
}

impl Calibration {
    /// An axis that has not been calibrated: the full range, centred.
    pub const FULL: Calibration = Calibration { min: -1.0, centre: 0.0, max: 1.0 };
    /// The least travel each side of the centre worth calibrating to.
    const MIN_SIDE: f32 = 0.2;

    /// Whether it makes sense: enough travel, on both sides of the centre if it has one.
    fn usable(&self, centred: bool) -> bool {
        let ok = |v: f32| v.is_finite() && v.abs() <= 1.0;
        ok(self.min)
            && ok(self.centre)
            && ok(self.max)
            && if centred {
                self.centre - self.min >= Self::MIN_SIDE && self.max - self.centre >= Self::MIN_SIDE
            } else {
                self.max - self.min >= 2.0 * Self::MIN_SIDE
            }
    }
}

/// The curve through the points put on it, from nothing at 0 to everything
/// at 1: both ends stay put, so full travel always gives full control. It
/// never turns back, wherever the points are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve {
    /// the points between the ends (travel past the dead zone, what it gives), in order
    more: Vec<[f32; 2]>,
    /// the side below the centre when it has a curve of its own; else the other's, mirrored
    less: Option<Vec<[f32; 2]>>,
}

impl Curve {
    /// The most points on a side.
    pub const MAX: usize = 8;
    /// The least travel between two points.
    const GAP: f32 = 0.03;

    /// Softer near the centre (or idle): `soft` 0 is straight, 1 a cube.
    pub fn shaped(soft: f32) -> Curve {
        if soft <= 0.0 {
            return Curve::default();
        }
        let y = |x: f32| (((1.0 - soft) * x + soft * x * x * x) * 1000.0).round() / 1000.0;
        Curve { more: [0.25, 0.5, 0.75].map(|x| [x, y(x)]).to_vec(), less: None }
    }

    pub fn is_split(&self) -> bool {
        self.less.is_some()
    }

    /// Gives the side below the centre a curve of its own (starting as it was), or takes it away.
    pub fn split(&mut self, on: bool) {
        self.less = on.then(|| self.less.take().unwrap_or_else(|| self.more.clone()));
    }

    /// The points of a side (`less`: the one below the centre).
    pub fn side(&self, less: bool) -> &[[f32; 2]] {
        self.less.as_ref().filter(|_| less).unwrap_or(&self.more)
    }

    fn side_mut(&mut self, less: bool) -> &mut Vec<[f32; 2]> {
        match &mut self.less {
            Some(l) if less => l,
            _ => &mut self.more,
        }
    }

    /// Where point `i` may go: between its neighbours, never below the one before.
    fn held(p: &[[f32; 2]], before: Option<usize>, after: Option<usize>, to: [f32; 2]) -> [f32; 2] {
        let (a, b) = (before.map_or([0.0, 0.0], |i| p[i]), after.and_then(|i| p.get(i).copied()).unwrap_or([1.0, 1.0]));
        [to[0].min(b[0] - Self::GAP).max(a[0] + Self::GAP), to[1].min(b[1]).max(a[1])]
    }

    /// Puts a point on; None when there is no room for it.
    pub fn add(&mut self, less: bool, at: [f32; 2]) -> Option<usize> {
        let p = self.side_mut(less);
        let i = p.iter().position(|q| q[0] > at[0]).unwrap_or(p.len());
        let (a, b) = (if i == 0 { 0.0 } else { p[i - 1][0] }, p.get(i).map_or(1.0, |q| q[0]));
        if p.len() >= Self::MAX || at[0] - a < Self::GAP || b - at[0] < Self::GAP {
            return None;
        }
        let at = Self::held(p, i.checked_sub(1), Some(i), at);
        p.insert(i, at);
        Some(i)
    }

    pub fn drag(&mut self, less: bool, i: usize, to: [f32; 2]) {
        let p = self.side_mut(less);
        if i < p.len() {
            p[i] = Self::held(p, i.checked_sub(1), Some(i + 1), to);
        }
    }

    pub fn remove(&mut self, less: bool, i: usize) {
        let p = self.side_mut(less);
        if i < p.len() {
            p.remove(i);
        }
    }

    /// What it gives at `v` (-1..1).
    pub fn at(&self, v: f64) -> f64 {
        let p = self.side(v < 0.0);
        if p.is_empty() {
            return v;
        }
        v.signum() * through(p, v.abs())
    }

    fn json(p: &[[f32; 2]]) -> serde_json::Value {
        serde_json::json!(p)
    }

    /// A side from the file; None if it is not a curve that could have been drawn.
    fn read(j: &serde_json::Value) -> Option<Vec<[f32; 2]>> {
        let mut p: Vec<[f32; 2]> = Vec::new();
        for q in j.as_array()? {
            p.push([q.get(0)?.as_f64()? as f32, q.get(1)?.as_f64()? as f32]);
        }
        let mut last = [0.0, 0.0];
        for q in &p {
            if !(q[0] > last[0] && q[0] < 1.0 && q[1] >= last[1] && q[1] <= 1.0) {
                return None;
            }
            last = *q;
        }
        (p.len() <= Self::MAX).then_some(p)
    }
}

/// The monotone cubic from (0, 0) through `p` to (1, 1), at `x` (0..1).
fn through(p: &[[f32; 2]], x: f64) -> f64 {
    let n = p.len() + 2;
    let k = |i: usize| -> [f64; 2] {
        if i == 0 {
            [0.0, 0.0]
        } else if i == n - 1 {
            [1.0, 1.0]
        } else {
            p[i - 1].map(f64::from)
        }
    };
    let width = |i: usize| k(i + 1)[0] - k(i)[0];
    let steep = |i: usize| (k(i + 1)[1] - k(i)[1]) / width(i);
    // (Fritsch and Butland's slopes: none steeper than keeps it from turning back)
    let slope = |i: usize| -> f64 {
        if i == 0 || i == n - 1 {
            let (a, b) = if i == 0 { (0, 1) } else { (n - 2, n - 3) };
            let (h, g) = (width(a), width(b));
            (((2.0 * h + g) * steep(a) - h * steep(b)) / (h + g)).clamp(0.0, 3.0 * steep(a))
        } else {
            let (a, b) = (steep(i - 1), steep(i));
            if a <= 0.0 || b <= 0.0 {
                return 0.0;
            }
            let (h, g) = (width(i - 1), width(i));
            let (w, v) = (2.0 * g + h, g + 2.0 * h);
            (w + v) / (w / a + v / b)
        }
    };
    let x = x.clamp(0.0, 1.0);
    let i = (1..n - 1).filter(|&i| k(i)[0] <= x).last().unwrap_or(0);
    let h = width(i);
    let t = (x - k(i)[0]) / h;
    let (t2, t3) = (t * t, t * t * t);
    let y = (2.0 * t3 - 3.0 * t2 + 1.0) * k(i)[1] + (t3 - 2.0 * t2 + t) * h * slope(i) + (3.0 * t2 - 2.0 * t3) * k(i + 1)[1] + (t3 - t2) * h * slope(i + 1);
    y.clamp(0.0, 1.0)
}

/// How an axis answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    /// dead zone: round the centre, or at the idle end of a throttle or
    /// brake (fraction of the travel)
    pub dead: f32,
    /// None: the device's full range, as it comes
    pub cal: Option<Calibration>,
    pub curve: Curve,
}

impl Response {
    pub fn new(dead: f32) -> Self {
        Response { dead, cal: None, curve: Curve::default() }
    }

    /// How far along its travel a reading is, turned the way that means
    /// "more": -1..1 with a centre, 0..1 without.
    pub fn travel(&self, centred: bool, sign: f32, raw: f32) -> f64 {
        let c = self.cal.unwrap_or(Calibration::FULL);
        let (raw, min, centre, max) = (raw as f64, c.min as f64, c.centre as f64, c.max as f64);
        if centred {
            let side = if raw < centre { centre - min } else { max - centre };
            ((raw - centre) / side).clamp(-1.0, 1.0) * sign as f64
        } else {
            let f = ((raw - min) / (max - min)).clamp(0.0, 1.0);
            if sign < 0.0 { 1.0 - f } else { f }
        }
    }

    /// The travel with the dead zone taken off, the rest stretched so there
    /// is no step out of it: what the menus go by.
    pub fn rest(&self, centred: bool, sign: f32, raw: f32) -> f64 {
        let v = self.travel(centred, sign, raw);
        let d = self.dead.clamp(0.0, DEAD_MAX) as f64;
        if v.abs() <= d { 0.0 } else { v.signum() * (v.abs() - d) / (1.0 - d) }
    }

    /// What the aircraft gets.
    pub fn value(&self, centred: bool, sign: f32, raw: f32) -> f64 {
        self.curve.at(self.rest(centred, sign, raw))
    }

    /// Adds it to a binding's entry in the file.
    pub fn write(&self, j: &mut serde_json::Value) {
        j["dead"] = self.dead.into();
        if let Some(c) = self.cal {
            j["cal"] = serde_json::json!([c.min, c.centre, c.max]);
        }
        if self.curve != Curve::default() {
            j["curve"] = Curve::json(&self.curve.more);
        }
        if let Some(l) = &self.curve.less {
            j["curve_less"] = Curve::json(l);
        }
    }

    /// From a binding's entry; what is missing or makes no sense is as it comes.
    pub fn read(j: &serde_json::Value, centred: bool, dead: f32) -> Self {
        let cal = j["cal"].as_array().and_then(|c| {
            let n = |i: usize| c.get(i).and_then(|x| x.as_f64()).map(|x| x as f32);
            Some(Calibration { min: n(0)?, centre: n(1)?, max: n(2)? })
        });
        Response {
            dead: j["dead"].as_f64().map_or(dead, |d| d.clamp(0.0, DEAD_MAX as f64) as f32),
            cal: cal.filter(|c| c.usable(centred)),
            curve: Curve { more: Curve::read(&j["curve"]).unwrap_or_default(), less: Curve::read(&j["curve_less"]).filter(|_| centred) },
        }
    }
}

/// An axis being calibrated: moved to both ends, and let go a few times if it
/// springs back, as a worn stick stops somewhere else each time.
#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
    pub centred: bool,
    /// (lowest, highest) read; None until it has been heard from
    pub range: Option<(f32, f32)>,
    /// where it came to rest
    pub rests: Vec<f32>,
    /// times pushed well away and let go again
    pub releases: usize,
    /// where it was when it last moved, and when
    anchor: (f32, f64),
    away: bool,
    resting: bool,
}

impl Measure {
    pub const RELEASES: usize = 3;
    /// Further out than this it is being held, not resting.
    const REST_MAX: f32 = 0.35;
    /// How long it has to keep still to count as at rest, seconds.
    const REST_TIME: f64 = 0.3;

    pub fn new(centred: bool, now: f64) -> Self {
        Measure { centred, range: None, rests: Vec::new(), releases: 0, anchor: (0.0, now), away: false, resting: false }
    }

    /// A reading, every frame.
    pub fn step(&mut self, raw: f32, now: f64) {
        let (lo, hi) = self.range.unwrap_or((raw, raw));
        self.range = Some((lo.min(raw), hi.max(raw)));
        self.away |= raw.abs() > 0.5;
        if (raw - self.anchor.0).abs() > 0.02 {
            self.anchor = (raw, now);
            self.resting = false;
        }
        if raw.abs() > Self::REST_MAX || now - self.anchor.1 < Self::REST_TIME || self.resting {
            return;
        }
        self.resting = true;
        self.releases += self.away as usize;
        self.away = false;
        self.rests.push(raw);
    }

    /// The calibration it comes to and, with a centre, the dead zone that
    /// covers everywhere it rested; None until it has moved enough. `least`:
    /// the smallest dead zone to suggest.
    pub fn found(&self, least: f32) -> Option<(Calibration, Option<f32>)> {
        let (lo, hi) = self.range?;
        // A hair inside the ends, so that full travel is reached every time.
        let m = (hi - lo) * 0.01;
        let mut cal = Calibration { min: lo + m, centre: (lo + hi) * 0.5, max: hi - m };
        if !self.centred {
            return cal.usable(false).then_some((cal, None));
        }
        if self.releases < Self::RELEASES {
            return None;
        }
        let (a, b) = self.rests.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        cal.centre = (a + b) * 0.5;
        if !cal.usable(true) {
            return None;
        }
        let spread = (b - a) * 0.5 / (cal.centre - cal.min).min(cal.max - cal.centre);
        // (triggers that go right back to nothing need none)
        let dead = if least == 0.0 && spread < 0.005 { 0.0 } else { ((spread + 0.02) * 100.0).ceil() / 100.0 };
        Some((cal, Some(dead.clamp(least, DEAD_MAX))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_it_comes_it_is_straight() {
        let r = Response::new(0.12);
        assert_eq!((r.value(true, 1.0, 0.1), r.value(true, 1.0, 1.0), r.value(true, 1.0, -1.0)), (0.0, 1.0, -1.0));
        assert!(r.value(true, 1.0, 0.1201) < 1e-3, "no step out of the dead zone");
        assert!((r.value(true, -1.0, 0.56) + 0.5).abs() < 1e-6);
        let r = Response::new(0.05);
        assert_eq!((r.value(false, 1.0, -0.92), r.value(false, 1.0, 1.0), r.value(false, -1.0, 1.0)), (0.0, 1.0, 0.0));
    }

    #[test]
    fn curves_never_turn_back() {
        let mut c = Curve::shaped(0.7);
        assert!((c.at(0.5) - 0.2375).abs() < 1e-3 && (c.at(-0.5) + 0.2375).abs() < 1e-3);
        // Points dragged as far as they go, flat stretches and all.
        c.drag(false, 0, [0.9, 0.9]);
        c.drag(false, 2, [0.1, 0.0]);
        assert!(c.add(false, [0.95, 0.2]).is_some());
        for c in [c, Curve::shaped(1.0), Curve::shaped(0.35), Curve::read(&serde_json::json!([[0.01, 1.0]])).map(|more| Curve { more, less: None }).unwrap()] {
            let mut last = -1.0;
            for i in -1000..=1000 {
                let v = c.at(i as f64 * 0.001);
                assert!(v >= last - 1e-12 && v.abs() <= 1.0, "{c:?} at {i}");
                last = v;
            }
            assert_eq!((c.at(-1.0), c.at(0.0), c.at(1.0)), (-1.0, 0.0, 1.0));
        }
    }

    #[test]
    fn editing_points() {
        let mut c = Curve::default();
        assert_eq!(c.add(false, [0.5, 0.2]), Some(0));
        assert_eq!(c.add(false, [0.8, 0.1]), Some(1));
        assert_eq!(c.side(false), [[0.5, 0.2], [0.8, 0.2]], "not below the one before");
        assert_eq!(c.add(false, [0.51, 0.3]), None, "no room");
        assert!((c.at(0.5) - 0.2).abs() < 1e-6 && (c.at(-0.5) + 0.2).abs() < 1e-6);
        // A side of its own starts as it was, and then goes its own way.
        c.split(true);
        assert_eq!(c.side(true), c.side(false));
        c.remove(true, 0);
        c.drag(true, 0, [0.5, 0.5]);
        assert!((c.at(-0.5) + 0.5).abs() < 1e-6 && (c.at(0.5) - 0.2).abs() < 1e-6);
        c.split(false);
        assert!((c.at(-0.5) + 0.2).abs() < 1e-6);
        for i in 0..20 {
            c.add(false, [0.04 * i as f32, 0.5]);
        }
        assert!(c.side(false).len() <= Curve::MAX);
    }

    #[test]
    fn the_file() {
        let mut r = Response { dead: 0.2, cal: Some(Calibration { min: -0.5, centre: 0.25, max: 0.75 }), curve: Curve::shaped(0.35) };
        for _ in 0..2 {
            let mut j = serde_json::json!({});
            r.write(&mut j);
            assert_eq!(Response::read(&j, true, 0.0), r);
            r.curve.split(true);
            r.curve.remove(true, 1);
        }
        // Only a dead zone, as files had before.
        assert_eq!(Response::read(&serde_json::json!({ "dead": 0.05 }), true, 0.1), Response::new(0.05));
        // Nonsense is left out.
        for j in [serde_json::json!({ "cal": [0.5, 0.5, 0.5], "curve": 0.4 }), serde_json::json!({ "cal": "x", "curve": [[0.6, 0.1], [0.5, 0.2]] }), serde_json::json!({ "cal": [-1.0], "curve": [[0.5]] })] {
            assert_eq!(Response::read(&j, true, 0.1), Response::new(0.1));
        }
    }

    #[test]
    fn measuring() {
        let mut t = 0.0;
        let mut hold = |m: &mut Measure, v: f32| {
            for _ in 0..30 {
                t += 1.0 / 60.0;
                m.step(v, t);
            }
        };
        // A worn stick: off centre, short of its ends, and it stops somewhere else each time.
        let mut m = Measure::new(true, 0.0);
        for (i, rest) in [0.12, 0.06, 0.1].into_iter().enumerate() {
            assert_eq!((m.releases, m.found(0.05)), (i, None));
            hold(&mut m, 0.8);
            hold(&mut m, -0.7);
            hold(&mut m, rest);
        }
        let (cal, dead) = m.found(0.05).unwrap();
        assert!((cal.centre - 0.09).abs() < 1e-6);
        let r = Response { dead: dead.unwrap(), cal: Some(cal), curve: Curve::default() };
        assert!(r.dead < 0.08, "{}", r.dead);
        for (raw, want) in [(0.12, 0.0), (0.06, 0.0), (0.8, 1.0), (-0.7, -1.0)] {
            assert_eq!(r.value(true, 1.0, raw), want, "{raw}");
        }
        // Held part way it is not at rest.
        hold(&mut m, 0.45);
        assert_eq!(m.rests.len(), 3);
        // Triggers that go right back need no dead zone.
        let mut m = Measure::new(true, 0.0);
        for _ in 0..3 {
            hold(&mut m, 1.0);
            hold(&mut m, -1.0);
            hold(&mut m, 0.0);
        }
        assert_eq!(m.found(0.0).unwrap().1, Some(0.0));
        // One way only is not enough for a stick; a throttle has no centre and may be left anywhere.
        let (mut one, mut lever) = (Measure::new(true, 0.0), Measure::new(false, 0.0));
        for _ in 0..3 {
            hold(&mut one, 1.0);
            hold(&mut one, 0.0);
        }
        assert_eq!(one.found(0.05), None);
        hold(&mut lever, -0.9);
        assert_eq!(lever.found(0.02), None);
        hold(&mut lever, 0.6);
        let (cal, dead) = lever.found(0.02).unwrap();
        assert_eq!(dead, None);
        assert_eq!(Response { cal: Some(cal), ..Response::new(0.0) }.value(false, -1.0, 0.6), 0.0);
    }
}
