use crate::cut::{cut, Cut};
use crate::{Body, Design, Kind, Knob};

/// A person's step from heel to heel as a share of their height (the usual pedometer factor).
pub const STEP: f64 = 0.413;
/// The least room, in woven cloth, for breathing and sitting.
const ROOM_BUST: f64 = 40.0;
const ROOM_WAIST: f64 = 20.0;
const ROOM_HIP: f64 = 40.0;
/// Cloth pulled for a moment while dressing gives this many times what it gives while worn.
pub(crate) const PULL: f64 = 1.6;
/// The usable width of a common 1.5 m cloth, less seam allowance.
const CLOTH: f64 = 1440.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Code {
    Breathe,
    WaistRoom,
    SitRoom,
    Collar,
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
            Code::Collar => "collar",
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
        stop(Code::WaistRoom, if d.elastic() { c.waist_cut } else { c.waist }, b.waist, if d.kind.has_bodice() { ROOM_WAIST } else { 5.0 });
    }
    let covered = if d.kind.has_legs() { b.y_hip - 1.0 } else { c.y_slit.max(c.y_hem) };
    if covered < b.y_hip {
        stop(Code::SitRoom, c.hip, b.hip, ROOM_HIP);
    }
}

/// Everything that keeps a design from being worn, then what is good to know about it.
pub fn check(d: &Design, b: &Body) -> Vec<Finding> {
    let mut out = stops(d, b);
    tips(d, b, &mut out);
    out
}

fn stops(d: &Design, b: &Body) -> Vec<Finding> {
    let c = cut(d, b);
    let give = 1.0 + d.stretch.clamp(0.0, 0.6);
    let pull = 1.0 + PULL * d.stretch.clamp(0.0, 0.6);
    let mut out = Vec::new();
    girths(d, &c, b, &mut out);
    if let Some(neck) = &c.neck {
        let need = b.neck + 8.0;
        if neck.edge < need {
            out.push(Finding { code: Code::Collar, level: Level::Stop, have: neck.edge, need });
        }
    }
    if let (Some(neck), false) = (&c.neck, d.opens()) {
        let need = b.head + 20.0;
        if neck.edge * pull < need {
            out.push(Finding { code: Code::Head, level: Level::Stop, have: neck.edge * pull, need });
        }
    }
    if !d.opens() {
        let (have, need) = if d.elastic() { (c.waist_cut, 0.95 * b.hip) } else if d.kind.has_bodice() { (c.waist.min(c.bust), b.bust + 20.0) } else { (c.waist, b.hip + 10.0) };
        if have * pull < need && c.y_hem < b.y_waist {
            out.push(Finding { code: Code::GetIn, level: Level::Stop, have: have * pull, need });
        }
    }
    if !d.kind.has_legs() && c.y_hem < b.y_crotch {
        let y = c.y_slit.max(c.y_hem);
        if y < b.y_crotch {
            let (have, need) = (c.girth(b, y) * (1.0 + 0.5 * (give - 1.0)), stride_girth(b, y));
            if have < need {
                out.push(Finding { code: Code::Walk, level: Level::Stop, have, need });
            }
        }
    }
    if c.sleeve > 0.6 * b.arm && c.cuff.is_none() && c.sleeve_hem * pull < b.hand + 8.0 {
        out.push(Finding { code: Code::Hand, level: Level::Stop, have: c.sleeve_hem * pull, need: b.hand + 8.0 });
    }
    if d.kind.has_legs() && d.kind != Kind::Joggers {
        let need = if c.y_hem < b.y_knee { 1.02 * b.calf.max(b.hand * 1.55) } else { b.leg(c.y_hem) + 20.0 };
        if c.leg_hem * pull < need {
            out.push(Finding { code: Code::Foot, level: Level::Stop, have: c.leg_hem * pull, need });
        }
    }
    out
}

fn tips(d: &Design, b: &Body, out: &mut Vec<Finding>) {
    let c = cut(d, b);
    if d.kind != Kind::AoDai && c.y_slit > b.y_crotch && c.y_slit > c.y_hem + 1.0 {
        out.push(Finding { code: Code::HighSlit, level: Level::Tip, have: c.y_slit, need: b.y_crotch });
    }
    let widest = match d.kind {
        _ if d.kind.has_legs() => 0.0,
        Kind::Tiered | Kind::Pleated => crate::pattern(d, b).pieces.iter().map(|p| 2.0 * p.outline.line().iter().map(|q| q[0]).fold(0.0, f64::max)).fold(0.0, f64::max),
        _ => c.hem * 0.5,
    };
    if widest > CLOTH {
        out.push(Finding { code: Code::WideCloth, level: Level::Tip, have: widest, need: CLOTH });
    }
    if c.y_hem < 60.0 && !d.kind.has_legs() {
        out.push(Finding { code: Code::LongHem, level: Level::Tip, have: c.y_hem, need: 60.0 });
    }
}

fn cures(code: Code, kind: Kind) -> &'static [Knob] {
    match code {
        Code::Breathe | Code::SitRoom => &[Knob::Fit],
        Code::WaistRoom => &[Knob::Waist, Knob::Fit],
        Code::Head | Code::Collar => &[Knob::NeckDepth],
        Code::GetIn => &[Knob::Waist, Knob::Fit],
        Code::Walk if kind.is_top() => &[Knob::Flare, Knob::Length],
        Code::Walk => &[Knob::Slit, Knob::Flare, Knob::Length],
        Code::Hand => &[Knob::SleeveFlare, Knob::Sleeve],
        Code::Foot => &[Knob::Flare, Knob::Length],
        Code::HighSlit | Code::WideCloth | Code::LongHem => &[],
    }
}

/// What adding a zip costs against moving a knob by one, when the two compete.
const OPENING_COST: f64 = 30.0;
/// What it costs to move the knob the person has just set: only when nothing else helps.
const HELD_COST: f64 = 1000.0;

/// A garment near the design that can be worn, and what was changed to get there. Findings are cleared one at a time
/// with the smallest single move that adds no other finding; then every change that turns out not to be needed is
/// taken back, and the rest are brought as close to the design as they go. `held` is the choice the person made last,
/// moved only when nothing else helps. A finding with no cure is left for `check` to report.
pub fn repair(design: &Design, b: &Body, held: Option<Knob>) -> (Design, Vec<Change>) {
    let mut d = design.clone();
    if !d.kind.necks().is_empty() && !d.kind.necks().contains(&d.neck) {
        d.neck = d.kind.necks()[0];
    }
    let blocked = stops(&d, b);
    if blocked.is_empty() {
        return (d, Vec::new());
    }
    let mut plans = vec![walk(&d, b, held)];
    if !d.opens() && d.may_zip() {
        if let Some(why) = blocked.iter().map(|f| f.code).find(|c| matches!(c, Code::Head | Code::GetIn)) {
            let mut open = d.clone();
            open.opening = true;
            let (next, mut changes) = walk(&open, b, held);
            changes.insert(0, Change::Opening { because: why });
            plans.push((next, changes));
        }
    }
    let score = |p: &(Design, Vec<Change>)| (stops(&p.0, b).len(), p.1.iter().map(|c| cost(c, held)).sum::<f64>());
    plans
        .into_iter()
        .map(|p| trim(&d, p, b))
        .min_by(|x, y| {
            let (x, y) = (score(x), score(y));
            x.0.cmp(&y.0).then(x.1.total_cmp(&y.1))
        })
        .unwrap_or((d, Vec::new()))
}

fn cost(c: &Change, held: Option<Knob>) -> f64 {
    match c {
        Change::Opening { .. } => OPENING_COST,
        Change::Knob { knob, from, to, .. } => (to - from).abs() + if held == Some(*knob) { HELD_COST } else { 0.0 },
    }
}

fn walk(start: &Design, b: &Body, held: Option<Knob>) -> (Design, Vec<Change>) {
    let mut d = start.clone();
    let mut changes: Vec<Change> = Vec::new();
    let mut hopeless: Vec<Code> = Vec::new();
    for _ in 0..16 {
        let open = stops(&d, b);
        let Some(first) = open.iter().find(|f| !hopeless.contains(&f.code)) else { break };
        let clears = |next: &Design| {
            let left = stops(next, b);
            !left.iter().any(|f| f.code == first.code) && left.iter().all(|f| open.iter().any(|o| o.code == f.code))
        };
        let mut best: Option<(f64, Design, Change)> = None;
        for knob in cures(first.code, d.kind).iter().copied().filter(|k| d.kind.knobs().contains(k)) {
            let from = d.get(knob);
            let near = (1..=100).flat_map(|step| [from.floor() + f64::from(step), from.ceil() - f64::from(step)]).filter(|to| (0.0..=100.0).contains(to));
            if let Some(next) = near.map(|to| d.clone().with(knob, to)).find(|next| clears(next)) {
                let change = Change::Knob { because: first.code, knob, from, to: next.get(knob) };
                let price = cost(&change, held);
                if best.as_ref().is_none_or(|x| price < x.0) {
                    best = Some((price, next, change));
                }
            }
        }
        match best {
            Some((_, next, change)) => {
                d = next;
                note(&mut changes, change);
            }
            None => hopeless.push(first.code),
        }
    }
    (d, changes)
}

/// Takes back what is not needed: whole changes first, then as much of each knob's move as can go.
fn trim(start: &Design, plan: (Design, Vec<Change>), b: &Body) -> (Design, Vec<Change>) {
    let (mut d, mut changes) = plan;
    let left = stops(&d, b).len();
    let mut i = 0;
    while i < changes.len() {
        let mut back = d.clone();
        match &changes[i] {
            Change::Opening { .. } => back.opening = start.opening,
            Change::Knob { knob, from, .. } => back.set(*knob, *from),
        }
        if stops(&back, b).len() <= left {
            d = back;
            changes.remove(i);
        } else {
            i += 1;
        }
    }
    for c in changes.iter_mut() {
        if let Change::Knob { knob, from, to, .. } = c {
            let way = (*to - *from).signum();
            while (*to - way - *from) * way > 0.0 {
                let back = d.clone().with(*knob, *to - way);
                if stops(&back, b).len() > left {
                    break;
                }
                d = back;
                *to -= way;
            }
        }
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
    use crate::ideas::Dice;
    use crate::{Neck, KNOBS};

    fn people() -> Vec<Body> {
        vec![
            Body::default(),
            Body::from_tape(1450.0, 740.0, 580.0, 800.0, 300.0),
            Body::from_tape(1680.0, 940.0, 800.0, 960.0, 380.0),
            Body::from_tape(1800.0, 1180.0, 1080.0, 1200.0, 430.0),
            Body::from_tape(1550.0, 1200.0, 1100.0, 1250.0, 390.0),
            Body::from_tape(1600.0, 960.0, 1060.0, 980.0, 370.0),
        ]
    }

    fn any(dice: &mut Dice, kind: Kind) -> Design {
        let mut d = Design::new(kind);
        for k in kind.knobs() {
            let u = dice.unit();
            d.set(*k, if u < 0.2 { 0.0 } else if u > 0.8 { 100.0 } else { (100.0 * dice.unit()).round() });
        }
        d.stretch = [0.0, 0.0, 0.25, 0.5][(4.0 * dice.unit()) as usize];
        d.opening = dice.unit() < 0.5;
        if !kind.necks().is_empty() {
            d.neck = kind.necks()[(kind.necks().len() as f64 * dice.unit()) as usize];
        }
        d
    }

    #[test]
    fn the_default_of_every_garment_can_be_worn_by_everybody() {
        for b in people() {
            assert!(b.sound());
            for kind in Kind::ALL {
                let (d, changes) = repair(&Design::new(kind), &b, None);
                assert!(stops(&d, &b).is_empty(), "{kind:?} {b:?} {:?}", check(&d, &b));
                assert!(changes.len() <= 2, "{kind:?} needed {changes:?}");
            }
        }
    }

    #[test]
    fn no_choice_of_knobs_leaves_a_garment_that_cannot_be_worn() {
        let mut dice = Dice::new(11);
        for b in people() {
            for kind in Kind::ALL {
                for _ in 0..1500 {
                    let d = any(&mut dice, kind);
                    let (fixed, changes) = repair(&d, &b, None);
                    assert!(stops(&fixed, &b).is_empty(), "{d:?}\n{fixed:?}\n{:?}", check(&fixed, &b));
                    for c in &changes {
                        let mut back = fixed.clone();
                        match c {
                            Change::Opening { .. } => back.opening = false,
                            Change::Knob { knob, from, to, .. } => back.set(*knob, to - (to - from).signum()),
                        }
                        assert!(!stops(&back, &b).is_empty(), "{c:?} goes further than it has to for {d:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_last_choice_moves_only_when_nothing_else_helps() {
        let mut dice = Dice::new(5);
        let b = Body::default();
        let mut kept = 0;
        for kind in Kind::ALL {
            for _ in 0..600 {
                let d = any(&mut dice, kind);
                let held = kind.knobs()[(kind.knobs().len() as f64 * dice.unit()) as usize];
                let (fixed, _) = repair(&d, &b, Some(held));
                if fixed.get(held) == d.get(held) {
                    kept += 1;
                    continue;
                }
                let mut others = d.clone();
                others.opening = true;
                let cured = KNOBS.iter().filter(|k| **k != held && kind.knobs().contains(k)).any(|k| (0..=20).any(|v| stops(&others.clone().with(*k, 5.0 * f64::from(v)), &b).is_empty()));
                assert!(!cured, "{held:?} moved in {d:?}");
            }
        }
        assert!(kept > 2800, "{kept}");
    }

    #[test]
    fn a_long_narrow_skirt_keeps_its_length_and_a_slit_would_do() {
        let b = Body::default();
        let d = Design::new(Kind::Skirt).with(Knob::Length, 80.0).with(Knob::Flare, 0.0).with(Knob::Fit, 10.0);
        assert!(check(&d, &b).iter().any(|f| f.code == Code::Walk));
        assert!(!check(&d.clone().with(Knob::Slit, 60.0), &b).iter().any(|f| f.code == Code::Walk));
        let (fixed, _) = repair(&d, &b, Some(Knob::Length));
        assert_eq!(fixed.get(Knob::Length), 80.0);
        assert!(stops(&fixed, &b).is_empty());
        let (fixed, _) = repair(&d, &b, Some(Knob::Flare));
        assert_eq!(fixed.get(Knob::Flare), 0.0);
    }

    #[test]
    fn a_zip_alone_is_enough_for_a_closed_woven_garment() {
        let b = Body::default();
        let mut d = Design::new(Kind::Dress).with(Knob::NeckDepth, 10.0).with(Knob::Fit, 15.0).with(Knob::Waist, 80.0).with(Knob::Flare, 60.0);
        d.opening = false;
        let (fixed, changes) = repair(&d, &b, None);
        assert!(fixed.opening);
        assert!(matches!(changes.as_slice(), [Change::Opening { .. }]), "{changes:?}");
    }

    #[test]
    fn a_garment_that_can_be_worn_is_left_alone() {
        let b = Body::default();
        let d = Design::new(Kind::Dress).with(Knob::Flare, 60.0);
        assert_eq!(repair(&d, &b, None), (d, vec![]));
    }

    #[test]
    fn a_small_closed_neck_does_not_pass_the_head_and_a_zip_lets_it() {
        let b = Body::default();
        let mut d = Design::new(Kind::Top).with(Knob::NeckDepth, 0.0);
        d.stretch = 0.0;
        assert!(check(&d, &b).iter().any(|f| f.code == Code::Head));
        d.opening = true;
        assert!(!check(&d, &b).iter().any(|f| f.code == Code::Head));
    }

    #[test]
    fn a_neck_goes_round_the_neck_and_stops_above_the_bust_line() {
        for b in people() {
            for neck in Neck::ALL {
                for depth in [0.0, 50.0, 100.0] {
                    let mut d = Design::new(Kind::Dress).with(Knob::NeckDepth, depth);
                    d.neck = neck;
                    let n = cut(&d, &b).neck.expect("a dress has a neck");
                    assert!(n.edge >= b.neck + 8.0, "{neck:?} {depth} is {} on a neck of {}", n.edge, b.neck);
                    assert!(b.y_shoulder - n.front_drop >= b.y_bust - 5.0, "{neck:?} {depth} on {b:?}");
                    assert!(n.half_width < 0.5 * b.shoulder);
                }
            }
        }
    }

    #[test]
    fn a_pencil_skirt_below_the_knee_is_too_narrow_and_an_a_line_is_not() {
        let b = Body::default();
        let hem = |flare: f64| Design::new(Kind::Skirt).with(Knob::Length, 60.0).with(Knob::Fit, 10.0).with(Knob::Flare, flare);
        let walk = |d: &Design| check(d, &b).iter().any(|f| f.code == Code::Walk);
        assert!(walk(&hem(0.0)) && !walk(&hem(50.0)));
        assert!(stride_girth(&b, 100.0) > stride_girth(&b, b.y_knee) && stride_girth(&b, b.y_knee) > b.leg(b.y_knee));
        assert!((900.0..1150.0).contains(&stride_girth(&b, b.y_knee)), "{}", stride_girth(&b, b.y_knee));
    }
}
