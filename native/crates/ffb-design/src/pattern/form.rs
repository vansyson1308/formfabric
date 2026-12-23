use crate::Body;

use super::P;

/// What the drafting asks of a figure. A 3D body answers from its surface; a [`Body`] taken with a tape answers from
/// common proportions. Heights are above the floor, `out` runs along the surface from the centre line to the side.
pub trait Form {
    fn body(&self) -> &Body;

    /// Girth of the trunk.
    fn around(&self, y: f64) -> f64 {
        self.body().trunk(y)
    }

    /// Length along the surface from the centre line to the point `x` to the side.
    fn out(&self, _y: f64, x: f64) -> f64 {
        x * 1.03
    }

    /// Length up along the surface between two heights, the mean of front and back.
    fn up(&self, y0: f64, y1: f64, _out: f64) -> f64 {
        (y1 - y0) * 1.04
    }

    /// Half of what the front needs more than the back between two heights, for the bust and the way the neck leans.
    fn balance(&self, y0: f64, y1: f64, _out: f64) -> f64 {
        0.05 * (y1 - y0)
    }

    /// Height where the arm joins the trunk.
    fn underarm(&self) -> f64 {
        let b = self.body();
        b.y_shoulder - 0.48 * (b.y_shoulder - b.y_bust).max(120.0)
    }

    /// The least length of half an armhole, from the shoulder to the underarm.
    fn armhole(&self) -> f64 {
        (0.235 * self.body().bust).max(0.62 * self.body().bicep)
    }

    /// The shoulder tip, as (to the side, height).
    fn shoulder(&self) -> P {
        [0.5 * self.body().shoulder + 6.0, self.body().y_shoulder]
    }

    /// Where the shoulder line meets the neck.
    fn neck(&self) -> P {
        [self.body().neck / std::f64::consts::TAU + 12.0, self.body().y_shoulder + 45.0]
    }
}

impl Form for Body {
    fn body(&self) -> &Body {
        self
    }
}
