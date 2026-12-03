// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The rule engine: walks the chunks of a sentence and rewrites each written
//! form (or each run of chunks that belong together) as words.

use super::numbers::{self, Number, One};
use super::tables::{self, Cur, Scale};
use super::{Chunk, is_letter};
use crate::Language;

/// What one step of the engine produced: the words, how many chunks it ate,
/// and whether the trailing dot of the last eaten chunk belonged to an
/// abbreviation (it is then dropped, unless it ends the sentence).
pub(super) struct Hit {
    text: String,
    used: usize,
    dot: bool,
    /// Keep the punctuation in front of the first chunk (false when the hit
    /// swallowed it, as in "(555) 123-4567").
    keep_lead: bool,
}

impl Hit {
    fn new(text: String, used: usize) -> Self {
        Hit::with(text, used, false)
    }

    fn with(text: String, used: usize, dot: bool) -> Self {
        Hit {
            text,
            used,
            dot,
            keep_lead: true,
        }
    }
}

pub(super) struct Engine<'a> {
    pub lang: Language,
    pub ch: &'a [Chunk],
    /// The sentence has no lowercase letter at all (a title in capitals).
    pub caps: bool,
}

// ------------------------------------------------------------------ helpers

fn starts_digit(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_digit())
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// The longest `digits ([.,] digits)*` prefix and the rest.
fn split_num(s: &str) -> (&str, &str) {
    let b = s.as_bytes();
    let mut i = 0;
    let mut end = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            i += 1;
            end = i;
        } else if (b[i] == b'.' || b[i] == b',')
            && i > 0
            && i + 1 < b.len()
            && b[i + 1].is_ascii_digit()
        {
            i += 1;
        } else {
            break;
        }
    }
    s.split_at(end)
}

fn is_ordinal_suffix(s: &str) -> bool {
    matches!(s.to_ascii_lowercase().as_str(), "st" | "nd" | "rd" | "th")
}

/// `(sign or symbol, rest)` for a core such as `-5`, `$5`, `<=3`.
fn split_prefix(core: &str) -> (&str, &str) {
    for p in [
        "<=", ">=", "+", "-", "~", "±", "<", ">", "≤", "≥", "≈", "$", "€", "£", "¥", "#",
    ] {
        if let Some(rest) = core.strip_prefix(p) {
            return (p, rest);
        }
    }
    ("", core)
}

fn parse_u32(s: &str) -> Option<u32> {
    if all_digits(s) && s.len() <= 9 {
        s.parse().ok()
    } else {
        None
    }
}

/// A written fraction: `3/4` or a vulgar fraction character.
fn fraction_of(s: &str) -> Option<(u128, u128)> {
    let table: [(&str, (u128, u128)); 15] = [
        ("½", (1, 2)),
        ("⅓", (1, 3)),
        ("⅔", (2, 3)),
        ("¼", (1, 4)),
        ("¾", (3, 4)),
        ("⅕", (1, 5)),
        ("⅖", (2, 5)),
        ("⅗", (3, 5)),
        ("⅘", (4, 5)),
        ("⅙", (1, 6)),
        ("⅚", (5, 6)),
        ("⅛", (1, 8)),
        ("⅜", (3, 8)),
        ("⅝", (5, 8)),
        ("⅞", (7, 8)),
    ];
    if let Some((_, f)) = table.iter().find(|(c, _)| *c == s) {
        return Some(*f);
    }
    let (a, b) = s.split_once('/')?;
    if !all_digits(a) || !all_digits(b) || a.len() > 6 || b.len() > 4 {
        return None;
    }
    if a.starts_with('0') || b.starts_with('0') {
        return None;
    }
    Some((a.parse().ok()?, b.parse().ok()?))
}

const DE_DATIVE: &[&str] = &[
    "am", "im", "zum", "vom", "dem", "den", "beim", "zur", "des", "einem", "diesem", "jenem",
    "seinem", "ihrem", "unserem", "meinem", "deinem",
];

const YEAR_PREV: &[&str] = &[
    "in",
    "since",
    "by",
    "until",
    "till",
    "from",
    "of",
    "year",
    "before",
    "after",
    "during",
    "circa",
    "early",
    "mid",
    "late",
    "around",
    "between",
    "through",
    "thru",
    "copyright",
    "fy",
    "class",
    "©",
    "im",
    "seit",
    "bis",
    "von",
    "vor",
    "nach",
    "ab",
    "jahr",
    "jahre",
    "jahres",
    "anfang",
    "ende",
    "mitte",
    "zwischen",
    "des",
    "ca.",
    "was",
    "were",
    "born",
    "died",
    "founded",
    "launched",
    "released",
    "dated",
    "war",
    "wurde",
    "wurden",
    "geboren",
    "gestorben",
    "gegründet",
    "erschien",
    "anno",
];

const FEMININE_NOUNS: &[&str] = &[
    "Frau",
    "Woche",
    "Stunde",
    "Minute",
    "Sekunde",
    "Million",
    "Milliarde",
    "Seite",
    "Zeile",
    "Person",
    "Stelle",
    "Runde",
    "Kopie",
    "Nacht",
    "Version",
    "Datei",
    "Zahl",
    "Stadt",
    "Gruppe",
    "Sitzung",
    "Idee",
    "Frage",
    "Antwort",
];

fn de_one_before(word: &str) -> One {
    let fem_suffix = ["ung", "heit", "keit", "schaft", "tion", "ion", "tät", "in"]
        .iter()
        .any(|s| word.ends_with(s));
    if FEMININE_NOUNS.contains(&word) || fem_suffix {
        One::Eine
    } else {
        One::Ein
    }
}

enum Tail {
    Percent,
    Permille,
    Unit {
        sing: String,
        plur: String,
        fem: bool,
    },
    Cur(Cur),
    Scale(Scale),
    Meridiem(&'static str),
    Month(u32),
}

struct TailInfo {
    kind: Tail,
    extra: usize,
    dot: bool,
}

// ------------------------------------------------------------------- symbols

/// The spoken word for a lone symbol character, if there is one. A comma
/// stands for a pause.
pub(super) fn symbol_word(lang: Language, c: char) -> Option<&'static str> {
    let en = lang == Language::En;
    let pick = |e: &'static str, d: &'static str| Some(if en { e } else { d });
    match c {
        '&' => pick("and", "und"),
        '+' => pick("plus", "plus"),
        '=' => pick("equals", "gleich"),
        '@' => pick("at", "at"),
        '%' => pick("percent", "Prozent"),
        '‰' => pick("per mille", "Promille"),
        '$' => pick("dollars", "Dollar"),
        '€' => pick("euros", "Euro"),
        '£' => pick("pounds", "Pfund"),
        '¥' => pick("yen", "Yen"),
        '¢' => pick("cents", "Cent"),
        '°' => pick("degrees", "Grad"),
        '±' => pick("plus or minus", "plus minus"),
        '×' => pick("times", "mal"),
        '÷' => pick("divided by", "geteilt durch"),
        '<' => pick("less than", "kleiner als"),
        '>' => pick("greater than", "größer als"),
        '≤' => pick("less than or equal to", "kleiner oder gleich"),
        '≥' => pick("greater than or equal to", "größer oder gleich"),
        '≠' => pick("not equal to", "ungleich"),
        '≈' | '~' => pick("about", "etwa"),
        '©' => pick("copyright", "Copyright"),
        '§' => pick("section", "Paragraph"),
        '∞' => pick("infinity", "unendlich"),
        '√' => pick("square root of", "Wurzel aus"),
        '#' => pick("hash", "Raute"),
        '*' => pick("star", "Stern"),
        '/' => pick("slash", "Schrägstrich"),
        '→' | '⇒' | '➔' | '➜' | '⟶' | '←' | '⇐' | '↔' | '↦' => Some(","),
        '½' => pick("one half", "ein halb"),
        '¼' => pick("one quarter", "ein Viertel"),
        '¾' => pick("three quarters", "drei Viertel"),
        '⅓' => pick("one third", "ein Drittel"),
        '⅔' => pick("two thirds", "zwei Drittel"),
        _ => None,
    }
}

enum Run {
    Alpha(String),
    Digits(String),
    Sym(char),
}

fn tokenize(core: &str) -> Vec<Run> {
    let chars: Vec<char> = core.chars().collect();
    let n = chars.len();
    let mut runs = Vec::new();
    let mut i = 0;
    while i < n {
        let c = chars[i];
        if is_letter(c) {
            let mut j = i + 1;
            while j < n
                && (is_letter(chars[j])
                    || (chars[j] == '\'' && j + 1 < n && is_letter(chars[j + 1])))
            {
                j += 1;
            }
            runs.push(Run::Alpha(chars[i..j].iter().collect()));
            i = j;
        } else if c.is_ascii_digit() {
            let mut j = i + 1;
            while j < n && chars[j].is_ascii_digit() {
                j += 1;
            }
            runs.push(Run::Digits(chars[i..j].iter().collect()));
            i = j;
        } else {
            runs.push(Run::Sym(c));
            i += 1;
        }
    }
    runs
}

fn acronym_like(s: &str) -> bool {
    let n = s.chars().count();
    n == 1 || (n <= 5 && s.chars().all(char::is_uppercase))
}

fn spell(w: &str) -> String {
    let mut out = String::with_capacity(w.len() * 2);
    for c in w.chars() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn host_like(s: &str) -> bool {
    let host = s.split(['/', '?', '#']).next().unwrap_or("");
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|l| l.is_empty()) {
        return false;
    }
    if !labels
        .iter()
        .all(|l| l.chars().all(|c| c.is_alphanumeric() || c == '-'))
    {
        return false;
    }
    let last = labels[labels.len() - 1].to_lowercase();
    tables::TLDS.contains(&last.as_str())
}

// ------------------------------------------------------------------- engine

impl<'a> Engine<'a> {
    pub fn run(&self) -> String {
        let n = self.ch.len();
        let mut out = String::new();
        let mut i = 0;
        while i < n {
            let hit = self.step(i);
            let used = hit.used.clamp(1, n - i);
            let first = &self.ch[i];
            let last = &self.ch[i + used - 1];
            let mut trail = last.trail.as_str();
            if hit.dot && i + used < n && trail.starts_with('.') {
                trail = &trail[1..];
            }
            let lead = if hit.keep_lead {
                first.lead.as_str()
            } else {
                ""
            };
            let piece = format!("{lead}{}{trail}", hit.text);
            if !piece.is_empty() {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&piece);
            }
            i += used;
        }
        out
    }

    fn en(&self) -> bool {
        self.lang == Language::En
    }

    fn pick(&self, en: &'static str, de: &'static str) -> &'static str {
        if self.en() { en } else { de }
    }

    fn core(&self, i: usize) -> &'a str {
        self.ch.get(i).map_or("", |c| c.core.as_str())
    }

    fn prev_core(&self, i: usize) -> &'a str {
        if i == 0 { "" } else { self.core(i - 1) }
    }

    fn parse(&self, s: &str) -> Option<Number> {
        numbers::parse_number(s, self.lang)
    }

    fn render(&self, num: &Number, one: One) -> String {
        numbers::number_words(self.lang, num, one)
    }

    fn cardinal(&self, n: u128, one: One) -> String {
        match self.lang {
            Language::En => numbers::cardinal_en(n),
            Language::De => numbers::cardinal_de(n, one),
        }
    }

    fn step(&self, i: usize) -> Hit {
        let c = &self.ch[i];
        if c.core.is_empty() {
            return Hit::new(String::new(), 1);
        }
        if let Some(h) = self.currency_chunk(i) {
            return h;
        }
        if let Some(h) = self.abbrev(i) {
            return h;
        }
        if let Some(h) = self.lone_symbol(i) {
            return h;
        }
        if let Some(h) = self.numeric(i) {
            return h;
        }
        if let Some(h) = self.contextual(i) {
            return h;
        }
        Hit::new(self.generic(&c.core), 1)
    }

    // ------------------------------------------------------------ currency

    /// `CHF 12`, `USD 5.50`, `Fr. 12.50`, `$ 5`.
    fn currency_chunk(&self, i: usize) -> Option<Hit> {
        let c = &self.ch[i];
        let swiss_dot = c.core == "Fr" && c.trail == ".";
        let cur = if swiss_dot {
            Cur::Chf
        } else {
            tables::currency_symbol(&c.core)?
        };
        if !swiss_dot && !c.trail.is_empty() {
            return None;
        }
        let nx = self.ch.get(i + 1)?;
        if !nx.lead.is_empty() || !starts_digit(&nx.core) {
            return None;
        }
        let (text, extra, dot) = self.amount_at(i + 1, cur, &nx.core)?;
        Some(Hit::with(text, 2 + extra, dot))
    }

    /// An amount whose number is `body` (digits, maybe a glued scale letter)
    /// in chunk `j`; a scale word in the next chunk is eaten too.
    fn amount_at(&self, j: usize, cur: Cur, body: &str) -> Option<(String, usize, bool)> {
        let (np, suf) = split_num(body);
        if np.is_empty() {
            return None;
        }
        let num = self.parse(np)?;
        let mut extra = 0;
        let mut dot = false;
        let mut scale = None;
        if !suf.is_empty() {
            scale = Some(tables::scale_attached(suf)?);
        } else if self.ch[j].trail.is_empty()
            && let Some(nx) = self.ch.get(j + 1)
            && nx.lead.is_empty()
            && let Some(sc) = tables::scale_word(&nx.core, self.lang)
        {
            scale = Some(sc);
            extra = 1;
            dot = nx.trail.starts_with('.');
        }
        Some((self.amount(cur, &num, scale), extra, dot))
    }

    fn amount(&self, cur: Cur, num: &Number, scale: Option<Scale>) -> String {
        let lang = self.lang;
        let en = self.en();
        if let Some(sc) = scale {
            let one = if sc == Scale::Thousand {
                One::Ein
            } else {
                One::Eine
            };
            return format!(
                "{} {} {}",
                self.render(num, one),
                sc.name(lang, num.is_one()),
                cur.major(lang, false)
            );
        }
        let cents = match &num.frac {
            Some(f) if f.len() <= 2 && cur != Cur::Jpy => {
                let v: u128 = f.parse().unwrap_or(0);
                Some(if f.len() == 1 { v * 10 } else { v })
            }
            _ => None,
        };
        let Some(cents) = cents else {
            let singular = num.is_one();
            return format!(
                "{} {}",
                self.render(num, One::Ein),
                cur.major(lang, singular)
            );
        };
        let major = num.int_value();
        let mut parts: Vec<String> = Vec::new();
        match major {
            Some(m) if m > 0 || cents == 0 => {
                parts.push(self.cardinal(m, One::Ein));
                parts.push(cur.major(lang, m == 1).to_string());
            }
            Some(_) => {}
            None => {
                parts.push(numbers::int_words(lang, &num.int, One::Ein));
                parts.push(cur.major(lang, false).to_string());
            }
        }
        if cents > 0 {
            if parts.is_empty() {
                parts.push(self.cardinal(cents, One::Ein));
                if let Some(m) = cur.minor(lang, cents == 1) {
                    parts.push(m.to_string());
                }
            } else if en {
                parts.push(self.cardinal(cents, One::Ein));
                if let Some(m) = cur.minor(lang, cents == 1) {
                    parts.push(m.to_string());
                }
            } else {
                parts.push(self.cardinal(cents, One::Eins));
            }
        }
        parts.join(" ")
    }

    // -------------------------------------------------------- abbreviations

    fn abbrev(&self, i: usize) -> Option<Hit> {
        let c = &self.ch[i];
        let dotted = c.trail.starts_with('.');
        if dotted {
            let next = self.ch.get(i + 1);
            let next_digit = next.is_some_and(|n| n.lead.is_empty() && starts_digit(&n.core));
            let word = |t: &str| Some(Hit::with(t.to_string(), 1, true));
            match (self.lang, c.core.as_str()) {
                (Language::En, "No" | "no") if next_digit => return word("number"),
                (Language::En, "p") if next_digit => return word("page"),
                (Language::En, "pp") if next_digit => return word("pages"),
                (Language::En, "vol") if next_digit => return word("volume"),
                (Language::En, "Ch" | "ch") if next_digit => return word("chapter"),
                (Language::En, "Sec" | "sec") if next_digit => return word("section"),
                (Language::De, "S") if next_digit => return word("Seite"),
                (Language::En, "St") => {
                    // "St. Louis" is a saint; "123 Main St. Suite 5" is a street.
                    let upper = |s: &str| s.chars().next().is_some_and(char::is_uppercase);
                    let address =
                        i >= 2 && upper(self.prev_core(i)) && starts_digit(self.core(i - 2));
                    let saint = next.is_some_and(|n| upper(&n.core)) && !address;
                    return word(if saint { "Saint" } else { "Street" });
                }
                _ => {}
            }
        }
        // Known abbreviations, also spelled with spaces ("z. B.").
        for k in (1..=3).rev() {
            if i + k > self.ch.len() {
                continue;
            }
            let mut key = String::new();
            let mut ok = true;
            for j in 0..k {
                let cj = &self.ch[i + j];
                let last = j == k - 1;
                let core_ok = !cj.core.is_empty()
                    && cj.core.chars().count() <= 6
                    && cj.core.chars().all(|ch| ch.is_alphabetic() || ch == '.');
                let trail_ok = if last {
                    cj.trail.starts_with('.')
                } else {
                    cj.trail == "."
                };
                if !(core_ok && trail_ok && (j == 0 || cj.lead.is_empty())) {
                    ok = false;
                    break;
                }
                key.push_str(&cj.core.to_lowercase());
                key.push('.');
            }
            if ok && let Some(v) = tables::abbreviation(&key, self.lang) {
                return Some(Hit::with(v.to_string(), k, true));
            }
        }
        // German "Hauptstr." and friends.
        if dotted && self.lang == Language::De {
            let n = c.core.chars().count();
            if n > 3
                && c.core.to_lowercase().ends_with("str")
                && c.core.chars().all(char::is_alphabetic)
            {
                let stem: String = c.core.chars().take(n - 3).collect();
                return Some(Hit::with(format!("{stem}straße"), 1, true));
            }
        }
        // U.S.-based, Ph.D.-level
        if let Some((head, rest)) = c.core.split_once(".-")
            && head.contains('.')
            && rest.chars().next().is_some_and(is_letter)
        {
            let groups: Vec<&str> = head.split('.').collect();
            if groups
                .iter()
                .all(|g| (1..=2).contains(&g.chars().count()) && g.chars().all(char::is_alphabetic))
                && groups.iter().any(|g| g.chars().any(char::is_uppercase))
            {
                let letters: String = groups.concat().to_uppercase();
                return Some(Hit::new(
                    format!("{}-{}", spell(&letters), self.generic(rest)),
                    1,
                ));
            }
        }
        // U.S., Ph.D., p.s.
        if c.core.contains('.') {
            let groups: Vec<&str> = c.core.split('.').collect();
            let fits = groups.len() >= 2
                && groups.iter().all(|g| {
                    (1..=2).contains(&g.chars().count()) && g.chars().all(char::is_alphabetic)
                });
            let single = groups.iter().all(|g| g.chars().count() == 1);
            let upper = groups.iter().any(|g| g.chars().any(char::is_uppercase));
            if fits && (single || upper) {
                let letters: String = groups.concat().to_uppercase();
                return Some(Hit::with(spell(&letters), 1, dotted));
            }
        }
        // J. K. Rowling: two or more initials in a row.
        let is_initial = |cj: &Chunk| {
            cj.core.chars().count() == 1
                && cj.core.chars().all(char::is_uppercase)
                && cj.trail.starts_with('.')
        };
        if is_initial(c) {
            let mut k = 1;
            while k < 4
                && self
                    .ch
                    .get(i + k)
                    .is_some_and(|n| n.lead.is_empty() && is_initial(n))
            {
                k += 1;
            }
            if k >= 2 && (0..k - 1).all(|j| self.ch[i + j].trail == ".") {
                let letters: String = (0..k).map(|j| self.ch[i + j].core.as_str()).collect();
                return Some(Hit::with(spell(&letters), k, true));
            }
        }
        None
    }

    // ------------------------------------------------------- lone symbols

    fn between_numbers(&self, i: usize) -> bool {
        let p = self.prev_core(i);
        let n = self.core(i + 1);
        p.chars().last().is_some_and(|c| c.is_ascii_digit()) && starts_digit(n)
    }

    fn lone_symbol(&self, i: usize) -> Option<Hit> {
        let core = self.ch[i].core.as_str();
        if core.chars().any(char::is_alphanumeric) {
            return None;
        }
        let en = self.en();
        let words = |t: &str| Some(Hit::new(t.to_string(), 1));
        let between = self.between_numbers(i);
        match core {
            "->" | "=>" | "-->" | "==>" | "<-" | "<->" | "<=>" => return words(","),
            "<=" => return words(self.pick("less than or equal to", "kleiner oder gleich")),
            ">=" => return words(self.pick("greater than or equal to", "größer oder gleich")),
            "!=" => return words(self.pick("not equal to", "ungleich")),
            "==" => return words(self.pick("equals", "gleich")),
            "++" => return words("plus plus"),
            "-" => {
                if between {
                    let minus = self.ch[i + 1..].iter().any(|c| c.core == "=");
                    return words(if minus {
                        self.pick("minus", "minus")
                    } else {
                        self.pick("to", "bis")
                    });
                }
                return words("—");
            }
            "–" => {
                return words(if between {
                    self.pick("to", "bis")
                } else {
                    "—"
                });
            }
            "*" if between => return words(self.pick("times", "mal")),
            "/" => {
                return words(if en {
                    "slash"
                } else if between {
                    "Schrägstrich"
                } else {
                    "oder"
                });
            }
            _ => {}
        }
        let mut chars = core.chars();
        let first = chars.next()?;
        if core.chars().all(|c| c == first) && core.chars().count() > 1 {
            return Some(Hit::new(String::new(), 1)); // a rule line: ====, ***, ###
        }
        let mut parts: Vec<&str> = Vec::new();
        for c in core.chars() {
            if let Some(w) = symbol_word(self.lang, c) {
                parts.push(w);
            }
        }
        Some(Hit::new(parts.join(" "), 1))
    }

    // ------------------------------------------------------------- numbers

    fn numeric(&self, i: usize) -> Option<Hit> {
        let c = &self.ch[i];
        let core = c.core.as_str();
        // (555) 123-4567
        if c.lead == "("
            && c.trail == ")"
            && core.len() == 3
            && all_digits(core)
            && let Some(nx) = self.ch.get(i + 1)
            && nx.lead.is_empty()
            && let Some(rest) = self.phone_groups(&nx.core)
        {
            let text = format!("{}, {}", numbers::digit_words(self.lang, core), rest);
            let mut hit = Hit::new(text, 2);
            hit.keep_lead = false;
            return Some(hit);
        }
        let (prefix, rest) = split_prefix(core);
        if !starts_digit(rest) {
            return None;
        }
        if prefix.is_empty() {
            return Some(self.body(i, rest));
        }
        if prefix == "+"
            && let Some(h) = self.phone_plus(i, rest)
        {
            return Some(h);
        }
        if let Some(cur) = tables::currency_symbol(prefix) {
            if let Some((text, extra, dot)) = self.amount_at(i, cur, rest) {
                return Some(Hit::with(text, 1 + extra, dot));
            }
            // $5-10 and the like: the amounts, then the plural currency.
            let h = self.body(i, rest);
            let text = format!("{} {}", h.text, cur.major(self.lang, false));
            return Some(Hit::with(text, h.used, h.dot));
        }
        let word = match prefix {
            "+" => "plus",
            "-" => "minus",
            "~" | "≈" => self.pick("about", "etwa"),
            "±" => self.pick("plus or minus", "plus minus"),
            "<" => self.pick("less than", "kleiner als"),
            ">" => self.pick("greater than", "größer als"),
            "<=" | "≤" => self.pick("less than or equal to", "kleiner oder gleich"),
            ">=" | "≥" => self.pick("greater than or equal to", "größer oder gleich"),
            "#" => self.pick("number", "Nummer"),
            _ => "",
        };
        let mut h = self.body(i, rest);
        h.text = format!("{word} {}", h.text);
        Some(h)
    }

    /// Digit groups such as `123-4567`: read digit by digit, groups apart.
    fn phone_groups(&self, s: &str) -> Option<String> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() < 2 || !parts.iter().all(|p| all_digits(p)) {
            return None;
        }
        if parts.len() == 2 && !(parts[0].len() == 3 && (3..=4).contains(&parts[1].len())) {
            return None;
        }
        let words: Vec<String> = parts
            .iter()
            .map(|p| numbers::digit_words(self.lang, p))
            .collect();
        Some(words.join(", "))
    }

    /// `+41 79 123 45 67`: a plus and digit groups.
    fn phone_plus(&self, i: usize, rest: &str) -> Option<Hit> {
        let first: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
        if !rest
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '-' | '(' | ')'))
        {
            return None;
        }
        let mut groups = vec![first.clone()];
        let mut used = 1;
        let mut open = self.ch[i].trail.is_empty();
        while open && used < 9 {
            let Some(nx) = self.ch.get(i + used) else {
                break;
            };
            let digits: String = nx.core.chars().filter(|c| c.is_ascii_digit()).collect();
            let shape = nx.lead.is_empty()
                && !digits.is_empty()
                && digits.len() <= 6
                && nx.core.chars().all(|c| c.is_ascii_digit() || c == '-');
            if !shape {
                break;
            }
            groups.push(digits);
            open = nx.trail.is_empty();
            used += 1;
        }
        let total: usize = groups.iter().map(String::len).sum();
        if first.is_empty() || !(first.len() >= 6 || (used > 1 && total >= 7)) {
            return None;
        }
        let words: Vec<String> = groups
            .iter()
            .map(|g| numbers::digit_words(self.lang, g))
            .collect();
        Some(Hit::new(format!("plus {}", words.join(", ")), used))
    }

    /// A written form that starts with a digit (the sign is already gone).
    fn body(&self, i: usize, s: &str) -> Hit {
        if let Some(t) = self.special_number(s) {
            return Hit::new(t, 1);
        }
        if let Some(h) = self.time(i, s) {
            return h;
        }
        if let Some(h) = self.date(i, s) {
            return h;
        }
        if let Some(t) = self.digit_groups(s) {
            return Hit::new(t, 1);
        }
        let (np, suf) = split_num(s);
        if suf.is_empty() {
            self.pure(i, np)
        } else {
            self.with_suffix(i, np, suf)
        }
    }

    fn special_number(&self, s: &str) -> Option<String> {
        let one = |n: u128| self.cardinal(n, One::Eins);
        match s {
            "24/7" => Some(format!("{} {}", one(24), one(7))),
            "2K" | "4K" | "8K" => Some(format!("{} K", one(s[..1].parse().ok()?))),
            _ => None,
        }
    }

    /// `1-2-3` style groups and `555-1234`: digits one by one.
    fn digit_groups(&self, s: &str) -> Option<String> {
        if !s.contains('-') {
            return None;
        }
        self.phone_groups(s).or_else(|| {
            let parts: Vec<&str> = s.split('-').collect();
            if parts.len() >= 3 && parts.iter().all(|p| all_digits(p)) {
                let w: Vec<String> = parts
                    .iter()
                    .map(|p| numbers::digit_words(self.lang, p))
                    .collect();
                Some(w.join(", "))
            } else {
                None
            }
        })
    }

    fn pure(&self, i: usize, np: &str) -> Hit {
        if self.lang == Language::De
            && let Some(h) = self.de_ordinal(i, np)
        {
            return h;
        }
        // 10 000, 1 234,56
        if let Some((merged, last)) = self.grouped(i, np)
            && let Some(num) = self.parse(&merged)
            && let Some(mut h) = self.number_hit(last, &num, None)
        {
            h.used += last - i;
            return h;
        }
        // bis zum 31.12.
        if self.lang == Language::De
            && let Some(h) = self.de_short_date(i, np)
        {
            return h;
        }
        // 9.30 Uhr
        if self.lang == Language::De
            && self.ch[i].trail.is_empty()
            && self.core(i + 1) == "Uhr"
            && let Some((h, m)) = np.split_once('.')
            && (1..=2).contains(&h.len())
            && m.len() == 2
            && let (Some(h), Some(m)) = (parse_u32(h), parse_u32(m))
            && h <= 24
            && m <= 59
        {
            return Hit::new(self.time_words(h, m, None, None), 2);
        }
        let Some(num) = self.parse(np) else {
            return Hit::new(self.number_fallback(np), 1);
        };
        if let Some(y) = self.year_ctx(i, np) {
            return Hit::new(numbers::year(self.lang, y), 1);
        }
        if let Some(h) = self.mixed_fraction(i, &num) {
            return h;
        }
        self.number_hit(i, &num, None)
            .unwrap_or_else(|| Hit::new(self.render(&num, One::Eins), 1))
    }

    /// `10 000`, `1 234,56`: groups of three digits after a space. Returns
    /// the digits as one number and the index of the last chunk used.
    fn grouped(&self, i: usize, np: &str) -> Option<(String, usize)> {
        let c = &self.ch[i];
        if !all_digits(np) || np.len() > 3 || np.starts_with('0') || !c.trail.is_empty() {
            return None;
        }
        let mut merged = np.to_string();
        let mut last = i;
        while let Some(nx) = self.ch.get(last + 1) {
            let (g, rest) = split_num(&nx.core);
            let head = g.split(['.', ',']).next().unwrap_or("");
            let decimals = &g[head.len()..];
            if !nx.lead.is_empty() || !rest.is_empty() || head.len() != 3 || !all_digits(head) {
                break;
            }
            if !decimals.is_empty() && !decimals[1..].bytes().all(|b| b.is_ascii_digit()) {
                break;
            }
            merged.push_str(head);
            merged.push_str(decimals);
            last += 1;
            if !decimals.is_empty() || !nx.trail.is_empty() {
                break;
            }
        }
        (last > i).then_some((merged, last))
    }

    /// German `31.12.` (day and month, written with a closing dot) after a
    /// preposition: "bis zum 31.12.".
    fn de_short_date(&self, i: usize, np: &str) -> Option<Hit> {
        let c = &self.ch[i];
        let (d, m) = np.split_once('.')?;
        if !c.trail.starts_with('.') || m.contains('.') {
            return None;
        }
        let (d, m) = (parse_u32(d)?, parse_u32(m)?);
        let prev = self.prev_core(i).to_lowercase();
        if !(1..=31).contains(&d) || !(1..=12).contains(&m) || !DE_DATIVE.contains(&prev.as_str()) {
            return None;
        }
        let text = format!(
            "{}en {}",
            numbers::ordinal_de_stem(d as u128),
            tables::month_name(Language::De, m)
        );
        Some(Hit::with(text, 1, true))
    }

    /// Digits with separators that are no number (`1.2.3`, `1,2,3`).
    fn number_fallback(&self, np: &str) -> String {
        let mut out = String::new();
        let mut run = String::new();
        let flush = |run: &mut String, out: &mut String, lang: Language| {
            if run.is_empty() {
                return;
            }
            let w = if run.len() > 1 && run.starts_with('0') || run.len() > 3 {
                numbers::digit_words(lang, run)
            } else {
                numbers::int_words(lang, run, One::Eins)
            };
            if !out.is_empty() && !out.ends_with(',') {
                out.push(' ');
            }
            out.push_str(&w);
            run.clear();
        };
        for c in np.chars() {
            match c {
                '.' => {
                    flush(&mut run, &mut out, self.lang);
                    out.push(' ');
                    out.push_str(self.pick("point", "Punkt"));
                }
                ',' => {
                    flush(&mut run, &mut out, self.lang);
                    out.push(',');
                }
                d => run.push(d),
            }
        }
        flush(&mut run, &mut out, self.lang);
        out
    }

    fn de_ordinal(&self, i: usize, np: &str) -> Option<Hit> {
        let c = &self.ch[i];
        if c.trail != "." || np.len() > 4 || !all_digits(np) {
            return None;
        }
        let nx = self.ch.get(i + 1)?;
        if !nx.lead.is_empty() {
            return None;
        }
        let first = nx.core.chars().next()?;
        if !first.is_alphabetic() {
            return None;
        }
        let n: u128 = np.parse().ok()?;
        if n == 0 {
            return None;
        }
        let nx_dotted = nx.trail.starts_with('.');
        let abbr = if nx_dotted {
            tables::month_de_abbr(&nx.core)
        } else {
            None
        };
        let month_next = tables::month_de(&nx.core).is_some() || abbr.is_some();
        if np.len() == 4 && (1900..=2099).contains(&n) && !month_next && first.is_uppercase() {
            return None;
        }
        let prev = self.prev_core(i).to_lowercase();
        let ending = if DE_DATIVE.contains(&prev.as_str()) {
            "en"
        } else {
            "e"
        };
        let mut text = format!("{}{ending}", numbers::ordinal_de_stem(n));
        let mut used = 1;
        if let Some(m) = abbr {
            text.push(' ');
            text.push_str(tables::month_name(Language::De, m));
            used = 2;
        }
        Some(Hit::with(text, used, true))
    }

    /// Is the four-digit number `np` a year here?
    fn year_ctx(&self, i: usize, np: &str) -> Option<u32> {
        if np.len() != 4 {
            return None;
        }
        let v: u32 = np.parse().ok()?;
        if !(1100..=2099).contains(&v) {
            return None;
        }
        let prev = self.prev_core(i).to_lowercase();
        let next = self.core(i + 1);
        let is_month =
            |s: &str| tables::month_en(s, false).is_some() || tables::month_de(s).is_some();
        let quarter = {
            let b = prev.as_bytes();
            b.len() == 2 && matches!(b[0], b'q' | b'h') && b[1].is_ascii_digit()
        };
        let range_end = matches!(prev.as_str(), "and" | "to" | "und" | "bis")
            && i >= 2
            && all_digits(self.core(i - 2))
            && self.core(i - 2).len() == 4;
        let after_era = self
            .ch
            .get(i + 1)
            .is_some_and(|n| n.trail.starts_with('.') || n.trail.is_empty())
            && matches!(next, "AD" | "BC" | "CE" | "BCE" | "v" | "n");
        let ctx = if i == 0 {
            v >= 1900
        } else {
            YEAR_PREV.contains(&prev.as_str())
                || is_month(self.prev_core(i))
                || quarter
                || range_end
        };
        let quantity = self.ch.get(i + 1).is_some_and(|n| {
            n.lead.is_empty()
                && (n.core == "%"
                    || tables::is_unit(&n.core)
                    || tables::currency_symbol(&n.core).is_some()
                    || tables::currency_word(&n.core).is_some())
        });
        ((ctx || is_month(next) || after_era) && !quantity).then_some(v)
    }

    /// `2 3/4`, `1 ½`.
    fn mixed_fraction(&self, i: usize, num: &Number) -> Option<Hit> {
        let c = &self.ch[i];
        if !c.trail.is_empty() || num.frac.is_some() || num.int.contains('.') {
            return None;
        }
        let nx = self.ch.get(i + 1)?;
        if !nx.lead.is_empty() {
            return None;
        }
        let (a, b) = fraction_of(&nx.core)?;
        let n = num.int_value()?;
        let text = self.mixed_words(n, a, b)?;
        Some(Hit::new(text, 2))
    }

    fn mixed_words(&self, n: u128, a: u128, b: u128) -> Option<String> {
        let frac = numbers::fraction_words(self.lang, a, b)?;
        Some(match self.lang {
            Language::En if (a, b) == (1, 2) => format!("{} and a half", numbers::cardinal_en(n)),
            Language::En => format!("{} and {frac}", numbers::cardinal_en(n)),
            Language::De if (a, b) == (1, 2) => {
                format!("{}einhalb", numbers::cardinal_de(n, One::Ein))
            }
            Language::De => format!("{} und {frac}", numbers::cardinal_de(n, One::Eins)),
        })
    }

    fn plain_form(&self, i: usize, num: &Number) -> One {
        if self.en() || num.frac.is_some() {
            return One::Eins;
        }
        let c = &self.ch[i];
        if !c.trail.is_empty() {
            return One::Eins;
        }
        match self.ch.get(i + 1) {
            Some(nx)
                if nx.lead.is_empty() && nx.core.chars().next().is_some_and(char::is_uppercase) =>
            {
                de_one_before(&nx.core)
            }
            _ => One::Eins,
        }
    }

    fn tail(&self, i: usize, attached: Option<&str>, num: &Number) -> Option<TailInfo> {
        let c = &self.ch[i];
        let (s, extra, dotted) = match attached {
            Some(a) => (a, 0, false),
            None => {
                if !c.trail.is_empty() {
                    return None;
                }
                let nx = self.ch.get(i + 1)?;
                if !nx.lead.is_empty() {
                    return None;
                }
                (nx.core.as_str(), 1, nx.trail.starts_with('.'))
            }
        };
        let kind = self.classify_tail(s, attached.is_some(), dotted, num)?;
        let abbr_dot = dotted
            && (matches!(
                s,
                "Mio" | "Mrd" | "Tsd" | "Fr" | "SFr" | "sFr" | "a.m" | "p.m" | "A.M" | "P.M"
            ) || tables::unit_takes_dot(s));
        Some(TailInfo {
            kind,
            extra,
            dot: abbr_dot,
        })
    }

    fn classify_tail(&self, s: &str, attached: bool, dotted: bool, num: &Number) -> Option<Tail> {
        match s {
            "%" => return Some(Tail::Percent),
            "‰" => return Some(Tail::Permille),
            "Fr" if dotted => return Some(Tail::Cur(Cur::Chf)),
            "pm" | "PM" => return Some(Tail::Meridiem("P M")),
            "AM" => return Some(Tail::Meridiem("A M")),
            "am" if attached => return Some(Tail::Meridiem("A M")),
            "a.m" | "A.M" if dotted => return Some(Tail::Meridiem("A M")),
            "p.m" | "P.M" if dotted => return Some(Tail::Meridiem("P M")),
            _ => {}
        }
        if let Some(cur) = tables::currency_symbol(s) {
            return Some(Tail::Cur(cur));
        }
        if attached {
            if let Some(sc) = tables::scale_attached(s) {
                return Some(Tail::Scale(sc));
            }
        } else if let Some(sc) = tables::scale_word(s, self.lang)
            && (self.lang == Language::De
                || matches!(s, "thousand" | "million" | "billion" | "trillion"))
            && s.chars().next().is_some_and(|c| c.is_alphabetic())
        {
            return Some(Tail::Scale(sc));
        }
        if let Some(cur) = tables::currency_word(s)
            && num.frac.as_ref().is_some_and(|f| f.len() == 2)
        {
            return Some(Tail::Cur(cur));
        }
        if self.en()
            && !attached
            && let Some(m) = tables::month_en(s, false)
            && let Some(n) = num.int_value()
            && num.frac.is_none()
            && !num.has_leading_zero()
            && (1..=31).contains(&n)
        {
            return Some(Tail::Month(m));
        }
        // A spaced capital letter is only a unit for the common electrical ones.
        let single_upper = s.chars().count() == 1
            && s.chars().all(char::is_uppercase)
            && !matches!(s, "V" | "W" | "A" | "L");
        if (attached || !single_upper)
            && let Some((sing, fem)) = tables::unit_phrase(s, self.lang, true)
            && let Some((plur, _)) = tables::unit_phrase(s, self.lang, false)
        {
            return Some(Tail::Unit { sing, plur, fem });
        }
        None
    }

    /// The number with whatever follows it (`%`, a unit, a currency, a
    /// scale, a meridiem, an English month). `None` when `attached` is a
    /// suffix that means nothing to us.
    fn number_hit(&self, i: usize, num: &Number, attached: Option<&str>) -> Option<Hit> {
        let info = self.tail(i, attached, num);
        let Some(info) = info else {
            if attached.is_some() {
                return None;
            }
            return Some(Hit::new(self.render(num, self.plain_form(i, num)), 1));
        };
        let lang = self.lang;
        let mut used = 1 + info.extra;
        let mut dot = info.dot;
        let singular = num.is_one();
        let text = match info.kind {
            Tail::Percent => format!(
                "{} {}",
                self.render(num, One::Ein),
                self.pick("percent", "Prozent")
            ),
            Tail::Permille => {
                format!(
                    "{} {}",
                    self.render(num, One::Ein),
                    self.pick("per mille", "Promille")
                )
            }
            Tail::Unit { sing, plur, fem } => {
                let one = if fem { One::Eine } else { One::Ein };
                format!(
                    "{} {}",
                    self.render(num, one),
                    if singular { sing } else { plur }
                )
            }
            Tail::Cur(cur) => self.amount(cur, num, None),
            Tail::Scale(sc) => {
                let one = if sc == Scale::Thousand {
                    One::Ein
                } else {
                    One::Eine
                };
                let mut t = format!("{} {}", self.render(num, one), sc.name(lang, singular));
                let after_trail_empty = if info.extra == 1 {
                    self.ch[i + 1].trail.is_empty() || dot
                } else {
                    self.ch[i].trail.is_empty()
                };
                if after_trail_empty
                    && let Some(nx) = self.ch.get(i + used)
                    && nx.lead.is_empty()
                    && let Some(cur) = self.currency_designator(nx)
                {
                    t.push(' ');
                    t.push_str(cur.major(lang, false));
                    used += 1;
                    dot = nx.core == "Fr" && nx.trail.starts_with('.');
                }
                t
            }
            Tail::Meridiem(m) => format!("{} {m}", self.render(num, One::Eins)),
            Tail::Month(m) => {
                let n = num.int_value().unwrap_or(1);
                format!(
                    "{} of {}",
                    numbers::ordinal_en(n),
                    tables::month_name(lang, m)
                )
            }
        };
        Some(Hit::with(text, used, dot))
    }

    fn currency_designator(&self, c: &Chunk) -> Option<Cur> {
        if c.core == "Fr" && c.trail.starts_with('.') {
            return Some(Cur::Chf);
        }
        tables::currency_symbol(&c.core)
    }

    fn with_suffix(&self, i: usize, np: &str, suf: &str) -> Hit {
        let fallback = |this: &Self| -> Hit {
            let num = this.parse(np);
            let head = match &num {
                Some(n) => this.render(n, One::Eins),
                None => this.number_fallback(np),
            };
            Hit::new(format!("{head} {}", this.generic(suf)), 1)
        };
        let Some(first) = suf.chars().next() else {
            return self.pure(i, np);
        };
        let int_only = all_digits(np);
        // 5,- € (an amount without cents)
        if matches!(suf, ",-" | ",–" | ".-" | ",--") {
            return self.pure(i, np);
        }
        // 10%ig
        if self.lang == Language::De
            && let Some(rest) = suf.strip_prefix('%')
            && !rest.is_empty()
            && rest.chars().all(char::is_lowercase)
            && let Some(num) = self.parse(np)
        {
            return Hit::new(format!("{}prozent{rest}", self.render(&num, One::Eins)), 1);
        }
        // 3/4
        if let Some(den) = suf.strip_prefix('/') {
            if all_digits(den)
                && all_digits(np)
                && let Some((a, b)) = fraction_of(&format!("{np}/{den}"))
                && let Some(t) = numbers::fraction_words(self.lang, a, b)
            {
                return Hit::new(t, 1);
            }
            if let Some(num) = self.parse(np)
                && num.frac.is_some()
                && all_digits(den)
            {
                let of = self.pick("out of", "von");
                let dw = numbers::int_words(self.lang, den, One::Eins);
                return Hit::new(format!("{} {of} {dw}", self.render(&num, One::Eins)), 1);
            }
            return fallback(self);
        }
        // 5-10, 2020–2024, 5-year-old
        if first == '-' || first == '–' {
            let after = &suf[first.len_utf8()..];
            if starts_digit(after) {
                return self.range(i, np, after);
            }
            if after.chars().next().is_some_and(is_letter)
                && let Some(num) = self.parse(np)
            {
                let head = self.render(&num, One::Eins);
                let rest = self.generic(after);
                let joiner = if self.lang == Language::De && after.starts_with(char::is_lowercase) {
                    ""
                } else {
                    "-"
                };
                return Hit::new(format!("{head}{joiner}{rest}"), 1);
            }
            return fallback(self);
        }
        // 1½
        if let Some((a, b)) = fraction_of(suf)
            && int_only
            && let Some(n) = parse_u32(np)
            && let Some(t) = self.mixed_words(n as u128, a, b)
        {
            return Hit::new(t, 1);
        }
        if int_only {
            let n: Option<u128> = if np.len() <= numbers::MAX_DIGITS {
                np.parse().ok()
            } else {
                None
            };
            if let Some(n) = n {
                // 1st, 2nd, 21st
                if self.en() && is_ordinal_suffix(suf) {
                    return Hit::new(numbers::ordinal_en(n), 1);
                }
                // 90er, 1990er
                if self.lang == Language::De && suf == "er" {
                    let base = match self.year_decade(np) {
                        Some(y) => numbers::year_de(y),
                        None => numbers::cardinal_de(n, One::Ein),
                    };
                    return Hit::new(format!("{base}er"), 1);
                }
                // 1990s, 90s
                if self.en() && suf == "s" {
                    if let Some(y) = self.year_decade(np) {
                        return Hit::new(pluralize_last(&numbers::year_en(y)), 1);
                    }
                    if np.len() == 2 && n % 10 == 0 {
                        return Hit::new(pluralize_last(&numbers::cardinal_en(n)), 1);
                    }
                }
                // 2x
                if suf == "x" {
                    return Hit::new(
                        if self.en() {
                            format!("{} times", numbers::cardinal_en(n))
                        } else {
                            format!("{}mal", numbers::cardinal_de(n, One::Ein))
                        },
                        1,
                    );
                }
            }
        }
        if let Some(num) = self.parse(np)
            && let Some(h) = self.number_hit(i, &num, Some(suf))
        {
            return h;
        }
        fallback(self)
    }

    /// A four-digit round decade or a century (1990, 2000) for "1990s".
    fn year_decade(&self, np: &str) -> Option<u32> {
        if np.len() != 4 {
            return None;
        }
        let v: u32 = np.parse().ok()?;
        ((1100..=2099).contains(&v) && v % 10 == 0).then_some(v)
    }

    fn range(&self, i: usize, np1: &str, after: &str) -> Hit {
        let (np2, suf2) = split_num(after);
        let to = self.pick("to", "bis");
        let (Some(n1), Some(n2)) = (self.parse(np1), self.parse(np2)) else {
            let t = format!(
                "{} {to} {}",
                self.number_fallback(np1),
                self.number_fallback(np2)
            );
            return Hit::new(t, 1);
        };
        let year_like = |s: &str| s.len() == 4 && matches!(s.parse::<u32>(), Ok(1100..=2099));
        let years = year_like(np1) && (year_like(np2) || (np2.len() == 2 && all_digits(np2)));
        let (a, mut b) = if years {
            let y1 = numbers::year(self.lang, np1.parse().unwrap_or(2000));
            let y2 = if year_like(np2) {
                numbers::year(self.lang, np2.parse().unwrap_or(2000))
            } else {
                self.render(&n2, One::Eins)
            };
            (y1, y2)
        } else {
            (self.render(&n1, One::Eins), self.render(&n2, One::Eins))
        };
        let mut used = 1;
        let mut dot = false;
        if !years {
            let attached = if suf2.is_empty() { None } else { Some(suf2) };
            let info = self.tail(i, attached, &n2);
            if attached.is_some() && info.is_none() {
                b = format!("{b} {}", self.generic(suf2));
            }
            if let Some(info) = info {
                let singular = n2.is_one();
                let tail = match info.kind {
                    Tail::Percent => Some(self.pick("percent", "Prozent").to_string()),
                    Tail::Permille => Some(self.pick("per mille", "Promille").to_string()),
                    Tail::Unit { sing, plur, fem } => {
                        let one = if fem { One::Eine } else { One::Ein };
                        if self.lang == Language::De && singular {
                            b = self.render(&n2, one);
                        }
                        Some(if singular { sing } else { plur })
                    }
                    Tail::Cur(cur) => Some(cur.major(self.lang, singular).to_string()),
                    _ => None,
                };
                if let Some(t) = tail {
                    b = format!("{b} {t}");
                    used += info.extra;
                    dot = info.dot;
                }
            }
        }
        Hit::with(format!("{a} {to} {b}"), used, dot)
    }

    // ---------------------------------------------------------- times, dates

    fn time(&self, i: usize, s: &str) -> Option<Hit> {
        let c = &self.ch[i];
        let (h, m, sec, suf) = parse_time(s);
        // ratios: 3:1, 16:9
        let (Some(h), Some(m)) = (h, m) else {
            return self.ratio(s);
        };
        let mut mer = match suf {
            "" => None,
            "am" | "AM" => Some("A M"),
            "pm" | "PM" => Some("P M"),
            _ => return None,
        };
        let valid = h <= 24 && m <= 59 && sec.is_none_or(|s| s <= 59);
        if !valid {
            return self.ratio(s);
        }
        let mut used = 1;
        let mut dot = false;
        if mer.is_none()
            && suf.is_empty()
            && c.trail.is_empty()
            && let Some(nx) = self.ch.get(i + 1)
            && nx.lead.is_empty()
        {
            match nx.core.as_str() {
                "am" | "pm" | "AM" | "PM" if self.en() => {
                    mer = Some(if nx.core.eq_ignore_ascii_case("am") {
                        "A M"
                    } else {
                        "P M"
                    });
                    used = 2;
                }
                "a.m" | "A.M" | "p.m" | "P.M" if nx.trail.starts_with('.') => {
                    mer = Some(if nx.core.starts_with(['a', 'A']) {
                        "A M"
                    } else {
                        "P M"
                    });
                    used = 2;
                    dot = true;
                }
                "Uhr" if self.lang == Language::De => used = 2,
                _ => {}
            }
        }
        Some(Hit::with(self.time_words(h, m, sec, mer), used, dot))
    }

    fn ratio(&self, s: &str) -> Option<Hit> {
        let (a, b) = s.split_once(':')?;
        if !all_digits(a) || !all_digits(b) || a.len() > 6 || b.len() > 6 {
            return None;
        }
        let to = self.pick("to", "zu");
        let wa = numbers::int_words(self.lang, a, One::Eins);
        let wb = numbers::int_words(self.lang, b, One::Eins);
        Some(Hit::new(format!("{wa} {to} {wb}"), 1))
    }

    fn time_words(&self, h: u32, m: u32, sec: Option<u32>, mer: Option<&str>) -> String {
        let hw = |one: One| self.cardinal(h as u128, one);
        if let Some(sec) = sec {
            // A duration: 1:02:03
            let unit = |n: u32, en1: &str, enp: &str, de1: &str, dep: &str| -> Option<String> {
                if n == 0 {
                    return None;
                }
                Some(match self.lang {
                    Language::En => {
                        format!(
                            "{} {}",
                            numbers::cardinal_en(n as u128),
                            if n == 1 { en1 } else { enp }
                        )
                    }
                    Language::De => format!(
                        "{} {}",
                        numbers::cardinal_de(n as u128, One::Eine),
                        if n == 1 { de1 } else { dep }
                    ),
                })
            };
            let parts: Vec<String> = [
                unit(h, "hour", "hours", "Stunde", "Stunden"),
                unit(m, "minute", "minutes", "Minute", "Minuten"),
                unit(sec, "second", "seconds", "Sekunde", "Sekunden"),
            ]
            .into_iter()
            .flatten()
            .collect();
            return if parts.is_empty() {
                self.pick("zero seconds", "null Sekunden").to_string()
            } else {
                parts.join(" ")
            };
        }
        match self.lang {
            Language::En => {
                let mut t = if m == 0 {
                    if mer.is_some() {
                        hw(One::Eins)
                    } else if h == 0 || h == 24 {
                        "midnight".to_string()
                    } else if h > 12 {
                        format!("{} hundred", hw(One::Eins))
                    } else {
                        format!("{} o'clock", hw(One::Eins))
                    }
                } else if m < 10 {
                    format!("{} oh {}", hw(One::Eins), numbers::cardinal_en(m as u128))
                } else {
                    format!("{} {}", hw(One::Eins), numbers::cardinal_en(m as u128))
                };
                if let Some(mer) = mer {
                    t.push(' ');
                    t.push_str(mer);
                }
                t
            }
            Language::De => {
                let mut t = format!("{} Uhr", hw(One::Ein));
                if m > 0 {
                    t.push(' ');
                    t.push_str(&numbers::cardinal_de(m as u128, One::Eins));
                }
                if let Some(mer) = mer {
                    t.push(' ');
                    t.push_str(mer);
                }
                t
            }
        }
    }

    fn date(&self, i: usize, s: &str) -> Option<Hit> {
        let (y, m, d) = self.parse_date(s)?;
        let text = match self.lang {
            Language::En => format!(
                "{} {}, {}",
                tables::month_name(Language::En, m),
                numbers::ordinal_en(d as u128),
                numbers::year_en(y)
            ),
            Language::De => {
                let prev = self.prev_core(i).to_lowercase();
                let ending = if DE_DATIVE.contains(&prev.as_str()) {
                    "en"
                } else {
                    "e"
                };
                format!(
                    "{}{ending} {} {}",
                    numbers::ordinal_de_stem(d as u128),
                    tables::month_name(Language::De, m),
                    numbers::year_de(y)
                )
            }
        };
        Some(Hit::new(text, 1))
    }

    /// (year, month, day) for `2026-12-03`, `03.12.2026`, `12/03/2026`.
    fn parse_date(&self, s: &str) -> Option<(u32, u32, u32)> {
        let year_of = |p: &str| -> Option<u32> {
            match p.len() {
                4 => parse_u32(p).filter(|y| (1000..=2999).contains(y)),
                2 => parse_u32(p).map(|y| if y < 70 { 2000 + y } else { 1900 + y }),
                _ => None,
            }
        };
        let small = |p: &str| (1..=2).contains(&p.len()).then(|| parse_u32(p)).flatten();
        let valid = |y: u32, m: u32, d: u32| {
            ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((y, m, d))
        };
        let order = |a: u32, b: u32, month_first: bool, y: u32| {
            let (mut m, mut d) = if month_first { (a, b) } else { (b, a) };
            if m > 12 && d <= 12 {
                std::mem::swap(&mut m, &mut d);
            }
            valid(y, m, d)
        };
        for (sep, kind) in [('-', 0), ('.', 1), ('/', 2)] {
            let parts: Vec<&str> = s.split(sep).collect();
            if parts.len() != 3 {
                continue;
            }
            match kind {
                0 => {
                    if parts[0].len() == 4 {
                        let y = year_of(parts[0])?;
                        return valid(y, small(parts[1])?, small(parts[2])?);
                    }
                    if parts[2].len() == 4 {
                        let y = year_of(parts[2])?;
                        return order(small(parts[0])?, small(parts[1])?, self.en(), y);
                    }
                }
                1 => {
                    let y = year_of(parts[2])?;
                    return order(small(parts[0])?, small(parts[1])?, false, y);
                }
                _ => {
                    let y = year_of(parts[2])?;
                    return order(small(parts[0])?, small(parts[1])?, self.en(), y);
                }
            }
        }
        None
    }

    // ------------------------------------------------------ words in context

    fn contextual(&self, i: usize) -> Option<Hit> {
        let c = &self.ch[i];
        // March 14th, 2026 / Dec 3
        if self.en()
            && let Some(m) = tables::month_en(&c.core, true)
            && (c.trail.is_empty() || c.trail == ".")
            && let Some(nx) = self.ch.get(i + 1)
            && nx.lead.is_empty()
        {
            let (np, suf) = split_num(&nx.core);
            let ok_suffix = suf.is_empty() || is_ordinal_suffix(suf);
            if let Some(d) = parse_u32(np).filter(|d| np.len() <= 2 && (1..=31).contains(d))
                && ok_suffix
            {
                let mut text = format!(
                    "{} {}",
                    tables::month_name(Language::En, m),
                    numbers::ordinal_en(d as u128)
                );
                let mut used = 2;
                if let Some(y) = self.ch.get(i + 2)
                    && y.lead.is_empty()
                    && y.core.len() == 4
                    && let Some(v) = parse_u32(&y.core).filter(|v| (1000..=2099).contains(v))
                    && (nx.trail.is_empty() || nx.trail == ",")
                {
                    text.push_str(if nx.trail == "," { ", " } else { " " });
                    text.push_str(&numbers::year_en(v));
                    used = 3;
                }
                return Some(Hit::new(text, used));
            }
        }
        // 3 x 4
        if c.core == "x" && self.between_numbers(i) {
            return Some(Hit::new(self.pick("times", "mal").to_string(), 1));
        }
        None
    }

    // ----------------------------------------------------- everything else

    fn generic(&self, core: &str) -> String {
        if let Some(t) = self.net_token(core) {
            return t;
        }
        match core {
            "C++" => return "C plus plus".into(),
            "C#" => return "C sharp".into(),
            "F#" => return "F sharp".into(),
            "AT&T" => return format!("A T {} T", self.pick("and", "und")),
            _ => {}
        }
        if let Some(v) = core.strip_prefix(['v', 'V'])
            && v.contains('.')
            && v.split('.').all(all_digits)
        {
            let groups: Vec<String> = v
                .split('.')
                .map(|g| numbers::int_words(self.lang, g, One::Eins))
                .collect();
            let point = format!(" {} ", self.pick("point", "Punkt"));
            return format!(
                "{} {}",
                self.pick("version", "Version"),
                groups.join(&point)
            );
        }
        self.runs(core)
    }

    /// E-mail addresses and web or file names.
    fn net_token(&self, core: &str) -> Option<String> {
        if let Some((local, domain)) = core.split_once('@')
            && !local.is_empty()
            && !domain.contains('@')
            && host_like(domain)
        {
            return Some(format!(
                "{} at {}",
                self.net_words(local),
                self.net_words(domain)
            ));
        }
        let mut scheme = false;
        let mut rest = core;
        for p in ["https://", "http://"] {
            if core
                .get(..p.len())
                .is_some_and(|h| h.eq_ignore_ascii_case(p))
            {
                rest = &core[p.len()..];
                scheme = true;
            }
        }
        let www = rest
            .get(..4)
            .is_some_and(|h| h.eq_ignore_ascii_case("www."))
            && rest.len() > 4;
        if rest.is_empty() || !(scheme || www || host_like(rest)) {
            return None;
        }
        Some(self.net_words(rest))
    }

    fn net_words(&self, s: &str) -> String {
        let mut out = String::new();
        let push = |w: &str, out: &mut String| {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(w);
        };
        for run in tokenize(s) {
            match run {
                Run::Alpha(w) => push(&w, &mut out),
                Run::Digits(d) => push(&numbers::digit_words(self.lang, &d), &mut out),
                Run::Sym(c) => {
                    let w = match c {
                        '.' => self.pick("dot", "Punkt"),
                        '/' => self.pick("slash", "Schrägstrich"),
                        '-' => self.pick("dash", "Bindestrich"),
                        '_' => self.pick("underscore", "Unterstrich"),
                        '?' => self.pick("question mark", "Fragezeichen"),
                        '=' => self.pick("equals", "gleich"),
                        '&' => self.pick("and", "und"),
                        '#' => self.pick("hash", "Raute"),
                        ':' => self.pick("colon", "Doppelpunkt"),
                        '~' => self.pick("tilde", "Tilde"),
                        '%' => self.pick("percent", "Prozent"),
                        '+' => self.pick("plus", "plus"),
                        _ => continue,
                    };
                    push(w, &mut out);
                }
            }
        }
        out
    }

    fn should_spell(&self, w: &str) -> bool {
        if tables::is_kept(w) {
            return false;
        }
        if tables::is_spelled(w) {
            return !(self.caps && tables::is_ambiguous(w));
        }
        if self.caps {
            return false;
        }
        !w.chars().any(|c| "AEIOUYÄÖÜ".contains(c))
    }

    fn alpha_word(&self, w: &str) -> String {
        match w {
            "OK" => return "okay".into(),
            "GmbH" => return "G m b H".into(),
            _ => {}
        }
        let n = w.chars().count();
        let caps_word = |s: &str| {
            let k = s.chars().count();
            (2..=5).contains(&k) && s.chars().all(char::is_uppercase)
        };
        if caps_word(w) && self.should_spell(w) {
            return spell(w);
        }
        if n >= 3 {
            for suffix in ["'s", "s"] {
                if let Some(base) = w.strip_suffix(suffix)
                    && caps_word(base)
                    && self.should_spell(base)
                {
                    return format!("{}{suffix}", spell(base));
                }
            }
        }
        w.to_string()
    }

    /// Letters, digits and symbols inside one chunk.
    fn runs(&self, core: &str) -> String {
        let runs = tokenize(core);
        let n = runs.len();
        let mut out = String::new();
        let word_at = |k: usize| -> Option<&str> {
            match runs.get(k)? {
                Run::Alpha(w) | Run::Digits(w) => Some(w.as_str()),
                Run::Sym(_) => None,
            }
        };
        let push = |w: &str, out: &mut String| {
            if w.is_empty() {
                return;
            }
            if !out.is_empty() && !out.ends_with('-') {
                out.push(' ');
            }
            out.push_str(w);
        };
        for (k, run) in runs.iter().enumerate() {
            match run {
                Run::Alpha(w) => push(&self.alpha_word(w), &mut out),
                Run::Digits(d) => {
                    let w = if d.len() > 3 || (d.len() > 1 && d.starts_with('0')) {
                        numbers::digit_words(self.lang, d)
                    } else {
                        numbers::int_words(self.lang, d, One::Eins)
                    };
                    push(&w, &mut out);
                }
                Run::Sym(c) => {
                    let prev = if k > 0 { word_at(k - 1) } else { None };
                    let next = word_at(k + 1);
                    match c {
                        '-' | '–' => {
                            if prev.is_some() && next.is_some() {
                                out.push('-');
                            }
                        }
                        '.' => {
                            let after = matches!(runs.get(k + 1), Some(Run::Digits(_)));
                            let digits = after
                                && (k == 0 || matches!(runs.get(k - 1), Some(Run::Digits(_))));
                            let w = if digits {
                                self.pick("point", "Punkt")
                            } else {
                                self.pick("dot", "Punkt")
                            };
                            push(w, &mut out);
                        }
                        ',' => {
                            let digits =
                                matches!(runs.get(k.wrapping_sub(1)), Some(Run::Digits(_)))
                                    && matches!(runs.get(k + 1), Some(Run::Digits(_)));
                            if digits {
                                push(self.pick("comma", "Komma"), &mut out);
                            } else {
                                out.push(',');
                            }
                        }
                        '/' => {
                            let (Some(p), Some(nx)) = (prev, next) else {
                                continue;
                            };
                            let per = matches!(
                                nx.to_lowercase().as_str(),
                                "second"
                                    | "minute"
                                    | "hour"
                                    | "day"
                                    | "week"
                                    | "month"
                                    | "year"
                                    | "sekunde"
                                    | "stunde"
                                    | "tag"
                                    | "woche"
                                    | "monat"
                                    | "jahr"
                            ) && !all_digits(p);
                            let w = if per {
                                self.pick("per", "pro")
                            } else if (p.eq_ignore_ascii_case("and")
                                && nx.eq_ignore_ascii_case("or"))
                                || (p.eq_ignore_ascii_case("und")
                                    && nx.eq_ignore_ascii_case("oder"))
                            {
                                ""
                            } else if self.en() {
                                "slash"
                            } else if (acronym_like(p) || all_digits(p))
                                && (acronym_like(nx) || all_digits(nx))
                            {
                                "Schrägstrich"
                            } else {
                                "oder"
                            };
                            push(w, &mut out);
                        }
                        '#' => {
                            let w = if matches!(runs.get(k + 1), Some(Run::Digits(_))) {
                                self.pick("number", "Nummer")
                            } else {
                                self.pick("hashtag", "Hashtag")
                            };
                            push(w, &mut out);
                        }
                        ':' => {
                            if prev.is_some() && next.is_some() {
                                push(self.pick("colon", "Doppelpunkt"), &mut out);
                            }
                        }
                        '*' | '\'' | '"' | '(' | ')' | '!' | '?' | ';' => {}
                        c => {
                            if let Some(w) = symbol_word(self.lang, *c) {
                                if w == "," {
                                    out.push(',');
                                } else {
                                    push(w, &mut out);
                                }
                            }
                        }
                    }
                }
            }
        }
        let _ = n;
        out
    }
}

/// Plural of the last word: "ninety" to "nineties", "thousand" to "thousands".
fn pluralize_last(words: &str) -> String {
    if let Some(stem) = words.strip_suffix('y') {
        format!("{stem}ies")
    } else {
        format!("{words}s")
    }
}

/// `(hour, minute, second, suffix)` of `H:MM[:SS]` followed by a suffix, or
/// `None` entries when `s` does not start with that shape.
fn parse_time(s: &str) -> (Option<u32>, Option<u32>, Option<u32>, &str) {
    let b = s.as_bytes();
    let digits = |from: usize| {
        let mut j = from;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        j
    };
    let h_end = digits(0);
    if !(1..=2).contains(&h_end) || b.get(h_end) != Some(&b':') {
        return (None, None, None, "");
    }
    let m_end = digits(h_end + 1);
    if m_end - (h_end + 1) != 2 {
        // `3:1`: not a clock time, left to the ratio rule.
        return (None, None, None, "");
    }
    let h = s[..h_end].parse().ok();
    let m = s[h_end + 1..m_end].parse().ok();
    if b.get(m_end) == Some(&b':') {
        let s_end = digits(m_end + 1);
        if s_end - (m_end + 1) == 2 {
            let sec = s[m_end + 1..s_end].parse().ok();
            return (h, m, sec, &s[s_end..]);
        }
    }
    (h, m, None, &s[m_end..])
}
