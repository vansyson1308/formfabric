use crate::cut::length_for;
use crate::{Body, Design, Kind, Knob, Neck};

const MARKS: [(&str, char); 7] = [
    ("àáảãạăằắẳẵặâầấẩẫậ", 'a'),
    ("èéẻẽẹêềếểễệ", 'e'),
    ("ìíỉĩị", 'i'),
    ("òóỏõọôồốổỗộơờớởỡợ", 'o'),
    ("ùúủũụưừứửữự", 'u'),
    ("ỳýỷỹỵ", 'y'),
    ("đ", 'd'),
];

/// Lower case without Vietnamese or other combining marks, so "Áo Dài" and "ao dai" read the same.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| MARKS.iter().find(|m| m.0.contains(c)).map_or(c, |m| m.1))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mark {
    Waist,
    Hip,
    MidThigh,
    AboveKnee,
    Knee,
    BelowKnee,
    Calf,
    Ankle,
    Floor,
}

impl Mark {
    fn y(self, b: &Body) -> f64 {
        match self {
            Mark::Waist => b.y_waist - 10.0,
            Mark::Hip => b.y_hip - 20.0,
            Mark::MidThigh => 0.5 * (b.y_crotch + b.y_knee),
            Mark::AboveKnee => b.y_knee + 70.0,
            Mark::Knee => b.y_knee,
            Mark::BelowKnee => b.y_knee - 70.0,
            Mark::Calf => 0.55 * b.y_knee,
            Mark::Ankle => 90.0,
            Mark::Floor => 40.0,
        }
    }
}

/// One thing understood from a description.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wish {
    Set(Knob, f64),
    Neck(Neck),
    Opening(bool),
    Stretch(f64),
    /// More or less of a knob than now.
    Shift(Knob, f64),
    /// Finished length in millimetres.
    Length(f64),
    #[doc(hidden)]
    HemAt(HemMark),
}

/// A hem described by the part of the leg it reaches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HemMark(Mark);

#[derive(Debug, Clone, Copy)]
enum Act {
    Is(Kind),
    Do(Wish),
    Hem(Mark),
    Colour(&'static str),
    Cloth(&'static str, f64),
    Who(&'static str),
    Later,
    Skip,
}

use Act::{Cloth, Colour, Do, Hem, Is, Later, Skip, Who};

const fn set(k: Knob, v: f64) -> Act {
    Do(Wish::Set(k, v))
}

const fn more(k: Knob, v: f64) -> Act {
    Do(Wish::Shift(k, v))
}

const fn neck(n: Neck) -> Act {
    Do(Wish::Neck(n))
}

/// Phrases without marks, each with what it means. The longest phrase that fits wins.
const WORDS: &[(&str, &[Act])] = &[
    ("ao dai", &[Is(Kind::AoDai)]),
    ("ao dai cach tan", &[Is(Kind::AoDai), Hem(Mark::BelowKnee), neck(Neck::Round)]),
    ("dam", &[Is(Kind::Dress)]),
    ("vay", &[Is(Kind::Dress)]),
    ("vay lien", &[Is(Kind::Dress)]),
    ("vay lien than", &[Is(Kind::Dress)]),
    ("dress", &[Is(Kind::Dress)]),
    ("chan vay", &[Is(Kind::Skirt)]),
    ("skirt", &[Is(Kind::Skirt)]),
    ("chan vay but chi", &[Is(Kind::Skirt), set(Knob::Flare, 0.0), set(Knob::Fit, 15.0)]),
    ("but chi", &[set(Knob::Flare, 0.0), set(Knob::Fit, 15.0)]),
    ("pencil", &[set(Knob::Flare, 0.0), set(Knob::Fit, 15.0)]),
    ("quan", &[Is(Kind::Trousers)]),
    ("trousers", &[Is(Kind::Trousers)]),
    ("pants", &[Is(Kind::Trousers)]),
    ("quan dui", &[Is(Kind::Trousers), Hem(Mark::MidThigh)]),
    ("quan short", &[Is(Kind::Trousers), Hem(Mark::MidThigh)]),
    ("quan soc", &[Is(Kind::Trousers), Hem(Mark::MidThigh)]),
    ("shorts", &[Is(Kind::Trousers), Hem(Mark::MidThigh)]),
    ("quan lung", &[Is(Kind::Trousers), Hem(Mark::BelowKnee)]),
    ("ong rong", &[set(Knob::Flare, 75.0)]),
    ("ong loe", &[set(Knob::Flare, 90.0)]),
    ("ong suong", &[set(Knob::Flare, 45.0)]),
    ("ong dung", &[set(Knob::Flare, 30.0)]),
    ("ong om", &[set(Knob::Flare, 0.0)]),
    ("wide leg", &[set(Knob::Flare, 75.0)]),
    ("ao", &[Is(Kind::Top)]),
    ("top", &[Is(Kind::Top)]),
    ("shirt", &[Is(Kind::Top)]),
    ("ao thun", &[Is(Kind::Top), Cloth("cotton_jersey_knit", 0.25)]),
    ("ao phong", &[Is(Kind::Top), Cloth("cotton_jersey_knit", 0.25)]),
    ("t shirt", &[Is(Kind::Top), Cloth("cotton_jersey_knit", 0.25)]),
    ("tshirt", &[Is(Kind::Top), Cloth("cotton_jersey_knit", 0.25)]),
    ("ao kieu", &[Is(Kind::Top), Do(Wish::Stretch(0.0))]),
    ("blouse", &[Is(Kind::Top), Do(Wish::Stretch(0.0))]),
    ("ao croptop", &[Is(Kind::Top), Hem(Mark::Waist)]),
    ("croptop", &[Is(Kind::Top), Hem(Mark::Waist)]),
    ("crop top", &[Is(Kind::Top), Hem(Mark::Waist)]),
    ("ao lung", &[Is(Kind::Top), Hem(Mark::Waist)]),
    ("ao ba lo", &[Is(Kind::Top), set(Knob::Sleeve, 0.0)]),
    ("dai tay", &[set(Knob::Sleeve, 100.0)]),
    ("tay dai", &[set(Knob::Sleeve, 100.0)]),
    ("long sleeve", &[set(Knob::Sleeve, 100.0)]),
    ("long sleeves", &[set(Knob::Sleeve, 100.0)]),
    ("tay lo", &[set(Knob::Sleeve, 62.0)]),
    ("tay lung", &[set(Knob::Sleeve, 62.0)]),
    ("tay ngan", &[set(Knob::Sleeve, 30.0)]),
    ("ngan tay", &[set(Knob::Sleeve, 30.0)]),
    ("coc tay", &[set(Knob::Sleeve, 30.0)]),
    ("tay coc", &[set(Knob::Sleeve, 30.0)]),
    ("short sleeve", &[set(Knob::Sleeve, 30.0)]),
    ("short sleeves", &[set(Knob::Sleeve, 30.0)]),
    ("tay con", &[set(Knob::Sleeve, 12.0)]),
    ("khong tay", &[set(Knob::Sleeve, 0.0)]),
    ("sat nach", &[set(Knob::Sleeve, 0.0)]),
    ("sleeveless", &[set(Knob::Sleeve, 0.0)]),
    ("tay loe", &[set(Knob::SleeveFlare, 75.0)]),
    ("tay rong", &[set(Knob::SleeveFlare, 60.0)]),
    ("tay om", &[set(Knob::SleeveFlare, 0.0)]),
    ("flared sleeves", &[set(Knob::SleeveFlare, 75.0)]),
    ("co tron", &[neck(Neck::Round)]),
    ("round neck", &[neck(Neck::Round)]),
    ("co tim", &[neck(Neck::V)]),
    ("co v", &[neck(Neck::V)]),
    ("co chu v", &[neck(Neck::V)]),
    ("v neck", &[neck(Neck::V)]),
    ("co thuyen", &[neck(Neck::Boat)]),
    ("boat neck", &[neck(Neck::Boat)]),
    ("co vuong", &[neck(Neck::Square)]),
    ("square neck", &[neck(Neck::Square)]),
    ("co tau", &[neck(Neck::Stand)]),
    ("co tru", &[neck(Neck::Stand)]),
    ("co dung", &[neck(Neck::Stand)]),
    ("co cao", &[neck(Neck::Stand)]),
    ("co sau", &[set(Knob::NeckDepth, 75.0)]),
    ("khoet sau", &[set(Knob::NeckDepth, 75.0)]),
    ("co v sau", &[neck(Neck::V), set(Knob::NeckDepth, 75.0)]),
    ("deep neck", &[set(Knob::NeckDepth, 75.0)]),
    ("co kin", &[set(Knob::NeckDepth, 5.0)]),
    ("kin dao", &[set(Knob::NeckDepth, 5.0)]),
    ("om", &[set(Knob::Fit, 12.0), set(Knob::Waist, 85.0)]),
    ("om sat", &[set(Knob::Fit, 3.0), set(Knob::Waist, 95.0)]),
    ("om dang", &[set(Knob::Fit, 12.0), set(Knob::Waist, 85.0)]),
    ("body", &[set(Knob::Fit, 5.0), set(Knob::Waist, 90.0)]),
    ("bo", &[set(Knob::Fit, 5.0), set(Knob::Waist, 90.0)]),
    ("slim", &[set(Knob::Fit, 12.0), set(Knob::Waist, 80.0)]),
    ("fitted", &[set(Knob::Fit, 12.0), set(Knob::Waist, 85.0)]),
    ("vua van", &[set(Knob::Fit, 40.0)]),
    ("rong", &[set(Knob::Fit, 80.0)]),
    ("form rong", &[set(Knob::Fit, 85.0), set(Knob::Waist, 0.0)]),
    ("rong rai", &[set(Knob::Fit, 80.0)]),
    ("thung", &[set(Knob::Fit, 88.0), set(Knob::Waist, 0.0)]),
    ("oversize", &[set(Knob::Fit, 92.0), set(Knob::Waist, 0.0)]),
    ("oversized", &[set(Knob::Fit, 92.0), set(Knob::Waist, 0.0)]),
    ("loose", &[set(Knob::Fit, 80.0)]),
    ("suong", &[set(Knob::Fit, 55.0), set(Knob::Waist, 0.0), set(Knob::Flare, 12.0)]),
    ("chiet eo", &[set(Knob::Waist, 92.0)]),
    ("that eo", &[set(Knob::Waist, 92.0)]),
    ("co eo", &[set(Knob::Waist, 80.0)]),
    ("xoe", &[set(Knob::Flare, 75.0)]),
    ("xoe tron", &[set(Knob::Flare, 100.0)]),
    ("xoe rong", &[set(Knob::Flare, 95.0)]),
    ("flared", &[set(Knob::Flare, 75.0)]),
    ("chu a", &[set(Knob::Flare, 42.0)]),
    ("dang a", &[set(Knob::Flare, 42.0)]),
    ("a line", &[set(Knob::Flare, 42.0)]),
    ("xe ta", &[set(Knob::Slit, 50.0)]),
    ("xe dui", &[set(Knob::Slit, 72.0)]),
    ("xe cao", &[set(Knob::Slit, 72.0)]),
    ("xe", &[set(Knob::Slit, 45.0)]),
    ("side slit", &[set(Knob::Slit, 50.0)]),
    ("khong xe", &[set(Knob::Slit, 0.0)]),
    ("ngan", &[Hem(Mark::MidThigh)]),
    ("mini", &[Hem(Mark::MidThigh)]),
    ("tren goi", &[Hem(Mark::AboveKnee)]),
    ("tren dau goi", &[Hem(Mark::AboveKnee)]),
    ("ngang goi", &[Hem(Mark::Knee)]),
    ("toi goi", &[Hem(Mark::Knee)]),
    ("den goi", &[Hem(Mark::Knee)]),
    ("knee length", &[Hem(Mark::Knee)]),
    ("qua goi", &[Hem(Mark::BelowKnee)]),
    ("duoi goi", &[Hem(Mark::BelowKnee)]),
    ("midi", &[Hem(Mark::Calf)]),
    ("bap chan", &[Hem(Mark::Calf)]),
    ("dai", &[Hem(Mark::Ankle)]),
    ("maxi", &[Hem(Mark::Ankle)]),
    ("mat ca", &[Hem(Mark::Ankle)]),
    ("cham got", &[Hem(Mark::Floor)]),
    ("cham dat", &[Hem(Mark::Floor)]),
    ("ngang hong", &[Hem(Mark::Hip)]),
    ("ngang eo", &[Hem(Mark::Waist)]),
    ("dai hon", &[more(Knob::Length, 18.0)]),
    ("longer", &[more(Knob::Length, 18.0)]),
    ("ngan hon", &[more(Knob::Length, -18.0)]),
    ("shorter", &[more(Knob::Length, -18.0)]),
    ("rong hon", &[more(Knob::Fit, 22.0)]),
    ("looser", &[more(Knob::Fit, 22.0)]),
    ("om hon", &[more(Knob::Fit, -20.0), more(Knob::Waist, 20.0)]),
    ("chat hon", &[more(Knob::Fit, -20.0)]),
    ("tighter", &[more(Knob::Fit, -20.0)]),
    ("xoe hon", &[more(Knob::Flare, 25.0)]),
    ("fuller", &[more(Knob::Flare, 25.0)]),
    ("tay dai hon", &[more(Knob::Sleeve, 30.0)]),
    ("tay ngan hon", &[more(Knob::Sleeve, -30.0)]),
    ("co sau hon", &[more(Knob::NeckDepth, 25.0)]),
    ("co cao hon", &[more(Knob::NeckDepth, -25.0)]),
    ("khoa keo", &[Do(Wish::Opening(true))]),
    ("co khoa", &[Do(Wish::Opening(true))]),
    ("cai nut", &[Do(Wish::Opening(true))]),
    ("cai cuc", &[Do(Wish::Opening(true))]),
    ("cuc", &[Do(Wish::Opening(true))]),
    ("zip", &[Do(Wish::Opening(true))]),
    ("chui dau", &[Do(Wish::Opening(false))]),
    ("vai thun", &[Cloth("cotton_jersey_knit", 0.25)]),
    ("thun", &[Cloth("cotton_jersey_knit", 0.25)]),
    ("jersey", &[Cloth("cotton_jersey_knit", 0.25)]),
    ("thun lanh", &[Cloth("spandex_stretch_jersey", 0.5)]),
    ("ni", &[Cloth("fleece", 0.15)]),
    ("cotton", &[Cloth("cotton_poplin_shirting", 0.0)]),
    ("kate", &[Cloth("cotton_poplin_shirting", 0.0)]),
    ("kaki", &[Cloth("cotton_twill", 0.0)]),
    ("jean", &[Cloth("denim_heavy_finished", 0.0)]),
    ("jeans", &[Cloth("denim_heavy_finished", 0.0)]),
    ("vai bo", &[Cloth("denim_heavy_finished", 0.0)]),
    ("quan bo", &[Is(Kind::Trousers), Cloth("denim_heavy_finished", 0.0)]),
    ("denim", &[Cloth("denim_heavy_finished", 0.0)]),
    ("dui", &[Cloth("linen", 0.0)]),
    ("linen", &[Cloth("linen", 0.0)]),
    ("lanh", &[Cloth("linen", 0.0)]),
    ("lua", &[Cloth("silk_charmeuse_crepe", 0.0)]),
    ("silk", &[Cloth("silk_charmeuse_crepe", 0.0)]),
    ("satin", &[Cloth("silk_charmeuse_crepe", 0.0)]),
    ("phi bong", &[Cloth("silk_charmeuse_crepe", 0.0)]),
    ("voan", &[Cloth("chiffon_georgette", 0.0)]),
    ("chiffon", &[Cloth("chiffon_georgette", 0.0)]),
    ("taffeta", &[Cloth("polyester_taffeta", 0.0)]),
    ("vai da", &[Cloth("leather_garment", 0.0)]),
    ("leather", &[Cloth("leather_garment", 0.0)]),
    ("do", &[Colour("#c62828")]),
    ("red", &[Colour("#c62828")]),
    ("do do", &[Colour("#8e1b2e")]),
    ("do man", &[Colour("#8e1b2e")]),
    ("hong", &[Colour("#ec8fb0")]),
    ("pink", &[Colour("#ec8fb0")]),
    ("cam", &[Colour("#ef7c2a")]),
    ("orange", &[Colour("#ef7c2a")]),
    ("vang", &[Colour("#f2c230")]),
    ("yellow", &[Colour("#f2c230")]),
    ("xanh", &[Colour("#2f6fb7")]),
    ("xanh la", &[Colour("#2e8b57")]),
    ("green", &[Colour("#2e8b57")]),
    ("xanh ngoc", &[Colour("#2aa198")]),
    ("xanh duong", &[Colour("#2f6fb7")]),
    ("xanh bien", &[Colour("#2f6fb7")]),
    ("xanh da troi", &[Colour("#7db7e8")]),
    ("blue", &[Colour("#2f6fb7")]),
    ("xanh than", &[Colour("#1f2f56")]),
    ("navy", &[Colour("#1f2f56")]),
    ("tim", &[Colour("#7a4fa3")]),
    ("tim than", &[Colour("#1f2f56")]),
    ("purple", &[Colour("#7a4fa3")]),
    ("nau", &[Colour("#7b5237")]),
    ("brown", &[Colour("#7b5237")]),
    ("be", &[Colour("#d9c7a7")]),
    ("kem", &[Colour("#f1e6cf")]),
    ("trang", &[Colour("#f7f7f5")]),
    ("white", &[Colour("#f7f7f5")]),
    ("den", &[Colour("#1c1c1e")]),
    ("black", &[Colour("#1c1c1e")]),
    ("xam", &[Colour("#8a8d91")]),
    ("ghi", &[Colour("#8a8d91")]),
    ("grey", &[Colour("#8a8d91")]),
    ("nam", &[Who("men")]),
    ("nam gioi", &[Who("men")]),
    ("dan ong", &[Who("men")]),
    ("men", &[Who("men")]),
    ("nu", &[Who("women")]),
    ("nu gioi", &[Who("women")]),
    ("phu nu", &[Who("women")]),
    ("women", &[Who("women")]),
    ("tay phong", &[Later]),
    ("puff sleeves", &[Later]),
    ("tre vai", &[Later]),
    ("lech vai", &[Later]),
    ("ho lung", &[Later]),
    ("beo", &[Later]),
    ("nhun", &[Later]),
    ("xep ly", &[Later]),
    ("ren", &[Later]),
    ("no", &[Later]),
    ("tui", &[Later]),
    ("mu", &[Later]),
    ("ve", &[Later]),
    ("peplum", &[Later]),
    ("duoi ca", &[Later]),
    ("hoa", &[Later]),
    ("hoa tiet", &[Later]),
    ("ke", &[Later]),
    ("cham bi", &[Later]),
    ("co so mi", &[Later]),
    ("ao so mi", &[Is(Kind::Top), Do(Wish::Opening(true)), Do(Wish::Stretch(0.0)), Later]),
    ("ao khoac", &[Later]),
    ("cho", &[Skip]),
    ("cho toi", &[Skip]),
];

/// Short words that mean something else with other marks ("đen" black, "đến" to). When the text is written with
/// marks, these only count in the spelling given here.
const EXACT: [(&str, &str); 27] = [
    ("den", "đen"), ("do", "đỏ"), ("cam", "cam"), ("be", "be"), ("no", "nơ"), ("ve", "ve"), ("ke", "kẻ"), ("mu", "mũ"), ("bo", "bó"),
    ("vang", "vàng"), ("tim", "tím"), ("ren", "ren"), ("xe", "xẻ"), ("nam", "nam"), ("nu", "nữ"), ("dam", "đầm"), ("hong", "hồng"),
    ("lua", "lụa"), ("ni", "nỉ"), ("beo", "bèo"), ("dui", "đũi"), ("om", "ôm"), ("tui", "túi"), ("cuc", "cúc"), ("ngan", "ngắn"),
    ("trang", "trắng"), ("top", "top"),
];

const FILLER: &[&str] = &[
    "mau", "co", "mot", "chiec", "cai", "kieu", "dang", "voi", "va", "cho", "toi", "minh", "em", "anh", "chi", "ban", "muon", "thich", "lam", "may", "thiet", "ke", "mac", "di", "de", "la", "nhe", "vai", "chat", "lieu", "phan", "than", "ta", "tay", "gau", "nguoi", "a", "an", "the", "with",
    "and", "in", "of", "for", "i", "want", "make", "me", "color", "colour", "fabric", "loai", "bang", "nay", "do", "thi", "se", "hoi", "rat", "cuc", "sieu", "that", "nhieu", "it", "chut", "nua", "hon", "slightly", "very",
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    pub kind: Option<Kind>,
    pub wishes: Vec<Wish>,
    pub colour: Option<&'static str>,
    pub cloth: Option<&'static str>,
    pub who: Option<&'static str>,
    /// Body measurements given in the text, in millimetres: height, bust, waist and hip.
    pub tape: Vec<(&'static str, f64)>,
    /// The person's own words that were understood, that the app cannot make yet, and that were not understood.
    pub heard: Vec<String>,
    pub later: Vec<String>,
    pub unheard: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Force {
    Less,
    Plain,
    More,
}

fn force(word: &str) -> Force {
    match word {
        "hoi" | "nhe" | "slightly" => Force::Less,
        "rat" | "cuc" | "sieu" | "that" | "very" | "nhieu" => Force::More,
        _ => Force::Plain,
    }
}

fn pushed(v: f64, f: Force) -> f64 {
    match f {
        Force::Plain => v,
        Force::Less => 50.0 + (v - 50.0) * 0.45,
        Force::More => v + (if v < 50.0 { 0.0 } else { 100.0 } - v) * 0.7,
    }
}

struct Token {
    own: String,
    plain: String,
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut own = String::new();
    let mut flush = |own: &mut String| {
        if !own.is_empty() {
            let plain = fold(own);
            out.push(Token { own: std::mem::take(own), plain });
        }
    };
    let chars: Vec<char> = text.chars().take(600).collect();
    for (i, c) in chars.iter().enumerate() {
        let decimal = matches!(c, '.' | ',') && i > 0 && chars[i - 1].is_ascii_digit() && chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(c) || decimal {
            own.push(if decimal { '.' } else { *c });
        } else {
            flush(&mut own);
        }
    }
    flush(&mut own);
    out
}

/// A length such as "95", "95cm", "1m6" or "1.6m", in millimetres. Plain numbers are centimetres.
fn millimetres(token: &str, next: Option<&str>) -> Option<(f64, usize)> {
    let split = token.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(token.len());
    let (number, unit) = token.split_at(split);
    let v: f64 = number.parse().ok()?;
    if let Some(rest) = unit.strip_prefix('m') {
        if unit == "mm" {
            return Some((v, 1));
        }
        if rest.is_empty() {
            return Some((v * 1000.0, 1));
        }
        let tail: f64 = rest.parse().ok()?;
        return Some((v * 1000.0 + tail * if rest.len() == 1 { 100.0 } else { 10.0 }, 1));
    }
    match (unit, next) {
        ("cm", _) => Some((v * 10.0, 1)),
        ("", Some("cm")) => Some((v * 10.0, 2)),
        ("", Some("m")) => Some((v * 1000.0, 2)),
        ("", _) => Some((v * 10.0, 1)),
        _ => None,
    }
}

const TAPES: [(&str, &str, f64, f64); 11] = [
    ("cao", "height", 1200.0, 2100.0),
    ("height", "height", 1200.0, 2100.0),
    ("nguc", "bust", 600.0, 1600.0),
    ("vong 1", "bust", 600.0, 1600.0),
    ("bust", "bust", 600.0, 1600.0),
    ("eo", "waist", 450.0, 1500.0),
    ("vong 2", "waist", 450.0, 1500.0),
    ("waist", "waist", 450.0, 1500.0),
    ("mong", "hip", 650.0, 1700.0),
    ("vong 3", "hip", 650.0, 1700.0),
    ("hip", "hip", 650.0, 1700.0),
];

/// Reads a description of a garment in Vietnamese, with or without marks, or in English.
pub fn read(text: &str) -> Reading {
    let words = tokens(text);
    let plain: Vec<&str> = words.iter().map(|t| t.plain.as_str()).collect();
    let mut out = Reading::default();
    let own = |a: usize, n: usize| words[a..a + n].iter().map(|t| t.own.as_str()).collect::<Vec<_>>().join(" ");
    let marked = words.iter().any(|t| t.own.to_lowercase() != t.plain) && !text.contains(|c| ('\u{300}'..='\u{36f}').contains(&c));
    let meant = |i: usize, n: usize| n > 1 || !marked || EXACT.iter().find(|x| x.0 == plain[i]).is_none_or(|x| x.1 == words[i].own.to_lowercase());
    let phrase_at = |i: usize| -> Option<(usize, &'static [Act])> {
        (1..=4usize.min(plain.len() - i)).rev().find_map(|n| {
            let joined = plain[i..i + n].join(" ");
            WORDS.iter().find(|w| w.0 == joined && meant(i, n)).map(|w| (n, w.1))
        })
    };
    let mut i = 0;
    while i < plain.len() {
        let mut taken = 0;
        for (name, key, low, high) in TAPES {
            let n = name.split(' ').count();
            if plain[i..].len() > n && plain[i..i + n].join(" ") == name {
                if let Some((mm, used)) = millimetres(plain[i + n], plain.get(i + n + 1).copied()) {
                    if (low..=high).contains(&mm) {
                        out.tape.push((key, mm));
                        taken = n + used;
                        break;
                    }
                }
            }
        }
        if taken == 0 && plain[i] == "dai" && i + 1 < plain.len() {
            if let Some((mm, used)) = millimetres(plain[i + 1], plain.get(i + 2).copied()) {
                if (200.0..=1700.0).contains(&mm) {
                    out.wishes.push(Wish::Length(mm));
                    taken = 1 + used;
                }
            }
        }
        if taken > 0 {
            out.heard.push(own(i, taken));
            i += taken;
            continue;
        }
        if plain[i] == "ao" && plain[i..].get(1..3) == Some(&["dai", "tay"][..]) {
            let about_sleeve = plain.get(i + 3).is_some_and(|w| WORDS.iter().any(|x| x.0 == format!("tay {w}")));
            if !about_sleeve && !out.kind.is_some_and(|k| k == Kind::AoDai) {
                out.kind = Some(Kind::Top);
                out.wishes.push(Wish::Set(Knob::Sleeve, 100.0));
                out.heard.push(own(i, 3));
                i += 3;
                continue;
            }
        }
        let Some((n, acts)) = phrase_at(i) else {
            if !FILLER.contains(&plain[i]) && plain[i].chars().any(char::is_alphabetic) {
                out.unheard.push(own(i, 1));
            }
            i += 1;
            continue;
        };
        let before = i.checked_sub(1).map_or(Force::Plain, |k| force(plain[k]));
        let after = plain.get(i + n).map_or(Force::Plain, |w| if matches!(*w, "nhe" | "nhieu") { force(w) } else { Force::Plain });
        let f = if before == Force::Plain { after } else { before };
        let mut known = false;
        for act in acts {
            match act {
                Is(k) => {
                    let sure = out.kind.is_none() || *k != Kind::Top;
                    if sure {
                        out.kind = Some(*k);
                    }
                    known = true;
                }
                Do(Wish::Set(k, v)) => {
                    out.wishes.push(Wish::Set(*k, pushed(*v, f)));
                    known = true;
                }
                Do(Wish::Shift(k, v)) => {
                    let much = [before, after].iter().find(|x| **x != Force::Plain).copied().unwrap_or(Force::Plain);
                    out.wishes.push(Wish::Shift(*k, v * if much == Force::Less { 0.5 } else if much == Force::More { 2.0 } else { 1.0 }));
                    known = true;
                }
                Do(w) => {
                    out.wishes.push(*w);
                    known = true;
                }
                Hem(m) => {
                    out.wishes.push(Wish::HemAt(HemMark(*m)));
                    known = true;
                }
                Colour(c) => {
                    out.colour = Some(c);
                    known = true;
                }
                Cloth(c, give) => {
                    out.cloth = Some(c);
                    out.wishes.push(Wish::Stretch(*give));
                    known = true;
                }
                Who(w) => {
                    out.who = Some(w);
                    known = true;
                }
                Later => out.later.push(own(i, n)),
                Skip => {}
            }
        }
        if known {
            out.heard.push(own(i, n));
        }
        i += n;
    }
    out
}

impl Reading {
    /// The design with these wishes applied, starting from `base` when the kind stays the same.
    pub fn apply(&self, base: &Design, b: &Body) -> Design {
        let kind = self.kind.unwrap_or(base.kind);
        let mut d = if kind == base.kind { base.clone() } else { Design::new(kind) };
        for w in &self.wishes {
            match w {
                Wish::Set(k, v) if kind.knobs().contains(k) => d.set(*k, *v),
                Wish::Shift(k, v) if kind.knobs().contains(k) => d.set(*k, d.get(*k) + v),
                Wish::Set(..) | Wish::Shift(..) => {}
                Wish::Neck(n) if kind.necks().contains(n) => d.neck = *n,
                Wish::Neck(_) => {}
                Wish::Opening(on) => d.opening = *on,
                Wish::Stretch(s) => d.stretch = *s,
                Wish::Length(mm) => d.set(Knob::Length, length_for(kind, b, *mm)),
                Wish::HemAt(m) => {
                    let top = if kind.has_bodice() { b.y_shoulder } else { b.y_waist };
                    d.set(Knob::Length, length_for(kind, b, top - m.0.y(b)));
                }
            }
        }
        for (k, v) in crate::KNOBS.map(|k| (k, d.get(k))) {
            d.set(k, v.round());
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cut;

    fn made(text: &str) -> (Reading, Design) {
        let r = read(text);
        let d = r.apply(&Design::new(Kind::Dress), &Body::default());
        (r, d)
    }

    #[test]
    fn marks_do_not_matter() {
        assert_eq!(fold("Áo Dài Đỏ, cổ thuyền"), "ao dai do, co thuyen");
        assert_eq!(fold("a\u{301}o da\u{300}i"), "ao dai");
        for (a, b) in [("áo dài đỏ cổ thuyền", "ao dai do co thuyen"), ("Đầm xoè, cổ V, không tay", "dam xoe co v khong tay")] {
            assert_eq!(made(a).1, made(b).1);
        }
    }

    #[test]
    fn a_vietnamese_description_becomes_that_garment() {
        let b = Body::default();
        let (r, d) = made("áo dài tay loe cổ tròn màu đỏ vải lụa");
        assert_eq!((d.kind, d.neck, r.colour, r.cloth), (Kind::AoDai, Neck::Round, Some("#c62828"), Some("silk_charmeuse_crepe")));
        assert!(d.get(Knob::SleeveFlare) > 60.0);
        assert!(r.unheard.is_empty(), "{:?}", r.unheard);

        let (_, d) = made("chân váy bút chì dài qua gối");
        assert_eq!((d.kind, d.get(Knob::Flare)), (Kind::Skirt, 0.0));
        assert!(cut(&d, &b).y_hem < b.y_knee);

        let (_, d) = made("đầm ngắn trên gối, xoè nhẹ, cổ vuông, sát nách");
        assert_eq!((d.kind, d.neck, d.get(Knob::Sleeve)), (Kind::Dress, Neck::Square, 0.0));
        assert!(d.get(Knob::Flare) > 50.0 && d.get(Knob::Flare) < 70.0);
        assert!(cut(&d, &b).y_hem > b.y_knee);
    }

    #[test]
    fn a_long_sleeved_top_is_not_an_ao_dai() {
        let (_, d) = made("áo dài tay màu trắng");
        assert_eq!((d.kind, d.get(Knob::Sleeve)), (Kind::Top, 100.0));
        assert_eq!(made("áo tay dài").1.kind, Kind::Top);
        assert_eq!(made("áo dài tay ngắn").1.kind, Kind::AoDai);
    }

    #[test]
    fn numbers_are_lengths_and_measurements() {
        let b = Body::default();
        let (_, d) = made("đầm dài 95cm");
        let c = cut(&d, &b);
        assert!((b.y_shoulder - c.y_hem - 950.0).abs() < 8.0, "{}", b.y_shoulder - c.y_hem);
        let r = read("cao 1m6, ngực 85, eo 66 cm, vòng 3 92");
        assert_eq!(r.tape, vec![("height", 1600.0), ("bust", 850.0), ("waist", 660.0), ("hip", 920.0)]);
        assert_eq!(read("cao 1m58").tape, vec![("height", 1580.0)]);
        assert_eq!(read("cao 1.62m").tape, vec![("height", 1620.0)]);
    }

    #[test]
    fn strong_and_soft_words_change_how_much() {
        let fit = |t: &str| made(t).1.get(Knob::Fit);
        assert!(fit("đầm rất rộng") > fit("đầm rộng"));
        assert!(fit("đầm hơi rộng") < fit("đầm rộng"));
        assert!(fit("đầm hơi ôm") > fit("đầm ôm"));
    }

    #[test]
    fn more_and_less_start_from_the_garment_on_screen() {
        let b = Body::default();
        let now = Design::new(Kind::Skirt).with(Knob::Length, 40.0).with(Knob::Flare, 20.0);
        let next = read("dài hơn, xoè hơn nhiều").apply(&now, &b);
        assert_eq!((next.kind, next.get(Knob::Length), next.get(Knob::Flare)), (Kind::Skirt, 58.0, 70.0));
        assert_eq!(next.get(Knob::Fit), now.get(Knob::Fit));
        assert_eq!(read("áo thun").apply(&now, &b).get(Knob::Sleeve), 30.0);
    }

    #[test]
    fn what_cannot_be_made_or_read_is_said() {
        let (r, _) = made("đầm tay phồng có bèo kiểu zzyzx");
        assert_eq!(r.later, vec!["tay phồng", "bèo"]);
        assert_eq!(r.unheard, vec!["zzyzx"]);
        assert_eq!(read("").wishes, vec![]);
    }

    #[test]
    fn marks_tell_words_apart_when_they_are_written() {
        assert_eq!(read("đầm dài đến mắt cá").colour, None);
        assert_eq!(read("đầm đen dài đến mắt cá").colour, Some("#1c1c1e"));
        assert_eq!(read("dam den").colour, Some("#1c1c1e"));
        assert_eq!(read("đầm do mẹ may").colour, None);
    }

    #[test]
    fn english_works_too() {
        let (r, d) = made("red sleeveless a-line dress, knee length, v-neck");
        assert_eq!((d.kind, d.neck, d.get(Knob::Sleeve), r.colour), (Kind::Dress, Neck::V, 0.0, Some("#c62828")));
        assert!(r.unheard.is_empty(), "{:?}", r.unheard);
    }
}
