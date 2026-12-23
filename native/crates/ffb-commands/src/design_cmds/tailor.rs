use ffb_design::{piece_name, Lang, Part, Pattern, Piece};
use serde_json::Value;

use crate::sample_cmds::draft::{d2, DPt, Draft, Kind, PanelDraft, SeamDraft, Sleeve, SpanRef, P2};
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

fn sleeve(pattern: &Pattern, index: usize) -> Sleeve {
    let p = &pattern.pieces[index];
    let half = p.widths[p.widths.len() - 1].1;
    let mut cap: Vec<P2> = ["cap_b", "cap_f"].iter().flat_map(|e| p.outline.trace(e)).map(|q| [q[0] + half, q[1]]).collect();
    cap.sort_by(|a, b| a[0].total_cmp(&b[0]));
    cap.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6);
    let armhole = |cap: &str| {
        let on = pattern.seams.iter().find(|s| s.a.iter().any(|x| x.piece == index && x.edge == cap)).and_then(|s| s.b.first());
        on.map_or((0, String::new()), |x| (x.piece, x.edge.to_string()))
    };
    let (low, hem) = p.widths[0];
    Sleeve { sign: f64::from(p.side), bw: 2.0 * half, hw: 2.0 * hem, ls: -low, cap, front: armhole("cap_f"), back: armhole("cap_b"), widths: p.widths.iter().map(|w| (w.0, 2.0 * w.1)).collect() }
}

/// A drawn pattern as panels that can be sewn and placed on the body it was drawn for.
pub(crate) fn draft(pattern: &Pattern, info: &Info, title: String, lang: Lang) -> Draft {
    let panels = pattern
        .pieces
        .iter()
        .enumerate()
        .map(|(index, p)| {
            let kind = match p.part {
                _ if p.pleat.is_some() => Kind::Pleats,
                Part::Front | Part::Back | Part::BandFront | Part::BandBack => Kind::Bodice,
                Part::Sleeve => Kind::Sleeve,
                Part::Cuff => Kind::Cuff,
                Part::Collar | Part::ShirtCollar => Kind::Collar,
                Part::Hood => Kind::Hood,
                Part::Pocket => Kind::Patch,
                Part::SkirtFront | Part::SkirtBack | Part::TierFront | Part::TierBack => Kind::Skirt,
                Part::Waistband => Kind::Band,
                Part::LegFront | Part::LegBack => Kind::Leg,
                Part::LegCuff => Kind::LegCuff,
            };
            let patch = pattern.patches.iter().find(|x| x.piece == index);
            let above = pattern.seams.iter().find(|s| kind == Kind::Cuff && s.b.iter().any(|x| x.piece == index && x.edge == "top")).and_then(|s| s.a.first());
            let y0 = p.level + info.y_floor;
            let shift = if kind == Kind::Sleeve { p.widths[p.widths.len() - 1].1 } else { 0.0 };
            let both = if matches!(kind, Kind::Bodice | Kind::Skirt | Kind::Pleats) { 2.0 } else { 1.0 };
            PanelDraft {
                name: piece_name(p, lang),
                kind,
                back: p.part.is_back(),
                pts: p.outline.nodes.iter().map(|n| DPt { p: [n.p[0] + shift, n.p[1]], h_in: n.h_in, h_out: n.h_out, smooth: n.smooth }).collect(),
                runs: p.outline.edges.iter().map(|e| (e.name.to_string(), e.first, e.count)).collect(),
                y0,
                side_sum: p.widths.iter().map(|w| (w.0, both * w.1)).collect(),
                hip_clamp: matches!(kind, Kind::Bodice | Kind::Skirt | Kind::Pleats).then_some(info.y_hip),
                ad: p.outline.trace("armhole_r").iter().map(|q| q[1]).fold(1.0, f64::max),
                d_top: if kind == Kind::Bodice { 10.0 } else { 8.0 },
                sleeve: (kind == Kind::Sleeve).then(|| sleeve(pattern, index)),
                leg: (kind == Kind::Leg).then(|| leg(p, y0)),
                pd: 22.0,
                notches: p.notches.iter().map(|(e, t)| ((*e).to_string(), *t)).collect(),
                fan: p.fan,
                creases: p.creases.iter().map(|c| ([c.from, c.to], c.inward)).collect(),
                pleat: p.pleat,
                on: patch.map(|x| (x.on, x.at)).or(above.map(|x| (x.piece, [0.0; 2]))),
            }
        })
        .collect();
    let spans = |list: &[ffb_design::Span]| list.iter().map(|s| SpanRef { panel: s.piece, run: s.edge.to_string(), t: None, segment: s.segment }).collect();
    let seams = pattern.seams.iter().map(|s| SeamDraft { name: s.name.to_string(), a: spans(&s.a), b: spans(&s.b), fix: s.meets }).collect();
    let rim = pattern.rim.iter().map(|s| (s.piece, s.edge.to_string())).collect();
    let tacks = pattern
        .patches
        .iter()
        .flat_map(|x| {
            let outline = &pattern.pieces[x.piece].outline;
            x.sewn.iter().flat_map(|edge| stitches(&outline.trace(edge))).map(|q| [(x.piece, q), (x.on, [q[0] + x.at[0], q[1] + x.at[1]])]).collect::<Vec<_>>()
        })
        .collect();
    Draft { title, panels, seams, report: Value::Null, circles: false, even: true, rim, tacks }
}

/// Points along an edge, close enough together to hold it down.
fn stitches(line: &[P2]) -> Vec<P2> {
    const APART: f64 = 24.0;
    let long: f64 = line.windows(2).map(|w| d2(w[0], w[1])).sum();
    let every = long / (long / APART).round().max(1.0);
    let (mut out, mut run) = (vec![line[0]], 0.0);
    for w in line.windows(2) {
        run += d2(w[0], w[1]);
        if run >= every * out.len() as f64 - 0.5 {
            out.push(w[1]);
        }
    }
    out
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
