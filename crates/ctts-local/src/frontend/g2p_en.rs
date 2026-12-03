// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The English unknown-word model of the tiny-voca phonemiser (Apache-2.0):
//! letter embeddings, a two-layer bidirectional GRU and a CTC output read
//! greedily, 0.46 M parameters. A port of the reference arithmetic.

use super::npz::{self, Array};
use std::collections::HashMap;

pub struct G2p {
    letters: HashMap<char, usize>,
    symbols: Vec<String>,
    slots: usize,
    hidden: usize,
    w: HashMap<String, Array>,
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

impl G2p {
    pub fn load(settings_json: &str, npz_bytes: &[u8]) -> Result<G2p, String> {
        let s: serde_json::Value =
            serde_json::from_str(settings_json).map_err(|e| e.to_string())?;
        let letters = s["letters"]
            .as_str()
            .ok_or("no letters")?
            .chars()
            .enumerate()
            .map(|(i, c)| (c, i + 1))
            .collect();
        let symbols = s["symbols"]
            .as_array()
            .ok_or("no symbols")?
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        if s["convs"].as_u64() != Some(0) || s["layers"].as_u64() != Some(2) {
            return Err("unsupported letter-to-sound network shape".into());
        }
        Ok(G2p {
            letters,
            symbols,
            slots: s["slots"].as_u64().ok_or("no slots")? as usize,
            hidden: s["hidden"].as_u64().ok_or("no hidden")? as usize,
            w: npz::read(npz_bytes)?,
        })
    }

    /// The word reduced to the letters the model knows.
    pub fn spellable(&self, word: &str) -> String {
        word.to_lowercase()
            .chars()
            .map(|c| match c {
                'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
                'è' | 'é' | 'ê' | 'ë' => 'e',
                'ì' | 'í' | 'î' | 'ï' => 'i',
                'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
                'ù' | 'ú' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                'ñ' => 'n',
                c => c,
            })
            .filter(|c| self.letters.contains_key(c))
            .collect::<String>()
            .trim_matches('\'')
            .to_string()
    }

    fn arr(&self, name: &str) -> Result<&Array, String> {
        self.w
            .get(name)
            .ok_or_else(|| format!("missing weight {name}"))
    }

    fn gru(&self, x: &[Vec<f32>], layer: usize, reverse: bool) -> Result<Vec<Vec<f32>>, String> {
        let suffix = if reverse { "_reverse" } else { "" };
        let w_ih = self.arr(&format!("gru__weight_ih_l{layer}{suffix}"))?;
        let w_hh = self.arr(&format!("gru__weight_hh_l{layer}{suffix}"))?;
        let b_ih = self.arr(&format!("gru__bias_ih_l{layer}{suffix}"))?;
        let b_hh = self.arr(&format!("gru__bias_hh_l{layer}{suffix}"))?;
        let h = self.hidden;
        let inn = w_ih.shape[1];
        let matvec = |w: &Array, v: &[f32], b: &Array| -> Vec<f32> {
            let cols = w.shape[1];
            (0..w.shape[0])
                .map(|r| {
                    w.data[r * cols..(r + 1) * cols]
                        .iter()
                        .zip(v)
                        .map(|(a, b)| a * b)
                        .sum::<f32>()
                        + b.data[r]
                })
                .collect()
        };
        let mut out = vec![vec![0.0; h]; x.len()];
        let mut state = vec![0.0f32; h];
        let order: Vec<usize> = if reverse {
            (0..x.len()).rev().collect()
        } else {
            (0..x.len()).collect()
        };
        for t in order {
            debug_assert_eq!(x[t].len(), inn);
            let gi = matvec(w_ih, &x[t], b_ih);
            let gh = matvec(w_hh, &state, b_hh);
            for j in 0..h {
                let r = sigmoid(gi[j] + gh[j]);
                let z = sigmoid(gi[h + j] + gh[h + j]);
                let n = (gi[2 * h + j] + r * gh[2 * h + j]).tanh();
                state[j] = (1.0 - z) * n + z * state[j];
            }
            out[t].clone_from(&state);
        }
        Ok(out)
    }

    /// ARPAbet symbols with stress digits for `word` (letters and
    /// apostrophes only; use [`G2p::spellable`] first).
    pub fn predict(&self, word: &str) -> Result<Vec<String>, String> {
        if word.is_empty() {
            return Ok(vec![]);
        }
        let embed = self.arr("embed__weight")?;
        let slot = self.arr("slot")?;
        let width = embed.shape[1];
        let mut x: Vec<Vec<f32>> = Vec::with_capacity(word.chars().count() * self.slots);
        for c in word.chars() {
            let id = self.letters[&c];
            for s in 0..self.slots {
                x.push(
                    (0..width)
                        .map(|k| embed.data[id * width + k] + slot.data[s * width + k])
                        .collect(),
                );
            }
        }
        for layer in 0..2 {
            let f = self.gru(&x, layer, false)?;
            let b = self.gru(&x, layer, true)?;
            x = f
                .into_iter()
                .zip(b)
                .map(|(mut a, b)| {
                    a.extend(b);
                    a
                })
                .collect();
        }
        let ow = self.arr("out__weight")?;
        let ob = self.arr("out__bias")?;
        let cols = ow.shape[1];
        let mut out = Vec::new();
        let mut prev = 0usize;
        for v in &x {
            let (mut best, mut bv) = (0usize, f32::NEG_INFINITY);
            for r in 0..ow.shape[0] {
                let l = ow.data[r * cols..(r + 1) * cols]
                    .iter()
                    .zip(v)
                    .map(|(a, b)| a * b)
                    .sum::<f32>()
                    + ob.data[r];
                if l > bv {
                    bv = l;
                    best = r;
                }
            }
            if best != prev && best != 0 {
                out.push(self.symbols[best - 1].clone());
            }
            prev = best;
        }
        Ok(out)
    }
}
