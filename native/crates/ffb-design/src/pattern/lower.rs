use crate::Cut;

use super::outline::{mid, Outline, Pen, P};
use super::{seam, whole, Form, Part, Piece, Seam, FRONT_SHARE};

const BAND: f64 = 36.0;
const BACK_RISE: f64 = 22.0;
const LEAST_INSEAM: f64 = 30.0;
/// How far the back crotch may sit below the front one to give both inseams the same length.
const BACK_LOWER: f64 = 20.0;

/// The straight widths of half a skirt piece by depth below its top edge, and the ring it is bent into.
struct Skirt {
    depths: Vec<P>,
    radius: Option<f64>,
}

/// More depths where a body that is rounder than a straight line between the given ones needs them.
fn over_hips(mut shape: Skirt, form: &dyn Form, level: f64) -> Skirt {
    let given = shape.depths.clone();
    let hip = level - form.body().y_hip;
    let spare = [0.0, hip].map(|d| (d, 4.0 * at(&given, d) - form.around(level - d)));
    let need = |t: f64| if -t > hip + 1.0 { 0.0 } else { (form.around(level + t) + crate::cut::along(&spare, -t).min(super::bodice::ROOM)) / 4.0 };
    shape.depths = super::bodice::clear(given.iter().map(|p| [p[0], -p[1]]).collect(), &need).into_iter().map(|p| [p[0], -p[1]]).collect();
    shape
}

fn at(depths: &[P], d: f64) -> f64 {
    crate::cut::along(&depths.iter().map(|p| (p[1], p[0])).collect::<Vec<_>>(), d)
}

/// Bends the flare into the whole width instead of the side seams. A skirt that opens evenly from the waist becomes
/// a plain part of a ring; one that opens only below the hip keeps its shaped side above it.
fn skirt_shape(top: f64, hip: P, hem: P) -> Skirt {
    let even = (hem[0] - top) / hem[1];
    if hem[1] > hip[1] && top + even * hip[1] >= hip[0] {
        let radius = (even > 0.03).then(|| (top / even).max(top / 1.5));
        return Skirt { depths: vec![[top, 0.0], hem], radius };
    }
    if hem[1] <= hip[1] + 25.0 {
        return Skirt { depths: vec![[top, 0.0], hem], radius: None };
    }
    let turn = (hem[0] - hip[0]) / (hem[1] - hip[1]);
    let radius = (turn > 0.03).then(|| (hip[0] / turn - hip[1]).max(top / 1.5));
    Skirt { depths: vec![[top, 0.0], hip, hem], radius }
}

impl Skirt {
    fn place(&self, across: f64, depth: f64) -> P {
        match self.radius {
            Some(r) => {
                let reach = r + depth;
                let turn = across / reach;
                [reach * turn.sin(), r - reach * turn.cos()]
            }
            None => [across, -depth],
        }
    }

    /// Half of the line at one depth, as Bezier pieces from the side to the middle.
    fn half_line(&self, wide: f64, depth: f64) -> Vec<[P; 3]> {
        let Some(r) = self.radius else { return vec![[[2.0 / 3.0 * wide, -depth], [wide / 3.0, -depth], [0.0, -depth]]] };
        let reach = r + depth;
        let turn = wide / reach;
        let n = (turn / 0.7).ceil().max(1.0) as usize;
        let step = turn / n as f64;
        let pull = 4.0 / 3.0 * (step / 4.0).tan() * reach;
        let dot = |a: f64| [reach * a.sin(), r - reach * a.cos()];
        (0..n)
            .map(|k| {
                let (a, b) = (turn - step * k as f64, turn - step * (k + 1) as f64);
                let (p, q) = (dot(a), dot(b));
                [[p[0] - pull * a.cos(), p[1] - pull * a.sin()], [q[0] + pull * b.cos(), q[1] + pull * b.sin()], q]
            })
            .collect()
    }

    fn outline(&self, more: f64, slit: Option<f64>) -> Outline {
        let deep = self.depths[self.depths.len() - 1][1];
        let wide = |d: f64| at(&self.depths, d) + more;
        let side = |d: f64| self.place(wide(d), d);
        let left = |p: P| [-p[0], p[1]];
        let hem = self.half_line(wide(deep), deep);
        let mut out_from_mid: Vec<[P; 3]> = Vec::new();
        let mut last = side(deep);
        for [a, b, p] in &hem {
            out_from_mid.insert(0, [*b, *a, last]);
            last = *p;
        }
        let mut pen = Pen::at(left(side(deep)));
        pen = if self.radius.is_none() {
            pen.line("hem", side(deep))
        } else {
            let mut parts: Vec<[P; 3]> = hem.iter().map(|h| h.map(left)).collect();
            parts.extend(out_from_mid);
            pen.curves("hem", &parts)
        };
        let run = |from: f64, to: f64| -> Vec<P> {
            let mut stops: Vec<f64> = self.depths.iter().map(|p| p[1]).filter(|d| *d > to + 20.0 && *d < from - 20.0).collect();
            if self.radius.is_some() {
                let curve: Vec<f64> = (1..4).map(|k| from + (to - from) * f64::from(k) / 4.0).filter(|d| stops.iter().all(|s| (s - d).abs() > 60.0)).collect();
                stops.extend(curve);
            }
            stops.sort_by(|a, b| b.total_cmp(a));
            stops.push(to);
            stops.into_iter().map(side).collect()
        };
        let open = slit.unwrap_or(deep);
        if slit.is_some() {
            pen = pen.through("slit_r", &run(deep, open));
        }
        pen = pen.through("side_r", &run(open, 0.0));
        let top = self.half_line(wide(0.0), 0.0);
        let mut far: Vec<[P; 3]> = Vec::new();
        let mut last = side(0.0);
        for [a, b, p] in &top {
            far.insert(0, [left(*b), left(*a), left(last)]);
            last = *p;
        }
        pen = if self.radius.is_none() { pen.line("top_r", [0.0, 0.0]).line("top_l", left(side(0.0))) } else { pen.curves("top_r", &top).curves("top_l", &far) };
        let back = |from: f64, to: f64| -> Vec<P> {
            let mut r = run(from, to);
            r.pop();
            r.reverse();
            r.push(side(from));
            r.into_iter().map(left).collect()
        };
        pen = pen.through("side_l", &back(open, 0.0));
        if slit.is_some() {
            pen = pen.through("slit_l", &back(deep, open));
        }
        pen.done()
    }
}

fn skirt_pieces(c: &mut Cut, form: &dyn Form, level: f64, top: f64) -> [Piece; 2] {
    let b = form.body();
    let shape = over_hips(skirt_shape(top, [c.hip / 4.0, (level - b.y_hip).max(60.0)], [c.hem / 4.0, level - c.y_hem]), form, level);
    let line: Vec<P> = shape.depths.iter().map(|p| [p[0], -p[1]]).collect();
    let slit = (c.y_slit > c.y_hem + 20.0).then(|| -super::bodice::meet(c.y_slit - level, &line));
    if let Some(d) = slit {
        c.y_slit = level - d;
    }
    let widths: Vec<(f64, f64)> = shape.depths.iter().rev().map(|p| (-p[1], p[0])).collect();
    let pieces = [Part::SkirtFront, Part::SkirtBack].map(|part| Piece {
        part,
        side: 0,
        outline: shape.outline(if part.is_back() { -FRONT_SHARE } else { FRONT_SHARE }, slit),
        level,
        widths: widths.clone(),
        fan: shape.radius,
        notches: vec![("top_r", 1.0)],
    });
    let hip = |p: &Piece| p.half_at(b.y_hip);
    if let (Some(front), Some(back)) = (hip(&pieces[0]), hip(&pieces[1])) {
        c.hip = 2.0 * (front + back);
    }
    pieces
}

fn sides(front: usize, back: usize, names: [&'static str; 2]) -> [Seam; 2] {
    [seam(names[0], vec![whole(front, "side_r")], vec![whole(back, "side_l")], true), seam(names[1], vec![whole(front, "side_l")], vec![whole(back, "side_r")], true)]
}

/// Adds the skirt of a dress under the waist of pieces 0 and 1.
pub(crate) fn below_waist(c: &mut Cut, form: &dyn Form, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let n = pieces.len();
    let top = (pieces[0].outline.length("hem") + pieces[1].outline.length("hem")) / 4.0;
    pieces.extend(skirt_pieces(c, form, form.body().y_waist, top));
    seams.extend(sides(n, n + 1, ["skirt side left", "skirt side right"]));
    for (name, upper, lower) in [("waist front", 0, n), ("waist back", 1, n + 1)] {
        seams.push(seam(name, vec![whole(lower, "top_r"), whole(lower, "top_l")], vec![whole(upper, "hem")], true));
    }
}

/// A skirt hangs from a straight band across the waist, long enough for the body at both its edges.
pub(crate) fn skirt(c: &mut Cut, form: &dyn Form) -> (Vec<Piece>, Vec<Seam>) {
    let y_band = form.body().y_waist + 0.5 * BAND;
    c.waist = c.waist.max(form.around(y_band - BAND) + 8.0).max(form.around(y_band) + 8.0);
    let mut pieces: Vec<Piece> = skirt_pieces(c, form, y_band - BAND, c.waist / 4.0).into();
    let half = 0.5 * c.waist;
    let front = c.waist / 4.0 + FRONT_SHARE;
    let outline = Pen::at([-half, -BAND]).line("bottom_r", [-front, -BAND]).line("bottom", [front, -BAND]).line("bottom_l", [half, -BAND]).line("end_l", [half, 0.0]).line("top", [-half, 0.0]).line("end_r", [-half, -BAND]).done();
    pieces.push(Piece { part: Part::Waistband, side: 0, outline, level: y_band, widths: vec![(-BAND, half), (0.0, half)], fan: None, notches: vec![("bottom", 0.0), ("bottom", 0.5), ("bottom", 1.0)] });
    let mut seams: Vec<Seam> = sides(0, 1, ["side left", "side right"]).into();
    seams.push(seam("waistband front", vec![whole(0, "top_r"), whole(0, "top_l")], vec![whole(2, "bottom")], true));
    seams.push(seam("waistband back right", vec![whole(1, "top_r")], vec![whole(2, "bottom_r")], true));
    seams.push(seam("waistband back left", vec![whole(1, "top_l")], vec![whole(2, "bottom_l")], true));
    seams.push(seam("waistband closure", vec![whole(2, "end_l")], vec![whole(2, "end_r")], false));
    (pieces, seams)
}

/// One leg panel drawn from the centre line out to the side, for the wearer's left front.
struct Leg {
    waist: f64,
    hip: f64,
    fork: f64,
    raise: f64,
    y_hip: f64,
    y_fork: f64,
    /// Where the side starts to bend in, the same for front and back.
    y_side: f64,
    y_hem: f64,
    hem: f64,
    /// How far out the hem ends at the side, the same for front and back so that their side seams match.
    foot: f64,
}

impl Leg {
    fn outline(&self) -> Outline {
        let (inner, outer) = ([self.foot - self.hem, self.y_hem], [self.foot, self.y_hem]);
        let fork = [-self.fork, self.y_fork];
        let hip = [self.hip, self.y_hip];
        let deep = self.y_hip - self.y_fork;
        let low = [self.hip, self.y_side];
        let bow = [0.0, self.y_hip];
        Pen::at(inner)
            .line("hem", outer)
            .through("side", &[mid(outer, low, 0.96), hip, [self.waist, 0.0]])
            .line("waist", [0.0, self.raise])
            .curves("rise", &[[mid([0.0, self.raise], bow, 1.0 / 3.0), mid([0.0, self.raise], bow, 2.0 / 3.0), bow], [[0.0, self.y_hip - 0.62 * deep], [-0.38 * self.fork, self.y_fork], fork]])
            .line("inseam", inner)
            .done()
    }
}

/// How deep the crotch sits under the body: a little for close trousers, more for loose ones.
fn crotch_room(c: &Cut, hip: f64) -> f64 {
    (5.0 + 0.07 * (c.hip - hip - 35.0)).clamp(3.0, 25.0)
}

pub(crate) fn trousers(c: &mut Cut, form: &dyn Form) -> (Vec<Piece>, Vec<Seam>) {
    let b = form.body();
    let level = b.y_waist - 4.0;
    let hip = c.hip / 4.0;
    let fork = (c.thigh - 2.0 * hip).clamp(0.09 * b.hip, 0.24 * b.hip);
    let y_fork = b.y_crotch - crotch_room(c, b.hip) - level;
    let mut share = 0.34;
    let leg = |share: f64, back: bool| Leg {
        waist: c.waist / 4.0,
        hip,
        fork: fork * if back { 1.0 - share } else { share },
        raise: if back { BACK_RISE } else { 0.0 },
        y_hip: (b.y_hip - level).min(-80.0),
        y_fork,
        y_side: y_fork,
        y_hem: c.y_hem - level,
        hem: 0.5 * c.leg_hem + if back { 8.0 } else { -8.0 },
        foot: 0.5 * hip - 0.25 * fork + 0.25 * c.leg_hem,
    };
    let across = |l: &Leg| l.foot - l.hem + l.fork;
    let drop = (y_fork - (c.y_hem - level)).max(LEAST_INSEAM);
    let longer = |share: f64| across(&leg(share, true)).powi(2) - across(&leg(share, false)).powi(2);
    while share < 0.6 && longer(share) > drop.powi(2) - (drop - BACK_LOWER.min(0.5 * drop)).powi(2) {
        share += 0.01;
    }
    let inseam = across(&leg(share, false)).hypot(drop);
    let y_hem = y_fork - drop;
    let widths = vec![(y_hem, c.leg_hem), (y_fork, 2.0 * hip + fork), (0.0, 4.0 * hip)];
    let piece = |back: bool, side: i8| {
        let mut leg = leg(share, back);
        leg.y_hem = y_hem;
        leg.y_fork = y_hem + (inseam.powi(2) - across(&leg).powi(2)).sqrt();
        let drawn = leg.outline();
        let outline = if (side < 0) != back { drawn.flipped() } else { drawn };
        Piece { part: if back { Part::LegBack } else { Part::LegFront }, side, outline, level, widths: widths.clone(), fan: None, notches: vec![("side", 0.5)] }
    };
    let pieces = vec![piece(false, 1), piece(false, -1), piece(true, 1), piece(true, -1)];
    let pair = |name: &'static str, edge: &'static str, a: usize, b: usize| seam(name, vec![whole(a, edge)], vec![whole(b, edge)], false);
    let seams = vec![
        pair("side left", "side", 0, 2),
        pair("side right", "side", 1, 3),
        pair("inseam left", "inseam", 0, 2),
        pair("inseam right", "inseam", 1, 3),
        pair("centre front", "rise", 0, 1),
        pair("centre back", "rise", 2, 3),
    ];
    c.y_hem = y_hem + level;
    (pieces, seams)
}
