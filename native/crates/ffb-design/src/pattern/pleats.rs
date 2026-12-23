use crate::Cut;

use super::lower::{band_top, fit_band, waistband, BAND_DEEP};
use super::outline::{Outline, Pen, P};
use super::{part_of, seam, whole, Crease, Form, Part, Piece, Seam, Span, FRONT_SHARE};

/// How wide a pleat shows, from small to large.
const SHOWN: [f64; 2] = [24.0, 58.0];

/// A piece of knife pleats: each shows its width and hides twice that, so the cloth is three times as wide.
fn piece(part: Part, count: usize, shown: f64, level: f64, drop: f64, worn: Vec<(f64, f64)>) -> Piece {
    let wide = 3.0 * shown * count as f64;
    let half = 0.5 * wide;
    let folds = 3 * count;
    let top: Vec<P> = (1..=folds).map(|k| [half - shown * k as f64, 0.0]).collect();
    let hem: Vec<P> = (1..=folds).map(|k| [-half + shown * k as f64, -drop]).collect();
    let outline: Outline = Pen::at([-half, -drop]).corners("hem", &hem).line("side_r", [half, 0.0]).corners("top", &top).line("side_l", [-half, -drop]).done();
    let creases = (0..count)
        .flat_map(|k| {
            let x = -half + 3.0 * shown * k as f64;
            [(x + shown, false), (x + 2.0 * shown, true)].map(|(x, inward)| Crease { from: [x, 0.0], to: [x, -drop], inward })
        })
        .collect();
    Piece { part, side: 0, outline, level, widths: worn, fan: None, notches: Vec::new(), creases, pleat: Some(shown) }
}

/// One part of a waistband edge cut into as many equal segments as pleats meet it.
fn segments(outline: &mut Outline, name: &str, count: usize) {
    let Some(at) = outline.edges.iter().position(|e| e.name == name) else { return };
    let first = outline.edges[at].first;
    let (a, b) = (outline.nodes[first].p, outline.nodes[(first + 1) % outline.nodes.len()].p);
    for k in 1..count {
        let t = k as f64 / count as f64;
        outline.nodes.insert(first + k, super::Node { p: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], h_in: None, h_out: None, smooth: false });
    }
    outline.edges[at].count = count;
    outline.edges.iter_mut().skip(at + 1).for_each(|e| e.first += count - 1);
}

/// A skirt of knife pleats all round, hung from a straight band. `size` from 0 to 1 says how wide the pleats are.
pub(crate) fn skirt(c: &mut Cut, form: &dyn Form, size: f64) -> (Vec<Piece>, Vec<Seam>) {
    fit_band(c, form);
    let b = form.body();
    let level = band_top(form) - BAND_DEEP;
    let drop = level - c.y_hem;
    let wish = SHOWN[0] + (SHOWN[1] - SHOWN[0]) * size;
    let count = 2 * ((c.waist / 4.0 / wish).round().max(2.0) as usize);
    let mut pieces: Vec<Piece> = Vec::new();
    for (part, share) in [(Part::SkirtFront, FRONT_SHARE), (Part::SkirtBack, -FRONT_SHARE)] {
        let half = c.waist / 4.0 + share;
        let hip = (level - b.y_hip).clamp(1.0, drop - 1.0);
        let open = (0.25 * form.around(b.y_hip) + 12.0).max(half);
        pieces.push(piece(part, count, 2.0 * half / count as f64, level, drop, vec![(-drop, open * 1.04), (-hip, open), (0.0, half)]));
    }
    let mut band = waistband(c, form);
    segments(&mut band.outline, "bottom_r", count / 2);
    segments(&mut band.outline, "bottom", count);
    segments(&mut band.outline, "bottom_l", count / 2);
    pieces.push(band);
    let mut seams = vec![
        seam("side left", vec![whole(0, "side_r")], vec![whole(1, "side_l")], true),
        seam("side right", vec![whole(0, "side_l")], vec![whole(1, "side_r")], true),
    ];
    for piece in 0..2 {
        // The upper edge runs from right to left; of each pleat it meets the inner fold first and what shows last.
        for k in 0..count {
            let [inner, under, shown] = [0, 1, 2].map(|j| part_of(piece, "top", 3 * (count - 1 - k) + j));
            let on: Span = match (piece, k < count / 2) {
                (0, _) => part_of(2, "bottom", k),
                (_, true) => part_of(2, "bottom_l", k),
                (_, false) => part_of(2, "bottom_r", k - count / 2),
            };
            seams.push(seam("pleat on the band", vec![shown.clone()], vec![on], true));
            seams.push(seam("pleat fold", vec![shown], vec![under.clone()], false));
            seams.push(seam("pleat inside", vec![under], vec![inner], false));
        }
    }
    seams.push(seam("waistband closure", vec![whole(2, "end_l")], vec![whole(2, "end_r")], false));
    c.hem = pieces[..2].iter().map(|p| p.outline.length("hem")).sum();
    (pieces, seams)
}
