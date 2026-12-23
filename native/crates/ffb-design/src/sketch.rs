use crate::cut::along;
use crate::pattern::{Part, Pattern};
use crate::{pattern, Body, Cut, Design, Front, Kind, Knob, Neck};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The person, drawn faintly behind the garment.
    Person,
    /// The plain trousers an áo dài is worn over; not part of the design.
    Under,
    /// Cloth: a closed outline to fill with the garment's colour.
    Cloth,
    /// Seams, folds and edges drawn on the cloth.
    Line,
}

/// A line of a front view in millimetres, x to the right from the centre line and y up from the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    pub role: Role,
    pub closed: bool,
    pub points: Vec<[f64; 2]>,
}

/// Width of an oval tube of this girth, seen from the front.
fn seen(girth: f64) -> f64 {
    girth / 2.62
}

fn curve(p: [[f64; 2]; 4], n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|k| {
            let t = k as f64 / n as f64;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            [a * p[0][0] + b * p[1][0] + c * p[2][0] + d * p[3][0], a * p[0][1] + b * p[1][1] + c * p[2][1] + d * p[3][1]]
        })
        .collect()
}

fn mirrored(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().rev().map(|p| [-p[0], p[1]]).collect()
}

fn both(out: &mut Vec<Stroke>, role: Role, closed: bool, points: Vec<[f64; 2]>) {
    out.push(Stroke { role, closed, points: points.iter().map(|p| [-p[0], p[1]]).collect() });
    out.push(Stroke { role, closed, points });
}

fn symmetric(out: &mut Vec<Stroke>, role: Role, right: Vec<[f64; 2]>) {
    let mut points = right.clone();
    points.extend(mirrored(&right));
    out.push(Stroke { role, closed: true, points });
}

fn arm_axis(b: &Body) -> ([f64; 2], [f64; 2]) {
    let root = [0.5 * b.shoulder, b.y_shoulder - 12.0];
    let a = 0.36f64;
    (root, [a.sin(), -a.cos()])
}

fn person(b: &Body, out: &mut Vec<Stroke>) {
    let neck = 0.5 * b.neck / std::f64::consts::PI;
    let chin = b.height - 0.135 * b.height;
    let (r, w) = (0.0675 * b.height, 0.048 * b.height);
    let head: Vec<[f64; 2]> = (0..32).map(|k| { let t = std::f64::consts::TAU * k as f64 / 32.0; [w * t.sin(), chin + r - r * t.cos()] }).collect();
    out.push(Stroke { role: Role::Person, closed: true, points: head });
    let s = 0.5 * b.shoulder;
    let mut right = vec![[neck, chin + 12.0], [neck, b.y_shoulder + 40.0], [s, b.y_shoulder]];
    for (y, g) in [(b.y_bust, b.bust), (0.5 * (b.y_bust + b.y_waist), 0.5 * (b.bust + b.waist) * 0.97), (b.y_waist, b.waist), (0.5 * (b.y_waist + b.y_hip), 0.5 * (b.waist + b.hip) * 1.02), (b.y_hip, b.hip)] {
        right.push([0.5 * seen(g), y]);
    }
    let leg = |y: f64| 0.93 * b.leg(y) / std::f64::consts::PI;
    let middle = |y: f64| 0.5 * leg(b.y_crotch) + 3.0 - 0.012 * (b.y_crotch - y);
    for k in 1..=8 {
        let y = b.y_crotch * (1.0 - k as f64 / 8.0) + 45.0;
        right.push([middle(y) + 0.5 * leg(y), y]);
    }
    right.push([middle(0.0) + 0.5 * leg(0.0) + 14.0, 0.0]);
    right.push([middle(0.0) - 0.5 * leg(0.0), 0.0]);
    for k in (0..=8).rev() {
        let y = (b.y_crotch - 45.0) * (1.0 - k as f64 / 8.0) + 45.0;
        right.push([(middle(y) - 0.5 * leg(y)).max(2.0), y]);
    }
    symmetric(out, Role::Person, right);
    let (root, dir) = arm_axis(b);
    let side = [-dir[1], dir[0]];
    let half = |t: f64| 0.5 / std::f64::consts::PI * along(&[(0.0, b.bicep * 1.08), (0.45, b.bicep * 0.88), (0.95, b.hand * 0.72), (1.0, b.hand * 0.74), (1.12, b.hand * 0.95), (1.25, b.hand * 0.4)], t);
    let at = |t: f64, w: f64| [root[0] + dir[0] * t * b.arm + side[0] * w - 12.0, root[1] + dir[1] * t * b.arm + side[1] * w];
    let steps = [0.0, 0.2, 0.45, 0.7, 0.95, 1.05, 1.15, 1.25];
    let mut arm: Vec<[f64; 2]> = steps.iter().map(|t| at(*t, half(*t))).collect();
    arm.extend(steps.iter().rev().map(|t| at(*t, -half(*t))));
    both(out, Role::Person, true, arm);
}

fn trousers_under(b: &Body, out: &mut Vec<Stroke>) {
    let w = 0.5 * seen(b.hip) + 6.0;
    both(out, Role::Under, true, vec![[0.0, b.y_waist], [0.5 * seen(b.waist) + 4.0, b.y_waist], [w, b.y_hip], [w + 14.0, 0.5 * b.y_knee], [w + 24.0, 22.0], [16.0, 22.0], [4.0, b.y_crotch - 20.0], [0.0, b.y_crotch]]);
}

fn neck_edge(d: &Design, half: f64, drop: f64, top: f64) -> Vec<[f64; 2]> {
    let low = top - drop;
    match d.neck {
        Neck::V => vec![[half, top], [0.0, low]],
        Neck::Square => vec![[half, top], [half - 6.0, low], [0.0, low]],
        Neck::Straps => vec![[half, top], [half - 4.0, low], [0.0, low]],
        _ => curve([[half, top], [half - 2.0, top - 0.55 * drop], [0.55 * half, low], [0.0, low]], 10),
    }
}

/// Half the width a girth shows at a height, never narrower than the person above the hips.
fn half_seen(b: &Body, girth: f64, y: f64) -> f64 {
    let calm = 1.25 * b.hip;
    let shown = if girth > calm { calm + (girth - calm) * 0.42 } else { girth };
    0.5 * seen(shown).max(if y < b.y_hip { 0.0 } else { seen(b.trunk(y)) })
}

fn band_across(b: &Body, waist: f64, elastic: bool, out: &mut Vec<Stroke>) {
    let (top, w) = (b.y_waist, half_seen(b, waist, b.y_waist));
    out.push(Stroke { role: Role::Line, closed: false, points: vec![[-w - 1.0, top - 34.0], [0.0, top - 40.0], [w + 1.0, top - 34.0]] });
    for k in 0..if elastic { 7 } else { 0 } {
        let x = w * (k as f64 + 0.5) / 7.0;
        both(out, Role::Line, false, vec![[x, top - 8.0], [x, top - 30.0]]);
    }
}

fn legs(d: &Design, b: &Body, c: &Cut, out: &mut Vec<Stroke>) {
    let top = b.y_waist;
    let cuff = c.cuff.filter(|_| d.kind.is_elastic());
    let low = c.y_hem + cuff.map_or(0.0, |x| x.deep);
    let centre = |y: f64| 0.5 * b.leg(b.y_crotch) / std::f64::consts::PI + 4.0 - 0.02 * (b.y_crotch - y);
    let leg = |y: f64| 0.5 * (c.thigh + (c.leg_hem - c.thigh) * ((b.y_crotch - y) / (b.y_crotch - low).max(1.0)).clamp(0.0, 1.0)) / 2.45;
    let mut right = vec![[0.0, top - 6.0], [half_seen(b, c.waist, top), top], [half_seen(b, c.hip, b.y_hip), b.y_hip]];
    let level = |k: i32| b.y_crotch + (low - b.y_crotch) * f64::from(k) / 6.0;
    right.extend((1..=6).map(|k| [centre(level(k)) + leg(level(k)), level(k)]));
    right.extend((0..=6).rev().map(|k| [(centre(level(k)) - leg(level(k))).max(1.0 + 0.03 * (b.y_crotch - level(k))), level(k)]));
    right.push([0.0, b.y_crotch]);
    both(out, Role::Cloth, true, right);
    if let Some(band) = cuff {
        let (x, w) = (centre(low), 0.5 * band.girth / 2.45);
        both(out, Role::Cloth, true, vec![[x - w, low], [x + w, low], [x + w - 3.0, c.y_hem], [x - w + 3.0, c.y_hem]]);
    }
    both(out, Role::Line, false, vec![[centre(b.y_knee), b.y_crotch - 40.0], [centre(low), low]]);
}

/// The line of a front that opens, with its buttons or its zip.
fn closing(d: &Design, b: &Body, top: f64, low: f64, out: &mut Vec<Stroke>) {
    match d.front() {
        Front::Whole => {}
        Front::Zip => both(out, Role::Line, false, vec![[4.0, top], [4.0, low]]),
        Front::Buttons => {
            out.push(Stroke { role: Role::Line, closed: false, points: vec![[13.0, top], [13.0, low]] });
            let end = low.max(b.y_knee) + 45.0;
            let n = ((top - end) / 90.0).round().max(2.0);
            for k in 0..=n as usize {
                let y = top - 18.0 - (top - 18.0 - end) * k as f64 / n;
                out.push(Stroke { role: Role::Line, closed: true, points: (0..8).map(|i| { let t = std::f64::consts::TAU * f64::from(i) / 8.0; [5.0 * t.cos(), y + 5.0 * t.sin()] }).collect() });
            }
        }
    }
}

fn pockets(p: &Pattern, b: &Body, out: &mut Vec<Stroke>) {
    let k = half_seen(b, p.cut.bust, b.y_bust) / (0.25 * p.cut.bust);
    for patch in &p.patches {
        let points = p.pieces[patch.piece].outline.line().into_iter().map(|q| [(patch.at[0] + q[0]) * k, p.pieces[patch.on].level + patch.at[1] + q[1]]).collect();
        out.push(Stroke { role: Role::Line, closed: true, points });
    }
}

/// What is sewn to the neck: a stand, the points of a shirt collar, or a hood over the head.
fn on_neck(d: &Design, b: &Body, w: f64, drop: f64, high: f64, top: f64, out: &mut Vec<Stroke>) {
    let low = top - 0.55 * drop;
    if d.neck == Neck::Hood {
        let (r, chin) = (0.0675 * b.height, b.height - 0.135 * b.height);
        let mid = chin + r;
        let mut half = curve([[0.0, mid + r + 42.0], [0.75 * r + 30.0, mid + r + 40.0], [0.048 * b.height + 52.0, mid - 0.2 * r], [w + 2.0, top]], 10);
        half.extend([[0.9 * w, top - 0.42 * drop], [0.5 * w, low - 3.0], [0.0, low - 3.0]]);
        half.extend(curve([[3.0, low + 14.0], [0.048 * b.height + 14.0, chin - 10.0], [0.048 * b.height + 18.0, mid + 0.8 * r], [0.0, mid + r + 6.0]], 10));
        both(out, Role::Cloth, true, half);
        return;
    }
    symmetric(out, Role::Cloth, vec![[0.0, low], [0.6 * w, top - 0.42 * drop], [w + 1.0, top], [w - 6.0, top + high], [0.45 * w, top + 0.45 * high], [4.0, top + 0.3 * high]]);
    if d.neck == Neck::Shirt {
        both(out, Role::Cloth, true, vec![[2.0, low + 0.55 * high], [0.55 * w, low - 34.0], [w + 9.0, top + 0.1 * high], [w - 5.0, top + 1.25 * high], [0.6 * w, top + 0.5 * high]]);
    }
}

/// A flat front view of the design on the person, for choosing between ideas without a simulation.
pub fn sketch(d: &Design, b: &Body) -> Vec<Stroke> {
    let p = pattern(d, b);
    let c = &p.cut;
    let mut out = Vec::new();
    person(b, &mut out);
    if d.kind == Kind::AoDai {
        trousers_under(b, &mut out);
    }
    if d.kind.has_legs() {
        legs(d, b, c, &mut out);
    }
    if !d.kind.has_bodice() && d.kind.has_legs() {
        band_across(b, c.waist, d.kind.is_elastic(), &mut out);
        return out;
    }
    let fold = |girth: f64, y: f64| half_seen(b, girth, y);
    let bodice = d.kind.has_bodice();
    let below: Vec<(f64, f64)> = p.pieces.iter().zip(p.pieces.iter().skip(1)).filter(|(q, _)| q.part == Part::TierFront).map(|(q, r)| (q.level, q.outline.length("hem") + r.outline.length("hem"))).collect();
    let shown = |girth: f64| if d.kind == Kind::Pleated { 1.1 * (girth / 3.0).max(b.hip) } else { girth };
    let (y_hem, girth_hem) = if d.kind.has_legs() { (b.y_waist, c.waist) } else { (c.y_hem, shown(c.hem)) };
    let band = c.band.map_or(0.0, |x| x.deep);
    let mut side: Vec<[f64; 2]> = Vec::new();
    let mut from = b.y_waist;
    if bodice {
        side.push([fold(c.bust, b.y_bust), b.y_bust + 45.0]);
        from = b.y_bust;
    }
    let mut marks: Vec<f64> = vec![from];
    if bodice {
        marks.extend([0.6 * b.y_bust + 0.4 * b.y_waist, b.y_waist]);
    }
    marks.extend([0.5 * (b.y_waist + b.y_hip), b.y_hip]);
    let end = below.first().map_or(y_hem, |t| t.0) + band;
    marks.retain(|y| *y > end + 5.0);
    let open = |y: f64| if d.kind == Kind::AoDai && c.y_slit > c.y_hem + 20.0 { (4.0 + 0.10 * (c.y_slit - y)).clamp(0.0, 34.0) } else { 0.0 };
    let round = Cut { y_hem, hem: girth_hem, ..c.clone() };
    for y in marks {
        side.push([fold(round.girth(b, y), y) - if y < c.y_slit { open(y) } else { 0.0 }, y]);
    }
    if band > 0.0 {
        side.push([side.last().map_or(0.0, |q| q[0]), end]);
    }
    for (y, girth) in &below {
        let above = girth / (1.2 + 0.004 * d.get(Knob::Flare));
        side.push([fold(above, *y).min(side.last().map_or(f64::MAX, |q| q[0]) + 40.0), *y]);
        side.push([side[side.len() - 1][0] + 9.0, *y - 12.0]);
    }
    let hem = fold(girth_hem, y_hem) - open(y_hem);
    side.push([hem, y_hem]);
    let sag = if d.kind.has_legs() { 4.0 } else { (0.05 * hem).min(26.0) };
    let hem_line = if d.kind == Kind::Vest {
        vec![[hem, y_hem], [0.42 * hem, y_hem - 62.0], [3.0, y_hem - 4.0], [0.0, y_hem - 4.0]]
    } else {
        curve([[hem, y_hem], [0.6 * hem, y_hem - sag], [0.3 * hem, y_hem - sag], [0.0, y_hem - sag]], 8)
    };
    let waist = side[0][0];
    let mut right: Vec<[f64; 2]> = Vec::new();
    let top = b.y_shoulder + 22.0;
    let mut open_from = top;
    if let Some(neck) = &c.neck {
        let mut edge = neck_edge(d, neck.half_width, neck.front_drop * if d.neck.is_collar() { 0.55 } else { 1.0 }, top);
        edge.reverse();
        open_from = edge[0][1];
        right.extend(edge.iter().copied());
        let bare = c.sleeve <= 0.0;
        let arm = side[0];
        let tip = if d.neck == Neck::Straps { [neck.half_width + 11.0, top - 1.0] } else { [0.5 * b.shoulder - if bare { 14.0 } else { -4.0 }, b.y_shoulder + 2.0] };
        right.push(tip);
        let bend = if d.neck == Neck::Straps { [[tip[0] + 1.0, tip[1] - 150.0], [tip[0] + 6.0, arm[1] + 6.0]] } else { [[tip[0] - 14.0, tip[1] - 45.0], [arm[0] - 20.0, arm[1] + 24.0]] };
        right.extend(curve([tip, bend[0], bend[1], arm], 6).into_iter().skip(1));
        if c.sleeve > 0.0 {
            let (root, dir) = arm_axis(b);
            let across = [-dir[1], dir[0]];
            let cuff = c.cuff.filter(|_| !d.kind.has_legs());
            let long = c.sleeve - cuff.map_or(0.0, |x| x.deep);
            let (w0, w1) = (0.5 * c.sleeve_top / 2.5, 0.5 * c.sleeve_hem / 2.5);
            let at = |along: f64, w: f64| [root[0] + dir[0] * along + across[0] * w - 6.0, root[1] + dir[1] * along + across[1] * w];
            let mid = w0 + (w1 - w0) * 0.35;
            let sleeve = vec![[tip[0] - 6.0, tip[1] + 2.0], at(0.18 * long, 0.92 * w0), at(0.6 * long, mid), at(long, w1), at(long, -w1), at(0.6 * long, -mid), [arm[0] - 12.0, arm[1] - 8.0]];
            both(&mut out, Role::Cloth, true, sleeve);
            if let Some(x) = cuff {
                let w = 0.5 * x.girth / 2.5;
                both(&mut out, Role::Cloth, true, vec![at(long, w), at(c.sleeve, w), at(c.sleeve, -w), at(long, -w)]);
            }
        }
    } else {
        right.push([0.0, b.y_waist - 5.0]);
        right.push([waist, b.y_waist]);
        side.remove(0);
    }
    right.extend(side.iter().copied().skip(usize::from(bodice)));
    right.extend(hem_line.into_iter().skip(1));
    symmetric(&mut out, Role::Cloth, right);
    if let Some(neck) = c.neck.as_ref().filter(|_| d.neck.is_collar()) {
        on_neck(d, b, neck.half_width, neck.front_drop, neck.collar.max(35.0), top, &mut out);
    }
    closing(d, b, open_from, y_hem - if d.kind == Kind::Vest { 4.0 } else { sag }, &mut out);
    pockets(&p, b, &mut out);
    if d.kind.is_skirt() {
        band_across(b, c.waist, false, &mut out);
    }
    if band > 0.0 {
        let w = side[side.len() - 2][0];
        out.push(Stroke { role: Role::Line, closed: false, points: vec![[-w, end], [0.0, end - sag], [w, end]] });
    }
    if d.kind != Kind::AoDai && c.y_slit > c.y_hem + 20.0 {
        let x = fold(c.girth(b, c.y_slit), c.y_slit);
        both(&mut out, Role::Line, false, vec![[x - 8.0, c.y_slit], [hem - 22.0, y_hem - 0.2 * sag]]);
    }
    for (i, (y, _)) in below.iter().enumerate() {
        let w = side.iter().find(|q| q[1] == *y).map_or(hem, |q| q[0]);
        out.push(Stroke { role: Role::Line, closed: false, points: curve([[-w, *y], [-0.5 * w, y - 12.0], [0.5 * w, y - 12.0], [w, *y]], 8) });
        for k in 0..7 {
            let x = w * (k as f64 + 0.35 + 0.3 * i as f64) / 7.0;
            both(&mut out, Role::Line, false, vec![[x, y - 11.0], [1.05 * x, y - 11.0 - if k % 2 == 0 { 70.0 } else { 42.0 }]]);
        }
    }
    if let Some(wide) = p.pieces[0].pleat {
        let n = (0.25 * c.waist / wide).round().max(3.0) as usize;
        for k in 0..n {
            let t = (std::f64::consts::FRAC_PI_2 * (k as f64 + 0.5) / n as f64).sin();
            both(&mut out, Role::Line, false, vec![[t * waist, b.y_waist - 38.0], [t * side.iter().find(|q| q[1] <= b.y_hip + 1.0).map_or(hem, |q| q[0]), b.y_hip], [t * hem, y_hem - sag * (1.0 - t * t)]]);
        }
    }
    let folds = if d.kind.is_top() || d.kind.has_legs() || matches!(d.kind, Kind::Pleated | Kind::Tiered) { 0 } else { (d.get(Knob::Flare) / 22.0).round() as usize };
    let start = if y_hem < b.y_hip { b.y_hip - 0.25 * (b.y_hip - y_hem) } else { y_hem };
    for k in 0..folds {
        let t = (k as f64 + 0.6) / folds as f64;
        let x0 = 0.8 * t * fold(c.hip, b.y_hip);
        let x1 = 0.92 * t * hem;
        both(&mut out, Role::Line, false, curve([[x0, start - 30.0 * t], [x0, start - 0.35 * (start - y_hem)], [x1, y_hem + 0.3 * (start - y_hem)], [x1, y_hem - 0.5 * sag]], 6));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloth(d: &Design, b: &Body) -> Vec<[f64; 2]> {
        sketch(d, b).into_iter().filter(|s| s.role == Role::Cloth).flat_map(|s| s.points).collect()
    }

    #[test]
    fn the_picture_follows_the_knobs() {
        let b = Body::default();
        let low = |d: &Design| cloth(d, &b).iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        let wide = |d: &Design| cloth(d, &b).iter().filter(|p| p[1] < b.y_hip).map(|p| p[0]).fold(0.0, f64::max);
        let d = Design::new(Kind::Dress);
        assert!(low(&d.clone().with(Knob::Length, 90.0)) < low(&d) - 100.0);
        assert!(wide(&d.clone().with(Knob::Flare, 100.0)) > wide(&d) + 40.0);
    }

    #[test]
    fn both_halves_match_and_every_number_is_finite() {
        let b = Body::default();
        for kind in Kind::ALL {
            for v in [0.0, 50.0, 100.0] {
                let mut d = Design::new(kind);
                for k in kind.knobs() {
                    d.set(*k, v);
                }
                let points = cloth(&d, &b);
                assert!(points.iter().flatten().all(|x| x.is_finite()));
                let sum: f64 = points.iter().map(|p| p[0]).sum();
                assert!(sum.abs() < 1e-6, "{kind:?} leans by {sum}");
            }
        }
    }
}
