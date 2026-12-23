use glam::DVec3;

use super::draft::{d2, Draft, Kind, PanelDraft, P2};
use super::info::{add, at_arc, len, lerp, mul, sub, Info, V, RING_N};

const SUPPORT: f64 = 90.0;
const MIN_D: f64 = 7.0;
const ROOT_AXIAL: f64 = 6.0;
/// How far below the underarm a long sleeve is spanned from its armhole before it follows the arm.
const UPPER: f64 = 140.0;
/// How much a stand collar leans in to the neck as it rises.
const LEAN: f64 = 0.12;

struct Loft {
    sign: f64,
    table: Vec<V>,
    centre: V,
    a: V,
    b: V,
    radius: f64,
    cap_x: Vec<f64>,
    cap_y: Vec<f64>,
    cap_f: Vec<f64>,
    bw: f64,
    hw: f64,
    ls: f64,
    pub cuff: f64,
    widths: Vec<(f64, f64)>,
}

/// The heights the threads of a piece pass over the trunk, for a row of places from side to side.
struct Fall {
    left: f64,
    apart: f64,
    up: Vec<Vec<f64>>,
    down: Vec<Vec<f64>>,
}

const FALL_STEP: f64 = 8.0;
const FALL_ROWS: usize = 12;

impl Fall {
    fn at(&self, arc: f64, v: f64) -> f64 {
        let side = if v < 0.0 { &self.down } else { &self.up };
        let f = ((arc - self.left) / self.apart).clamp(0.0, FALL_ROWS as f64);
        let i = (f as usize).min(FALL_ROWS - 1);
        let g = v.abs() / FALL_STEP;
        let read = |row: &[f64]| {
            let k = (g as usize).min(row.len() - 2);
            row[k] + (row[k + 1] - row[k]) * (g - k as f64)
        };
        let (a, b) = (read(&side[i]), read(&side[i + 1]));
        a + (b - a) * (f - i as f64)
    }
}

pub struct Fitter<'a> {
    info: &'a Info,
    draft: &'a Draft,
    corr: Vec<Vec<(P2, V)>>,
    lofts: Vec<Option<Loft>>,
    rim: Vec<V>,
    falls: Vec<Option<Fall>>,
}

fn at_frac(poly: &[P2], tau: f64) -> P2 {
    let total: f64 = poly.windows(2).map(|w| d2(w[0], w[1])).sum();
    let mut left = tau.clamp(0.0, 1.0) * total;
    for w in poly.windows(2) {
        let l = d2(w[0], w[1]);
        if left <= l || l < 1e-12 {
            let t = if l < 1e-12 { 0.0 } else { left / l };
            return [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
        }
        left -= l;
    }
    poly[poly.len() - 1]
}

fn interp_table(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    if x <= xs[0] {
        return ys[0];
    }
    for i in 1..xs.len() {
        if x <= xs[i] {
            let t = (x - xs[i - 1]) / (xs[i] - xs[i - 1]).max(1e-12);
            return ys[i - 1] + (ys[i] - ys[i - 1]) * t;
        }
    }
    ys[ys.len() - 1]
}

fn width_at(widths: &[(f64, f64)], y: f64) -> f64 {
    interp_table(&widths.iter().map(|w| w.0).collect::<Vec<_>>(), &widths.iter().map(|w| w.1).collect::<Vec<_>>(), y)
}

fn unfan(p: &PanelDraft, q: P2) -> P2 {
    let Some(r) = p.fan else { return q };
    let reach = q[0].hypot(r - q[1]);
    [q[0].atan2(r - q[1]) * reach, r - reach]
}

impl<'a> Fitter<'a> {
    pub fn new(info: &'a Info, draft: &'a Draft) -> Fitter<'a> {
        let n = draft.panels.len();
        let mut f = Fitter { info, draft, corr: vec![Vec::new(); n], lofts: (0..n).map(|_| None).collect(), rim: Vec::new(), falls: Vec::new() };
        f.falls = (0..n).map(|i| f.build_fall(i)).collect();
        f.build_corrections();
        for i in 0..n {
            if draft.panels[i].kind == Kind::Sleeve {
                f.lofts[i] = f.build_loft(i);
            }
            if draft.panels[i].kind == Kind::Collar {
                f.rim = f.build_rim();
            }
        }
        f
    }

    pub fn cuff_axial(&self, pi: usize) -> Option<f64> {
        self.lofts[pi].as_ref().map(|l| l.cuff)
    }

    fn d_at(&self, p: &PanelDraft, y: f64) -> f64 {
        let table = &p.side_sum;
        if table.is_empty() {
            return MIN_D;
        }
        let ys: Vec<f64> = table.iter().map(|t| t.0).collect();
        let at = |yy: f64| -> f64 {
            let sum = interp_table(&ys, &table.iter().map(|t| t.1).collect::<Vec<_>>(), yy);
            let y_w = p.y0 + yy;
            let ring_y = match p.hip_clamp {
                Some(c) if y_w < c => c,
                _ => y_w,
            };
            let per = self.info.ring_perimeter(ring_y);
            ((2.0 * sum - per) / std::f64::consts::TAU).clamp(MIN_D, 260.0)
        };
        if y <= 0.0 {
            at(y)
        } else {
            let d0 = at(0.0);
            let k = (y / p.ad.max(1.0)).clamp(0.0, 1.0);
            d0 + (p.d_top - d0) * k
        }
    }

    fn ring_at(p: &PanelDraft, y: f64) -> f64 {
        p.hip_clamp.map_or(y, |c| y.max(c))
    }

    /// Follows the threads of a piece that lies round the trunk, so that it is laid on without stretching it.
    fn build_fall(&self, pi: usize) -> Option<Fall> {
        let p = &self.draft.panels[pi];
        if !matches!(p.kind, Kind::Bodice | Kind::Skirt | Kind::Band) {
            return None;
        }
        let pts: Vec<P2> = p.runs.iter().flat_map(|r| p.run_poly(&r.0, None)).map(|q| unfan(p, q)).collect();
        let reach = |i: usize| pts.iter().fold([0.0f64, 0.0f64], |a, q| [a[0].min(q[i]), a[1].max(q[i])]);
        let ([left, right], [low, high]) = (reach(0), reach(1));
        let apart = ((right - left) / FALL_ROWS as f64).max(1e-6);
        let line = |arc: f64, step: f64, to: f64| self.info.march(p.y0, step, (to / FALL_STEP).ceil() as usize + 1, arc, p.back, &|y| Self::ring_at(p, y), &|v| self.d_at(p, v));
        let rows = |step: f64, to: f64| (0..=FALL_ROWS).map(|k| line(left + apart * k as f64, step, to)).collect();
        Some(Fall { left, apart, up: rows(FALL_STEP, high), down: rows(-FALL_STEP, -low) })
    }

    fn base(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let q = unfan(p, q);
        let y_w = self.falls[pi].as_ref().map_or(p.y0 + q[1], |f| f.at(q[0], q[1]));
        let ring_y = Self::ring_at(p, y_w);
        let d = self.d_at(p, q[1]);
        let pts = self.info.ring_pts(ring_y, d);
        let start = if p.back { RING_N / 2 } else { 0 };
        let a = at_arc(&pts, start, q[0]);
        [a[0], y_w, a[1]]
    }

    #[allow(clippy::type_complexity)]
    fn build_circles(&mut self) {
        let d = self.draft;
        let sets: [(usize, bool, [(&str, f64); 2]); 2] = [(0, true, [("armhole_r", 1.0), ("armhole_l", -1.0)]), (1, false, [("armhole_l", 1.0), ("armhole_r", -1.0)])];
        for (pi, front, runs) in sets {
            for (run, sign) in runs {
                let Some(arm) = self.info.arms.iter().find(|a| a.sign == sign) else { continue };
                let mut poly = d.panels[pi].run_poly(run, None);
                let rises = poly.first().map(|p| p[1]) < poly.last().map(|p| p[1]);
                if rises != front {
                    poly.reverse();
                }
                for k in 0..=20 {
                    let t = k as f64 / 20.0;
                    let q = at_frac(&poly, t);
                    let g = if front { 0.5 * t } else { 0.5 + 0.5 * t };
                    let target = arm.circle(g, arm.root_radius(), ROOT_AXIAL);
                    let base = self.base(pi, q);
                    self.corr[pi].push((q, sub(target, base)));
                }
            }
        }
        let shoulders: [(&str, &str, f64); 2] = [("shoulder_r", "shoulder_l", 1.0), ("shoulder_l", "shoulder_r", -1.0)];
        for (fr, br, sign) in shoulders {
            let Some(arm) = self.info.arms.iter().find(|a| a.sign == sign) else { continue };
            let orient = |mut poly: Vec<P2>| -> Vec<P2> {
                if poly.first().map(|p| p[0].abs()) < poly.last().map(|p| p[0].abs()) {
                    poly.reverse();
                }
                poly
            };
            let pf = orient(d.panels[0].run_poly(fr, None));
            let pb = orient(d.panels[1].run_poly(br, None));
            if pf.len() < 2 || pb.len() < 2 {
                continue;
            }
            let np_f = pf[pf.len() - 1];
            let np_b = pb[pb.len() - 1];
            let np_mid = lerp(self.base(0, np_f), self.base(1, np_b), 0.5);
            let sp = arm.circle(0.5, arm.root_radius(), ROOT_AXIAL);
            for (pi, poly) in [(0usize, &pf), (1usize, &pb)] {
                for k in 0..=12 {
                    let t = k as f64 / 12.0;
                    let q = at_frac(poly, t);
                    let target = lerp(sp, np_mid, t);
                    let base = self.base(pi, q);
                    self.corr[pi].push((q, sub(target, base)));
                }
            }
        }
    }

    fn build_corrections(&mut self) {
        if self.draft.circles {
            self.build_circles();
        }
        for s in &self.draft.seams {
            if !s.fix {
                continue;
            }
            let poly = |refs: &[super::draft::SpanRef]| -> Vec<P2> {
                let mut out: Vec<P2> = Vec::new();
                for r in refs {
                    let pl = self.draft.panels[r.panel].run_poly(&r.run, r.t);
                    if out.is_empty() {
                        out = pl;
                    } else {
                        out.extend(pl.into_iter().skip(1));
                    }
                }
                out
            };
            let (pa, pb) = (poly(&s.a), poly(&s.b));
            if pa.len() < 2 || pb.len() < 2 {
                continue;
            }
            let (ia, ib) = (s.a[0].panel, s.b[0].panel);
            let n = 16;
            for k in 0..=n {
                let t = k as f64 / n as f64;
                let qa = at_frac(&pa, t);
                let qb = at_frac(&pb, 1.0 - t);
                let (ma, mb) = (self.base(ia, qa), self.base(ib, qb));
                let target = lerp(ma, mb, 0.5);
                self.corr[ia].push((qa, sub(target, ma)));
                self.corr[ib].push((qb, sub(target, mb)));
            }
        }
    }

    fn displacement(&self, pi: usize, q: P2) -> V {
        let list = &self.corr[pi];
        let mut num = [0.0; 3];
        let mut den = 0.0;
        let mut dmin = f64::MAX;
        for (c, dv) in list {
            let d = d2(*c, q);
            dmin = dmin.min(d);
            if d >= SUPPORT {
                continue;
            }
            let w = ((SUPPORT - d) / (SUPPORT * d.max(1.0))).powi(2);
            num = add(num, mul(*dv, w));
            den += w;
        }
        if den <= 0.0 || dmin >= SUPPORT {
            return [0.0; 3];
        }
        let fall = (1.0 - dmin / SUPPORT).powi(2);
        mul(num, fall / den)
    }

    fn push_out(&self, v: V, extra: f64) -> V {
        let (p, _) = ffb_sim::collide::resolve(std::slice::from_ref(&self.info.prep), DVec3::new(v[0], v[1], v[2]), self.info.skin + extra);
        [p.x, p.y, p.z]
    }

    fn torso(&self, pi: usize, q: P2) -> V {
        let m = add(self.base(pi, q), self.displacement(pi, q));
        self.push_out(m, 1.5)
    }

    fn build_loft(&self, pi: usize) -> Option<Loft> {
        let p = &self.draft.panels[pi];
        let sl = p.sleeve.as_ref()?;
        let arm = self.info.arms.iter().find(|a| a.sign == sl.sign)?;
        let mut cap_x = Vec::new();
        let mut cap_y = Vec::new();
        let mut cap_f = Vec::new();
        let total: f64 = sl.cap.windows(2).map(|w| d2(w[0], w[1])).sum();
        let mut acc = 0.0;
        for (i, c) in sl.cap.iter().enumerate() {
            if i > 0 {
                acc += d2(sl.cap[i - 1], *c);
            }
            cap_x.push(c[0]);
            cap_y.push(c[1]);
            cap_f.push(acc / total);
        }
        let n = 160;
        let mut table = Vec::with_capacity(n + 1);
        let (fi, fr) = &sl.front;
        let (bi, br) = &sl.back;
        let mut front = self.draft.panels[*fi].run_poly(fr, None);
        if front.first().map(|p| p[1]) > front.last().map(|p| p[1]) {
            front.reverse();
        }
        let mut back = self.draft.panels[*bi].run_poly(br, None);
        if back.first().map(|p| p[1]) < back.last().map(|p| p[1]) {
            back.reverse();
        }
        for k in 0..=n {
            let f = k as f64 / n as f64;
            if self.draft.circles {
                table.push(arm.circle(f, arm.root_radius(), ROOT_AXIAL));
            } else if f <= 0.5 {
                table.push(self.torso(*fi, at_frac(&front, f / 0.5)));
            } else {
                table.push(self.torso(*bi, at_frac(&back, (f - 0.5) / 0.5)));
            }
        }
        let (down, front_dir) = (arm.down, arm.front);
        let (hw, ls) = if sl.widths.is_empty() || sl.ls <= UPPER { (sl.hw, sl.ls) } else { (width_at(&sl.widths, -UPPER), UPPER) };
        let radius = hw / std::f64::consts::TAU;
        let mut best = (f64::MAX, 100.0);
        let mut t = 60.0;
        while t < arm.length + 120.0 {
            let c = add(arm.shoulder, mul(arm.axis, t));
            let mut err = 0.0;
            for (k, l) in table.iter().enumerate().step_by(4) {
                let f = k as f64 / n as f64;
                let th = std::f64::consts::TAU * f;
                let r = add(c, add(mul(down, radius * th.cos()), mul(front_dir, radius * th.sin())));
                let xn = interp_table(&cap_f, &cap_x, f);
                let pat = interp_table(&cap_x, &cap_y, xn) + ls;
                err += (len(sub(*l, r)) - pat).powi(2);
            }
            if err < best.0 {
                best = (err, t);
            }
            t += 2.0;
        }
        let centre = add(arm.shoulder, mul(arm.axis, best.1));
        Some(Loft { sign: sl.sign, table, centre, a: down, b: front_dir, radius, cap_x, cap_y, cap_f, bw: sl.bw, hw, ls, cuff: best.1, widths: sl.widths.clone() })
    }

    fn sleeve(&self, pi: usize, q: P2) -> V {
        let Some(l) = self.lofts[pi].as_ref() else { return [0.0; 3] };
        let x = if l.sign < 0.0 { l.bw - q[0] } else { q[0] };
        let y = q[1];
        if y < -l.ls && !l.widths.is_empty() {
            return self.lower_sleeve(l, x, y);
        }
        let (xl, xr) = if y >= 0.0 {
            (0.0, l.bw)
        } else {
            let k = (-y / l.ls).clamp(0.0, 1.0);
            let xl = (l.bw - l.hw) * 0.5 * k;
            (xl, l.bw - xl)
        };
        let fx = ((x - xl) / (xr - xl).max(1e-6)).clamp(0.0, 1.0);
        let xn = fx * l.bw;
        let f = interp_table(&l.cap_x, &l.cap_f, xn);
        let ycap = interp_table(&l.cap_x, &l.cap_y, xn);
        let t = ((ycap - y) / (ycap + l.ls).max(1e-6)).clamp(0.0, 1.0);
        let n = l.table.len() - 1;
        let fi = f.clamp(0.0, 1.0) * n as f64;
        let i = (fi.floor() as usize).min(n - 1);
        let w = fi - i as f64;
        let top = lerp(l.table[i], l.table[i + 1], w);
        let even = t * t * (3.0 - 2.0 * t);
        let th = std::f64::consts::TAU * (f + (fx - f) * even);
        let ring = match self.info.arms.iter().find(|a| a.sign == l.sign) {
            Some(arm) => arm.ring(f + (fx - f) * even, l.radius, l.cuff),
            None => add(l.centre, add(mul(l.a, l.radius * th.cos()), mul(l.b, l.radius * th.sin()))),
        };
        self.push_out(lerp(top, ring, t), 1.5)
    }

    /// The part of a long sleeve that lies in rings round the arm, on past the elbow.
    fn lower_sleeve(&self, l: &Loft, x: f64, y: f64) -> V {
        let Some(arm) = self.info.arms.iter().find(|a| a.sign == l.sign) else { return [0.0; 3] };
        let width = width_at(&l.widths, y);
        let share = ((x - 0.5 * (l.bw - width)) / width.max(1.0)).clamp(0.0, 1.0);
        let past = -y - l.ls;
        self.push_out(arm.ring(share, width / std::f64::consts::TAU, l.cuff + past), 1.5)
    }

    /// The sewn neck edge from the centre back over the wearer's right to the front and on round the left.
    fn build_rim(&self) -> Vec<V> {
        let mut out: Vec<V> = Vec::new();
        for (panel, run) in [(1, "neck_r"), (0, "neck_l"), (0, "neck_r"), (1, "neck_l")] {
            let mut line = self.draft.panels[panel].run_poly(run, None);
            line.reverse();
            out.extend((0..=32).skip(usize::from(!out.is_empty())).map(|k| self.torso(panel, at_frac(&line, f64::from(k) / 32.0))));
        }
        out
    }

    fn collar(&self, pi: usize, q: P2) -> V {
        let p = &self.draft.panels[pi];
        let half = p.side_sum.first().map_or(1.0, |s| s.1);
        if self.rim.len() < 2 {
            return self.torso(pi, q);
        }
        let share = ((q[0] + half) / (2.0 * half)).clamp(0.0, 1.0);
        let total: f64 = self.rim.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        let mut left = share * total;
        let mut at = self.rim[self.rim.len() - 1];
        for w in self.rim.windows(2) {
            let l = len(sub(w[1], w[0]));
            if left <= l {
                at = lerp(w[0], w[1], left / l.max(1e-9));
                break;
            }
            left -= l;
        }
        let mean = mul(self.rim.iter().fold([0.0; 3], |a, b| add(a, *b)), 1.0 / self.rim.len() as f64);
        let inward = [(mean[0] - at[0]) * LEAN, 0.0, (mean[2] - at[2]) * LEAN];
        let rise = q[1] / 35.0;
        self.push_out(add(at, [inward[0] * rise, q[1], inward[2] * rise]), 1.5)
    }

    pub fn point(&self, pi: usize, q: P2) -> V {
        match self.draft.panels[pi].kind {
            Kind::Sleeve => self.sleeve(pi, q),
            Kind::Collar => self.collar(pi, q),
            Kind::Leg => match &self.draft.panels[pi].leg {
                Some(leg) => self.push_out(super::legs::place(self.info, &self.draft.panels[pi], leg, q), 1.5),
                None => [0.0; 3],
            },
            _ => self.torso(pi, q),
        }
    }
}
