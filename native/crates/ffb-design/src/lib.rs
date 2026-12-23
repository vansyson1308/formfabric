//! Designing by choosing: a garment described by a handful of plain knobs, the finished sizes they give on a body,
//! the rules that say whether a person can wear the result, and the smallest change that makes it wearable.
//! No dependencies and no input or output, so the desktop engine, the browser engine and tests share it unchanged.

mod body;
mod brief;
mod cut;
mod design;
mod ideas;
mod pattern;
mod print;
mod rules;
mod say;
mod sketch;
mod spell;

pub use body::Body;
pub use brief::{read, Mark, Reading, Wish, COLOURS};
pub use cut::{cut, length_for, Band, Cut, NeckLine};
pub use design::{Design, Front, Kind, Knob, Neck, KNOBS};
pub use ideas::ideas;
pub use pattern::{pattern, Crease, Edge, Form, Node, Outline, Part, Patch, Pattern, Piece, Seam, Span};
pub use print::{kit, Kit};
pub use rules::{check, repair, Change, Code, Finding, Level};
pub use say::{describe, explain_change, explain_finding, kind_name, knob_name, neck_name, piece_name, Lang};
pub use sketch::{sketch, Role, Stroke};
pub use spell::fold;
