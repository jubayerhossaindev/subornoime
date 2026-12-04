//! Stateful composition and candidate handling for the native Suborno engine.
//!
//! Mirrors the platform-independent InputSession contract. It contains no
//! keyboard hooks, input injection, or UI code; the Windows TSF layer owns
//! key routing and composition updates.

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::phonetic;

pub const MAX_INPUT_CODE_POINTS: usize = 256;
pub const DEFAULT_CANDIDATE_LIMIT: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputStatus {
    Updated,
    Pending,
    LiteralPassthrough,
    InvalidInput,
    InputLimit,
    CandidateOutOfRange,
    Empty,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CandidateSource {
    Layout,
    SystemDictionary,
    UserDictionary,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub text: String,
    pub normalized_text: String,
    pub stable_id: String,
    pub source: CandidateSource,
    pub score: f64,
    pub rationale: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompositionSnapshot {
    pub raw_input: String,
    pub preedit: String,
    pub candidates: Vec<Candidate>,
    pub selected_candidate_index: usize,
    pub status: InputStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CommitResult {
    pub text: String,
    pub status: InputStatus,
}

#[derive(Clone, Debug)]
pub struct InputSessionOptions {
    pub candidate_limit: usize,
    pub learning_enabled: bool,
    pub previous_word: String,
    pub next_word_prediction_enabled: bool,
}

impl Default for InputSessionOptions {
    fn default() -> Self {
        Self {
            candidate_limit: DEFAULT_CANDIDATE_LIMIT,
            learning_enabled: true,
            previous_word: String::new(),
            next_word_prediction_enabled: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct InputSession {
    options: InputSessionOptions,
    raw_input: String,
    selected_candidate_index: usize,
}

impl Default for InputSession {
    fn default() -> Self {
        Self::new(InputSessionOptions::default())
    }
}

impl InputSession {
    pub fn new(options: InputSessionOptions) -> Self {
        Self {
            options,
            raw_input: String::new(),
            selected_candidate_index: 0,
        }
    }

    pub fn append_text(&mut self, input: &str) -> InputStatus {
        if input.is_empty() {
            return InputStatus::Empty;
        }

        let updated_code_points = self
            .raw_input
            .chars()
            .count()
            .saturating_add(input.chars().count());
        if updated_code_points > MAX_INPUT_CODE_POINTS {
            return InputStatus::InputLimit;
        }

        self.raw_input.push_str(input);
        self.selected_candidate_index = 0;
        InputStatus::Updated
    }

    pub fn backspace(&mut self) -> InputStatus {
        let Some((start, _)) = self.raw_input.grapheme_indices(true).next_back() else {
            return InputStatus::Empty;
        };
        self.raw_input.truncate(start);
        self.selected_candidate_index = 0;
        if self.raw_input.is_empty() {
            InputStatus::Empty
        } else {
            InputStatus::Updated
        }
    }

    pub fn candidates(&self) -> Vec<Candidate> {
        if self.raw_input.is_empty() || self.options.candidate_limit == 0 {
            return Vec::new();
        }

        phonetic::generate_candidates(&self.raw_input)
            .into_iter()
            .take(self.options.candidate_limit)
            .enumerate()
            .map(|(rank, text)| {
                let normalized_text: String = text.nfc().collect();
                Candidate {
                    stable_id: format!("layout:{normalized_text}"),
                    text,
                    normalized_text,
                    source: CandidateSource::Layout,
                    score: 1.0 / (rank + 1) as f64,
                    rationale: if rank == 0 {
                        "primary phonetic output".to_owned()
                    } else {
                        "phonetic alternative combination".to_owned()
                    },
                }
            })
            .collect()
    }

    pub fn snapshot(&self) -> CompositionSnapshot {
        if self.raw_input.is_empty() {
            return CompositionSnapshot {
                raw_input: String::new(),
                preedit: String::new(),
                candidates: Vec::new(),
                selected_candidate_index: 0,
                status: InputStatus::Empty,
            };
        }

        let preedit = phonetic::transliterate_preedit(&self.raw_input)
            .unwrap_or_else(|| self.raw_input.clone());
        let candidates = self.candidates();
        let selected_candidate_index = if candidates.is_empty() {
            0
        } else {
            self.selected_candidate_index.min(candidates.len() - 1)
        };

        CompositionSnapshot {
            raw_input: self.raw_input.clone(),
            preedit,
            candidates,
            selected_candidate_index,
            status: InputStatus::Updated,
        }
    }

    pub fn select_candidate(&mut self, index: usize) -> bool {
        if index >= self.candidates().len() {
            return false;
        }
        self.selected_candidate_index = index;
        true
    }

    pub fn select_next_candidate(&mut self) -> bool {
        let candidate_count = self.candidates().len();
        if self.selected_candidate_index + 1 >= candidate_count {
            return false;
        }
        self.selected_candidate_index += 1;
        true
    }

    pub fn select_previous_candidate(&mut self) -> bool {
        if self.selected_candidate_index == 0 {
            return false;
        }
        self.selected_candidate_index -= 1;
        true
    }

    pub fn selected_candidate_index(&self) -> usize {
        self.selected_candidate_index
    }

    pub fn commit(&mut self) -> CommitResult {
        if self.raw_input.is_empty() {
            return CommitResult {
                text: String::new(),
                status: InputStatus::Empty,
            };
        }

        self.commit_candidate(self.selected_candidate_index)
    }

    pub fn commit_candidate(&mut self, index: usize) -> CommitResult {
        if self.raw_input.is_empty() {
            return CommitResult {
                text: String::new(),
                status: InputStatus::Empty,
            };
        }

        let candidates = self.candidates();
        let Some(candidate) = candidates.get(index) else {
            return CommitResult {
                text: String::new(),
                status: InputStatus::CandidateOutOfRange,
            };
        };

        let text = candidate.text.clone();
        self.reset();
        CommitResult {
            text,
            status: InputStatus::Updated,
        }
    }

    pub fn reset(&mut self) {
        self.raw_input.clear();
        self.selected_candidate_index = 0;
    }

    pub fn raw_input(&self) -> &str {
        &self.raw_input
    }

    pub fn options(&self) -> &InputSessionOptions {
        &self.options
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CandidateSource, InputSession, InputSessionOptions, InputStatus, MAX_INPUT_CODE_POINTS,
    };

    #[test]
    fn appends_and_updates_phonetic_preedit() {
        let mut session = InputSession::default();
        assert_eq!(session.append_text("a"), InputStatus::Updated);
        assert_eq!(session.append_text("mi"), InputStatus::Updated);
        let snapshot = session.snapshot();
        assert_eq!(snapshot.raw_input, "ami");
        assert_eq!(snapshot.preedit, "আমি");
        assert_eq!(snapshot.status, InputStatus::Updated);
    }

    #[test]
    fn backspace_removes_one_grapheme_not_one_byte() {
        let mut session = InputSession::default();
        assert_eq!(session.append_text("কা"), InputStatus::Updated);
        assert_eq!(session.backspace(), InputStatus::Empty);
        assert!(session.raw_input().is_empty());
    }

    #[test]
    fn enforces_code_point_input_limit_without_mutating_state() {
        let mut session = InputSession::default();
        let allowed = "a".repeat(MAX_INPUT_CODE_POINTS);
        assert_eq!(session.append_text(&allowed), InputStatus::Updated);
        assert_eq!(session.append_text("b"), InputStatus::InputLimit);
        assert_eq!(session.raw_input(), allowed);
    }

    #[test]
    fn builds_ranked_layout_candidates() {
        let mut session = InputSession::default();
        assert_eq!(session.append_text("ch"), InputStatus::Updated);
        let candidates = session.candidates();
        assert_eq!(candidates.first().map(|item| item.text.as_str()), Some("ছ"));
        assert!(candidates.iter().any(|item| item.text == "চ্হ"));
        assert!(
            candidates
                .iter()
                .all(|item| item.source == CandidateSource::Layout)
        );
        assert!(
            candidates
                .windows(2)
                .all(|pair| pair[0].score >= pair[1].score)
        );
    }

    #[test]
    fn candidate_selection_commit_and_cancel_reset_composition() {
        let mut session = InputSession::default();
        assert_eq!(session.append_text("ch"), InputStatus::Updated);
        assert!(session.select_candidate(1));
        assert_eq!(session.selected_candidate_index(), 1);
        assert_eq!(session.commit().text, "চ্হ");
        assert!(session.raw_input().is_empty());
        assert_eq!(session.append_text("ami"), InputStatus::Updated);
        session.reset();
        assert_eq!(session.snapshot().status, InputStatus::Empty);
    }

    #[test]
    fn invalid_candidate_index_does_not_discard_composition() {
        let mut session = InputSession::default();
        assert_eq!(session.append_text("ami"), InputStatus::Updated);
        let result = session.commit_candidate(99);
        assert_eq!(result.status, InputStatus::CandidateOutOfRange);
        assert_eq!(session.raw_input(), "ami");
    }

    #[test]
    fn honors_candidate_limit() {
        let mut session = InputSession::new(InputSessionOptions {
            candidate_limit: 1,
            ..InputSessionOptions::default()
        });
        assert_eq!(session.append_text("ch"), InputStatus::Updated);
        assert_eq!(session.candidates().len(), 1);
    }
}
