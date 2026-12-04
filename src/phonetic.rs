//! Minimal database-free phonetic conversion core.
//!
//! This first release intentionally supports a small built-in word list and
//! a limited token parser. It is not advertised as Avro-compatible.

#[derive(Clone, Copy)]
enum Token {
    Vowel(&'static str, &'static str),
    Consonant(&'static str),
}

const TOKENS: &[(&str, Token)] = &[
    ("chh", Token::Consonant("ছ")),
    ("kSh", Token::Consonant("ক্ষ")),
    ("aa", Token::Vowel("আ", "া")),
    ("ii", Token::Vowel("ঈ", "ী")),
    ("uu", Token::Vowel("ঊ", "ূ")),
    ("oi", Token::Vowel("ঐ", "ৈ")),
    ("ou", Token::Vowel("ঔ", "ৌ")),
    ("kh", Token::Consonant("খ")),
    ("gh", Token::Consonant("ঘ")),
    ("ch", Token::Consonant("ছ")),
    ("jh", Token::Consonant("ঝ")),
    ("Th", Token::Consonant("ঠ")),
    ("Dh", Token::Consonant("ঢ")),
    ("th", Token::Consonant("থ")),
    ("dh", Token::Consonant("ধ")),
    ("ph", Token::Consonant("ফ")),
    ("bh", Token::Consonant("ভ")),
    ("sh", Token::Consonant("শ")),
    ("ng", Token::Consonant("ঙ")),
    ("ny", Token::Consonant("ঞ")),
    ("a", Token::Vowel("আ", "া")),
    ("i", Token::Vowel("ই", "ি")),
    ("u", Token::Vowel("উ", "ু")),
    ("e", Token::Vowel("এ", "ে")),
    ("o", Token::Vowel("ও", "ো")),
    ("T", Token::Consonant("ট")),
    ("D", Token::Consonant("ড")),
    ("N", Token::Consonant("ণ")),
    ("S", Token::Consonant("ষ")),
    ("k", Token::Consonant("ক")),
    ("g", Token::Consonant("গ")),
    ("c", Token::Consonant("চ")),
    ("j", Token::Consonant("জ")),
    ("t", Token::Consonant("ত")),
    ("d", Token::Consonant("দ")),
    ("n", Token::Consonant("ন")),
    ("p", Token::Consonant("প")),
    ("b", Token::Consonant("ব")),
    ("m", Token::Consonant("ম")),
    ("r", Token::Consonant("র")),
    ("l", Token::Consonant("ল")),
    ("s", Token::Consonant("স")),
    ("h", Token::Consonant("হ")),
    ("y", Token::Consonant("য়")),
    ("z", Token::Consonant("য")),
    ("f", Token::Consonant("ফ")),
    ("v", Token::Consonant("ভ")),
    ("w", Token::Consonant("ও")),
    ("q", Token::Consonant("ক")),
    ("x", Token::Consonant("ক্স")),
];

pub fn transliterate_word(word: &str) -> Option<String> {
    if word.is_empty() || word.len() > 48 || !word.is_ascii() {
        return None;
    }

    let normalized = word.to_ascii_lowercase();
    let common = match normalized.as_str() {
        "ami" => Some("আমি"),
        "tumi" => Some("তুমি"),
        "bangla" => Some("বাংলা"),
        "banglay" => Some("বাংলায়"),
        "bhasha" => Some("ভাষা"),
        "bhalo" | "valo" => Some("ভালো"),
        "bhalobasha" => Some("ভালোবাসা"),
        "amar" => Some("আমার"),
        "tomar" => Some("তোমার"),
        "kemon" => Some("কেমন"),
        "ki" => Some("কি"),
        "korbo" => Some("করব"),
        "lekha" => Some("লেখা"),
        "boi" => Some("বই"),
        "suborno" => Some("সুবর্ণ"),
        "bangladesh" => Some("বাংলাদেশ"),
        _ => None,
    };
    if let Some(value) = common {
        return Some(value.to_owned());
    }

    if !word
        .chars()
        .all(|character| character.is_ascii_alphabetic())
    {
        return None;
    }

    let mut output = String::new();
    let mut position = 0;
    let mut previous_was_consonant = false;

    while position < word.len() {
        let remaining = &word[position..];
        let (length, token) = TOKENS
            .iter()
            .find(|(spelling, _)| remaining.starts_with(spelling))
            .map(|(spelling, token)| (spelling.len(), *token))?;

        match token {
            Token::Vowel(independent, sign) => {
                if previous_was_consonant {
                    output.push_str(sign);
                } else {
                    output.push_str(independent);
                }
                previous_was_consonant = false;
            }
            Token::Consonant(letter) => {
                if previous_was_consonant {
                    output.push('্');
                }
                output.push_str(letter);
                previous_was_consonant = true;
            }
        }
        position += length;
    }

    (!output.is_empty()).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::transliterate_word;

    #[test]
    fn converts_common_words() {
        assert_eq!(transliterate_word("ami").as_deref(), Some("আমি"));
        assert_eq!(transliterate_word("tumi").as_deref(), Some("তুমি"));
        assert_eq!(transliterate_word("bangla").as_deref(), Some("বাংলা"));
        assert_eq!(transliterate_word("bhasha").as_deref(), Some("ভাষা"));
        assert_eq!(transliterate_word("bhalobasha").as_deref(), Some("ভালোবাসা"));
    }

    #[test]
    fn parses_basic_vowel_signs_and_conjuncts() {
        assert_eq!(transliterate_word("ka").as_deref(), Some("কা"));
        assert_eq!(transliterate_word("ki").as_deref(), Some("কি"));
        assert_eq!(transliterate_word("kri").as_deref(), Some("ক্রি"));
        assert_eq!(transliterate_word("Th").as_deref(), Some("ঠ"));
    }

    #[test]
    fn leaves_unsupported_input_unchanged() {
        assert_eq!(transliterate_word("hello123"), None);
        assert_eq!(transliterate_word(""), None);
        assert_eq!(transliterate_word("অ"), None);
    }

    #[test]
    fn rejects_oversized_words() {
        assert_eq!(transliterate_word(&"a".repeat(49)), None);
    }
}
