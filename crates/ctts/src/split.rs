// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Splitting text into sentences and clauses.
//!
//! [`sentences`] cuts raw text (newlines, bullet lists, markdown, quotes) into
//! speech segments; [`clauses`] cuts an overlong normalised sentence at the
//! most natural places; [`ensure_terminal`] makes sure a piece ends in a mark
//! the voices can use for a closing intonation.

use crate::Language;

// ----------------------------------------------------------- abbreviations

/// Abbreviations after which a sentence never ends, in either language.
const CONTINUE_EN: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "sr", "jr", "st", "mt", "vs", "e.g", "i.e", "cf", "fig",
    "ave", "blvd", "rd", "gen", "sgt", "capt", "lt", "col", "rev", "hon", "dept", "ext", "approx",
    "viz", "al",
];
const CONTINUE_DE: &[&str] = &[
    "dr", "prof", "nr", "str", "st", "hr", "fr", "tel", "mio", "mrd", "bzw", "ca", "inkl", "ggf",
    "evtl", "abb", "kap", "vgl", "bspw", "zzgl", "exkl", "sog", "max", "z.b", "d.h", "u.a", "z.t",
    "v.a", "o.ä", "s.o", "s.u", "u.u", "i.d.r", "m.e", "n.chr", "v.chr", "u.ä", "e.v", "u.v.m",
    "i.a", "z.h", "d.j", "ggü", "fa", "ing", "dipl", "hrsg", "aufl", "jh", "jhd", "geb", "gest",
    "anm", "tsd", "pkt", "bd", "bsp",
];
/// Abbreviations that may also end a sentence: a capital after them starts
/// a new one.
const ENDER_EN: &[&str] = &[
    "etc", "a.m", "p.m", "u.s", "u.k", "u.s.a", "u.n", "e.u", "inc", "ltd", "co", "corp",
];
const ENDER_DE: &[&str] = &["usw", "etc", "chr"];
/// Abbreviations that only continue the sentence before a number.
const BEFORE_NUMBER: &[&str] = &[
    "no", "nr", "s", "p", "pp", "vol", "ch", "sec", "art", "abs", "tel", "fig", "abb", "kap", "bd",
];

const DE_MONTHS: &[&str] = &[
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// Words that precede a German ordinal: "am 3. Mai", "der 1. Platz".
const DE_ORDINAL_PREV: &[&str] = &[
    "am", "im", "zum", "zur", "vom", "beim", "der", "die", "das", "den", "dem", "des", "ein",
    "eine", "einen", "einem", "jeden", "jeder", "jedes", "seit", "ab", "bis", "vor", "nach",
    "dieser", "diesem", "diesen", "unser", "unsere", "unserem", "unseren", "mein", "meine",
    "meinem", "meinen", "sein", "seine", "seinem", "ihr", "ihre", "ihrem", "dein", "deine",
    "deinem",
];

fn is_term(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…')
}

fn is_closer(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '”' | '’' | ')' | ']' | '}' | '»' | '«' | '›' | '‹'
    )
}

fn is_opener(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '“' | '‘' | '(' | '[' | '{' | '«' | '‹' | '„' | '¿' | '¡'
    )
}

// ---------------------------------------------------------------- sentences

/// Split raw text into sentences and speech segments.
///
/// A newline always ends a segment, so list items and titles stand alone;
/// bullet and heading markers and markdown emphasis are removed. `. ! ? …`
/// followed by closing quotes or brackets, a space and a letter that is not
/// lowercase end a sentence, except after known abbreviations, initials,
/// decimal numbers and (in German) ordinals. Segments keep their closing
/// mark; empty ones and those without a letter or digit are dropped.
pub fn sentences(text: &str, lang: Language) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.split(['\n', '\r', '\u{2028}', '\u{2029}']) {
        let line = clean_line(raw, lang);
        if !line.is_empty() {
            split_line(&line, lang, &mut out);
        }
    }
    out.retain(|s| s.chars().any(char::is_alphanumeric));
    out
}

/// A `[text](url)` link becomes `text`.
fn strip_links(text: &str) -> String {
    let mut s = text.to_string();
    for _ in 0..64 {
        let Some(p) = s.find("](") else { break };
        let Some(q) = s[p..].find(')').map(|q| q + p) else {
            break;
        };
        let Some(mut r) = s[..p].rfind('[') else {
            break;
        };
        let label = s[r + 1..p].to_string();
        if r > 0 && s[..r].ends_with('!') {
            r -= 1;
        }
        s.replace_range(r..=q, &label);
    }
    s
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The line without list and heading markers and markdown, one space between
/// words.
fn clean_line(raw: &str, lang: Language) -> String {
    let mut s = collapse(raw);
    for _ in 0..3 {
        let next = strip_marker(&s, lang);
        match next {
            Some(n) => s = n,
            None => break,
        }
    }
    let s = strip_links(&s)
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace('`', "");
    // Emphasis marks hugging a word: *word*, _word_.
    let words: Vec<&str> = s
        .split(' ')
        .filter_map(|w| {
            if w.chars().any(char::is_alphanumeric) {
                let t = w.trim_matches(['*', '_']);
                (!t.is_empty()).then_some(t)
            } else if w.chars().count() > 1 && w.chars().all(|c| matches!(c, '*' | '_')) {
                None
            } else {
                Some(w)
            }
        })
        .collect();
    words.join(" ")
}

/// One list, heading or quote marker at the start of a line.
fn strip_marker(s: &str, lang: Language) -> Option<String> {
    let t = s.trim_start();
    // # Heading
    let rest = t.trim_start_matches('#');
    if rest.len() < t.len() && (rest.starts_with(' ') || rest.is_empty()) {
        return Some(rest.trim_start().to_string());
    }
    // > quote
    if let Some(r) = t.strip_prefix("> ") {
        return Some(r.trim_start().to_string());
    }
    // - item, * item, • item, – item
    let mut chars = t.chars();
    if let Some(c) = chars.next()
        && matches!(c, '-' | '*' | '•' | '–' | '·' | '▪' | '◦' | '‣')
        && chars.as_str().starts_with(' ')
    {
        return Some(chars.as_str().trim_start().to_string());
    }
    // 1. item, 2) item, a) item
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if (1..=3).contains(&digits) {
        let after = &t[digits..];
        if let Some(r) = after.strip_prefix(')').and_then(|r| r.strip_prefix(' ')) {
            return Some(r.trim_start().to_string());
        }
        if let Some(r) = after.strip_prefix('.').and_then(|r| r.strip_prefix(' ')) {
            let next = r.trim_start();
            if lang == Language::De && german_ordinal_follows(next) {
                return None;
            }
            return Some(next.to_string());
        }
    }
    let mut it = t.chars();
    if let (Some(a), Some(b), Some(c)) = (it.next(), it.next(), it.next())
        && a.is_alphabetic()
        && b == ')'
        && c == ' '
    {
        return Some(it.as_str().trim_start().to_string());
    }
    None
}

/// In German `3. Mai` and `1. platz` hold an ordinal, not a list marker.
fn german_ordinal_follows(next: &str) -> bool {
    let w = first_word(next);
    DE_MONTHS.contains(&w) || w.chars().next().is_some_and(char::is_lowercase)
}

fn first_word(s: &str) -> &str {
    let w = s.split(' ').next().unwrap_or("");
    w.trim_matches(|c: char| !c.is_alphanumeric())
}

fn split_line(line: &str, lang: Language, out: &mut Vec<String>) {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut start = 0;
    let mut i = 0;
    while i < n {
        if !is_term(chars[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && is_term(chars[j]) {
            j += 1;
        }
        let mut k = j;
        while k < n && is_closer(chars[k]) {
            k += 1;
        }
        if k < n && chars[k] == ' ' {
            let m = k + 1;
            if m < n && is_boundary(&chars, start, i, j, m, lang) {
                push_segment(out, &chars[start..k]);
                start = m;
            }
        }
        i = k.max(i + 1);
    }
    push_segment(out, &chars[start..]);
}

fn push_segment(out: &mut Vec<String>, chars: &[char]) {
    let s: String = chars.iter().collect();
    let s = s.trim();
    if !s.is_empty() {
        out.push(s.to_string());
    }
}

/// Does the terminator run `chars[i..j]` end a sentence, given that the next
/// text starts at `m`?
fn is_boundary(chars: &[char], start: usize, i: usize, j: usize, m: usize, lang: Language) -> bool {
    // The first letter or digit of what follows decides: lowercase continues.
    let first = chars[m..].iter().copied().find(|c| !is_opener(*c));
    match first {
        None => return false,
        Some(c) if c.is_lowercase() => return false,
        _ => {}
    }
    // Only a single dot can belong to an abbreviation or a number.
    if !(j == i + 1 && chars[i] == '.') {
        return true;
    }
    let ws = chars[start..i]
        .iter()
        .rposition(|c| *c == ' ')
        .map_or(start, |p| start + p + 1);
    let word: String = chars[ws..i].iter().collect();
    let word = word.trim_start_matches(is_opener);
    let next: String = chars[m..].iter().take_while(|c| **c != ' ').collect();
    let prev: String = {
        let before = &chars[start..ws.saturating_sub(1).max(start)];
        let pw = before.iter().rposition(|c| *c == ' ').map_or(0, |p| p + 1);
        before[pw..].iter().collect()
    };
    !continues(word, &next, &prev, lang)
}

fn is_single_letter(w: &str) -> bool {
    let mut it = w.chars();
    matches!((it.next(), it.next()), (Some(c), None) if c.is_alphabetic())
}

/// Does the dot after `word` belong to the word (abbreviation, initial,
/// ordinal) rather than end the sentence? `next` is the following token,
/// `prev` the one before `word`.
fn continues(word: &str, next: &str, prev: &str, lang: Language) -> bool {
    if word.is_empty() {
        return false;
    }
    let lower = word.to_lowercase();
    let next_digit = next.chars().next().is_some_and(|c| c.is_ascii_digit());
    let next_core = next.trim_matches(|c: char| !c.is_alphanumeric() && c != '.');
    let (always, enders): (&[&str], &[&str]) = match lang {
        Language::En => (CONTINUE_EN, ENDER_EN),
        Language::De => (CONTINUE_DE, ENDER_DE),
    };
    // Initials and chains of one-letter abbreviations: J. K., z. B., d. h.
    if is_single_letter(word) {
        let c = word.chars().next().unwrap_or(' ');
        if c.is_uppercase() {
            return true;
        }
        let prev_letter = prev.strip_suffix('.').is_some_and(is_single_letter);
        let next_letter = next_core.strip_suffix('.').is_some_and(is_single_letter);
        let next_abbr = {
            let nl = next_core.trim_end_matches('.').to_lowercase();
            always.contains(&nl.as_str()) || enders.contains(&nl.as_str())
        };
        return prev_letter || next_letter || next_abbr;
    }
    // Digits and a dot: a German ordinal ("am 3. Mai", "der 1. Platz").
    if word.len() <= 4 && word.bytes().all(|b| b.is_ascii_digit()) {
        if lang != Language::De {
            return false;
        }
        let month = DE_MONTHS.contains(&first_word(next));
        let prev_lower = prev.to_lowercase();
        let context = DE_ORDINAL_PREV.contains(&prev_lower.as_str());
        return month || context;
    }
    if BEFORE_NUMBER.contains(&lower.as_str()) {
        return next_digit;
    }
    // "Hauptstr. 3"
    if lang == Language::De && lower.len() > 3 && lower.ends_with("str") && next_digit {
        return true;
    }
    if enders.contains(&lower.as_str()) {
        return false;
    }
    if always.contains(&lower.as_str()) {
        return true;
    }
    // Other dotted abbreviations: Ph.D, i.A, U.S
    if word.contains('.') {
        let groups: Vec<&str> = word.split('.').collect();
        return groups.len() >= 2
            && groups.iter().all(|g| {
                (1..=2).contains(&g.chars().count()) && g.chars().all(char::is_alphabetic)
            });
    }
    false
}

// ------------------------------------------------------------------ clauses

const CONJUNCTIONS: &[&str] = &[
    "and", "but", "or", "nor", "yet", "because", "while", "although", "though", "which", "when",
    "whereas", "unless", "until", "since", "und", "aber", "oder", "weil", "dass", "denn", "doch",
    "sondern", "während", "obwohl", "wenn", "damit", "sodass", "bevor", "nachdem", "falls",
    "jedoch", "sowie", "bzw",
];

fn clause_mark(w: &str) -> bool {
    w.ends_with([',', ';', ':', '—'])
}

fn clause_end(w: &str) -> bool {
    w.ends_with(['.', '!', '?', '…'])
}

fn is_conjunction(w: &str) -> bool {
    let t = w
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    CONJUNCTIONS.contains(&t.as_str())
}

/// Cut one long sentence into pieces of at most `max_chars` characters.
///
/// Cuts go after `, ; : —` (or a sentence mark) and before conjunctions
/// where possible, otherwise at the last space that fits. A word is never
/// cut, so a single word longer than the limit stands alone as an
/// overlong piece. The pieces joined with single spaces give the words of
/// the input back, in order; none is empty.
pub fn clauses(text: &str, max_chars: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let max = max_chars.max(1);
    // prefix[k] = chars of words[..k] joined by single spaces, plus one.
    let mut prefix = Vec::with_capacity(words.len() + 1);
    prefix.push(0usize);
    for w in &words {
        let last = *prefix.last().unwrap_or(&0);
        prefix.push(last + w.chars().count() + 1);
    }
    let len_of = |a: usize, b: usize| prefix[b] - prefix[a] - 1;
    let min_len = (max / 4).max(1);
    let mut out = Vec::new();
    let mut a = 0;
    while a < words.len() {
        if len_of(a, words.len()) <= max {
            out.push(words[a..].join(" "));
            break;
        }
        // The longest cut that fits, and the best natural one.
        let mut fit = a + 1;
        let mut best: Option<(u8, usize)> = None;
        for j in a + 1..words.len() {
            if len_of(a, j) > max {
                break;
            }
            fit = j;
            let rank = if clause_mark(words[j - 1]) {
                3
            } else if clause_end(words[j - 1]) {
                2
            } else if is_conjunction(words[j]) {
                1
            } else {
                0
            };
            if rank > 0 && len_of(a, j) >= min_len && best.is_none_or(|(r, _)| rank >= r) {
                best = Some((rank, j));
            }
        }
        let cut = best.map_or(fit, |(_, j)| j);
        out.push(words[a..cut].join(" "));
        a = cut;
    }
    out
}

// ----------------------------------------------------------- ensure_terminal

/// Trim `s` and end it with a sentence mark: a trailing `,` `;` `:` becomes
/// `.`, text that ends in none of `. ! ? … ; : ,` (also before closing
/// quotes and brackets) gets a `.`.
pub fn ensure_terminal(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() {
        return String::new();
    }
    let body = t.trim_end_matches(is_closer);
    let closers = &t[body.len()..];
    match body.chars().last() {
        Some('.' | '!' | '?' | '…') => t.to_string(),
        Some(c @ (',' | ';' | ':')) => {
            let head = &body[..body.len() - c.len_utf8()];
            format!("{head}.{closers}")
        }
        _ => format!("{t}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{De, En};

    fn en(s: &str) -> Vec<String> {
        sentences(s, En)
    }
    fn de(s: &str) -> Vec<String> {
        sentences(s, De)
    }

    #[test]
    fn plain_sentences() {
        assert_eq!(en("One. Two! Three?"), ["One.", "Two!", "Three?"]);
        assert_eq!(en("  Hello world.  "), ["Hello world."]);
        assert_eq!(en(""), Vec::<String>::new());
        assert_eq!(en("   \n \n"), Vec::<String>::new());
        assert_eq!(en("No terminal mark"), ["No terminal mark"]);
        assert_eq!(en("Wait… what? Yes."), ["Wait… what?", "Yes."]);
    }

    #[test]
    fn ellipsis_and_lowercase_continuation() {
        assert_eq!(en("Wait... Then go."), ["Wait...", "Then go."]);
        assert_eq!(en("Wait... then go."), ["Wait... then go."]);
        assert_eq!(en("Really? yes."), ["Really? yes."]);
    }

    #[test]
    fn english_abbreviations() {
        assert_eq!(en("Dr. Smith met Mr. Jones."), ["Dr. Smith met Mr. Jones."]);
        assert_eq!(
            en("Mrs. Lee and Ms. Kim left."),
            ["Mrs. Lee and Ms. Kim left."]
        );
        assert_eq!(
            en("We saw St. Louis, Prof. Ng and Jr. too."),
            ["We saw St. Louis, Prof. Ng and Jr. too."]
        );
        assert_eq!(
            en("It is cats vs. dogs today."),
            ["It is cats vs. dogs today."]
        );
        assert_eq!(
            en("Use e.g. apples or i.e. fruit."),
            ["Use e.g. apples or i.e. fruit."]
        );
        assert_eq!(
            en("See Fig. 3 and No. 5 for details."),
            ["See Fig. 3 and No. 5 for details."]
        );
        assert_eq!(
            en("Acme Inc. announced it. Ltd. firms too."),
            ["Acme Inc. announced it.", "Ltd. firms too."]
        );
        assert_eq!(en("Come at 5 p.m. tomorrow."), ["Come at 5 p.m. tomorrow."]);
        assert_eq!(
            en("We met J. K. Rowling today."),
            ["We met J. K. Rowling today."]
        );
        assert_eq!(
            en("Bring apples, etc. and pears."),
            ["Bring apples, etc. and pears."]
        );
    }

    #[test]
    fn abbreviation_that_ends_a_sentence() {
        assert_eq!(
            en("I live in the U.S. It is nice."),
            ["I live in the U.S.", "It is nice."]
        );
        assert_eq!(
            en("Apples, pears, etc. Then more."),
            ["Apples, pears, etc.", "Then more."]
        );
        assert_eq!(
            en("It was at 9 a.m. Then we left."),
            ["It was at 9 a.m.", "Then we left."]
        );
        assert_eq!(en("No. I disagree."), ["No.", "I disagree."]);
    }

    #[test]
    fn decimals_versions_urls() {
        assert_eq!(en("Pi is 3.5 or so. Next."), ["Pi is 3.5 or so.", "Next."]);
        assert_eq!(
            en("Use v1.2.3 now. Then v2.0."),
            ["Use v1.2.3 now.", "Then v2.0."]
        );
        assert_eq!(
            en("Visit example.com or mail a@b.com today. Bye."),
            ["Visit example.com or mail a@b.com today.", "Bye."]
        );
        assert_eq!(
            en("It costs $1,234.50 total. Fine."),
            ["It costs $1,234.50 total.", "Fine."]
        );
        assert_eq!(en("Call 555.1234 now."), ["Call 555.1234 now."]);
    }

    #[test]
    fn german_abbreviations() {
        assert_eq!(de("Das ist z. B. ein Haus."), ["Das ist z. B. ein Haus."]);
        assert_eq!(
            de("Das ist z.B. ein Haus. Und weiter."),
            ["Das ist z.B. ein Haus.", "Und weiter."]
        );
        assert_eq!(
            de("Wir treffen d. h. alle u. a. Dr. Müller."),
            ["Wir treffen d. h. alle u. a. Dr. Müller."]
        );
        assert_eq!(
            de("Siehe Nr. 5 in der Hauptstr. 3 bzw. Tel. 030 123."),
            ["Siehe Nr. 5 in der Hauptstr. 3 bzw. Tel. 030 123."]
        );
        assert_eq!(
            de("Es kostet ca. 5 Mio. Euro inkl. Steuer."),
            ["Es kostet ca. 5 Mio. Euro inkl. Steuer."]
        );
        assert_eq!(
            de("Äpfel, Birnen usw. Danach Kuchen."),
            ["Äpfel, Birnen usw.", "Danach Kuchen."]
        );
        assert_eq!(
            de("Er lebte v. Chr. in Rom. Dann kam er."),
            ["Er lebte v. Chr. in Rom.", "Dann kam er."]
        );
        assert_eq!(de("Prof. Dr. Meier kommt."), ["Prof. Dr. Meier kommt."]);
    }

    #[test]
    fn german_ordinals() {
        assert_eq!(
            de("Wir treffen uns am 3. Mai wieder. Gut."),
            ["Wir treffen uns am 3. Mai wieder.", "Gut."]
        );
        assert_eq!(
            de("Das ist der 1. Platz im Rennen."),
            ["Das ist der 1. Platz im Rennen."]
        );
        assert_eq!(
            de("Am 14. März 2026 war es kalt."),
            ["Am 14. März 2026 war es kalt."]
        );
        assert_eq!(
            de("Zum 21. Geburtstag gab es Kuchen."),
            ["Zum 21. Geburtstag gab es Kuchen."]
        );
        assert_eq!(
            de("Die Antwort ist 42. Wir danken."),
            ["Die Antwort ist 42.", "Wir danken."]
        );
        assert_eq!(de("Der 3. war gut."), ["Der 3. war gut."]);
    }

    #[test]
    fn newlines_bullets_and_headings() {
        assert_eq!(
            en("Title\nFirst point\nSecond point"),
            ["Title", "First point", "Second point"]
        );
        assert_eq!(
            en("# Slide title\n- one\n* two\n• three\n– four"),
            ["Slide title", "one", "two", "three", "four"]
        );
        assert_eq!(
            en("1. First\n2) Second\na) Third"),
            ["First", "Second", "Third"]
        );
        assert_eq!(en("## Heading ##\n\n\nText."), ["Heading ##", "Text."]);
        assert_eq!(en("-5 degrees\nok"), ["-5 degrees", "ok"]);
        assert_eq!(en("line one\r\nline two"), ["line one", "line two"]);
        assert_eq!(en("---\n***\ntext"), ["text"]);
    }

    #[test]
    fn german_list_numbers_versus_ordinals() {
        assert_eq!(
            de("1. Einleitung\n2. Hauptteil"),
            ["Einleitung", "Hauptteil"]
        );
        assert_eq!(
            de("3. Mai ist ein Feiertag.\n1. platz"),
            ["3. Mai ist ein Feiertag.", "1. platz"]
        );
    }

    #[test]
    fn markdown_is_stripped() {
        assert_eq!(
            en("This is **bold** and *slanted* and `code`."),
            ["This is bold and slanted and code."]
        );
        assert_eq!(
            en("See [the docs](http://x.org/a) now."),
            ["See the docs now."]
        );
        assert_eq!(
            en("__under__ and _single_ marks."),
            ["under and single marks."]
        );
        assert_eq!(en("2 * 3 = 6."), ["2 * 3 = 6."]);
    }

    #[test]
    fn quotes_and_brackets() {
        assert_eq!(
            en("He said \"Stop!\" Then he left."),
            ["He said \"Stop!\"", "Then he left."]
        );
        assert_eq!(en("\"Stop!\" he said."), ["\"Stop!\" he said."]);
        assert_eq!(
            en("It ended (finally.) Next one."),
            ["It ended (finally.)", "Next one."]
        );
        assert_eq!(
            en("She asked, \"Why?\" He shrugged."),
            ["She asked, \"Why?\"", "He shrugged."]
        );
        assert_eq!(
            en("\"Unbalanced. Still fine."),
            ["\"Unbalanced.", "Still fine."]
        );
        assert_eq!(
            de("Er sagte: »Halt!« Dann ging er."),
            ["Er sagte: »Halt!«", "Dann ging er."]
        );
    }

    #[test]
    fn segments_without_words_are_dropped() {
        assert_eq!(en("..."), Vec::<String>::new());
        assert_eq!(en("!!! ???"), Vec::<String>::new());
        assert_eq!(en("Hi.\n...\nBye."), ["Hi.", "Bye."]);
    }

    #[test]
    fn semicolons_stay_inside() {
        assert_eq!(en("One; two; three."), ["One; two; three."]);
    }

    #[test]
    fn clauses_basic() {
        let s = "This is a long sentence, with a comma in the middle, and another part that goes on and on.";
        let c = clauses(s, 40);
        assert!(c.len() >= 3, "{c:?}");
        assert!(
            c.iter().all(|p| p.chars().count() <= 40 && !p.is_empty()),
            "{c:?}"
        );
        assert_eq!(c.join(" "), s);
        assert!(c[0].ends_with(','), "{c:?}");
    }

    #[test]
    fn clauses_short_text_is_one_piece() {
        assert_eq!(clauses("Short one.", 100), ["Short one."]);
        assert_eq!(clauses("", 10), Vec::<String>::new());
        assert_eq!(clauses("   ", 10), Vec::<String>::new());
    }

    #[test]
    fn clauses_prefers_conjunctions() {
        let s = "the quick brown fox jumps over the lazy dog but the dog did not care at all";
        let c = clauses(s, 45);
        assert!(c.iter().all(|p| p.chars().count() <= 45), "{c:?}");
        assert!(c[1].starts_with("but") || c[0].ends_with("dog"), "{c:?}");
        assert_eq!(c.join(" "), s);
    }

    #[test]
    fn clauses_german_conjunction_and_colon() {
        let s = "Er ging nach Hause weil es regnete und sie blieb noch im Büro: dort war es warm";
        let c = clauses(s, 36);
        assert!(
            c.iter().all(|p| p.chars().count() <= 36 && !p.is_empty()),
            "{c:?}"
        );
        assert_eq!(c.join(" "), s);
    }

    #[test]
    fn clauses_without_marks_cut_at_a_space() {
        let s = "aaa bbb ccc ddd eee fff ggg hhh iii jjj";
        let c = clauses(s, 11);
        assert_eq!(c, ["aaa bbb ccc", "ddd eee fff", "ggg hhh iii", "jjj"]);
    }

    #[test]
    fn clauses_overlong_word_is_kept_whole() {
        let c = clauses("tiny extraordinarilylongword end", 8);
        assert_eq!(c.join(" "), "tiny extraordinarilylongword end");
        assert!(c.iter().all(|p| !p.is_empty()));
    }

    #[test]
    fn clauses_invariants_over_many_inputs() {
        let words = [
            "a", "bb", "ccc,", "and", "dddd;", "und", "ee:", "ffffff", "g—", "hh.", "iiiii", "but",
        ];
        let mut seed = 12345u64;
        for max in [1usize, 2, 5, 8, 13, 21, 40, 100] {
            for _ in 0..200 {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let n = 1 + (seed >> 33) as usize % 30;
                let mut text = String::new();
                for _ in 0..n {
                    seed = seed
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    text.push_str(words[(seed >> 33) as usize % words.len()]);
                    text.push(' ');
                }
                let pieces = clauses(&text, max);
                assert!(pieces.iter().all(|p| !p.is_empty() && p == p.trim()));
                let joined = pieces.join(" ");
                let expect: Vec<&str> = text.split_whitespace().collect();
                assert_eq!(joined.split(' ').collect::<Vec<_>>(), expect);
                for p in &pieces {
                    if p.contains(' ') {
                        assert!(p.chars().count() <= max.max(1), "{p:?} over {max}");
                    }
                }
            }
        }
    }

    #[test]
    fn ensure_terminal_cases() {
        assert_eq!(ensure_terminal("Hello"), "Hello.");
        assert_eq!(ensure_terminal("  Hello  "), "Hello.");
        assert_eq!(ensure_terminal("Hello."), "Hello.");
        assert_eq!(ensure_terminal("Hello!"), "Hello!");
        assert_eq!(ensure_terminal("Hello?"), "Hello?");
        assert_eq!(ensure_terminal("Hello…"), "Hello…");
        assert_eq!(ensure_terminal("Hello,"), "Hello.");
        assert_eq!(ensure_terminal("Hello;"), "Hello.");
        assert_eq!(ensure_terminal("Hello:"), "Hello.");
        assert_eq!(ensure_terminal("He said \"Hi.\""), "He said \"Hi.\"");
        assert_eq!(ensure_terminal("He said \"Hi\""), "He said \"Hi\".");
        assert_eq!(ensure_terminal("(see below,)"), "(see below.)");
        assert_eq!(ensure_terminal("\"Why?\""), "\"Why?\"");
        assert_eq!(ensure_terminal(""), "");
        assert_eq!(ensure_terminal("   "), "");
        assert_eq!(ensure_terminal("wait —"), "wait —.");
    }

    #[test]
    fn never_panics_on_odd_input() {
        for s in [
            "",
            "\0",
            ".",
            "..",
            "!?",
            "\"",
            "(((",
            "a.",
            " . ",
            "1.",
            "é.É",
            "😀. 😀",
            "\u{2028}x",
            "- ",
            "# ",
            "1)",
            "a)",
        ] {
            let _ = sentences(s, En);
            let _ = sentences(s, De);
            let _ = clauses(s, 0);
            let _ = clauses(s, 3);
            let _ = ensure_terminal(s);
        }
    }
}
