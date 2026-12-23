use crate::{Cut, Neck, NeckLine};

use super::bodice::{front, NECK};
use super::outline::{Outline, Pen, P};
use super::{seam, whole, Crease, Form, Part, Piece, Seam, Span};

/// How wide the part of a shirt collar is that falls over its stand, and how far its points reach forward.
const FALL: f64 = 46.0;
const POINT: f64 = 16.0;

fn blank(part: Part, outline: Outline, level: f64, half: f64, high: f64) -> Piece {
    Piece { part, side: 0, outline, level, widths: vec![(0.0, half), (high, half)], fan: None, notches: vec![("bottom", 0.0), ("bottom", 0.5), ("bottom", 1.0)], creases: Vec::new(), pleat: None }
}

/// Sews a stand collar, a shirt collar or a hood to the neck edge and gives that edge in the order it lies there.
pub(crate) fn sew_on(c: &Cut, form: &dyn Form, n: &NeckLine, split: bool, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) -> Vec<Span> {
    match n.kind {
        Neck::Hood => {
            hood(c, form, split, level, pieces, seams);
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

/// A collar open at the centre front, its middle at the centre back: a band, or a band with a fall folded over it.
fn open_in_front(n: &NeckLine, split: bool, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) -> Vec<Span> {
    let at = pieces.len();
    let (fore, back) = (pieces[0].outline.length("neck_r"), pieces[1].outline.length("neck_r"));
    let half = fore + back;
    let falls = n.kind == Neck::Shirt;
    let high = if falls { n.collar + FALL } else { n.collar };
    let tip = if falls { POINT } else { -6.0 };
    let mut pen = Pen::at([-half, 0.0]).line("bottom_l", [-back, 0.0]).line("bottom", [back, 0.0]).line("bottom_r", [half, 0.0]);
    let turn = |x: f64| -> Vec<P> { if falls { vec![[x, n.collar], [x + x.signum() * tip, high]] } else { vec![[x + x.signum() * tip, high]] } };
    pen = pen.corners("end_r", &turn(half)).line("top", turn(-half)[usize::from(falls)]);
    let mut home: Vec<P> = turn(-half).into_iter().rev().skip(1).collect();
    home.push([-half, 0.0]);
    let outline = pen.corners("end_l", &home).done();
    let mut piece = blank(if falls { Part::ShirtCollar } else { Part::Collar }, outline, level, half, high);
    if falls {
        piece.creases.push(Crease { from: [-half, n.collar], to: [half, n.collar], inward: false });
    }
    pieces.push(piece);
    seams.push(seam("collar back", vec![whole(1, "neck_r"), whole(1, "neck_l")], vec![whole(at, "bottom")], false));
    seams.push(seam("collar front left", vec![front(split, true, NECK)], vec![whole(at, "bottom_l")], false));
    seams.push(seam("collar front right", vec![front(split, false, NECK)], vec![whole(at, "bottom_r")], false));
    vec![front(split, true, NECK), whole(1, "neck_l"), whole(1, "neck_r"), front(split, false, NECK)]
}

/// A hood of two halves joined over the head from the forehead to the nape.
fn hood(c: &Cut, form: &dyn Form, split: bool, level: f64, pieces: &mut Vec<Piece>, seams: &mut Vec<Seam>) {
    let b = form.body();
    let at = pieces.len();
    let (fore, back) = (pieces[0].outline.length("neck_r"), pieces[1].outline.length("neck_l"));
    let long = fore + back;
    let high = (b.height - b.y_shoulder) * 1.02 + 60.0;
    let deep = (0.43 * b.head).max(long * 0.96);
    let _ = c;
    // From the throat (x = 0) back to the nape; the crown is a quarter round.
    let nape = [long, 18.0];
    let r = 0.62 * deep;
    let k = 0.552 * r;
    let outline = Pen::at([0.0, 0.0])
        .curves("bottom_f", &[[[fore / 3.0, -10.0], [fore * 0.7, -8.0], [fore, 0.0]]])
        .curves("bottom_b", &[[[fore + back * 0.3, 4.0], [fore + back * 0.7, 12.0], nape]])
        .curves("crown", &[[[long - 12.0, 0.25 * high], [deep, 0.35 * high], [deep, high - r]], [[deep, high - r + k], [deep - r + k, high], [deep - r, high]], [[(deep - r) * 0.6, high], [(deep - r) * 0.3, high - 2.0], [6.0, high - 12.0]]])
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
