// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Numbers as words: cardinals, ordinals and years in US English and in
//! standard German, plus parsing of written numbers in either convention.

use crate::Language;

const EN_ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const EN_TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
const EN_SCALES: [&str; 7] = [
    "",
    "thousand",
    "million",
    "billion",
    "trillion",
    "quadrillion",
    "quintillion",
];

const DE_ONES: [&str; 20] = [
    "null",
    "eins",
    "zwei",
    "drei",
    "vier",
    "fünf",
    "sechs",
    "sieben",
    "acht",
    "neun",
    "zehn",
    "elf",
    "zwölf",
    "dreizehn",
    "vierzehn",
    "fünfzehn",
    "sechzehn",
    "siebzehn",
    "achtzehn",
    "neunzehn",
];
const DE_TENS: [&str; 10] = [
    "", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig",
];
const DE_SCALE_ONE: [&str; 7] = [
    "",
    "Tausend",
    "Million",
    "Milliarde",
    "Billion",
    "Billiarde",
    "Trillion",
];
const DE_SCALE_MANY: [&str; 7] = [
    "",
    "Tausend",
    "Millionen",
    "Milliarden",
    "Billionen",
    "Billiarden",
    "Trillionen",
];

/// Numbers with more digits than this are read digit by digit.
pub const MAX_DIGITS: usize = 21;

/// The German form of a final "one": "eins" on its own, "ein" before a
/// masculine or neuter noun, "eine" before a feminine one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum One {
    Eins,
    Ein,
    Eine,
}

fn groups(mut n: u128) -> Vec<u32> {
    let mut v = Vec::new();
    while n > 0 {
        v.push((n % 1000) as u32);
        n /= 1000;
    }
    v
}

// ---------------------------------------------------------------- English

fn en_below_100(n: u32) -> String {
    if n < 20 {
        EN_ONES[n as usize].to_string()
    } else {
        let tens = EN_TENS[(n / 10) as usize];
        if n.is_multiple_of(10) {
            tens.to_string()
        } else {
            format!("{tens}-{}", EN_ONES[(n % 10) as usize])
        }
    }
}

fn en_below_1000(n: u32) -> String {
    let (h, r) = (n / 100, n % 100);
    match (h, r) {
        (0, _) => en_below_100(r),
        (_, 0) => format!("{} hundred", EN_ONES[h as usize]),
        _ => format!("{} hundred {}", EN_ONES[h as usize], en_below_100(r)),
    }
}

/// "one hundred five" (US style, no "and").
pub fn cardinal_en(n: u128) -> String {
    if n == 0 {
        return "zero".into();
    }
    let g = groups(n);
    let mut parts = Vec::new();
    for (idx, &v) in g.iter().enumerate().rev() {
        if v == 0 {
            continue;
        }
        let w = en_below_1000(v);
        if idx == 0 {
            parts.push(w);
        } else {
            parts.push(format!("{w} {}", EN_SCALES[idx.min(6)]));
        }
    }
    parts.join(" ")
}

/// "first", "twenty-first", "one hundredth".
pub fn ordinal_en(n: u128) -> String {
    let words = cardinal_en(n);
    let cut = words.rfind([' ', '-']).map_or(0, |p| p + 1);
    let (head, last) = words.split_at(cut);
    let ord = match last {
        "one" => "first".to_string(),
        "two" => "second".to_string(),
        "three" => "third".to_string(),
        "five" => "fifth".to_string(),
        "eight" => "eighth".to_string(),
        "nine" => "ninth".to_string(),
        "twelve" => "twelfth".to_string(),
        w if w.ends_with('y') => format!("{}ieth", &w[..w.len() - 1]),
        w => format!("{w}th"),
    };
    format!("{head}{ord}")
}

/// A year: "nineteen ninety-nine", "two thousand five", "twenty twenty-six".
pub fn year_en(n: u32) -> String {
    match n {
        1000 | 2000..=2009 => cardinal_en(n as u128),
        1001..=2099 => {
            let (hi, lo) = (n / 100, n % 100);
            match lo {
                0 => format!("{} hundred", en_below_100(hi)),
                1..=9 => format!("{} oh {}", en_below_100(hi), EN_ONES[lo as usize]),
                _ => format!("{} {}", en_below_100(hi), en_below_100(lo)),
            }
        }
        _ => cardinal_en(n as u128),
    }
}

// ----------------------------------------------------------------- German

fn de_below_100(n: u32, one: One) -> String {
    if n < 20 {
        if n == 1 {
            match one {
                One::Eins => "eins",
                One::Ein => "ein",
                One::Eine => "eine",
            }
            .to_string()
        } else {
            DE_ONES[n as usize].to_string()
        }
    } else {
        let (t, u) = (n / 10, n % 10);
        if u == 0 {
            DE_TENS[t as usize].to_string()
        } else {
            let unit = if u == 1 { "ein" } else { DE_ONES[u as usize] };
            format!("{unit}und{}", DE_TENS[t as usize])
        }
    }
}

/// `bare`: a leading "hundert" without the "ein" (100 = "hundert").
fn de_below_1000(n: u32, one: One, bare: bool) -> String {
    let (h, r) = (n / 100, n % 100);
    let mut s = String::new();
    if h > 0 {
        if h == 1 {
            if !bare {
                s.push_str("ein");
            }
        } else {
            s.push_str(DE_ONES[h as usize]);
        }
        s.push_str("hundert");
    }
    if r > 0 {
        s.push_str(&de_below_100(r, one));
    }
    s
}

/// German cardinal; numbers below a million are one word.
pub fn cardinal_de(n: u128, one: One) -> String {
    if n == 0 {
        return "null".into();
    }
    let g = groups(n);
    let top = g.len() - 1;
    let mut parts: Vec<String> = Vec::new();
    let mut glued = String::new();
    for (idx, &v) in g.iter().enumerate().rev() {
        if v == 0 {
            continue;
        }
        match idx {
            0 => glued.push_str(&de_below_1000(v, one, idx == top)),
            1 => {
                if v == 1 && idx == top {
                    glued.push_str("tausend");
                } else {
                    glued.push_str(&de_below_1000(v, One::Ein, idx == top));
                    glued.push_str("tausend");
                }
            }
            _ => {
                let k = idx.min(6);
                if v == 1 {
                    parts.push(format!("eine {}", DE_SCALE_ONE[k]));
                } else {
                    parts.push(format!(
                        "{} {}",
                        de_below_1000(v, One::Eine, idx == top),
                        DE_SCALE_MANY[k]
                    ));
                }
            }
        }
    }
    if !glued.is_empty() {
        parts.push(glued);
    }
    parts.join(" ")
}

fn de_ord_small(n: u32) -> &'static str {
    match n {
        1 => "erst",
        2 => "zweit",
        3 => "dritt",
        4 => "viert",
        5 => "fünft",
        6 => "sechst",
        7 => "siebt",
        8 => "acht",
        9 => "neunt",
        10 => "zehnt",
        11 => "elft",
        12 => "zwölft",
        13 => "dreizehnt",
        14 => "vierzehnt",
        15 => "fünfzehnt",
        16 => "sechzehnt",
        17 => "siebzehnt",
        18 => "achtzehnt",
        _ => "neunzehnt",
    }
}

/// The stem of a German ordinal: "erst", "dritt", "einundzwanzigst". Add
/// "e" or "en" for the declined form.
pub fn ordinal_de_stem(n: u128) -> String {
    if n == 0 {
        return "nullt".into();
    }
    let low = (n % 100) as u32;
    if low == 0 {
        format!("{}st", cardinal_de(n, One::Ein))
    } else if low < 20 {
        let head = n - low as u128;
        if head == 0 {
            de_ord_small(low).to_string()
        } else {
            format!("{}{}", cardinal_de(head, One::Ein), de_ord_small(low))
        }
    } else {
        format!("{}st", cardinal_de(n, One::Ein))
    }
}

/// "neunzehnhundertneunundneunzig", "zweitausendfünf".
pub fn year_de(n: u32) -> String {
    match n {
        1100..=1999 => {
            let (hi, lo) = (n / 100, n % 100);
            let mut s = de_below_100(hi, One::Ein);
            s.push_str("hundert");
            if lo > 0 {
                s.push_str(&de_below_100(lo, One::Eins));
            }
            s
        }
        _ => cardinal_de(n as u128, One::Eins),
    }
}

// ------------------------------------------------------------ both languages

/// Year as words in `lang`.
pub fn year(lang: Language, n: u32) -> String {
    match lang {
        Language::En => year_en(n),
        Language::De => year_de(n),
    }
}

/// Every digit of `s` as a word, separated by spaces; other characters are
/// ignored.
pub fn digit_words(lang: Language, s: &str) -> String {
    const EN: [&str; 10] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    const DE: [&str; 10] = [
        "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun",
    ];
    let table = if lang == Language::En { &EN } else { &DE };
    let mut out = String::with_capacity(s.len() * 5);
    for c in s.chars() {
        if let Some(d) = c.to_digit(10)
            && c.is_ascii_digit()
        {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(table[d as usize]);
        }
    }
    out
}

/// An integer given as digits, as a cardinal. Leading zeros are dropped;
/// numbers that are too long are read digit by digit.
pub fn int_words(lang: Language, digits: &str, one: One) -> String {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        return digit_words(lang, "0");
    }
    if trimmed.len() > MAX_DIGITS {
        return digit_words(lang, trimmed);
    }
    match trimmed.parse::<u128>() {
        Ok(n) => match lang {
            Language::En => cardinal_en(n),
            Language::De => cardinal_de(n, one),
        },
        Err(_) => digit_words(lang, trimmed),
    }
}

/// A written number, in the digits and separators `parse_number` accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number {
    /// Integer digits, thousands separators removed (leading zeros kept).
    pub int: String,
    /// Digits after the decimal separator.
    pub frac: Option<String>,
}

impl Number {
    /// Exactly the integer one (so a unit stays singular).
    pub fn is_one(&self) -> bool {
        self.frac.is_none() && self.int.trim_start_matches('0') == "1"
    }

    /// The integer part, when it is small enough.
    pub fn int_value(&self) -> Option<u128> {
        let t = self.int.trim_start_matches('0');
        if t.len() > MAX_DIGITS {
            return None;
        }
        if t.is_empty() {
            Some(0)
        } else {
            t.parse().ok()
        }
    }

    /// An integer with a leading zero ("007") is read digit by digit.
    pub fn has_leading_zero(&self) -> bool {
        self.frac.is_none() && self.int.len() > 1 && self.int.starts_with('0')
    }
}

fn valid_groups(s: &str, sep: char) -> bool {
    let parts: Vec<&str> = s.split(sep).collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    if !(1..=3).contains(&parts[0].len()) {
        return false;
    }
    parts[1..].iter().all(|p| p.len() == 3)
}

fn try_parse(s: &str, thou: char, dec: char) -> Option<Number> {
    let nd = s.matches(dec).count();
    let nt = s.matches(thou).count();
    let all_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    match nd {
        0 => {
            if nt == 0 {
                all_digits(s).then(|| Number {
                    int: s.to_string(),
                    frac: None,
                })
            } else if valid_groups(s, thou) {
                Some(Number {
                    int: s.replace(thou, ""),
                    frac: None,
                })
            } else {
                None
            }
        }
        1 => {
            let (a, b) = s.rsplit_once(dec)?;
            if !all_digits(b) {
                return None;
            }
            let int = if nt == 0 {
                all_digits(a).then(|| a.to_string())?
            } else if valid_groups(a, thou) {
                a.replace(thou, "")
            } else {
                return None;
            };
            Some(Number {
                int,
                frac: Some(b.to_string()),
            })
        }
        _ => None,
    }
}

/// Parse digits with separators in the convention of `lang` (EN `1,234.5`,
/// DE `1.234,5`); the other convention is accepted where it is unambiguous.
/// `None` for anything else, such as `1.2.3` (a version).
pub fn parse_number(s: &str, lang: Language) -> Option<Number> {
    if !s.chars().next()?.is_ascii_digit() || !s.chars().last()?.is_ascii_digit() {
        return None;
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_digit() || b == b'.' || b == b',')
    {
        return None;
    }
    let (thou, dec) = match lang {
        Language::En => (',', '.'),
        Language::De => ('.', ','),
    };
    try_parse(s, thou, dec).or_else(|| try_parse(s, dec, thou))
}

/// Render a number: integer part as a cardinal, decimals digit by digit.
pub fn number_words(lang: Language, num: &Number, one: One) -> String {
    let int = if num.has_leading_zero() {
        digit_words(lang, &num.int)
    } else if num.frac.is_some() {
        int_words(lang, &num.int, One::Eins)
    } else {
        int_words(lang, &num.int, one)
    };
    match &num.frac {
        None => int,
        Some(f) => {
            let point = if lang == Language::En {
                "point"
            } else {
                "Komma"
            };
            format!("{int} {point} {}", digit_words(lang, f))
        }
    }
}

/// Fraction as words ("three quarters", "ein halb", "zwei Drittel").
pub fn fraction_words(lang: Language, a: u128, b: u128) -> Option<String> {
    if !(2..=1000).contains(&b) || a > 999_999 {
        return None;
    }
    match lang {
        Language::En => {
            let noun = match (b, a == 1) {
                (2, true) => "half".to_string(),
                (2, false) => "halves".to_string(),
                (4, true) => "quarter".to_string(),
                (4, false) => "quarters".to_string(),
                (_, true) => ordinal_en(b),
                (_, false) => format!("{}s", ordinal_en(b)),
            };
            Some(format!("{} {noun}", cardinal_en(a)))
        }
        Language::De => {
            if b == 2 {
                return Some(if a == 1 {
                    "ein halb".to_string()
                } else {
                    format!("{} halbe", cardinal_de(a, One::Eins))
                });
            }
            let stem = ordinal_de_stem(b);
            let mut chars = stem.chars();
            let first: String = chars.next()?.to_uppercase().collect();
            let noun = format!("{first}{}el", chars.as_str());
            let head = if a == 1 {
                cardinal_de(a, One::Ein)
            } else {
                cardinal_de(a, One::Eins)
            };
            Some(format!("{head} {noun}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_cardinals() {
        assert_eq!(cardinal_en(0), "zero");
        assert_eq!(cardinal_en(21), "twenty-one");
        assert_eq!(cardinal_en(105), "one hundred five");
        assert_eq!(cardinal_en(1234), "one thousand two hundred thirty-four");
        assert_eq!(cardinal_en(1_000_000), "one million");
        assert_eq!(cardinal_en(1_000_000_000_000_000), "one quadrillion");
        assert_eq!(ordinal_en(1), "first");
        assert_eq!(ordinal_en(21), "twenty-first");
        assert_eq!(ordinal_en(100), "one hundredth");
        assert_eq!(ordinal_en(20), "twentieth");
        assert_eq!(ordinal_en(12), "twelfth");
    }

    #[test]
    fn english_years() {
        assert_eq!(year_en(1999), "nineteen ninety-nine");
        assert_eq!(year_en(2005), "two thousand five");
        assert_eq!(year_en(2026), "twenty twenty-six");
        assert_eq!(year_en(1905), "nineteen oh five");
        assert_eq!(year_en(1900), "nineteen hundred");
        assert_eq!(year_en(2000), "two thousand");
    }

    #[test]
    fn german_cardinals() {
        assert_eq!(cardinal_de(0, One::Eins), "null");
        assert_eq!(cardinal_de(1, One::Eins), "eins");
        assert_eq!(cardinal_de(1, One::Ein), "ein");
        assert_eq!(cardinal_de(21, One::Eins), "einundzwanzig");
        assert_eq!(cardinal_de(100, One::Eins), "hundert");
        assert_eq!(cardinal_de(101, One::Eins), "hunderteins");
        assert_eq!(cardinal_de(1000, One::Eins), "tausend");
        assert_eq!(
            cardinal_de(1234, One::Eins),
            "tausendzweihundertvierunddreißig"
        );
        assert_eq!(cardinal_de(101_000, One::Eins), "hunderteintausend");
        assert_eq!(cardinal_de(1_000_000, One::Eins), "eine Million");
        assert_eq!(cardinal_de(2_000_000, One::Eins), "zwei Millionen");
        assert_eq!(cardinal_de(1_000_000_000, One::Eins), "eine Milliarde");
        assert_eq!(
            cardinal_de(2_345_678, One::Eins),
            "zwei Millionen dreihundertfünfundvierzigtausendsechshundertachtundsiebzig"
        );
    }

    #[test]
    fn german_ordinals_and_years() {
        assert_eq!(ordinal_de_stem(1), "erst");
        assert_eq!(ordinal_de_stem(3), "dritt");
        assert_eq!(ordinal_de_stem(7), "siebt");
        assert_eq!(ordinal_de_stem(20), "zwanzigst");
        assert_eq!(ordinal_de_stem(21), "einundzwanzigst");
        assert_eq!(ordinal_de_stem(101), "hunderterst");
        assert_eq!(year_de(1999), "neunzehnhundertneunundneunzig");
        assert_eq!(year_de(2005), "zweitausendfünf");
        assert_eq!(year_de(2026), "zweitausendsechsundzwanzig");
        assert_eq!(year_de(1900), "neunzehnhundert");
    }

    #[test]
    fn parsing_conventions() {
        let n = parse_number("1,234.5", Language::En).unwrap();
        assert_eq!((n.int.as_str(), n.frac.as_deref()), ("1234", Some("5")));
        let n = parse_number("1.234,5", Language::De).unwrap();
        assert_eq!((n.int.as_str(), n.frac.as_deref()), ("1234", Some("5")));
        let n = parse_number("1.234", Language::De).unwrap();
        assert_eq!((n.int.as_str(), n.frac.as_deref()), ("1234", None));
        let n = parse_number("3.5", Language::De).unwrap();
        assert_eq!((n.int.as_str(), n.frac.as_deref()), ("3", Some("5")));
        assert!(parse_number("1.2.3", Language::En).is_none());
        assert!(parse_number("1.2.3.4.5", Language::De).is_none());
        assert!(parse_number("", Language::En).is_none());
        assert!(parse_number("12a", Language::En).is_none());
    }

    #[test]
    fn fractions() {
        assert_eq!(fraction_words(Language::En, 1, 2).unwrap(), "one half");
        assert_eq!(
            fraction_words(Language::En, 3, 4).unwrap(),
            "three quarters"
        );
        assert_eq!(fraction_words(Language::En, 2, 3).unwrap(), "two thirds");
        assert_eq!(fraction_words(Language::De, 1, 2).unwrap(), "ein halb");
        assert_eq!(fraction_words(Language::De, 3, 4).unwrap(), "drei Viertel");
        assert_eq!(fraction_words(Language::De, 1, 3).unwrap(), "ein Drittel");
        assert_eq!(fraction_words(Language::De, 2, 5).unwrap(), "zwei Fünftel");
    }
}
