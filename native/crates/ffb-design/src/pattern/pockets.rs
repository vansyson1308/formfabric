use crate::Kind;

use super::outline::{Outline, Pen, P};
use super::{Part, Patch, Piece};

/// A pocket cut as a plain square with its lower corners taken off.
fn patch(wide: f64, high: f64) -> Outline {
    let (h, c) = (0.5 * wide, 0.14 * wide);
    Pen::at([-h + c, 0.0]).line("base", [h - c, 0.0]).corners("side_r", &[[h, c], [h, high]]).line("top", [-h, high]).corners("side_l", &[[-h, c], [-h + c, 0.0]]).done()
}

/// The pocket across the front of a hoodie, open along its two slanted sides.
fn kangaroo(wide: f64, high: f64) -> Outline {
    let (low, top, step) = (0.5 * wide, 0.31 * wide, 0.36 * high);
    Pen::at([-low, 0.0]).line("base", [low, 0.0]).line("side_r", [low, step]).line("mouth_r", [top, high]).line("top", [-top, high]).line("mouth_l", [-low, step]).line("side_l", [-low, 0.0]).done()
}

fn piece(side: i8, outline: Outline, level: f64, high: f64, wide: f64) -> Piece {
    Piece { part: Part::Pocket, side, outline, level, widths: vec![(0.0, 0.5 * wide), (high, 0.5 * wide)], fan: None, notches: Vec::new(), creases: Vec::new(), pleat: None }
}

/// The patch pockets a kind of garment has, as large as the front they lie on allows.
pub(crate) fn put_on(kind: Kind, pieces: &mut Vec<Piece>) -> Vec<Patch> {
    let Some(front) = pieces.first().cloned() else { return Vec::new() };
    let reach = |edge: &str, i: usize| front.outline.trace(edge).iter().map(|q| q[i]).fold(f64::MIN, f64::max);
    let low = front.outline.trace("side_r").first().map_or(0.0, |q| q[1]).min(front.outline.trace("slit_r").first().map_or(f64::MAX, |q| q[1]));
    let half = front.half_at(front.level).unwrap_or_else(|| reach("side_r", 0));
    let mut out = Vec::new();
    let mut put = |pieces: &mut Vec<Piece>, on: usize, side: i8, at: P, outline: Outline, size: [f64; 2], sewn: Vec<&'static str>| {
        out.push(Patch { piece: pieces.len(), on, at, sewn });
        let outline = if side < 0 { outline.flipped() } else { outline };
        pieces.push(piece(side, outline, front.level + at[1], size[1], size[0]));
    };
    match kind {
        Kind::Hoodie => {
            let size = [(1.15 * half).min(320.0), (0.44 * -low).clamp(90.0, 180.0)];
            put(pieces, 0, 0, [0.0, low + 8.0], kangaroo(size[0], size[1]), size, vec!["base", "side_r", "top", "side_l"]);
        }
        Kind::Shirt => {
            let size = [(0.38 * half).min(105.0), (0.46 * half).min(122.0)];
            put(pieces, 0, 1, [0.42 * half, -0.5 * size[1]], patch(size[0], size[1]), size, vec!["base", "side_r", "side_l"]);
        }
        Kind::BaBa => {
            let mut size = [(0.55 * half).min(140.0), (0.6 * half).min(150.0).min(0.6 * -low)];
            // The narrowest part of the front beside the pocket leaves room for it.
            let beside = (0..=8).filter_map(|k| front.half_at(front.level + low + 45.0 + size[1] * f64::from(k) / 8.0)).fold(f64::MAX, f64::min);
            size[0] = size[0].min(2.0 * (beside - 12.0 - 0.5 * half)).max(60.0);
            for (on, side) in [(0, 1), (2, -1)] {
                put(pieces, on, side, [0.5 * half * f64::from(side), low + 45.0], patch(size[0], size[1]), size, vec!["base", "side_r", "side_l"]);
            }
        }
        _ => {}
    }
    out
}
