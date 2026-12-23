use super::outline::far;
use super::*;
use crate::ideas::Dice;
use crate::{repair, Body, Neck, KNOBS};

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
        let b = bodies[i % bodies.len()].clone();
        let mut d = Design::new(Kind::ALL[(dice.unit() * 5.0) as usize % 5]);
        for k in KNOBS {
            d.set(k, 100.0 * dice.unit());
        }
        d.neck = Neck::ALL[(dice.unit() * 5.0) as usize % 5];
        d.stretch = if dice.unit() < 0.3 { 0.25 } else { 0.0 };
        (repair(&d, &b, None).0, b)
    })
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
        let sum = |edge: &str| p.pieces.iter().map(|x| x.outline.length(edge)).sum::<f64>();
        let close = |have: f64, want: f64, what: &str| assert!((have / want - 1.0).abs() < 0.025, "{what} is {have:.0}, not {want:.0}, in {d:?} on {b:?}");
        match d.kind {
            Kind::Trousers => {
                close(sum("hem"), 2.0 * c.leg_hem, "the leg hem");
            }
            _ => {
                let hem = p.pieces.iter().filter(|x| !matches!(x.part, Part::Sleeve)).filter(|x| !p.seams.iter().flat_map(|s| &s.b).any(|s| s.edge == "hem" && p.pieces[s.piece] == **x));
                close(hem.map(|x| x.outline.length("hem")).sum(), c.hem, "the hem");
            }
        }
        if d.kind.has_bodice() {
            let (front, back) = (&p.pieces[0].outline, &p.pieces[1].outline);
            let across = |o: &Outline| { let s = o.trace("side_r"); 2.0 * s[s.len() - 1][0] };
            close(across(front) + across(back), c.bust, "the bust");
            let n = c.neck.as_ref().expect("a bodice has a neck");
            let edge = |o: &Outline| o.length("neck_r") + o.length("neck_l");
            close(edge(front) + edge(back), n.edge, "the neck");
        }
        if c.sleeve > 0.0 {
            let s = p.pieces.iter().find(|x| x.part == Part::Sleeve).expect("a sleeve");
            close(s.outline.length("hem"), c.sleeve_hem, "the sleeve hem");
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
