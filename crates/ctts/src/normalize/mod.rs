// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Text normalisation: written text to speakable words.
//!
//! [`normalize`] takes one sentence of written text and returns the same
//! sentence as it should be spoken: numbers, ordinals, dates, times, money,
//! percentages, units, abbreviations, symbols and common acronyms are written
//! out as words in the target language, ready for a grapheme-to-phoneme step.
//! Ordinary punctuation stays because the voices use it for prosody.
//!
//! The work happens in three passes: [`clean`] (quotes, dashes, markdown,
//! repeated punctuation), a rule engine over whitespace-separated chunks
//! (`rules`), and [`finish`] (a safety net that guarantees the output holds no
//! digits and no symbols).
//!
//! Choices made where the written form is ambiguous (each is also noted at its
//! place in the code):
//!
//! * A bare four-digit number is a year only after a year word (in, since,
//!   seit, bis, ...), next to a month, after `Q1` style tags, as the first
//!   word of a sentence from 1900 on, or inside a range of years; otherwise it
//!   is a cardinal.
//! * A German `3.` before a word is an ordinal; it is declined "-en" after
//!   `am/im/zum/vom/dem/den/...` and "-e" otherwise.
//! * German "1" before a capitalised word is "ein" (or "eine" for a short list
//!   of feminine endings and nouns), otherwise "eins".
//! * `/` between words is "slash" in English (but `and/or` is "and or") and
//!   "oder" in German (but "Schrägstrich" between acronyms or digits).
//! * Arrows become a comma pause; `(R)` and the trademark sign are dropped,
//!   the copyright sign is spoken.
//! * All-capital tokens of two to five letters are spelled when they are on an
//!   explicit list, or hold no vowel; pronounceable ones (NASA) stay. In a line
//!   that has no lowercase letter at all only the explicit list applies,
//!   minus words such as IT and US.
//! * Dates in the form `12/03/2026` are month/day in English and day/month in
//!   German; dotted dates are always day.month.

mod numbers;
mod rules;
mod tables;
#[cfg(test)]
mod tests;

use crate::Language;

/// One whitespace-separated piece of the text: leading punctuation, the core
/// that is interpreted, trailing punctuation.
pub(crate) struct Chunk {
    pub lead: String,
    pub core: String,
    pub trail: String,
}

/// Rewrite `text` so that every number, date, time, currency amount,
/// percentage, abbreviation and symbol is written out as words in `lang`.
///
/// The input is one sentence. The output is idempotent: normalising it again
/// changes nothing. It never panics and never contains digits or the symbols
/// `% & @ # + = / € $ £`.
pub fn normalize(text: &str, lang: Language) -> String {
    let cleaned = clean(text);
    let chunks = chunk(&cleaned);
    let caps = {
        let mut letters = false;
        let mut lower = false;
        for c in cleaned.chars() {
            letters |= c.is_alphabetic();
            lower |= c.is_lowercase();
        }
        letters && !lower
    };
    let engine = rules::Engine {
        lang,
        ch: &chunks,
        caps,
    };
    finish(&engine.run(), lang)
}

fn is_zero_width(c: char) -> bool {
    matches!(
        c,
        '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}' | '\u{00AD}'
    )
}

/// Quotes, brackets, dashes, markdown and repeated punctuation.
fn clean(text: &str) -> String {
    let text = strip_links(text);
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' | '«' | '»' => s.push('"'),
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' | '‹' | '›' => s.push('\''),
            '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2212}' => s.push('-'),
            '\u{2014}' | '\u{2015}' => s.push('—'),
            '[' | '{' => s.push('('),
            ']' | '}' => s.push(')'),
            '_' => s.push(' '),
            '|' => s.push_str(" , "),
            '`' => {}
            c if is_zero_width(c) => {}
            c if c.is_control() => s.push(' '),
            c => s.push(c),
        }
    }
    let s = s.replace("**", "").replace("~~", "");
    let s = strip_heading(&s);
    collapse_punctuation(&s)
}

/// `[text](url)` becomes `text`.
fn strip_links(text: &str) -> String {
    let mut s = text.to_string();
    for _ in 0..64 {
        let Some(p) = s.find("](") else { break };
        let Some(q) = s[p..].find(')').map(|q| q + p) else {
            break;
        };
        let Some(r) = s[..p].rfind('[') else { break };
        let label = s[r + 1..p].to_string();
        s.replace_range(r..=q, &label);
    }
    s
}

/// A leading `#` run followed by a space is a markdown heading mark.
fn strip_heading(s: &str) -> String {
    let t = s.trim_start();
    let rest = t.trim_start_matches('#');
    if rest.len() < t.len() && (rest.starts_with(' ') || rest.is_empty()) {
        rest.trim_start().to_string()
    } else {
        s.to_string()
    }
}

/// `...` and `….` become one ellipsis, `!!!` one `!`, `--` an em dash, and
/// a space follows `, ; …` that are glued to a letter.
fn collapse_punctuation(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let mut j = i;
        match c {
            '.' | '…' => {
                while j < chars.len() && matches!(chars[j], '.' | '…') {
                    j += 1;
                }
                if j - i >= 2 || c == '…' {
                    out.push('…');
                } else {
                    out.push('.');
                }
            }
            '!' | '?' => {
                while j < chars.len() && matches!(chars[j], '!' | '?') {
                    j += 1;
                }
                out.push(c);
            }
            ',' | ';' | ':' => {
                while j < chars.len() && chars[j] == c {
                    j += 1;
                }
                out.push(c);
            }
            '-' => {
                while j < chars.len() && chars[j] == '-' {
                    j += 1;
                }
                out.push(if j - i >= 2 { '—' } else { '-' });
            }
            _ => {
                out.push(c);
                j = i + 1;
            }
        }
        let end = j.max(i + 1);
        if matches!(c, ',' | ';' | '…') && end < chars.len() && chars[end].is_alphabetic() {
            out.push(' ');
        }
        i = end;
    }
    out
}

const LEAD: &[char] = &['(', '"', '\'', '¿', '¡'];
const TRAIL: &[char] = &['.', ',', ';', ':', '!', '?', '…', ')', '"', '\'', '—'];

/// Split into whitespace-separated chunks and peel punctuation off both ends.
fn chunk(text: &str) -> Vec<Chunk> {
    text.split_whitespace()
        .map(|w| {
            let body = w.trim_start_matches(LEAD);
            let mut lead = w[..w.len() - body.len()].to_string();
            let core_end = body.trim_end_matches(TRAIL).len();
            let (mut core, trail) = (&body[..core_end], &body[core_end..]);
            // A quote glued to a number is an apostrophe ('90s), not speech.
            if lead.ends_with('\'') && core.starts_with(|c: char| c.is_ascii_digit()) {
                lead.pop();
            }
            // Markdown emphasis: *word*
            if core.len() > 1 {
                core = core.trim_start_matches('*');
                core = core.trim_end_matches('*');
            }
            Chunk {
                lead,
                core: core.to_string(),
                trail: trail.to_string(),
            }
        })
        .collect()
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic() || ('\u{300}'..='\u{36f}').contains(&c)
}

const ALLOWED_PUNCT: &[char] = &[
    '.', ',', ';', ':', '!', '?', '…', '—', '(', ')', '"', '\'', '-',
];

/// Last pass: nothing but words and ordinary punctuation survives.
fn finish(s: &str, lang: Language) -> String {
    let mut t = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            let mut run = String::from(c);
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    run.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            t.push(' ');
            t.push_str(&numbers::digit_words(lang, &run));
            t.push(' ');
        } else if is_letter(c) || c.is_whitespace() || ALLOWED_PUNCT.contains(&c) {
            t.push(c);
        } else if let Some(w) = rules::symbol_word(lang, c) {
            t.push(' ');
            t.push_str(w);
            t.push(' ');
        } else {
            t.push(' ');
        }
    }
    // Words, one space between, closers hugging the word before them.
    let mut out = String::with_capacity(t.len());
    for w in t.split_whitespace() {
        let w = if w.chars().all(|c| c == '-') {
            "—"
        } else {
            w
        };
        if !out.is_empty() {
            let closer = w.starts_with([',', ';', ':', '.', '!', '?', '…', ')']);
            if !closer && !out.ends_with('(') {
                out.push(' ');
            }
        }
        out.push_str(w);
    }
    // ", ," left behind by dropped symbols.
    while out.contains(",,") {
        out = out.replace(",,", ",");
    }
    let out = collapse_punctuation(&out);
    out.trim_start_matches([',', ';', ':', ' '])
        .trim_end()
        .to_string()
}
