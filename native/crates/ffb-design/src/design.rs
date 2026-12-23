#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Top,
    Dress,
    AoDai,
    Skirt,
    Trousers,
}

impl Kind {
    pub const ALL: [Kind; 5] = [Kind::Top, Kind::Dress, Kind::AoDai, Kind::Skirt, Kind::Trousers];

    pub fn id(self) -> &'static str {
        match self {
            Kind::Top => "top",
            Kind::Dress => "dress",
            Kind::AoDai => "ao_dai",
            Kind::Skirt => "skirt",
            Kind::Trousers => "trousers",
        }
    }

    pub fn parse(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.id() == id)
    }

    pub fn has_bodice(self) -> bool {
        matches!(self, Kind::Top | Kind::Dress | Kind::AoDai)
    }

    /// The knobs that change this garment, in the order a person would think of them.
    pub fn knobs(self) -> &'static [Knob] {
        match self {
            Kind::Top => &[Knob::Length, Knob::Fit, Knob::Sleeve, Knob::SleeveFlare, Knob::NeckDepth, Knob::Waist, Knob::Flare, Knob::Slit],
            Kind::Dress => &[Knob::Length, Knob::Fit, Knob::Sleeve, Knob::SleeveFlare, Knob::NeckDepth, Knob::Waist, Knob::Flare, Knob::Slit],
            Kind::AoDai => &[Knob::Length, Knob::Fit, Knob::Sleeve, Knob::SleeveFlare, Knob::NeckDepth, Knob::Waist, Knob::Flare, Knob::Slit],
            Kind::Skirt => &[Knob::Length, Knob::Fit, Knob::Flare, Knob::Slit],
            Kind::Trousers => &[Knob::Length, Knob::Fit, Knob::Flare],
        }
    }

    pub fn necks(self) -> &'static [Neck] {
        match self {
            Kind::Top | Kind::Dress => &[Neck::Round, Neck::V, Neck::Boat, Neck::Square, Neck::Stand],
            Kind::AoDai => &[Neck::Stand, Neck::Round, Neck::Boat, Neck::V, Neck::Square],
            Kind::Skirt | Kind::Trousers => &[],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Neck {
    Round,
    V,
    Boat,
    Square,
    Stand,
}

impl Neck {
    pub const ALL: [Neck; 5] = [Neck::Round, Neck::V, Neck::Boat, Neck::Square, Neck::Stand];

    pub fn id(self) -> &'static str {
        match self {
            Neck::Round => "round",
            Neck::V => "v",
            Neck::Boat => "boat",
            Neck::Square => "square",
            Neck::Stand => "stand",
        }
    }

    pub fn parse(id: &str) -> Option<Neck> {
        Neck::ALL.into_iter().find(|k| k.id() == id)
    }
}

/// A choice a person can slide from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Knob {
    Length,
    Fit,
    Sleeve,
    SleeveFlare,
    NeckDepth,
    Waist,
    Flare,
    Slit,
}

pub const KNOBS: [Knob; 8] = [Knob::Length, Knob::Fit, Knob::Sleeve, Knob::SleeveFlare, Knob::NeckDepth, Knob::Waist, Knob::Flare, Knob::Slit];

impl Knob {
    pub fn id(self) -> &'static str {
        match self {
            Knob::Length => "length",
            Knob::Fit => "fit",
            Knob::Sleeve => "sleeve",
            Knob::SleeveFlare => "sleeve_flare",
            Knob::NeckDepth => "neck_depth",
            Knob::Waist => "waist",
            Knob::Flare => "flare",
            Knob::Slit => "slit",
        }
    }

    pub fn parse(id: &str) -> Option<Knob> {
        KNOBS.into_iter().find(|k| k.id() == id)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub kind: Kind,
    pub neck: Neck,
    /// A zip or a row of buttons that lets the garment open to get in.
    pub opening: bool,
    /// How far the fabric stretches in comfort: 0 for woven cloth, about 0.25 for a T-shirt knit, 0.5 for sportswear.
    pub stretch: f64,
    values: [f64; 8],
}

impl Design {
    pub fn new(kind: Kind) -> Design {
        let mut d = Design { kind, neck: Neck::Round, opening: false, stretch: 0.0, values: [0.0; 8] };
        let set: &[(Knob, f64)] = match kind {
            Kind::Top => &[(Knob::Length, 45.0), (Knob::Fit, 50.0), (Knob::Sleeve, 30.0), (Knob::SleeveFlare, 20.0), (Knob::NeckDepth, 25.0), (Knob::Waist, 15.0), (Knob::Flare, 10.0)],
            Kind::Dress => &[(Knob::Length, 45.0), (Knob::Fit, 40.0), (Knob::Sleeve, 0.0), (Knob::SleeveFlare, 20.0), (Knob::NeckDepth, 35.0), (Knob::Waist, 55.0), (Knob::Flare, 40.0)],
            Kind::AoDai => &[(Knob::Length, 80.0), (Knob::Fit, 20.0), (Knob::Sleeve, 100.0), (Knob::SleeveFlare, 15.0), (Knob::NeckDepth, 0.0), (Knob::Waist, 75.0), (Knob::Flare, 25.0), (Knob::Slit, 100.0)],
            Kind::Skirt => &[(Knob::Length, 40.0), (Knob::Fit, 40.0), (Knob::Flare, 40.0)],
            Kind::Trousers => &[(Knob::Length, 95.0), (Knob::Fit, 40.0), (Knob::Flare, 30.0)],
        };
        for (k, v) in set {
            d.set(*k, *v);
        }
        if kind == Kind::AoDai {
            d.neck = Neck::Stand;
        }
        d.opening = matches!(kind, Kind::AoDai | Kind::Skirt | Kind::Trousers | Kind::Dress);
        if kind == Kind::Top {
            d.stretch = 0.25;
        }
        d
    }

    pub fn get(&self, knob: Knob) -> f64 {
        self.values[knob as usize]
    }

    /// Sets a knob, kept within 0 to 100. A number that is not finite changes nothing.
    pub fn set(&mut self, knob: Knob, value: f64) {
        if value.is_finite() {
            self.values[knob as usize] = value.clamp(0.0, 100.0);
        }
    }

    pub fn with(mut self, knob: Knob, value: f64) -> Design {
        self.set(knob, value);
        self
    }

    /// The same wishes on another kind of garment: shared knobs are kept, the rest take that garment's defaults.
    pub fn turned_into(&self, kind: Kind) -> Design {
        if kind == self.kind {
            return self.clone();
        }
        let mut next = Design::new(kind);
        for k in [Knob::Fit, Knob::Sleeve, Knob::SleeveFlare, Knob::Waist] {
            if self.kind.knobs().contains(&k) && kind.knobs().contains(&k) && kind != Kind::AoDai && self.kind != Kind::AoDai {
                next.set(k, self.get(k));
            }
        }
        if kind.necks().contains(&self.neck) && self.kind.has_bodice() && kind != Kind::AoDai {
            next.neck = self.neck;
        }
        next.stretch = self.stretch;
        next
    }
}
