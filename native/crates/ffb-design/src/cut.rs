use crate::{Body, Design, Kind, Knob, Neck};

/// Linear interpolation in a table sorted by its first column, held flat beyond both ends.
pub(crate) fn along(table: &[(f64, f64)], x: f64) -> f64 {
    if x <= table[0].0 {
        return table[0].1;
    }
    for w in table.windows(2) {
        if x <= w[1].0 {
            let t = (x - w[0].0) / (w[1].0 - w[0].0).max(1e-9);
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    table[table.len() - 1].1
}

fn mix(low: f64, mid: f64, high: f64, knob: f64) -> f64 {
    along(&[(0.0, low), (50.0, mid), (100.0, high)], knob)
}

#[derive(Debug, Clone, PartialEq)]
pub struct NeckLine {
    pub kind: Neck,
    /// From the centre to the neck end of the shoulder seam.
    pub half_width: f64,
    pub front_drop: f64,
    pub back_drop: f64,
    /// Length of the whole neck edge.
    pub edge: f64,
    pub collar: f64,
}

/// The finished sizes of a garment in millimetres: girths as sewn, heights above the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct Cut {
    pub kind: Kind,
    pub bust: f64,
    pub waist: f64,
    pub hip: f64,
    pub hem: f64,
    pub y_hem: f64,
    /// Where the side slits stop; equal to `y_hem` when there is none.
    pub y_slit: f64,
    pub neck: Option<NeckLine>,
    pub sleeve: f64,
    pub sleeve_top: f64,
    pub sleeve_hem: f64,
    pub thigh: f64,
    pub leg_hem: f64,
}

/// The hem heights a kind of garment runs between, as (length 0, length 100).
fn hems(kind: Kind, b: &Body) -> (f64, f64) {
    match kind {
        Kind::Top => (b.y_waist - 10.0, b.y_crotch - 0.35 * (b.y_crotch - b.y_knee)),
        Kind::Dress | Kind::Skirt => (b.y_crotch - 70.0, 40.0),
        Kind::AoDai => (b.y_knee, 60.0),
        Kind::Trousers => (b.y_crotch - 70.0, 25.0),
    }
}

/// The length knob that gives a finished length in millimetres, measured from the shoulder or, without a bodice,
/// from the waist.
pub fn length_for(kind: Kind, b: &Body, finished: f64) -> f64 {
    let top = if kind.has_bodice() { b.y_shoulder } else { b.y_waist };
    let (short, long) = hems(kind, b);
    ((short - (top - finished)) / (short - long) * 100.0).clamp(0.0, 100.0)
}

/// Length of a quarter ellipse with half axes a and b (Ramanujan).
fn quarter(a: f64, b: f64) -> f64 {
    let h = ((a - b) / (a + b).max(1e-9)).powi(2);
    std::f64::consts::PI * (a + b) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt())) / 4.0
}

fn neck_line(d: &Design, b: &Body) -> NeckLine {
    let base = b.neck / std::f64::consts::TAU;
    let k = d.get(Knob::NeckDepth) / 100.0;
    let shoulder = 0.5 * b.shoulder;
    let chest = (b.y_shoulder - b.y_bust).max(1.25 * base + 30.0);
    let down = |start: f64, share: f64| start.min(0.6 * chest) + (share * chest - start.min(0.6 * chest)) * k;
    let (half_width, front_drop, back_drop) = match d.neck {
        Neck::Round => (base + 12.0 + 58.0 * k, down(1.25 * base, 0.85), 20.0 + 35.0 * k),
        Neck::V => (base + 12.0 + 48.0 * k, down(1.9 * base, 1.0), 20.0 + 30.0 * k),
        Neck::Boat => (base + 0.45 * (shoulder - base) + 0.3 * (shoulder - base) * k, 0.9 * base + 40.0 * k, 18.0 + 25.0 * k),
        Neck::Square => (base + 22.0 + 50.0 * k, down(1.4 * base, 0.85), 25.0 + 35.0 * k),
        Neck::Stand => {
            let edge = |w: f64| 2.0 * (quarter(w, 1.12 * w) + quarter(w, 0.3 * w));
            let w = (b.neck + 14.0 + 26.0 * k) / edge(1.0);
            (w, 1.12 * w, 0.3 * w)
        }
    };
    let edge = |scale: f64| {
        let (w, front, back) = ((half_width * scale).min(shoulder - 30.0), front_drop * scale, back_drop * scale);
        let front = match d.neck {
            Neck::V => w.hypot(front),
            Neck::Square => w + front,
            _ => quarter(w, front),
        };
        2.0 * (front + quarter(w, back))
    };
    let scale = ((b.neck + 12.0) / edge(1.0)).max(1.0);
    NeckLine {
        kind: d.neck,
        half_width: (half_width * scale).min(shoulder - 30.0),
        front_drop: front_drop * scale,
        back_drop: back_drop * scale,
        edge: edge(scale),
        collar: if d.neck == Neck::Stand { 35.0 } else { 0.0 },
    }
}

pub fn cut(d: &Design, b: &Body) -> Cut {
    let k = |knob: Knob| d.get(knob);
    let fit = k(Knob::Fit);
    let snug = 1.0 - d.stretch.clamp(0.0, 0.6) * 0.35 * (1.0 - fit / 100.0);
    let bust = b.bust * snug + mix(35.0, 95.0, 280.0, fit);
    let hip = b.hip * snug + mix(35.0, 80.0, 260.0, fit);
    let (short, long) = hems(d.kind, b);
    let y_hem = short + (long - short) * k(Knob::Length) / 100.0;
    let close = b.waist * snug + mix(22.0, 45.0, 180.0, fit);
    let straight = if d.kind.has_bodice() { bust.min(hip.max(close)).max(close) } else { close };
    let waist = if d.kind.has_bodice() { straight + (close.min(straight) - straight) * k(Knob::Waist) / 100.0 } else { b.waist + mix(12.0, 15.0, 30.0, fit) };
    let drop = (b.y_hip - y_hem).max(0.0);
    let hem = if d.kind == Kind::Trousers || y_hem >= b.y_hip {
        let at = if y_hem >= b.y_waist { waist } else { waist + (hip - waist) * ((b.y_waist - y_hem) / (b.y_waist - b.y_hip)).clamp(0.0, 1.0) };
        at + 260.0 * k(Knob::Flare) / 100.0
    } else if d.kind == Kind::AoDai {
        hip + 30.0 + 380.0 * k(Knob::Flare) / 100.0
    } else {
        let open = (260.0 * (1.0 - drop / 107.0)).max(0.0) + 2.42 * drop;
        hip - 0.12 * drop + open * k(Knob::Flare) / 100.0
    };
    let y_slit = {
        let top = match d.kind {
            Kind::AoDai => b.y_waist - 20.0,
            Kind::Top => (y_hem + 180.0).min(b.y_waist - 30.0),
            _ => b.y_hip - 60.0,
        };
        let reach = (top - y_hem).max(0.0);
        if d.kind.knobs().contains(&Knob::Slit) { y_hem + reach * k(Knob::Slit) / 100.0 } else { y_hem }
    };
    let sleeve = if d.kind.has_bodice() && k(Knob::Sleeve) >= 5.0 { along(&[(5.0, 60.0), (30.0, 0.36 * b.arm), (100.0, b.arm + 10.0)], k(Knob::Sleeve)) } else { 0.0 };
    let sleeve_top = b.bicep * snug + mix(45.0, 75.0, 190.0, fit);
    let reach = (sleeve / b.arm).clamp(0.0, 1.0);
    let sleeve_hem = if sleeve > 0.0 { sleeve_top + (b.hand + 15.0 - sleeve_top) * reach + 420.0 * reach.max(0.25) * (k(Knob::SleeveFlare) / 100.0).powf(1.3) } else { 0.0 };
    let (thigh, leg_hem) = if d.kind == Kind::Trousers {
        let thigh = b.thigh * snug + mix(45.0, 85.0, 240.0, fit);
        let down = ((b.y_crotch - y_hem) / b.y_crotch).clamp(0.0, 1.0);
        let slim = b.leg(y_hem).max(0.9 * b.hand * 1.35) + 45.0;
        let least = slim.max(thigh - 1.2 * (b.y_crotch - y_hem));
        (thigh, least + (thigh * (1.0 + 0.55 * down) - least).max(0.0) * k(Knob::Flare) / 100.0)
    } else {
        (0.0, 0.0)
    };
    Cut { kind: d.kind, bust, waist, hip, hem, y_hem, y_slit, neck: d.kind.has_bodice().then(|| neck_line(d, b)), sleeve, sleeve_top, sleeve_hem, thigh, leg_hem }
}

impl Cut {
    /// Finished girth at a height above the floor, for garments that go round the trunk.
    pub fn girth(&self, b: &Body, y: f64) -> f64 {
        let mut table = vec![(b.y_hip, self.hip), (b.y_waist, self.waist), (b.y_bust, self.bust)];
        table.retain(|p| p.0 > self.y_hem);
        table.insert(0, (self.y_hem, self.hem));
        along(&table, y)
    }
}
