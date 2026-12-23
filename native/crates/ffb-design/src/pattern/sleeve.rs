use crate::Cut;

use super::outline::{bezier, length, mid, Outline, Pen, P};
use super::{bodice, gathered, seam, whole, Form, Part, Piece, Seam, Span};

const CAP_EASE: f64 = 1.02;
/// The least length of a sleeve under the arm, and the least height of its cap.
const UNDER: f64 = 25.0;
const LEAST_RISE: f64 = 50.0;

/// How far the top of a cap lies from its middle so that its front half is as much longer than its back half as the
/// front armhole is longer than the back one.
fn lean(half: f64, rise: f64, front: f64, back: f64) -> f64 {
    let (mut low, mut high) = (-0.35 * half, 0.35 * half);
    for _ in 0..40 {
        let m = 0.5 * (low + high);
        if cap_length(half + m, rise) * back < cap_length(half - m, rise) * front { low = m } else { high = m }
    }
    0.5 * (low + high)
}

/// Half a sleeve cap from the underarm up to the shoulder, for half a width and a height.
fn cap(half: f64, rise: f64) -> [P; 4] {
    [[0.0, 0.0], [0.30 * half, 0.10 * rise], [0.55 * half, 0.98 * rise], [half, rise]]
}

fn cap_length(half: f64, rise: f64) -> f64 {
    let p = cap(half, rise);
    length(&(0..=48).map(|k| bezier(p, f64::from(k) / 48.0)).collect::<Vec<_>>())
}

/// Sets a pair of sleeves into the armholes of pieces 0 and 1. The cap is as high as its edge needs to fill the
/// armhole with two percent to ease in; a sleeve shorter than that gets a lower and wider cap.
pub(crate) fn set_in(c: &mut Cut, form: &dyn Form, split: bool, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let cuff = c.cuff.filter(|_| !c.kind.has_legs());
    c.sleeve -= cuff.map_or(0.0, |x| x.deep);
    let (front, back) = bodice::armholes(pieces);
    let edge = 0.5 * (front + back) * CAP_EASE;
    c.sleeve_top = c.sleeve_top.min(0.96 * 2.0 * edge);
    let half = 0.5 * c.sleeve_top;
    let (mut low, mut high) = (0.0, 500.0);
    for _ in 0..50 {
        let m = 0.5 * (low + high);
        if cap_length(half, m) < edge { low = m } else { high = m }
    }
    let mut rise = 0.5 * (low + high);
    let mut half = half;
    let most = (c.sleeve - UNDER).max(LEAST_RISE);
    if rise > most {
        let (mut low, mut high) = (half, edge);
        for _ in 0..50 {
            let m = 0.5 * (low + high);
            if cap_length(m, most) < edge { low = m } else { high = m }
        }
        c.sleeve_hem += 2.0 * (0.5 * (low + high) - half);
        half = 0.5 * (low + high);
        c.sleeve_top = 2.0 * half;
        rise = most;
    }
    let below = (c.sleeve - rise).max(UNDER);
    c.sleeve = rise + below;
    let hem = 0.5 * c.sleeve_hem;
    let wide = hem > half + 5.0;
    let elbow = (wide && below > 180.0).then(|| [half * 0.98, -0.5 * below]);
    let foot_rise = if wide { let dx = hem - half; let l = if elbow.is_some() { 0.5 * below } else { below }; l - (l * l - dx.min(0.7 * l).powi(2)).sqrt() } else { 0.0 };
    let foot = [hem, foot_rise - below];
    let left = |p: P| [-p[0], p[1]];
    let mut pen = Pen::at(left(foot));
    pen = if foot_rise < 1.5 { pen.line("hem", foot) } else { pen.curves("hem", &bodice::hem_parts(hem, -below, foot_rise, 2.0 * foot_rise / hem)) };
    let mut up: Vec<P> = elbow.into_iter().collect();
    up.push([half, 0.0]);
    pen = pen.through("side_r", &up);
    let halves = |p: [P; 4]| {
        let (ab, bc, cd) = (mid(p[0], p[1], 0.5), mid(p[1], p[2], 0.5), mid(p[2], p[3], 0.5));
        let (x, y) = (mid(ab, bc, 0.5), mid(bc, cd, 0.5));
        [[ab, x, mid(x, y, 0.5)], [y, cd, p[3]]]
    };
    let top = lean(half, rise, front, back);
    let ahead = cap(half + top, rise).map(|p| [p[0] - half, p[1]]);
    let behind = cap(half - top, rise).map(|p| [half - p[0], p[1]]);
    let climb = halves(behind);
    let fall = halves([ahead[3], ahead[2], ahead[1], ahead[0]]);
    pen = pen.curves("cap_b", &climb).curves("cap_f", &fall);
    let mut down: Vec<P> = elbow.into_iter().map(left).collect();
    down.push(left(foot));
    let outline: Outline = pen.through("side_l", &down).done();
    let level = form.shoulder()[1] - rise;
    let mut widths = vec![(-below, hem), (0.0, half)];
    if let Some(e) = elbow {
        widths.insert(1, (e[1], e[0]));
    }
    let piece = |side: i8, outline: Outline| Piece { part: Part::Sleeve, side, outline, level, widths: widths.clone(), fan: None, notches: vec![("cap_b", 1.0), ("cap_b", 0.5)], creases: Vec::new(), pleat: None };
    let at = pieces.len();
    pieces.push(piece(1, outline.clone()));
    pieces.push(piece(-1, outline.flipped()));
    let sides: [(usize, [&'static str; 3], Span, &'static str); 2] = [
        (at, ["sleeve left", "armhole front left", "armhole back left"], bodice::front(split, true, bodice::ARMHOLE), "armhole_l"),
        (at + 1, ["sleeve right", "armhole front right", "armhole back right"], bodice::front(split, false, bodice::ARMHOLE), "armhole_r"),
    ];
    for (i, names, front, back) in sides {
        seams.push(seam(names[0], vec![whole(i, "side_l")], vec![whole(i, "side_r")], false));
        seams.push(seam(names[1], vec![whole(i, "cap_f")], vec![front], false));
        seams.push(seam(names[2], vec![whole(i, "cap_b")], vec![whole(1, back)], false));
    }
    let Some(band) = cuff else { return };
    c.sleeve += band.deep;
    let half = 0.5 * band.girth;
    for (side, sleeve, names) in [(1, at, ["cuff left", "cuff closure left"]), (-1, at + 1, ["cuff right", "cuff closure right"])] {
        let outline = Pen::at([-half, -band.deep]).line("hem", [half, -band.deep]).line("end_r", [half, 0.0]).line("top", [-half, 0.0]).line("end_l", [-half, -band.deep]).done();
        let outline = if side < 0 { outline.flipped() } else { outline };
        let i = pieces.len();
        pieces.push(Piece { part: Part::Cuff, side, outline, level: level - below, widths: vec![(-band.deep, half), (0.0, half)], fan: None, notches: vec![("top", 0.5)], creases: Vec::new(), pleat: None });
        seams.push(gathered(names[0], vec![whole(sleeve, "hem")], vec![whole(i, "top")], false));
        seams.push(seam(names[1], vec![whole(i, "end_l")], vec![whole(i, "end_r")], false));
    }
}
