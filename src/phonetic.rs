//! Small in-memory Bengali phonetic converter used by the first native TSF port.
//! It deliberately has no database, file I/O, global hook, or synthetic key injection.

#[derive(Clone, Copy)]
enum Token {
    Vowel(&'static str, &'static str),
    Consonant(&'static str),
}

const TOKENS: &[(&str, Token)] = &[
    ("chh", Token::Consonant("ছ")),
    ("ksh", Token::Consonant("ক্ষ")),
    ("kh", Token::Consonant("খ")),
    ("gh", Token::Consonant("ঘ")),
    ("ch", Token::Consonant("চ")),
    ("jh", Token::Consonant("ঝ")),
    ("th", Token::Consonant("থ")),
    ("dh", Token::Consonant("ধ")),
    ("ph", Token::Consonant("ফ")),
    ("bh", Token::Consonant("ভ")),
    ("sh", Token::Consonant("শ")),
    ("ng", Token::Consonant("ঙ")),
    ("ny", Token::Consonant("ঞ")),
    ("aa", Token::Vowel("আ", "া")),
    ("ii", Token::Vowel("ঈ", "ী")),
    ("uu", Token::Vowel("ঊ", "ূ")),
    ("oi", Token::Vowel("ঐ", "ৈ")),
    ("ou", Token::Vowel("ঔ", "ৌ")),
    ("a", Token::Vowel("আ", "া")),
    ("i", Token::Vowel("ই", "ি")),
    ("u", Token::Vowel("উ", "ু")),
    ("e", Token::Vowel("এ", "ে")),
    ("o", Token::Vowel("ও", "ো")),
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

pub fn transliterate_word(input: &str) -> Option<String> {
    if input.is_empty() || input.len() > 96 || !input.is_ascii() {
        return None;
    }

    let word = input.to_ascii_lowercase();
    let common = match word.as_str() {
        "ami" => Some("আমি"),
        "tumi" => Some("তুমি"),
        "amra" => Some("আমরা"),
        "tomra" => Some("তোমরা"),
        "bangla" => Some("বাংলা"),
        "banglay" => Some("বাংলায়"),
        "bangladesh" => Some("বাংলাদেশ"),
        "bhasha" => Some("ভাষা"),
        "bhalo" | "valo" => Some("ভালো"),
        "bhalobasha" => Some("ভালোবাসা"),
        "amar" => Some("আমার"),
        "tomar" => Some("তোমার"),
        "kemon" => Some("কেমন"),
        "ki" => Some("কি"),
        "korbo" => Some("করব"),
        "kori" => Some("করি"),
        "koro" => Some("করো"),
        "lekha" => Some("লেখা"),
        "boi" => Some("বই"),
        "suborno" => Some("সুবর্ণ"),
        "dhonnobad" => Some("ধন্যবাদ"),
        "shubho" => Some("শুভ"),
        "sokal" => Some("সকাল"),
        "rat" => Some("রাত"),
        _ => None,
    };
    if let Some(value) = common {
        return Some(value.to_owned());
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
                output.push_str(if previous_was_consonant { sign } else { independent });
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
        assert_eq!(transliterate_word("dhonnobad").as_deref(), Some("ধন্যবাদ"));
    }

    #[test]
    fn converts_basic_phonetic_sequences() {
        assert_eq!(transliterate_word("ka").as_deref(), Some("কা"));
        assert_eq!(transliterate_word("ki").as_deref(), Some("কি"));
        assert_eq!(transliterate_word("kri").as_deref(), Some("ক্রি"));
    }

    #[test]
    fn rejects_empty_non_ascii_and_oversized_input() {
        assert_eq!(transliterate_word(""), None);
        assert_eq!(transliterate_word("বাংলা"), None);
        assert_eq!(transliterate_word(&"a".repeat(97)), None);
    }
}
