// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Text normalisation: written text to speakable words (stub, to be filled).

use crate::Language;

/// Rewrite `text` so that every number, date, time, currency amount,
/// percentage, abbreviation and symbol is written out as words in `lang`.
pub fn normalize(text: &str, _lang: Language) -> String {
    text.to_string()
}
