use crate::cut::cut;
use crate::{Body, Change, Code, Design, Finding, Kind, Knob, Neck, Part, Piece};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Vi,
}

impl Lang {
    pub fn parse(code: &str) -> Lang {
        if code.starts_with("vi") {
            Lang::Vi
        } else {
            Lang::En
        }
    }

    fn pick(self, en: &'static str, vi: &'static str) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Vi => vi,
        }
    }
}

pub fn kind_name(k: Kind, l: Lang) -> &'static str {
    match k {
        Kind::Top => l.pick("Top", "Áo"),
        Kind::Shirt => l.pick("Shirt", "Áo sơ mi"),
        Kind::BaBa => l.pick("Áo bà ba", "Áo bà ba"),
        Kind::Hoodie => l.pick("Hoodie", "Áo hoodie"),
        Kind::Jacket => l.pick("Jacket", "Áo khoác"),
        Kind::Vest => l.pick("Waistcoat", "Áo gi-lê"),
        Kind::Dress => l.pick("Dress", "Đầm"),
        Kind::AoDai => l.pick("Áo dài", "Áo dài"),
        Kind::Jumpsuit => l.pick("Jumpsuit", "Jumpsuit"),
        Kind::Skirt => l.pick("Skirt", "Chân váy"),
        Kind::Pleated => l.pick("Pleated skirt", "Chân váy xếp ly"),
        Kind::Tiered => l.pick("Tiered skirt", "Chân váy tầng"),
        Kind::Trousers => l.pick("Trousers", "Quần"),
        Kind::Joggers => l.pick("Joggers", "Quần jogger"),
    }
}

pub fn neck_name(n: Neck, l: Lang) -> &'static str {
    match n {
        Neck::Round => l.pick("round neck", "cổ tròn"),
        Neck::V => l.pick("V-neck", "cổ V"),
        Neck::Boat => l.pick("boat neck", "cổ thuyền"),
        Neck::Square => l.pick("square neck", "cổ vuông"),
        Neck::Stand => l.pick("stand collar", "cổ đứng"),
        Neck::Shirt => l.pick("shirt collar", "cổ sơ mi"),
        Neck::Hood => l.pick("hood", "có mũ"),
        Neck::Straps => l.pick("thin straps", "hai dây"),
    }
}

/// A knob's name, and what its two ends give, in words a person uses about clothes.
pub fn knob_name(knob: Knob, kind: Kind, l: Lang) -> [&'static str; 3] {
    match knob {
        Knob::Length => [l.pick("Length", "Độ dài"), l.pick("short", "ngắn"), l.pick("long", "dài")],
        Knob::Fit => [l.pick("Fit", "Độ rộng"), l.pick("close", "ôm"), l.pick("loose", "rộng")],
        Knob::Sleeve => [l.pick("Sleeves", "Tay áo"), l.pick("none", "không tay"), l.pick("long", "tay dài")],
        Knob::SleeveFlare => [l.pick("Cuffs", "Cổ tay áo"), l.pick("narrow", "gọn"), l.pick("flared", "loe")],
        Knob::NeckDepth => [l.pick("Neckline", "Độ sâu cổ"), l.pick("high", "cao"), l.pick("low", "sâu")],
        Knob::Waist => [l.pick("Waist", "Eo"), l.pick("straight", "suông"), l.pick("nipped in", "chiết eo")],
        Knob::Flare if kind == Kind::Pleated => [l.pick("Pleats", "Nếp ly"), l.pick("narrow", "nhỏ"), l.pick("wide", "to")],
        Knob::Flare if kind.has_legs() => [l.pick("Legs", "Ống quần"), l.pick("slim", "ôm"), l.pick("wide", "rộng")],
        Knob::Flare if kind.is_top() || kind == Kind::AoDai => [l.pick("Hem", "Gấu áo"), l.pick("straight", "thẳng"), l.pick("flared", "xoè")],
        Knob::Flare => [l.pick("Skirt", "Độ xoè"), l.pick("straight", "suông"), l.pick("full", "xoè")],
        Knob::Slit => [l.pick("Side slits", "Xẻ tà"), l.pick("none", "không xẻ"), l.pick("high", "xẻ cao")],
    }
}

/// A pattern piece's name, as written on the paper.
pub fn piece_name(p: &Piece, l: Lang) -> String {
    let name = match p.part {
        Part::Front => l.pick("Front", "Thân trước"),
        Part::Back => l.pick("Back", "Thân sau"),
        Part::Sleeve => l.pick("Sleeve", "Tay áo"),
        Part::Collar => l.pick("Collar", "Cổ áo"),
        Part::ShirtCollar => l.pick("Collar fall", "Lá cổ"),
        Part::Hood => l.pick("Hood", "Mũ áo"),
        Part::Cuff => l.pick("Cuff", "Bo tay"),
        Part::BandFront => l.pick("Hem band front", "Bo gấu trước"),
        Part::BandBack => l.pick("Hem band back", "Bo gấu sau"),
        Part::Pocket => l.pick("Pocket", "Túi"),
        Part::SkirtFront => l.pick("Skirt front", "Váy trước"),
        Part::SkirtBack => l.pick("Skirt back", "Váy sau"),
        Part::TierFront => l.pick("Tier front", "Tầng váy trước"),
        Part::TierBack => l.pick("Tier back", "Tầng váy sau"),
        Part::Waistband => l.pick("Waistband", "Cạp"),
        Part::LegFront => l.pick("Leg front", "Quần trước"),
        Part::LegBack => l.pick("Leg back", "Quần sau"),
        Part::LegCuff => l.pick("Ankle cuff", "Bo ống"),
    };
    match p.side {
        0 => name.to_string(),
        s if s > 0 => format!("{name} {}", l.pick("left", "trái")),
        _ => format!("{name} {}", l.pick("right", "phải")),
    }
}

/// A garment in one short line, the way a person would describe it to a friend.
pub fn describe(d: &Design, b: &Body, l: Lang) -> String {
    let c = cut(d, b);
    let mut parts: Vec<&str> = Vec::new();
    let fit = d.get(Knob::Fit);
    parts.push(if fit < 25.0 {
        l.pick("close-fitting", "ôm")
    } else if fit < 60.0 {
        l.pick("easy fit", "vừa người")
    } else {
        l.pick("loose", "rộng")
    });
    parts.push(match c.y_hem {
        y if y > b.y_waist - 40.0 => l.pick("cropped", "ngang eo"),
        y if y > b.y_hip - 40.0 => l.pick("to the hip", "ngang hông"),
        y if y > b.y_knee + 130.0 => l.pick("to the thigh", "ngang đùi"),
        y if y > b.y_knee + 35.0 => l.pick("above the knee", "trên gối"),
        y if y > b.y_knee - 35.0 => l.pick("to the knee", "ngang gối"),
        y if y > 0.65 * b.y_knee => l.pick("below the knee", "qua gối"),
        y if y > 0.35 * b.y_knee => l.pick("to the calf", "ngang bắp chân"),
        y if y > 0.13 * b.y_knee => l.pick("to the ankle", "dài đến mắt cá"),
        _ => l.pick("floor length", "dài chấm gót"),
    });
    if d.kind.has_bodice() {
        parts.push(neck_name(d.neck, l));
        if d.kind.knobs().contains(&Knob::Sleeve) && d.neck != Neck::Straps {
            parts.push(match d.get(Knob::Sleeve) {
                s if s < 5.0 => l.pick("no sleeves", "không tay"),
                s if s < 20.0 => l.pick("cap sleeves", "tay con"),
                s if s < 50.0 => l.pick("short sleeves", "tay ngắn"),
                s if s < 82.0 => l.pick("three-quarter sleeves", "tay lỡ"),
                _ => l.pick("long sleeves", "tay dài"),
            });
        }
        if c.sleeve > 0.0 && c.cuff.is_none() && d.get(Knob::Sleeve) >= 50.0 && d.get(Knob::SleeveFlare) >= 55.0 {
            parts.push(l.pick("flared cuffs", "tay loe"));
        }
    }
    let flare = d.get(Knob::Flare);
    if d.kind == Kind::Pleated {
        parts.push(if flare < 35.0 { l.pick("narrow pleats", "ly nhỏ") } else if flare < 75.0 { l.pick("knife pleats", "ly vừa") } else { l.pick("wide pleats", "ly to") });
    } else if d.kind == Kind::Joggers {
        parts.push(l.pick("ribbed cuffs", "bo ống"));
    } else if d.kind.has_legs() {
        parts.push(if flare < 20.0 {
            l.pick("slim legs", "ống ôm")
        } else if flare < 60.0 {
            l.pick("straight legs", "ống đứng")
        } else {
            l.pick("wide legs", "ống rộng")
        });
        if d.elastic() {
            parts.push(l.pick("elastic waist", "lưng thun"));
        }
    } else if !d.kind.is_top() && d.kind != Kind::AoDai {
        parts.push(if flare < 18.0 {
            l.pick("straight", "dáng suông")
        } else if flare < 60.0 {
            l.pick("A-line", "dáng chữ A")
        } else {
            l.pick("full skirt", "xoè rộng")
        });
    }
    if d.kind != Kind::AoDai && c.y_slit > c.y_hem + 40.0 {
        parts.push(l.pick("side slits", "xẻ tà"));
    }
    format!("{}: {}", kind_name(d.kind, l), parts.join(", "))
}

fn put(text: &str, have: f64, need: f64) -> String {
    text.replace("{have}", &format!("{:.0}", (have / 10.0).floor())).replace("{need}", &format!("{:.0}", (need / 10.0).ceil()))
}

/// What a finding means for the person wearing the garment.
pub fn explain_finding(f: &Finding, l: Lang) -> String {
    let text = match f.code {
        Code::Breathe => l.pick("Too tight across the chest to breathe: {have} cm, and it needs {need} cm.", "Ngực quá chật, khó thở: áo {have} cm, cần {need} cm."),
        Code::WaistRoom => l.pick("Too tight at the waist: {have} cm, and it needs {need} cm.", "Eo quá chật: {have} cm, cần {need} cm."),
        Code::SitRoom => l.pick("Too tight at the hips to sit down: {have} cm, and it needs {need} cm.", "Hông quá chật để ngồi: {have} cm, cần {need} cm."),
        Code::Collar => l.pick("The neck edge is tighter than the neck: {have} cm, and it needs {need} cm.", "Vòng cổ áo nhỏ hơn cổ người mặc: {have} cm, cần {need} cm."),
        Code::Head => l.pick("The head does not go through the neck: the opening is {have} cm and needs {need} cm.", "Đầu không chui qua cổ áo: vòng cổ {have} cm, cần {need} cm."),
        Code::GetIn => l.pick("There is no way in without a zip or buttons: the narrowest part is {have} cm and has to pass {need} cm.", "Không có khoá hay cúc thì không mặc vào được: chỗ hẹp nhất {have} cm, phải qua được {need} cm."),
        Code::Walk => l.pick("Too narrow around the legs for a normal step: {have} cm, and a step needs {need} cm.", "Quá hẹp quanh chân nên khó bước: {have} cm, một bước cần {need} cm."),
        Code::Hand => l.pick("The hand does not go through the cuff: {have} cm, and it needs {need} cm.", "Bàn tay không qua được cửa tay: {have} cm, cần {need} cm."),
        Code::Foot => l.pick("The foot does not go through the leg: {have} cm, and it needs {need} cm.", "Bàn chân không qua được ống quần: {have} cm, cần {need} cm."),
        Code::HighSlit => l.pick("The slits go above the top of the thigh; wear something under it.", "Đường xẻ lên quá đùi, nên mặc thêm bên trong."),
        Code::WideCloth => l.pick("Each half is wider than a 1.5 m cloth, so it needs an extra seam.", "Mỗi thân rộng hơn khổ vải 1,5 m, nên phải nối thêm một đường may."),
        Code::LongHem => l.pick("The hem almost touches the floor; try it with the shoes you will wear.", "Gấu gần chạm đất, nên thử cùng đôi giày sẽ đi."),
    };
    put(text, f.have, f.need)
}

/// What was changed and why, for a change made by `repair`.
pub fn explain_change(c: &Change, l: Lang) -> String {
    let why = match c.because() {
        Code::Breathe => l.pick("so you can breathe", "để thở được"),
        Code::WaistRoom => l.pick("so the waist closes", "để cài vừa eo"),
        Code::SitRoom => l.pick("so you can sit", "để ngồi được"),
        Code::Collar => l.pick("so the collar closes", "để cài vừa cổ"),
        Code::Head => l.pick("so your head goes through", "để chui đầu qua được"),
        Code::GetIn => l.pick("so you can put it on", "để mặc vào được"),
        Code::Walk => l.pick("so you can walk", "để bước được"),
        Code::Hand => l.pick("so your hand goes through", "để bàn tay qua được"),
        Code::Foot => l.pick("so your foot goes through", "để bàn chân qua được"),
        Code::HighSlit | Code::WideCloth | Code::LongHem => "",
    };
    let what = match c {
        Change::Opening { .. } => l.pick("Added a zip", "Đã thêm khoá kéo"),
        Change::Knob { knob, from, to, .. } => {
            let up = to > from;
            match (knob, up) {
                (Knob::Slit, true) if *from < 1.0 => l.pick("Added side slits", "Đã thêm đường xẻ tà"),
                (Knob::Length, true) => l.pick("Made it longer", "Đã làm dài hơn"),
                (Knob::Length, false) => l.pick("Made it shorter", "Đã làm ngắn hơn"),
                (Knob::Fit, true) => l.pick("Loosened the fit", "Đã nới rộng ra"),
                (Knob::Fit, false) => l.pick("Tightened the fit", "Đã làm ôm hơn"),
                (Knob::Sleeve, true) => l.pick("Lengthened the sleeves", "Đã làm tay dài hơn"),
                (Knob::Sleeve, false) => l.pick("Shortened the sleeves", "Đã làm tay ngắn hơn"),
                (Knob::SleeveFlare, true) => l.pick("Widened the cuffs", "Đã nới cửa tay"),
                (Knob::SleeveFlare, false) => l.pick("Narrowed the cuffs", "Đã thu cửa tay"),
                (Knob::NeckDepth, true) => l.pick("Opened the neck", "Đã mở rộng cổ áo"),
                (Knob::NeckDepth, false) => l.pick("Raised the neck", "Đã nâng cổ áo"),
                (Knob::Waist, true) => l.pick("Drew in the waist", "Đã chiết eo thêm"),
                (Knob::Waist, false) => l.pick("Eased the waist", "Đã nới eo"),
                (Knob::Flare, true) => l.pick("Widened the hem", "Đã nới rộng gấu"),
                (Knob::Flare, false) => l.pick("Narrowed the hem", "Đã thu gấu"),
                (Knob::Slit, true) => l.pick("Opened the side slits", "Đã xẻ tà cao hơn"),
                (Knob::Slit, false) => l.pick("Closed the side slits", "Đã hạ đường xẻ"),
            }
        }
    };
    if why.is_empty() {
        format!("{what}.")
    } else {
        format!("{what} {why}.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{check, repair};

    #[test]
    fn a_design_is_described_in_both_languages() {
        let b = Body::default();
        let d = Design::new(Kind::AoDai);
        assert_eq!(describe(&d, &b, Lang::Vi), "Áo dài: ôm, dài đến mắt cá, cổ đứng, tay dài");
        assert_eq!(describe(&d, &b, Lang::En), "Áo dài: close-fitting, to the ankle, stand collar, long sleeves");
    }

    #[test]
    fn a_problem_and_its_repair_read_as_whole_sentences_with_centimetres() {
        let b = Body::default();
        let d = Design::new(Kind::Skirt).with(Knob::Length, 80.0).with(Knob::Flare, 0.0);
        let found = check(&d, &b);
        let walk = found.iter().find(|f| f.code == Code::Walk).expect("too narrow to walk in");
        let said = explain_finding(walk, Lang::Vi);
        assert!(said.contains(&format!("{:.0} cm", (walk.need / 10.0).ceil())) && !said.contains('{'), "{said}");
        let (_, changes) = repair(&d, &b, None);
        assert!(explain_change(&changes[0], Lang::Vi).ends_with("để bước được."));
        assert!(explain_change(&changes[0], Lang::En).ends_with("so you can walk."));
    }
}
