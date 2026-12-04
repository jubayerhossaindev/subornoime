//! Rule-based Suborno phonetic parser.
//!
//! This is the first Rust port of the shared C++ phonetic tokenizer/parser.
//! Matching is exact-case and longest-token-first. It intentionally contains
//! no word-specific transliteration shortcuts.

use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TokenKind {
    Vowel,
    Consonant,
    NasalN,
    NasalNg,
    Anusvara,
    Visarga,
    Cluster,
}

#[derive(Clone, Copy, Debug)]
struct TokenDef {
    input: &'static str,
    kind: TokenKind,
    output: &'static str,
    dependent: &'static str,
}

const TOKENS: &[TokenDef] = &[
    TokenDef {
        input: "chh",
        kind: TokenKind::Consonant,
        output: "ছ",
        dependent: "",
    },
    TokenDef {
        input: "ksh",
        kind: TokenKind::Cluster,
        output: "ক্ষ",
        dependent: "",
    },
    TokenDef {
        input: "kkh",
        kind: TokenKind::Cluster,
        output: "ক্ষ",
        dependent: "",
    },
    TokenDef {
        input: "jny",
        kind: TokenKind::Cluster,
        output: "জ্ঞ",
        dependent: "",
    },
    TokenDef {
        input: "Th",
        kind: TokenKind::Consonant,
        output: "ঠ",
        dependent: "",
    },
    TokenDef {
        input: "Dh",
        kind: TokenKind::Consonant,
        output: "ঢ",
        dependent: "",
    },
    TokenDef {
        input: "Rh",
        kind: TokenKind::Consonant,
        output: "ঢ\u{09BC}",
        dependent: "",
    },
    TokenDef {
        input: "Ch",
        kind: TokenKind::Consonant,
        output: "ছ",
        dependent: "",
    },
    TokenDef {
        input: "Gh",
        kind: TokenKind::Consonant,
        output: "ঘ",
        dependent: "",
    },
    TokenDef {
        input: "Jh",
        kind: TokenKind::Consonant,
        output: "ঝ",
        dependent: "",
    },
    TokenDef {
        input: "Kh",
        kind: TokenKind::Consonant,
        output: "খ",
        dependent: "",
    },
    TokenDef {
        input: "Ph",
        kind: TokenKind::Consonant,
        output: "ফ",
        dependent: "",
    },
    TokenDef {
        input: "Bh",
        kind: TokenKind::Consonant,
        output: "ভ",
        dependent: "",
    },
    TokenDef {
        input: "aa",
        kind: TokenKind::Vowel,
        output: "আ",
        dependent: "া",
    },
    TokenDef {
        input: "ii",
        kind: TokenKind::Vowel,
        output: "ঈ",
        dependent: "ী",
    },
    TokenDef {
        input: "ee",
        kind: TokenKind::Vowel,
        output: "ঈ",
        dependent: "ী",
    },
    TokenDef {
        input: "uu",
        kind: TokenKind::Vowel,
        output: "ঊ",
        dependent: "ূ",
    },
    TokenDef {
        input: "oo",
        kind: TokenKind::Vowel,
        output: "ঊ",
        dependent: "ূ",
    },
    TokenDef {
        input: "rri",
        kind: TokenKind::Vowel,
        output: "ঋ",
        dependent: "ৃ",
    },
    TokenDef {
        input: "oi",
        kind: TokenKind::Vowel,
        output: "ঐ",
        dependent: "ৈ",
    },
    TokenDef {
        input: "ai",
        kind: TokenKind::Vowel,
        output: "ঐ",
        dependent: "ৈ",
    },
    TokenDef {
        input: "ou",
        kind: TokenKind::Vowel,
        output: "ঔ",
        dependent: "ৌ",
    },
    TokenDef {
        input: "au",
        kind: TokenKind::Vowel,
        output: "ঔ",
        dependent: "ৌ",
    },
    TokenDef {
        input: "kh",
        kind: TokenKind::Consonant,
        output: "খ",
        dependent: "",
    },
    TokenDef {
        input: "gh",
        kind: TokenKind::Consonant,
        output: "ঘ",
        dependent: "",
    },
    TokenDef {
        input: "ch",
        kind: TokenKind::Consonant,
        output: "ছ",
        dependent: "",
    },
    TokenDef {
        input: "jh",
        kind: TokenKind::Consonant,
        output: "ঝ",
        dependent: "",
    },
    TokenDef {
        input: "ny",
        kind: TokenKind::Consonant,
        output: "ঞ",
        dependent: "",
    },
    TokenDef {
        input: "th",
        kind: TokenKind::Consonant,
        output: "থ",
        dependent: "",
    },
    TokenDef {
        input: "dh",
        kind: TokenKind::Consonant,
        output: "ধ",
        dependent: "",
    },
    TokenDef {
        input: "ph",
        kind: TokenKind::Consonant,
        output: "ফ",
        dependent: "",
    },
    TokenDef {
        input: "bh",
        kind: TokenKind::Consonant,
        output: "ভ",
        dependent: "",
    },
    TokenDef {
        input: "ng",
        kind: TokenKind::NasalNg,
        output: "ং",
        dependent: "ঙ",
    },
    TokenDef {
        input: "gy",
        kind: TokenKind::Cluster,
        output: "জ্ঞ",
        dependent: "",
    },
    TokenDef {
        input: "jn",
        kind: TokenKind::Cluster,
        output: "জ্ঞ",
        dependent: "",
    },
    TokenDef {
        input: "rh",
        kind: TokenKind::Consonant,
        output: "র্হ",
        dependent: "",
    },
    TokenDef {
        input: "sh",
        kind: TokenKind::Consonant,
        output: "শ",
        dependent: "",
    },
    TokenDef {
        input: "Sh",
        kind: TokenKind::Consonant,
        output: "ষ",
        dependent: "",
    },
    TokenDef {
        input: "a",
        kind: TokenKind::Vowel,
        output: "আ",
        dependent: "া",
    },
    TokenDef {
        input: "ô",
        kind: TokenKind::Vowel,
        output: "অ",
        dependent: "",
    },
    TokenDef {
        input: "O",
        kind: TokenKind::Vowel,
        output: "অ",
        dependent: "",
    },
    TokenDef {
        input: "i",
        kind: TokenKind::Vowel,
        output: "ই",
        dependent: "ি",
    },
    TokenDef {
        input: "u",
        kind: TokenKind::Vowel,
        output: "উ",
        dependent: "ু",
    },
    TokenDef {
        input: "e",
        kind: TokenKind::Vowel,
        output: "এ",
        dependent: "ে",
    },
    TokenDef {
        input: "o",
        kind: TokenKind::Vowel,
        output: "ও",
        dependent: "ো",
    },
    TokenDef {
        input: "w",
        kind: TokenKind::Vowel,
        output: "ও",
        dependent: "ো",
    },
    TokenDef {
        input: "W",
        kind: TokenKind::Vowel,
        output: "ও",
        dependent: "ো",
    },
    TokenDef {
        input: "x",
        kind: TokenKind::Cluster,
        output: "ক্ষ",
        dependent: "",
    },
    TokenDef {
        input: "k",
        kind: TokenKind::Consonant,
        output: "ক",
        dependent: "",
    },
    TokenDef {
        input: "q",
        kind: TokenKind::Consonant,
        output: "ক",
        dependent: "",
    },
    TokenDef {
        input: "g",
        kind: TokenKind::Consonant,
        output: "গ",
        dependent: "",
    },
    TokenDef {
        input: "c",
        kind: TokenKind::Consonant,
        output: "চ",
        dependent: "",
    },
    TokenDef {
        input: "j",
        kind: TokenKind::Consonant,
        output: "জ",
        dependent: "",
    },
    TokenDef {
        input: "z",
        kind: TokenKind::Consonant,
        output: "জ",
        dependent: "",
    },
    TokenDef {
        input: "T",
        kind: TokenKind::Consonant,
        output: "ট",
        dependent: "",
    },
    TokenDef {
        input: "D",
        kind: TokenKind::Consonant,
        output: "ড",
        dependent: "",
    },
    TokenDef {
        input: "N",
        kind: TokenKind::Consonant,
        output: "ণ",
        dependent: "",
    },
    TokenDef {
        input: "t",
        kind: TokenKind::Consonant,
        output: "ত",
        dependent: "",
    },
    TokenDef {
        input: "d",
        kind: TokenKind::Consonant,
        output: "দ",
        dependent: "",
    },
    TokenDef {
        input: "n",
        kind: TokenKind::NasalN,
        output: "ন",
        dependent: "ং",
    },
    TokenDef {
        input: "p",
        kind: TokenKind::Consonant,
        output: "প",
        dependent: "",
    },
    TokenDef {
        input: "f",
        kind: TokenKind::Consonant,
        output: "ফ",
        dependent: "",
    },
    TokenDef {
        input: "b",
        kind: TokenKind::Consonant,
        output: "ব",
        dependent: "",
    },
    TokenDef {
        input: "v",
        kind: TokenKind::Consonant,
        output: "ভ",
        dependent: "",
    },
    TokenDef {
        input: "m",
        kind: TokenKind::Consonant,
        output: "ম",
        dependent: "",
    },
    TokenDef {
        input: "y",
        kind: TokenKind::Consonant,
        output: "য",
        dependent: "",
    },
    TokenDef {
        input: "Y",
        kind: TokenKind::Consonant,
        output: "য\u{09BC}",
        dependent: "",
    },
    TokenDef {
        input: "r",
        kind: TokenKind::Consonant,
        output: "র",
        dependent: "",
    },
    TokenDef {
        input: "R",
        kind: TokenKind::Consonant,
        output: "ড\u{09BC}",
        dependent: "",
    },
    TokenDef {
        input: "l",
        kind: TokenKind::Consonant,
        output: "ল",
        dependent: "",
    },
    TokenDef {
        input: "s",
        kind: TokenKind::Consonant,
        output: "স",
        dependent: "",
    },
    TokenDef {
        input: "h",
        kind: TokenKind::Consonant,
        output: "হ",
        dependent: "",
    },
    TokenDef {
        input: "M",
        kind: TokenKind::Anusvara,
        output: "ং",
        dependent: "",
    },
    TokenDef {
        input: "H",
        kind: TokenKind::Visarga,
        output: "ঃ",
        dependent: "",
    },
    TokenDef {
        input: "^",
        kind: TokenKind::Anusvara,
        output: "ঁ",
        dependent: "",
    },
    TokenDef {
        input: "A",
        kind: TokenKind::Vowel,
        output: "আ",
        dependent: "া",
    },
    TokenDef {
        input: "B",
        kind: TokenKind::Consonant,
        output: "ব",
        dependent: "",
    },
    TokenDef {
        input: "C",
        kind: TokenKind::Consonant,
        output: "চ",
        dependent: "",
    },
    TokenDef {
        input: "E",
        kind: TokenKind::Vowel,
        output: "এ",
        dependent: "ে",
    },
    TokenDef {
        input: "F",
        kind: TokenKind::Consonant,
        output: "ফ",
        dependent: "",
    },
    TokenDef {
        input: "G",
        kind: TokenKind::Consonant,
        output: "গ",
        dependent: "",
    },
    TokenDef {
        input: "I",
        kind: TokenKind::Vowel,
        output: "ই",
        dependent: "ি",
    },
    TokenDef {
        input: "J",
        kind: TokenKind::Consonant,
        output: "জ",
        dependent: "",
    },
    TokenDef {
        input: "K",
        kind: TokenKind::Consonant,
        output: "ক",
        dependent: "",
    },
    TokenDef {
        input: "L",
        kind: TokenKind::Consonant,
        output: "ল",
        dependent: "",
    },
    TokenDef {
        input: "P",
        kind: TokenKind::Consonant,
        output: "প",
        dependent: "",
    },
    TokenDef {
        input: "Q",
        kind: TokenKind::Consonant,
        output: "ক",
        dependent: "",
    },
    TokenDef {
        input: "S",
        kind: TokenKind::Consonant,
        output: "স",
        dependent: "",
    },
    TokenDef {
        input: "U",
        kind: TokenKind::Vowel,
        output: "উ",
        dependent: "ু",
    },
    TokenDef {
        input: "V",
        kind: TokenKind::Consonant,
        output: "ভ",
        dependent: "",
    },
    TokenDef {
        input: "X",
        kind: TokenKind::Cluster,
        output: "ক্ষ",
        dependent: "",
    },
    TokenDef {
        input: "Z",
        kind: TokenKind::Consonant,
        output: "জ",
        dependent: "",
    },
];

const BENGALI_DIGITS: [&str; 10] = ["০", "১", "২", "৩", "৪", "৫", "৬", "৭", "৮", "৯"];
const VIRAMA: &str = "্";
const NUKTA: &str = "়";
const ZWNJ: &str = "\u{200C}";
const ZWJ: &str = "\u{200D}";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ParserState {
    Boundary,
    ConsonantRun,
    AfterVowel,
    ExplicitHalant,
}

#[derive(Clone, Copy)]
enum Control {
    Boundary,
    Danda,
    DoubleDanda,
    Halant,
    HalantZwnj,
    HalantZwj,
    Zwnj,
    Zwj,
    Nukta,
    Khanda,
}

#[derive(Clone)]
struct AmbiguitySite {
    offset: usize,
    byte_length: usize,
    alternatives: Vec<Vec<TokenDef>>,
}

#[derive(Clone)]
struct CandidatePath {
    choices: Vec<usize>,
    penalty: usize,
    first_alternative: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ParseStatus {
    pub pending: bool,
    pub literal_passthrough: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseResult {
    pub text: String,
    pub status: ParseStatus,
}

fn match_token(input: &str, offset: usize) -> Option<(TokenDef, usize)> {
    let rest = input.get(offset..)?;
    TOKENS
        .iter()
        .copied()
        .filter(|token| rest.starts_with(token.input))
        .max_by_key(|token| token.input.len())
        .map(|token| (token, token.input.len()))
}

fn is_velar_token(input: &str, offset: usize) -> bool {
    match_token(input, offset)
        .is_some_and(|(token, _)| matches!(token.input, "k" | "kh" | "g" | "gh"))
}

fn alternatives_for(token: TokenDef) -> Vec<Vec<TokenDef>> {
    let find = |name: &str| {
        TOKENS
            .iter()
            .copied()
            .find(|candidate| candidate.input == name)
    };
    match token.input {
        "ch" => vec![
            vec![
                find("c").expect("registered token"),
                find("h").expect("registered token"),
            ],
            vec![TokenDef {
                input: "ch",
                kind: TokenKind::Consonant,
                output: "চ",
                dependent: "",
            }],
        ],
        "sh" => vec![
            vec![TokenDef {
                input: "sh",
                kind: TokenKind::Consonant,
                output: "ষ",
                dependent: "",
            }],
            vec![
                find("s").expect("registered token"),
                find("h").expect("registered token"),
            ],
        ],
        "chh" => vec![vec![
            find("ch").expect("registered token"),
            find("h").expect("registered token"),
        ]],
        "ksh" => vec![vec![
            find("k").expect("registered token"),
            find("sh").expect("registered token"),
        ]],
        "kkh" => vec![vec![
            find("k").expect("registered token"),
            find("kh").expect("registered token"),
        ]],
        "ai" => vec![vec![
            find("a").expect("registered token"),
            find("i").expect("registered token"),
        ]],
        "oi" => vec![vec![
            find("o").expect("registered token"),
            find("i").expect("registered token"),
        ]],
        "au" => vec![vec![
            find("a").expect("registered token"),
            find("u").expect("registered token"),
        ]],
        "ou" => vec![vec![
            find("o").expect("registered token"),
            find("u").expect("registered token"),
        ]],
        _ => Vec::new(),
    }
}

fn append_consonant(
    output: &str,
    text: &mut String,
    state: &mut ParserState,
    can_nukta: &mut bool,
    nukta_eligible: bool,
) {
    if *state == ParserState::ConsonantRun {
        text.push_str(VIRAMA);
    }
    text.push_str(output);
    *state = ParserState::ConsonantRun;
    *can_nukta = nukta_eligible;
}

fn append_sign(output: &str, text: &mut String, state: &mut ParserState, can_nukta: &mut bool) {
    text.push_str(output);
    *state = ParserState::AfterVowel;
    *can_nukta = false;
}

fn process_token(
    token: TokenDef,
    input: &str,
    next_offset: usize,
    text: &mut String,
    state: &mut ParserState,
    can_nukta: &mut bool,
) {
    match token.kind {
        TokenKind::Vowel => {
            if *state == ParserState::ConsonantRun {
                text.push_str(token.dependent);
            } else {
                text.push_str(token.output);
            }
            *state = ParserState::AfterVowel;
            *can_nukta = false;
        }
        TokenKind::Consonant | TokenKind::Cluster => {
            append_consonant(
                token.output,
                text,
                state,
                can_nukta,
                !matches!(token.input, "R" | "Rh" | "Y"),
            );
        }
        TokenKind::NasalNg => {
            let next = match_token(input, next_offset);
            let next_is_vowel_or_velar = next.is_some_and(|(following, _)| {
                following.kind == TokenKind::Vowel || is_velar_token(input, next_offset)
            });
            let word_final_after_boundary = next.is_none()
                && !matches!(*state, ParserState::ConsonantRun | ParserState::AfterVowel);
            if next_is_vowel_or_velar || word_final_after_boundary {
                append_consonant(token.dependent, text, state, can_nukta, true);
            } else {
                append_sign(token.output, text, state, can_nukta);
            }
        }
        TokenKind::NasalN => {
            if is_velar_token(input, next_offset) {
                append_sign(token.dependent, text, state, can_nukta);
            } else {
                append_consonant(token.output, text, state, can_nukta, true);
            }
        }
        TokenKind::Anusvara | TokenKind::Visarga => {
            append_sign(token.output, text, state, can_nukta);
        }
    }
}

fn append_literal(
    value: &str,
    text: &mut String,
    state: &mut ParserState,
    can_nukta: &mut bool,
    passthrough: &mut bool,
) {
    text.push_str(value);
    *state = ParserState::Boundary;
    *can_nukta = false;
    *passthrough = true;
}

fn control_for(token: &str) -> Option<Control> {
    Some(match token {
        ":boundary:" => Control::Boundary,
        ":danda:" => Control::Danda,
        ":ddanda:" => Control::DoubleDanda,
        ":halant:" => Control::Halant,
        ":halant-zwnj:" => Control::HalantZwnj,
        ":halant-zwj:" => Control::HalantZwj,
        ":zwnj:" => Control::Zwnj,
        ":zwj:" => Control::Zwj,
        ":nukta:" => Control::Nukta,
        ":khanda:" => Control::Khanda,
        _ => return None,
    })
}

fn process_control(
    control: Control,
    token: &str,
    text: &mut String,
    state: &mut ParserState,
    can_nukta: &mut bool,
    passthrough: &mut bool,
) {
    match control {
        Control::Boundary => {
            *state = ParserState::Boundary;
            *can_nukta = false;
        }
        Control::Danda => {
            text.push('।');
            *state = ParserState::Boundary;
            *can_nukta = false;
        }
        Control::DoubleDanda => {
            text.push('॥');
            *state = ParserState::Boundary;
            *can_nukta = false;
        }
        Control::Halant if *state == ParserState::ConsonantRun => {
            text.push_str(VIRAMA);
            *state = ParserState::ExplicitHalant;
            *can_nukta = false;
        }
        Control::HalantZwnj | Control::HalantZwj if *state == ParserState::ConsonantRun => {
            text.push_str(VIRAMA);
            text.push_str(if matches!(control, Control::HalantZwnj) {
                ZWNJ
            } else {
                ZWJ
            });
            *state = ParserState::Boundary;
            *can_nukta = false;
        }
        Control::Zwnj | Control::Zwj if *state == ParserState::ExplicitHalant => {
            text.push_str(if matches!(control, Control::Zwnj) {
                ZWNJ
            } else {
                ZWJ
            });
            *state = ParserState::Boundary;
            *can_nukta = false;
        }
        Control::Nukta if *state == ParserState::ConsonantRun && *can_nukta => {
            text.push_str(NUKTA);
            *can_nukta = false;
        }
        Control::Khanda => {
            text.push('ৎ');
            *state = ParserState::Boundary;
            *can_nukta = false;
        }
        _ => append_literal(token, text, state, can_nukta, passthrough),
    }
}

fn parse_internal(
    input: &str,
    final_input: bool,
    mut discovered_sites: Option<&mut Vec<AmbiguitySite>>,
    selected_sites: Option<&[AmbiguitySite]>,
    choices: Option<&[usize]>,
) -> ParseResult {
    let mut text = String::with_capacity(input.len());
    let mut state = ParserState::Boundary;
    let mut can_nukta = false;
    let mut pending = false;
    let mut passthrough = false;
    let mut offset = 0usize;
    let mut site_index = 0usize;

    while offset < input.len() {
        let rest = &input[offset..];
        if rest.starts_with('\\') {
            let after_escape = offset + 1;
            if after_escape == input.len() {
                if final_input {
                    text.push('\\');
                    passthrough = true;
                } else {
                    pending = true;
                }
                break;
            }
            let escaped = UnicodeSegmentation::graphemes(&input[after_escape..], true)
                .next()
                .unwrap_or("");
            text.push_str(escaped);
            offset = after_escape + escaped.len();
            state = ParserState::Boundary;
            can_nukta = false;
            passthrough = true;
            continue;
        }

        if rest.starts_with(':') {
            let Some(relative_close) = input[offset + 1..].find(':') else {
                if final_input {
                    append_literal(
                        rest,
                        &mut text,
                        &mut state,
                        &mut can_nukta,
                        &mut passthrough,
                    );
                } else {
                    pending = true;
                }
                break;
            };
            let close = offset + 1 + relative_close;
            let token = &input[offset..=close];
            if let Some(control) = control_for(token) {
                process_control(
                    control,
                    token,
                    &mut text,
                    &mut state,
                    &mut can_nukta,
                    &mut passthrough,
                );
            } else {
                append_literal(
                    token,
                    &mut text,
                    &mut state,
                    &mut can_nukta,
                    &mut passthrough,
                );
            }
            offset = close + 1;
            continue;
        }

        if let Some(digit) = rest.as_bytes().first().copied().filter(u8::is_ascii_digit) {
            text.push_str(BENGALI_DIGITS[(digit - b'0') as usize]);
            state = ParserState::Boundary;
            can_nukta = false;
            offset += 1;
            continue;
        }

        if let Some((token, byte_length)) = match_token(input, offset) {
            if state == ParserState::ExplicitHalant
                && matches!(token.kind, TokenKind::Anusvara | TokenKind::Visarga)
            {
                append_literal(
                    token.input,
                    &mut text,
                    &mut state,
                    &mut can_nukta,
                    &mut passthrough,
                );
                offset += byte_length;
                continue;
            }

            if let Some(sites) = selected_sites
                && site_index < sites.len()
                && sites[site_index].offset == offset
            {
                let site = &sites[site_index];
                let choice = choices
                    .and_then(|values| values.get(site_index))
                    .copied()
                    .unwrap_or(0);
                site_index += 1;
                if choice > 0
                    && let Some(alternative) = site.alternatives.get(choice - 1)
                {
                    for alternative_token in alternative {
                        process_token(
                            *alternative_token,
                            input,
                            offset + site.byte_length,
                            &mut text,
                            &mut state,
                            &mut can_nukta,
                        );
                    }
                    offset += site.byte_length;
                    continue;
                }
            }

            if let Some(sites) = discovered_sites.as_deref_mut() {
                let alternatives = alternatives_for(token);
                if !alternatives.is_empty() {
                    sites.push(AmbiguitySite {
                        offset,
                        byte_length,
                        alternatives,
                    });
                }
            }

            process_token(
                token,
                input,
                offset + byte_length,
                &mut text,
                &mut state,
                &mut can_nukta,
            );
            offset += byte_length;
            continue;
        }

        let character = rest.chars().next().expect("offset is within the input");
        text.push(character);
        state = ParserState::Boundary;
        can_nukta = false;
        passthrough = true;
        offset += character.len_utf8();
    }

    ParseResult {
        text: text.nfc().collect(),
        status: ParseStatus {
            pending,
            literal_passthrough: passthrough,
        },
    }
}

/// Parses one composition incrementally. Incomplete control/escape sequences
/// remain pending rather than being committed as visible literal text.
pub fn transliterate_preedit(input: &str) -> Option<String> {
    if input.chars().count() > 96 {
        return None;
    }
    Some(parse_internal(input, false, None, None, None).text)
}

/// Converts a complete word/control sequence at commit time.
pub fn transliterate_word(input: &str) -> Option<String> {
    if input.is_empty() || input.chars().count() > 96 {
        return None;
    }
    Some(parse_internal(input, true, None, None, None).text)
}

/// Returns primary plus rule-based alternatives from ambiguous phonetic tokens.
/// Candidate order is stable and capped at sixteen, including the primary.
pub fn generate_candidates(input: &str) -> Vec<String> {
    const MAX_CANDIDATES: usize = 16;
    let mut sites = Vec::new();
    let primary = parse_internal(input, true, Some(&mut sites), None, None);
    let mut paths = vec![CandidatePath {
        choices: Vec::new(),
        penalty: 0,
        first_alternative: 0,
    }];

    for site in &sites {
        let mut expanded = Vec::new();
        for path in &paths {
            for choice in 0..=site.alternatives.len() {
                let mut candidate = path.clone();
                candidate.choices.push(choice);
                candidate.penalty += choice;
                if choice > 0 && candidate.first_alternative == 0 {
                    candidate.first_alternative = candidate.choices.len();
                }
                expanded.push(candidate);
            }
        }
        expanded.sort_by(|left, right| {
            (left.penalty, left.first_alternative, &left.choices).cmp(&(
                right.penalty,
                right.first_alternative,
                &right.choices,
            ))
        });
        expanded.truncate(MAX_CANDIDATES);
        paths = expanded;
    }

    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    for path in paths {
        let candidate = parse_internal(input, true, None, Some(&sites), Some(&path.choices)).text;
        if seen.insert(candidate.clone()) {
            candidates.push(candidate);
        }
    }
    if candidates.is_empty() {
        candidates.push(primary.text);
    }
    candidates
}

#[cfg(test)]
mod tests {
    use super::{generate_candidates, transliterate_preedit, transliterate_word};

    #[test]
    fn matches_normative_exact_case_tokens() {
        let values = [
            ("chh", "ছ"),
            ("ksh", "ক্ষ"),
            ("kkh", "ক্ষ"),
            ("jny", "জ্ঞ"),
            ("Th", "ঠ"),
            ("Dh", "ঢ"),
            ("Rh", "ঢ\u{09BC}"),
            ("Ch", "ছ"),
            ("Gh", "ঘ"),
            ("Jh", "ঝ"),
            ("Kh", "খ"),
            ("Ph", "ফ"),
            ("Bh", "ভ"),
            ("aa", "আ"),
            ("ii", "ঈ"),
            ("ee", "ঈ"),
            ("uu", "ঊ"),
            ("oo", "ঊ"),
            ("rri", "ঋ"),
            ("oi", "ঐ"),
            ("ai", "ঐ"),
            ("ou", "ঔ"),
            ("au", "ঔ"),
            ("kh", "খ"),
            ("gh", "ঘ"),
            ("ch", "ছ"),
            ("jh", "ঝ"),
            ("ny", "ঞ"),
            ("th", "থ"),
            ("dh", "ধ"),
            ("ph", "ফ"),
            ("bh", "ভ"),
            ("ng", "ঙ"),
            ("gy", "জ্ঞ"),
            ("jn", "জ্ঞ"),
            ("rh", "র্হ"),
            ("sh", "শ"),
            ("Sh", "ষ"),
            ("a", "আ"),
            ("ô", "অ"),
            ("O", "অ"),
            ("i", "ই"),
            ("u", "উ"),
            ("e", "এ"),
            ("o", "ও"),
            ("w", "ও"),
            ("W", "ও"),
            ("x", "ক্ষ"),
            ("k", "ক"),
            ("q", "ক"),
            ("g", "গ"),
            ("c", "চ"),
            ("j", "জ"),
            ("z", "জ"),
            ("T", "ট"),
            ("D", "ড"),
            ("N", "ণ"),
            ("t", "ত"),
            ("d", "দ"),
            ("n", "ন"),
            ("p", "প"),
            ("f", "ফ"),
            ("b", "ব"),
            ("v", "ভ"),
            ("m", "ম"),
            ("y", "য"),
            ("Y", "য\u{09BC}"),
            ("r", "র"),
            ("R", "ড\u{09BC}"),
            ("l", "ল"),
            ("s", "স"),
            ("h", "হ"),
            ("M", "ং"),
            ("H", "ঃ"),
            ("^", "ঁ"),
            ("A", "আ"),
            ("B", "ব"),
            ("C", "চ"),
            ("E", "এ"),
            ("F", "ফ"),
            ("G", "গ"),
            ("I", "ই"),
            ("J", "জ"),
            ("K", "ক"),
            ("L", "ল"),
            ("P", "প"),
            ("Q", "ক"),
            ("S", "স"),
            ("U", "উ"),
            ("V", "ভ"),
            ("X", "ক্ষ"),
            ("Z", "জ"),
        ];
        for (input, expected) in values {
            assert_eq!(
                transliterate_word(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn applies_vowel_state_and_consonant_runs() {
        let values = [
            ("a", "আ"),
            ("ka", "কা"),
            ("ô", "অ"),
            ("kô", "ক"),
            ("kala", "কালা"),
            ("kôla", "কলা"),
            ("kri", "ক্রি"),
            ("rri", "ঋ"),
            ("krri", "কৃ"),
        ];
        for (input, expected) in values {
            assert_eq!(
                transliterate_word(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn applies_contextual_nasal_rules() {
        let values = [
            ("ng", "ঙ"),
            ("nga", "ঙা"),
            ("ngi", "ঙি"),
            ("ngk", "ঙ্ক"),
            ("nkh", "ংখ"),
            ("nk", "ংক"),
            ("ngg", "ঙ্গ"),
            ("ngh", "ংহ"),
            ("ngkh", "ঙ্খ"),
            ("sonkha", "সোংখা"),
            ("ngka", "ঙ্কা"),
            ("ngga", "ঙ্গা"),
            ("nggha", "ঙ্ঘা"),
        ];
        for (input, expected) in values {
            assert_eq!(
                transliterate_word(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn implements_controls_digits_and_literal_grapheme_escapes() {
        let values = [
            (":danda:", "।"),
            (":ddanda:", "॥"),
            ("k:halant:", "ক্"),
            ("k:halant:t", "ক্ত"),
            ("k:halant:a", "ক্আ"),
            ("k:halant-zwnj:", "ক্\u{200C}"),
            ("k:halant-zwj:", "ক্\u{200D}"),
            ("k:halant::zwnj:", "ক্\u{200C}"),
            ("k:boundary:a", "কআ"),
            (":zwnj:", ":zwnj:"),
            (":zwj:", ":zwj:"),
            (":halant:", ":halant:"),
            (":nukta:", ":nukta:"),
            ("D:nukta:", "ড\u{09BC}"),
            ("0123456789", "০১২৩৪৫৬৭৮৯"),
            (r"\0", "0"),
            (r"\:", ":"),
            (r"\\", r"\"),
        ];
        for (input, expected) in values {
            assert_eq!(
                transliterate_word(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
        assert_eq!(transliterate_word(r"\কা").as_deref(), Some("কা"));
    }

    #[test]
    fn keeps_incomplete_controls_pending_during_preedit() {
        assert_eq!(transliterate_preedit("ami:dan").as_deref(), Some("আমি"));
        assert_eq!(transliterate_word("ami:dan").as_deref(), Some("আমি:dan"));
        assert_eq!(transliterate_preedit(r"abc\").as_deref(), Some("আব্চ"));
    }

    #[test]
    fn generates_stable_ambiguity_candidates() {
        assert_eq!(
            generate_candidates("ch").first().map(String::as_str),
            Some("ছ")
        );
        assert!(generate_candidates("ch").contains(&"চ্হ".to_owned()));
        assert_eq!(
            generate_candidates("ksh").first().map(String::as_str),
            Some("ক্ষ")
        );
        assert!(generate_candidates("ksh").contains(&"ক্শ".to_owned()));
        assert!(generate_candidates("aich").len() <= 16);
    }

    #[test]
    fn matches_legacy_parser_examples_without_word_specific_shortcuts() {
        let values = [
            ("ami", "আমি"),
            ("bangla", "বাংলা"),
            ("bhasha", "ভাশা"),
            ("bhaSha", "ভাষা"),
            ("shikkha", "শিক্ষা"),
            ("bhalobasa", "ভালোবাসা"),
            ("bhalobasha", "ভালোবাশা"),
            ("nodi", "নোদি"),
            ("Dhaka", "ঢাকা"),
            ("dhaka", "ধাকা"),
            ("shob", "শোব"),
            ("sôb", "সব"),
            ("kM", "কং"),
            ("kH", "কঃ"),
            ("kaM", "কাং"),
            ("kaH", "কাঃ"),
            ("k:danda:t", "ক।ত"),
            ("ka:ddanda:k", "কা॥ক"),
            ("k:halant::zwj:", "ক্\u{200D}"),
            ("k:halant-zwnj:t", "ক্\u{200C}ত"),
            ("R:nukta:", "ড\u{09BC}:nukta:"),
            ("D:nukta::nukta:", "ড\u{09BC}:nukta:"),
            ("k:halant:M", "ক্M"),
        ];
        for (input, expected) in values {
            assert_eq!(
                transliterate_word(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn preserves_legacy_candidate_order_and_outputs() {
        let values = [
            ("ch", vec!["ছ", "চ্হ", "চ"]),
            ("sh", vec!["শ", "ষ", "স্হ"]),
            ("chh", vec!["ছ", "ছ্হ"]),
            ("ksh", vec!["ক্ষ", "ক্শ"]),
            ("kkh", vec!["ক্ষ", "ক্খ"]),
            ("ai", vec!["ঐ", "আই"]),
            ("oi", vec!["ঐ", "ওই"]),
            ("au", vec!["ঔ", "আউ"]),
            ("ou", vec!["ঔ", "ওউ"]),
            ("kai", vec!["কৈ", "কাই"]),
            ("koi", vec!["কৈ", "কোই"]),
            ("kau", vec!["কৌ", "কাউ"]),
            ("kou", vec!["কৌ", "কোউ"]),
            ("aoi", vec!["আঐ", "আওই"]),
        ];
        for (input, expected) in values {
            assert_eq!(
                generate_candidates(input),
                expected.into_iter().map(str::to_owned).collect::<Vec<_>>(),
                "{input}"
            );
        }
    }

    #[test]
    fn candidate_generation_caps_at_sixteen_and_deduplicates() {
        let candidates = generate_candidates("chchchchchchchchchch");
        assert_eq!(candidates.len(), 16);
        assert_eq!(
            candidates[0],
            transliterate_word("chchchchchchchchchch").unwrap()
        );
        assert_eq!(generate_candidates("x"), vec!["ক্ষ".to_owned()]);
        assert_eq!(generate_candidates("ngk"), vec!["ঙ্ক".to_owned()]);
        assert_eq!(generate_candidates("nk"), vec!["ংক".to_owned()]);
    }

    #[test]
    fn maps_tokens_before_combining_unicode_fallback_characters() {
        assert_eq!(
            transliterate_word("a\u{0301}").as_deref(),
            Some("আ\u{0301}")
        );
    }

    #[test]
    fn preserves_unknown_unicode_as_literal_text() {
        assert_eq!(transliterate_word("বাংলা").as_deref(), Some("বাংলা"));
        assert_eq!(transliterate_word("hello!").as_deref(), Some("হেল্লো!"));
    }
}
