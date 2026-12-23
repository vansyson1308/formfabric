//! The flat pattern of a design: the pieces to cut and the edges to sew, drawn to the finished sizes in [`Cut`].

mod bodice;
mod form;
mod lower;
mod outline;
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
    SkirtFront,
    SkirtBack,
    Waistband,
    LegFront,
    LegBack,
}

impl Part {
    pub fn id(self) -> &'static str {
        match self {
            Part::Front => "front",
            Part::Back => "back",
            Part::Sleeve => "sleeve",
            Part::Collar => "collar",
            Part::SkirtFront => "skirt_front",
            Part::SkirtBack => "skirt_back",
            Part::Waistband => "waistband",
            Part::LegFront => "leg_front",
            Part::LegBack => "leg_back",
        }
    }

    pub fn is_back(self) -> bool {
        matches!(self, Part::Back | Part::SkirtBack | Part::LegBack)
    }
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
    /// middle is the origin.
    pub fan: Option<f64>,
    /// Marks to match when sewing: an edge and how far along it, 0 to 1.
    pub notches: Vec<(&'static str, f64)>,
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
        let reach = q[0].hypot(r - q[1]);
        [q[0].atan2(r - q[1]) * reach, r - reach]
    }
}

/// One edge of one piece.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub piece: usize,
    pub edge: &'static str,
}

/// Two sides sewn together; the second runs against the first.
#[derive(Debug, Clone, PartialEq)]
pub struct Seam {
    pub name: &'static str,
    pub a: Vec<Span>,
    pub b: Vec<Span>,
    /// Whether the two sides lie on each other on the body before sewing, as at a side or a shoulder.
    pub meets: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub cut: Cut,
    pub pieces: Vec<Piece>,
    pub seams: Vec<Seam>,
}

impl Pattern {
    /// The length of one side of a seam.
    pub fn side(&self, spans: &[Span]) -> f64 {
        spans.iter().map(|s| self.pieces[s.piece].outline.length(s.edge)).sum()
    }
}

pub(crate) fn whole(piece: usize, edge: &'static str) -> Span {
    Span { piece, edge }
}

pub(crate) fn seam(name: &'static str, a: Vec<Span>, b: Vec<Span>, meets: bool) -> Seam {
    Seam { name, a, b, meets }
}

/// How much more of the girth the front takes than the back, per half piece.
pub(crate) const FRONT_SHARE: f64 = 5.0;

/// Draws the pattern of a design on a figure.
pub fn pattern(d: &Design, form: &dyn Form) -> Pattern {
    let mut c = cut(d, form.body());
    let (pieces, seams) = match d.kind {
        Kind::Trousers => lower::trousers(&mut c, form),
        Kind::Skirt => lower::skirt(&mut c, form),
        _ => bodice::draw(&mut c, form, d.get(Knob::Fit)),
    };
    Pattern { cut: c, pieces, seams }
}
