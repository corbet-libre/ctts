// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! German: a hand-written list of readings, then a small letter-to-sound
//! network (convolutions, a bidirectional GRU and CTC, 12 MB as ONNX) that
//! reproduces the eSpeak NG "de" readings the voice was trained on without
//! needing eSpeak at run time. The network, the list and the phone inventory
//! are those of apptor-tiny-tts (Apache-2.0).

use super::{Phonemes, Piece, Vocab, Word, chunks, fold, parse_phones};
use std::collections::HashMap;
use std::sync::Mutex;

/// Greedy argmax label per output step of the letter-to-sound network, for
/// the given letter ids.
pub type CharModel = Box<dyn Fn(&[i64]) -> Result<Vec<usize>, String> + Send + Sync>;

pub struct German {
    model: CharModel,
    chars: HashMap<char, i64>,
    units: Vec<String>,
    blank: usize,
    max_len: usize,
    exact: HashMap<String, Word>,
    english: HashMap<String, Word>,
    suffixes: Vec<(String, Word)>,
    cache: Mutex<HashMap<String, Word>>,
    vocab: Vocab,
}

fn fix(p: &str) -> String {
    // The recogniser's inventory prints this diphthong as "??".
    p.replace("??", "ʊɐ")
}

fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

impl German {
    /// `g2p_json`: the network's metadata; `words_tsv`: the readings list
    /// (`kind<TAB>word<TAB>phones`).
    pub fn load(
        g2p_json: &str,
        words_tsv: &str,
        model: CharModel,
        vocab: Vocab,
    ) -> Result<German, String> {
        let meta: serde_json::Value = serde_json::from_str(g2p_json).map_err(|e| e.to_string())?;
        let chars = meta["chars"]
            .as_array()
            .ok_or("no chars")?
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.as_str()?.chars().next().map(|c| (c, i as i64)))
            .collect();
        let units: Vec<String> = meta["units"]
            .as_array()
            .ok_or("no units")?
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        let mut exact = HashMap::new();
        let mut english = HashMap::new();
        let mut suffixes = Vec::new();
        let mut originals = Vec::new();
        for l in words_tsv.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() != 3 {
                continue;
            }
            let w = parse_phones(&fix(f[2]));
            match f[0] {
                "exact" => {
                    for k in [f[1].to_lowercase(), f[1].to_uppercase(), capitalised(f[1])] {
                        exact.insert(k, w.clone());
                    }
                    originals.push((f[1].to_string(), w));
                }
                "english" => {
                    english.insert(f[1].to_lowercase(), w);
                }
                "suffix" => suffixes.push((f[1].to_string(), w)),
                _ => {}
            }
        }
        for (k, w) in originals {
            exact.insert(k, w);
        }
        Ok(German {
            model,
            chars,
            blank: meta["blank"].as_u64().unwrap_or(units.len() as u64) as usize,
            max_len: meta["max_len"].as_u64().unwrap_or(40) as usize,
            units,
            exact,
            english,
            suffixes,
            cache: Mutex::new(HashMap::new()),
            vocab,
        })
    }

    fn model_word(&self, w: &str) -> Result<Word, String> {
        if let Some(c) = self.cache.lock().map_err(|e| e.to_string())?.get(w) {
            return Ok(c.clone());
        }
        let result = if w.chars().count() > self.max_len {
            let cs: Vec<char> = w.chars().collect();
            let half = cs.len() / 2;
            let mut a = self.word(&cs[..half].iter().collect::<String>())?;
            a.extend(self.word(&cs[half..].iter().collect::<String>())?);
            a
        } else {
            let ids: Vec<i64> = w
                .chars()
                .map(|c| self.chars.get(&c).copied().unwrap_or(1))
                .collect();
            let best = (self.model)(&ids)?;
            let mut units = Vec::new();
            let mut prev = None;
            for b in best {
                if Some(b) != prev && b != self.blank && b < self.units.len() {
                    units.push(self.units[b].as_str());
                }
                prev = Some(b);
            }
            parse_phones(&fix(&units.join(" ")))
        };
        let mut cache = self.cache.lock().map_err(|e| e.to_string())?;
        if cache.len() < 100_000 {
            cache.insert(w.to_string(), result.clone());
        }
        Ok(result)
    }

    /// One written word.
    pub fn word(&self, w: &str) -> Result<Word, String> {
        if let Some(p) = self.exact.get(w) {
            return Ok(p.clone());
        }
        let lower = w.to_lowercase();
        if let Some(p) = self.english.get(&lower) {
            return Ok(p.clone());
        }
        for (suffix, phones) in &self.suffixes {
            if lower.ends_with(suffix.as_str())
                && lower.chars().count() > suffix.chars().count() + 1
            {
                let cut = lower.chars().count() - suffix.chars().count();
                let head: String = w.chars().take(cut).collect();
                let mut first = self.word(&head)?;
                if phones.iter().any(|(_, s)| *s == 1) {
                    first.iter_mut().for_each(|(_, s)| *s = 0);
                }
                first.extend(phones.clone());
                return Ok(first);
            }
        }
        self.model_word(w)
    }

    pub fn phonemize(&self, text: &str) -> Result<Phonemes, String> {
        let text = fold(text);
        let mut pieces = Vec::new();
        for (is_mark, t) in chunks(&text) {
            if is_mark {
                pieces.push(Piece::Mark(t.chars().next().unwrap_or('.')));
                continue;
            }
            let mut words = Vec::new();
            for w in t.split_whitespace() {
                let p = self.word(w)?;
                if !p.is_empty() {
                    words.push(p);
                }
            }
            pieces.push(Piece::Words(words));
        }
        self.vocab.tokenize(&pieces)
    }
}
