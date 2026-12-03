// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Text to phonemes, without eSpeak NG: a pronunciation dictionary and a
//! small letter-to-sound network for English, a letter-to-sound network and
//! a list of readings for German. Both produce the phone inventory the
//! tiny-voca family of models was trained on.

pub mod de;
pub mod en;
pub mod g2p_en;
pub mod npz;

use std::collections::HashMap;

/// A phoneme sequence ready for the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phonemes {
    pub symbols: Vec<String>,
    pub ids: Vec<i64>,
    /// 0 none, 1 primary, 2 secondary, one per symbol.
    pub stress: Vec<i64>,
    /// Phones that were not in the model's vocabulary (spoken as `<unk>`).
    pub unknown: Vec<String>,
}

/// Punctuation that becomes a token of its own (the model uses it for pauses
/// and intonation).
pub const PUNCTUATION: [char; 12] = [',', '.', '?', '!', ';', ':', '"', '\'', '(', ')', '—', '…'];

/// One word as phones with their stress.
pub type Word = Vec<(String, u8)>;

/// A run of text or one punctuation mark.
pub enum Piece {
    Mark(char),
    Words(Vec<Word>),
}

/// Quotes, dashes and spaces folded to the small set the model knows.
pub fn fold(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    let mut prev_space = true;
    let mut prev_dot = 0;
    for c in text.chars() {
        let c = match c {
            '‘' | '’' | '‚' | '‛' | '`' | '´' => '\'',
            '“' | '”' | '„' | '‟' | '«' | '»' => '"',
            '–' | '―' => '—',
            '[' | '{' => '(',
            ']' | '}' => ')',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        if c == '.' {
            prev_dot += 1;
            if prev_dot == 3 {
                s.truncate(s.len() - 2);
                s.push('…');
                prev_space = false;
                continue;
            }
            if prev_dot > 3 {
                continue;
            }
        } else {
            prev_dot = 0;
        }
        if c == ' ' {
            if prev_space {
                continue;
            }
            prev_space = true;
        } else {
            prev_space = false;
        }
        s.push(c);
    }
    s.trim().to_string()
}

/// Cut folded text into runs of words and single punctuation marks. An
/// apostrophe between two letters stays in the word.
pub fn chunks(text: &str) -> Vec<(bool, String)> {
    let cs: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let flush = |cur: &mut String, out: &mut Vec<(bool, String)>| {
        let t = cur.trim();
        if !t.is_empty() {
            out.push((false, t.to_string()));
        }
        cur.clear();
    };
    for (i, &c) in cs.iter().enumerate() {
        if !PUNCTUATION.contains(&c) {
            cur.push(c);
            continue;
        }
        let prev = i.checked_sub(1).map(|j| cs[j]);
        let next = cs.get(i + 1).copied();
        if c == '\''
            && prev.is_some_and(char::is_alphanumeric)
            && next.is_some_and(char::is_alphanumeric)
        {
            cur.push(c);
            continue;
        }
        flush(&mut cur, &mut out);
        out.push((true, c.to_string()));
    }
    flush(&mut cur, &mut out);
    out
}

/// The vocabulary of a model: symbol to id.
#[derive(Clone, Debug)]
pub struct Vocab {
    pub ids: HashMap<String, i64>,
}

impl Vocab {
    pub fn from_ordered(symbols: impl IntoIterator<Item = String>) -> Vocab {
        Vocab {
            ids: symbols
                .into_iter()
                .enumerate()
                .map(|(i, s)| (s, i as i64))
                .collect(),
        }
    }

    pub fn id(&self, s: &str) -> Option<i64> {
        self.ids.get(s).copied()
    }

    fn is_phone(&self, s: &str) -> bool {
        !s.starts_with('<')
            && !s.chars().all(|c| PUNCTUATION.contains(&c))
            && self.ids.contains_key(s)
    }

    /// Build the token sequence: start token, words separated by `<sp>`,
    /// repeated marks collapsed, end token.
    pub fn tokenize(&self, pieces: &[Piece]) -> Result<Phonemes, String> {
        let mut symbols = vec!["<bos>".to_string()];
        let mut stress = vec![0i64];
        let mut unknown = Vec::new();
        let last_is_phone = |symbols: &[String], v: &Vocab| {
            symbols
                .last()
                .is_some_and(|l| v.is_phone(l) || l == "<unk>")
        };
        for p in pieces {
            match p {
                Piece::Mark(m) => {
                    let m = m.to_string();
                    if symbols.last() != Some(&m) && self.ids.contains_key(&m) {
                        symbols.push(m);
                        stress.push(0);
                    }
                }
                Piece::Words(words) => {
                    for w in words {
                        if w.is_empty() {
                            continue;
                        }
                        if last_is_phone(&symbols, self) {
                            symbols.push("<sp>".into());
                            stress.push(0);
                        }
                        for (ph, st) in w {
                            if self.is_phone(ph) {
                                symbols.push(ph.clone());
                                stress.push(*st as i64);
                            } else {
                                unknown.push(ph.clone());
                                symbols.push("<unk>".into());
                                stress.push(0);
                            }
                        }
                    }
                }
            }
        }
        symbols.push("<eos>".into());
        stress.push(0);
        if !symbols.iter().any(|s| self.is_phone(s) || s == "<unk>") {
            return Err("the text has nothing to pronounce".into());
        }
        let ids = symbols
            .iter()
            .map(|s| {
                self.id(s)
                    .ok_or_else(|| format!("symbol {s:?} missing from the vocabulary"))
            })
            .collect::<Result<_, _>>()?;
        Ok(Phonemes {
            symbols,
            ids,
            stress,
            unknown,
        })
    }
}

/// Parse "ɡ ɪˈ t" style phone lists: space separated, a stress mark (ˈ or ˌ)
/// attached to the phone it precedes or follows.
pub fn parse_phones(text: &str) -> Word {
    text.split_whitespace()
        .filter_map(|unit| {
            let mut stress = 0u8;
            let mut u = String::with_capacity(unit.len());
            for c in unit.chars() {
                match c {
                    'ˈ' => stress = stress.max(1),
                    'ˌ' => {
                        if stress == 0 {
                            stress = 2
                        }
                    }
                    c => u.push(c),
                }
            }
            (!u.is_empty()).then_some((u, stress))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_normalises_quotes_dots_and_spaces() {
        assert_eq!(fold("  “Hi”   there...  "), "\"Hi\" there…");
        assert_eq!(fold("a....b"), "a…b");
        assert_eq!(fold("a – b"), "a — b");
    }

    #[test]
    fn chunks_keep_inner_apostrophes() {
        let c = chunks("don't go, \"now\".");
        let words: Vec<_> = c
            .iter()
            .filter(|(m, _)| !m)
            .map(|(_, t)| t.as_str())
            .collect();
        assert_eq!(words, ["don't go", "now"]);
        assert_eq!(c.iter().filter(|(m, _)| *m).count(), 4);
    }

    #[test]
    fn phone_lists_carry_stress() {
        assert_eq!(
            parse_phones("h ɛ l oːˈ"),
            vec![
                ("h".into(), 0),
                ("ɛ".into(), 0),
                ("l".into(), 0),
                ("oː".into(), 1)
            ]
        );
        assert_eq!(parse_phones("ˌa ˈb")[0].1, 2);
    }

    #[test]
    fn tokens_are_separated_and_collapsed() {
        let v = Vocab::from_ordered(
            [
                "<pad>", "<bos>", "<eos>", "<sp>", "<unk>", ",", ".", "a", "b",
            ]
            .into_iter()
            .map(String::from),
        );
        let w = |s: &str| parse_phones(s);
        let p = v
            .tokenize(&[
                Piece::Words(vec![w("a b"), w("b")]),
                Piece::Mark(','),
                Piece::Mark(','),
                Piece::Words(vec![w("ˈa x")]),
                Piece::Mark('.'),
            ])
            .unwrap();
        assert_eq!(p.symbols.join(" "), "<bos> a b <sp> b , a <unk> . <eos>");
        assert_eq!(p.unknown, ["x"]);
        assert_eq!(p.stress[6], 1);
        assert!(v.tokenize(&[Piece::Mark('.')]).is_err());
    }
}
