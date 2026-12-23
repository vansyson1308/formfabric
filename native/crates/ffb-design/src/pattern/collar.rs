use crate::{Neck, NeckLine};

use super::bodice::{front, NECK};
use super::outline::{Outline, Pen, P};
use super::{seam, whole, Form, Part, Piece, Seam, Span};

/// How wide the part of a shirt collar is that falls over its stand, and how far its points reach forward.
const FALL: f64 = 42.0;
const POINT: f64 = 8.0;
/// How much deeper it is at its points, and how far it leans out for each millimetre down.
const DROP: f64 = 20.0;
const SLANT: f64 = 0.24;

/// How far the edge of a hood leans back at the top, so that it ends over the forehead and not over the eyes.
const BROW: f64 = 32.0;

fn blank(part: Part, outline: Outline, level: f64, half: f64, high: f64) -> Piece {
    Piece { part, side: 0, outline, level, widths: vec![(0.0, half), (high, half)], fan: None, notches: vec![("bottom", 0.0), ("bottom", 0.5), ("bottom", 1.0)], creases: Vec::new(), pleat: None }
}

/// Sews a stand collar, a shirt collar or a hood to the neck edge and gives that edge in the order it lies there.
pub(crate) fn sew_on(form: &dyn Form, n: &NeckLine, split: bool, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) -> Vec<Span> {
    match n.kind {
        Neck::Hood => {
            hood(form, split, level, pieces, seams);
            Vec::new()
        }
        Neck::Stand if !split => stand_open_behind(n.collar, level, pieces, seams),
        Neck::Stand | Neck::Shirt => open_in_front(n, split, level, pieces, seams),
        _ => Vec::new(),
    }
}

/// A straight stand collar open at the centre back, its middle at the centre front.
fn stand_open_behind(height: f64, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) -> Vec<Span> {
    let at = pieces.len();
    let edge = |i: usize| pieces[i].outline.length("neck_r");
    let (front, back) = (edge(0), edge(1));
    let half = front + back;
    let outline = Pen::at([-half, 0.0]).line("bottom_r", [-front, 0.0]).line("bottom", [front, 0.0]).line("bottom_l", [half, 0.0]).line("end_l", [half, height]).line("top", [-half, height]).line("end_r", [-half, 0.0]).done();
    pieces.push(blank(Part::Collar, outline, level, half, height));
    seams.push(seam("collar front", vec![whole(0, "neck_r"), whole(0, "neck_l")], vec![whole(at, "bottom")], false));
    seams.push(seam("collar back right", vec![whole(1, "neck_r")], vec![whole(at, "bottom_r")], false));
    seams.push(seam("collar back left", vec![whole(1, "neck_l")], vec![whole(at, "bottom_l")], false));
    seams.push(seam("collar closure", vec![whole(at, "end_l")], vec![whole(at, "end_r")], false));
    vec![whole(1, "neck_r"), whole(0, "neck_l"), whole(0, "neck_r"), whole(1, "neck_l")]
}

/// A collar open at the centre front, its middle at the centre back: a band, and for a shirt a fall sewn to its top.
fn open_in_front(n: &NeckLine, split: bool, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) -> Vec<Span> {
    let at = pieces.len();
    let (fore, back) = (pieces[0].outline.length("neck_r"), pieces[1].outline.length("neck_r"));
    let (half, high) = (fore + back, n.collar);
    let end = half - 5.0;
    let outline = Pen::at([-half, 0.0]).line("bottom_l", [-back, 0.0]).line("bottom", [back, 0.0]).line("bottom_r", [half, 0.0]).line("end_r", [end, high]).line("top", [-end, high]).line("end_l", [-half, 0.0]).done();
    pieces.push(blank(Part::Collar, outline, level, half, high));
    seams.push(seam("collar back", vec![whole(1, "neck_r"), whole(1, "neck_l")], vec![whole(at, "bottom")], false));
    seams.push(seam("collar front left", vec![front(split, true, NECK)], vec![whole(at, "bottom_l")], false));
    seams.push(seam("collar front right", vec![front(split, false, NECK)], vec![whole(at, "bottom_r")], false));
    if n.kind == Neck::Shirt {
        pieces.push(fall(end, level + high));
        seams.push(Seam { turned: true, ..seam("collar fall", vec![whole(at, "top")], vec![whole(at + 1, "bottom")], false) });
    }
    vec![front(split, true, NECK), whole(1, "neck_l"), whole(1, "neck_r"), front(split, false, NECK)]
}

/// The part of a shirt collar that is turned over its stand: part of a ring, so that its outer edge has room to lie on
/// the shoulders, and deeper towards its points.
fn fall(half: f64, level: f64) -> Piece {
    // The outer edge is this much longer for each millimetre it lies further out.
    let open = std::f64::consts::TAU * SLANT;
    let r = 2.0 * half / open;
    let dot = |along: f64, deep: f64| {
        let turn = along / r;
        [(r + deep) * turn.sin(), (r + deep) * turn.cos() - r]
    };
    let arc = |from: f64, to: f64| -> [P; 3] {
        let turn = (to - from) / r;
        let pull = 4.0 / 3.0 * (turn / 4.0).tan() * r;
        let ([p, q], [a, b]) = ([dot(from, 0.0), dot(to, 0.0)], [from / r, to / r]);
        [[p[0] + pull * a.cos(), p[1] - pull * a.sin()], [q[0] - pull * b.cos(), q[1] + pull * b.sin()], q]
    };
    let (right, left) = (dot(half + POINT, FALL + DROP), dot(-half - POINT, FALL + DROP));
    let behind = dot(0.0, FALL);
    let outline = Pen::at(dot(-half, 0.0))
        .curves("bottom", &[arc(-half, 0.0), arc(0.0, half)])
        .line("end_r", right)
        .curves("top", &[[dot(0.66 * half, FALL + 0.35 * DROP), [0.3 * half, behind[1]], behind], [[-0.3 * half, behind[1]], dot(-0.66 * half, FALL + 0.35 * DROP), left]])
        .line("end_l", dot(-half, 0.0))
        .done();
    Piece { fan: Some(-r), notches: vec![("bottom", 0.5)], ..blank(Part::ShirtCollar, outline, level, half, FALL) }
}

/// A hood of two halves joined over the head from the forehead to the nape.
fn hood(form: &dyn Form, split: bool, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let b = form.body();
    let at = pieces.len();
    let (fore, back) = (pieces[0].outline.length("neck_r"), pieces[1].outline.length("neck_l"));
    let long = fore + back;
    let high = (b.height - b.y_shoulder) * 1.02 + 45.0;
    let deep = (0.43 * b.head).max(long * 0.96);
    // From the throat (x = 0) back to the nape; the crown is a quarter round. The lower edge bends, so it is drawn a
    // little shorter than the neck it is sewn to.
    let lower = |f: f64, k: f64| Pen::at([0.0, 0.0]).curves("bottom_f", &[[[f / 3.0, -10.0], [f * 0.7, -8.0], [f, 0.0]]]).curves("bottom_b", &[[[f + k * 0.3, 4.0], [f + k * 0.7, 12.0], [f + k, 18.0]]]);
    let (mut f, mut k) = (fore, back);
    for _ in 0..4 {
        let drawn = lower(f, k).done();
        f *= fore / drawn.length("bottom_f");
        k *= back / drawn.length("bottom_b");
    }
    let long = f + k;
    let r = 0.62 * deep;
    let bend = 0.552 * r;
    let outline = lower(f, k)
        .curves("crown", &[[[long - 12.0, 0.25 * high], [deep, 0.35 * high], [deep, high - r]], [[deep, high - r + bend], [deep - r + bend, high], [deep - r, high]], [[(deep - r) * 0.6, high], [(deep - r) * 0.3 + 0.7 * BROW, high - 2.0], [BROW, high - 12.0]]])
        .line("face", [0.0, 0.0])
        .done();
    let piece = |side: i8, outline: Outline| Piece { part: Part::Hood, side, outline, level, widths: vec![(0.0, long), (high, deep)], fan: None, notches: vec![("bottom_f", 1.0)], creases: Vec::new(), pleat: None };
    // Seen from outside, the throat of the wearer's left half is on the left.
    pieces.push(piece(1, outline.clone()));
    pieces.push(piece(-1, outline.flipped()));
    seams.push(seam("hood crown", vec![whole(at, "crown")], vec![whole(at + 1, "crown")], false));
    for (i, left, names, behind) in [(at, true, ["hood front left", "hood back left"], "neck_l"), (at + 1, false, ["hood front right", "hood back right"], "neck_r")] {
        seams.push(seam(names[0], vec![front(split, left, NECK)], vec![whole(i, "bottom_f")], false));
        seams.push(seam(names[1], vec![whole(1, behind)], vec![whole(i, "bottom_b")], false));
    }
}
