use crate::pattern::{Part, P};
use crate::{Cut, Design, Front, Kind, Lang, Neck};

/// How a paper piece is laid on the cloth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutHow {
    OnFold,
    TwoWithZip,
    Pair,
    TwoLayers,
    Single,
}

fn pick(l: Lang, en: &'static str, vi: &'static str) -> &'static str {
    match l {
        Lang::En => en,
        Lang::Vi => vi,
    }
}

pub fn cut_note(how: CutHow, l: Lang) -> &'static str {
    match how {
        CutHow::OnFold => pick(l, "Cut 1 on folded cloth", "Cắt 1 mảnh trên vải gập đôi"),
        CutHow::TwoWithZip => pick(l, "Cut 2, mirrored; the straight edge takes the zip", "Cắt 2 mảnh đối nhau, cạnh thẳng để tra khoá"),
        CutHow::Pair => pick(l, "Cut 2, mirrored", "Cắt 2 mảnh đối nhau"),
        CutHow::Single => pick(l, "Cut 1", "Cắt 1 mảnh"),
        CutHow::TwoLayers => pick(l, "Cut 2 on folded cloth", "Cắt 2 mảnh, mỗi mảnh trên vải gập đôi"),
    }
}

pub fn fold_note(l: Lang) -> &'static str {
    pick(l, "On the fold of the cloth", "Đặt sát nếp gập vải")
}

pub fn grain_note(l: Lang) -> &'static str {
    pick(l, "along the cloth", "dọc vải")
}

pub fn stop_note(zip: bool, l: Lang) -> &'static str {
    if zip {
        pick(l, "zip ends", "hết khoá")
    } else {
        pick(l, "slit starts", "điểm xẻ tà")
    }
}

fn deep(mm: f64, l: Lang) -> String {
    let text = format!("{:.1} cm", mm / 10.0).replace(".0 cm", " cm");
    if l == Lang::Vi { text.replace('.', ",") } else { text }
}

pub fn hem_note(mm: f64, l: Lang) -> String {
    filled(pick(l, "turn up {}", "gập lên {}"), &deep(mm, l))
}

/// What the garment is made of, as far as the steps need to know.
pub struct Make<'a> {
    pub design: &'a Design,
    pub cut: &'a Cut,
    /// The pieces on paper.
    pub parts: Vec<Part>,
    /// How long the front is that opens, in millimetres, or 0.
    pub front: f64,
    /// Length of the opening the zip closes, in centimetres.
    pub zip: Option<f64>,
    /// The opening runs the whole length, so the zip has to come apart.
    pub apart: bool,
    pub slit: bool,
    /// How much is turned up at the hem and at the cuffs, in millimetres.
    pub hem: f64,
    pub cuff: f64,
}

impl Make<'_> {
    pub fn has(&self, part: Part) -> bool {
        self.parts.contains(&part)
    }

    pub fn sleeveless(&self) -> bool {
        self.design.kind.has_bodice() && self.cut.sleeve <= 0.0
    }

    fn collar(&self) -> bool {
        self.has(Part::Collar)
    }

    fn hood(&self) -> bool {
        self.has(Part::Hood)
    }

    /// Whether the neck and the armholes are finished with a binding.
    fn bound_neck(&self) -> bool {
        self.design.kind.has_bodice() && !self.collar() && !self.hood()
    }

    fn buttoned(&self) -> bool {
        self.design.front() == Front::Buttons
    }

    /// Bands of rib knit at the wrists, the ankles or the hem.
    fn ribbed(&self) -> bool {
        self.design.kind.is_ribbed() || self.design.kind == Kind::Joggers
    }

    fn buttons(&self) -> usize {
        let front = if self.buttoned() { (self.front / 90.0).round().max(3.0) as usize } else { 0 };
        front + if self.has(Part::Cuff) && !self.ribbed() { 2 } else { 0 }
    }

    /// Whether a layer of interfacing stiffens a part.
    fn stiffened(&self) -> bool {
        let open = self.zip.is_some() || self.design.front() != Front::Whole;
        open && (self.collar() || self.has(Part::Waistband)) || self.buttoned()
    }

    fn stretchy(&self) -> bool {
        self.design.stretch >= 0.1
    }
}

fn cm(mm: f64) -> String {
    format!("{:.0} cm", mm / 10.0)
}

fn filled(text: &str, what: &str) -> String {
    text.replace("{}", what)
}

/// What to buy besides the cloth.
pub fn notions(m: &Make, l: Lang) -> Vec<String> {
    let mut out = vec![pick(l, "Thread to match", "Chỉ cùng màu vải").to_string()];
    if m.stretchy() {
        out.push(pick(l, "Machine needle for knits", "Kim máy cho vải thun").to_string());
    }
    if let Some(z) = m.zip {
        let text = if m.apart { pick(l, "Zip that comes apart, {} cm", "Khoá kéo tách rời dài {} cm") } else { pick(l, "Hidden zip, {} cm or longer", "Khoá giấu dài từ {} cm") };
        out.push(filled(text, &format!("{z:.0}")));
        if !m.apart || m.collar() {
            out.push(pick(l, "One small hook and eye", "Một móc cài nhỏ").to_string());
        }
    }
    if m.design.front() == Front::Zip {
        out.push(filled(pick(l, "Zip that comes apart, {} cm", "Khoá kéo tách rời dài {} cm"), &format!("{:.0}", (m.front / 50.0).round() * 5.0)));
    }
    if m.buttons() > 0 {
        out.push(filled(pick(l, "{} buttons of about 1.2 cm", "{} cúc cỡ 1,2 cm"), &m.buttons().to_string()));
    }
    if m.ribbed() {
        out.push(pick(l, "Rib knit for the bands and cuffs, about 40 cm; cut those pieces from it", "Vải bo (thun gân) khoảng 40 cm, dùng để cắt các mảnh bo").to_string());
    }
    if m.stiffened() {
        out.push(pick(l, "Thin iron-on interfacing, 20 cm", "Keo ép (mex) mỏng, 20 cm").to_string());
    }
    let mut tape = 0.0;
    if m.bound_neck() {
        tape += m.cut.neck.as_ref().map_or(0.0, |n| n.edge) + 60.0;
    }
    if m.sleeveless() {
        tape += 1.2 * m.cut.bust;
    }
    if tape > 0.0 {
        let text = if m.stretchy() { pick(l, "Strip of the same knit 3 cm wide for the edges, {}", "Dây vải thun cùng loại rộng 3 cm để viền, dài {}") } else { pick(l, "Bias tape 2 cm wide, {}", "Dây viền vải xéo rộng 2 cm, dài {}") };
        out.push(filled(text, &cm((tape / 100.0).ceil() * 100.0)));
    }
    if matches!(m.design.kind, Kind::Trousers | Kind::Joggers) {
        out.push(if m.zip.is_some() {
            filled(pick(l, "Firm ribbon 2.5 cm wide for the waist, {}", "Dây băng cứng rộng 2,5 cm cho cạp, dài {}"), &cm((m.cut.waist / 50.0).ceil() * 50.0 + 50.0))
        } else {
            filled(pick(l, "Elastic 2.5 cm wide, {}", "Thun bản 2,5 cm, dài {}"), &cm((m.cut.waist / 50.0).ceil() * 50.0))
        });
    }
    out
}

/// How to print, tape and cut the paper.
pub fn paper(l: Lang) -> [&'static str; 5] {
    match l {
        Lang::Vi => [
            "In khổ A4, chọn tỉ lệ 100% (Actual size). Không chọn “vừa trang”.",
            "Đo ô vuông ở trang này: mỗi cạnh phải đúng 5 cm. Sai thì chỉnh tỉ lệ rồi in lại.",
            "Ở mỗi trang rập, cắt mép phải và mép dưới theo khung.",
            "Dán các trang theo sơ đồ, khung chạm khung: A là hàng trên cùng, số đếm từ trái sang.",
            "Cắt giấy theo nét liền đậm. Đường chừa may đã có sẵn trong nét đó.",
        ],
        Lang::En => [
            "Print on A4 at 100% (actual size). Do not choose “fit to page”.",
            "Measure the square on this page: each side must be exactly 5 cm. If not, set the scale and print again.",
            "On every pattern page, trim the right and the bottom edge along the frame.",
            "Tape the pages by the map, frame to frame: A is the top row, numbers run from the left.",
            "Cut the paper along the heavy line. The seam allowance is already inside it.",
        ],
    }
}

pub fn heading(which: usize, l: Lang) -> &'static str {
    match which {
        0 => pick(l, "Finished sizes", "Số đo thành phẩm"),
        1 => pick(l, "To buy", "Cần mua"),
        2 => pick(l, "Printing", "Cách in và dán"),
        3 => pick(l, "Pieces", "Các mảnh"),
        4 => pick(l, "Sewing", "Cách may"),
        5 => pick(l, "Page map", "Sơ đồ dán trang"),
        _ => pick(l, "Drafted for", "Vẽ cho người mặc"),
    }
}

pub fn square(l: Lang) -> &'static str {
    pick(l, "5 cm × 5 cm", "5 cm × 5 cm")
}

pub fn first_try(l: Lang) -> &'static str {
    pick(l, "Sew it once in cheap cloth first and try it on: the pattern comes from measurements, not from a fitting.", "Nên may thử một lần bằng vải rẻ rồi mặc thử: rập này vẽ từ số đo, chưa qua thử trên người.")
}

/// How much cloth to buy, from pairs of width and length in metres, the first being the one to look for.
pub fn cloth_line(wide: &[P], stretch: bool, l: Lang) -> String {
    let kind = if stretch { pick(l, "knit that stretches a little", "vải thun co giãn nhẹ") } else { pick(l, "woven cloth", "vải dệt không giãn") };
    let number = |x: f64| { let text = format!("{x:.2}"); let text = text.strip_suffix('0').unwrap_or(&text).to_string(); if l == Lang::Vi { text.replace('.', ",") } else { text } };
    let same = wide.len() > 1 && wide.windows(2).all(|w| w[0][1] == w[1][1]);
    let wide = if same { &wide[wide.len() - 1..] } else { wide };
    let first = if same { pick(l, "About {a} m of {k} {w} m wide or more", "Khoảng {a} m {k} khổ từ {w} m trở lên") } else { pick(l, "About {a} m of {k} {w} m wide", "Khoảng {a} m {k} khổ {w} m") };
    let more = pick(l, ", or {a} m if it is {w} m wide", ", hoặc {a} m nếu khổ {w} m");
    wide.iter().enumerate().map(|(i, [w, long])| if i == 0 { first } else { more }.replace("{a}", &number(*long)).replace("{w}", &number(*w)).replace("{k}", kind)).collect()
}

/// What to say when the usual cloth is too narrow for a piece.
pub fn wide_note(l: Lang) -> &'static str {
    pick(l, "Narrower cloth does not take the widest piece without an extra seam.", "Khổ hẹp hơn thì mảnh rộng nhất phải nối thêm một đường may.")
}

/// Finished sizes and the body they were drawn for, as name and value.
pub fn sizes(m: &Make, b: &crate::Body, l: Lang) -> (Vec<(String, String)>, String) {
    let c = m.cut;
    let mut out: Vec<(&str, f64)> = Vec::new();
    if m.design.kind.has_bodice() {
        out.push((pick(l, "Bust", "Vòng ngực"), c.bust));
        if c.y_hem < b.y_waist {
            out.push((pick(l, "Waist", "Vòng eo"), c.waist));
        }
        out.push((pick(l, "Length from the shoulder", "Dài từ vai"), b.y_shoulder - c.y_hem));
        if c.sleeve > 0.0 {
            out.push((pick(l, "Sleeve", "Dài tay"), c.sleeve));
        }
    } else {
        out.push(if m.design.kind == Kind::Joggers { (pick(l, "Waist before the elastic", "Vòng cạp khi chưa luồn thun"), c.waist_cut) } else { (pick(l, "Waist", "Vòng cạp"), c.waist) });
        out.push((pick(l, "Length from the waist", "Dài từ eo"), b.y_waist - c.y_hem));
    }
    if c.y_hem < b.y_hip {
        out.push((pick(l, "Hips", "Vòng hông"), c.hip));
    }
    out.push(if m.design.kind.has_legs() { (pick(l, "Leg opening", "Vòng ống"), c.leg_end()) } else { (pick(l, "Hem all round", "Vòng gấu"), c.hem) });
    let who = pick(l, "Height {h}, bust {b}, waist {w}, hips {p}", "Cao {h}, ngực {b}, eo {w}, hông {p}").replace("{h}", &cm(b.height)).replace("{b}", &cm(b.bust)).replace("{w}", &cm(b.waist)).replace("{p}", &cm(b.hip));
    (out.into_iter().map(|(n, v)| (n.to_string(), cm(v))).collect(), who)
}

/// The order of work, each step a sentence or two for someone who has a machine and has not sewn a garment before.
pub fn steps(m: &Make, l: Lang) -> Vec<String> {
    let mut out: Vec<&str> = vec![
        pick(l, "Wash and iron the cloth, so that it does not shrink after sewing.", "Giặt và ủi vải trước, để may xong không bị rút."),
        pick(l, "Fold the cloth lengthwise with the good side inside. Lay the paper so that its arrow runs along the edge of the cloth, and an edge marked as the fold lies on the fold.", "Gập đôi vải theo chiều dọc, mặt phải ở trong. Đặt giấy sao cho mũi tên chạy dọc biên vải, cạnh ghi nếp gập nằm sát nếp gập."),
        pick(l, "Cut along the heavy line. Clip 4 mm into the edge at each short mark and at both ends of a fold, which is the middle of the piece. Mark the dots with chalk.", "Cắt theo nét liền đậm. Bấm sâu 4 mm ở mỗi vạch ngắn và ở hai đầu nếp gập, đó là giữa mảnh. Đánh phấn các chấm tròn."),
        pick(l, "Overcast the edges with a zigzag stitch. Always sew with the good sides together, on the dashed line, 1 cm from the edge unless a step says otherwise.", "May zigzag mép vải cho khỏi xổ. Khi ráp, luôn úp hai mặt phải vào nhau và may theo nét đứt, cách mép 1 cm nếu bước đó không nói khác."),
    ];
    if m.stretchy() {
        out.push(pick(l, "This cloth stretches, so sew every seam with a narrow zigzag, or the thread breaks when you put the garment on.", "Vải này co giãn, nên may mọi đường bằng mũi zigzag hẹp, nếu không chỉ sẽ đứt khi mặc."));
    }
    if m.has(Part::Pocket) {
        out.push(if m.design.kind == Kind::Hoodie {
            pick(l, "Turn in the two slanted edges of the pocket and sew them. Turn in the other edges 1 cm, lay the pocket on its dashed outline on the front and sew it on along all but the slanted edges.", "Gập và may hai cạnh chéo của túi. Gập các cạnh còn lại vào 1 cm, đặt túi vào khung nét đứt trên thân trước rồi may, chừa hai cạnh chéo.")
        } else {
            pick(l, "Turn the top of each pocket in twice and sew it. Iron the other edges in 1 cm and sew the pocket onto its dashed outline while the front lies flat.", "Gập mép trên túi vào hai lần rồi may. Ủi gập các cạnh còn lại vào 1 cm, may túi vào khung nét đứt trên thân trước khi thân còn trải phẳng.")
        });
    }
    match m.design.kind {
        Kind::Skirt | Kind::Pleated | Kind::Tiered => skirt(m, l, &mut out),
        Kind::Trousers | Kind::Joggers => trousers(m, l, &mut out),
        _ => bodice(m, l, &mut out),
    }
    if m.buttons() > 0 {
        out.push(if m.buttoned() {
            pick(l, "Sew the buttonholes on the middle line of the wearer's right front, about 9 cm apart, and the buttons across from them.", "Thùa khuy trên đường giữa của thân trước bên phải người mặc, cách nhau khoảng 9 cm, rồi đính cúc ở bên kia cho khớp.")
        } else {
            pick(l, "Sew the buttonholes and the buttons.", "Thùa khuy và đính cúc.")
        });
    }
    if m.hem > 0.0 && m.design.kind != Kind::Pleated {
        out.push(pick(l, "Iron every seam open, try it on, then turn the hem up {hem} and sew it.", "Ủi rẽ các đường may, mặc thử, rồi gập gấu lên {hem} và may."));
    } else {
        out.push(pick(l, "Iron every seam and try it on.", "Ủi lại các đường may rồi mặc thử."));
    }
    out.into_iter().map(|s| s.replace("{hem}", &deep(m.hem, l)).replace("{cuff}", &deep(m.cuff, l))).collect()
}

fn bodice(m: &Make, l: Lang, out: &mut Vec<&str>) {
    let slit = m.slit && !m.has(Part::SkirtFront);
    if m.buttoned() {
        out.push(pick(l, "Iron a strip of interfacing along both front edges. Turn each edge in 1 cm and then 3 cm, so that the fold lies on the long-dashed line outside the middle, and sew it. The two fronts overlap by 3 cm.", "Ép keo dọc hai mép thân trước. Gập mỗi mép vào 1 cm rồi 3 cm, nếp gập nằm đúng đường gạch dài ngoài đường giữa, may lại làm nẹp. Hai thân trước sẽ chồng lên nhau 3 cm."));
    }
    out.push(pick(l, "Join the front to the back at the shoulders.", "Ráp thân trước với thân sau ở hai vai."));
    if m.bound_neck() {
        out.push(if matches!(m.design.neck, Neck::V | Neck::Square | Neck::Straps) {
            pick(l, "Bind the neck: sew the bias tape 7 mm from the edge, clip into each corner almost to the stitching, turn the tape inside and sew it down.", "Viền cổ: may dây viền cách mép 7 mm, bấm vào góc cổ gần tới đường may, lật dây vào trong rồi may đè.")
        } else {
            pick(l, "Bind the neck: sew the bias tape 7 mm from the edge, stretching it slightly, turn it inside and sew it down.", "Viền cổ: may dây viền cách mép 7 mm, kéo dây hơi căng, lật vào trong rồi may đè.")
        });
    }
    if m.sleeveless() {
        out.push(if m.bound_neck() {
            pick(l, "Bind the armholes the same way.", "Viền hai vòng nách theo cách đó.")
        } else {
            pick(l, "Bind the armholes: sew the bias tape 7 mm from the edge, stretching it slightly, turn it inside and sew it down.", "Viền hai vòng nách: may dây viền cách mép 7 mm, kéo dây hơi căng, lật vào trong rồi may đè.")
        });
        out.push(if slit { pick(l, "Sew the side seams from the armhole down to the dot where the slit starts.", "May hai đường sườn từ nách xuống tới chấm xẻ tà.") } else { pick(l, "Sew the side seams.", "May hai đường sườn.") });
    } else {
        out.push(pick(l, "Set the sleeves in while the garment lies flat: the mark at the top of the sleeve meets the shoulder seam, the second mark meets the one on the back. The sleeve is a little longer, so ease it in without pleats.", "Tra tay khi áo còn trải phẳng: vạch ở đỉnh tay khớp với đường vai, vạch còn lại khớp với vạch ở thân sau. Mép tay hơi dài hơn, rải đều cho khỏi nhăn."));
        let buttoned = m.has(Part::Cuff) && !m.ribbed();
        if buttoned {
            out.push(pick(l, "On each sleeve seam make a mark 8 cm above the lower edge. The seam stops there, and what is below stays open.", "Trên đường may tay, đánh dấu cách mép dưới 8 cm. Chỉ may tới dấu này, phần dưới để hở làm xẻ tay."));
        }
        out.push(if buttoned && slit {
            pick(l, "Sew each side in one go, from the mark through the underarm down to the dot where the slit starts.", "May liền một đường mỗi bên, từ dấu ở tay qua nách xuống tới chấm xẻ tà.")
        } else if buttoned {
            pick(l, "Sew each side in one go, from the mark through the underarm to the lower edge.", "May liền một đường mỗi bên, từ dấu ở tay qua nách xuống hết sườn.")
        } else if slit { pick(l, "Sew each side in one go, from the cuff through the underarm down to the dot where the slit starts.", "May liền một đường mỗi bên, từ cửa tay qua nách xuống tới chấm xẻ tà.") } else { pick(l, "Sew each side in one go, from the cuff through the underarm to the lower edge.", "May liền một đường mỗi bên, từ cửa tay qua nách xuống hết sườn.") });
        out.push(match (m.has(Part::Cuff), m.ribbed()) {
            (false, _) => pick(l, "Turn up the cuffs {cuff} and sew them.", "Gập cửa tay lên {cuff} rồi may."),
            (true, true) => pick(l, "Sew the ends of each cuff together into a ring and fold it in half lengthwise. Stretch it to the edge of the sleeve while you sew it on.", "May nối hai đầu mỗi bo tay thành vòng, gập đôi theo chiều dọc. Kéo giãn bo cho bằng cửa tay trong lúc may."),
            (true, false) => pick(l, "Hem the opening of each sleeve. Gather the sleeve until it fits the cuff. Sew the cuff on, one end reaching 2 cm past the opening for the button, fold it in half to the inside, sew its ends and sew it down.", "May viền hai mép chỗ hở của mỗi tay. Rút chun cửa tay cho vừa măng sét. May măng sét vào, chừa một đầu dài hơn 2 cm để đính cúc, gập đôi vào trong, may hai đầu rồi may đè."),
        });
    }
    if m.has(Part::BandBack) {
        out.push(pick(l, "Join the hem bands at the sides, fold them in half lengthwise and stretch them to the lower edge while you sew them on.", "Nối các mảnh bo gấu ở hai sườn, gập đôi theo chiều dọc, kéo giãn cho bằng mép dưới áo rồi may vào."));
    }
    if m.has(Part::SkirtFront) {
        out.push(if m.slit { pick(l, "Sew the side seams of the skirt from the waist down to the dot where the slit starts.", "May hai đường sườn của phần váy, từ eo xuống tới chấm xẻ tà.") } else { pick(l, "Sew the side seams of the skirt.", "May hai đường sườn của phần váy.") });
        out.push(pick(l, "Join the skirt to the bodice at the waist, matching the sides and the centre front.", "Ráp váy vào thân áo ở eo, khớp hai sườn và giữa trước."));
    }
    if m.has(Part::LegFront) {
        out.push(pick(l, "Join each front leg to its back at the side and at the inner leg.", "Ráp mỗi ống quần trước với ống sau ở sườn ngoài và đường trong chân."));
        out.push(crotch(m, l));
        out.push(pick(l, "Join the legs to the bodice at the waist, matching the sides and the centre front.", "Ráp phần quần vào thân áo ở eo, khớp hai sườn và giữa trước."));
    }
    if m.has(Part::LegFront) && m.zip.is_some() {
        out.push(pick(l, "Sew the zip in at the centre back, from the neck down to the dot, and add the hook at the top.", "Tra khoá ở giữa lưng, từ cổ xuống tới phần trên chấm tròn, đính móc cài ở đầu khoá."));
    } else {
        zip(m, l, out);
    }
    if m.collar() && m.design.front() != Front::Whole {
        out.push(if m.has(Part::ShirtCollar) {
            pick(l, "Iron the interfacing onto one piece of the collar fall and one of the stand. Lay the two pieces of the fall good sides together, sew the ends and the outer edge, turn right side out and iron.", "Ép keo vào một mảnh lá cổ và một mảnh chân cổ. Úp hai mảnh lá cổ vào nhau, may hai đầu và cạnh ngoài, lộn ra rồi ủi.")
        } else {
            pick(l, "Iron the interfacing onto one collar piece. Lay the two pieces good sides together, sew the ends and the outer edge, turn right side out and iron.", "Ép keo vào một mảnh cổ. Úp hai mảnh vào nhau, may hai đầu và cạnh ngoài, lộn ra rồi ủi.")
        });
        if m.has(Part::ShirtCollar) {
            out.push(pick(l, "Put the collar fall between the two layers of the stand, middle on middle, its ends 1.5 cm from the ends of the stand. Sew along the top and both ends, turn right side out and iron.", "Đặt lá cổ vào giữa hai lớp chân cổ, khớp điểm giữa, hai đầu lá cổ cách hai đầu chân cổ 1,5 cm. May cạnh trên và hai đầu, lộn ra rồi ủi."));
        }
        out.push(if m.buttoned() {
            pick(l, "Sew the outer layer of the collar to the neck, its middle at the centre back, its marks at the middle lines of the fronts and its ends at the edges of the button stands. Fold the inner edge under and sew it down.", "May lớp cổ ngoài vào vòng cổ: giữa cổ ở giữa lưng, vạch dấu ở đường giữa của hai thân trước, hai đầu ở mép nẹp cúc. Gập mép lớp trong vào rồi may đè.")
        } else {
            pick(l, "Sew the outer layer of the collar to the neck, its middle at the centre back and its ends at the middle lines of the fronts. Fold the inner edge under and sew it down.", "May lớp cổ ngoài vào vòng cổ, giữa cổ ở giữa lưng, hai đầu ở đường giữa của hai thân trước. Gập mép lớp trong vào rồi may đè.")
        });
    } else if m.collar() && m.zip.is_some() {
        out.push(pick(l, "Iron the interfacing onto one collar piece. Sew the two collar pieces together along the top and both ends, turn them right side out and iron.", "Ép keo vào một mảnh cổ. Úp hai mảnh cổ vào nhau, may cạnh trên và hai đầu, lộn ra rồi ủi."));
        out.push(pick(l, "Sew the outer collar to the neck, its middle at the centre front and its ends at the zip. Fold the inner collar edge under and sew it down. Add the hook at the ends of the collar.", "May lớp cổ ngoài vào vòng cổ, giữa cổ ở giữa trước, hai đầu ở chỗ khoá. Gập mép lớp cổ trong vào rồi may đè. Đính móc cài ở hai đầu cổ."));
    } else if m.collar() {
        out.push(pick(l, "Sew the ends of each collar piece together into a ring. Sew the two rings together along the top, turn them right side out and iron.", "May nối hai đầu của từng mảnh cổ thành vòng. May hai vòng với nhau ở cạnh trên, lộn ra rồi ủi."));
        out.push(pick(l, "Sew the outer collar to the neck, its seam at the centre back. Fold the inner collar edge under and sew it down.", "May lớp cổ ngoài vào vòng cổ, đường nối nằm ở giữa lưng. Gập mép lớp cổ trong vào rồi may đè."));
    }
    if m.hood() {
        out.push(pick(l, "Sew the two hood pieces together over the head, from the forehead to the nape. Turn the front edge in 5 mm and then 2 cm and sew it.", "Ráp hai mảnh mũ dọc đỉnh đầu, từ trán ra gáy. Gập mép trước của mũ vào 5 mm rồi 2 cm và may."));
        out.push(pick(l, "Sew the hood to the neck: its seam at the centre back, its marks at the shoulder seams, its front edges at the centre front.", "May mũ vào vòng cổ: đường nối ở giữa lưng, vạch dấu khớp đường vai, hai mép trước gặp nhau ở giữa trước."));
    }
    if m.design.front() == Front::Zip {
        out.push(pick(l, "Sew one half of the zip that comes apart to each front edge, 1.5 cm from the edge, from the lower edge up to the neck.", "May mỗi nửa khoá tách rời vào một mép thân trước, cách mép 1,5 cm, từ gấu lên tới cổ."));
    }
    if m.slit {
        out.push(pick(l, "Fold the slit edges in twice, 7 mm each time, and sew them down.", "Gập mép tà vào hai lần, mỗi lần 7 mm, rồi may đè."));
    }
}

fn zip(m: &Make, l: Lang, out: &mut Vec<&str>) {
    let banded = m.collar() || m.has(Part::Waistband);
    match (m.zip, m.apart) {
        (None, _) => {}
        (Some(_), true) => out.push(pick(l, "Sew one half of the zip to each edge of the centre back, 1.5 cm from the edge, from the neck to the hem.", "May mỗi nửa khoá vào một mép giữa lưng, cách mép 1,5 cm, từ cổ xuống tới gấu.")),
        (Some(_), false) if banded => out.push(pick(l, "Sew the centre back from the dot down, 1.5 cm from the edge. Sew the zip in above the dot.", "May giữa lưng từ chấm tròn trở xuống, cách mép 1,5 cm. Tra khoá ở phần trên chấm.")),
        (Some(_), false) => out.push(pick(l, "Sew the centre back from the dot down, 1.5 cm from the edge. Sew the zip in above the dot and add the hook at the top.", "May giữa lưng từ chấm tròn trở xuống, cách mép 1,5 cm. Tra khoá ở phần trên chấm, đính móc cài ở đầu khoá.")),
    }
}

fn skirt(m: &Make, l: Lang, out: &mut Vec<&str>) {
    if m.design.kind == Kind::Pleated {
        out.push(pick(l, "Turn the lower edge of each piece up {hem} and sew it now, while the cloth is flat.", "Gập gấu mỗi mảnh lên {hem} rồi may ngay, lúc vải còn phẳng."));
        out.push(pick(l, "Iron the pleats: fold outwards along the long-dashed lines and inwards along the short-dashed ones, so that each pleat lies flat in three layers. The pleats of the two halves of a piece turn away from its middle. Sew across them 8 mm from the top; the top is now as long as its part of the waistband.", "Ủi ly: gấp nếp nổi ra ngoài theo đường gạch dài, gấp nếp chìm vào trong theo đường gạch ngắn, để mỗi ly nằm phẳng thành ba lớp. Ly ở hai nửa mỗi mảnh ngả ra hai phía từ giữa. May lược ngang ly, cách mép trên 8 mm; lúc này mép trên dài vừa bằng phần cạp của nó."));
    }
    zip(m, l, out);
    out.push(if m.slit { pick(l, "Sew the side seams from the waist down to the dot where the slit starts.", "May hai đường sườn từ eo xuống tới chấm xẻ tà.") } else { pick(l, "Sew the side seams.", "May hai đường sườn.") });
    if m.has(Part::TierFront) {
        out.push(pick(l, "Join each lower tier at the sides into a ring. Sew two rows of long stitches along its upper edge, pull the threads until it fits the hem above it, spread the gathers evenly and sew the tiers together, from the top down.", "Ráp hai sườn của mỗi tầng dưới thành vòng. May hai hàng mũi thưa dọc mép trên, rút chỉ cho vừa mép tầng phía trên, chia đều độ nhún rồi ráp các tầng, làm từ trên xuống."));
    }
    if m.zip.is_some() {
        out.push(pick(l, "Iron the interfacing onto one waistband piece. Sew the two pieces together along the top and both ends. Turn right side out and iron.", "Ép keo vào một mảnh cạp. May hai mảnh cạp với nhau ở cạnh trên và hai đầu. Lộn ra rồi ủi."));
        out.push(pick(l, "Sew the outer waistband to the waist, its middle at the centre front and its other marks at the side seams. Fold the inner edge under and sew it down. Add the hook at the ends.", "May lớp cạp ngoài vào eo, giữa cạp ở giữa trước, hai vạch còn lại ở hai đường sườn. Gập mép lớp trong vào rồi may đè. Đính móc cài ở hai đầu cạp."));
    } else {
        out.push(pick(l, "Sew the ends of each waistband piece together into a ring. Sew the two rings together along the top. Turn right side out and iron.", "May nối hai đầu của từng mảnh cạp thành vòng. May hai vòng với nhau ở cạnh trên. Lộn ra rồi ủi."));
        out.push(pick(l, "Sew the outer waistband to the waist, its seam at the centre back and its marks at the side seams. Fold the inner edge under and sew it down.", "May lớp cạp ngoài vào eo, đường nối ở giữa sau, hai vạch ở hai đường sườn. Gập mép lớp trong vào rồi may đè."));
    }
    if m.slit {
        out.push(pick(l, "Fold the slit edges in twice, 7 mm each time, and sew them down.", "Gập mép tà vào hai lần, mỗi lần 7 mm, rồi may đè."));
    }
}

/// The crotch seam, up to the zip where there is one.
fn crotch(m: &Make, l: Lang) -> &'static str {
    if m.zip.is_some() {
        pick(l, "Put one leg inside the other, good sides together, and sew the crotch seam from the front waist round to the dot at the back.", "Lồng ống này vào ống kia, mặt phải áp nhau, may đường đáy từ eo trước vòng ra tới chấm tròn ở phía sau.")
    } else {
        pick(l, "Put one leg inside the other, good sides together, and sew the crotch seam from the front waist to the back waist.", "Lồng ống này vào ống kia, mặt phải áp nhau, may đường đáy từ eo trước vòng ra eo sau.")
    }
}

fn trousers(m: &Make, l: Lang, out: &mut Vec<&str>) {
    out.push(pick(l, "Join each front to its back at the side and at the inner leg.", "Ráp mỗi mảnh trước với mảnh sau ở sườn ngoài và ở đường trong chân."));
    out.push(crotch(m, l));
    if m.zip.is_some() {
        out.push(pick(l, "Sew the zip in above the dot at the centre back.", "Tra khoá vào giữa lưng, ở phần trên chấm tròn."));
        out.push(pick(l, "Sew the ribbon along the waist 1 cm from the edge, turn it inside and catch it at the seams. Add the hook.", "May dây băng dọc eo, cách mép 1 cm, lật vào trong rồi may giữ ở các đường ráp. Đính móc cài."));
    } else {
        out.push(pick(l, "Fold the waist in 5 mm and then 3 cm, and sew it leaving a gap. Thread the elastic through, try it on, join its ends and close the gap.", "Gập mép eo vào 5 mm rồi 3 cm, may lại và chừa một khe. Luồn thun, mặc thử cho vừa, nối hai đầu thun rồi may kín khe."));
    }
    if m.has(Part::LegCuff) {
        out.push(pick(l, "Sew the ends of each ankle cuff together into a ring and fold it in half lengthwise. Stretch it to the edge of the leg while you sew it on.", "May nối hai đầu mỗi bo ống thành vòng, gập đôi theo chiều dọc. Kéo giãn bo cho bằng gấu ống trong lúc may."));
    }
}
