use std::collections::BTreeMap;

use crate::math::*;
use crate::measure;
use crate::skin;
use crate::Body;

pub const NAMES: [&str; 4] = ["rest", "A", "T", "fitting"];
const A_ANGLE_DEGREES: f32 = 30.0;
/// How far the elbows stay bent in the fitting pose: straight enough for a sleeve to hang without folds.
const EASY_ELBOW_DEGREES: f32 = 8.0;

pub fn named(body: &Body, name: &str) -> Result<BTreeMap<String, Q>, String> {
    let key = name.trim().to_lowercase();
    if key == "rest" || key == "bind" {
        return Ok(BTreeMap::new());
    }
    if key == "fitting" {
        return fitting(body);
    }
    let tee = match key.as_str() {
        "t" => true,
        "a" => false,
        _ => return Err(format!("no pose named {name}; the poses are rest, A, T and fitting")),
    };
    let bind = skin::bind_frames(body);
    let chains = measure::arm_chains(&body.joints, &bind.pos);
    if chains.is_empty() {
        return Err("this body has no arm joints to pose".into());
    }
    let angle = A_ANGLE_DEGREES.to_radians();
    let mut out = BTreeMap::new();
    for c in chains {
        let dir = sub(bind.pos[c.elbow], bind.pos[c.shoulder]);
        let sx = if bind.pos[c.shoulder][0] >= 0.0 { 1.0 } else { -1.0 };
        let target = if tee { [sx, 0.0, 0.0] } else { [sx * angle.sin(), -angle.cos(), 0.0] };
        let world = qarc(dir, target);
        let rb = bind.rot[c.shoulder];
        let local = qnorm(qmul(qconj(rb), qmul(world, rb)));
        if (local[3].abs() - 1.0).abs() > 1e-6 {
            out.insert(body.joints[c.shoulder].name.clone(), local);
        }
    }
    Ok(out)
}

/// The rest pose with elbows that bend more than a little nearly straight, as one stands to have clothes fitted.
fn fitting(body: &Body) -> Result<BTreeMap<String, Q>, String> {
    let bind = skin::bind_frames(body);
    let chains = measure::arm_chains(&body.joints, &bind.pos);
    if chains.is_empty() {
        return Err("this body has no arm joints to pose".into());
    }
    let mut out = BTreeMap::new();
    for c in chains {
        let upper = normalize(sub(bind.pos[c.elbow], bind.pos[c.shoulder]));
        let fore = normalize(sub(bind.pos[c.wrist], bind.pos[c.elbow]));
        let bend = dot(upper, fore).clamp(-1.0, 1.0).acos();
        let left = EASY_ELBOW_DEGREES.to_radians();
        if bend <= left {
            continue;
        }
        let share = left / bend;
        let target = add(scale(upper, ((1.0 - share) * bend).sin()), scale(fore, (share * bend).sin()));
        let rb = bind.rot[c.elbow];
        let world = qarc(fore, target);
        out.insert(body.joints[c.elbow].name.clone(), qnorm(qmul(qconj(rb), qmul(world, rb))));
    }
    Ok(out)
}
