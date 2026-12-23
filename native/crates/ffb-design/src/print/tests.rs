use super::*;
use crate::ideas::Dice;
use crate::{repair, Body, Kind, Knob, KNOBS};

fn worn(count: usize) -> impl Iterator<Item = (Design, Body)> {
    let mut dice = Dice::new(5);
    let bodies = [Body::default(), Body::from_tape(1480.0, 780.0, 620.0, 840.0, 310.0), Body::from_tape(1600.0, 1180.0, 1080.0, 1220.0, 400.0)];
    (0..count).map(move |i| {
        let b = bodies[i % bodies.len()].clone();
        let mut d = Design::new(Kind::ALL[i / 3 % Kind::ALL.len()]);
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

fn papers(d: &Design, b: &Body) -> Vec<Template> {
    let p = pattern(d, b);
    let whole = Whole { design: d, pattern: &p, waist: b.y_waist, hip: b.y_hip };
    p.pieces.iter().filter_map(|q| template(q, &whole, Lang::Vi)).collect()
}

fn area(line: &[P]) -> f64 {
    (0..line.len()).map(|i| { let (a, b) = (line[i], line[(i + 1) % line.len()]); 0.5 * (a[0] * b[1] - b[0] * a[1]) }).sum()
}

/// Distance from a point to a closed line.
fn off(q: P, line: &[P]) -> f64 {
    (0..line.len())
        .map(|i| {
            let (a, b) = (line[i], line[(i + 1) % line.len()]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            (q[0] - a[0] - t * dx).hypot(q[1] - a[1] - t * dy)
        })
        .fold(f64::MAX, f64::min)
}

fn crosses(line: &[P]) -> Option<P> {
    let turn = |o: P, a: P, b: P| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let n = line.len();
    (0..n).find(|&i| {
        let (a, b) = (line[i], line[(i + 1) % n]);
        (i + 2..n).filter(|j| (j + 1) % n != i).any(|j| {
            let (c, d) = (line[j], line[(j + 1) % n]);
            turn(a, b, c) * turn(a, b, d) < -1e-6 && turn(c, d, a) * turn(c, d, b) < -1e-6
        })
    }).map(|i| line[i])
}

#[test]
fn the_cutting_line_leaves_cloth_outside_every_sewing_line() {
    for (d, b) in worn(600) {
        for t in papers(&d, &b) {
            assert!(area(&t.sew) > 0.0 && area(&t.cut) > area(&t.sew), "{} of {d:?}", t.name);
            assert_eq!(crosses(&t.cut), None, "{} of {d:?} on {b:?}", t.name);
            for q in &t.cut {
                let on_fold = t.fold.is_some_and(|f| q[0] < f[0][0].max(f[1][0]) + 8.0);
                let far = off(*q, &t.sew);
                assert!(on_fold || far > 6.0, "{} of {d:?}: {far:.1} mm at {q:?}", t.name);
                assert!(t.fold.is_none_or(|f| q[0] > f[0][0] - 1e-6), "{} of {d:?} goes over the fold at {q:?}", t.name);
                assert!(far < 90.0, "{} of {d:?}: {far:.1} mm at {q:?}", t.name);
            }
        }
    }
}

#[test]
fn the_paper_sews_to_the_same_girth_as_the_pattern() {
    let b = Body::default();
    for kind in Kind::ALL {
        let d = repair(&Design::new(kind), &b, None).0;
        for (p, t) in pattern(&d, &b).pieces.iter().filter(|p| p.side >= 0 && !(kind == Kind::Joggers && p.part == Part::Waistband)).zip(papers(&d, &b)) {
            // The ends of a collar over a button stand reach 15 mm further than the middle line.
            let more = if p.part == Part::Collar && d.front() == Front::Buttons { 30.0 * p.widths[1].0 } else { 0.0 };
            let whole = area(&p.outline.line()) + more;
            let share = if p.side == 0 { 0.5 } else { 1.0 };
            assert!((area(&t.sew) / (share * whole) - 1.0).abs() < 0.002, "{}", t.name);
        }
    }
}

#[test]
fn no_part_of_a_piece_falls_between_the_pages() {
    for (d, b) in worn(150) {
        let all = papers(&d, &b);
        let s = sheet(&all);
        for (t, q) in all.iter().zip(&s.places) {
            for p in &t.cut {
                let at = [p[0] + q[0], p[1] + q[1]];
                let held = s.pages.iter().any(|(c, r)| { let (low, high) = corners(*c, *r); (0..2).all(|i| at[i] > low[i] - 0.5 && at[i] < high[i] + 0.5) });
                assert!(held, "{} of {d:?} at {at:?}", t.name);
            }
        }
        for (i, (a, qa)) in all.iter().zip(&s.places).enumerate() {
            for (c, qc) in all.iter().zip(&s.places).skip(i + 1) {
                let ((al, ah), (cl, ch)) = (bounds(&a.cut), bounds(&c.cut));
                let apart = (0..2).any(|k| ah[k] + qa[k] <= cl[k] + qc[k] || ch[k] + qc[k] <= al[k] + qa[k]);
                assert!(apart, "{} lies on {} in {d:?}", a.name, c.name);
            }
        }
    }
}

/// The length along a closed line between the points on it nearest to two others, the short way round.
fn along(line: &[P], a: P, b: P) -> f64 {
    let n = line.len();
    let near = |q: P| (0..n).min_by(|i, j| { let f = |k: usize| (line[k][0] - q[0]).hypot(line[k][1] - q[1]); f(*i).total_cmp(&f(*j)) }).unwrap_or(0);
    let step = |k: usize| { let (p, q) = (line[k % n], line[(k + 1) % n]); (p[0] - q[0]).hypot(p[1] - q[1]) };
    let (i, j) = (near(a).min(near(b)), near(a).max(near(b)));
    let one: f64 = (i..j).map(step).sum();
    one.min((0..n).map(step).sum::<f64>() - one)
}

#[test]
fn the_cloth_to_buy_holds_every_piece_on_cloth_folded_once() {
    for (d, b) in worn(400) {
        let all = papers(&d, &b);
        for width in [1500.0, 1150.0] {
            let half = 0.5 * width;
            let size = |t: &Template| { let (low, high) = bounds(&t.cut); [high[0] - low[0], high[1] - low[1]] };
            match cloth(&all, width) {
                None => assert!(all.iter().any(|t| size(t)[0] > half - 15.0), "{d:?} at {width}"),
                Some(metres) => {
                    let mm = 1000.0 * metres;
                    let on_fold: f64 = all.iter().filter(|t| t.fold.is_some()).map(|t| size(t)[1] * t.copies as f64).sum();
                    let laid: f64 = all.iter().map(|t| area(&t.cut) * t.copies as f64).sum();
                    assert!(all.iter().all(|t| size(t)[0] <= half), "{d:?}: a piece is wider than half of {width}");
                    assert!(mm >= on_fold && mm * half >= laid, "{d:?}: {metres} m of {width}");
                    assert!(metres < 9.0, "{d:?}: {metres} m");
                }
            }
        }
        assert!(cloth(&all, narrowest(&all)).is_some(), "{d:?}");
    }
}

#[test]
fn allowances_follow_the_edge() {
    let b = Body::default();
    let gap = |d: &Design, part: Part, edge: &str| {
        let p = pattern(d, &b);
        let line = p.pieces.iter().find(|q| q.part == part && q.side >= 0).map(|q| q.outline.trace(edge)).expect("the edge");
        let t = papers(d, &b).into_iter().find(|t| t.part == part).expect("the paper");
        off(line[line.len() * 3 / 4], &t.cut).round()
    };
    let dress = Design::new(Kind::Dress).with(Knob::Flare, 0.0);
    assert_eq!(gap(&dress, Part::Front, "shoulder_r"), 10.0);
    assert_eq!(gap(&dress, Part::Front, "side_r"), 10.0);
    assert_eq!(gap(&dress, Part::Front, "neck_r"), 7.0);
    assert_eq!(gap(&dress, Part::Front, "armhole_r"), 7.0);
    assert_eq!(gap(&dress, Part::Front, "hem"), 25.0);
    assert_eq!(gap(&dress.clone().with(Knob::Sleeve, 60.0), Part::Front, "armhole_r"), 10.0);
    let full = Design::new(Kind::Dress).with(Knob::Flare, 90.0);
    assert_eq!((gap(&full, Part::Front, "hem"), gap(&full, Part::SkirtFront, "top_r"), gap(&full, Part::SkirtFront, "hem")), (10.0, 10.0, 15.0));
    let dai = Design::new(Kind::AoDai);
    assert_eq!((gap(&dai, Part::Front, "neck_r"), gap(&dai, Part::Front, "slit_r")), (10.0, 15.0));
    assert_eq!(gap(&Design::new(Kind::Trousers), Part::LegBack, "rise"), 10.0);
}

#[test]
fn the_two_halves_of_a_back_that_opens_keep_15_mm_for_the_zip() {
    let b = Body::default();
    let back = papers(&Design::new(Kind::Dress), &b).into_iter().find(|t| t.part == Part::Back).expect("a back");
    assert!((bounds(&back.cut).0[0] + 15.0).abs() < 1e-6 && bounds(&back.sew).0[0].abs() < 1e-6);
}

#[test]
fn marks_that_are_matched_lie_equally_far_from_the_underarm() {
    for sleeve in [30.0, 100.0] {
        let b = Body::default();
        let d = Design::new(Kind::Top).with(Knob::Sleeve, sleeve);
        let p = pattern(&d, &b);
        let all = papers(&d, &b);
        let to_mark = |part: Part, edge: &str, end: bool| {
            let line = p.pieces.iter().find(|q| q.part == part && q.side >= 0).map(|q| q.outline.trace(edge)).expect("the edge");
            let start = if end { line[line.len() - 1] } else { line[0] };
            let t = all.iter().find(|t| t.part == part).expect("the paper");
            t.notches.iter().map(|n| along(&t.sew, start, n[0])).fold(f64::MAX, f64::min)
        };
        let (cap, arm) = (to_mark(Part::Sleeve, "cap_b", false), to_mark(Part::Back, "armhole_r", false));
        assert!((cap / arm - 1.0).abs() < 0.12, "{cap:.0} mm on the sleeve, {arm:.0} mm on the back");
    }
}

#[test]
fn the_waistband_is_marked_where_the_side_seams_meet_it() {
    let b = Body::default();
    let all = papers(&Design::new(Kind::Skirt), &b);
    let of = |part: Part| all.iter().find(|t| t.part == part).expect("the paper");
    let front = of(Part::SkirtFront);
    let corner = front.sew.iter().copied().max_by(|a, b| (a[1] - 0.2 * a[0].min(0.0)).total_cmp(&b[1])).expect("the top");
    let top = along(&front.sew, front.fold.expect("a fold")[0], corner);
    let marks: Vec<f64> = of(Part::Waistband).notches.iter().map(|n| n[0][0]).collect();
    assert_eq!(marks.len(), 1);
    assert!((marks[0] - top).abs() < 3.0, "{} against {top}", marks[0]);
}

#[test]
fn the_zip_covers_the_opening_on_the_paper_and_stops_at_the_hips() {
    let b = Body::default();
    for kind in [Kind::Dress, Kind::AoDai, Kind::Skirt, Kind::Trousers] {
        let d = repair(&Design::new(kind), &b, None).0;
        let all = papers(&d, &b);
        let p = pattern(&d, &b);
        let m = make(&d, &p, &all);
        let back = all.iter().find(|t| t.stops.iter().any(|s| s.1)).expect("a dot");
        let dot = back.stops.iter().find(|s| s.1).expect("a dot").0;
        let top = back.sew.iter().filter(|p| p[0].abs() < 1e-6).map(|p| p[1]).fold(f64::MIN, f64::max);
        let zip = 10.0 * m.zip.expect("a zip");
        assert!(zip >= top - dot[1] && zip < top - dot[1] + 50.0, "{kind:?}: {zip} mm for {:.0} mm", top - dot[1]);
        let waist = if kind == Kind::Dress || kind == Kind::AoDai { b.y_shoulder } else { b.y_waist };
        assert!((top - dot[1] - (waist - b.y_hip)).abs() < 60.0, "{kind:?}: {:.0} mm", top - dot[1]);
        assert!(!m.apart);
    }
}

#[test]
fn a_waist_for_elastic_folds_down_onto_cloth_as_wide_as_itself() {
    let b = Body::default();
    let mut d = Design::new(Kind::Trousers);
    d.opening = false;
    d.stretch = 0.25;
    for t in papers(&d, &b) {
        let level = 0.5 * (bounds(&t.sew).1[1] + t.sew.iter().filter(|p| p[1] > bounds(&t.sew).1[1] - 30.0).map(|p| p[1]).fold(f64::MAX, f64::min));
        let wide = |y: f64| {
            let xs: Vec<f64> = (0..t.cut.len()).filter_map(|i| { let (a, b) = (t.cut[i], t.cut[(i + 1) % t.cut.len()]); ((a[1] - y) * (b[1] - y) < 0.0).then(|| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])) }).collect();
            xs.iter().copied().fold(f64::MIN, f64::max) - xs.iter().copied().fold(f64::MAX, f64::min)
        };
        assert!((wide(level + 22.0) - wide(level - 22.0)).abs() < 9.0, "{}: {:.0} mm above, {:.0} mm below", t.name, wide(level + 22.0), wide(level - 22.0));
    }
}

fn said(d: &Design, b: &Body, l: Lang) -> (Vec<String>, String) {
    let p = pattern(d, b);
    let m = make(d, &p, &papers(d, b));
    (words::steps(&m, l), words::notions(&m, l).join("; "))
}

#[test]
fn the_steps_name_what_is_there_and_nothing_else() {
    for (d, b) in worn(500) {
        let (steps, buy) = said(&d, &b, Lang::En);
        let text = steps.join(" ");
        let all = papers(&d, &b);
        let dot = |zip: bool| all.iter().any(|t| t.stops.iter().any(|s| s.1 == zip));
        let has = |part: Part| all.iter().any(|t| t.part == part);
        assert_eq!(text.contains("where the slit starts"), dot(false), "{d:?}");
        assert_eq!(text.contains("Fold the slit edges"), dot(false), "{d:?}");
        assert_eq!(text.contains("dot down") || text.contains("above the dot") || text.contains("neck down to the dot"), dot(true), "{d:?}");
        let front = d.front();
        let zipped = if front == Front::Whole { d.opening && d.kind != Kind::Joggers } else { front == Front::Zip };
        assert_eq!(buy.to_lowercase().contains("zip"), zipped, "{d:?}");
        assert_eq!(text.contains("buttonholes"), buy.contains("buttons"), "{d:?}: {buy}");
        assert_eq!(text.contains("Iron the pleats"), d.kind == Kind::Pleated, "{d:?}");
        assert_eq!(text.contains("hood"), has(Part::Hood), "{d:?}");
        assert_eq!(text.contains("pocket"), has(Part::Pocket), "{d:?}");
        assert_eq!(buy.contains("Rib knit"), has(Part::BandBack) || has(Part::LegCuff), "{d:?}");
        assert_eq!(text.contains("sleeves in"), has(Part::Sleeve), "{d:?}");
        assert_eq!(text.contains("collar"), has(Part::Collar), "{d:?}");
        assert_eq!(text.contains("waistband"), has(Part::Waistband), "{d:?}");
        assert_eq!(text.contains("Bind the neck"), d.kind.has_bodice() && !has(Part::Collar) && !has(Part::Hood), "{d:?}");
        assert_eq!(text.contains("elastic"), d.elastic(), "{d:?}");
        assert_eq!(text.contains("dot at the back"), d.kind.has_legs() && dot(true), "{d:?}");
        assert!(!text.contains("the same way") || text.contains("Bind the neck"), "{d:?}");
        assert_eq!(buy.contains("interfacing"), text.contains("interfacing"), "{d:?}");
        assert_eq!(buy.contains("hook"), text.contains("hook"), "{d:?}: {buy}");
    }
}

#[test]
fn the_steps_come_in_an_order_that_can_be_sewn() {
    let b = Body::default();
    let order = |d: &Design, marks: &[&str]| {
        let (steps, _) = said(d, &b, Lang::En);
        let at: Vec<usize> = marks.iter().map(|m| steps.iter().position(|s| s.contains(m)).unwrap_or_else(|| panic!("no step says {m}: {steps:?}"))).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{marks:?} are at {at:?}");
    };
    order(&Design::new(Kind::AoDai), &["Wash", "Cut along", "shoulders", "sleeves in", "Sew each side", "Sew the zip in", "collar pieces together", "Add the hook", "Fold the slit", "turn the hem up 2.5 cm"]);
    order(&Design::new(Kind::Dress).with(Knob::Flare, 90.0).with(Knob::Slit, 60.0), &["Bind the neck", "Bind the armholes", "Sew the side seams.", "skirt from the waist down to the dot", "Join the skirt", "Sew the zip in", "turn the hem up 1.5 cm"]);
    order(&Design::new(Kind::Skirt), &["Sew the zip in", "side seams", "waistband piece", "Add the hook", "turn the hem"]);
    let mut shirt = Design::new(Kind::Shirt);
    order(&shirt, &["Turn the top of each pocket", "along both front edges", "shoulders", "sleeves in", "mark 8 cm above", "from the mark through", "Hem the opening", "piece of the collar fall", "between the two layers of the stand", "to the neck", "buttonholes", "turn the hem"]);
    shirt.neck = crate::Neck::Stand;
    order(&shirt, &["onto one collar piece", "edges of the button stands"]);
    order(&Design::new(Kind::Hoodie), &["slanted edges", "shoulders", "sleeves in", "from the cuff", "into a ring", "hem bands", "over the head", "hood to the neck"]);
    order(&Design::new(Kind::Jacket), &["shoulders", "hem bands", "onto one collar piece", "middle lines of the fronts", "comes apart"]);
    order(&Design::new(Kind::Jumpsuit), &["side seams", "inner leg", "dot at the back", "Join the legs", "neck down to the dot"]);
    order(&Design::new(Kind::Pleated), &["and sew it now", "Iron the pleats", "Sew the zip in", "side seams", "waistband piece"]);
    order(&Design::new(Kind::Tiered), &["Sew the zip in", "side seams", "lower tier", "waistband piece", "turn the hem"]);
    order(&Design::new(Kind::Joggers), &["inner leg", "crotch seam", "elastic through", "ankle cuff"]);
    order(&Design::new(Kind::Trousers), &["inner leg", "crotch seam", "zip in above the dot", "ribbon", "turn the hem up 3.5 cm"]);
}

#[test]
fn neighbouring_pages_show_neighbouring_parts_of_the_sheet() {
    let b = Body::default();
    let d = Design::new(Kind::Skirt);
    let all = papers(&d, &b);
    let s = sheet(&all);
    let text = String::from_utf8(kit(&d, &b, Lang::En).pdf).expect("plain text");
    let moved: Vec<P> = text
        .lines()
        .filter(|l| l.starts_with("q 10 10 190 277 re W n 1 0 0 1 "))
        .map(|l| { let n: Vec<f64> = l["q 10 10 190 277 re W n 1 0 0 1 ".len()..].split(' ').filter_map(|x| x.parse().ok()).collect(); [n[0], n[1]] })
        .collect();
    assert_eq!(moved.len(), s.pages.len());
    for ((c, r), at) in s.pages.iter().zip(moved) {
        assert_eq!(at, [10.0 - 190.0 * *c as f64, 10.0 + 277.0 * (*r + 1) as f64]);
    }
}

#[test]
fn every_letter_of_the_instructions_can_be_printed() {
    for (d, b) in worn(200) {
        for l in [Lang::Vi, Lang::En] {
            let (mut lines, buy) = said(&d, &b, l);
            lines.push(buy);
            lines.extend(words::paper(l).map(String::from));
            lines.extend([words::cloth_line(&[[1.5, 1.2], [1.15, 2.0]], true, l), words::first_try(l).into(), words::wide_note(l).into(), words::hem_note(25.0, l), describe(&d, &b, l)]);
            lines.extend(papers(&d, &b).into_iter().flat_map(|t| [t.name, t.note]));
            for line in lines {
                assert!(!line.contains(['{', '}']), "{line}");
                assert_eq!(line.chars().find(|c| !pdf::has(*c)), None, "{line}");
            }
        }
    }
}

#[test]
fn the_file_is_a_well_formed_pdf_of_a4_pages_with_text_that_can_be_searched() {
    let b = Body::default();
    let k = kit(&Design::new(Kind::AoDai), &b, Lang::Vi);
    let text = String::from_utf8(k.pdf).expect("plain text");
    assert_eq!(text.matches("/Type /Page ").count(), k.pages);
    assert_eq!(text.matches("/MediaBox [0 0 595.2756 841.8898]").count(), k.pages);
    assert!(text.contains("/PrintScaling /None") && text.contains("<1ea1>"));
    let start: usize = text.trim_end().trim_end_matches("%%EOF").trim_end().rsplit('\n').next().and_then(|s| s.parse().ok()).expect("startxref");
    let table: Vec<&str> = text[start..].lines().skip(3).take_while(|l| l.ends_with(" n ")).collect();
    assert!(table.len() > 250);
    for (i, row) in table.iter().enumerate() {
        let at: usize = row[..10].parse().expect("an offset");
        assert!(text[at..].starts_with(&format!("{} 0 obj\n", i + 1)), "object {}", i + 1);
    }
    for part in text.split("<< /Length ").skip(1) {
        let (n, rest) = part.split_once(" >>\nstream\n").expect("a stream");
        assert!(rest[n.parse::<usize>().expect("a length")..].starts_with("\nendstream"));
    }
}

#[test]
fn a_back_that_opens_is_cut_as_two_halves_and_one_that_does_not_on_the_fold() {
    let b = Body::default();
    let d = Design::new(Kind::Skirt);
    let back = papers(&d, &b).into_iter().find(|t| t.part == Part::SkirtBack).expect("a back");
    assert_eq!((back.fold.is_some(), back.stops.len()), (false, 1));
    let mut open = d.clone();
    open.opening = false;
    let back = papers(&open, &b).into_iter().find(|t| t.part == Part::SkirtBack).expect("a back");
    assert_eq!((back.fold.is_some(), back.stops.len()), (true, 0));
}

#[test]
fn a_cuff_with_a_button_is_cut_long_enough_to_overlap() {
    let b = Body::default();
    let wide = |kind: Kind| {
        let t = papers(&Design::new(kind), &b).into_iter().find(|t| t.part == Part::Cuff).expect("a cuff");
        let across = |line: &[P]| bounds(line).1[0] - bounds(line).0[0];
        across(&t.cut) - across(&t.sew)
    };
    assert_eq!((wide(Kind::Shirt).round(), wide(Kind::Hoodie).round()), (40.0, 20.0));
}

#[test]
fn a_pleat_folds_into_three_layers_as_wide_as_what_shows() {
    let b = Body::default();
    for t in papers(&Design::new(Kind::Pleated), &b).iter().filter(|t| t.part != Part::Waistband) {
        let xs: Vec<(f64, bool)> = t.creases.iter().map(|(l, inward)| (l[0][0], *inward)).collect();
        assert!(xs.len() >= 4 && xs.iter().filter(|x| x.1).count() * 2 == xs.len());
        let mut sorted = xs;
        sorted.sort_by(|p, q| p.0.total_cmp(&q.0));
        let shown = sorted[1].0 - sorted[0].0;
        for w in sorted.windows(2) {
            assert_ne!(w[0].1, w[1].1);
            let gap = (w[1].0 - w[0].0) / shown;
            assert!((gap - 1.0).abs() < 0.01 || (gap - 2.0).abs() < 0.01, "{gap}");
        }
    }
}

#[test]
fn a_front_that_buttons_opens_down_to_the_hem() {
    let b = Body::default();
    for flare in [0.0, 50.0, 100.0] {
        let mut d = Design::new(Kind::Dress).with(Knob::Flare, flare);
        d.neck = crate::Neck::Shirt;
        let d = repair(&d, &b, None).0;
        assert!(!papers(&d, &b).iter().any(|t| t.part == Part::SkirtFront), "{d:?}");
        assert!(d.may_zip() || said(&d, &b, Lang::En).0.iter().any(|s| s.contains("buttonholes")));
    }
}
