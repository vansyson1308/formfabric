use crate::cut::{cut, Cut};
use crate::{Body, Design, Kind, Knob};

/// A person's step from heel to heel as a share of their height (the usual pedometer factor).
pub const STEP: f64 = 0.413;
/// The least room, in woven cloth, for breathing and sitting.
const ROOM_BUST: f64 = 40.0;
const ROOM_WAIST: f64 = 20.0;
const ROOM_HIP: f64 = 40.0;
/// Cloth pulled for a moment while dressing gives this many times what it gives while worn.
const PULL: f64 = 1.6;
/// The usable width of a common 1.5 m cloth, less seam allowance.
const CLOTH: f64 = 1440.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Code {
    Breathe,
    WaistRoom,
    SitRoom,
    Head,
    GetIn,
    Walk,
    Hand,
    Foot,
    HighSlit,
    WideCloth,
    LongHem,
}

impl Code {
    pub fn id(self) -> &'static str {
        match self {
            Code::Breathe => "breathe",
            Code::WaistRoom => "waist_room",
            Code::SitRoom => "sit_room",
            Code::Head => "head",
            Code::GetIn => "get_in",
            Code::Walk => "walk",
            Code::Hand => "hand",
            Code::Foot => "foot",
            Code::HighSlit => "high_slit",
            Code::WideCloth => "wide_cloth",
            Code::LongHem => "long_hem",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The garment cannot be worn as designed.
    Stop,
    /// Wearable, and worth knowing before cutting.
    Tip,
}

/// What a rule measured, in millimetres: what the garment gives and what the person needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub code: Code,
    pub level: Level,
    pub have: f64,
    pub need: f64,
}

/// One change made so the garment can be worn.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Knob { because: Code, knob: Knob, from: f64, to: f64 },
    Opening { because: Code },
}

impl Change {
    pub fn because(&self) -> Code {
        match self {
            Change::Knob { because, .. } | Change::Opening { because } => *because,
        }
    }
}

/// The girth a tube needs at a height above the floor for the legs to part by one step inside it.
pub fn stride_girth(b: &Body, y: f64) -> f64 {
    let part = STEP * b.height * ((b.y_hip - y) / b.y_hip).clamp(0.0, 1.0);
    2.0 * part + b.leg(y)
}

fn girths(d: &Design, c: &Cut, b: &Body, out: &mut Vec<Finding>) {
    let give = d.stretch.clamp(0.0, 0.6);
    let mut stop = |code: Code, have: f64, body: f64, room: f64| {
        let need = body * (1.0 - 0.5 * give) + room * (1.0 - give / 0.6);
        if have < need {
            out.push(Finding { code, level: Level::Stop, have, need });
        }
    };
    if d.kind.has_bodice() {
        stop(Code::Breathe, c.bust, b.bust, ROOM_BUST);
    }
    if c.y_hem < b.y_waist {
        stop(Code::WaistRoom, c.waist, b.waist, if d.kind.has_bodice() { ROOM_WAIST } else { 5.0 });
    }
    let covered = if d.kind == Kind::Trousers { b.y_hip - 1.0 } else { c.y_slit.max(c.y_hem) };
    if covered < b.y_hip {
        stop(Code::SitRoom, c.hip, b.hip, ROOM_HIP);
    }
}

pub fn check(d: &Design, b: &Body) -> Vec<Finding> {
    let c = cut(d, b);
    let give = 1.0 + d.stretch.clamp(0.0, 0.6);
    let pull = 1.0 + PULL * d.stretch.clamp(0.0, 0.6);
    let mut out = Vec::new();
    girths(d, &c, b, &mut out);
    if let (Some(neck), false) = (&c.neck, d.opening) {
        let need = b.head + 20.0;
        if neck.edge * pull < need {
            out.push(Finding { code: Code::Head, level: Level::Stop, have: neck.edge * pull, need });
        }
    }
    if !d.opening {
        let (have, need) = if d.kind.has_bodice() { (c.waist.min(c.bust), b.bust + 20.0) } else { (c.waist, b.hip + 10.0) };
        if have * pull < need && c.y_hem < b.y_waist {
            out.push(Finding { code: Code::GetIn, level: Level::Stop, have: have * pull, need });
        }
    }
    if d.kind != Kind::Trousers && c.y_hem < b.y_crotch {
        let y = c.y_slit.max(c.y_hem);
        if y < b.y_crotch {
            let (have, need) = (c.girth(b, y) * (1.0 + 0.5 * (give - 1.0)), stride_girth(b, y));
            if have < need {
                out.push(Finding { code: Code::Walk, level: Level::Stop, have, need });
            }
        }
    }
    if c.sleeve > 0.6 * b.arm && c.sleeve_hem * pull < b.hand + 8.0 {
        out.push(Finding { code: Code::Hand, level: Level::Stop, have: c.sleeve_hem * pull, need: b.hand + 8.0 });
    }
    if d.kind == Kind::Trousers {
        let need = if c.y_hem < b.y_knee { 1.02 * b.calf.max(b.hand * 1.55) } else { b.leg(c.y_hem) + 20.0 };
        if c.leg_hem * pull < need {
            out.push(Finding { code: Code::Foot, level: Level::Stop, have: c.leg_hem * pull, need });
        }
    }
    if d.kind != Kind::AoDai && c.y_slit > b.y_crotch && c.y_slit > c.y_hem + 1.0 {
        out.push(Finding { code: Code::HighSlit, level: Level::Tip, have: c.y_slit, need: b.y_crotch });
    }
    if d.kind != Kind::Trousers && c.hem * 0.5 > CLOTH {
        out.push(Finding { code: Code::WideCloth, level: Level::Tip, have: c.hem * 0.5, need: CLOTH });
    }
    if c.y_hem < 60.0 && d.kind != Kind::Trousers {
        out.push(Finding { code: Code::LongHem, level: Level::Tip, have: c.y_hem, need: 60.0 });
    }
    out
}

fn stops(d: &Design, b: &Body) -> Vec<Finding> {
    check(d, b).into_iter().filter(|f| f.level == Level::Stop).collect()
}

fn cures(code: Code, kind: Kind) -> &'static [Knob] {
    match code {
        Code::Breathe | Code::SitRoom => &[Knob::Fit],
        Code::WaistRoom => &[Knob::Waist, Knob::Fit],
        Code::Head => &[Knob::NeckDepth],
        Code::GetIn => &[Knob::Waist, Knob::Fit],
        Code::Walk if kind == Kind::Top => &[Knob::Flare, Knob::Length],
        Code::Walk => &[Knob::Slit, Knob::Flare, Knob::Length],
        Code::Hand => &[Knob::SleeveFlare],
        Code::Foot => &[Knob::Flare],
        Code::HighSlit | Code::WideCloth | Code::LongHem => &[],
    }
}

/// What adding a zip costs against moving a knob by one, when the two compete.
const OPENING_COST: f64 = 30.0;
/// What it costs to move the knob the person has just set: only when nothing else helps.
const HELD_COST: f64 = 1000.0;

/// The nearest garment that can be worn. Each step takes one finding that stops it and makes the smallest single
/// change that clears it without adding another; `held` is the choice the person made last, moved only as a last resort.
pub fn repair(design: &Design, b: &Body, held: Option<Knob>) -> (Design, Vec<Change>) {
    let mut d = design.clone();
    if !d.kind.necks().is_empty() && !d.kind.necks().contains(&d.neck) {
        d.neck = d.kind.necks()[0];
    }
    let mut changes: Vec<Change> = Vec::new();
    for _ in 0..12 {
        let open = stops(&d, b);
        let Some(first) = open.first().cloned() else { break };
        let clears = |next: &Design| {
            let left = stops(next, b);
            !left.iter().any(|f| f.code == first.code) && left.iter().all(|f| open.iter().any(|o| o.code == f.code))
        };
        let mut best: Option<(f64, Design, Change)> = None;
        let mut offer = |cost: f64, next: Design, change: Change| {
            if best.as_ref().is_none_or(|x| cost < x.0) {
                best = Some((cost, next, change));
            }
        };
        for knob in cures(first.code, d.kind).iter().copied().filter(|k| d.kind.knobs().contains(k)) {
            let from = d.get(knob);
            for step in 1..=100 {
                let mut found = false;
                for to in [from.floor() + f64::from(step), from.ceil() - f64::from(step)] {
                    if !(0.0..=100.0).contains(&to) {
                        continue;
                    }
                    let next = d.clone().with(knob, to);
                    if clears(&next) {
                        offer((to - from).abs() + if held == Some(knob) { HELD_COST } else { 0.0 }, next, Change::Knob { because: first.code, knob, from, to });
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
        }
        if !d.opening && matches!(first.code, Code::Head | Code::GetIn) {
            let mut next = d.clone();
            next.opening = true;
            if clears(&next) {
                offer(OPENING_COST, next, Change::Opening { because: first.code });
            }
        }
        let Some((_, next, change)) = best else { break };
        d = next;
        note(&mut changes, change);
    }
    (d, changes)
}

fn note(changes: &mut Vec<Change>, change: Change) {
    if let Change::Knob { knob, to, .. } = &change {
        for c in changes.iter_mut() {
            if let Change::Knob { knob: k, to: last, .. } = c {
                if k == knob {
                    *last = *to;
                    return;
                }
            }
        }
    }
    changes.push(change);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people() -> Vec<Body> {
        vec![
            Body::default(),
            Body::from_tape(1450.0, 740.0, 580.0, 800.0, 300.0),
            Body::from_tape(1680.0, 940.0, 800.0, 960.0, 380.0),
            Body::from_tape(1800.0, 1180.0, 1080.0, 1200.0, 430.0),
            Body::from_tape(1550.0, 1200.0, 1100.0, 1250.0, 390.0),
        ]
    }

    #[test]
    fn the_default_of_every_garment_can_be_worn_by_everybody() {
        for b in people() {
            for kind in Kind::ALL {
                let (d, changes) = repair(&Design::new(kind), &b, None);
                assert!(stops(&d, &b).is_empty(), "{kind:?} {b:?} {:?}", check(&d, &b));
                assert!(changes.len() <= 2, "{kind:?} needed {changes:?}");
            }
        }
    }

    #[test]
    fn no_choice_of_knobs_leaves_a_garment_that_cannot_be_worn() {
        let marks = [0.0, 33.0, 66.0, 100.0];
        let mut tried = 0u32;
        for b in people() {
            for kind in Kind::ALL {
                let knobs = kind.knobs();
                for code in 0..4usize.pow(knobs.len().min(6) as u32) {
                    for stretch in [0.0, 0.25] {
                        let mut d = Design::new(kind);
                        d.stretch = stretch;
                        d.opening = code % 3 != 0;
                        if !kind.necks().is_empty() {
                            d.neck = kind.necks()[code % kind.necks().len()];
                        }
                        let mut rest = code;
                        for (i, k) in knobs.iter().enumerate() {
                            d.set(*k, marks[(rest + i / 6) % 4]);
                            rest /= 4;
                        }
                        let held = knobs[code % knobs.len()];
                        let (fixed, _) = repair(&d, &b, Some(held));
                        assert!(stops(&fixed, &b).is_empty(), "{d:?}\n{fixed:?}\n{:?}", check(&fixed, &b));
                        tried += 1;
                    }
                }
            }
        }
        assert!(tried > 30_000, "{tried}");
    }

    #[test]
    fn a_long_narrow_skirt_gets_a_slit_and_keeps_its_length() {
        let b = Body::default();
        let d = Design::new(Kind::Skirt).with(Knob::Length, 80.0).with(Knob::Flare, 0.0).with(Knob::Fit, 10.0);
        assert!(check(&d, &b).iter().any(|f| f.code == Code::Walk));
        let (fixed, changes) = repair(&d, &b, Some(Knob::Length));
        assert_eq!(fixed.get(Knob::Length), 80.0);
        assert!(!changes.is_empty());
        assert!(stops(&fixed, &b).is_empty());
    }

    #[test]
    fn a_repair_is_the_smallest_one() {
        let b = Body::default();
        let d = Design::new(Kind::Skirt).with(Knob::Length, 60.0).with(Knob::Flare, 0.0);
        let (_, changes) = repair(&d, &b, None);
        let [Change::Knob { knob, from, to, .. }] = changes.as_slice() else { panic!("{changes:?}") };
        let back = d.clone().with(*knob, to - (to - from).signum());
        assert!(!stops(&back, &b).is_empty(), "one step less would have done");
    }

    #[test]
    fn a_garment_that_can_be_worn_is_left_alone() {
        let b = Body::default();
        let d = Design::new(Kind::Dress).with(Knob::Flare, 60.0);
        assert_eq!(repair(&d, &b, None), (d, vec![]));
    }

    #[test]
    fn a_closed_woven_top_with_a_small_neck_does_not_pass_the_head() {
        let b = Body::default();
        let mut d = Design::new(Kind::Top).with(Knob::NeckDepth, 0.0);
        d.stretch = 0.0;
        assert!(check(&d, &b).iter().any(|f| f.code == Code::Head));
        d.opening = true;
        assert!(!check(&d, &b).iter().any(|f| f.code == Code::Head));
        d.opening = false;
        let (fixed, _) = repair(&d, &b, None);
        let edge = cut(&fixed, &b).neck.map_or(0.0, |n| n.edge);
        assert!(fixed.opening || edge >= b.head);
    }

    #[test]
    fn the_stride_rule_follows_the_triangle_of_the_legs() {
        let b = Body::default();
        let floor = stride_girth(&b, 0.0);
        assert!((floor - 2.0 * STEP * b.height - b.leg(0.0)).abs() < 1e-6);
        assert!(stride_girth(&b, b.y_knee) < floor);
        assert!((stride_girth(&b, b.y_hip) - b.leg(b.y_hip)).abs() < 1e-6);
    }
}
