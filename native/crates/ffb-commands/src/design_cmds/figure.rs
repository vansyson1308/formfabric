use ffb_design::{Body, Form};

use crate::sample_cmds::draft::arm_ring_arcs;
use crate::sample_cmds::Info;

const NECK_OFF: f64 = 10.0;

/// A posed 3D body as the drafting sees it: heights above its floor.
pub(crate) struct Figure<'a> {
    info: &'a Info,
    body: Body,
}

/// The sizes of a 3D body. What no slice of it gives follows common proportions.
pub(crate) fn sizes(info: &Info) -> Body {
    let up = |y: f64| y - info.y_floor;
    let round = |sign: f64, y: f64| {
        let r = info.leg_ring(sign, y);
        (0..r.len()).map(|k| { let (a, b) = (r[k], r[(k + 1) % r.len()]); (a[0] - b[0]).hypot(a[1] - b[1]) }).sum::<f64>()
    };
    let tau = std::f64::consts::TAU;
    let mut b = Body::from_tape(info.measure("height").max(up(info.y_neck) + 100.0), info.measure("bust"), info.measure("waist"), info.measure("hip"), tau * info.neck_r);
    b.shoulder = info.measure("shoulder_width").max(200.0);
    b.arm = info.measure("arm_length").max(250.0);
    b.bicep = (tau * info.arms[0].radius(80.0)).max(120.0);
    b.y_shoulder = up(info.y_sp);
    b.y_bust = up(info.y_chest);
    b.y_waist = up(info.y_waist);
    b.y_hip = up(info.y_hip);
    b.y_crotch = up(info.y_crotch).min(b.y_hip - 15.0);
    b.y_knee = up(info.y_knee).min(b.y_crotch - 150.0);
    b.thigh = round(1.0, info.y_crotch - 12.0);
    b.calf = (0..8).map(|k| round(1.0, info.y_floor + b.y_knee * (0.55 + 0.05 * f64::from(k)))).fold(0.0, f64::max);
    b
}

impl<'a> Figure<'a> {
    pub fn new(info: &'a Info) -> Figure<'a> {
        Figure { info, body: sizes(info) }
    }

    fn real(&self, y: f64) -> f64 {
        y + self.info.y_floor
    }
}

impl Form for Figure<'_> {
    fn body(&self) -> &Body {
        &self.body
    }

    fn around(&self, y: f64) -> f64 {
        self.info.ring_perimeter(self.real(y))
    }

    fn out(&self, y: f64, x: f64) -> f64 {
        let (front, back) = arm_ring_arcs(self.info, self.real(y), NECK_OFF, x);
        0.5 * (front + back)
    }

    fn up(&self, y0: f64, y1: f64, out: f64) -> f64 {
        let along = |back: bool| self.info.march_len(self.real(y0), self.real(y1), out, back, NECK_OFF);
        0.5 * (along(false) + along(true))
    }

    fn underarm(&self) -> f64 {
        self.info.y_armpit - self.info.y_floor
    }

    fn armhole(&self) -> f64 {
        std::f64::consts::PI * self.info.arms[0].root_radius() * 1.02
    }

    fn shoulder(&self) -> [f64; 2] {
        [0.5 * self.body.shoulder + 8.0, self.info.y_sp - 3.0 - self.info.y_floor]
    }

    fn neck(&self) -> [f64; 2] {
        [self.info.neck_r + 14.0, self.info.y_neck + 6.0 - self.info.y_floor]
    }
}
