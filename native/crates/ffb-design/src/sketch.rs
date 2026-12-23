use crate::cut::along;
use crate::{pattern, Body, Design, Kind, Knob, Neck};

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
        _ => curve([[half, top], [half - 2.0, top - 0.55 * drop], [0.55 * half, low], [0.0, low]], 10),
    }
}

/// A flat front view of the design on the person, for choosing between ideas without a simulation.
pub fn sketch(d: &Design, b: &Body) -> Vec<Stroke> {
    let c = pattern(d, b).cut;
    let mut out = Vec::new();
    person(b, &mut out);
    if d.kind == Kind::AoDai {
        trousers_under(b, &mut out);
    }
    let fold = |girth: f64, y: f64| {
        let calm = 1.25 * b.hip;
        let shown = if girth > calm { calm + (girth - calm) * 0.42 } else { girth };
        0.5 * seen(shown).max(seen(b.trunk(y.max(b.y_hip))) * if y < b.y_hip { 0.0 } else { 1.0 })
    };
    if d.kind == Kind::Trousers {
        let top = b.y_waist;
        let centre = |y: f64| 0.5 * b.leg(b.y_crotch) / std::f64::consts::PI + 4.0 - 0.02 * (b.y_crotch - y);
        let leg = |y: f64| 0.5 * (c.thigh + (c.leg_hem - c.thigh) * ((b.y_crotch - y) / (b.y_crotch - c.y_hem).max(1.0)).clamp(0.0, 1.0)) / 2.45;
        let mut right = vec![[0.0, top - 6.0], [fold(c.waist, top), top], [fold(c.hip, b.y_hip), b.y_hip]];
        for k in 1..=6 {
            let y = b.y_crotch + (c.y_hem - b.y_crotch) * k as f64 / 6.0;
            right.push([centre(y) + leg(y), y]);
        }
        for k in (0..=6).rev() {
            let y = b.y_crotch + (c.y_hem - b.y_crotch) * k as f64 / 6.0;
            right.push([(centre(y) - leg(y)).max(0.0), y]);
        }
        right.push([0.0, b.y_crotch]);
        both(&mut out, Role::Cloth, true, right);
        let w = fold(c.waist, top);
        out.push(Stroke { role: Role::Line, closed: false, points: vec![[-w - 1.0, top - 34.0], [0.0, top - 40.0], [w + 1.0, top - 34.0]] });
        both(&mut out, Role::Line, false, vec![[centre(b.y_knee), b.y_crotch - 40.0], [centre(c.y_hem), c.y_hem]]);
        return out;
    }
    let bodice = d.kind.has_bodice();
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
    marks.retain(|y| *y > c.y_hem + 5.0);
    let open = |y: f64| if d.kind == Kind::AoDai && c.y_slit > c.y_hem + 20.0 { (4.0 + 0.10 * (c.y_slit - y)).clamp(0.0, 34.0) } else { 0.0 };
    for y in marks {
        side.push([fold(c.girth(b, y), y) - if y < c.y_slit { open(y) } else { 0.0 }, y]);
    }
    let hem = fold(c.hem, c.y_hem) - open(c.y_hem);
    side.push([hem, c.y_hem]);
    let sag = (0.05 * hem).min(26.0);
    let hem_line = curve([[hem, c.y_hem], [0.6 * hem, c.y_hem - sag], [0.3 * hem, c.y_hem - sag], [0.0, c.y_hem - sag]], 8);
    let mut right: Vec<[f64; 2]> = Vec::new();
    let mut collar: Option<Vec<[f64; 2]>> = None;
    if let Some(neck) = &c.neck {
        let top = b.y_shoulder + 22.0;
        let mut edge = neck_edge(d, neck.half_width, neck.front_drop * if neck.collar > 0.0 { 0.55 } else { 1.0 }, top);
        edge.reverse();
        right.extend(edge.iter().copied());
        let bare = c.sleeve <= 0.0;
        let tip = [0.5 * b.shoulder - if bare { 14.0 } else { -4.0 }, b.y_shoulder + 2.0];
        right.push(tip);
        let arm = side[0];
        right.extend(curve([tip, [tip[0] - 14.0, tip[1] - 45.0], [arm[0] - 20.0, arm[1] + 24.0], arm], 6).into_iter().skip(1));
        if c.sleeve > 0.0 {
            let (root, dir) = arm_axis(b);
            let across = [-dir[1], dir[0]];
            let (w0, w1) = (0.5 * c.sleeve_top / 2.5, 0.5 * c.sleeve_hem / 2.5);
            let end = [root[0] + dir[0] * c.sleeve - 6.0, root[1] + dir[1] * c.sleeve];
            let elbow = |t: f64, w: f64| [root[0] + dir[0] * c.sleeve * t + across[0] * w - 6.0, root[1] + dir[1] * c.sleeve * t + across[1] * w];
            let mid = w0 + (w1 - w0) * 0.35;
            let sleeve = vec![[tip[0] - 6.0, tip[1] + 2.0], elbow(0.18, 0.92 * w0), elbow(0.6, mid), [end[0] + across[0] * w1, end[1] + across[1] * w1], [end[0] - across[0] * w1, end[1] - across[1] * w1], elbow(0.6, -mid), [arm[0] - 12.0, arm[1] - 8.0]];
            both(&mut out, Role::Cloth, true, sleeve);
        }
        if neck.collar > 0.0 {
            let w = neck.half_width;
            collar = Some(vec![[0.0, top - 0.55 * neck.front_drop], [0.6 * w, top - 0.42 * neck.front_drop], [w + 1.0, top], [w - 6.0, top + neck.collar], [0.45 * w, top + 0.45 * neck.collar], [4.0, top + 0.3 * neck.collar]]);
        }
    } else {
        right.push([0.0, b.y_waist - 5.0]);
        right.push([side[0][0], b.y_waist]);
        side.remove(0);
    }
    right.extend(side.iter().copied().skip(usize::from(bodice)));
    right.extend(hem_line.into_iter().skip(1));
    symmetric(&mut out, Role::Cloth, right);
    if let Some(right) = collar {
        symmetric(&mut out, Role::Cloth, right);
    }
    if d.kind == Kind::Skirt {
        let w = side.first().map_or(120.0, |p| p[0]).min(fold(c.waist, b.y_waist));
        out.push(Stroke { role: Role::Line, closed: false, points: vec![[-w - 2.0, b.y_waist - 32.0], [0.0, b.y_waist - 38.0], [w + 2.0, b.y_waist - 32.0]] });
    }
    if d.kind != Kind::AoDai && c.y_slit > c.y_hem + 20.0 {
        let x = fold(c.girth(b, c.y_slit), c.y_slit);
        both(&mut out, Role::Line, false, vec![[x - 8.0, c.y_slit], [hem - 22.0, c.y_hem - 0.2 * sag]]);
    }
    let folds = if d.kind == Kind::Top { 0 } else { (d.get(Knob::Flare) / 22.0).round() as usize };
    let start = if c.y_hem < b.y_hip { b.y_hip - 0.25 * (b.y_hip - c.y_hem) } else { c.y_hem };
    for k in 0..folds {
        let t = (k as f64 + 0.6) / folds as f64;
        let x0 = 0.8 * t * fold(c.hip, b.y_hip);
        let x1 = 0.92 * t * hem;
        both(&mut out, Role::Line, false, curve([[x0, start - 30.0 * t], [x0, start - 0.35 * (start - c.y_hem)], [x1, c.y_hem + 0.3 * (start - c.y_hem)], [x1, c.y_hem - 0.5 * sag]], 6));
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
