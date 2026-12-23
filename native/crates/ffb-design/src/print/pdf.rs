//! Just enough PDF for a pattern: pages of lines and text at true size, in millimetres. The letters are drawn from
//! outlines kept with the crate, so Vietnamese prints the same on every machine and can still be searched.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::OnceLock;

use crate::pattern::P;

const POINT: f64 = 72.0 / 25.4;
const GLYPHS: &str = include_str!("glyphs.txt");

struct Glyph {
    code: u8,
    advance: f64,
    path: &'static str,
}

fn glyphs() -> &'static BTreeMap<char, Glyph> {
    static ALL: OnceLock<BTreeMap<char, Glyph>> = OnceLock::new();
    ALL.get_or_init(|| {
        GLYPHS
            .lines()
            .enumerate()
            .filter_map(|(i, line)| {
                let mut part = line.splitn(3, ' ');
                let letter = char::from_u32(u32::from_str_radix(part.next()?, 16).ok()?)?;
                Some((letter, Glyph { code: u8::try_from(i + 1).ok()?, advance: part.next()?.parse().ok()?, path: part.next()? }))
            })
            .collect()
    })
}

fn glyph(letter: char) -> Option<&'static Glyph> {
    glyphs().get(&letter).or_else(|| glyphs().get(&'?'))
}

/// Whether a letter has an outline to print.
#[cfg(test)]
pub fn has(letter: char) -> bool {
    glyphs().contains_key(&letter)
}

/// Width of a line of text for a letter size, both in millimetres.
pub fn text_width(text: &str, size: f64) -> f64 {
    text.chars().filter_map(glyph).map(|g| g.advance).sum::<f64>() * size / 1000.0
}

/// Breaks a text into lines no wider than `width`.
pub fn wrap(text: &str, size: f64, width: f64) -> Vec<String> {
    let mut out: Vec<String> = vec![String::new()];
    for word in text.split_whitespace() {
        let last = out.len() - 1;
        let longer = if out[last].is_empty() { word.to_string() } else { format!("{} {word}", out[last]) };
        if out[last].is_empty() || text_width(&longer, size) <= width {
            out[last] = longer;
        } else {
            out.push(word.to_string());
        }
    }
    out
}

/// An outline in thousandths of the letter size, as PDF path operators with its bounds.
fn drawn(path: &str) -> (String, [f64; 4]) {
    let mut out = String::new();
    let mut at = [0.0f64; 2];
    let mut bounds = [0.0f64, 0.0, 0.0, 0.0];
    let mut rest = path;
    while let Some(op) = rest.chars().next() {
        let end = rest[1..].find(['M', 'L', 'Q']).map_or(rest.len(), |i| i + 1);
        let n: Vec<f64> = rest[1..end].split(' ').filter_map(|x| x.parse().ok()).collect();
        rest = &rest[end..];
        let Some(&[x, y]) = n.last_chunk::<2>() else { continue };
        match op {
            'M' => _ = write!(out, "{x} {y} m "),
            'L' => _ = write!(out, "{x} {y} l "),
            _ => {
                let c = |a: f64, b: f64| a + (b - a) * 2.0 / 3.0;
                _ = write!(out, "{:.1} {:.1} {:.1} {:.1} {x} {y} c ", c(at[0], n[0]), c(at[1], n[1]), c(x, n[0]), c(y, n[1]));
            }
        }
        at = [x, y];
        bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)];
    }
    out.push('f');
    (out, bounds)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dash {
    Solid,
    Short,
    Long,
}

/// One page, drawn from its lower left corner.
pub struct Page {
    width: f64,
    height: f64,
    body: String,
}

impl Page {
    pub fn a4() -> Page {
        Page { width: 210.0, height: 297.0, body: String::new() }
    }

    pub fn line(&mut self, points: &[P], closed: bool, width: f64, dash: Dash) {
        self.path(points);
        let dash = match dash {
            Dash::Solid => "[] 0 d",
            Dash::Short => "[1.6 1.6] 0 d",
            Dash::Long => "[6 2 1.5 2] 0 d",
        };
        _ = writeln!(self.body, "0 G {width} w {dash} {}", if closed { "s" } else { "S" });
    }

    /// Fills an outline with a grey, 0 black to 1 white.
    pub fn fill(&mut self, points: &[P], grey: f64) {
        self.path(points);
        _ = writeln!(self.body, "{grey} g f 0 g");
    }

    fn path(&mut self, points: &[P]) {
        for (i, p) in points.iter().enumerate() {
            _ = write!(self.body, "{:.3} {:.3} {} ", p[0], p[1], if i == 0 { "m" } else { "l" });
        }
    }

    pub fn text(&mut self, at: P, size: f64, text: &str) {
        self.shade(at, size, text, 0.0);
    }

    pub fn shade(&mut self, at: P, size: f64, text: &str, grey: f64) {
        let codes: String = text.chars().filter_map(glyph).map(|g| format!("{:02x}", g.code)).collect();
        _ = writeln!(self.body, "BT /F {size} Tf {grey} g {:.3} {:.3} Td <{codes}> Tj ET 0 g", at[0], at[1]);
    }

    pub fn middle(&mut self, at: P, size: f64, text: &str) {
        self.text([at[0] - 0.5 * text_width(text, size), at[1]], size, text);
    }

    /// Draws with the origin moved and nothing shown outside a box on the page.
    pub fn window(&mut self, low: P, high: P, origin: P, draw: impl FnOnce(&mut Page)) {
        _ = writeln!(self.body, "q {} {} {} {} re W n 1 0 0 1 {:.3} {:.3} cm", low[0], low[1], high[0] - low[0], high[1] - low[1], origin[0], origin[1]);
        draw(self);
        self.body.push_str("Q\n");
    }
}

/// The file: a title and its pages.
pub fn write(title: &str, pages: &[Page]) -> Vec<u8> {
    let mut objects: Vec<String> = vec![String::new(); 3];
    let mut procs = String::new();
    let mut names = String::new();
    let mut widths = String::new();
    let mut unicode = String::new();
    let mut by_code: Vec<(&char, &Glyph)> = glyphs().iter().collect();
    by_code.sort_by_key(|(_, g)| g.code);
    let used: Vec<bool> = by_code.iter().map(|(_, g)| pages.iter().any(|p| uses(&p.body, g.code))).collect();
    for ((letter, g), used) in by_code.iter().zip(used) {
        let (path, b) = if used { drawn(g.path) } else { (String::new(), [0.0; 4]) };
        let body = format!("{} 0 {} {} {} {} d1 {path}", g.advance, b[0], b[1], b[2], b[3]);
        objects.push(stream(&body));
        _ = write!(procs, "/g{} {} 0 R ", g.code, objects.len());
        _ = write!(names, "/g{} ", g.code);
        _ = write!(widths, "{} ", g.advance);
        _ = writeln!(unicode, "<{:02x}> <{:04x}>", g.code, **letter as u32);
    }
    let n = by_code.len();
    let blocks: String = unicode.lines().collect::<Vec<_>>().chunks(100).map(|c| format!("{} beginbfchar\n{}\nendbfchar\n", c.len(), c.join("\n"))).collect();
    objects.push(stream(&format!("/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /U def /CMapType 2 def 1 begincodespacerange <00> <ff> endcodespacerange\n{blocks}endcmap CMapName currentdict /CMap defineresource pop end end")));
    let to_unicode = objects.len();
    objects.push(format!("<< /Type /Font /Subtype /Type3 /FontBBox [-300 -400 1500 1300] /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << {procs}>> /Encoding << /Type /Encoding /Differences [1 {names}] >> /FirstChar 1 /LastChar {n} /Widths [{widths}] /Resources << >> /ToUnicode {to_unicode} 0 R >>"));
    let font = objects.len();
    let mut kids = String::new();
    for p in pages {
        objects.push(stream(&format!("{POINT:.6} 0 0 {POINT:.6} 0 0 cm 1 J 1 j\n{}", p.body)));
        let body = objects.len();
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.4} {:.4}] /Resources << /Font << /F {font} 0 R >> >> /Contents {body} 0 R >>", p.width * POINT, p.height * POINT));
        _ = write!(kids, "{} 0 R ", objects.len());
    }
    objects[0] = "<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None >> >>".into();
    objects[1] = format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len());
    let name: String = title.encode_utf16().map(|u| format!("{u:04x}")).collect();
    objects[2] = format!("<< /Title <feff{name}> /Producer (FormFabric) >>");
    let mut out = String::from("%PDF-1.4\n");
    let mut starts = Vec::with_capacity(objects.len());
    for (i, o) in objects.iter().enumerate() {
        starts.push(out.len());
        _ = write!(out, "{} 0 obj\n{o}\nendobj\n", i + 1);
    }
    let at = out.len();
    _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for s in starts {
        _ = writeln!(out, "{s:010} 00000 n ");
    }
    _ = write!(out, "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{at}\n%%EOF\n", objects.len() + 1);
    out.into_bytes()
}

fn uses(body: &str, code: u8) -> bool {
    let code = format!("{code:02x}");
    body.split('<').skip(1).filter_map(|s| s.split('>').next()).any(|s| s.as_bytes().chunks(2).any(|c| c == code.as_bytes()))
}

fn stream(body: &str) -> String {
    format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len())
}
