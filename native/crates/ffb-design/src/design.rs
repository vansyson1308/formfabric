#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Top,
    Shirt,
    BaBa,
    Hoodie,
    Jacket,
    Vest,
    Dress,
    AoDai,
    Jumpsuit,
    Skirt,
    Pleated,
    Tiered,
    Trousers,
    Joggers,
}

impl Kind {
    pub const ALL: [Kind; 14] = [
        Kind::Top,
        Kind::Shirt,
        Kind::BaBa,
        Kind::Hoodie,
        Kind::Jacket,
        Kind::Vest,
        Kind::Dress,
        Kind::AoDai,
        Kind::Jumpsuit,
        Kind::Skirt,
        Kind::Pleated,
        Kind::Tiered,
        Kind::Trousers,
        Kind::Joggers,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Kind::Top => "top",
            Kind::Shirt => "shirt",
            Kind::BaBa => "ba_ba",
            Kind::Hoodie => "hoodie",
            Kind::Jacket => "jacket",
            Kind::Vest => "vest",
            Kind::Dress => "dress",
            Kind::AoDai => "ao_dai",
            Kind::Jumpsuit => "jumpsuit",
            Kind::Skirt => "skirt",
            Kind::Pleated => "pleated_skirt",
            Kind::Tiered => "tiered_skirt",
            Kind::Trousers => "trousers",
            Kind::Joggers => "joggers",
        }
    }

    pub fn parse(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.id() == id)
    }

    pub fn has_bodice(self) -> bool {
        !self.is_skirt() && !matches!(self, Kind::Trousers | Kind::Joggers)
    }

    pub fn has_legs(self) -> bool {
        matches!(self, Kind::Trousers | Kind::Joggers | Kind::Jumpsuit)
    }

    /// A skirt that hangs from its own waistband.
    pub fn is_skirt(self) -> bool {
        matches!(self, Kind::Skirt | Kind::Pleated | Kind::Tiered)
    }

    /// Whether it ends near the hips and is worn over something else.
    pub fn is_top(self) -> bool {
        matches!(self, Kind::Top | Kind::Shirt | Kind::BaBa | Kind::Hoodie | Kind::Jacket | Kind::Vest)
    }

    /// Worn over other clothes, so that it needs more room.
    pub fn is_outer(self) -> bool {
        matches!(self, Kind::Hoodie | Kind::Jacket)
    }

    /// Whether the hem and the cuffs end in a stretchy band.
    pub fn is_ribbed(self) -> bool {
        matches!(self, Kind::Hoodie | Kind::Jacket)
    }

    /// The knobs that change this garment, in the order a person would think of them.
    pub fn knobs(self) -> &'static [Knob] {
        use Knob::*;
        match self {
            Kind::Top | Kind::Dress | Kind::AoDai => &[Length, Fit, Sleeve, SleeveFlare, NeckDepth, Waist, Flare, Slit],
            Kind::Shirt => &[Length, Fit, Sleeve, Waist, Slit],
            Kind::BaBa => &[Length, Fit, Sleeve, SleeveFlare, NeckDepth, Waist, Slit],
            Kind::Hoodie | Kind::Jacket => &[Length, Fit, Sleeve],
            Kind::Vest => &[Length, Fit, NeckDepth, Waist],
            Kind::Jumpsuit => &[Length, Fit, Sleeve, SleeveFlare, NeckDepth, Waist, Flare],
            Kind::Skirt => &[Length, Fit, Flare, Slit],
            Kind::Pleated => &[Length, Fit, Flare],
            Kind::Tiered => &[Length, Fit, Flare],
            Kind::Trousers | Kind::Joggers => &[Length, Fit, Flare],
        }
    }

    pub fn necks(self) -> &'static [Neck] {
        match self {
            Kind::Top => &[Neck::Round, Neck::V, Neck::Boat, Neck::Square, Neck::Stand, Neck::Straps],
            Kind::Dress => &[Neck::Round, Neck::V, Neck::Boat, Neck::Square, Neck::Stand, Neck::Straps, Neck::Shirt],
            Kind::Shirt => &[Neck::Shirt, Neck::Stand],
            Kind::BaBa => &[Neck::Round, Neck::V, Neck::Square],
            Kind::Hoodie => &[Neck::Hood],
            Kind::Jacket => &[Neck::Stand, Neck::Shirt, Neck::Hood],
            Kind::Vest => &[Neck::V, Neck::Round],
            Kind::AoDai => &[Neck::Stand, Neck::Round, Neck::Boat, Neck::V, Neck::Square],
            Kind::Jumpsuit => &[Neck::Round, Neck::V, Neck::Boat, Neck::Square, Neck::Straps],
            _ => &[],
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
    Shirt,
    Hood,
    Straps,
}

impl Neck {
    pub const ALL: [Neck; 8] = [Neck::Round, Neck::V, Neck::Boat, Neck::Square, Neck::Stand, Neck::Shirt, Neck::Hood, Neck::Straps];

    pub fn id(self) -> &'static str {
        match self {
            Neck::Round => "round",
            Neck::V => "v",
            Neck::Boat => "boat",
            Neck::Square => "square",
            Neck::Stand => "stand",
            Neck::Shirt => "shirt",
            Neck::Hood => "hood",
            Neck::Straps => "straps",
        }
    }

    pub fn parse(id: &str) -> Option<Neck> {
        Neck::ALL.into_iter().find(|k| k.id() == id)
    }

    /// Whether a piece of cloth is sewn to the neck edge.
    pub fn is_collar(self) -> bool {
        matches!(self, Neck::Stand | Neck::Shirt | Neck::Hood)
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

/// How the front of a garment is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Front {
    /// One piece across the middle.
    Whole,
    /// Two pieces that meet at the middle with buttons.
    Buttons,
    /// Two pieces that meet at the middle with a zip.
    Zip,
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
        use Knob::*;
        let mut d = Design { kind, neck: kind.necks().first().copied().unwrap_or(Neck::Round), opening: false, stretch: 0.0, values: [0.0; 8] };
        let set: &[(Knob, f64)] = match kind {
            Kind::Top => &[(Length, 45.0), (Fit, 50.0), (Sleeve, 30.0), (SleeveFlare, 20.0), (NeckDepth, 25.0), (Waist, 15.0), (Flare, 10.0)],
            Kind::Shirt => &[(Length, 60.0), (Fit, 55.0), (Sleeve, 100.0), (Waist, 10.0), (NeckDepth, 20.0)],
            Kind::BaBa => &[(Length, 62.0), (Fit, 45.0), (Sleeve, 96.0), (SleeveFlare, 22.0), (NeckDepth, 15.0), (Waist, 40.0), (Flare, 8.0), (Slit, 60.0)],
            Kind::Hoodie => &[(Length, 60.0), (Fit, 72.0), (Sleeve, 100.0), (NeckDepth, 45.0)],
            Kind::Jacket => &[(Length, 42.0), (Fit, 70.0), (Sleeve, 100.0), (NeckDepth, 35.0)],
            Kind::Vest => &[(Length, 40.0), (Fit, 40.0), (NeckDepth, 80.0), (Waist, 50.0)],
            Kind::Dress => &[(Length, 45.0), (Fit, 40.0), (Sleeve, 0.0), (SleeveFlare, 20.0), (NeckDepth, 35.0), (Waist, 55.0), (Flare, 40.0)],
            Kind::AoDai => &[(Length, 80.0), (Fit, 20.0), (Sleeve, 100.0), (SleeveFlare, 15.0), (NeckDepth, 0.0), (Waist, 75.0), (Flare, 25.0), (Slit, 100.0)],
            Kind::Jumpsuit => &[(Length, 88.0), (Fit, 45.0), (Sleeve, 0.0), (SleeveFlare, 20.0), (NeckDepth, 40.0), (Waist, 70.0), (Flare, 55.0)],
            Kind::Skirt => &[(Length, 40.0), (Fit, 40.0), (Flare, 40.0)],
            Kind::Pleated => &[(Length, 30.0), (Fit, 30.0), (Flare, 60.0)],
            Kind::Tiered => &[(Length, 70.0), (Fit, 40.0), (Flare, 50.0)],
            Kind::Trousers => &[(Length, 95.0), (Fit, 40.0), (Flare, 30.0)],
            Kind::Joggers => &[(Length, 92.0), (Fit, 55.0), (Flare, 20.0)],
        };
        for (k, v) in set {
            d.set(*k, *v);
        }
        d.opening = !matches!(kind, Kind::Top | Kind::Hoodie | Kind::Joggers);
        d.stretch = match kind {
            Kind::Top => 0.25,
            Kind::Hoodie | Kind::Joggers => 0.15,
            _ => 0.0,
        };
        d
    }

    /// How the front is cut: garments that are buttoned or zipped up in front come in two halves.
    pub fn front(&self) -> Front {
        match self.kind {
            Kind::Shirt | Kind::BaBa | Kind::Vest => Front::Buttons,
            Kind::Dress if self.neck == Neck::Shirt => Front::Buttons,
            Kind::Jacket => Front::Zip,
            _ => Front::Whole,
        }
    }

    /// Whether an elastic holds the waist and the hips go through it: always in joggers, and in trousers with no zip.
    pub fn elastic(&self) -> bool {
        self.kind == Kind::Joggers || self.kind == Kind::Trousers && !self.opening
    }

    /// Whether a zip in the back is a choice: not where the front opens, nor where a knit is pulled on.
    pub fn may_zip(&self) -> bool {
        self.front() == Front::Whole && !matches!(self.kind, Kind::Hoodie | Kind::Joggers)
    }

    /// Whether it opens to get in: by a zip, or because its front is in two halves.
    pub fn opens(&self) -> bool {
        self.opening && self.may_zip() || self.front() != Front::Whole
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
        let own = |k: Kind| k == Kind::AoDai || k.is_outer() || k == Kind::Vest;
        for k in [Knob::Fit, Knob::Sleeve, Knob::SleeveFlare, Knob::Waist] {
            if self.kind.knobs().contains(&k) && kind.knobs().contains(&k) && !own(kind) && !own(self.kind) {
                next.set(k, self.get(k));
            }
        }
        if kind.necks().contains(&self.neck) && self.kind.has_bodice() && !own(kind) {
            next.neck = self.neck;
        }
        next.stretch = self.stretch;
        next
    }
}
