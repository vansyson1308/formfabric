//! Where the parts sewn on to a garment lie on the body: folded collars, hoods, cuffs, pleats and pockets.

use super::draft::{d2, PanelDraft, P2};
use super::fit::{at_frac, Fitter};
use super::info::{add, len, lerp, mul, sub, V};
use super::legs;

/// How much a stand collar leans in to the neck as it rises.
const LEAN: f64 = 0.12;
/// The room between two layers of cloth.
const LAYER: f64 = 2.5;
/// How wide a hood is over the head, halved.
const HOOD: f64 = 88.0;

fn flat(v: V) -> V {
    let l = v[0].hypot(v[2]).max(1e-9);
    [v[0] / l, 0.0, v[2] / l]
}

fn on_line(line: &[V], share: f64) -> V {
    let total: f64 = line.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
    let mut left = share.clamp(0.0, 1.0) * total;
    for w in line.windows(2) {
        let l = len(sub(w[1], w[0]));
        if left <= l {
            return lerp(w[0], w[1], left / l.max(1e-9));
        }
        left -= l;
    }
    line[line.len() - 1]
}

/// Where a point of a knife pleated piece lies when its folds open to `half` its worn half width: how far across,
/// and how far off the body.
fn pleated(x: f64, shown: f64, wide: f64, half: f64) -> P2 {
    let count = (wide / (3.0 * shown)).round().max(1.0);
    let step = 2.0 * half / count;
    let run = |h: f64| [(shown * shown - 0.25 * h * h).max(0.0).sqrt(), (shown * shown - h * h).max(0.0).sqrt()];
    let (mut low, mut high) = (2.0 * LAYER, 0.98 * shown);
    for _ in 0..30 {
        let h = 0.5 * (low + high);
        let [fore, back] = run(h);
        if 2.0 * fore - back < step { low = h } else { high = h }
    }
    let h = 0.5 * (low + high);
    let [fore, back] = run(h);
    let from = (x + 0.5 * wide) / shown;
    let k = (from / 3.0).floor().clamp(0.0, count - 1.0);
    let at = from - 3.0 * k;
    let own = 2.0 * fore - back;
    let [across, off] = match at {
        a if a <= 1.0 => [fore * a, 0.5 * h * (1.0 + a)],
        a if a <= 2.0 => [fore - back * (a - 1.0), h * (2.0 - a)],
        a => [fore - back + fore * (a - 2.0), 0.5 * h * (a - 2.0)],
    };
    [-half + (k + across / own) * step, off]
}

impl Fitter<'_> {
    /// A strip that is wider than it is worn hangs in even waves that take up the rest.
    pub(super) fn waves(&self, pi: usize, q: P2) -> V {
        const WAVE: f64 = 75.0;
        let p = &self.draft.panels[pi];
        let drawn = p.run_poly("top", None).iter().fold(1.0f64, |a, e| a.max(e[0]));
        let worn = 0.5 * self.sum_at(p, q[1]);
        let count = (drawn / WAVE).round().max(1.0);
        let step = worn / count;
        let deep = step / std::f64::consts::PI * 2.0 * ((drawn / worn).max(1.0) - 1.0).sqrt();
        let turn = q[0] / drawn * count * std::f64::consts::PI;
        self.off(pi, [q[0] / drawn * worn, q[1]], 0.5 * deep * (1.0 - turn.cos()))
    }

    /// A place `out` of the cloth that lies round the trunk.
    fn off(&self, pi: usize, q: P2, out: f64) -> V {
        let on = |x: f64| self.laid(pi, [x, q[1]]);
        let (at, along) = (on(q[0]), sub(on(q[0] + 4.0), on(q[0] - 4.0)));
        let away = flat([-along[2], 0.0, along[0]]);
        let away = if away[0] * at[0] + away[2] * at[2] < 0.0 { mul(away, -1.0) } else { away };
        add(at, mul(away, out))
    }

    pub(super) fn pleats(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let shown = p.pleat.unwrap_or(30.0);
        let wide = p.run_poly("hem", None).iter().fold(0.0f64, |a, q| a.max(q[0])) * 2.0;
        let half = 0.5 * self.sum_at(p, q[1]);
        let [across, off] = pleated(q[0], shown, wide, half);
        self.off(pi, [across, q[1]], off)
    }

    /// The neck edge a collar lies on, in space, from where it opens round to there again.
    pub(super) fn build_rim(&self) -> Vec<V> {
        let mut out: Vec<V> = Vec::new();
        for (panel, run) in &self.draft.rim {
            let mut line = self.draft.panels[*panel].run_poly(run, None);
            line.reverse();
            out.extend((0..=32).skip(usize::from(!out.is_empty())).map(|k| self.torso(*panel, at_frac(&line, f64::from(k) / 32.0))));
        }
        out
    }

    /// A place on a stand collar: `share` of the way round from its left end, and its height.
    fn stand(&self, share: f64, high: f64) -> (V, V) {
        let at = on_line(&self.rim, share);
        let mean = mul(self.rim.iter().fold([0.0; 3], |a, b| add(a, *b)), 1.0 / self.rim.len() as f64);
        let rise = high / 35.0;
        ([at[0] + (mean[0] - at[0]) * LEAN * rise, at[1] + high, at[2] + (mean[2] - at[2]) * LEAN * rise], flat(sub(at, mean)))
    }

    pub(super) fn collar(&self, pi: usize, q: P2) -> V {
        let half = self.draft.panels[pi].side_sum.first().map_or(1.0, |s| s.1);
        if self.rim.len() < 2 { self.torso(pi, q) } else { self.push_out(self.stand((q[0] + half) / (2.0 * half), q[1]).0, 1.5) }
    }

    /// The fall of a collar, already turned down outside its stand.
    pub(super) fn fall(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let half = p.side_sum.first().map_or(1.0, |s| s.1);
        let r = p.fan.map_or(1e6, f64::abs);
        let reach = q[0].hypot(q[1] + r);
        let (along, down) = (q[0].atan2(q[1] + r) * r, reach - r);
        let high = p.on.and_then(|(on, _)| self.draft.panels[on].side_sum.last()).map_or(30.0, |s| s.0);
        let share = |x: f64| (x + half) / (2.0 * half);
        let end = along.clamp(-half, half);
        let (top, out) = self.stand(share(end), high);
        let on = sub(self.stand(share(end * 0.98), high).0, self.stand(share(end), high).0);
        let past = if along == end { [0.0; 3] } else { mul(on, -(along - end).abs() / len(on).max(1e-9)) };
        let away = LAYER * (down / 6.0).min(1.0) + 0.24 * down;
        self.push_out(add(add(top, past), [out[0] * away, -0.95 * down, out[2] * away]), 1.5 + 2.0 * LAYER)
    }

    pub(super) fn hood(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let side = if p.pts.iter().map(|n| n.p[0]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
        let q = [q[0] * side, q[1]];
        let turned = |run: &str| -> Vec<P2> { p.run_poly(run, None).into_iter().map(|a| [a[0] * side, a[1]]).collect() };
        let reach = |l: &[P2]| l.iter().fold(0.0f64, |a, b| a.max(b[0]));
        let (fore, long) = (reach(&turned("bottom_f")), reach(&turned("bottom_b")));
        // Both neck edges in space, from the middle of the body out to the shoulder.
        let neck = |run: &str, share: f64| -> V {
            let on = self.draft.seams.iter().find(|s| s.b.iter().any(|x| x.panel == pi && x.run == run)).and_then(|s| s.a.first());
            let Some(on) = on else { return [0.0; 3] };
            let mut line = self.draft.panels[on.panel].run_poly(&on.run, None);
            if line[0][0].abs() > line[line.len() - 1][0].abs() {
                line.reverse();
            }
            self.torso(on.panel, at_frac(&line, share))
        };
        let nape = neck("bottom_b", 0.0);
        let sewn = if q[0] < fore { neck("bottom_f", q[0] / fore) } else { neck("bottom_b", 1.0 - (q[0] - fore) / (long - fore).max(1.0)) };
        let crown = turned("crown");
        let near = crown.windows(2).map(|w| {
            let e = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let t = (((q[0] - w[0][0]) * e[0] + (q[1] - w[0][1]) * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-9)).clamp(0.0, 1.0);
            [w[0][0] + e[0] * t, w[0][1] + e[1] * t]
        });
        let near = near.min_by(|a, b| d2(*a, q).total_cmp(&d2(*b, q))).unwrap_or(q);
        let d = d2(near, q);
        let turn = (d / HOOD).min(std::f64::consts::FRAC_PI_2);
        let inward = HOOD * (1.0 - turn.cos()) + (d - HOOD * std::f64::consts::FRAC_PI_2).max(0.0);
        let k = if d < 1e-6 { 0.0 } else { inward / d };
        let on = [near[0] + (q[0] - near[0]) * k, near[1] + (q[1] - near[1]) * k];
        let high = crown.iter().fold(0.0f64, |a, b| a.max(b[1]));
        let shell = [side * HOOD * turn.sin(), nape[1] - 18.0 + on[1], nape[2] - 6.0 + long - on[0]];
        let base = if q[0] < fore { -8.0 * (q[0] / fore) } else { 18.0 * (q[0] - fore) / (long - fore).max(1.0) };
        let t = ((q[1] - base) / (0.32 * high)).clamp(0.0, 1.0);
        let straight = add(sewn, [0.0, q[1] - base, 0.0]);
        self.push_out(lerp(straight, shell, t * t * (3.0 - 2.0 * t)), 2.5)
    }

    /// A band round the wrist, in line with the sleeve it is sewn to.
    pub(super) fn cuff(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let half = p.side_sum.first().map_or(1.0, |s| s.1);
        p.on.and_then(|(sleeve, _)| self.below_sleeve(sleeve, (q[0] + half) / (2.0 * half), 2.0 * half, -q[1])).unwrap_or([0.0; 3])
    }

    pub(super) fn ankle(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let half = p.side_sum.first().map_or(1.0, |s| s.1);
        // The front half is the one that is sewn to the front leg.
        let front = p.run_poly("top_f", None).iter().map(|a| a[0]).sum::<f64>();
        let sign = if front < 0.0 { 1.0 } else { -1.0 };
        self.push_out(legs::round(self.info, sign, p.y0 + q[1], 2.0 * half, (q[0] * sign + half) / (2.0 * half)), 1.5)
    }

    /// A patch lies one layer outside the panel it is sewn to.
    pub(super) fn patch(&self, p: &PanelDraft, q: P2) -> V {
        let Some((on, at)) = p.on else { return [0.0; 3] };
        let place = |dx: f64, dy: f64| self.point(on, [q[0] + at[0] + dx, q[1] + at[1] + dy]);
        let (u, v) = (sub(place(5.0, 0.0), place(-5.0, 0.0)), sub(place(0.0, 5.0), place(0.0, -5.0)));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        add(place(0.0, 0.0), mul(n, LAYER / len(n).max(1e-9)))
    }
}
