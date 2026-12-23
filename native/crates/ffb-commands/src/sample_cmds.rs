pub(crate) mod draft;
mod fit;
mod info;
pub(crate) mod legs;
mod parts;

use ffb_pattern::{Inner, InnerKind, InnerRole, Place3D, Point};
use serde_json::{json, Value};

use crate::{dispatch, Command, CommandError, Edit, Group, Session, DESTROY, READ};

use draft::{Draft, SpanRef};
pub(crate) use info::Info;

const NAMES: [(&str, &str, &str); 5] = [
    ("trousers", "Straight Trousers", "A front and a back per leg to the ankle, drafted from the body waist, hip and leg girths."),
    ("shorts", "Shorts", "A front and a back per leg to mid thigh, drafted from the body waist, hip and thigh."),
    ("tshirt", "Basic T-Shirt", "Front, back and two set-in sleeves drafted from the body bust, hip, shoulder width, arm length and neck."),
    ("skirt", "A-Line Skirt", "Front and back panels with a waistband, drafted from the body waist and hip."),
    ("dress", "Sleeveless Dress", "Front and back dress panels with scooped armholes and neckline, fitted at the bust and flaring from the hip."),
];

/// The fold angle and strength of a crease ironed into cloth.
const SHARP: f64 = 30.0;
const CREASE: f64 = 0.4;
/// How large the place of a pocket is beside the pocket.
const EASE: f64 = 0.985;
/// The pressure that carries a light woven cloth, in the solver's units.
const WEIGHT: f64 = 1.2;

fn list_schema() -> Value {
    crate::no_args()
}

fn list(_: &mut Session, _: &Value) -> Result<Value, CommandError> {
    let items: Vec<Value> = NAMES.iter().map(|(n, l, d)| json!({"name": n, "label": l, "description": d})).collect();
    Ok(json!({"samples": items}))
}

fn load_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": {"type": "string", "enum": ["tshirt", "skirt", "dress", "trousers", "shorts"], "description": "Sample garment, as listed by sample.list."},
            "body": {"type": ["integer", "string"], "description": "Body id in the project, or the name of a library body to load (body.list shows them). Defaults to the first body, or when the project has none to the first library body: Blender Female with the base mesh pack installed, else MPFB2 Female."},
            "force": {"type": "boolean", "default": false, "description": "Replace a project that has unsaved edits. Without it the call fails with the code unsaved_changes so the caller can ask the user to confirm."},
            "particle_distance": {"type": "number", "minimum": 4, "maximum": 40, "description": "Simulation particle spacing of every panel in millimetres; default 22. Smaller gives finer folds and costs time (about four times the points at half the spacing)."}
        },
        "required": ["name"],
        "additionalProperties": false
    })
}

fn bad(message: impl Into<String>) -> CommandError {
    CommandError::new("bad_args", message)
}

pub(crate) fn no_skeleton() -> CommandError {
    CommandError::new("invalid_geometry", "this body has no skeleton with arms and a neck, so a sample cannot be drafted on it")
}

fn pick_body(s: &mut Session, a: &Value) -> Result<usize, CommandError> {
    let kept = |s: &mut Session, i: usize| -> Result<usize, CommandError> {
        if info::Info::new(&s.bodies[i]).is_none() {
            return Err(no_skeleton());
        }
        let bodies = std::mem::take(&mut s.bodies);
        s.reset(crate::fabric_cmds::new_garment());
        s.bodies = bodies;
        Ok(i)
    };
    let fresh = |s: &mut Session, name: &str| -> Result<usize, CommandError> {
        let had = s.bodies.len();
        dispatch(s, "body.load_default", &json!({"name": name}))?;
        if s.bodies.get(had).is_none_or(|b| info::Info::new(b).is_none()) {
            return Err(no_skeleton());
        }
        let mut body = s.bodies.split_off(had);
        dispatch(s, "file.new", &json!({}))?;
        body.iter_mut().for_each(|b| b.id = 1);
        s.bodies = body;
        Ok(0)
    };
    match a.get("body").filter(|v| !v.is_null()) {
        Some(Value::Number(n)) => {
            let id = n.as_u64().ok_or_else(|| bad("body must be a whole body id"))?;
            let i = s.bodies.iter().position(|b| u64::from(b.id) == id).ok_or_else(|| CommandError::new("not_found", format!("no body with id {id}")))?;
            kept(s, i)
        }
        Some(Value::String(name)) => match s.bodies.iter().position(|b| &b.name == name) {
            Some(i) => kept(s, i),
            None => fresh(s, name),
        },
        _ => {
            if s.bodies.is_empty() {
                fresh(s, crate::body_cmds::default_name())
            } else {
                kept(s, 0)
            }
        }
    }
}

fn span_values(ids: &[u32], d: &Draft, refs: &[SpanRef]) -> Vec<Value> {
    let mut out = Vec::new();
    for r in refs {
        let Some((first, count)) = d.panels[r.panel].run(&r.run) else { continue };
        match (r.t, r.segment) {
            (_, Some(k)) => out.push(json!({"panel": ids[r.panel], "segment": first + k, "t0": 0.0, "t1": 1.0})),
            (Some((t0, t1)), _) => out.push(json!({"panel": ids[r.panel], "segment": first, "t0": t0, "t1": t1})),
            _ => {
                for i in first..first + count {
                    out.push(json!({"panel": ids[r.panel], "segment": i, "t0": 0.0, "t1": 1.0}));
                }
            }
        }
    }
    out
}

pub(crate) struct Sewn {
    pub panels: Vec<Value>,
    pub seams: Vec<Value>,
    pub cuffs: Vec<Value>,
}

/// The particle spacing of panels with no small parts, in millimetres.
const PLAIN: f64 = 22.0;

/// Draws the panels of a draft into the garment, each moved by its place on the pattern table, notches and sews them,
/// and places them round the body.
pub(crate) fn assemble(s: &mut Session, info: &Info, draft: &Draft, spacing: Option<f64>, table: &[[f64; 2]]) -> Result<Sewn, CommandError> {
    let mut ids: Vec<u32> = Vec::new();
    let mut origins: Vec<[f64; 2]> = Vec::new();
    for (pi, p) in draft.panels.iter().enumerate() {
        let by = table.get(pi).copied().unwrap_or_default();
        let pd = match spacing {
            Some(x) if p.pleat.is_none() => if p.pd < PLAIN { x.min(p.pd) } else { x },
            _ => p.pd,
        };
        let r = dispatch(s, "pattern.draw_panel", &json!({"points": p.json_points(by), "name": p.name, "particle_distance": pd}))?;
        ids.push(r["id"].as_u64().unwrap_or(0) as u32);
        let pos = r["position"].as_array().map(|v| [v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0)]).unwrap_or([0.0; 2]);
        origins.push([pos[0] - by[0], pos[1] - by[1]]);
    }
    for (pi, p) in draft.panels.iter().enumerate() {
        for (run, t) in &p.notches {
            if let Some((first, count)) = p.run(run) {
                let at = t.clamp(0.0, 1.0) * count as f64;
                let step = (at.floor() as usize).min(count - 1);
                let (seg, tt) = (first + step, at - step as f64);
                dispatch(s, "pattern.notch_add", &json!({"panel": ids[pi], "segment": seg, "t": tt}))?;
            }
        }
    }
    let before = s.garment.clone();
    let mut nets = Vec::new();
    for (pi, p) in draft.panels.iter().enumerate() {
        let o = origins[pi];
        let creases: Vec<Inner> = p
            .creases
            .iter()
            .map(|(line, inward)| Inner {
                points: line.iter().map(|q| Point { p: [q[0] - o[0], q[1] - o[1]], ..Point::default() }).collect(),
                kind: InnerKind::Line,
                role: InnerRole::Fold,
                fold_angle: if *inward { 360.0 - SHARP } else { SHARP },
                fold_strength: CREASE,
                torsion: 0.0,
                ..Inner::default()
            })
            .collect();
        for line in creases {
            let id = s.garment.next_id();
            if let Some(i) = s.garment.index_of(ids[pi]) {
                s.garment.panels[i].inner.push(Inner { id, ..line });
            }
        }
    }
    for (pi, _) in &draft.patches {
        let Some((on, at)) = draft.panels[*pi].on else { continue };
        let o = origins[on];
        // A little smaller than the piece itself, so that the piece has the ease to lie over what is under it.
        let own = &draft.panels[*pi].pts;
        let mid = [0, 1].map(|k| own.iter().map(|n| n.p[k]).sum::<f64>() / own.len() as f64);
        let shift = |q: [f64; 2]| [0, 1].map(|k| mid[k] + (q[k] - mid[k]) * EASE + at[k] - o[k]);
        let points = own.iter().map(|n| Point { p: shift(n.p), h_in: n.h_in, h_out: n.h_out, ..Point::default() }).collect();
        let id = s.garment.next_id();
        if let Some(i) = s.garment.index_of(ids[on]) {
            s.garment.panels[i].inner.push(Inner { id, points, kind: InnerKind::Polygon, closed: true, role: InnerRole::Fold, ..Inner::default() });
        }
        nets.push((ids[on], id));
    }
    for (pi, p) in draft.panels.iter().enumerate() {
        if let Some(i) = s.garment.index_of(ids[pi]) {
            s.garment.panels[i].layer = p.layer;
            s.garment.panels[i].pressure = p.lift * WEIGHT;
            s.garment.panels[i].state.stiffen = p.stiff;
        }
    }
    if s.garment != before {
        let after = s.garment.clone();
        s.record(Edit::Garment { label: "Mark Folds".into(), before: Box::new(before), after: Box::new(after) });
    }
    let mut seams = Vec::new();
    for ((pi, sewn), (panel, inner)) in draft.patches.iter().zip(nets) {
        for run in sewn {
            let Some((first, count)) = draft.panels[*pi].run(run) else { continue };
            let side = |on: bool| -> Vec<Value> { (first..first + count).map(|k| if on { json!({"panel": panel, "inner": inner, "segment": k}) } else { json!({"panel": ids[*pi], "segment": k}) }).collect() };
            let r = dispatch(s, "sew.multi", &json!({"a": side(false), "b": side(true), "reversed": false}))?;
            seams.push(json!({"name": format!("{} {run}", draft.panels[*pi].name), "id": r["id"], "mismatch": r["mismatch"]}));
        }
    }
    for sd in &draft.seams {
        let (sa, sb) = (span_values(&ids, draft, &sd.a), span_values(&ids, draft, &sd.b));
        let mut seam = json!({"a": sa, "b": sb, "reversed": true});
        if sd.turned {
            seam["fold"] = json!("custom");
            seam["fold_angle"] = json!(360.0 - SHARP);
            seam["fold_strength"] = json!(CREASE);
        }
        let r = dispatch(s, "sew.multi", &seam)?;
        seams.push(json!({"name": sd.name, "id": r["id"], "mismatch": r["mismatch"]}));
    }
    if draft.even {
        let made: Vec<Value> = seams.iter().map(|x: &Value| x["id"].clone()).collect();
        dispatch(s, "sew.stitch_rule", &json!({"seams": made, "spacing": spacing.unwrap_or(22.0)}))?;
        // A collar turned over its stand only shakes when the two are one there.
        let flat: Vec<Value> = seams[seams.len() - draft.seams.len()..].iter().zip(&draft.seams).filter(|(_, d)| !d.turned).map(|(x, _)| x["id"].clone()).collect();
        dispatch(s, "sew.weld", &json!({"seams": flat, "weld": true}))?;
    }
    let fitter = fit::Fitter::new(info, draft);
    let before = s.garment.clone();
    let mut counts = Vec::new();
    for (pi, id) in ids.iter().enumerate() {
        let index = s.garment.index_of(*id).ok_or_else(|| CommandError::new("not_found", format!("panel {id} vanished")))?;
        let panel = s.garment.panels[index].clone();
        let built = s.mesh.ensure(&panel, false).built.map_err(|e| CommandError::new("invalid_geometry", format!("panel {id} cannot be meshed: {e}")))?;
        let o = origins[pi];
        let pose: Vec<[f32; 3]> = built
            .mesh
            .positions
            .iter()
            .map(|p| {
                let v = fitter.point(pi, [p[0] + o[0], p[1] + o[1]]);
                [v[0] as f32, v[1] as f32, v[2] as f32]
            })
            .collect();
        counts.push(json!({"id": id, "name": panel.name, "vertices": pose.len()}));
        s.garment.panels[index].place3d = Some(Place3D { origin: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], bend: 0.0, pose: Some(pose) });
    }
    let after = s.garment.clone();
    s.record(Edit::Garment { label: "Place Sample".into(), before: Box::new(before), after: Box::new(after) });
    let cuffs: Vec<Value> = (0..draft.panels.len()).filter_map(|pi| fitter.cuff_axial(pi)).map(|c| json!(c)).collect();
    Ok(Sewn { panels: counts, seams, cuffs })
}

fn load(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let name = a.get("name").and_then(Value::as_str).ok_or_else(|| bad("name is required"))?;
    if !NAMES.iter().any(|n| n.0 == name) {
        return Err(bad(format!("no sample named {name}; sample.list shows them")));
    }
    let force = a.get("force").and_then(Value::as_bool).unwrap_or(false);
    if !force && !s.garment.panels.is_empty() && s.history.can_undo() {
        return Err(CommandError::new("unsaved_changes", "the open project has edits that a sample would replace together with its undo history; save it first, or call again with force true to replace it"));
    }
    let bi = pick_body(s, a)?;
    let info = info::Info::new(&s.bodies[bi]).ok_or_else(|| CommandError::new("invalid_geometry", "this body has no skeleton with arms and a neck, so a sample cannot be drafted on it"))?;
    let draft = match name {
        "tshirt" => draft::tshirt(&info),
        "skirt" => draft::skirt(&info),
        "trousers" => legs::draft(&info, true),
        "shorts" => legs::draft(&info, false),
        _ => draft::dress(&info),
    };
    let spacing = match a.get("particle_distance") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_f64().filter(|x| (4.0..=40.0).contains(x)).ok_or_else(|| bad("particle_distance must be a number from 4 to 40"))?),
    };
    let sewn = assemble(s, &info, &draft, spacing, &[])?;
    s.history = Default::default();
    let marks = json!({"body": info.name, "floor": info.y_floor, "crotch": info.y_crotch, "chest": info.y_chest, "waist": info.y_waist, "hip": info.y_hip, "armpit": info.y_armpit, "neck": info.y_neck, "knee": info.y_knee, "shoulder_top": info.y_sp});
    Ok(json!({"history_cleared": true, "sample": name, "title": draft.title, "body": s.bodies[bi].id, "body_name": s.bodies[bi].name, "panels": sewn.panels, "seams": sewn.seams, "draft": draft.report, "landmarks": marks, "cuff_axial": sewn.cuffs}))
}

pub(crate) fn commands() -> Vec<Command> {
    vec![
        Command {
            id: "sample.list",
            mcp: "sample_list",
            group: Group::File,
            label: "Samples",
            description: "List the sample garments: a basic T-shirt, an A-line skirt with waistband and a sleeveless dress. Each is drafted from the body measurements.",
            keys: &[],
            hints: READ,
            schema: list_schema,
            run: list,
        },
        Command {
            id: "sample.load",
            mcp: "sample_load",
            group: Group::File,
            label: "Open Sample",
            description: "Replace the garment with a sample drafted on the given or current body: the pattern panels are drawn from the body measurements, sewn, and placed around the body, ready for sim.reset and sim.run. Keeps the body and discards the previous garment and the whole undo history (the result says history_cleared). Fails with the code unsaved_changes when the open project has edits, unless force is true.",
            keys: &[],
            hints: DESTROY,
            schema: load_schema,
            run: load,
        },
    ]
}
