use crate::{Cut, Kind};

use super::outline::{mid, Outline, Pen, P};
use super::bodice::{front_hem, front, SIDE};
use super::{gathered, part_of, seam, whole, Form, Part, Piece, Seam, FRONT_SHARE};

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
        creases: Vec::new(),
        pleat: None,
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
pub(crate) fn below_waist(c: &mut Cut, form: &dyn Form, split: bool, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let n = pieces.len();
    let fore = front_hem(split);
    let top = (fore.iter().map(|s| pieces[s.piece].outline.length(s.edge)).sum::<f64>() + pieces[1].outline.length("hem")) / 4.0;
    pieces.extend(skirt_pieces(c, form, form.body().y_waist, top));
    seams.extend(sides(n, n + 1, ["skirt side left", "skirt side right"]));
    for (name, upper, lower) in [("waist front", fore, n), ("waist back", vec![whole(1, "hem")], n + 1)] {
        seams.push(seam(name, vec![whole(lower, "top_r"), whole(lower, "top_l")], upper, true));
    }
}

/// Adds the legs of a jumpsuit under the waist of the bodice.
pub(crate) fn legs_below(c: &mut Cut, form: &dyn Form, split: bool, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let n = pieces.len();
    let hems = [front_hem(split).iter().map(|s| pieces[s.piece].outline.length(s.edge)).sum::<f64>(), pieces[1].outline.length("hem")];
    let (legs, joins) = legs(c, form, Some(hems.map(|h| 0.5 * h)));
    pieces.extend(legs);
    seams.extend(joins.into_iter().map(|s| {
        let on = |v: Vec<super::Span>| v.into_iter().map(|x| super::Span { piece: x.piece + n, ..x }).collect();
        Seam { a: on(s.a), b: on(s.b), ..s }
    }));
    // The hem of a piece across the middle has a joint there, and one half of it belongs to each leg.
    let half = |piece: usize, left: bool| if split && piece == 0 { front(true, left, ["hem", "hem"]) } else { part_of(piece, "hem", usize::from(left)) };
    let back = |left: bool| part_of(1, "hem", usize::from(!left));
    seams.push(seam("waist front left", vec![whole(n, "waist")], vec![half(0, true)], true));
    seams.push(seam("waist front right", vec![whole(n + 1, "waist")], vec![half(0, false)], true));
    seams.push(seam("waist back left", vec![whole(n + 2, "waist")], vec![back(true)], true));
    seams.push(seam("waist back right", vec![whole(n + 3, "waist")], vec![back(false)], true));
}

/// A stretchy band under the hem of a top, in the same number of pieces as the body.
pub(crate) fn hem_band(c: &Cut, form: &dyn Form, split: bool, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let Some(band) = c.band else { return };
    let _ = form;
    let half = 0.25 * band.girth;
    let level = c.y_hem + band.deep;
    let low = -band.deep;
    let at = pieces.len();
    let piece = |part: Part, side: i8, outline: Outline| Piece { part, side, outline, level, widths: vec![(low, half), (0.0, half)], fan: None, notches: Vec::new(), creases: Vec::new(), pleat: None };
    let full = || Pen::at([-half, low]).line("hem", [half, low]).line("side_r", [half, 0.0]).line("top", [-half, 0.0]).line("side_l", [-half, low]).done();
    let back = at + usize::from(split) + 1;
    if split {
        let left = Pen::at([0.0, low]).line("hem", [half, low]).line("side_r", [half, 0.0]).line("top", [0.0, 0.0]).line("front", [0.0, low]).done();
        pieces.push(piece(Part::BandFront, 1, left.clone()));
        pieces.push(piece(Part::BandFront, -1, left.flipped()));
        seams.push(gathered("band front left", vec![whole(0, "hem")], vec![whole(at, "top")], true));
        seams.push(gathered("band front right", vec![whole(2, "hem")], vec![whole(at + 1, "top")], true));
        seams.push(seam("band closing", vec![whole(at, "front")], vec![whole(at + 1, "front")], true));
        seams.push(seam("band side right", vec![whole(at + 1, "side_r")], vec![whole(back, "side_r")], true));
    } else {
        pieces.push(piece(Part::BandFront, 0, full()));
        seams.push(gathered("band front", vec![whole(0, "hem")], vec![whole(at, "top")], true));
        seams.push(seam("band side right", vec![whole(at, SIDE[1])], vec![whole(back, "side_r")], true));
    }
    pieces.push(piece(Part::BandBack, 0, full()));
    seams.push(gathered("band back", vec![whole(1, "hem")], vec![whole(back, "top")], true));
    seams.push(seam("band side left", vec![whole(at, "side_r")], vec![whole(back, "side_l")], true));
}

/// The height of the top of a waistband above the floor.
pub(crate) fn band_top(form: &dyn Form) -> f64 {
    form.body().y_waist + 0.5 * BAND
}

pub(crate) const BAND_DEEP: f64 = BAND;

/// Makes the waist long enough for the body at both edges of its band.
pub(crate) fn fit_band(c: &mut Cut, form: &dyn Form) {
    let y = band_top(form);
    c.waist = c.waist.max(form.around(y - BAND) + 8.0).max(form.around(y) + 8.0);
}

/// A straight band across the waist that closes at the centre back, its lower edge in three parts: the back at the
/// wearer's right, the front, and the back at the left.
pub(crate) fn waistband(c: &Cut, form: &dyn Form) -> Piece {
    let half = 0.5 * c.waist;
    let front = c.waist / 4.0 + FRONT_SHARE;
    let outline = Pen::at([-half, -BAND]).line("bottom_r", [-front, -BAND]).line("bottom", [front, -BAND]).line("bottom_l", [half, -BAND]).line("end_l", [half, 0.0]).line("top", [-half, 0.0]).line("end_r", [-half, -BAND]).done();
    Piece { part: Part::Waistband, side: 0, outline, level: band_top(form), widths: vec![(-BAND, half), (0.0, half)], fan: None, notches: vec![("bottom", 0.0), ("bottom", 0.5), ("bottom", 1.0)], creases: Vec::new(), pleat: None }
}

pub(crate) fn sew_waistband(front: usize, back: usize, band: usize) -> [Seam; 4] {
    [
        seam("waistband front", vec![whole(front, "top_r"), whole(front, "top_l")], vec![whole(band, "bottom")], true),
        seam("waistband back right", vec![whole(back, "top_r")], vec![whole(band, "bottom_r")], true),
        seam("waistband back left", vec![whole(back, "top_l")], vec![whole(band, "bottom_l")], true),
        seam("waistband closure", vec![whole(band, "end_l")], vec![whole(band, "end_r")], false),
    ]
}

/// A skirt hangs from a straight band across the waist, long enough for the body at both its edges.
pub(crate) fn skirt(c: &mut Cut, form: &dyn Form) -> (Vec<Piece>, Vec<Seam>) {
    fit_band(c, form);
    let mut pieces: Vec<Piece> = skirt_pieces(c, form, band_top(form) - BAND, c.waist / 4.0).into();
    pieces.push(waistband(c, form));
    let mut seams: Vec<Seam> = sides(0, 1, ["side left", "side right"]).into();
    seams.extend(sew_waistband(0, 1, 2));
    (pieces, seams)
}

/// The height share of each tier of a tiered skirt, from the waist down.
const TIERS: [f64; 3] = [0.36, 0.32, 0.32];

/// Three tiers under a waistband. Each tier is part of a ring, sewn along its inner edge to the hem of the one above,
/// so that it falls in waves without being gathered.
pub(crate) fn tiers(c: &mut Cut, form: &dyn Form) -> (Vec<Piece>, Vec<Seam>) {
    fit_band(c, form);
    let level = band_top(form) - BAND;
    let deep = level - c.y_hem;
    // How far the whole skirt opens is shared so that each tier turns a little more than the one above.
    let open = (c.hem - c.hip).max(0.0);
    let asked = (c.y_hem, c.hem);
    c.y_hem = level - TIERS[0] * deep;
    c.hem = c.girth_at_hem(form.body(), open * 0.3);
    let mut pieces: Vec<Piece> = skirt_pieces(c, form, level, c.waist / 4.0).into();
    let mut seams: Vec<Seam> = sides(0, 1, ["side left", "side right"]).into();
    for (k, names) in [(1, [["tier side left", "tier side right"], ["tier front", "tier back"]]), (2, [["low tier side left", "low tier side right"], ["low tier front", "low tier back"]])] {
        let (from, drop) = (c.y_hem, TIERS[k] * deep);
        let n = pieces.len();
        let above = [pieces[n - 2].outline.length("hem"), pieces[n - 1].outline.length("hem")];
        let top = (above[0] + above[1]) / 4.0;
        c.hem = 4.0 * top + open * 0.62 + 0.9 * drop;
        c.y_hem = from - drop;
        let shape = Skirt { depths: vec![[top, 0.0], [c.hem / 4.0, drop]], radius: Some((top * drop / (c.hem / 4.0 - top)).max(top / 1.5)) };
        for (part, share) in [(Part::TierFront, above[0]), (Part::TierBack, above[1])] {
            pieces.push(Piece { part, side: 0, outline: shape.outline(0.5 * share - top, None), level: from, widths: vec![(-drop, c.hem / 4.0), (0.0, top)], fan: shape.radius, notches: vec![("top_r", 1.0)], creases: Vec::new(), pleat: None });
        }
        seams.extend(sides(n, n + 1, names[0]));
        for (i, name) in names[1].iter().enumerate() {
            seams.push(seam(name, vec![whole(n + i, "top_r"), whole(n + i, "top_l")], vec![whole(n - 2 + i, "hem")], true));
        }
    }
    c.y_hem = asked.0;
    let band = pieces.len();
    pieces.push(waistband(c, form));
    seams.extend(sew_waistband(0, 1, band));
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
    let (mut pieces, mut seams) = legs(c, form, None);
    if c.kind != Kind::Joggers {
        return (pieces, seams);
    }
    let half = 0.5 * c.waist;
    let at = pieces.len();
    let quarter = 0.5 * half;
    // Drawn as long as the elastic it holds; the wider legs are gathered into it.
    let outline = Pen::at([-half, -BAND])
        .line("bottom_br", [-quarter, -BAND])
        .line("bottom_fr", [0.0, -BAND])
        .line("bottom_fl", [quarter, -BAND])
        .line("bottom_bl", [half, -BAND])
        .line("end_l", [half, 0.0])
        .line("top", [-half, 0.0])
        .line("end_r", [-half, -BAND])
        .done();
    let level = form.body().y_waist - 4.0 + BAND;
    pieces.push(Piece { part: Part::Waistband, side: 0, outline, level, widths: vec![(-BAND, half), (0.0, half)], fan: None, notches: vec![("bottom_fl", 0.0), ("bottom_fl", 1.0), ("bottom_fr", 0.0)], creases: Vec::new(), pleat: None });
    for (name, leg, edge) in [("waistband front left", 0, "bottom_fl"), ("waistband front right", 1, "bottom_fr"), ("waistband back left", 2, "bottom_bl"), ("waistband back right", 3, "bottom_br")] {
        seams.push(gathered(name, vec![whole(leg, "waist")], vec![whole(at, edge)], true));
    }
    seams.push(seam("waistband closure", vec![whole(at, "end_l")], vec![whole(at, "end_r")], false));
    let Some(cuff) = c.cuff else { return (pieces, seams) };
    let wide = 0.5 * cuff.girth;
    let low = pieces[0].outline.trace("hem")[0][1];
    for (side, front, back, names) in [(1, 0, 2, ["ankle left", "ankle closure left"]), (-1, 1, 3, ["ankle right", "ankle closure right"])] {
        let outline = Pen::at([-wide, -cuff.deep]).line("hem", [wide, -cuff.deep]).line("end_r", [wide, 0.0]).line("top_b", [0.0, 0.0]).line("top_f", [-wide, 0.0]).line("end_l", [-wide, -cuff.deep]).done();
        let outline = if side < 0 { outline.flipped() } else { outline };
        let i = pieces.len();
        pieces.push(Piece { part: Part::LegCuff, side, outline, level: pieces[0].level + low, widths: vec![(-cuff.deep, wide), (0.0, wide)], fan: None, notches: vec![("top_b", 1.0)], creases: Vec::new(), pleat: None });
        let (a, b) = if side > 0 { (vec![whole(front, "hem"), whole(back, "hem")], vec![whole(i, "top_b"), whole(i, "top_f")]) } else { (vec![whole(back, "hem"), whole(front, "hem")], vec![whole(i, "top_f"), whole(i, "top_b")]) };
        seams.push(gathered(names[0], a, b, false));
        seams.push(seam(names[1], vec![whole(i, "end_l")], vec![whole(i, "end_r")], false));
    }
    c.y_hem -= cuff.deep;
    (pieces, seams)
}

/// The four leg pieces. `waists` gives half the front and half the back edge they are sewn to, when it is not a band.
fn legs(c: &mut Cut, form: &dyn Form, waists: Option<[f64; 2]>) -> (Vec<Piece>, Vec<Seam>) {
    let b = form.body();
    let level = if waists.is_some() { b.y_waist } else { b.y_waist - 4.0 };
    let cuff = c.cuff.map_or(0.0, |x| if c.kind == Kind::Joggers { x.deep } else { 0.0 });
    let floor = c.y_hem + cuff;
    let hip = c.hip / 4.0;
    let fork = (c.thigh - 2.0 * hip).clamp(0.09 * b.hip, 0.24 * b.hip);
    // A garment that hangs from the shoulders needs more length to bend and sit in.
    let y_fork = b.y_crotch - crotch_room(c, b.hip) - if waists.is_some() { 18.0 } else { 0.0 } - level;
    let mut share = 0.34;
    let leg = |share: f64, back: bool| Leg {
        waist: waists.map_or(c.waist_cut / 4.0, |w| w[usize::from(back)]),
        hip,
        fork: fork * if back { 1.0 - share } else { share },
        raise: if back && waists.is_none() { BACK_RISE } else { 0.0 },
        y_hip: (b.y_hip - level).min(-80.0),
        y_fork,
        y_side: y_fork,
        y_hem: floor - level,
        hem: 0.5 * c.leg_hem + if back { 8.0 } else { -8.0 },
        foot: 0.5 * hip - 0.25 * fork + 0.25 * c.leg_hem,
    };
    let across = |l: &Leg| l.foot - l.hem + l.fork;
    let drop = (y_fork - (floor - level)).max(LEAST_INSEAM);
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
        Piece { part: if back { Part::LegBack } else { Part::LegFront }, side, outline, level, widths: widths.clone(), fan: None, notches: vec![("side", 0.5)], creases: Vec::new(), pleat: None }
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
