use crate::{repair, Body, Design, Kind, Neck};

pub(crate) struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed ^ 0x5EED_FA8B_1C00_0001)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn weight(knob: crate::Knob) -> f64 {
    use crate::Knob::*;
    match knob {
        Length => 1.6,
        Sleeve | Flare => 1.3,
        Fit => 1.0,
        Waist => 0.8,
        Slit => 0.7,
        NeckDepth | SleeveFlare => 0.6,
    }
}

/// How different two designs look, from 0.
pub(crate) fn apart(a: &Design, b: &Design) -> f64 {
    let mut sum = 0.0;
    for k in a.kind.knobs().iter().filter(|k| b.kind.knobs().contains(k)) {
        let show = if *k == crate::Knob::SleeveFlare { a.get(crate::Knob::Sleeve).max(b.get(crate::Knob::Sleeve)) / 100.0 } else { 1.0 };
        sum += (weight(*k) * show * (a.get(*k) - b.get(*k)) / 100.0).powi(2);
    }
    if a.neck != b.neck && !a.kind.necks().is_empty() {
        sum += 0.35;
    }
    if a.kind != b.kind {
        sum += 4.0;
    }
    sum.sqrt()
}

const TRIES: usize = 160;

/// Up to `count` wearable garments of one kind, each as different from the others and from `from` as can be found.
/// The same seed gives the same ideas. `spread` from 0 to 1 says how far they may stray from `from`.
pub fn ideas(from: &Design, b: &Body, count: usize, seed: u64, spread: f64) -> Vec<Design> {
    let kind: Kind = from.kind;
    let spread = spread.clamp(0.05, 1.0);
    let mut dice = Dice::new(seed);
    let mut pool: Vec<Design> = Vec::with_capacity(TRIES);
    for _ in 0..TRIES {
        let mut d = from.clone();
        for k in kind.knobs() {
            let to = 100.0 * dice.unit();
            d.set(*k, (from.get(*k) + (to - from.get(*k)) * spread).round());
        }
        let necks: &[Neck] = kind.necks();
        if !necks.is_empty() && dice.unit() < spread {
            d.neck = necks[(dice.next() % necks.len() as u64) as usize];
        }
        let (d, _) = repair(&d, b, None);
        pool.push(d);
    }
    let mut chosen: Vec<Design> = Vec::new();
    while chosen.len() < count && !pool.is_empty() {
        let far = |d: &Design| chosen.iter().chain(std::iter::once(from)).map(|c| apart(c, d)).fold(f64::MAX, f64::min);
        let (at, gap) = pool.iter().map(far).enumerate().fold((0, -1.0), |best, (i, v)| if v > best.1 { (i, v) } else { best });
        if gap < 0.05 {
            break;
        }
        chosen.push(pool.swap_remove(at));
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{check, Knob, Level};

    #[test]
    fn every_idea_can_be_worn_and_no_two_look_alike() {
        let b = Body::default();
        for kind in Kind::ALL {
            let from = Design::new(kind);
            let got = ideas(&from, &b, 6, 7, 1.0);
            assert_eq!(got.len(), 6, "{kind:?}");
            for (i, d) in got.iter().enumerate() {
                assert_eq!(d.kind, kind);
                assert!(check(d, &b).iter().all(|f| f.level == Level::Tip));
                assert!(got[..i].iter().all(|o| apart(o, d) > 0.3), "{kind:?}");
            }
        }
    }

    #[test]
    fn a_seed_repeats_and_another_seed_does_not() {
        let b = Body::default();
        let from = Design::new(Kind::Dress);
        assert_eq!(ideas(&from, &b, 4, 1, 0.8), ideas(&from, &b, 4, 1, 0.8));
        assert_ne!(ideas(&from, &b, 4, 1, 0.8), ideas(&from, &b, 4, 2, 0.8));
    }

    #[test]
    fn a_small_spread_stays_close() {
        let b = Body::default();
        let from = Design::new(Kind::Skirt).with(Knob::Flare, 60.0);
        let near = ideas(&from, &b, 4, 3, 0.2);
        let far = ideas(&from, &b, 4, 3, 1.0);
        let mean = |v: &[Design]| v.iter().map(|d| apart(&from, d)).sum::<f64>() / v.len() as f64;
        assert!(mean(&near) < 0.5 * mean(&far));
    }
}
