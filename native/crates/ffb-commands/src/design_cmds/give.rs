use ffb_design::{check, describe, explain_change, explain_finding, pattern, repair, sketch, Body, Change, Cut, Design, Knob, Lang, Level, Role, KNOBS};
use serde_json::{json, Value};

fn tenth(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub(super) fn hex(colour: [f32; 4]) -> String {
    let [r, g, b] = [0, 1, 2].map(|k| (colour[k].clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub(super) fn design(d: &Design) -> Value {
    let mut out = json!({"kind": d.kind.id(), "opening": d.opening, "stretch": d.stretch});
    if d.kind.has_bodice() {
        out["neck"] = json!(d.neck.id());
    }
    for k in KNOBS.into_iter().filter(|k| d.kind.knobs().contains(k)) {
        out[k.id()] = json!(tenth(d.get(k)));
    }
    out
}

pub(super) fn sizes(c: &Cut, b: &Body) -> Value {
    let top = if c.kind.has_bodice() { b.y_shoulder } else { b.y_waist };
    let mut out = json!({"length": tenth(top - c.y_hem), "waist": tenth(c.waist), "hip": tenth(c.hip)});
    if c.kind.has_bodice() {
        out["bust"] = json!(tenth(c.bust));
        out["sleeve"] = json!(tenth(c.sleeve));
    }
    if c.leg_hem > 0.0 {
        out["thigh"] = json!(tenth(c.thigh));
        out["leg_hem"] = json!(tenth(c.leg_end()));
    } else {
        out["hem"] = json!(tenth(c.hem));
    }
    if c.y_slit > c.y_hem {
        out["slit"] = json!(tenth(c.y_slit - c.y_hem));
    }
    out
}

/// A design made wearable, with everything a screen needs to show it.
pub(super) fn preview(wanted: &Design, b: &Body, hold: Option<Knob>, l: Lang) -> Value {
    let (d, changes) = repair(wanted, b, hold);
    let changed: Vec<Value> = changes
        .iter()
        .map(|c| {
            let mut v = json!({"because": c.because().id(), "text": explain_change(c, l)});
            if let Change::Knob { knob, from, to, .. } = c {
                v["knob"] = json!(knob.id());
                v["from"] = json!(tenth(*from));
                v["to"] = json!(tenth(*to));
            }
            v
        })
        .collect();
    let found: Vec<Value> = check(&d, b).iter().map(|f| json!({"code": f.code.id(), "stop": f.level == Level::Stop, "text": explain_finding(f, l)})).collect();
    let strokes: Vec<Value> = sketch(&d, b)
        .iter()
        .map(|s| {
            let role = match s.role {
                Role::Person => "person",
                Role::Under => "under",
                Role::Cloth => "cloth",
                Role::Line => "line",
            };
            json!({"role": role, "closed": s.closed, "points": s.points.iter().map(|p| [tenth(p[0]), tenth(p[1])]).collect::<Vec<_>>()})
        })
        .collect();
    json!({"design": design(&d), "wearable": !found.iter().any(|f| f["stop"] == true), "summary": describe(&d, b, l), "may_zip": d.may_zip(), "changes": changed, "findings": found, "sizes": sizes(&pattern(&d, b).cut, b), "height": tenth(b.height), "sketch": strokes})
}
