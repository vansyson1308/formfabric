//! Designing by choosing: a garment is described by a few knobs, read from a sentence or picked from ideas, checked
//! so that a person can wear it, and drafted as sewn panels round the body.

mod figure;
mod give;
mod tailor;
mod take;

use ffb_design::{ideas, kind_name, kit, knob_name, neck_name, pattern, read, repair, Design, Kind, Knob};
use ffb_fabric::presets;
use serde_json::{json, Value};

use crate::sample_cmds::{assemble, no_skeleton, Info};
use crate::{args, dispatch, Command, CommandError, Edit, Group, Session, DESTROY, FILE_OUT, READ};

/// The sizes of the body last asked for, by its id or by default, kept until the project changes so that a moving slider does not measure again.
#[derive(Debug, Default)]
pub struct DesignState {
    sizes: Option<(u64, Option<u64>, ffb_design::Body)>,
    /// The garment that was made last, to tell whether anybody has worked on it since.
    made: Option<Made>,
}

#[derive(Debug)]
struct Made {
    mark: u64,
    places: Vec<Option<ffb_pattern::Place3D>>,
}

impl Made {
    fn of(g: &ffb_pattern::Garment) -> Made {
        Made { mark: mark(g), places: g.panels.iter().map(|p| p.place3d.clone()).collect() }
    }

    /// A drape moves the panels and keeps a pose; a hand that arranges them keeps none.
    fn untouched(&self, g: &ffb_pattern::Garment) -> bool {
        self.mark == mark(g) && g.panels.iter().zip(&self.places).all(|(p, was)| p.place3d == *was || p.place3d.as_ref().is_some_and(|x| x.pose.is_some()))
    }
}

/// The fabric all panels share, or the default one.
fn worn(g: &ffb_pattern::Garment) -> Option<u32> {
    let mut own = g.panels.iter().map(|p| p.fabric.or(g.default_fabric));
    let first = own.next().flatten();
    first.filter(|_| own.all(|x| x == first)).or(g.default_fabric)
}

/// A number that changes with anything a person does to a garment apart from placing, selecting and looking.
fn mark(g: &ffb_pattern::Garment) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut g = g.clone();
    g.panels.iter_mut().for_each(|p| p.place3d = None);
    g.selection = Value::Null;
    g.units = Default::default();
    g.wind = Default::default();
    g.viz = Default::default();
    let mut h = DefaultHasher::new();
    serde_json::to_string(&g).unwrap_or_default().hash(&mut h);
    h.finish()
}

fn bad(message: impl Into<String>) -> CommandError {
    CommandError::new("bad_args", message)
}

fn options_schema() -> Value {
    json!({"type": "object", "properties": {"lang": take::lang_schema()}, "required": [], "additionalProperties": false})
}

fn options(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let l = take::lang(a);
    let kinds: Vec<Value> = Kind::ALL
        .into_iter()
        .map(|k| {
            let knobs: Vec<Value> = k.knobs().iter().map(|n| { let [label, low, high] = knob_name(*n, k, l); json!({"id": n.id(), "label": label, "low": low, "high": high}) }).collect();
            let necks: Vec<Value> = k.necks().iter().map(|n| json!({"id": n.id(), "label": neck_name(*n, l)})).collect();
            json!({"id": k.id(), "label": kind_name(k, l), "knobs": knobs, "necks": necks, "design": give::design(&Design::new(k))})
        })
        .collect();
    let vi = l == ffb_design::Lang::Vi;
    let colours: Vec<Value> = ffb_design::COLOURS.iter().map(|(hex, en, own)| json!({"id": hex, "label": if vi { own } else { en }})).collect();
    let g = &s.garment;
    let fabric = g.design.as_ref().and_then(|_| g.fabrics.iter().find(|f| Some(f.id) == worn(g)));
    let way = g.active_colorway.and_then(|c| g.colorways.iter().find(|w| w.id == c));
    let project = json!({
        "design": g.design,
        "panels": g.panels.len(),
        "untouched": s.design.made.as_ref().is_some_and(|m| m.untouched(g)),
        "cloth": fabric.and_then(|f| f.preset.clone()),
        "colour": fabric.map(|f| give::hex(way.and_then(|w| w.fabric_colors.get(&f.id)).copied().unwrap_or(f.look.front.color))),
    });
    Ok(json!({"kinds": kinds, "colours": colours, "project": project}))
}

fn read_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "text": {"type": "string", "minLength": 1, "maxLength": 2000, "description": "What the person wants, in their own words, in Vietnamese (with or without marks) or English: 'áo dài đỏ cổ thuyền tay loe', 'knee length red dress', or a change such as 'dài hơn, bớt xoè'."},
            "design": take::design_schema("The design on screen, which a change starts from. Defaults to the design the project was made from, or a plain one."),
            "body": take::body_schema(),
            "lang": take::lang_schema()
        },
        "required": ["text"],
        "additionalProperties": false
    })
}

fn read_text(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let text = a.get("text").and_then(Value::as_str).ok_or_else(|| bad("text is required"))?;
    let l = take::lang(a);
    let body = take::sizes(s, a)?;
    let base = take::design(s, a)?;
    let r = read(text);
    let wanted = r.apply(&base, &body);
    let mut out = give::preview(&wanted, &body, None, l);
    out["heard"] = json!(r.heard);
    out["later"] = json!(r.missing(&wanted));
    out["unheard"] = json!(r.unheard);
    out["colour"] = json!(r.colour);
    out["cloth"] = json!(r.cloth);
    out["for"] = json!(r.who);
    out["measures"] = json!(r.tape.iter().map(|(k, v)| ((*k).to_string(), json!(v))).collect::<serde_json::Map<_, _>>());
    out["cut_short"] = json!(r.cut_short);
    Ok(out)
}

fn preview_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "design": take::design_schema("The design to look at. Defaults to the design the project was made from, or a plain one."),
            "hold": {"type": "string", "enum": ffb_design::KNOBS.map(Knob::id), "description": "The knob the person is moving: a repair changes the others first."},
            "body": take::body_schema(),
            "lang": take::lang_schema()
        },
        "required": [],
        "additionalProperties": false
    })
}

fn preview(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let body = take::sizes(s, a)?;
    let d = take::design(s, a)?;
    let hold = a.get("hold").and_then(Value::as_str).and_then(Knob::parse);
    Ok(give::preview(&d, &body, hold, take::lang(a)))
}

fn ideas_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "design": take::design_schema("Where the ideas start from. Defaults to the design the project was made from, or a plain one."),
            "count": {"type": "integer", "minimum": 1, "maximum": 24, "default": 6, "description": "How many."},
            "spread": {"type": "number", "minimum": 0, "maximum": 1, "default": 0.5, "description": "How far from the start: 0 stays close, 1 goes anywhere."},
            "seed": {"type": "integer", "minimum": 0, "maximum": 1_000_000_000, "default": 1, "description": "The same seed gives the same ideas; another seed gives others."},
            "body": take::body_schema(),
            "lang": take::lang_schema()
        },
        "required": [],
        "additionalProperties": false
    })
}

fn give_ideas(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let body = take::sizes(s, a)?;
    let from = take::design(s, a)?;
    let l = take::lang(a);
    let count = a.get("count").and_then(Value::as_u64).unwrap_or(6).clamp(1, 24) as usize;
    let seed = a.get("seed").and_then(Value::as_u64).unwrap_or(1);
    let spread = a.get("spread").and_then(Value::as_f64).unwrap_or(0.5).clamp(0.0, 1.0);
    let found: Vec<Value> = ideas(&from, &body, count, seed, spread).iter().map(|d| give::preview(d, &body, None, l)).collect();
    Ok(json!({"ideas": found}))
}

fn make_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "design": take::design_schema("The design to make. Defaults to the design the project was made from, or a plain one."),
            "body": take::body_schema(),
            "cloth": {"type": "string", "enum": presets::all().iter().map(|p| p.id).collect::<Vec<_>>(), "description": "Fabric preset, as in fabric.presets. Defaults to the fabric the design already has, or cotton, knitted for a design that stretches."},
            "colour": {"type": "string", "description": "Cloth colour as #rrggbb."},
            "particle_distance": {"type": "number", "minimum": 4, "maximum": 40, "description": "Simulation particle spacing in millimetres; default 22. Collars, hoods, pockets and pleats keep a finer one of their own when it is larger."},
            "lang": take::lang_schema()
        },
        "required": [],
        "additionalProperties": false
    })
}

fn body_for(s: &mut Session, a: &Value) -> Result<usize, CommandError> {
    if s.bodies.is_empty() && a.get("body").is_none_or(Value::is_null) {
        dispatch(s, "body.load_default", &json!({"name": crate::body_cmds::default_name()}))?;
    }
    let i = take::body(s, a)?.ok_or_else(no_skeleton)?;
    stand(s, i)?;
    Ok(i)
}

/// The bodies of the library rest with bent elbows, where a straight sleeve can only crumple. One nobody has posed yet
/// stretches its arms to be dressed; any other pose is kept.
fn stand(s: &mut Session, i: usize) -> Result<(), CommandError> {
    let b = &s.bodies[i];
    let ours = b.pose.is_empty() && (crate::body_cmds::in_library(&b.name) || ffb_shape::preset(&b.name).is_some());
    if ours && ffb_body::pose::named(b, "fitting").is_ok_and(|p| !p.is_empty()) {
        let id = b.id;
        dispatch(s, "body.pose", &json!({"id": id, "name": "fitting"}))?;
    }
    Ok(())
}

/// How far a design stretches when it is meant for a knit.
const KNIT: f64 = 0.1;

fn dye(f: &mut ffb_fabric::Fabric, colour: [f32; 4]) {
    f.look.front.color = colour;
    if let Some(back) = &mut f.look.back {
        back.color = colour;
    }
}

/// A garment with nothing cut yet, in the cloth asked for, in the cloth of the design it replaces, or else in cotton,
/// knitted when the design counts on it to stretch.
fn blank(s: &Session, a: &Value, stretch: f64) -> Result<ffb_pattern::Garment, CommandError> {
    let old = &s.garment;
    let mut g = crate::fabric_cmds::new_garment();
    g.units = old.units;
    g.viz = old.viz.clone();
    g.wind = old.wind.clone();
    if old.design.is_some() && !old.fabrics.is_empty() {
        g.fabrics = old.fabrics.clone();
        g.default_fabric = worn(old);
        g.colorways = old.colorways.clone();
        g.active_colorway = old.active_colorway;
    }
    let at = g.fabrics.iter().position(|f| Some(f.id) == g.default_fabric).unwrap_or(0);
    let knit = (old.design.is_none() && stretch >= KNIT).then_some("cotton_jersey_knit");
    if let Some(id) = a.get("cloth").and_then(Value::as_str).or(knit) {
        let all = presets::all();
        let preset = all.iter().find(|p| p.id == id).ok_or_else(|| bad(format!("no fabric preset named {id}")))?;
        let colour = g.fabrics[at].look.front.color;
        let same = g.fabrics[at].preset.as_deref() == Some(id);
        if !same {
            g.fabrics[at] = presets::instantiate(preset, g.fabrics[at].id, None);
            if old.design.is_some() {
                dye(&mut g.fabrics[at], colour);
            }
        }
    }
    if let Some(c) = a.get("colour").and_then(Value::as_str) {
        let [r, green, b] = take::colour(c)?;
        let alpha = g.fabrics[at].look.front.color[3];
        dye(&mut g.fabrics[at], [r, green, b, alpha]);
        g.active_colorway = None;
    }
    Ok(g)
}

fn make(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let l = take::lang(a);
    let wanted = take::design(s, a)?;
    let spacing = a.get("particle_distance").and_then(Value::as_f64);
    if spacing.is_some_and(|x| !(4.0..=40.0).contains(&x)) {
        return Err(bad("particle_distance must be a number from 4 to 40"));
    }
    let blank = blank(s, a, wanted.stretch)?;
    crate::anim_cmds::reserve_all(s)?;
    let own = !s.history.grouping();
    if own {
        s.history.begin_group("Design");
    }
    let made = build(s, a, &wanted, spacing, blank, l);
    if own {
        s.history.end_group();
    }
    made
}

fn build(s: &mut Session, a: &Value, wanted: &Design, spacing: Option<f64>, blank: ffb_pattern::Garment, l: ffb_design::Lang) -> Result<Value, CommandError> {
    let bi = body_for(s, a)?;
    let info = Info::new(&s.bodies[bi]).ok_or_else(no_skeleton)?;
    let form = figure::Figure::new(&info);
    let body = take::sound(ffb_design::Form::body(&form).clone())?;
    let (d, _) = repair(wanted, &body, None);
    let drawn = pattern(&d, &form);
    let title = ffb_design::describe(&d, &body, l);
    let draft = tailor::draft(&drawn, &info, title.clone(), l);
    let table = tailor::table(&draft);
    crate::sim_cmds::halt(s);
    let before = std::mem::replace(&mut s.garment, blank);
    let history = std::mem::take(&mut s.history);
    let sewn = assemble(s, &info, &draft, spacing, &table);
    s.history = history;
    let sewn = match sewn {
        Ok(x) => x,
        Err(e) => {
            s.garment = before;
            s.epoch += 1;
            return Err(e);
        }
    };
    s.garment.design = Some(give::design(&d));
    s.record(Edit::Garment { label: "Design".into(), before: Box::new(before), after: Box::new(s.garment.clone()) });
    s.design.made = Some(Made::of(&s.garment));
    let mut out = give::preview(wanted, &body, None, l);
    out["sizes"] = give::sizes(&drawn.cut, &body);
    out["title"] = json!(title);
    out["body"] = json!(s.bodies[bi].id);
    out["body_name"] = json!(s.bodies[bi].name);
    out["panels"] = json!(sewn.panels);
    out["seams"] = json!(sewn.seams);
    Ok(out)
}

fn print_schema() -> Value {
    let size = |low: u32, high: u32, what: &str| json!({"type": "number", "minimum": low, "maximum": high, "description": format!("{what} in centimetres.")});
    json!({
        "type": "object",
        "properties": {
            "path": {"type": "string", "x-ffb-path": "file", "description": "Absolute output path ending in .pdf."},
            "design": take::design_schema("The design to print. Defaults to the design the project was made from, or a plain one."),
            "body": take::body_schema(),
            "measures": {
                "type": "object",
                "properties": {"height": size(120, 210, "Height"), "bust": size(65, 160, "Around the fullest part of the bust"), "waist": size(50, 160, "Around the waist"), "hip": size(70, 170, "Around the fullest part of the hips"), "neck": size(27, 55, "Around the neck")},
                "required": [],
                "additionalProperties": false,
                "description": "A person's own sizes, taken with a tape, to draft for instead of the body in the project. Sizes left out follow the body in the project."
            },
            "lang": take::lang_schema()
        },
        "required": ["path"],
        "additionalProperties": false
    })
}

fn print(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let l = take::lang(a);
    let path = args::file_path(a, "path", Some("pdf"))?;
    let wanted = take::design(s, a)?;
    let known = take::sizes(s, a)?;
    let (made, d, body) = match take::measures(a, &known)? {
        Some(body) => {
            let (d, _) = repair(&wanted, &body, None);
            (kit(&d, &body, l), d, body)
        }
        None => match take::body(s, a)?.and_then(|i| Info::new(&s.bodies[i])).filter(|i| figure::sizes(i).sound()) {
            Some(info) => {
                let form = figure::Figure::new(&info);
                let body = ffb_design::Form::body(&form).clone();
                let (d, _) = repair(&wanted, &body, None);
                (kit(&d, &form, l), d, body)
            }
            None => {
                let (d, _) = repair(&wanted, &known, None);
                (kit(&d, &known, l), d, known)
            }
        },
    };
    args::write_atomic(&path, &made.pdf)?;
    let mut out = give::preview(&wanted, &body, None, l);
    out["path"] = json!(path);
    out["title"] = json!(ffb_design::describe(&d, &body, l));
    out["pages"] = json!(made.pages);
    out["bytes"] = json!(made.pdf.len());
    out["cloth"] = json!(made.cloth.iter().map(|[wide, long]| json!({"width_m": wide, "length_m": long})).collect::<Vec<_>>());
    Ok(out)
}

pub(crate) fn commands() -> Vec<Command> {
    vec![
        Command {
            id: "design.options",
            mcp: "design_options",
            group: Group::Pattern,
            label: "Design Choices",
            description: "The garments that can be designed by choosing (top, shirt, áo bà ba, hoodie, jacket, waistcoat, dress, áo dài, jumpsuit, plain, pleated and tiered skirt, trousers, joggers), and for each the knobs from 0 to 100 with what their two ends give, the necks, and a design to start from. Also the design the open project was made from, or null, its cloth and colour, its number of panels, and whether it is untouched since it was made.",
            keys: &[],
            hints: READ,
            schema: options_schema,
            run: options,
        },
        Command {
            id: "design.read",
            mcp: "design_read",
            group: Group::Pattern,
            label: "Read a Design",
            description: "Turn a sentence in Vietnamese or English into a design, or change the design on screen with one ('dài hơn, cổ thuyền'). Returns what design.preview returns, with the words that were understood (heard), those the app cannot make yet (later) and those it did not understand (unheard), and any colour, cloth and body measurements named. Works without a model or a network. Changes nothing in the project; design.make makes the garment.",
            keys: &[],
            hints: READ,
            schema: read_schema,
            run: read_text,
        },
        Command {
            id: "design.preview",
            mcp: "design_preview",
            group: Group::Pattern,
            label: "Preview a Design",
            description: "Check a design on the body and draw its front view, without making it: the design with the fewest and smallest changes that let a person breathe, sit, walk and get into it, the reasons for those changes, tips, finished sizes in millimetres, a one-line description, and the strokes of a flat sketch (x to the right of the centre line, y up from the floor, millimetres).",
            keys: &[],
            hints: READ,
            schema: preview_schema,
            run: preview,
        },
        Command {
            id: "design.ideas",
            mcp: "design_ideas",
            group: Group::Pattern,
            label: "Design Ideas",
            description: "Several wearable designs that differ from each other as much as they can around a starting design, each as design.preview returns it. Repeatable with seed; spread says how far they go.",
            keys: &[],
            hints: READ,
            schema: ideas_schema,
            run: give_ideas,
        },
        Command {
            id: "design.make",
            mcp: "design_make",
            group: Group::Pattern,
            label: "Make a Design",
            description: "Make the garment of a design: draft its pattern pieces from the body's own measurements, notch and sew them, and place them round the body, ready for sim.reset and sim.run. Replaces the garment in the project, as one step that undo takes back, and loads the default body when there is none. A body of the library that has not been posed takes the fitting pose, with its elbows nearly straight, so that sleeves hang without folds. The project remembers the design, so design.preview and design.read can go on from it.",
            keys: &[],
            hints: DESTROY,
            schema: make_schema,
            run: make,
        },
        Command {
            id: "design.print",
            mcp: "design_print",
            group: Group::Export,
            label: "Print a Design to Sew",
            description: "Write a PDF to sew a design at home: a cover with finished sizes, what to buy and a 5 cm square to check the scale, a map of the pages, sewing steps in order for a beginner, and the pattern at true size on A4 pages to tape together, with seam and hem allowances, notches, grain lines, pleats to fold, the places of pockets, and where a zip or a slit ends. Drafted for the body in the project, or for a person's own measures. Returns the number of pages, what was changed so that the garment can be worn with these measures, and how much cloth to buy for the usual widths. The file is replaced atomically.",
            keys: &[],
            hints: FILE_OUT,
            schema: print_schema,
            run: print,
        },
    ]
}
