// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! English: dictionary lookup, then the letter-to-sound network for words the
//! dictionary lacks. The dictionary and the network are the data files of the
//! tiny-voca phonemiser (Apache-2.0; the dictionary derives from CMUdict).
//! Sentence-level rules of the original (weak forms, linking) are not ported
//! beyond removing the stress of common function words.

use super::g2p_en::G2p;
use super::{Phonemes, Piece, Vocab, Word, chunks, fold, parse_phones};
use std::collections::{HashMap, HashSet};

pub struct English {
    lexicon: HashMap<Box<str>, Box<str>>,
    g2p: Option<G2p>,
    vocab: Vocab,
    function_words: HashSet<&'static str>,
}

const FUNCTION_WORDS: &[&str] = &[
    "a", "an", "the", "of", "to", "in", "on", "at", "for", "and", "or", "but", "is", "are", "was",
    "were", "be", "been", "it", "its", "as", "by", "with", "from", "that", "this", "than", "so",
    "do", "does", "has", "have", "had", "will", "would", "can", "could", "should", "i", "you",
    "he", "she", "we", "they", "me", "him", "her", "us", "them", "my", "your", "his", "our",
    "their", "if", "not", "no", "into", "about", "per",
];

/// ARPAbet to the model's inventory, the plain forms.
fn arpa_phone(sym: &str) -> Option<(&'static str, bool)> {
    // (phone, is_vowel)
    Some(match sym {
        "B" => ("b", false),
        "CH" => ("tʃ", false),
        "D" => ("d", false),
        "DH" => ("ð", false),
        "F" => ("f", false),
        "G" => ("ɡ", false),
        "HH" => ("h", false),
        "JH" => ("dʒ", false),
        "K" => ("k", false),
        "L" => ("l", false),
        "M" => ("m", false),
        "N" => ("n", false),
        "NG" => ("ŋ", false),
        "P" => ("p", false),
        "R" => ("ɹ", false),
        "S" => ("s", false),
        "SH" => ("ʃ", false),
        "T" => ("t", false),
        "TH" => ("θ", false),
        "V" => ("v", false),
        "W" => ("w", false),
        "Y" => ("j", false),
        "Z" => ("z", false),
        "ZH" => ("ʒ", false),
        _ => return None,
    })
}

fn arpa_vowel(base: &str, stress: u8) -> Option<&'static str> {
    let reduced = stress == 0;
    Some(match (base, reduced) {
        ("AH", true) => "ə",
        ("IH", true) => "ɪ",
        ("ER", true) => "ɚ",
        ("IY", true) => "i",
        ("AA", _) => "ɑː",
        ("AE", _) => "æ",
        ("AH", false) => "ʌ",
        ("AO", _) => "ɔː",
        ("AW", _) => "aʊ",
        ("AY", _) => "aɪ",
        ("EH", _) => "ɛ",
        ("ER", false) => "ɜː",
        ("EY", _) => "eɪ",
        ("IH", false) => "ɪ",
        ("IY", false) => "iː",
        ("OW", _) => "oʊ",
        ("OY", _) => "ɔɪ",
        ("UH", _) => "ʊ",
        ("UW", _) => "uː",
        _ => return None,
    })
}

fn arpa_word(symbols: &[String]) -> Word {
    let mut w: Word = Vec::new();
    for s in symbols {
        if let Some((p, _)) = arpa_phone(s) {
            w.push((p.to_string(), 0));
        } else {
            let (base, digit) = s.split_at(s.len().saturating_sub(1));
            let stress = digit.parse::<u8>().unwrap_or(0);
            if let Some(p) = arpa_vowel(base, stress) {
                w.push((p.to_string(), stress));
            }
        }
    }
    promote(&mut w);
    w
}

const VOWELS: &[&str] = &[
    "ə", "ɐ", "ɚ", "ᵻ", "ɪ", "i", "iː", "ɛ", "æ", "ʌ", "ɑː", "ɔ", "ɔː", "ʊ", "uː", "ɜː", "eɪ",
    "aɪ", "ɔɪ", "oʊ", "aʊ", "iə", "oː", "ɑːɹ", "ɔːɹ", "oːɹ", "ɪɹ", "ɛɹ", "ʊɹ", "aɪɚ", "aɪə", "əl",
    "n̩",
];

/// Give the word a primary stress: its marked vowel, else the first vowel.
fn promote(w: &mut Word) {
    if w.iter().any(|(_, s)| *s == 1) {
        return;
    }
    let target = w
        .iter()
        .rposition(|(_, s)| *s == 2)
        .or_else(|| w.iter().position(|(p, _)| VOWELS.contains(&p.as_str())));
    if let Some(i) = target {
        w[i].1 = 1;
    }
}

impl English {
    /// `lexicon_tsv`: `word<TAB>phones` per line.
    pub fn load(lexicon_tsv: &str, g2p: Option<G2p>, vocab: Vocab) -> English {
        let lexicon = lexicon_tsv
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(w, p)| (w.into(), p.into()))
            .collect();
        English {
            lexicon,
            g2p,
            vocab,
            function_words: FUNCTION_WORDS.iter().copied().collect(),
        }
    }

    fn lookup(&self, word: &str) -> Option<Word> {
        self.lexicon.get(word).map(|p| parse_phones(p))
    }

    fn spell(&self, word: &str) -> Word {
        let mut out = Word::new();
        for c in word.chars().filter(char::is_ascii_alphabetic) {
            let p = self
                .lexicon
                .get(c.to_ascii_lowercase().to_string().as_str())
                .map(|p| parse_phones(p))
                .unwrap_or_default();
            out.extend(p);
        }
        out
    }

    /// One lower-case word (letters and apostrophes).
    pub fn word(&self, word: &str) -> Word {
        if let Some(w) = self.lookup(word) {
            return w;
        }
        if let Some(base) = word.strip_suffix("'s")
            && let Some(mut w) = self.lookup(base)
        {
            let last = w.last().map(|(p, _)| p.clone()).unwrap_or_default();
            let tail = match last.as_str() {
                "s" | "z" | "ʃ" | "ʒ" | "tʃ" | "dʒ" => {
                    vec![("ᵻ".to_string(), 0), ("z".to_string(), 0)]
                }
                "p" | "t" | "k" | "f" | "θ" => vec![("s".to_string(), 0)],
                _ => vec![("z".to_string(), 0)],
            };
            w.extend(tail);
            return w;
        }
        if let Some(g) = &self.g2p {
            let spelled = g.spellable(word);
            if let Ok(symbols) = g.predict(&spelled) {
                let w = arpa_word(&symbols);
                if !w.is_empty() {
                    return w;
                }
            }
        }
        self.spell(word)
    }

    pub fn phonemize(&self, text: &str) -> Result<Phonemes, String> {
        let text = fold(text);
        let mut pieces = Vec::new();
        for (is_mark, t) in chunks(&text) {
            if is_mark {
                pieces.push(Piece::Mark(t.chars().next().unwrap_or('.')));
                continue;
            }
            let raw: Vec<&str> = t.split_whitespace().collect();
            let mut words: Vec<Word> = Vec::new();
            for r in &raw {
                for part in r.split('-').filter(|p| !p.is_empty()) {
                    let lower = part.to_lowercase();
                    let mut w = self.word(&lower);
                    if raw.len() > 1 && self.function_words.contains(lower.as_str()) {
                        for (_, s) in w.iter_mut() {
                            *s = 0;
                        }
                    }
                    if !w.is_empty() {
                        words.push(w);
                    }
                }
            }
            pieces.push(Piece::Words(words));
        }
        self.vocab.tokenize(&pieces)
    }
}
