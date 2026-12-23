use crate::pattern::{Part, Piece, P};
use crate::{piece_name, Design, Kind, Knob, Lang, Neck};

use super::words::{cut_note, CutHow};

/// Cloth left outside the sewing line, in millimetres.
const SEAM: f64 = 10.0;
const NECK: f64 = 7.0;
const ZIP: f64 = 15.0;
const CASING: f64 = 35.0;

/// A paper piece ready to cut: half a piece when it is cut on folded cloth.
pub struct Template {
    pub name: String,
    pub note: String,
    pub part: Part,
    pub sew: Vec<P>,
    pub cut: Vec<P>,
    /// The straight edge that lies on the fold of the cloth.
    pub fold: Option<[P; 2]>,
    /// Where to clip the edge: on the sewing line, and on the cutting line.
    pub notches: Vec<[P; 2]>,
    /// Where a zip or a slit ends, with what it is.
    pub stops: Vec<(P, bool)>,
    pub grain: [P; 2],
    /// How much is turned up at the hem, and where to say so.
    pub hem: Option<(f64, P)>,
    /// How much of the middle edge the zip opens.
    pub opened: f64,
    /// How often it is laid on the folded cloth.
    pub copies: usize,
}

fn far(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn cross(a: P, b: P, c: P, d: P) -> Option<(f64, f64)> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-9 * (r[0].hypot(r[1]) * s[0].hypot(s[1])).max(1e-12) {
        return None;
    }
    let q = [c[0] - a[0], c[1] - a[1]];
    Some(((q[0] * s[1] - q[1] * s[0]) / den, (q[0] * r[1] - q[1] * r[0]) / den))
}

/// The line moved out of an anticlockwise outline by a distance, without the loops that tight hollows would give.
fn outward(line: &[P], by: f64) -> Vec<P> {
    let line: Vec<P> = line.iter().enumerate().filter(|(i, p)| *i == 0 || far(line[i - 1], **p) > 1e-6).map(|(_, p)| *p).collect();
    let moved: Vec<[P; 2]> = line
        .windows(2)
        .map(|w| {
            let l = far(w[0], w[1]);
            let out = [(w[1][1] - w[0][1]) / l * by, (w[0][0] - w[1][0]) / l * by];
            [[w[0][0] + out[0], w[0][1] + out[1]], [w[1][0] + out[0], w[1][1] + out[1]]]
        })
        .collect();
    let mut out: Vec<P> = moved.first().map_or_else(Vec::new, |m| vec![m[0]]);
    for w in moved.windows(2) {
        match cross(w[0][0], w[0][1], w[1][0], w[1][1]) {
            Some((t, u)) if t >= 1.0 && u <= 0.0 && (t - 1.0) * far(w[0][0], w[0][1]) < 2.0 * by => out.push([w[0][0][0] + (w[0][1][0] - w[0][0][0]) * t, w[0][0][1] + (w[0][1][1] - w[0][0][1]) * t]),
            _ => out.extend([w[0][1], w[1][0]]),
        }
    }
    out.extend(moved.last().map(|m| m[1]));
    without_loops(out, f64::MAX)
}

/// Cuts out every loop up to a length where a line crosses itself.
fn without_loops(mut line: Vec<P>, longest: f64) -> Vec<P> {
    let mut i = 0;
    while i + 2 < line.len() {
        let mut run = 0.0;
        let end = (i + 1..line.len() - 1).find(|j| { run += far(line[*j], line[j + 1]); run > longest }).unwrap_or(line.len() - 1);
        let hit = (i + 2..end).rev().find_map(|j| cross(line[i], line[i + 1], line[j], line[j + 1]).filter(|(t, u)| (0.0..=1.0).contains(t) && (0.0..=1.0).contains(u)).map(|s| (j, s.0)));
        if let Some((j, t)) = hit {
            let at = [line[i][0] + (line[i + 1][0] - line[i][0]) * t, line[i][1] + (line[i + 1][1] - line[i][1]) * t];
            line.splice(i + 1..=j, [at]);
        }
        i += 1;
    }
    line
}

/// Joins two neighbouring cutting lines at a corner of the sewing line: cut back where they cross, carried on until
/// they meet where they do not, squared off where that would be a long spike, and stepped where the sewing line runs
/// on but the allowance changes.
fn corner(a: &mut Vec<P>, b: &mut Vec<P>, at: P, reach: f64) {
    for i in (0..a.len() - 1).rev() {
        for j in 0..b.len() - 1 {
            if let Some((t, u)) = cross(a[i], a[i + 1], b[j], b[j + 1]) {
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) && far(a[i + 1], a[a.len() - 1]) < 4.0 * reach && far(b[j], b[0]) < 4.0 * reach {
                    let at = [a[i][0] + (a[i + 1][0] - a[i][0]) * t, a[i][1] + (a[i + 1][1] - a[i][1]) * t];
                    a.truncate(i + 1);
                    a.push(at);
                    b.drain(..=j);
                    b.insert(0, at);
                    return;
                }
            }
        }
    }
    let (p, q) = (a[a.len() - 2], a[a.len() - 1]);
    let (u, v) = ([q[0] - at[0], q[1] - at[1]], [b[0][0] - at[0], b[0][1] - at[1]]);
    let (l, m) = (u[0].hypot(u[1]).max(1e-9), v[0].hypot(v[1]).max(1e-9));
    if u[0] * v[1] - u[1] * v[0] < 0.0 && (u[0] * v[0] + u[1] * v[1]) > 0.5 * l * m {
        let out = [at[0] + (u[0] / l + v[0] / m) * reach * 2.0, at[1] + (u[1] / l + v[1] / m) * reach * 2.0];
        let near = |s: &(f64, f64)| (0.0..=1.0).contains(&s.0) && (0.0..=1.0).contains(&s.1);
        if let Some((i, (t, _))) = (0..a.len() - 1).rev().find_map(|i| cross(a[i], a[i + 1], at, out).filter(near).map(|s| (i, s))) {
            let c = [a[i][0] + (a[i + 1][0] - a[i][0]) * t, a[i][1] + (a[i + 1][1] - a[i][1]) * t];
            a.truncate(i + 1);
            a.push(c);
        }
        if let Some((j, (t, _))) = (0..b.len() - 1).find_map(|j| cross(b[j], b[j + 1], at, out).filter(near).map(|s| (j, s))) {
            let c = [b[j][0] + (b[j + 1][0] - b[j][0]) * t, b[j][1] + (b[j + 1][1] - b[j][1]) * t];
            b.drain(..=j);
            b.insert(0, c);
        }
        return;
    }
    if let Some((t, u)) = cross(p, q, b[0], b[1]) {
        let at = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        if t > 0.0 && u < 1.0 && far(at, q) < 3.0 * reach && far(at, b[0]) < 3.0 * reach {
            if t <= 1.0 {
                a.pop();
            }
            a.push(at);
            if u >= 0.0 {
                b[0] = at;
            }
        }
    }
}

/// The turned-in casing above a straight waist: what lies below the waist, mirrored, so that it fits when folded down.
fn casing(waist: &mut Vec<P>, before: &[P], after: &[P]) {
    let (a, b) = (waist[0], waist[waist.len() - 1]);
    let l = far(a, b).max(1e-9);
    let up = [(b[1] - a[1]) / l, (a[0] - b[0]) / l];
    let high = |p: P| (p[0] - a[0]) * up[0] + (p[1] - a[1]) * up[1];
    let turned = |line: &mut dyn Iterator<Item = P>, from: P| {
        let (mut out, mut last) = (Vec::new(), from);
        for p in line.filter(|p| far(*p, from) > 0.05) {
            let deep = -high(p);
            let done = deep >= CASING;
            let k = if done { (CASING + high(last)) / (deep + high(last)).max(1e-9) } else { 1.0 };
            let q = [last[0] + (p[0] - last[0]) * k, last[1] + (p[1] - last[1]) * k];
            let h = high(q);
            out.push([q[0] - 2.0 * h * up[0], q[1] - 2.0 * h * up[1]]);
            if done {
                break;
            }
            last = p;
        }
        out
    };
    let rise = turned(&mut before.iter().rev().copied(), a);
    let mut fall = turned(&mut after.iter().copied(), b);
    fall.reverse();
    *waist = [vec![a], rise, fall, vec![b]].concat();
}

/// Ends a cutting line that runs up to the straight middle of a half piece exactly on it.
fn end_at(line: &mut Vec<P>, x: f64) {
    while line.len() > 2 && line[line.len() - 2][0] <= x {
        line.pop();
    }
    let (a, b) = (line[line.len() - 2], line[line.len() - 1]);
    let t = if (a[0] - b[0]).abs() < 1e-9 { 1.0 } else { (a[0] - x) / (a[0] - b[0]) };
    let steep = !(0.0..=8.0).contains(&t);
    let at = if steep { [x, b[1]] } else { [x, a[1] + (b[1] - a[1]) * t] };
    if b[0] <= x {
        line.pop();
    }
    line.push(at);
}

fn allowance(p: &Piece, w: &Whole, edge: &str) -> f64 {
    let d = w.design;
    match edge {
        "hem" if joined(p, w) => SEAM,
        "fold" => 0.0,
        "opening" => ZIP,
        "hem" if p.fan.is_some() || p.outline.edge("hem").is_some_and(|e| e.count > 1) => 15.0,
        "hem" => match p.part {
            Part::Sleeve => 20.0,
            Part::LegFront | Part::LegBack => 35.0,
            _ => 25.0,
        },
        "slit_r" | "slit_l" => ZIP,
        "neck_r" | "neck_l" if d.neck != Neck::Stand => NECK,
        "armhole_r" | "armhole_l" if d.get(Knob::Sleeve) < 5.0 => NECK,
        "waist" if !d.opening => 0.0,
        _ => SEAM,
    }
}

/// The edges of the half of a piece at x >= 0, with the middle line that closes it.
fn half(p: &Piece, middle: &'static str) -> Vec<(&'static str, Vec<P>)> {
    let mut out: Vec<(&'static str, Vec<P>)> = Vec::new();
    for e in &p.outline.edges {
        let line = p.outline.trace(e.name);
        let mut kept: Vec<P> = Vec::new();
        for w in line.windows(2) {
            let (a, b) = (w[0], w[1]);
            if a[0] < -1e-6 && b[0] > 1e-6 || a[0] > 1e-6 && b[0] < -1e-6 {
                let t = a[0] / (a[0] - b[0]);
                let m = [0.0, a[1] + (b[1] - a[1]) * t];
                if a[0] < 0.0 {
                    kept.extend([m, b]);
                } else {
                    if kept.is_empty() {
                        kept.push(a);
                    }
                    kept.push(m);
                }
            } else if a[0] >= -1e-6 && b[0] >= -1e-6 {
                if kept.is_empty() {
                    kept.push(a);
                }
                kept.push(b);
            }
        }
        if kept.len() > 1 {
            out.push((e.name, kept));
        }
    }
    if let (Some(first), Some(last)) = (out.first().map(|e| e.1[0]), out.last().map(|e| e.1[e.1.len() - 1])) {
        out.push((middle, vec![last, first]));
    }
    out
}

fn notch(line: &[P], share: f64, out: f64) -> [P; 2] {
    let total: f64 = line.windows(2).map(|w| far(w[0], w[1])).sum();
    let mut left = share.clamp(0.0, 1.0) * total;
    for w in line.windows(2) {
        let l = far(w[0], w[1]);
        if left <= l + 1e-9 {
            let t = left / l.max(1e-9);
            let at = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
            let l = l.max(1e-9);
            return [at, [at[0] + (w[1][1] - w[0][1]) / l * out, at[1] - (w[1][0] - w[0][0]) / l * out]];
        }
        left -= l;
    }
    [line[line.len() - 1]; 2]
}

/// The garment a piece belongs to, as far as its edges depend on it: heights of the waist and the hips above the
/// floor, and whether a skirt is sewn to the bodice.
pub struct Whole<'a> {
    pub design: &'a Design,
    pub waist: f64,
    pub hip: f64,
    pub skirt: bool,
}

/// Whether the lower edge of a piece is a seam and not a hem.
fn joined(p: &Piece, w: &Whole) -> bool {
    w.skirt && matches!(p.part, Part::Front | Part::Back)
}

/// The height above the floor where the zip of a piece ends.
fn zip(p: &Piece, w: &Whole) -> Option<f64> {
    let d = w.design;
    if !d.opening {
        return None;
    }
    match p.part {
        Part::Back => Some(if d.kind == Kind::Top { w.waist } else { w.hip }),
        Part::SkirtBack | Part::LegBack => Some(w.hip),
        _ => None,
    }
}

/// The paper for one piece, or none for the second of a mirrored pair.
pub fn template(p: &Piece, w: &Whole, l: Lang) -> Option<Template> {
    if p.side < 0 {
        return None;
    }
    let d = w.design;
    let zip = zip(p, w);
    let whole = p.side != 0;
    let edges = if whole { p.outline.edges.iter().map(|e| (e.name, p.outline.trace(e.name))).collect() } else { half(p, if zip.is_some() { "opening" } else { "fold" }) };
    let sew: Vec<P> = edges.iter().flat_map(|(_, line)| line[..line.len() - 1].iter().copied()).collect();
    let mut lines: Vec<(f64, Vec<P>)> = edges.iter().map(|(name, line)| { let by = allowance(p, w, name); (by, outward(line, by)) }).collect();
    let n = lines.len();
    if let Some(x) = lines.last().filter(|_| !whole).map(|(by, _)| -by) {
        end_at(&mut lines[n - 2].1, x);
        lines[0].1.reverse();
        end_at(&mut lines[0].1, x);
        lines[0].1.reverse();
        lines[n - 1].1 = vec![lines[n - 2].1[lines[n - 2].1.len() - 1], lines[0].1[0]];
    }
    for i in 0..if whole { n } else { n - 2 } {
        let j = (i + 1) % n;
        let reach = lines[i].0.max(lines[j].0).max(1.0);
        let mut a = std::mem::take(&mut lines[i].1);
        let mut b = std::mem::take(&mut lines[j].1);
        corner(&mut a, &mut b, edges[j].1[0], reach);
        lines[i].1 = a;
        lines[j].1 = b;
    }
    if let Some(i) = edges.iter().position(|e| e.0 == "waist").filter(|_| !d.opening) {
        let (before, after) = (lines[(i + n - 1) % n].1.clone(), lines[(i + 1) % n].1.clone());
        casing(&mut lines[i].1, &before, &after);
    }
    let mut cut: Vec<P> = lines.into_iter().flat_map(|(_, line)| line).collect();
    cut.dedup_by(|a, b| far(*a, *b) < 0.05);
    let cut = without_loops(cut, 150.0);
    let mut notches: Vec<[P; 2]> = Vec::new();
    for (edge, share) in &p.notches {
        let Some((_, line)) = edges.iter().find(|e| e.0 == *edge) else { continue };
        let full = p.outline.trace(edge);
        let over = !whole && full[0][0] < -1.0 && full[full.len() - 1][0] > 1.0;
        let share = if over { 2.0 * share - 1.0 } else { *share };
        let middle = !whole && (if over { share <= 0.0 } else { share >= 1.0 });
        if !middle {
            notches.push(notch(line, share, allowance(p, w, edge)));
        }
    }
    let mut stops = Vec::new();
    let mut opened = 0.0;
    if let Some(y) = zip.map(|y| y - p.level) {
        let edge = edges.iter().find(|e| e.0 == if whole { "rise" } else { "opening" }).map(|e| (e.1[0][1].max(e.1[e.1.len() - 1][1]), e.1[0][1].min(e.1[e.1.len() - 1][1])));
        if let Some((top, end)) = edge {
            opened = top - y.max(end);
            if y > end + 20.0 {
                stops.push(([0.0, y], true));
            }
        }
    }
    let hem = edges.iter().find(|e| e.0 == "hem").map(|(_, line)| {
        let by = allowance(p, w, "hem");
        (by, notch(line, 0.5, 0.0)[0])
    }).filter(|_| !joined(p, w));
    if let Some((_, line)) = edges.iter().find(|e| e.0 == "slit_r") {
        stops.push((line[line.len() - 1], false));
    }
    let (low, high) = bounds(&sew);
    let x = low[0] + 0.45 * (high[0] - low[0]);
    let reach = 0.3 * (high[1] - low[1]);
    let mid = 0.5 * (low[1] + high[1]);
    let how = match p.part {
        Part::Collar | Part::Waistband => CutHow::TwoLayers,
        _ if whole => CutHow::Pair,
        _ if zip.is_some() => CutHow::TwoWithZip,
        _ => CutHow::OnFold,
    };
    let name = if whole { piece_name(&Piece { side: 0, ..p.clone() }, l) } else { piece_name(p, l) };
    Some(Template {
        name,
        note: cut_note(how, l).to_string(),
        part: p.part,
        sew,
        cut,
        fold: edges.iter().find(|e| e.0 == "fold").map(|e| [e.1[0], e.1[1]]),
        notches,
        stops,
        grain: [[x, mid - reach], [x, mid + reach]],
        hem,
        opened,
        copies: if how == CutHow::TwoLayers { 2 } else { 1 },
    })
}

pub fn bounds(line: &[P]) -> (P, P) {
    line.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]))
}
