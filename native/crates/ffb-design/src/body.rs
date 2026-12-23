/// What a design needs to know about a person, in millimetres. Heights are above the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub height: f64,
    pub bust: f64,
    pub waist: f64,
    pub hip: f64,
    pub neck: f64,
    pub head: f64,
    pub shoulder: f64,
    pub arm: f64,
    pub bicep: f64,
    pub hand: f64,
    pub thigh: f64,
    pub calf: f64,
    pub y_shoulder: f64,
    pub y_bust: f64,
    pub y_waist: f64,
    pub y_hip: f64,
    pub y_crotch: f64,
    pub y_knee: f64,
}

impl Body {
    /// A whole body from the five numbers a person can take with a tape. The rest follows common proportions and is
    /// replaced by measured values when a 3D body is there.
    pub fn from_tape(height: f64, bust: f64, waist: f64, hip: f64, neck: f64) -> Body {
        Body {
            height,
            bust,
            waist,
            hip,
            neck,
            head: 0.2 * height + 230.0,
            shoulder: 0.215 * height,
            arm: 0.33 * height,
            bicep: 0.31 * bust,
            hand: 0.125 * height,
            thigh: 0.58 * hip,
            calf: 0.37 * hip,
            y_shoulder: 0.818 * height,
            y_bust: 0.72 * height,
            y_waist: 0.62 * height,
            y_hip: 0.51 * height,
            y_crotch: 0.465 * height,
            y_knee: 0.28 * height,
        }
    }

    /// Whether every number is one a person can have, so that nothing downstream meets a missing or absurd value.
    pub fn sound(&self) -> bool {
        let up = [0.0, self.y_knee, self.y_crotch, self.y_hip, self.y_waist, self.y_bust, self.y_shoulder, self.height, 2600.0];
        let girths = [self.bust, self.waist, self.hip, self.neck, self.head, self.shoulder, self.arm, self.bicep, self.hand, self.thigh, self.calf];
        up.windows(2).all(|w| w[0] < w[1]) && girths.iter().all(|g| (30.0..3000.0).contains(g))
    }

    /// Girth of one leg at a height above the floor.
    pub fn leg(&self, y: f64) -> f64 {
        let knee = 0.5 * (self.thigh + self.calf) * 0.93;
        let ankle = self.calf * 0.66;
        let table = [(0.0, ankle), (0.35 * self.y_knee, ankle), (0.75 * self.y_knee, self.calf), (self.y_knee, knee), (self.y_crotch, self.thigh)];
        crate::cut::along(&table, y)
    }

    /// Girth of the trunk at a height above the floor, from the hip line up to the bust line.
    pub fn trunk(&self, y: f64) -> f64 {
        crate::cut::along(&[(self.y_hip, self.hip), (self.y_waist, self.waist), (self.y_bust, self.bust)], y)
    }
}

impl Default for Body {
    fn default() -> Body {
        Body::from_tape(1560.0, 840.0, 680.0, 900.0, 330.0)
    }
}
