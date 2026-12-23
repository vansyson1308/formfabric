//! The flat pattern of a design: the pieces to cut and the edges to sew, drawn to the finished sizes in [`Cut`].

mod bodice;
mod collar;
mod form;
mod lower;
mod outline;
mod pleats;
mod pockets;
mod sleeve;
#[cfg(test)]
mod tests;

use crate::{cut, Cut, Design, Kind, Knob};

pub use form::Form;
pub use outline::{Edge, Node, Outline, P};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Front,
    Back,
    Sleeve,
    Collar,
    ShirtCollar,
    Hood,
    Cuff,
    BandFront,
    BandBack,
    Pocket,
    SkirtFront,
    SkirtBack,
    TierFront,
    TierBack,
    Waistband,
    LegFront,
    LegBack,
    LegCuff,
}

impl Part {
    pub fn id(self) -> &'static str {
        match self {
            Part::Front => "front",
            Part::Back => "back",
            Part::Sleeve => "sleeve",
            Part::Collar => "collar",
            Part::ShirtCollar => "shirt_collar",
            Part::Hood => "hood",
            Part::Cuff => "cuff",
            Part::BandFront => "band_front",
            Part::BandBack => "band_back",
            Part::Pocket => "pocket",
            Part::SkirtFront => "skirt_front",
            Part::SkirtBack => "skirt_back",
            Part::TierFront => "tier_front",
            Part::TierBack => "tier_back",
            Part::Waistband => "waistband",
            Part::LegFront => "leg_front",
            Part::LegBack => "leg_back",
            Part::LegCuff => "leg_cuff",
        }
    }

    pub fn is_back(self) -> bool {
        matches!(self, Part::Back | Part::SkirtBack | Part::TierBack | Part::LegBack | Part::BandBack)
    }
}

/// A line a piece is folded and ironed along.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crease {
    pub from: P,
    pub to: P,
    /// Folded with the good side inside, so that the fold points to the body.
    pub inward: bool,
}

/// One piece of cloth in millimetres, seen from outside the garment, without seam allowance.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub part: Part,
    /// The wearer's side: 1 left, -1 right, 0 for a piece across the middle.
    pub side: i8,
    pub outline: Outline,
    /// Height above the floor of the line y = 0.
    pub level: f64,
    /// Half the width at heights above or below that line, from low to high, before any fanning.
    pub widths: Vec<(f64, f64)>,
    /// Set on a piece drawn as part of a ring so that it flares from the waist: the radius of its top edge, whose
    /// middle is the origin. Below zero on a piece that opens upwards from its bottom edge.
    pub fan: Option<f64>,
    /// Marks to match when sewing: an edge and how far along it, 0 to 1.
    pub notches: Vec<(&'static str, f64)>,
    pub creases: Vec<Crease>,
    /// How wide a pleat shows, on a piece laid in knife pleats that hide twice that.
    pub pleat: Option<f64>,
}

impl Piece {
    /// Half the width of a piece across the middle at a height above the floor, as drawn.
    pub fn half_at(&self, y: f64) -> Option<f64> {
        let side: Vec<P> = ["slit_r", "side_r"].iter().flat_map(|e| self.outline.trace(e)).map(|q| self.unfanned(q)).collect();
        side.windows(2).find(|w| (w[0][1] - (y - self.level)) * (w[1][1] - (y - self.level)) <= 0.0).map(|w| w[0][0])
    }

    /// A point of a fanned piece as if it were drawn straight: across, and height from the line y = 0.
    pub fn unfanned(&self, q: P) -> P {
        let Some(r) = self.fan else { return q };
        let way = r.signum();
        let reach = q[0].hypot(r - q[1]);
        [q[0].atan2(way * (r - q[1])) * reach, r - way * reach]
    }
}

/// One edge of one piece, or one segment of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub piece: usize,
    pub edge: &'static str,
    pub segment: Option<usize>,
}

/// Two sides sewn together; the second runs against the first.
#[derive(Debug, Clone, PartialEq)]
pub struct Seam {
    pub name: &'static str,
    pub a: Vec<Span>,
    pub b: Vec<Span>,
    /// Whether the two sides lie on each other on the body before sewing, as at a side or a shoulder.
    pub meets: bool,
    /// The first side is longer and is gathered into the second.
    pub gathered: bool,
    /// The two pieces are folded onto each other at the seam, with the seam as the ridge.
    pub turned: bool,
}

/// A piece sewn flat on top of another: where its origin lies, and along which of its edges it is sewn down.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    pub piece: usize,
    pub on: usize,
    pub at: P,
    pub sewn: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub cut: Cut,
    pub pieces: Vec<Piece>,
    pub seams: Vec<Seam>,
    pub patches: Vec<Patch>,
    /// The neck edge in the order a collar lies on it, from where the collar opens round to there again.
    pub rim: Vec<Span>,
}

impl Pattern {
    /// The length of one side of a seam.
    pub fn side(&self, spans: &[Span]) -> f64 {
        spans.iter().map(|s| self.pieces[s.piece].outline.length_of(s.edge, s.segment)).sum()
    }
}

pub(crate) fn whole(piece: usize, edge: &'static str) -> Span {
    Span { piece, edge, segment: None }
}

pub(crate) fn part_of(piece: usize, edge: &'static str, segment: usize) -> Span {
    Span { piece, edge, segment: Some(segment) }
}

pub(crate) fn seam(name: &'static str, a: Vec<Span>, b: Vec<Span>, meets: bool) -> Seam {
    Seam { name, a, b, meets, gathered: false, turned: false }
}

pub(crate) fn gathered(name: &'static str, a: Vec<Span>, b: Vec<Span>, meets: bool) -> Seam {
    Seam { gathered: true, ..seam(name, a, b, meets) }
}

/// How much more of the girth the front takes than the back, per half piece.
pub(crate) const FRONT_SHARE: f64 = 5.0;

/// Draws the pattern of a design on a figure.
pub fn pattern(d: &Design, form: &dyn Form) -> Pattern {
    let mut c = cut(d, form.body());
    let (mut pieces, seams, rim) = match d.kind {
        Kind::Trousers | Kind::Joggers => with_no_rim(lower::trousers(&mut c, form)),
        Kind::Skirt => with_no_rim(lower::skirt(&mut c, form)),
        Kind::Tiered => with_no_rim(lower::tiers(&mut c, form, d.get(Knob::Flare) / 100.0)),
        Kind::Pleated => with_no_rim(pleats::skirt(&mut c, form, d.get(Knob::Flare) / 100.0)),
        _ => bodice::draw(&mut c, form, d.front()),
    };
    let patches = pockets::put_on(d.kind, &mut pieces);
    Pattern { cut: c, pieces, seams, patches, rim }
}

fn with_no_rim((pieces, seams): (Vec<Piece>, Vec<Seam>)) -> (Vec<Piece>, Vec<Seam>, Vec<Span>) {
    (pieces, seams, Vec::new())
}
