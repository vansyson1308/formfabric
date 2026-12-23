use ffb_design::{piece_name, Lang, Part, Pattern, Piece};
use serde_json::Value;

use crate::sample_cmds::draft::{DPt, Draft, Kind, PanelDraft, SeamDraft, Sleeve, SpanRef, P2};
use crate::sample_cmds::legs::Leg;
use crate::sample_cmds::Info;

const GAP: f64 = 60.0;

fn down(mut line: Vec<P2>) -> Vec<P2> {
    line.sort_by(|a, b| b[1].total_cmp(&a[1]));
    line
}

/// How a leg piece lies on its leg, read off its drawn edges.
fn leg(p: &Piece, y0: f64) -> Leg {
    let turned = (p.side < 0) != p.part.is_back();
    let out = |q: P2| if turned { [-q[0], q[1]] } else { q };
    let trace = |edge: &str| down(p.outline.trace(edge).into_iter().map(out).collect());
    let side = trace("side");
    let hem = p.widths[0].0;
    let mut inner: Vec<P2> = trace("rise").into_iter().filter(|q| q[0] < -0.01).collect();
    let fork = inner.last().copied().unwrap_or([0.0, p.widths[1].0]);
    inner.insert(0, [0.0, inner.first().map_or(0.0, |q| q[1])]);
    inner.extend(trace("inseam").last());
    let crotch = p.widths[1].0.max(fork[1]);
    Leg { sign: f64::from(p.side), inner, outer: side, girth: p.widths.iter().rev().map(|w| [w.1, w.0]).collect(), crotch: y0 + crotch.max(hem + 1.0) }
}

fn sleeve(p: &Piece) -> Sleeve {
    let half = p.widths[p.widths.len() - 1].1;
    let mut cap: Vec<P2> = ["cap_b", "cap_f"].iter().flat_map(|e| p.outline.trace(e)).map(|q| [q[0] + half, q[1]]).collect();
    cap.sort_by(|a, b| a[0].total_cmp(&b[0]));
    cap.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6);
    let (front, back) = if p.side > 0 { ("armhole_r", "armhole_l") } else { ("armhole_l", "armhole_r") };
    let (low, hem) = p.widths[0];
    Sleeve { sign: f64::from(p.side), bw: 2.0 * half, hw: 2.0 * hem, ls: -low, cap, front: (0, front.into()), back: (1, back.into()), widths: p.widths.iter().map(|w| (w.0, 2.0 * w.1)).collect() }
}

/// A drawn pattern as panels that can be sewn and placed on the body it was drawn for.
pub(crate) fn draft(pattern: &Pattern, info: &Info, title: String, lang: Lang) -> Draft {
    let panels = pattern
        .pieces
        .iter()
        .map(|p| {
            let kind = match p.part {
                Part::Front | Part::Back => Kind::Bodice,
                Part::Sleeve => Kind::Sleeve,
                Part::Collar => Kind::Collar,
                Part::SkirtFront | Part::SkirtBack => Kind::Skirt,
                Part::Waistband => Kind::Band,
                Part::LegFront | Part::LegBack => Kind::Leg,
            };
            let y0 = p.level + info.y_floor;
            let shift = if kind == Kind::Sleeve { p.widths[p.widths.len() - 1].1 } else { 0.0 };
            let both = if matches!(kind, Kind::Bodice | Kind::Skirt) { 2.0 } else { 1.0 };
            PanelDraft {
                name: piece_name(p, lang),
                kind,
                back: p.part.is_back(),
                pts: p.outline.nodes.iter().map(|n| DPt { p: [n.p[0] + shift, n.p[1]], h_in: n.h_in, h_out: n.h_out, smooth: n.smooth }).collect(),
                runs: p.outline.edges.iter().map(|e| (e.name.to_string(), e.first, e.count)).collect(),
                y0,
                side_sum: p.widths.iter().map(|w| (w.0, both * w.1)).collect(),
                hip_clamp: matches!(kind, Kind::Bodice | Kind::Skirt).then_some(info.y_hip),
                ad: p.outline.trace("armhole_r").iter().map(|q| q[1]).fold(1.0, f64::max),
                d_top: if kind == Kind::Bodice { 10.0 } else { 8.0 },
                sleeve: (kind == Kind::Sleeve).then(|| sleeve(p)),
                leg: (kind == Kind::Leg).then(|| leg(p, y0)),
                pd: 22.0,
                notches: p.notches.iter().map(|(e, t)| ((*e).to_string(), *t)).collect(),
                march: kind == Kind::Bodice,
                fan: p.fan,
            }
        })
        .collect();
    let spans = |list: &[ffb_design::Span]| list.iter().map(|s| SpanRef { panel: s.piece, run: s.edge.to_string(), t: None }).collect();
    let seams = pattern.seams.iter().map(|s| SeamDraft { name: s.name.to_string(), a: spans(&s.a), b: spans(&s.b), fix: s.meets }).collect();
    Draft { title, panels, seams, report: Value::Null, circles: false, weld: std::env::var("FFB_WELD").map_or(3, |x| x.parse().unwrap_or(0)) }
}

/// Where each panel goes on the pattern table: side by side with their tops level, so that none covers another.
pub(crate) fn table(draft: &Draft) -> Vec<P2> {
    let mut x = 0.0;
    draft
        .panels
        .iter()
        .map(|p| {
            let line: Vec<P2> = p.runs.iter().flat_map(|r| p.run_poly(&r.0, None)).collect();
            let edge = |i: usize, low: bool| line.iter().map(|q| q[i]).fold(if low { f64::MAX } else { f64::MIN }, if low { f64::min } else { f64::max });
            let at = [x - edge(0, true), -edge(1, false)];
            x += edge(0, false) - edge(0, true) + GAP;
            at
        })
        .collect()
}
