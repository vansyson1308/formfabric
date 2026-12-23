use crate::{Cut, Kind, Neck, NeckLine};

use super::outline::{bezier, length, mid, Outline, Pen, P};
use super::{lower, seam, sleeve, whole, Form, Part, Piece, Seam, FRONT_SHARE};

/// The heights of a bodice from its underarm line, and how far to the side its corners are.
#[derive(Clone)]
struct Frame {
    y0: f64,
    tip: P,
    neck: P,
    scoop: f64,
    low: f64,
    /// What the front reaches higher than the back, halved, at the neck and at the shoulder tip.
    balance: [f64; 2],
}

impl Frame {
    /// The frame of the front or the back piece: the front reaches higher at the neck, and the shoulder tips move so
    /// that both shoulder seams stay equally long.
    fn facing(&self, back: bool) -> Frame {
        let sign = if back { -1.0 } else { 1.0 };
        let (dx, dy) = (self.tip[0] - self.neck[0], self.neck[1] - self.tip[1]);
        let [neck, tip] = self.balance;
        let half = dx.hypot(dy);
        let rise = dy + sign * (neck - tip);
        let across = (half * half - rise * rise).max(0.0).sqrt();
        Frame { neck: [self.neck[0], self.neck[1] + sign * neck], tip: [self.neck[0] + across, self.tip[1] + sign * tip], ..self.clone() }
    }
}

fn armhole(f: &Frame, side: P) -> [P; 4] {
    let dx = side[0] - f.tip[0];
    [f.tip, [f.tip[0] - f.scoop, f.tip[1] * 0.6], [f.tip[0] + 0.5 * dx, side[1] + f.low * f.tip[1]], side]
}

fn arm_length(f: &Frame, half: f64) -> f64 {
    let p = armhole(f, [half, 0.0]);
    length(&(0..=48).map(|k| bezier(p, f64::from(k) / 48.0)).collect::<Vec<_>>())
}

/// Lowers the underarm until the armhole is as long as the arm and its sleeve need.
fn frame(c: &Cut, form: &dyn Form, n: &NeckLine) -> Frame {
    let b = form.body();
    let (tip, base) = (form.shoulder(), form.neck());
    let bare = c.sleeve <= 0.0;
    let tip_x = if bare { (tip[0] - 22.0).max(n.half_width + 40.0).min(tip[0]) } else { tip[0] };
    let line = |x: f64| base[1] + (tip[1] - base[1]) * ((x - base[0]) / (tip[0] - base[0]).max(1.0)).min(1.0);
    let need = form.armhole().max(c.sleeve_top / 1.76);
    let floor = (b.y_waist + 60.0).max(c.y_hem + 25.0);
    let mut drop = 12.0;
    loop {
        let y0 = form.underarm() - drop;
        let up = |x: f64| form.up(y0, line(x), form.out(line(x), x));
        let f = Frame { y0, tip: [form.out(line(tip_x), tip_x), up(tip_x)], neck: [n.half_width, up(n.half_width)], scoop: if bare { 14.0 } else { 4.0 }, low: if bare { 0.16 } else { 0.10 }, balance: [n.half_width, tip_x].map(|x| form.balance(y0, line(x), x)) };
        if drop > 140.0 || y0 - 3.0 < floor || arm_length(&f, c.bust / 4.0) >= need {
            return f;
        }
        drop += 3.0;
    }
}

/// Moves the end of a slit to a corner of the side line when it would come too close beside one.
pub(crate) fn meet(slit: f64, line: &[P]) -> f64 {
    let inner = line.get(1..line.len() - 1).unwrap_or_default();
    inner.iter().map(|p| p[1]).filter(|y| (y - slit).abs() < 25.0).min_by(|a, b| (a - slit).abs().total_cmp(&(b - slit).abs())).unwrap_or(slit)
}

/// The most room the cloth keeps between the heights where its girth is given.
pub(crate) const ROOM: f64 = 30.0;

/// Adds points to a side line, drawn smooth from high to low, until the curve itself clears the body everywhere.
/// `need` is the least half width at a height.
pub(crate) fn clear(mut line: Vec<P>, need: &dyn Fn(f64) -> f64) -> Vec<P> {
    const APART: f64 = 28.0;
    for _ in 0..12 {
        let drawn = Pen::at(line[0]).through("side", &line[1..]).done().trace("side");
        let short = drawn
            .iter()
            .filter(|q| line.iter().all(|p| (p[1] - q[1]).abs() > APART))
            .map(|q| [need(q[1]), q[1], need(q[1]) - q[0]])
            .filter(|q| q[2] > 1.0)
            .max_by(|a, b| a[2].total_cmp(&b[2]));
        let Some([x, y, _]) = short else { break };
        let at = line.iter().position(|p| p[1] < y).unwrap_or(line.len());
        line.insert(at, [x, y]);
    }
    line
}

/// Half widths from the underarm line down to `y_end`, as (height from the line, half width), from high to low.
/// Between the waist and the hip or the bust the cloth keeps the room it has at those lines, also where it ends there.
pub(crate) fn side_line(c: &Cut, form: &dyn Form, y0: f64, y_end: f64) -> Vec<P> {
    let b = form.body();
    let mut table = vec![(b.y_hip, c.hip), (b.y_waist, c.waist), (y0, c.bust)];
    table.retain(|p| p.0 > y_end && p.0 <= y0);
    table.insert(0, (y_end, if y_end > c.y_hem + 1.0 { c.waist } else { c.hem }));
    let half = |y: f64| crate::cut::along(&table, y) / 4.0;
    let mut marks = vec![y0];
    marks.extend([b.y_waist, b.y_hip].into_iter().filter(|y| *y < y0 - 40.0 && *y > y_end + 25.0));
    marks.push(y_end);
    let mut spare: Vec<(f64, f64)> = marks.iter().rev().map(|y| (*y, 4.0 * half(*y) - form.around(*y))).collect();
    if y_end > b.y_hip {
        spare[0].1 = spare[0].1.max(spare[1].1.min(ROOM));
    }
    let need = |t: f64| {
        let y = t + y0;
        if y < b.y_hip - 1.0 { 0.0 } else { (form.around(y) + crate::cut::along(&spare, y).min(ROOM)) / 4.0 }
    };
    clear(marks.iter().map(|y| [half(*y).max(if *y == y_end { need(y_end - y0) } else { 0.0 }), y - y0]).collect(), &need)
}

/// The hem from one side to the other: level when the sides hang straight, bowed when they flare so that every
/// thread down the piece has the same length.
pub(crate) fn hem_rise(side: &[P]) -> f64 {
    let n = side.len();
    let (dx, drop) = ((side[n - 1][0] - side[n - 2][0]).abs(), side[n - 2][1] - side[n - 1][1]);
    if dx < 0.02 * drop { 0.0 } else { drop - (drop * drop - dx.min(0.8 * drop).powi(2)).sqrt() }
}

pub(crate) fn hem_parts(w: f64, y: f64, rise: f64, lean: f64) -> [[P; 3]; 2] {
    let k = 0.36 * w;
    let l = lean.hypot(1.0);
    [[[-w + k / l, y + rise - k * lean / l], [-0.36 * w, y], [0.0, y]], [[0.36 * w, y], [w - k / l, y + rise - k * lean / l], [w, y + rise]]]
}

struct Sides {
    line: Vec<P>,
    slit: Option<f64>,
}

fn bodice(f: &Frame, s: &Sides, n: &NeckLine, back: bool) -> Outline {
    let f = &f.facing(back);
    let sgn = if back { -FRONT_SHARE } else { FRONT_SHARE };
    let side: Vec<P> = s.line.iter().map(|p| [p[0] + sgn, p[1]]).collect();
    let end = side[side.len() - 1];
    let rise = hem_rise(&side).min(s.slit.map_or(f64::MAX, |y| 0.4 * (y - end[1])));
    let foot = [end[0], end[1] + rise];
    let mut up: Vec<P> = side[..side.len() - 1].iter().rev().copied().collect();
    let mut gap = None;
    if let Some(y) = s.slit {
        let k = side.iter().rposition(|p| p[1] > y + 1.0).unwrap_or(0);
        let (a, b) = (side[k], side[k + 1]);
        let top = mid(a, b, ((a[1] - y) / (a[1] - b[1]).max(1e-9)).clamp(0.0, 1.0));
        up.retain(|p| p[1] > y + 25.0);
        gap = Some((top, side[k + 1..side.len() - 1].iter().rev().filter(|p| p[1] < y - 25.0).copied().collect::<Vec<P>>()));
    }
    let left = |p: P| [-p[0], p[1]];
    let mut pen = Pen::at(left(foot));
    pen = if rise < 1.5 {
        pen.line("hem", foot)
    } else {
        let lean = 2.0 * rise / end[0];
        pen.curves("hem", &hem_parts(end[0], end[1], rise, lean))
    };
    if let Some((top, below)) = &gap {
        let mut run = below.clone();
        run.push(*top);
        pen = pen.through("slit_r", &run);
    }
    pen = pen.through("side_r", &up);
    let arm = armhole(f, side[0]);
    let split = |p: [P; 4]| {
        let (ab, bc, cd) = (mid(p[0], p[1], 0.5), mid(p[1], p[2], 0.5), mid(p[2], p[3], 0.5));
        let (x, y) = (mid(ab, bc, 0.5), mid(bc, cd, 0.5));
        let m = mid(x, y, 0.5);
        [[ab, x, m], [y, cd, p[3]]]
    };
    let climb = split([arm[3], arm[2], arm[1], arm[0]]);
    pen = pen.curves("armhole_r", &climb).line("shoulder_r", f.neck);
    pen = neck(pen, f.neck, n, back);
    let fall = split([left(arm[0]), left(arm[1]), left(arm[2]), left(arm[3])]);
    pen = pen.line("shoulder_l", left(f.tip)).curves("armhole_l", &fall);
    let mut down: Vec<P> = up.iter().rev().skip(1).map(|p| left(*p)).collect();
    match &gap {
        Some((top, below)) => {
            down.push(left(*top));
            let mut run: Vec<P> = below.iter().rev().map(|p| left(*p)).collect();
            run.push(left(foot));
            pen = pen.through("side_l", &down).through("slit_l", &run);
        }
        None => {
            down.push(left(foot));
            pen = pen.through("side_l", &down);
        }
    }
    pen.done()
}

fn neck(pen: Pen, from: P, n: &NeckLine, back: bool) -> Pen {
    const ROUND: f64 = 0.552;
    let (w, y) = (from[0], from[1]);
    let drop = if back { n.back_drop } else { n.front_drop };
    let base = [0.0, y - drop];
    match n.kind {
        Neck::V if !back => pen.line("neck_r", base).line("neck_l", [-w, y]),
        Neck::Square if !back => pen.corners("neck_r", &[[w, y - drop], base]).corners("neck_l", &[[-w, y - drop], [-w, y]]),
        _ => pen
            .curves("neck_r", &[[[w, y - ROUND * drop], [ROUND * w, y - drop], base]])
            .curves("neck_l", &[[[-ROUND * w, y - drop], [-w, y - ROUND * drop], [-w, y]]]),
    }
}

/// Whether the skirt of a dress flares too much for a side seam alone and is cut apart at the waist.
fn needs_waist_seam(c: &Cut, y_waist: f64, y_hip: f64) -> bool {
    c.kind == Kind::Dress && c.y_hem < y_hip - 60.0 && y_waist > c.y_hem && (c.hem - c.hip) / 4.0 > 0.3 * (y_hip - c.y_hem)
}

pub(crate) fn draw(c: &mut Cut, form: &dyn Form, fit: f64) -> (Vec<Piece>, Vec<Seam>) {
    let b = form.body();
    let n = c.neck.clone().unwrap_or(NeckLine { kind: Neck::Round, half_width: 70.0, front_drop: 80.0, back_drop: 20.0, edge: 0.0, collar: 0.0 });
    let f = frame(c, form, &n);
    let apart = needs_waist_seam(c, b.y_waist, b.y_hip);
    let y_end = if apart { b.y_waist } else { c.y_hem };
    let line = side_line(c, form, f.y0, y_end);
    if !apart {
        c.hem = 4.0 * line[line.len() - 1][0];
    }
    let slit = (!apart && c.y_slit > c.y_hem + 20.0).then(|| meet(c.y_slit - f.y0, &line));
    if let Some(y) = slit {
        c.y_slit = y + f.y0;
    }
    let widths: Vec<(f64, f64)> = line.iter().rev().map(|p| (p[1], p[0])).collect();
    let sides = Sides { line, slit };
    let piece = |part: Part| Piece {
        part,
        side: 0,
        outline: bodice(&f, &sides, &n, part.is_back()),
        level: f.y0,
        widths: widths.clone(),
        fan: None,
        notches: if part.is_back() { vec![("armhole_l", 0.5), ("armhole_r", 0.5), ("neck_r", 1.0)] } else { vec![("neck_r", 1.0)] },
    };
    let mut pieces = vec![piece(Part::Front), piece(Part::Back)];
    let mut seams = vec![
        seam("side left", vec![whole(0, "side_r")], vec![whole(1, "side_l")], true),
        seam("side right", vec![whole(0, "side_l")], vec![whole(1, "side_r")], true),
        seam("shoulder left", vec![whole(0, "shoulder_r")], vec![whole(1, "shoulder_l")], true),
        seam("shoulder right", vec![whole(0, "shoulder_l")], vec![whole(1, "shoulder_r")], true),
    ];
    if apart {
        lower::below_waist(c, form, &mut pieces, &mut seams);
    }
    if c.sleeve > 0.0 {
        sleeve::set_in(c, form, fit, &mut pieces, &mut seams);
    }
    if n.collar > 0.0 {
        collar(n.collar, f.neck[1] + f.y0, &mut pieces, &mut seams);
    }
    (pieces, seams)
}

/// A straight stand collar open at the centre back, its middle at the centre front.
fn collar(height: f64, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let at = pieces.len();
    let edge = |i: usize| pieces[i].outline.length("neck_r");
    let (front, back) = (edge(0), edge(1));
    let half = front + back;
    let outline = Pen::at([-half, 0.0]).line("bottom_r", [-front, 0.0]).line("bottom", [front, 0.0]).line("bottom_l", [half, 0.0]).line("end_l", [half, height]).line("top", [-half, height]).line("end_r", [-half, 0.0]).done();
    pieces.push(Piece { part: Part::Collar, side: 0, outline, level, widths: vec![(0.0, half), (height, half)], fan: None, notches: vec![("bottom", 0.0), ("bottom", 0.5), ("bottom", 1.0)] });
    seams.push(seam("collar front", vec![whole(0, "neck_r"), whole(0, "neck_l")], vec![whole(at, "bottom")], false));
    seams.push(seam("collar back right", vec![whole(1, "neck_r")], vec![whole(at, "bottom_r")], false));
    seams.push(seam("collar back left", vec![whole(1, "neck_l")], vec![whole(at, "bottom_l")], false));
    seams.push(seam("collar closure", vec![whole(at, "end_l")], vec![whole(at, "end_r")], false));
}

/// The two halves of an armhole: front piece edge, back piece edge, for the wearer's left.
pub(crate) fn armholes(pieces: &[Piece]) -> (f64, f64) {
    (pieces[0].outline.length("armhole_r"), pieces[1].outline.length("armhole_l"))
}

