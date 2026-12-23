use ffb_pattern::{Garment, Panel};
use ffb_sim::Cover;

type P2 = [f64; 2];

const MISFIT: f64 = 5.0;
const APART: f64 = 2.0;
const RISE: f64 = 0.06;

/// A panel as it is meshed: its points in the pattern, where they start in the cloth, and its triangles there.
pub(super) struct Flat<'a> {
    pub points: &'a [P2],
    pub base: usize,
    pub triangles: &'a [[u32; 3]],
}

/// Pieces sewn on top of another one along an inner line of it: the piece, the panel under it and the line.
pub(super) fn sewn_on(garment: &Garment) -> Vec<(&Panel, &Panel, u32)> {
    let mut out: Vec<(&Panel, &Panel, u32)> = Vec::new();
    for seam in garment.seams.iter().filter(|s| !garment.ripped.contains(&s.id)) {
        for (edge, line) in [(&seam.a, &seam.b), (&seam.b, &seam.a)] {
            let (Some(e), Some(l)) = (edge.first(), line.first()) else { continue };
            let (None, Some(inner)) = (e.inner, l.inner) else { continue };
            let find = |id: u32| garment.panels.iter().find(|p| p.id == id);
            let (Some(top), Some(under)) = (find(e.panel), find(l.panel)) else { continue };
            if top.layer > under.layer && !out.iter().any(|(t, u, i)| t.id == top.id && u.id == under.id && *i == inner) {
                out.push((top, under, inner));
            }
        }
    }
    out
}

/// Which point of `top` lies over which triangle of `under`. `outline` of the top piece is sewn to `line`, the same shape a little larger or smaller.
pub(super) fn between(top: &Flat, under: &Flat, outline: &[P2], line: &[P2]) -> Vec<Cover> {
    if outline.len() != line.len() || outline.len() < 3 {
        return Vec::new();
    }
    let (ca, cb) = (middle(outline), middle(line));
    let spread = |c: P2, l: &[P2]| l.iter().map(|q| (q[0] - c[0]).hypot(q[1] - c[1])).sum::<f64>();
    let scale = spread(cb, line) / spread(ca, outline).max(1.0e-9);
    let onto = |q: P2| [cb[0] + (q[0] - ca[0]) * scale, cb[1] + (q[1] - ca[1]) * scale];
    if outline.iter().zip(line).any(|(p, q)| (onto(*p)[0] - q[0]).hypot(onto(*p)[1] - q[1]) > MISFIT) {
        return Vec::new();
    }
    let found = |(i, p): (usize, &P2)| {
        let (over, w) = below(under, onto(*p))?;
        let gap = (RISE * from_edge(outline, *p)).min(APART) as f32;
        Some(Cover { a: (top.base + i) as u32, over, w, gap })
    };
    top.points.iter().enumerate().filter_map(found).collect()
}

fn middle(l: &[P2]) -> P2 {
    [0, 1].map(|k| l.iter().map(|q| q[k]).sum::<f64>() / l.len() as f64)
}

fn from_edge(outline: &[P2], q: P2) -> f64 {
    let ends = outline.iter().zip(outline.iter().cycle().skip(1));
    let to = |(a, b): (&P2, &P2)| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let t = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1.0e-9)).clamp(0.0, 1.0);
        (a[0] + d[0] * t - q[0]).hypot(a[1] + d[1] * t - q[1])
    };
    ends.map(to).fold(f64::MAX, f64::min)
}

fn below(under: &Flat, q: P2) -> Option<([u32; 3], [f32; 3])> {
    let cross = |p: P2, r: P2, s: P2| (r[0] - p[0]) * (s[1] - p[1]) - (r[1] - p[1]) * (s[0] - p[0]);
    under.triangles.iter().find_map(|t| {
        let [a, b, c] = t.map(|v| under.points[v as usize - under.base]);
        let area = cross(a, b, c);
        let w = [cross(q, b, c) / area, cross(a, q, c) / area, cross(a, b, q) / area];
        w.iter().all(|x| *x >= -1.0e-9).then(|| (*t, w.map(|x| x as f32)))
    })
}
