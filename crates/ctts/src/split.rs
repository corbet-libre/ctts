// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Splitting text into sentences and clauses (stub, to be filled).

use crate::Language;

/// Split raw text into sentences.
pub fn sentences(text: &str, _lang: Language) -> Vec<String> {
    vec![text.trim().to_string()]
}

/// Cut one long sentence into pieces of at most `max_chars`, at clause marks
/// where possible.
pub fn clauses(text: &str, _max_chars: usize) -> Vec<String> {
    vec![text.to_string()]
}

/// The sentence with a final mark added when it has none.
pub fn ensure_terminal(s: &str) -> String {
    s.to_string()
}
