use ffb_design::{Body, Design, Kind, Knob, Lang, Neck, KNOBS};
use serde_json::{json, Value};

use super::{bad, figure};
use crate::sample_cmds::Info;
use crate::{CommandError, Session};

pub(super) fn lang_schema() -> Value {
    json!({"type": "string", "enum": ["en", "vi"], "default": "en", "description": "Language of the labels, reasons and names in the result."})
}

pub(super) fn body_schema() -> Value {
    json!({"type": "integer", "minimum": 1, "description": "Body id in the project to design for. Defaults to the first body with a skeleton, or when there is none to common proportions."})
}

pub(super) fn design_schema(description: &str) -> Value {
    let mut props = json!({
        "kind": {"type": "string", "enum": Kind::ALL.map(Kind::id), "description": "Garment."},
        "neck": {"type": "string", "enum": Neck::ALL.map(Neck::id), "description": "Neckline."},
        "opening": {"type": "boolean", "description": "A zip in the back to get in. Garments that open in front, hoodies and joggers do without."},
        "stretch": {"type": "number", "minimum": 0, "maximum": 0.6, "description": "How far the cloth stretches in comfort: 0 woven, about 0.25 T-shirt knit, 0.5 sportswear."}
    });
    for k in KNOBS {
        props[k.id()] = json!({"type": "number", "minimum": 0, "maximum": 100, "description": "Knob from 0 to 100; design.options says what the ends give."});
    }
    json!({"type": "object", "properties": props, "additionalProperties": false, "description": format!("{description} Knobs left out take the garment's defaults.")})
}

pub(super) fn lang(a: &Value) -> Lang {
    Lang::parse(a.get("lang").and_then(Value::as_str).unwrap_or("en"))
}

fn parse(v: &Value) -> Result<Design, CommandError> {
    let map = v.as_object().ok_or_else(|| bad("design must be an object"))?;
    let word = |key: &str| match map.get(key).filter(|x| !x.is_null()) {
        None => Ok(None),
        Some(x) => x.as_str().map(Some).ok_or_else(|| bad(format!("{key} must be a string"))),
    };
    let kind = match word("kind")? {
        None => Kind::Dress,
        Some(k) => Kind::parse(k).ok_or_else(|| bad(format!("no garment named {k}; design.options lists them")))?,
    };
    let mut d = Design::new(kind);
    if let Some(n) = word("neck")? {
        let neck = Neck::parse(n).ok_or_else(|| bad(format!("no neck named {n}; design.options lists them")))?;
        if kind.necks().contains(&neck) {
            d.neck = neck;
        }
    }
    for (key, value) in map.iter().filter(|(_, v)| !v.is_null()) {
        let number = |low: f64, high: f64| value.as_f64().filter(|x| (low..=high).contains(x)).ok_or_else(|| bad(format!("{key} must be a number from {low} to {high}")));
        match key.as_str() {
            "kind" | "neck" => {}
            "opening" => d.opening = value.as_bool().ok_or_else(|| bad("opening must be true or false"))?,
            "stretch" => d.stretch = number(0.0, 0.6)?,
            k => {
                let knob = Knob::parse(k).ok_or_else(|| bad(format!("a design has no {k}; design.options lists what it has")))?;
                d.set(knob, number(0.0, 100.0)?);
            }
        }
    }
    Ok(d)
}

/// The design given, or the one the project was made from, or a plain one.
pub(super) fn design(s: &Session, a: &Value) -> Result<Design, CommandError> {
    match a.get("design").filter(|v| !v.is_null()) {
        Some(v) => parse(v),
        None => Ok(s.garment.design.as_ref().and_then(|v| parse(v).ok()).unwrap_or_else(|| Design::new(Kind::Dress))),
    }
}

/// The body to design for: the one asked for, or the first that a garment can be drafted on.
pub(super) fn body(s: &Session, a: &Value) -> Result<Option<usize>, CommandError> {
    match a.get("body").filter(|v| !v.is_null()).and_then(Value::as_u64) {
        Some(id) => s.bodies.iter().position(|b| u64::from(b.id) == id).map(Some).ok_or_else(|| CommandError::new("not_found", format!("no body with id {id}"))),
        None => Ok(s.bodies.iter().position(|b| Info::new(b).is_some())),
    }
}

pub(super) fn sizes(s: &mut Session, a: &Value) -> Result<Body, CommandError> {
    let asked = a.get("body").and_then(Value::as_u64);
    if let Some((_, _, body)) = s.design.sizes.as_ref().filter(|(epoch, which, _)| *epoch == s.epoch && *which == asked) {
        return Ok(body.clone());
    }
    let Some(i) = body(s, a)? else { return Ok(Body::default()) };
    let info = Info::new(&s.bodies[i]).ok_or_else(crate::sample_cmds::no_skeleton)?;
    let found = sound(figure::sizes(&info))?;
    s.design.sizes = Some((s.epoch, asked, found.clone()));
    Ok(found)
}

/// A body from the sizes a person took with a tape, or none when no size is given. What is left out follows a known
/// body: its height as it is, its girths by as much as the given ones differ from it.
pub(super) fn measures(a: &Value, known: &Body) -> Result<Option<Body>, CommandError> {
    let Some(map) = a.get("measures").and_then(Value::as_object).filter(|m| !m.is_empty()) else { return Ok(None) };
    let size = |key: &str| map.get(key).and_then(Value::as_f64).map(|cm| 10.0 * cm);
    let round = [("bust", known.bust), ("waist", known.waist), ("hip", known.hip)];
    let shares: Vec<f64> = round.iter().filter_map(|(key, mm)| size(key).map(|x| x / mm)).collect();
    let share = if shares.is_empty() { 1.0 } else { shares.iter().sum::<f64>() / shares.len() as f64 };
    let [bust, waist, hip] = round.map(|(key, mm)| size(key).unwrap_or(share * mm));
    let neck = size("neck").unwrap_or(known.neck * (0.6 + 0.4 * bust / known.bust));
    let body = Body::from_tape(size("height").unwrap_or(known.height), bust, waist, hip, neck);
    if body.sound() { Ok(Some(body)) } else { Err(bad("no garment can be drafted for these measures; check that they are in centimetres")) }
}

pub(super) fn sound(b: Body) -> Result<Body, CommandError> {
    if b.sound() { Ok(b) } else { Err(CommandError::new("invalid_geometry", "this body has measurements no garment can be drafted for")) }
}

pub(super) fn colour(text: &str) -> Result<[f32; 3], CommandError> {
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit())).ok_or_else(|| bad("colour must be written as #rrggbb"))?;
    let n = u32::from_str_radix(hex, 16).map_err(|_| bad("colour must be written as #rrggbb"))?;
    Ok([16, 8, 0].map(|k| ((n >> k) & 255) as f32 / 255.0))
}
