/// Letters with a Vietnamese shape, their plain letter, and their five toned forms: grave, acute, hook, tilde, dot.
const LETTERS: [(char, char, &str); 13] = [
    ('a', 'a', "àáảãạ"),
    ('ă', 'a', "ằắẳẵặ"),
    ('â', 'a', "ầấẩẫậ"),
    ('e', 'e', "èéẻẽẹ"),
    ('ê', 'e', "ềếểễệ"),
    ('i', 'i', "ìíỉĩị"),
    ('o', 'o', "òóỏõọ"),
    ('ô', 'o', "ồốổỗộ"),
    ('ơ', 'o', "ờớởỡợ"),
    ('u', 'u', "ùúủũụ"),
    ('ư', 'u', "ừứửữự"),
    ('y', 'y', "ỳýỷỹỵ"),
    ('đ', 'd', ""),
];

const TONES: [char; 5] = ['\u{300}', '\u{301}', '\u{309}', '\u{303}', '\u{323}'];

fn shaped(base: char, mark: char) -> Option<char> {
    Some(match (base, mark) {
        ('a', '\u{306}') => 'ă',
        ('a', '\u{302}') => 'â',
        ('e', '\u{302}') => 'ê',
        ('o', '\u{302}') => 'ô',
        ('o', '\u{31b}') => 'ơ',
        ('u', '\u{31b}') => 'ư',
        _ => return None,
    })
}

/// One written word, read so that composed and combining marks agree and so that a tone counts wherever in the
/// word it was typed ("xoè" and "xòe").
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spelt {
    letters: String,
    tone: usize,
    pub plain: String,
}

impl Spelt {
    pub fn new(word: &str) -> Spelt {
        let mut letters: Vec<char> = Vec::new();
        let mut tone = 0;
        for c in word.chars().flat_map(char::to_lowercase) {
            if let Some(t) = TONES.iter().position(|m| *m == c) {
                tone = t + 1;
            } else if ('\u{300}'..='\u{36f}').contains(&c) {
                if let Some(last) = letters.last_mut() {
                    *last = shaped(*last, c).unwrap_or(*last);
                }
            } else if let Some((letter, t)) = LETTERS.iter().find_map(|l| l.2.chars().position(|x| x == c).map(|t| (l.0, t))) {
                letters.push(letter);
                tone = t + 1;
            } else {
                letters.push(c);
            }
        }
        let plain = letters.iter().map(|c| LETTERS.iter().find(|l| l.0 == *c).map_or(*c, |l| l.1)).collect();
        Spelt { letters: letters.into_iter().collect(), tone, plain }
    }

    pub fn marked(&self) -> bool {
        self.tone > 0 || self.letters != self.plain
    }

    /// Whether this word, typed in a text that uses marks or not, is the dictionary word.
    pub fn is(&self, word: &Spelt, text_marked: bool) -> bool {
        if text_marked {
            self.letters == word.letters && self.tone == word.tone
        } else {
            self.plain == word.plain
        }
    }
}

/// Lower case without Vietnamese or other combining marks, so "Áo Dài" and "ao dai" read the same.
pub fn fold(text: &str) -> String {
    Spelt::new(text).plain
}
