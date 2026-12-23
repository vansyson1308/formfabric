//! A pattern to sew at home: true-size A4 pages with seam allowances and marks, after a cover that says what to buy,
//! how to tape the pages together and how to sew the garment.

mod pdf;
mod template;
#[cfg(test)]
mod tests;
mod tile;
mod words;

use crate::pattern::{Part, Pattern, P};
use crate::{describe, kind_name, pattern, sketch, Design, Form, Front, Lang, Role};

use pdf::{text_width, wrap, Dash, Page};
use template::{bounds, template, Template, Whole};
use tile::{cloth, corners, narrowest, sheet, Sheet, TILE};
use words::Make;

/// A finished file, how many pages it has, and the cloth to buy: pairs of width and length in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Kit {
    pub title: String,
    pub pdf: Vec<u8>,
    pub pages: usize,
    pub cloth: Vec<P>,
}

const MARGIN: f64 = 10.0;
/// The usual widths of cloth in the shops, in millimetres.
const CLOTHS: [f64; 2] = [1500.0, 1150.0];

fn page_name(column: usize, row: usize) -> String {
    let letter = char::from(b'A' + (row % 26) as u8);
    let again = if row >= 26 { (row / 26).to_string() } else { String::new() };
    format!("{letter}{again}{}", column + 1)
}

/// What the papers of a garment say about how it is made.
fn make<'a>(d: &'a Design, p: &'a Pattern, all: &[Template]) -> Make<'a> {
    let opened: f64 = all.iter().map(|t| t.opened).sum();
    let front: f64 = if d.front() == Front::Whole { 0.0 } else { p.pieces.iter().filter(|q| q.side >= 0).map(|q| ["front", "gap_top", "gap_low"].map(|e| q.outline.length(e)).iter().sum::<f64>()).sum() };
    let hem = |sleeve: bool| all.iter().filter(|t| (t.part == Part::Sleeve) == sleeve).filter_map(|t| t.hem.map(|h| h.0)).next().unwrap_or(0.0);
    Make {
        design: d,
        cut: &p.cut,
        front,
        zip: (opened > 0.0).then(|| (opened / 50.0).ceil() * 5.0),
        apart: opened > 0.0 && !all.iter().any(|t| t.stops.iter().any(|s| s.1)),
        slit: all.iter().any(|t| t.stops.iter().any(|s| !s.1)),
        hem: hem(false),
        cuff: hem(true),
        parts: all.iter().map(|t| t.part).collect(),
    }
}

/// The home sewing file for a design on a figure.
pub fn kit(d: &Design, form: &dyn Form, l: Lang) -> Kit {
    let b = form.body();
    let p = pattern(d, form);
    let whole = Whole { design: d, pattern: &p, waist: b.y_waist, hip: b.y_hip };
    let templates: Vec<Template> = p.pieces.iter().filter_map(|q| template(q, &whole, l)).collect();
    let make = make(d, &p, &templates);
    let mut wide: Vec<P> = CLOTHS.iter().filter_map(|w| cloth(&templates, *w).map(|m| [w / 1000.0, m])).collect();
    if wide.is_empty() {
        let w = narrowest(&templates);
        wide.extend(cloth(&templates, w).map(|m| [w / 1000.0, m]));
    }
    let s = sheet(&templates);
    let title = kind_name(d.kind, l).to_string();
    let mut pages = vec![cover(d, form, &make, &wide, l)];
    pages.extend(guide(&make, &templates, &s, l));
    pages.extend(s.pages.iter().map(|at| tile_page(&templates, &s, *at, l)));
    Kit { pdf: pdf::write(&title, &pages), pages: pages.len(), title, cloth: wide }
}

/// Text that runs down a column, with a heading over each block.
struct Column {
    x: f64,
    y: f64,
    width: f64,
}

impl Column {
    fn heading(&mut self, page: &mut Page, text: &str) {
        self.y -= 9.0;
        page.text([self.x, self.y], 4.6, text);
        page.line(&[[self.x, self.y - 2.0], [self.x + self.width, self.y - 2.0]], false, 0.25, Dash::Solid);
        self.y -= 3.0;
    }

    fn item(&mut self, page: &mut Page, mark: &str, text: &str) {
        let indent = if mark.is_empty() { 0.0 } else { 6.5 };
        for (i, line) in wrap(text, 3.5, self.width - indent).iter().enumerate() {
            self.y -= 5.0;
            if i == 0 {
                page.text([self.x, self.y], 3.5, mark);
            }
            page.text([self.x + indent, self.y], 3.5, line);
        }
        self.y -= 1.0;
    }
}

fn cover(d: &Design, form: &dyn Form, m: &Make, wide: &[P], l: Lang) -> Page {
    let b = form.body();
    let mut page = Page::a4();
    page.text([15.0, 272.0], 9.0, kind_name(d.kind, l));
    let mut y = 272.0;
    let said = describe(d, b, l);
    for line in wrap(said.split_once(": ").map_or(said.as_str(), |s| s.1), 4.2, 180.0) {
        y -= 7.0;
        page.shade([15.0, y], 4.2, &line, 0.35);
    }
    let strokes = sketch(d, b);
    let k = 0.093 * 1600.0 / b.height.max(1000.0);
    page.window([15.0, 100.0], [98.0, 260.0], [56.0, 103.0], |page| {
        for s in &strokes {
            let points: Vec<P> = s.points.iter().map(|p| [p[0] * k, p[1] * k]).collect();
            match s.role {
                Role::Person => page.fill(&points, 0.9),
                Role::Under => page.fill(&points, 0.82),
                Role::Cloth => {
                    page.fill(&points, 1.0);
                    page.line(&points, true, 0.4, Dash::Solid);
                }
                Role::Line => page.line(&points, s.closed, 0.2, Dash::Solid),
            }
        }
    });
    let mut right = Column { x: 108.0, y: 262.0, width: 87.0 };
    let (sizes, who) = words::sizes(m, b, l);
    right.heading(&mut page, words::heading(0, l));
    for (name, value) in &sizes {
        right.y -= 5.5;
        page.text([right.x, right.y], 3.6, name);
        page.text([right.x + right.width - text_width(value, 3.6), right.y], 3.6, value);
    }
    right.heading(&mut page, words::heading(6, l));
    right.item(&mut page, "", &who);
    right.heading(&mut page, words::heading(1, l));
    right.item(&mut page, "•", &words::cloth_line(wide, d.stretch >= 0.1, l));
    if wide.len() < CLOTHS.len() {
        right.item(&mut page, "", words::wide_note(l));
    }
    for n in words::notions(m, l) {
        right.item(&mut page, "•", &n);
    }
    let mut low = Column { x: 15.0, y: 100.0, width: 180.0 };
    low.heading(&mut page, words::heading(2, l));
    low.width = 118.0;
    for (i, step) in words::paper(l).iter().enumerate() {
        low.item(&mut page, &format!("{}.", i + 1), step);
    }
    low.y = low.y.min(27.0);
    low.width = 180.0;
    low.item(&mut page, "", words::first_try(l));
    page.line(&[[143.0, 31.0], [193.0, 31.0], [193.0, 81.0], [143.0, 81.0]], true, 0.3, Dash::Solid);
    page.middle([168.0, 54.5], 4.0, words::square(l));
    page
}

fn guide(m: &Make, templates: &[Template], s: &Sheet, l: Lang) -> Vec<Page> {
    let mut page = Page::a4();
    let mut left = Column { x: 15.0, y: 287.0, width: 85.0 };
    left.heading(&mut page, words::heading(3, l));
    for (i, t) in templates.iter().enumerate() {
        left.item(&mut page, &format!("{}.", i + 1), &format!("{}: {}", t.name, lower_first(&t.note)));
    }
    page.text([110.0, 278.0], 4.6, words::heading(5, l));
    page.line(&[[110.0, 276.0], [195.0, 276.0]], false, 0.25, Dash::Solid);
    let k = (85.0 / (s.columns as f64 * TILE[0])).min(110.0 / (s.rows as f64 * TILE[1]));
    let place = |p: P| [110.0 + p[0] * k, 272.0 + p[1] * k];
    for (c, r) in &s.pages {
        let (low, high) = corners(*c, *r);
        let (a, b) = (place(low), place(high));
        page.line(&[a, [b[0], a[1]], b, [a[0], b[1]]], true, 0.12, Dash::Solid);
        page.shade([a[0] + 0.8, b[1] - 3.2], 2.4, &page_name(*c, *r), 0.45);
    }
    for (i, (t, q)) in templates.iter().zip(&s.places).enumerate() {
        let line: Vec<P> = t.cut.iter().map(|p| place([p[0] + q[0], p[1] + q[1]])).collect();
        page.line(&line, true, 0.35, Dash::Solid);
        let (low, high) = bounds(&line);
        page.middle([0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1]) - 1.2], 3.4, &(i + 1).to_string());
    }
    let mut down = Column { x: 15.0, y: (left.y).min(272.0 - s.rows as f64 * TILE[1] * k) - 4.0, width: 180.0 };
    down.heading(&mut page, words::heading(4, l));
    let mut out = Vec::new();
    for (i, step) in words::steps(m, l).iter().enumerate() {
        if down.y - 5.0 * wrap(step, 3.5, down.width - 6.5).len() as f64 - 6.0 < 12.0 {
            out.push(std::mem::replace(&mut page, Page::a4()));
            down.y = 287.0;
        }
        down.y -= 0.8;
        down.item(&mut page, &format!("{}.", i + 1), step);
    }
    out.push(page);
    out
}

fn lower_first(text: &str) -> String {
    let mut c = text.chars();
    c.next().map_or(String::new(), |a| a.to_lowercase().chain(c).collect())
}

fn tile_page(templates: &[Template], s: &Sheet, (c, r): (usize, usize), l: Lang) -> Page {
    let mut page = Page::a4();
    let (low, high) = corners(c, r);
    let frame = [MARGIN, MARGIN];
    let far = [frame[0] + TILE[0], frame[1] + TILE[1]];
    let mid = [0.5 * (frame[0] + far[0]), 0.5 * (frame[1] + far[1])];
    page.shade([mid[0] - 0.5 * text_width(&page_name(c, r), 40.0), mid[1] - 14.0], 40.0, &page_name(c, r), 0.92);
    page.window(frame, far, [frame[0] - low[0], frame[1] - low[1]], |page| {
        for (i, (t, q)) in templates.iter().zip(&s.places).enumerate() {
            let (a, b) = bounds(&t.cut);
            if a[0] + q[0] < high[0] && b[0] + q[0] > low[0] && a[1] + q[1] < high[1] && b[1] + q[1] > low[1] {
                draw(page, t, *q, i + 1, l);
            }
        }
    });
    page.line(&[frame, [far[0], frame[1]], far, [frame[0], far[1]]], true, 0.15, Dash::Solid);
    for (at, turn) in [([mid[0], frame[1]], [1.0, 0.0]), ([mid[0], far[1]], [1.0, 0.0]), ([frame[0], mid[1]], [0.0, 1.0]), ([far[0], mid[1]], [0.0, 1.0])] {
        let (u, v): (P, P) = (turn, [-turn[1], turn[0]]);
        let arm = |a: f64, b: f64| [at[0] + a * u[0] + b * v[0], at[1] + a * u[1] + b * v[1]];
        page.line(&[arm(-3.0, 0.0), arm(0.0, 3.0), arm(3.0, 0.0), arm(0.0, -3.0)], true, 0.2, Dash::Solid);
    }
    page.shade([frame[0], 4.5], 3.0, &page_name(c, r), 0.3);
    page
}

fn draw(page: &mut Page, t: &Template, q: P, number: usize, l: Lang) {
    let at = |p: P| [p[0] + q[0], p[1] + q[1]];
    let moved = |line: &[P]| line.iter().map(|p| at(*p)).collect::<Vec<P>>();
    page.line(&moved(&t.cut), true, 0.6, Dash::Solid);
    page.line(&moved(&t.sew), true, 0.25, Dash::Short);
    if let Some([a, b]) = t.fold {
        page.line(&moved(&[a, b]), false, 0.8, Dash::Long);
    }
    for n in &t.notches {
        page.line(&moved(n), false, 0.5, Dash::Solid);
    }
    for line in &t.places {
        page.line(&moved(line), false, 0.25, Dash::Short);
    }
    for (line, inward) in &t.creases {
        page.line(&moved(line), false, 0.3, if *inward { Dash::Short } else { Dash::Long });
    }
    let (low, high) = bounds(&t.sew);
    let small = (high[1] - low[1]).min(high[0] - low[0]) < 90.0;
    for (p, is_zip) in &t.stops {
        let p = at(*p);
        let dot: Vec<P> = (0..16).map(|k| { let a = std::f64::consts::TAU * f64::from(k) / 16.0; [p[0] + 1.8 * a.cos(), p[1] + 1.8 * a.sin()] }).collect();
        page.fill(&dot, 0.0);
        let text = words::stop_note(*is_zip, l);
        let x = if t.sew.iter().map(|s| s[0]).sum::<f64>() / t.sew.len() as f64 + q[0] > p[0] { p[0] + 4.0 } else { p[0] - 4.0 - text_width(text, 3.5) };
        page.text([x, p[1] - 1.2], 3.5, text);
    }
    if let Some((deep, p)) = t.hem {
        let p = at(p);
        page.text([p[0] + 4.0, p[1] + 4.0], 3.5, &words::hem_note(deep, l));
    }
    let [a, b] = t.grain;
    let (a, b) = (at(a), at(b));
    let (x, middle) = (a[0] + 6.0, 0.5 * (a[1] + b[1]));
    let name = format!("{number}. {}", t.name);
    if small {
        let size = if matches!(t.part, Part::Collar | Part::ShirtCollar) { 3.2 } else { 3.6 };
        page.text([at(low)[0] + 12.0, middle + 2.0], 1.3 * size, &name);
        page.text([at(low)[0] + 12.0, middle - 4.0], size, &format!("{}. {}", t.note, if t.fold.is_some() { words::fold_note(l) } else { "" }));
        return;
    }
    page.line(&[a, b], false, 0.3, Dash::Solid);
    for (tip, way) in [(a, 1.0), (b, -1.0)] {
        page.fill(&[tip, [tip[0] - 1.8, tip[1] + 6.0 * way], [tip[0] + 1.8, tip[1] + 6.0 * way]], 0.0);
    }
    page.text([x, middle + 5.0], 6.5, &name);
    page.text([x, middle - 2.5], 4.0, &t.note);
    page.shade([x, middle - 8.5], 3.4, words::grain_note(l), 0.35);
    if let Some([p, r]) = t.fold {
        let y = 0.5 * (p[1] + r[1]) + q[1] + 24.0;
        page.text([p[0].min(r[0]) + q[0] + 3.0, y], 3.6, words::fold_note(l));
    }
}
