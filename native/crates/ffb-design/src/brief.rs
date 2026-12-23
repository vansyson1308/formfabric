use std::sync::LazyLock;

use crate::cut::length_for;
use crate::spell::Spelt;
use crate::{Body, Design, Front, Kind, Knob, Neck};

/// A height on the body that a hem can reach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mark {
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
    /// More or less of a knob than the garment on screen has.
    Shift(Knob, f64),
    Neck(Neck),
    Opening(bool),
    Stretch(f64),
    /// Finished length in millimetres.
    Length(f64),
    /// Longer or shorter by this many millimetres.
    LengthBy(f64),
    HemAt(Mark),
    /// "Ngắn" with nothing to measure by: short for this kind of garment.
    Brief,
    Zip,
    Buttons,
    /// A waist held by an elastic, and legs that end in ribbed cuffs.
    Elastic,
    Ankles,
    /// A skirt laid in pleats or one in tiers: each is a garment of its own.
    Pleats,
    Tiers,
    Pockets,
}

impl Wish {
    /// The garment that a wish turns this kind into, or none when it has no place there.
    fn makes(self, kind: Kind, loosely: bool) -> Option<Kind> {
        // "Váy" alone may be a dress or a skirt, a dress that is called by its own name stays one.
        let skirt = kind.is_skirt() || loosely && kind == Kind::Dress;
        match self {
            Wish::Elastic if matches!(kind, Kind::Trousers | Kind::Joggers) => Some(kind),
            Wish::Ankles if matches!(kind, Kind::Trousers | Kind::Joggers) => Some(Kind::Joggers),
            Wish::Pleats if skirt => Some(Kind::Pleated),
            Wish::Tiers if skirt => Some(Kind::Tiered),
            Wish::Pockets if matches!(kind, Kind::Shirt | Kind::BaBa | Kind::Hoodie) => Some(kind),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    Is(Kind),
    /// "Áo" and "váy" also name a part of whatever is on screen.
    Loosely(Kind),
    Do(Wish),
    /// "Long" or "short" alone: counts only when nothing says how long.
    Long,
    Short,
    Colour(&'static str),
    Cloth(&'static str, f64),
    Who(&'static str),
    Later,
    Nothing,
}

use Act::{Cloth, Colour, Do, Is, Later, Long, Loosely, Nothing, Short, Who};

const fn set(k: Knob, v: f64) -> Act {
    Do(Wish::Set(k, v))
}

const fn neck(n: Neck) -> Act {
    Do(Wish::Neck(n))
}

const fn hem(m: Mark) -> Act {
    Do(Wish::HemAt(m))
}

const JERSEY: Act = Cloth("cotton_jersey_knit", 0.25);
const POPLIN: Act = Cloth("cotton_poplin_shirting", 0.0);
const DENIM: Act = Cloth("denim_heavy_finished", 0.0);
const LINEN: Act = Cloth("linen", 0.0);
const SILK: Act = Cloth("silk_charmeuse_crepe", 0.0);
const CHIFFON: Act = Cloth("chiffon_georgette", 0.0);
const ZIP: Act = Do(Wish::Opening(true));

/// What people say, in its proper spelling, with what it means. Phrases that mean the same share a line, split by
/// "|". The longest phrase that fits wins.
const WORDS: &[(&str, &[Act])] = &[
    ("áo dài", &[Is(Kind::AoDai)]),
    ("áo dài cách tân", &[Is(Kind::AoDai), hem(Mark::BelowKnee), neck(Neck::Round)]),
    ("đầm|váy đầm|áo đầm|đầm váy|váy liền|váy liền thân|dress", &[Is(Kind::Dress)]),
    ("váy", &[Loosely(Kind::Dress)]),
    ("chân váy|skirt", &[Is(Kind::Skirt)]),
    ("bút chì|pencil", &[set(Knob::Flare, 0.0), set(Knob::Fit, 15.0)]),
    ("quần|trousers|pants", &[Is(Kind::Trousers)]),
    ("quần đùi|quần short|quần shorts|quần soóc|quần sóc|quần cộc|shorts", &[Is(Kind::Trousers), hem(Mark::MidThigh)]),
    ("quần lửng", &[Is(Kind::Trousers), hem(Mark::BelowKnee)]),
    ("ống rộng|wide leg|wide legs|loose legs", &[set(Knob::Flare, 75.0)]),
    ("ống loe", &[set(Knob::Flare, 90.0)]),
    ("ống suông", &[set(Knob::Flare, 45.0)]),
    ("ống đứng", &[set(Knob::Flare, 30.0)]),
    ("ống ôm|ống bó|ống côn", &[set(Knob::Flare, 0.0)]),
    ("áo", &[Loosely(Kind::Top)]),
    ("top", &[Is(Kind::Top)]),
    ("áo thun|áo phông|t shirt|tshirt", &[Is(Kind::Top), JERSEY]),
    ("áo kiểu|blouse", &[Is(Kind::Top), Do(Wish::Stretch(0.0))]),
    ("áo sơ mi|sơ mi|shirt|button up shirt|button down shirt", &[Is(Kind::Shirt)]),
    ("áo bà ba|bà ba|đồ bà ba", &[Is(Kind::BaBa)]),
    ("áo hoodie|hoodie|hoodies|áo nỉ có mũ|áo có mũ|áo trùm đầu", &[Is(Kind::Hoodie)]),
    ("áo khoác|áo gió|áo khoác gió|jacket|bomber|áo bomber|áo khoác bomber", &[Is(Kind::Jacket)]),
    ("áo hoodie khoá kéo|hoodie khoá kéo|áo hoodie có khoá|hoodie có khoá|áo hoodie có khoá kéo|hoodie có khoá kéo|zip hoodie|zip up hoodie", &[Is(Kind::Jacket), neck(Neck::Hood)]),
    ("áo khoác da|áo da|leather jacket", &[Is(Kind::Jacket), Cloth("leather_garment", 0.0)]),
    ("áo khoác có mũ|áo gió có mũ|áo khoác hoodie", &[Is(Kind::Jacket), neck(Neck::Hood)]),
    ("áo gi lê|gi lê|ghi lê|áo ghi lê|gile|áo gile|waistcoat", &[Is(Kind::Vest)]),
    ("jumpsuit|đồ liền thân|bộ liền thân|áo liền quần|quần liền áo|đồ bay", &[Is(Kind::Jumpsuit)]),
    ("áo hai dây|áo 2 dây|áo dây|camisole", &[Is(Kind::Top), neck(Neck::Straps), Do(Wish::Stretch(0.0)), ZIP]),
    ("đầm hai dây|váy hai dây|đầm 2 dây|váy 2 dây|slip dress", &[Is(Kind::Dress), neck(Neck::Straps)]),
    ("chân váy xếp ly|váy xếp ly|chân váy xếp li|váy xếp li|chân váy ly|váy tennis|chân váy tennis|pleated skirt", &[Is(Kind::Pleated)]),
    ("chân váy tầng|váy tầng|chân váy xếp tầng|váy xếp tầng|chân váy bèo|tiered skirt", &[Is(Kind::Tiered)]),
    ("quần lưng thun|quần lưng chun|quần cạp chun|quần cạp thun|quần ngủ|quần pyjama", &[Is(Kind::Trousers), Do(Wish::Elastic)]),
    ("quần jogger|jogger|joggers|quần thể thao|quần nỉ|quần bo ống|sweatpants", &[Is(Kind::Joggers)]),
    ("đầm sơ mi|váy sơ mi|shirt dress", &[Is(Kind::Dress), neck(Neck::Shirt)]),
    ("áo croptop|croptop|crop top|áo lửng", &[Is(Kind::Top), hem(Mark::Waist)]),
    ("áo ba lỗ", &[Is(Kind::Top), set(Knob::Sleeve, 0.0)]),
    ("dài tay|tay dài|long sleeve|long sleeves|long sleeved", &[set(Knob::Sleeve, 100.0)]),
    ("tay lỡ|tay lửng", &[set(Knob::Sleeve, 62.0)]),
    ("tay ngắn|ngắn tay|cộc tay|tay cộc|short sleeve|short sleeves|short sleeved", &[set(Knob::Sleeve, 30.0)]),
    ("tay con", &[set(Knob::Sleeve, 12.0)]),
    ("không tay|sát nách|sleeveless|no sleeves", &[set(Knob::Sleeve, 0.0)]),
    ("tay loe|flared sleeves", &[set(Knob::SleeveFlare, 75.0)]),
    ("tay rộng", &[set(Knob::SleeveFlare, 60.0)]),
    ("tay ôm|tay bó", &[set(Knob::SleeveFlare, 0.0)]),
    ("cổ tròn|round neck", &[neck(Neck::Round)]),
    ("cổ tim|cổ v|cổ chữ v|v neck", &[neck(Neck::V)]),
    ("cổ thuyền|boat neck", &[neck(Neck::Boat)]),
    ("cổ vuông|square neck", &[neck(Neck::Square)]),
    ("cổ tàu|cổ trụ|cổ đứng|cổ cao|stand collar", &[neck(Neck::Stand)]),
    ("cổ sơ mi|cổ bẻ|cổ đức|cổ áo sơ mi|shirt collar", &[neck(Neck::Shirt)]),
    ("có mũ|mũ trùm|mũ trùm đầu|có nón|hood|hooded|with a hood", &[neck(Neck::Hood)]),
    ("hai dây|2 dây|dây mảnh|thin straps|spaghetti straps", &[neck(Neck::Straps)]),
    ("cổ sâu|cổ khoét sâu|khoét sâu|deep neck", &[set(Knob::NeckDepth, 75.0)]),
    ("cổ v sâu|cổ chữ v sâu|cổ tim sâu", &[neck(Neck::V), set(Knob::NeckDepth, 75.0)]),
    ("cổ kín|kín đáo", &[set(Knob::NeckDepth, 5.0)]),
    ("cổ rộng", &[set(Knob::NeckDepth, 65.0)]),
    ("ôm|ôm dáng|ôm body|fitted", &[set(Knob::Fit, 12.0), set(Knob::Waist, 85.0)]),
    ("ôm sát|body|bó|bó sát", &[set(Knob::Fit, 4.0), set(Knob::Waist, 92.0)]),
    ("slim", &[set(Knob::Fit, 12.0), set(Knob::Waist, 80.0)]),
    ("chật|tight", &[set(Knob::Fit, 8.0)]),
    ("vừa vặn|vừa người", &[set(Knob::Fit, 40.0)]),
    ("rộng|rộng rãi|loose", &[set(Knob::Fit, 80.0)]),
    ("form rộng|thụng", &[set(Knob::Fit, 86.0), set(Knob::Waist, 0.0)]),
    ("oversize|oversized", &[set(Knob::Fit, 92.0), set(Knob::Waist, 0.0)]),
    ("suông|dáng suông", &[set(Knob::Fit, 55.0), set(Knob::Waist, 0.0), set(Knob::Flare, 12.0)]),
    ("chiết eo|thắt eo", &[set(Knob::Waist, 92.0)]),
    ("có eo", &[set(Knob::Waist, 80.0)]),
    ("xoè|flared", &[set(Knob::Flare, 75.0)]),
    ("xoè tròn", &[set(Knob::Flare, 100.0)]),
    ("xoè rộng", &[set(Knob::Flare, 95.0)]),
    ("chữ a|dáng a|a line", &[set(Knob::Flare, 42.0)]),
    ("xẻ|xẻ tà|side slit|side slits", &[set(Knob::Slit, 48.0)]),
    ("xẻ đùi|xẻ cao", &[set(Knob::Slit, 72.0)]),
    ("dài|long", &[Long]),
    ("ngắn|short", &[Short]),
    ("mini", &[hem(Mark::MidThigh)]),
    ("đùi|giữa đùi", &[hem(Mark::MidThigh)]),
    ("trên gối|trên đầu gối|above the knee|above knee", &[hem(Mark::AboveKnee)]),
    ("gối|đầu gối|knee length|knee", &[hem(Mark::Knee)]),
    ("qua gối|quá gối|dưới gối|qua đầu gối|quá đầu gối|dưới đầu gối|below the knee|below knee", &[hem(Mark::BelowKnee)]),
    ("midi|bắp chân", &[hem(Mark::Calf)]),
    ("maxi|mắt cá|mắt cá chân|ankle", &[hem(Mark::Ankle)]),
    ("gót|chấm gót|chấm đất|chạm đất|floor length", &[hem(Mark::Floor)]),
    ("hông|ngang hông|mông|ngang mông", &[hem(Mark::Hip)]),
    ("ngang eo", &[hem(Mark::Waist)]),
    ("khoá kéo|khoá|dây kéo|zip", &[Do(Wish::Zip)]),
    ("cài nút|cài cúc|nút|cúc|buttons", &[Do(Wish::Buttons)]),
    ("chui đầu", &[Do(Wish::Opening(false))]),
    ("vải thun|thun|jersey", &[JERSEY]),
    ("thun lạnh", &[Cloth("spandex_stretch_jersey", 0.5)]),
    ("nỉ|fleece", &[Cloth("fleece", 0.15)]),
    ("cotton|kate|vải kate", &[POPLIN]),
    ("kaki", &[Cloth("cotton_twill", 0.0)]),
    ("jean|jeans|vải bò|denim", &[DENIM]),
    ("quần bò|quần jean|quần jeans", &[Is(Kind::Trousers), DENIM]),
    ("đũi|linen|vải lanh", &[LINEN]),
    ("lụa|silk|satin|phi bóng", &[SILK]),
    ("voan|chiffon", &[CHIFFON]),
    ("taffeta", &[Cloth("polyester_taffeta", 0.0)]),
    ("vải da|leather", &[Cloth("leather_garment", 0.0)]),
    ("đỏ|red", &[Colour("#c62828")]),
    ("đỏ đô|đỏ mận", &[Colour("#8e1b2e")]),
    ("hồng|pink", &[Colour("#ec8fb0")]),
    ("cam|orange", &[Colour("#ef7c2a")]),
    ("vàng|yellow", &[Colour("#f2c230")]),
    ("xanh|xanh dương|xanh biển|xanh nước biển|blue", &[Colour("#2f6fb7")]),
    ("xanh lá|xanh lá cây|green", &[Colour("#2e8b57")]),
    ("xanh ngọc", &[Colour("#2aa198")]),
    ("xanh da trời|sky blue", &[Colour("#7db7e8")]),
    ("xanh than|tím than|xanh đen|navy", &[Colour("#1f2f56")]),
    ("tím|purple", &[Colour("#7a4fa3")]),
    ("nâu|brown", &[Colour("#7b5237")]),
    ("be|beige", &[Colour("#d9c7a7")]),
    ("kem|cream", &[Colour("#f1e6cf")]),
    ("trắng|white", &[Colour("#f7f7f5")]),
    ("đen|black", &[Colour("#1c1c1e")]),
    ("xám|ghi|grey|gray", &[Colour("#8a8d91")]),
    ("nam|nam giới|đàn ông|cho nam|men", &[Who("men")]),
    ("nữ|nữ giới|phụ nữ|women", &[Who("women")]),
    ("việt nam|miền nam", &[Nothing]),
    ("tay phồng|tay bồng|puff sleeves", &[Later]),
    ("trễ vai|lệch vai|hở vai|hở lưng|cúp ngực", &[Later]),
    ("lưng thun|lưng chun|cạp thun|cạp chun|elastic waist", &[Do(Wish::Elastic)]),
    ("bo ống|ribbed cuffs", &[Do(Wish::Ankles)]),
    ("xếp ly|xếp li|ly|pleated|pleats", &[Do(Wish::Pleats)]),
    ("xếp tầng|tầng|tiered", &[Do(Wish::Tiers)]),
    ("ly nhỏ|ly nhuyễn", &[Do(Wish::Pleats), set(Knob::Flare, 0.0)]),
    ("ly to|ly lớn", &[Do(Wish::Pleats), set(Knob::Flare, 100.0)]),
    ("túi|có túi|túi ngực|có túi ngực|pocket|pockets|with pockets", &[Do(Wish::Pockets)]),
    ("bèo|nhún|ren|nơ|mũ|peplum|đuôi cá|đai|thắt lưng|thêu", &[Later]),
    ("hoa|hoa tiết|hoạ tiết|kẻ|kẻ sọc|chấm bi|ca rô", &[Later]),
    ("đồ bộ|áo vest|vest|blazer|áo blazer|đồ bơi|đồ ngủ|yếm", &[Later]),
];

const FILLER: &str = "màu có một chiếc cái bộ kiểu dáng loại với và cho tôi mình em anh chị bạn cô muốn thích làm may thiết kế mặc đi để là vải chất liệu phần thân tà gấu người bằng này đó thì sẽ hơi rất cực siêu thật nhẹ nhiều chút tí nữa hơn thêm lại ra bớt nhé nha ạ ơi giúp xin hãy số đo cao vòng khoảng chừng tầm đến tới ngang trên dưới từ cỡ như đẹp xinh sang nhìn không phải cần quá được cổ tay ống eo lưng thôi mà nhưng kèm cùng a an the with and in of for i want would like make me please color colour fabric slightly very more less not no without it is to at my this that length neck";

struct Entry {
    words: Vec<Spelt>,
    acts: &'static [Act],
}

static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| WORDS.iter().flat_map(|(all, acts)| all.split('|').map(|p| Entry { words: p.split(' ').map(Spelt::new).collect(), acts })).collect());
static FILLERS: LazyLock<Vec<Spelt>> = LazyLock::new(|| FILLER.split(' ').map(Spelt::new).collect());

/// A wish with the words that asked for it, or that asked for none of it.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    wish: Wish,
    own: String,
    refused: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    pub kind: Option<Kind>,
    /// The kind came from "áo" or "váy" alone, which also name a part of the garment on screen.
    pub loosely: bool,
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
    asked: Vec<Asked>,
    /// The text was longer than what is read.
    pub cut_short: bool,
}

/// Colours to choose from, as (sRGB, English, Vietnamese); a sentence that names one gives the same colour.
pub const COLOURS: [(&str, &str, &str); 14] = [
    ("#c62828", "red", "đỏ"),
    ("#ec8fb0", "pink", "hồng"),
    ("#ef7c2a", "orange", "cam"),
    ("#f2c230", "yellow", "vàng"),
    ("#2e8b57", "green", "xanh lá"),
    ("#7db7e8", "sky blue", "xanh da trời"),
    ("#2f6fb7", "blue", "xanh dương"),
    ("#1f2f56", "navy", "xanh than"),
    ("#7a4fa3", "purple", "tím"),
    ("#7b5237", "brown", "nâu"),
    ("#d9c7a7", "beige", "be"),
    ("#f7f7f5", "white", "trắng"),
    ("#8a8d91", "grey", "xám"),
    ("#1c1c1e", "black", "đen"),
];

const LIMIT: usize = 600;

struct Token {
    own: String,
    spelt: Spelt,
}

struct Text {
    tokens: Vec<Token>,
    marked: bool,
}

impl Text {
    fn new(text: &str) -> Text {
        let mut tokens: Vec<Token> = Vec::new();
        let mut own = String::new();
        let chars: Vec<char> = text.chars().take(LIMIT).collect();
        for i in 0..=chars.len() {
            let c = chars.get(i).copied().unwrap_or(' ');
            let decimal = matches!(c, '.' | ',') && i > 0 && chars[i - 1].is_ascii_digit() && chars.get(i + 1).is_some_and(char::is_ascii_digit);
            if c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(&c) || decimal {
                own.push(if decimal { '.' } else { c });
            } else if !own.is_empty() {
                let spelt = Spelt::new(&own);
                tokens.push(Token { own: std::mem::take(&mut own), spelt });
            }
        }
        let marked = tokens.iter().any(|t| t.spelt.marked());
        Text { tokens, marked }
    }

    fn len(&self) -> usize {
        self.tokens.len()
    }

    fn own(&self, from: usize, to: usize) -> String {
        self.tokens[from..to].iter().map(|t| t.own.as_str()).collect::<Vec<_>>().join(" ")
    }

    fn is(&self, i: usize, words: &str) -> bool {
        self.tokens.get(i).is_some_and(|t| words.split(' ').any(|w| t.spelt.is(&Spelt::new(w), self.marked)))
    }

    fn plain(&self, i: usize) -> Option<&str> {
        self.tokens.get(i).map(|t| t.spelt.plain.as_str())
    }

    fn phrase(&self, i: usize) -> Option<(usize, &'static [Act])> {
        ENTRIES
            .iter()
            .filter(|e| i + e.words.len() <= self.len() && e.words.iter().zip(&self.tokens[i..]).all(|(w, t)| t.spelt.is(w, self.marked)))
            .max_by_key(|e| e.words.len())
            .map(|e| (e.words.len(), e.acts))
    }

    /// Drops the garment's name after one of its parts, so "cổ áo sâu" reads as "cổ sâu" and "gấu váy" as a part.
    fn without_part_owners(mut self) -> Text {
        let mut i = 0;
        while i + 1 < self.len() {
            if self.is(i, "cổ tay gấu tà thân vạt eo ống lưng cửa") && self.is(i + 1, "áo váy đầm quần") && !(self.is(i + 1, "áo") && self.is(i + 2, "dài thun") && self.is(i, "thân")) {
                let gone = self.tokens.remove(i + 1);
                self.tokens[i].own = format!("{} {}", self.tokens[i].own, gone.own);
            }
            i += 1;
        }
        self
    }

    /// A length such as "95", "95cm", "1m6", "1 mét 2" or "1.6m" at a word, in millimetres, with the words it takes.
    /// Plain numbers are centimetres.
    fn length(&self, i: usize) -> Option<(f64, usize)> {
        let word = self.plain(i)?;
        let split = word.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(word.len());
        let (number, unit) = word.split_at(split);
        let v: f64 = number.parse().ok()?;
        let tail = |s: &str| -> Option<f64> { (s.len() <= 2 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<f64>().ok()).flatten().map(|t| t * if s.len() == 1 { 100.0 } else { 10.0 }) };
        match unit {
            "mm" => return Some((v, 1)),
            "cm" | "phan" => return Some((v * 10.0, 1)),
            "m" => return Some(match self.plain(i + 1).and_then(tail) {
                Some(t) => (v * 1000.0 + t, 2),
                None => (v * 1000.0, 1),
            }),
            "" => {}
            _ => return unit.strip_prefix('m').and_then(tail).map(|t| (v * 1000.0 + t, 1)),
        }
        match self.plain(i + 1) {
            Some("cm" | "phan") => Some((v * 10.0, 2)),
            Some("m" | "met") => Some(match self.plain(i + 2).and_then(tail) {
                Some(t) => (v * 1000.0 + t, 3),
                None => (v * 1000.0, 2),
            }),
            _ => Some((v * 10.0, 1)),
        }
    }
}

const TAPES: [(&str, &str, f64, f64); 12] = [
    ("cao", "height", 1200.0, 2100.0),
    ("height", "height", 1200.0, 2100.0),
    ("ngực", "bust", 600.0, 1600.0),
    ("vòng 1", "bust", 600.0, 1600.0),
    ("bust", "bust", 600.0, 1600.0),
    ("eo", "waist", 450.0, 1500.0),
    ("vòng 2", "waist", 450.0, 1500.0),
    ("waist", "waist", 450.0, 1500.0),
    ("mông", "hip", 650.0, 1700.0),
    ("hông", "hip", 650.0, 1700.0),
    ("vòng 3", "hip", 650.0, 1700.0),
    ("hip", "hip", 650.0, 1700.0),
];

/// Body measurements at a word: "ngực 85", "cao 1m6" or the three girths together, "85-65-90".
fn tape(t: &Text, i: usize) -> Option<(Vec<(&'static str, f64)>, usize)> {
    for (name, key, low, high) in TAPES {
        let words: Vec<&str> = name.split(' ').collect();
        if (0..words.len()).all(|k| t.is(i + k, words[k])) {
            let at = i + words.len() + usize::from(t.is(i + words.len(), "là khoảng tầm"));
            if let Some((mm, used)) = t.length(at) {
                if (low..=high).contains(&mm) {
                    return Some((vec![(key, mm)], at + used - i));
                }
            }
        }
    }
    let whole = |k: usize| t.plain(k).filter(|w| w.bytes().all(|b| b.is_ascii_digit())).and_then(|w| w.parse::<f64>().ok()).map(|v| v * 10.0);
    let (a, b, c) = (whole(i)?, whole(i + 1)?, whole(i + 2)?);
    ((600.0..=1600.0).contains(&a) && (450.0..=1500.0).contains(&b) && (650.0..=1700.0).contains(&c)).then(|| (vec![("bust", a), ("waist", b), ("hip", c)], 3))
}

#[derive(Clone, Copy, PartialEq)]
enum Force {
    Less,
    Plain,
    More,
}

fn pushed(v: f64, f: Force) -> f64 {
    match f {
        Force::Plain => v,
        Force::Less => 50.0 + (v - 50.0) * 0.45,
        Force::More => v + (if v < 50.0 { 0.0 } else { 100.0 } - v) * 0.7,
    }
}

/// How the words round a phrase turn it.
#[derive(Clone, Copy, PartialEq)]
enum Turn {
    /// As said: "ôm".
    As,
    /// More of it than now: "ôm hơn", "dài ra".
    More,
    /// Less of it than now: "bớt ôm", "rộng quá", "ít xoè hơn".
    Less,
    /// Not it: "không ôm".
    Not,
}

fn turn(t: &Text, i: usize, n: usize) -> (Turn, usize) {
    let mut k = i;
    while k > 0 && i - k < 2 && t.is(k - 1, "cần phải quá có hề được bị muốn mặc") {
        k -= 1;
    }
    let no = k > 0 && t.is(k - 1, "không đừng chẳng khỏi not no without");
    if no {
        return (Turn::Not, 0);
    }
    let after = i + n;
    let hedge = usize::from(t.is(after, "đi"));
    if i > 0 && t.is(i - 1, "bớt giảm ít less") {
        return (Turn::Less, usize::from(t.is(after, "hơn lại")));
    }
    if t.is(after + hedge, "hơn thêm ra lại more") {
        return (Turn::More, hedge + 1);
    }
    let runs_on = t.is(after, "quá") && t.phrase(after).is_some();
    if (t.is(after, "quá") && !runs_on) || (i > 0 && t.is(i - 1, "quá too") && (t.marked || !t.is(i - 1, "qua"))) {
        return (Turn::Less, usize::from(t.is(after, "quá")));
    }
    if i > 0 && t.is(i - 1, "more") {
        return (Turn::More, 0);
    }
    (Turn::As, 0)
}

const STEP: f64 = 20.0;

fn force(t: &Text, i: usize, n: usize, last: usize) -> Force {
    if i > 0 && t.is(i - 1, "hơi slightly") {
        Force::Less
    } else if i > 0 && t.is(i - 1, "rất cực siêu thật very") {
        Force::More
    } else if t.is(i + n, "nhẹ") && (t.marked || i + n < last) {
        Force::Less
    } else if t.is(last.min(i + n), "nhiều") || t.is(i + n + 1, "nhiều") && t.is(i + n, "hơn") {
        Force::More
    } else {
        Force::Plain
    }
}

/// Reads a description of a garment in Vietnamese, with or without marks, or in English.
pub fn read(text: &str) -> Reading {
    let t = Text::new(text).without_part_owners();
    let mut out = Reading { cut_short: text.chars().count() > LIMIT, ..Reading::default() };
    let last = t.len().saturating_sub(1);
    let mut bare: Option<Wish> = None;
    let mut firm: Option<Kind> = None;
    let mut i = 0;
    while i < t.len() {
        if let Some((found, used)) = tape(&t, i) {
            out.tape.extend(found);
            out.heard.push(t.own(i, i + used));
            i += used;
            continue;
        }
        if let Some((wishes, used)) = lengths(&t, i) {
            out.wishes.extend(wishes);
            out.heard.push(t.own(i, i + used));
            i += used;
            continue;
        }
        let split = splits_ao_dai(&t, i, out.kind);
        let measured = t.phrase(i).is_some_and(|(n, _)| (1..n).any(|k| tape(&t, i + k).is_some()));
        let found = if measured {
            None
        } else if split {
            Some((1, &[Loosely(Kind::Top)] as &[Act]))
        } else {
            t.phrase(i)
        };
        let Some((n, acts)) = found else {
            let word = &t.tokens[i];
            if !FILLERS.iter().any(|f| word.spelt.is(f, t.marked)) {
                out.unheard.push(word.own.clone());
            }
            i += 1;
            continue;
        };
        if let Some(Is(k) | Loosely(k)) = acts.first() {
            let loose = matches!(acts[0], Loosely(_));
            let same = firm.is_none_or(|f| f == *k) || (loose && firm.is_some_and(|f| f.has_bodice() || *k == Kind::Dress && f == Kind::Skirt));
            let refined = out.loosely && !loose && (k.has_bodice() || out.kind == Some(Kind::Dress));
            if !same && !refined {
                let from = if i > 0 && t.is(i - 1, "với và cùng kèm") { i - 1 } else { i };
                out.later.push(t.own(from, t.len()));
                break;
            }
        }
        let (way, more) = turn(&t, i, n);
        let f = force(&t, i, n, last);
        let mut known = false;
        for act in acts {
            known |= !matches!(act, Later | Nothing);
            match act {
                Is(k) if way != Turn::Not => {
                    out.kind = Some(*k);
                    out.loosely = false;
                    firm = Some(*k);
                }
                Loosely(k) if way != Turn::Not && firm.is_none() => {
                    out.kind = Some(*k);
                    out.loosely = true;
                    firm = Some(*k);
                }
                Long | Short => {
                    let long = matches!(act, Long) == matches!(way, Turn::As | Turn::More);
                    if way == Turn::As {
                        bare = Some(if long { Wish::HemAt(Mark::Ankle) } else { Wish::Brief });
                    } else {
                        out.wishes.push(Wish::Shift(Knob::Length, (if long { 18.0 } else { -18.0 }) * if f == Force::More { 2.0 } else { 1.0 }));
                    }
                }
                Do(w) => {
                    let wish = turned(*w, way, f);
                    out.wishes.extend(wish);
                    let refused = way == Turn::Not && matches!(w, Wish::Ankles | Wish::Pockets);
                    if refused {
                        out.asked.push(Asked { wish: *w, own: t.own(i.saturating_sub(1), i + n), refused });
                    } else {
                        out.asked.extend(wish.map(|wish| Asked { wish, own: t.own(i, i + n), refused }));
                    }
                }
                Colour(c) if way != Turn::Not => out.colour = Some(c),
                Cloth(c, give) if way != Turn::Not => {
                    out.cloth = Some(c);
                    out.wishes.push(Wish::Stretch(*give));
                }
                Who(w) if way != Turn::Not => out.who = Some(w),
                Later if way != Turn::Not => out.later.push(t.own(i, i + n)),
                _ => {}
            }
        }
        if known {
            let from = i - usize::from(way != Turn::As && i > 0 && t.is(i - 1, "bớt giảm ít quá không đừng less not no"));
            out.heard.push(t.own(from, (i + n + more).min(t.len())));
        }
        i += n + more;
    }
    if let Some(m) = bare {
        let said = out.wishes.iter().any(|w| matches!(w, Wish::HemAt(_) | Wish::Length(_) | Wish::LengthBy(_)));
        if !said {
            out.wishes.push(m);
        }
    }
    out
}

fn turned(w: Wish, way: Turn, f: Force) -> Option<Wish> {
    let step = STEP * match f {
        Force::Less => 0.5,
        Force::Plain => 1.0,
        Force::More => 2.0,
    };
    Some(match (w, way) {
        (Wish::Set(k, v), Turn::As) => Wish::Set(k, pushed(v, f)),
        (Wish::Set(k, v), Turn::More) => Wish::Shift(k, if v < 50.0 && k != Knob::Slit { -step } else { step }),
        (Wish::Set(Knob::Slit, _), Turn::Not) => Wish::Set(Knob::Slit, 0.0),
        (Wish::Set(k, v), _) => Wish::Shift(k, if v < 50.0 && k != Knob::Slit { step } else { -step }),
        (Wish::Opening(on), Turn::Not) => Wish::Opening(!on),
        (Wish::Zip | Wish::Buttons, Turn::Not) => Wish::Opening(false),
        (Wish::Brief, Turn::Not) => return None,
        (Wish::Neck(_) | Wish::Stretch(_) | Wish::Elastic | Wish::Ankles | Wish::Pleats | Wish::Tiers | Wish::Pockets, Turn::Not) => return None,
        (Wish::HemAt(m), Turn::Not | Turn::Less) => Wish::Shift(Knob::Length, if matches!(m, Mark::Waist | Mark::Hip | Mark::MidThigh | Mark::AboveKnee) { 18.0 } else { -18.0 }),
        (w, _) => w,
    })
}

/// "Áo dài" is a garment, but in "áo dài tay", "áo dài hơn", "áo dài ngang hông" and "áo dài 65cm" it is a top and
/// how long it is.
fn splits_ao_dai(t: &Text, i: usize, kind: Option<Kind>) -> bool {
    if !(t.is(i, "áo") && t.is(i + 1, "dài")) || kind == Some(Kind::AoDai) {
        return false;
    }
    if t.is(i + 2, "tay") {
        let about_sleeve = (3..=4).any(|n| i + 2 + n - 1 <= t.len() && t.phrase(i + 2).is_some_and(|p| p.0 >= n - 1));
        return !about_sleeve;
    }
    if t.is(i + 2, "hơn thêm ra quá") && !t.phrase(i + 2).is_some_and(|p| p.0 > 1) {
        return true;
    }
    let at = i + 2 + usize::from(t.is(i + 2, "đến tới ngang qua khoảng tầm chừng"));
    t.is(at, "hông mông eo đùi") || t.length(at).is_some_and(|l| l.0 < 850.0)
}

/// Lengths in numbers: "dài 95cm", "dài khoảng 1m1", "ngắn lại 5cm", "dài thêm 5 cm".
fn lengths(t: &Text, i: usize) -> Option<(Vec<Wish>, usize)> {
    let long = t.is(i, "dài long");
    if !long && !t.is(i, "ngắn short") {
        return None;
    }
    let mut k = i + 1;
    while t.is(k, "khoảng chừng tầm váy áo đầm quần thân là cỡ") {
        k += 1;
    }
    if let Some((mm, used)) = t.length(k) {
        return (long && (200.0..=1700.0).contains(&mm)).then(|| (vec![Wish::Length(mm)], k + used - i));
    }
    if t.is(k, "hơn thêm lại ra đi bớt") {
        while t.is(k, "hơn thêm lại ra đi bớt khoảng chừng tầm") {
            k += 1;
        }
        let (mm, used) = t.length(k)?;
        let less = !long || (i > 0 && t.is(i - 1, "bớt"));
        return (5.0..=600.0).contains(&mm).then(|| (vec![Wish::LengthBy(if less { -mm } else { mm })], k + used - i));
    }
    None
}

impl Reading {
    /// The design with these wishes applied. A garment that is named starts from its own defaults; "áo" and "váy"
    /// in a request for a change ("áo dài hơn") mean the garment on screen when it is one.
    pub fn apply(&self, base: &Design, b: &Body) -> Design {
        let change = self.wishes.iter().any(|w| matches!(w, Wish::Shift(..) | Wish::LengthBy(_)));
        let on_screen = match self.kind {
            None => true,
            Some(k) if k == base.kind => true,
            Some(Kind::Top) => self.loosely && change && base.kind.has_bodice(),
            Some(Kind::Dress) => self.loosely && change && base.kind == Kind::Skirt,
            Some(_) => false,
        };
        let mut d = if on_screen { base.clone() } else { Design::new(self.kind.unwrap_or(base.kind)) };
        for w in &self.wishes {
            if let Some(k) = w.makes(d.kind, self.loosely).filter(|k| *k != d.kind) {
                d = Design::new(k);
            }
        }
        let kind = d.kind;
        let top = if kind.has_bodice() { b.y_shoulder } else { b.y_waist };
        for w in &self.wishes {
            match w {
                Wish::Set(k, v) if kind.knobs().contains(k) => d.set(*k, *v),
                Wish::Shift(k, v) if kind.knobs().contains(k) => d.set(*k, d.get(*k) + v),
                Wish::Set(..) | Wish::Shift(..) => {}
                Wish::Neck(n) if kind.necks().contains(n) => {
                    d.neck = *n;
                    d.opening |= *n == Neck::Stand;
                }
                Wish::Neck(_) => {}
                Wish::Brief if kind.is_top() => d.set(Knob::Length, (d.get(Knob::Length) - 25.0).max(5.0)),
                Wish::Brief => d.set(Knob::Length, length_for(kind, b, top - Mark::MidThigh.y(b))),
                Wish::Zip | Wish::Buttons => d.opening = true,
                Wish::Elastic => d.opening = false,
                Wish::Ankles | Wish::Pleats | Wish::Tiers | Wish::Pockets => {}
                Wish::Opening(on) => d.opening = *on,
                Wish::Stretch(s) => d.stretch = *s,
                Wish::Length(mm) => d.set(Knob::Length, length_for(kind, b, *mm)),
                Wish::LengthBy(mm) => {
                    let now = top - crate::cut(&d, b).y_hem;
                    d.set(Knob::Length, length_for(kind, b, now + mm));
                }
                Wish::HemAt(m) => d.set(Knob::Length, length_for(kind, b, top - m.y(b))),
            }
        }
        let says = |knob: Knob| self.wishes.iter().any(|w| matches!(w, Wish::Set(k, _) | Wish::Shift(k, _) if *k == knob));
        if says(Knob::SleeveFlare) && !says(Knob::Sleeve) && kind.has_bodice() && d.get(Knob::Sleeve) < 5.0 {
            d.set(Knob::Sleeve, 65.0);
        }
        // Ribbed cuffs belong round an ankle or a calf; shorter ones are plain shorts on an elastic.
        let end = crate::cut(&d, b).y_hem;
        if kind == Kind::Joggers && end > b.y_knee {
            let mut plain = Design::new(Kind::Trousers);
            plain.opening = false;
            plain.stretch = d.stretch;
            plain.set(Knob::Fit, d.get(Knob::Fit));
            plain.set(Knob::Length, length_for(Kind::Trousers, b, top - end));
            d = plain;
        }
        for (k, v) in crate::KNOBS.map(|k| (k, d.get(k))) {
            d.set(k, v.round());
        }
        d
    }

    /// The person's words for what this design cannot have yet: pleats on a dress, a hood on a skirt, a zip in a shirt,
    /// or a shirt without its pocket.
    pub fn missing(&self, d: &Design) -> Vec<String> {
        let none = self.no_place_on(d.kind);
        let front = d.front();
        let lost = |a: &Asked| match a.wish {
            w if a.refused => w.makes(d.kind, false) == Some(d.kind),
            Wish::Zip => front != Front::Zip && !d.may_zip(),
            Wish::Buttons => front != Front::Buttons,
            w => none.contains(&w),
        };
        let mut out = self.later.clone();
        for a in &self.asked {
            // One word can ask for several things; it is lost when none of them has a place.
            if !out.contains(&a.own) && self.asked.iter().filter(|x| x.own == a.own).all(lost) {
                out.push(a.own.clone());
            }
        }
        out
    }

    /// Wishes that this kind of garment has no place for, such as a neck on a skirt.
    pub fn no_place_on(&self, kind: Kind) -> Vec<Wish> {
        self.wishes
            .iter()
            .copied()
            .filter(|w| match w {
                Wish::Set(k, v) => !kind.knobs().contains(k) && !(*k == Knob::Waist || *v == 0.0),
                Wish::Neck(n) => !kind.necks().contains(n),
                Wish::Elastic | Wish::Ankles | Wish::Pleats | Wish::Tiers | Wish::Pockets => w.makes(kind, false).is_none(),
                _ => false,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cut, fold};

    fn on(base: Kind, text: &str) -> Design {
        read(text).apply(&Design::new(base), &Body::default())
    }

    fn made(text: &str) -> (Reading, Design) {
        (read(text), on(Kind::Trousers, text))
    }

    #[test]
    fn every_colour_to_choose_from_can_be_said() {
        for (hex, en, vi) in COLOURS {
            for text in [format!("{en} dress"), format!("đầm {vi}")] {
                assert_eq!(read(&text).colour, Some(hex), "{text}");
            }
        }
    }

    #[test]
    fn marks_do_not_matter() {
        assert_eq!(fold("Áo Dài Đỏ, cổ thuyền"), "ao dai do, co thuyen");
        for (a, b) in [("áo dài đỏ cổ thuyền", "ao dai do co thuyen"), ("Đầm xoè, cổ V, không tay", "dam xoe co v khong tay"), ("đầm xoè", "đầm xòe"), ("a\u{301}o da\u{300}i đo\u{309}", "áo dài đỏ")] {
            assert_eq!(made(a).1, made(b).1, "{a}");
            assert_eq!(made(a).0.colour, made(b).0.colour, "{a}");
        }
    }

    #[test]
    fn flared_sleeves_asked_for_on_a_sleeveless_dress_come_with_the_sleeves() {
        assert_eq!(on(Kind::Dress, "đầm đỏ").get(Knob::Sleeve), 0.0);
        assert!(on(Kind::Dress, "tay loe").get(Knob::Sleeve) > 50.0);
        assert_eq!(on(Kind::Dress, "không tay").get(Knob::Sleeve), 0.0);
    }

    #[test]
    fn elastic_trousers_get_ribbed_cuffs_only_when_asked() {
        for (text, kind, elastic) in [
            ("quần lưng thun ống suông", Kind::Trousers, true),
            ("quần ngủ ống rộng", Kind::Trousers, true),
            ("quần đùi lưng thun", Kind::Trousers, true),
            ("quần lưng thun bo ống", Kind::Joggers, true),
            ("quần jogger xám", Kind::Joggers, true),
            ("quần thể thao ngắn", Kind::Trousers, true),
            ("quần tây đen", Kind::Trousers, false),
        ] {
            let d = made(text).1;
            assert_eq!((d.kind, d.elastic()), (kind, elastic), "{text}");
        }
        assert_eq!(read("quần jogger không bo ống").missing(&Design::new(Kind::Joggers)), ["không bo ống"]);
    }

    #[test]
    fn what_a_garment_cannot_have_is_said() {
        let lost = |text: &str| { let (r, d) = made(text); r.missing(&d) };
        for (text, words) in [
            ("áo sơ mi không túi", vec!["không túi"]),
            ("áo khoác cài cúc", vec!["cài cúc"]),
            ("áo sơ mi có khoá kéo", vec!["khoá kéo"]),
            ("áo sơ mi cổ sâu", vec!["cổ sâu"]),
            ("áo khoác xẻ tà", vec!["xẻ tà"]),
            ("áo khoác khoá kéo", vec![]),
            ("áo sơ mi cài cúc", vec![]),
            ("đầm suông có khoá", vec![]),
            ("áo thun ôm", vec![]),
        ] {
            assert_eq!(lost(text), words, "{text}");
        }
        let d = made("áo hoodie khoá kéo").1;
        assert_eq!((d.kind, d.neck), (Kind::Jacket, Neck::Hood));
    }

    #[test]
    fn a_short_top_is_shorter_than_the_usual_one() {
        for (text, kind) in [("áo khoác ngắn", Kind::Jacket), ("short jacket", Kind::Jacket), ("áo hoodie ngắn", Kind::Hoodie), ("áo sơ mi ngắn", Kind::Shirt), ("áo thun ngắn", Kind::Top)] {
            let d = made(text).1;
            assert!(d.kind == kind && d.get(Knob::Length) < Design::new(kind).get(Knob::Length) - 10.0, "{text}: {d:?}");
        }
    }

    #[test]
    fn an_elastic_waist_is_not_taken_for_jersey() {
        let r = read("quần dài lưng thun");
        assert_eq!((r.kind, r.cloth, r.later.len()), (Some(Kind::Trousers), None, 0));
        let d = made("quần dài lưng thun").1;
        assert_eq!((d.kind, d.elastic()), (Kind::Trousers, true));
    }

    #[test]
    fn a_description_becomes_that_garment() {
        let b = Body::default();
        let (r, d) = made("áo dài tay loe cổ tròn màu đỏ vải lụa");
        assert_eq!((d.kind, d.neck, r.colour, r.cloth), (Kind::AoDai, Neck::Round, Some("#c62828"), Some("silk_charmeuse_crepe")));
        assert!(d.get(Knob::SleeveFlare) > 60.0 && r.unheard.is_empty(), "{:?}", r.unheard);

        let (_, d) = made("chân váy bút chì dài qua gối");
        assert_eq!((d.kind, d.get(Knob::Flare)), (Kind::Skirt, 0.0));
        assert!(cut(&d, &b).y_hem < b.y_knee);

        let (_, d) = made("đầm ngắn trên gối, xoè nhẹ, cổ vuông, sát nách");
        assert_eq!((d.kind, d.neck, d.get(Knob::Sleeve)), (Kind::Dress, Neck::Square, 0.0));
        assert!(d.get(Knob::Flare) > 50.0 && d.get(Knob::Flare) < 70.0);
        assert!(cut(&d, &b).y_hem > b.y_knee);

        let (r, d) = made("red sleeveless a-line dress, knee length, v-neck");
        assert_eq!((d.kind, d.neck, d.get(Knob::Sleeve), r.colour), (Kind::Dress, Neck::V, 0.0, Some("#c62828")));
        assert!(r.unheard.is_empty(), "{:?}", r.unheard);
    }

    #[test]
    fn every_kind_has_a_name_people_use() {
        for (text, kind, neck) in [
            ("áo sơ mi trắng tay dài", Kind::Shirt, Neck::Shirt),
            ("ao so mi xanh", Kind::Shirt, Neck::Shirt),
            ("sơ mi cổ tàu", Kind::Shirt, Neck::Stand),
            ("áo bà ba nâu", Kind::BaBa, Neck::Round),
            ("hoodie đen rộng", Kind::Hoodie, Neck::Hood),
            ("áo khoác gió có mũ", Kind::Jacket, Neck::Hood),
            ("bomber jacket", Kind::Jacket, Neck::Stand),
            ("áo gi lê xám", Kind::Vest, Neck::V),
            ("áo hai dây lụa", Kind::Top, Neck::Straps),
            ("đầm hai dây dài", Kind::Dress, Neck::Straps),
            ("váy sơ mi", Kind::Dress, Neck::Shirt),
            ("đồ liền thân ống rộng", Kind::Jumpsuit, Neck::Round),
        ] {
            let d = made(text).1;
            assert_eq!((d.kind, d.neck), (kind, neck), "{text}");
        }
        for (text, kind) in [("chân váy xếp ly ngắn", Kind::Pleated), ("váy trắng xếp ly", Kind::Pleated), ("chân váy tầng", Kind::Tiered), ("tiered skirt", Kind::Tiered), ("quần jogger", Kind::Joggers), ("quần nỉ xám", Kind::Joggers), ("đầm xếp ly", Kind::Dress)] {
            assert_eq!(made(text).1.kind, kind, "{text}");
        }
        assert_eq!(read("đầm xếp ly").no_place_on(Kind::Dress), vec![Wish::Pleats]);
        assert_eq!(read("đầm xếp ly có mũ tay bồng").missing(&Design::new(Kind::Dress)), ["tay bồng", "xếp ly", "có mũ"]);
        assert_eq!(read("áo hoodie có túi").missing(&Design::new(Kind::Hoodie)), Vec::<String>::new());
        assert_eq!(read("quần có túi").missing(&Design::new(Kind::Trousers)), ["có túi"]);
        assert!(on(Kind::Pleated, "ly to hơn").get(Knob::Flare) > Design::new(Kind::Pleated).get(Knob::Flare));
    }

    #[test]
    fn a_long_sleeved_top_is_not_an_ao_dai() {
        for (text, kind) in [
            ("áo dài tay màu trắng", Kind::Top),
            ("áo tay dài", Kind::Top),
            ("áo dài ngang hông", Kind::Top),
            ("áo dài 65cm", Kind::Top),
            ("áo dài tay ngắn", Kind::AoDai),
            ("áo dài tay loe", Kind::AoDai),
            ("áo dài qua gối", Kind::AoDai),
            ("áo dài 1m2", Kind::AoDai),
            ("áo dài trắng", Kind::AoDai),
        ] {
            assert_eq!(made(text).1.kind, kind, "{text}");
        }
        assert_eq!(made("áo dài tay màu trắng").1.get(Knob::Sleeve), 100.0);
    }

    #[test]
    fn a_change_keeps_the_garment_on_screen() {
        for (base, text, knob, up) in [
            (Kind::Dress, "cổ áo sâu hơn", Knob::NeckDepth, true),
            (Kind::Dress, "tay áo dài hơn", Knob::Sleeve, true),
            (Kind::Top, "áo dài hơn một chút", Knob::Length, true),
            (Kind::AoDai, "áo rộng hơn", Knob::Fit, true),
            (Kind::Skirt, "váy dài hơn", Knob::Length, true),
            (Kind::Skirt, "váy ngắn hơn", Knob::Length, false),
            (Kind::Dress, "bớt xoè", Knob::Flare, false),
            (Kind::Dress, "ít xoè hơn", Knob::Flare, false),
            (Kind::Dress, "rộng quá", Knob::Fit, false),
            (Kind::Dress, "dài quá", Knob::Length, false),
            (Kind::Dress, "ngắn quá", Knob::Length, true),
            (Kind::Dress, "váy bớt dài", Knob::Length, false),
            (Kind::Dress, "không ôm", Knob::Fit, true),
            (Kind::Dress, "không quá ngắn", Knob::Length, true),
            (Kind::Skirt, "xoè hơn nhiều", Knob::Flare, true),
            (Kind::Dress, "less flared", Knob::Flare, false),
        ] {
            let was = Design::new(base);
            let now = on(base, text);
            assert_eq!(now.kind, base, "{text}");
            assert!(if up { now.get(knob) > was.get(knob) } else { now.get(knob) < was.get(knob) }, "{text}: {} to {}", was.get(knob), now.get(knob));
        }
        assert_eq!(on(Kind::Dress, "áo thun").kind, Kind::Top);
    }

    #[test]
    fn no_means_no() {
        assert_eq!(on(Kind::Dress, "không cần xẻ tà").get(Knob::Slit), 0.0);
        assert!(!on(Kind::Dress, "váy không có khoá").opening);
        assert_eq!(read("đầm đỏ, không phải đen").colour, Some("#c62828"));
        assert_eq!(read("đầm không bèo").later, Vec::<String>::new());
    }

    #[test]
    fn a_hem_is_found_wherever_the_sentence_puts_it() {
        let b = Body::default();
        let y = |text: &str| cut(&made(text).1, &b).y_hem;
        for (text, want) in [
            ("váy xoè dài đến đầu gối", b.y_knee),
            ("đầm dài tới gối", b.y_knee),
            ("đầm dài ngang đùi", 0.5 * (b.y_crotch + b.y_knee)),
            ("đầm dài quá gối", b.y_knee - 70.0),
            ("vay dai den mat ca", 90.0),
            ("đầm dài", 90.0),
            ("đầm dài 95cm", b.y_shoulder - 950.0),
            ("đầm dài khoảng 95 cm", b.y_shoulder - 950.0),
            ("đầm dài 1 mét 1", b.y_shoulder - 1100.0),
            ("chân váy dài 60", b.y_waist - 600.0),
            ("áo màu đen, dài đến hông", b.y_hip - 20.0),
        ] {
            assert!((y(text) - want).abs() < 8.0, "{text}: {} for {want}", y(text));
        }
        let was = cut(&Design::new(Kind::Dress), &b).y_hem;
        for (text, by) in [("dài thêm 5cm", -50.0), ("ngắn lại 5 cm", 50.0), ("ngắn hơn 10cm", 100.0)] {
            let now = cut(&on(Kind::Dress, text), &b).y_hem;
            assert!((now - was - by).abs() < 8.0, "{text}: moved {}", now - was);
        }
    }

    #[test]
    fn measurements_are_read() {
        assert_eq!(read("cô cao 1m6, ngực 85, có eo 66 cm, vòng 3 92").tape, vec![("height", 1600.0), ("bust", 850.0), ("waist", 660.0), ("hip", 920.0)]);
        assert_eq!(read("cao 1m58").tape, vec![("height", 1580.0)]);
        assert_eq!(read("cao 1,62m hông 90").tape, vec![("height", 1620.0), ("hip", 900.0)]);
        assert_eq!(read("số đo 85-65-90").tape, vec![("bust", 850.0), ("waist", 650.0), ("hip", 900.0)]);
    }

    #[test]
    fn strong_and_soft_words_change_how_much() {
        let fit = |t: &str| made(t).1.get(Knob::Fit);
        assert!(fit("đầm rất rộng") > fit("đầm rộng") && fit("đầm hơi rộng") < fit("đầm rộng") && fit("đầm hơi ôm") > fit("đầm ôm"));
        assert_eq!(fit("đầm bó nhé"), fit("đầm bó"));
        assert_eq!(made("váy xoè nhé").1, made("váy xoè").1);
    }

    #[test]
    fn marks_tell_words_apart_when_they_are_written() {
        assert_eq!(read("đầm dài đến mắt cá").colour, None);
        assert_eq!(read("đầm đen dài đến mắt cá").colour, Some("#1c1c1e"));
        assert_eq!(read("đầm do mẹ may").colour, None);
        assert_eq!(read("áo dài thêu rồng").wishes, vec![]);
        assert_eq!(read("trời lạnh").cloth, None);
        assert_eq!(read("áo dài Việt Nam").who, None);
        assert_eq!(made("quần bó").1.stretch, 0.0);
        assert_eq!(read("quần bó").cloth, None);
        assert_eq!(read("vậy áo đỏ đi").kind, Some(Kind::Top));
    }

    #[test]
    fn a_second_garment_waits_its_turn() {
        for text in ["áo dài trắng quần trắng ống rộng", "áo dài với quần lụa"] {
            let r = read(text);
            assert_eq!(r.kind, Some(Kind::AoDai));
            assert_eq!(r.later.len(), 1, "{text}");
            assert!(r.later[0].contains("quần"));
        }
        assert_eq!(read("áo đầm xoè").kind, Some(Kind::Dress));
    }

    #[test]
    fn what_cannot_be_made_or_read_is_said() {
        let (r, _) = made("đầm tay phồng có bèo kiểu zzyzx");
        assert_eq!((r.later, r.unheard), (vec!["tay phồng".to_string(), "bèo".into()], vec!["zzyzx".to_string()]));
        assert_eq!(read("chân váy cổ tròn").no_place_on(Kind::Skirt), vec![Wish::Neck(Neck::Round)]);
        assert_eq!(read("đầm cổ tàu").no_place_on(Kind::Dress), vec![]);
        assert_eq!(made("đầm cổ tàu").1.neck, Neck::Stand);
        assert!(read(&"đỏ ".repeat(400)).cut_short);
        assert_eq!(read("").wishes, vec![]);
    }
}
