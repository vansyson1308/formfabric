use super::outline::far;
use super::*;
use crate::ideas::Dice;
use crate::{repair, Body, KNOBS};

fn people() -> Vec<Body> {
    vec![
        Body::default(),
        Body::from_tape(1480.0, 780.0, 620.0, 840.0, 310.0),
        Body::from_tape(1750.0, 1000.0, 880.0, 1020.0, 390.0),
        Body::from_tape(1600.0, 1180.0, 1080.0, 1220.0, 400.0),
        Body::from_tape(1700.0, 960.0, 1020.0, 980.0, 400.0),
    ]
}

/// Designs a person can wear, drawn at random over every kind and body.
fn worn(count: usize) -> impl Iterator<Item = (Design, Body)> {
    let mut dice = Dice::new(11);
    let bodies = people();
    (0..count).map(move |i| {
        let b = bodies[i / Kind::ALL.len() % bodies.len()].clone();
        let mut d = Design::new(Kind::ALL[i % Kind::ALL.len()]);
        for k in KNOBS {
            d.set(k, 100.0 * dice.unit());
        }
        if let Some(n) = d.kind.necks().get((dice.unit() * d.kind.necks().len() as f64) as usize) {
            d.neck = *n;
        }
        d.stretch = if dice.unit() < 0.3 { 0.25 } else { 0.0 };
        (repair(&d, &b, None).0, b)
    })
}

/// A figure that curves from the waist to the hip and the bust as people do, rounder than a straight line.
struct Curved(Body);

impl Form for Curved {
    fn body(&self) -> &Body {
        &self.0
    }

    fn around(&self, y: f64) -> f64 {
        let b = &self.0;
        let (end, girth) = if y < b.y_waist { (b.y_hip, b.hip) } else { (b.y_bust, b.bust) };
        let t = ((y - b.y_waist) / (end - b.y_waist)).clamp(0.0, 1.0);
        b.waist + (girth - b.waist) * (t * std::f64::consts::FRAC_PI_2).sin()
    }
}

fn piece(p: &Pattern, part: Part) -> &Piece {
    p.pieces.iter().find(|x| x.part == part && x.side >= 0).unwrap_or_else(|| panic!("no {part:?}"))
}

fn area(line: &[P]) -> f64 {
    (0..line.len()).map(|i| { let (a, b) = (line[i], line[(i + 1) % line.len()]); 0.5 * (a[0] * b[1] - b[0] * a[1]) }).sum()
}

fn crosses(line: &[P]) -> bool {
    let turn = |o: P, a: P, b: P| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let n = line.len();
    (0..n).any(|i| {
        let (a, b) = (line[i], line[(i + 1) % n]);
        (i + 2..n).filter(|j| (j + 1) % n != i).any(|j| {
            let (c, d) = (line[j], line[(j + 1) % n]);
            turn(a, b, c) * turn(a, b, d) < -1e-9 && turn(c, d, a) * turn(c, d, b) < -1e-9
        })
    })
}

#[test]
fn every_piece_is_a_simple_outline_with_all_its_edges_named() {
    for (d, b) in worn(1500) {
        for p in &pattern(&d, &b).pieces {
            let line = p.outline.line();
            assert!(line.iter().flatten().all(|v| v.is_finite()), "{:?} of {d:?}", p.part);
            assert!(area(&line) > 1000.0, "{:?} of {d:?} on {b:?}", p.part);
            assert!(!crosses(&line), "{:?} {} of {d:?} on {b:?}", p.part, p.side);
            let named: usize = p.outline.edges.iter().map(|e| e.count).sum();
            assert_eq!(named, p.outline.nodes.len(), "{:?} of {d:?}", p.part);
            let mut next = 0;
            for e in &p.outline.edges {
                assert_eq!(e.first, next, "{} on {:?} {} of {d:?}", e.name, p.part, p.side);
                next += e.count;
            }
            for (edge, _) in &p.notches {
                assert!(p.outline.edge(edge).is_some(), "{edge} on {:?}", p.part);
            }
        }
    }
}

#[test]
fn the_two_sides_of_every_seam_have_the_same_length() {
    for (d, b) in worn(1500) {
        let p = pattern(&d, &b);
        for s in &p.seams {
            let (one, two) = (p.side(&s.a), p.side(&s.b));
            assert!(one > 10.0 && two > 10.0, "{} of {d:?} on {b:?}", s.name);
            let ease = one / two - 1.0;
            if s.gathered {
                assert!((-0.012..0.75).contains(&ease), "{} gathers {one:.1} into {two:.1} in {d:?} on {b:?}", s.name);
                continue;
            }
            let most = if s.name.starts_with("armhole") { 0.06 } else { 0.012 };
            assert!(ease.abs() < most, "{} is {one:.1} against {two:.1} in {d:?} on {b:?}", s.name);
        }
    }
}

#[test]
fn seams_run_against_each_other() {
    for (d, b) in worn(200) {
        let p = pattern(&d, &b);
        for s in p.seams.iter().filter(|s| s.meets && s.name.contains("side")) {
            let ends = |x: &Span| { let l = p.pieces[x.piece].outline.trace(x.edge); (l[0][1], l[l.len() - 1][1]) };
            let ((a0, a1), (b0, b1)) = (ends(&s.a[0]), ends(&s.b[0]));
            assert!((a1 - a0) * (b1 - b0) < 0.0, "{} of {d:?}", s.name);
        }
    }
}

#[test]
fn the_pattern_has_the_finished_sizes_the_cut_promises() {
    for (d, b) in worn(1500) {
        let p = pattern(&d, &b);
        let c = &p.cut;
        let close = |have: f64, want: f64, what: &str| assert!((have / want - 1.0).abs() < 0.025, "{what} is {have:.0}, not {want:.0}, in {d:?} on {b:?}");
        match d.kind {
            Kind::Trousers | Kind::Joggers | Kind::Jumpsuit => {
                let legs = |edge: &str| p.pieces.iter().filter(|x| matches!(x.part, Part::LegFront | Part::LegBack)).map(|x| x.outline.length(edge)).sum::<f64>();
                close(legs("hem"), 2.0 * c.leg_hem, "the leg hem");
                if d.kind != Kind::Jumpsuit {
                    close(legs("waist"), c.waist_cut, "the waist");
                }
                let (front, back) = (piece(&p, Part::LegFront), piece(&p, Part::LegBack));
                let node = |x: &Piece, y: f64| x.outline.trace("side").iter().map(|q| (q[0].abs(), (q[1] - y).abs())).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0.0, |q| q.0);
                let hip = (b.y_hip - front.level).min(-80.0);
                close(2.0 * (node(front, hip) + node(back, hip)), c.hip, "the hip");
                let fork = |x: &Piece| x.outline.trace("rise").iter().map(|q| q[0].abs()).fold(0.0, f64::max);
                let thigh = 0.5 * c.hip + fork(front) + fork(back);
                assert!(thigh >= 0.975 * c.thigh.min(0.5 * c.hip + 0.24 * b.hip) && thigh > b.thigh * (1.0 - 0.35 * d.stretch), "the thigh is {thigh:.0} in {d:?} on {b:?}");
                let low = front.outline.line().iter().map(|q| q[1]).fold(f64::MAX, f64::min);
                assert!((front.level + low - c.y_hem - if d.kind == Kind::Joggers { 60.0 } else { 0.0 }).abs() < 0.5, "the hem of {d:?}");
            }
            Kind::Skirt => {
                close(piece(&p, Part::Waistband).outline.length("top"), c.waist, "the waistband");
                let hip = |part: Part| piece(&p, part).half_at(b.y_hip).unwrap_or(0.0);
                assert!(c.hip < 1.02 * cut(&d, &b).hip || d.get(Knob::Flare) > 0.0, "the hip of {d:?}");
                close(2.0 * (hip(Part::SkirtFront) + hip(Part::SkirtBack)), c.hip, "the hip");
                close(piece(&p, Part::SkirtFront).outline.length("hem") + piece(&p, Part::SkirtBack).outline.length("hem"), c.hem, "the hem");
            }
            // Its front ends in two points, longer than the line round the body.
            Kind::Vest => {}
            _ => {
                let hem = p.pieces.iter().filter(|x| !matches!(x.part, Part::Sleeve | Part::Cuff)).filter(|x| !p.seams.iter().flat_map(|s| s.a.iter().chain(&s.b)).any(|s| s.edge == "hem" && p.pieces[s.piece] == **x));
                close(hem.map(|x| x.outline.length("hem")).sum(), c.hem, "the hem");
            }
        }
        if d.kind.has_bodice() {
            let (front, back) = (&p.pieces[0].outline, &p.pieces[1].outline);
            let across = |o: &Outline| { let s = o.trace("side_r"); 2.0 * s[s.len() - 1][0] };
            close(across(front) + across(back), c.bust, "the bust");
            let n = c.neck.as_ref().expect("a bodice has a neck");
            let edge = |o: &Outline| o.length("neck_r") + o.length("neck_l");
            let other = if d.front() == crate::Front::Whole { 0.0 } else { edge(&p.pieces[2].outline) };
            close(edge(front) + edge(back) + other, n.edge, "the neck");
        }
        if c.sleeve > 0.0 {
            let s = p.pieces.iter().find(|x| x.part == Part::Sleeve).expect("a sleeve");
            close(s.outline.length("hem"), c.sleeve_hem, "the sleeve hem");
            let along: Vec<f64> = s.outline.line().iter().map(|q| q[1]).collect();
            close(along.iter().copied().fold(f64::MIN, f64::max) - along.iter().copied().fold(f64::MAX, f64::min), c.sleeve - c.cuff.map_or(0.0, |x| x.deep), "the sleeve");
            let asked = cut(&d, &b).sleeve;
            assert!(c.sleeve < asked + 1.0 || (asked < 75.0 && c.sleeve < 76.0), "a sleeve of {:.0} instead of {asked:.0} in {d:?}", c.sleeve);
        }
    }
}

#[test]
fn the_cloth_goes_round_a_curved_body_at_every_height() {
    for (d, b) in worn(1500).filter(|(d, _)| !d.kind.has_legs()) {
        let form = Curved(b);
        let p = pattern(&d, &form);
        let b = &form.0;
        let snug = 1.0 - 0.35 * d.stretch;
        for y in (b.y_hip.ceil() as i64..b.y_bust.floor() as i64 - 40).step_by(7).map(|y| y as f64) {
            let have: Vec<f64> = p.pieces.iter().filter(|x| x.side == 0 && !matches!(x.part, Part::Collar | Part::ShirtCollar | Part::Waistband | Part::Pocket)).filter_map(|x| x.half_at(y)).collect();
            if have.len() < 2 {
                continue;
            }
            let cloth = 2.0 * have.iter().sum::<f64>() / (have.len() / 2) as f64;
            assert!(cloth > snug * form.around(y), "{cloth:.0} mm of cloth round {:.0} mm, {:.0} mm from the waist, in {d:?} on {b:?}", form.around(y), y - b.y_waist);
        }
    }
}

#[test]
fn a_top_that_ends_above_the_hip_goes_round_the_body_at_its_hem() {
    for b in people() {
        for (length, fit) in (0..40).map(|k| (3.0 + f64::from(k % 10) * 4.0, 5.0 + 25.0 * f64::from(k / 10))) {
            let form = Curved(b.clone());
            let d = repair(&Design::new(Kind::Top).with(Knob::Length, length).with(Knob::Fit, fit).with(Knob::Waist, 100.0).with(Knob::Flare, 0.0), &b, None).0;
            let c = pattern(&d, &form).cut;
            assert!(c.hem > (1.0 - 0.35 * d.stretch) * form.around(c.y_hem) + 5.0, "{:.0} round {:.0} in {d:?} on {b:?}", c.hem, form.around(c.y_hem));
        }
    }
}

#[test]
fn a_skirt_is_as_wide_at_the_top_as_the_body_under_it() {
    for (d, b) in worn(600).filter(|(d, _)| d.kind == Kind::Skirt) {
        let form = Curved(b);
        let p = pattern(&d, &form);
        let front = piece(&p, Part::SkirtFront);
        let top = 2.0 * (front.outline.length("top_r") + piece(&p, Part::SkirtBack).outline.length("top_r"));
        assert!(top > form.around(front.level) + 6.0, "{top:.0} round {:.0} in {d:?}", form.around(front.level));
    }
}

#[test]
fn shorts_can_be_as_short_and_as_loose_as_the_knobs_go() {
    for b in people() {
        for (fit, length, flare) in (0..216).map(|k| (20.0 * f64::from(k % 6), 3.0 * f64::from(k / 6 % 6), 20.0 * f64::from(k / 36))) {
            let d = Design::new(Kind::Trousers).with(Knob::Fit, fit).with(Knob::Length, length).with(Knob::Flare, flare);
            let p = pattern(&d, &b);
            for s in &p.seams {
                let (one, two) = (p.side(&s.a), p.side(&s.b));
                assert!((one / two - 1.0).abs() < 0.012, "{} is {one:.1} against {two:.1} in {d:?} on {b:?}", s.name);
            }
            let fork = |part: Part| piece(&p, part).outline.trace("inseam").iter().map(|q| q[1]).fold(f64::MIN, f64::max);
            assert!((fork(Part::LegFront) - fork(Part::LegBack)).abs() < 26.0, "the crotch of {d:?} on {b:?}");
            assert!((p.cut.y_hem - cut(&d, &b).y_hem).abs() < 45.0, "the hem of {d:?}");
        }
    }
}

#[test]
fn the_right_side_is_the_left_side_turned_over() {
    for (d, b) in worn(300) {
        let p = pattern(&d, &b);
        for left in p.pieces.iter().filter(|x| x.side > 0 && (x.part != Part::Pocket || d.kind != Kind::Shirt)) {
            let right = p.pieces.iter().find(|x| x.side < 0 && x.part == left.part).expect("the other side");
            for e in &left.outline.edges {
                let (one, mut two) = (left.outline.trace(e.name), right.outline.trace(e.name));
                two.reverse();
                assert_eq!(one.len(), two.len());
                assert!(one.iter().zip(&two).all(|(q, r)| far([-q[0], q[1]], *r) < 1e-6), "{} of {:?} in {d:?}", e.name, left.part);
            }
        }
    }
}

#[test]
fn the_armhole_lets_the_arm_through() {
    for (d, b) in worn(1500).filter(|(d, _)| d.kind.has_bodice()) {
        let p = pattern(&d, &b);
        let round = p.pieces[0].outline.length("armhole_r") + p.pieces[1].outline.length("armhole_l");
        assert!(round > 1.2 * b.bicep, "{round:.0} for an arm of {:.0} in {d:?}", b.bicep);
    }
}

#[test]
fn a_piece_across_the_middle_is_the_same_on_both_sides() {
    for (d, b) in worn(300) {
        for p in pattern(&d, &b).pieces.iter().filter(|p| p.side == 0) {
            let line = p.outline.line();
            for q in line.iter().step_by(5) {
                let near = line.iter().map(|o| far([-q[0], q[1]], *o)).fold(f64::MAX, f64::min);
                assert!(near < 25.0, "{:?} of {d:?}", p.part);
            }
        }
    }
}

#[test]
fn a_flared_skirt_is_part_of_a_ring_that_lies_flat_again_when_unbent() {
    let b = Body::default();
    let p = pattern(&Design::new(Kind::Skirt).with(Knob::Flare, 100.0), &b);
    let front = &p.pieces[0];
    assert!(front.fan.is_some());
    let top: Vec<P> = front.outline.trace("top_r").into_iter().map(|q| front.unfanned(q)).collect();
    assert!(top.iter().all(|q| q[1].abs() < 0.5), "{top:?}");
    assert!((top[0][0] - front.outline.length("top_r")).abs() < 1.0);
    let hem = front.outline.trace("hem").into_iter().map(|q| front.unfanned(q)[1]);
    let depth = p.cut.y_hem - front.level;
    assert!(hem.into_iter().all(|y| (y - depth).abs() < 1.0));
}

#[test]
fn an_ao_dai_has_two_panels_open_at_the_sides_long_sleeves_and_a_stand_collar() {
    let b = Body::default();
    let p = pattern(&Design::new(Kind::AoDai), &b);
    let parts: Vec<Part> = p.pieces.iter().map(|x| x.part).collect();
    assert_eq!(parts, [Part::Front, Part::Back, Part::Sleeve, Part::Sleeve, Part::Collar]);
    let open = p.pieces[0].outline.length("slit_r");
    assert!(open > 600.0, "{open}");
    assert!(p.seams.iter().all(|s| s.a.iter().chain(&s.b).all(|x| !x.edge.starts_with("slit"))));
}

#[test]
fn a_dress_with_a_wide_skirt_is_cut_apart_at_the_waist() {
    let b = Body::default();
    let of = |flare: f64| pattern(&Design::new(Kind::Dress).with(Knob::Flare, flare), &b).pieces.len();
    assert_eq!((of(20.0), of(100.0)), (2, 4));
}
