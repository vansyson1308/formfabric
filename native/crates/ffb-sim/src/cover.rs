use glam::DVec3;

use crate::solver::Solver;
use crate::Cover;

const ROUNDS: usize = 2;
const STEP_CAP: f64 = 1.0;

impl Solver {
    /// Keeps cloth that is sewn on top of other cloth on its outer side. Only the outer piece is moved, so nothing is pushed into a body.
    pub(crate) fn cover_frame(&mut self) {
        if self.model.covers.is_empty() {
            return;
        }
        let covers = std::mem::take(&mut self.model.covers);
        for _ in 0..ROUNDS {
            let mut any = false;
            for c in &covers {
                any |= self.uncross(c);
            }
            if !any {
                break;
            }
        }
        self.model.covers = covers;
        self.xn.clone_from(&self.x);
    }

    fn uncross(&mut self, c: &Cover) -> bool {
        let a = c.a as usize;
        let t = c.over.map(|v| v as usize);
        let w = c.w.map(f64::from);
        let n = (self.x[t[1]] - self.x[t[0]]).cross(self.x[t[2]] - self.x[t[0]]).normalize_or_zero();
        let blend = |x: &[DVec3]| x[t[0]] * w[0] + x[t[1]] * w[1] + x[t[2]] * w[2];
        let missing = f64::from(c.gap) - (self.x[a] - blend(&self.x)).dot(n);
        if n == DVec3::ZERO || missing <= 0.0 || self.pinned[a] {
            return false;
        }
        let closing = (blend(&self.v) - self.v[a]).dot(n).max(0.0);
        self.x[a] += n * missing.min(STEP_CAP);
        self.v[a] += n * closing;
        true
    }
}
