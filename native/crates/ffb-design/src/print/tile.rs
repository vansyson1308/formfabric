use crate::pattern::P;

use super::template::{bounds, Template};

/// The part of an A4 page every printer can print on.
pub const TILE: P = [190.0, 277.0];
const GAP: f64 = 6.0;
/// The woven edge of the cloth, which is not used.
const EDGE: f64 = 10.0;

/// Where each template lies on one large sheet, and the pages that sheet is cut into.
pub struct Sheet {
    pub places: Vec<P>,
    pub columns: usize,
    pub rows: usize,
    /// Pages that hold something, as (column, row) with row 0 at the top.
    pub pages: Vec<(usize, usize)>,
}

/// Lays boxes side by side in rows, the tallest first. Gives each box's lower left corner with y running down
/// from the top, and the height used.
pub fn shelves(boxes: &[P], width: f64) -> (Vec<P>, f64) {
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|a, b| boxes[*b][1].total_cmp(&boxes[*a][1]));
    let mut at = vec![[0.0; 2]; boxes.len()];
    let (mut x, mut y, mut tall) = (0.0, 0.0, 0.0f64);
    for i in order {
        if x > 0.0 && x + boxes[i][0] > width {
            y += tall + GAP;
            x = 0.0;
            tall = 0.0;
        }
        at[i] = [x, -(y + boxes[i][1])];
        x += boxes[i][0] + GAP;
        tall = tall.max(boxes[i][1]);
    }
    (at, y + tall)
}

fn inside(line: &[P], q: P) -> bool {
    let mut odd = false;
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// Whether a piece of paper covers any of a box.
fn covers(line: &[P], low: P, high: P) -> bool {
    let within = |p: &P| p[0] > low[0] && p[0] < high[0] && p[1] > low[1] && p[1] < high[1];
    if line.iter().any(within) || inside(line, [0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1])]) {
        return true;
    }
    (0..line.len()).any(|i| {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        let steps = (((a[0] - b[0]).hypot(a[1] - b[1])) / 4.0).ceil().max(1.0);
        (0..steps as usize).any(|k| { let t = k as f64 / steps; within(&[a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]) })
    })
}

/// The arrangement that takes the fewest pages.
pub fn sheet(all: &[Template]) -> Sheet {
    let boxes: Vec<(P, P)> = all.iter().map(|t| bounds(&t.cut)).collect();
    let sizes: Vec<P> = boxes.iter().map(|(a, b)| [b[0] - a[0], b[1] - a[1]]).collect();
    let widest = sizes.iter().map(|s| s[0]).fold(1.0, f64::max);
    let least = (widest / TILE[0]).ceil() as usize;
    let mut best: Option<Sheet> = None;
    for columns in least..=(least + 4).max(6) {
        let (at, height) = shelves(&sizes, columns as f64 * TILE[0]);
        let places: Vec<P> = at.iter().zip(&boxes).map(|(q, (low, _))| [q[0] - low[0], q[1] - low[1]]).collect();
        let rows = (height / TILE[1]).ceil().max(1.0) as usize;
        let lines: Vec<Vec<P>> = all.iter().zip(&places).map(|(t, q)| t.cut.iter().map(|p| [p[0] + q[0], p[1] + q[1]]).collect()).collect();
        let pages: Vec<(usize, usize)> = (0..rows)
            .flat_map(|r| (0..columns).map(move |c| (c, r)))
            .filter(|(c, r)| { let (low, high) = corners(*c, *r); lines.iter().any(|l| covers(l, low, high)) })
            .collect();
        if best.as_ref().is_none_or(|b| pages.len() < b.pages.len()) {
            best = Some(Sheet { places, columns, rows, pages });
        }
    }
    best.unwrap_or(Sheet { places: Vec::new(), columns: 0, rows: 0, pages: Vec::new() })
}

pub fn corners(column: usize, row: usize) -> (P, P) {
    let low = [column as f64 * TILE[0], -((row + 1) as f64) * TILE[1]];
    (low, [low[0] + TILE[0], low[1] + TILE[1]])
}

/// Metres of cloth to buy for a width in millimetres, with a twentieth to spare, up to the next ten centimetres. The
/// cloth lies folded once lengthwise: pieces cut on the fold follow each other along it and the others go beside
/// them. None when a piece is too wide for the cloth.
pub fn cloth(all: &[Template], width: f64) -> Option<f64> {
    let room = 0.5 * width - EDGE;
    let mut on_fold: Vec<P> = Vec::new();
    let mut free: Vec<P> = Vec::new();
    for t in all {
        let (low, high) = bounds(&t.cut);
        let size = [high[0] - low[0], high[1] - low[1]];
        if size[0] > room {
            return None;
        }
        if t.fold.is_some() {
            on_fold.extend(std::iter::repeat_n(size, t.copies));
        } else {
            free.extend(std::iter::repeat_n(size, t.copies));
        }
    }
    let tall = |a: &P, b: &P| b[1].total_cmp(&a[1]);
    on_fold.sort_by(tall);
    free.sort_by(tall);
    let mut rows: Vec<P> = on_fold.iter().map(|s| [s[0] + GAP, s[1]]).collect();
    for s in free {
        match rows.iter_mut().find(|r| r[0] + s[0] <= room && s[1] <= r[1]) {
            Some(r) => r[0] += s[0] + GAP,
            None => rows.push([s[0] + GAP, s[1]]),
        }
    }
    let long: f64 = rows.iter().map(|r| r[1] + GAP).sum();
    Some((long * 1.05 / 100.0).ceil() / 10.0)
}

/// The narrowest cloth that takes every piece, up to the next ten centimetres.
pub fn narrowest(all: &[Template]) -> f64 {
    let widest = all.iter().map(|t| { let (low, high) = bounds(&t.cut); high[0] - low[0] }).fold(0.0, f64::max);
    (2.0 * (widest + EDGE) / 100.0).ceil() * 100.0
}
