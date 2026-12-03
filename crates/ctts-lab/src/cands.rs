// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The other candidates of the survey as [`Synthesizer`]s, so that every
//! candidate gets the same sentence splitting, normalisation and pauses.
//! Piper, KittenTTS and Paradee take eSpeak NG phonemes (eSpeak is GPL-3.0:
//! these front ends exist for measurement only and are not part of the
//! library).

use ctts::{Audio, Error, Language, Result, SpeakOptions, Synthesizer, VoiceInfo};
use ctts_local::frontend::npz;
use ort::session::{Session, builder::GraphOptimizationLevel};
use ort::value::Tensor;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

fn es<E: std::fmt::Display>(e: E) -> Error {
    Error::Backend(e.to_string())
}

static ENV: std::sync::OnceLock<std::result::Result<ort::environment::Environment, String>> =
    std::sync::OnceLock::new();

fn session(path: &Path, threads: usize) -> Result<Session> {
    let env = ENV
        .get_or_init(|| {
            ort::environment::init()
                .with_name("ctts-lab")
                .with_telemetry(false)
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(es)?;
    let mut b = Session::builder(env).map_err(es)?;
    b = b
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(es)?;
    b = b.with_intra_threads(threads).map_err(es)?;
    b = b.with_inter_threads(1).map_err(es)?;
    b.commit_from_file(path).map_err(es)
}

pub fn espeak(text: &str, voice: &str) -> Result<String> {
    let v = espeak_rs::text_to_phonemes(text, voice, None).map_err(es)?;
    Ok(v.join(" "))
}

// ---------------------------------------------------------------- Piper

pub struct Piper {
    session: Mutex<Session>,
    ids: HashMap<char, Vec<i64>>,
    rate: u32,
    espeak_voice: String,
    scales: [f32; 3],
    voice: VoiceInfo,
}

impl Piper {
    pub fn open(
        model: &Path,
        language: Language,
        id: &str,
        desc: &str,
        threads: usize,
    ) -> Result<Piper> {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(model.with_extension("onnx.json"))?)
                .map_err(es)?;
        let ids = json["phoneme_id_map"]
            .as_object()
            .ok_or_else(|| es("no phoneme_id_map"))?
            .iter()
            .filter_map(|(k, v)| {
                Some((
                    k.chars().next()?,
                    v.as_array()?.iter().filter_map(|x| x.as_i64()).collect(),
                ))
            })
            .collect();
        let inf = &json["inference"];
        Ok(Piper {
            session: Mutex::new(session(model, threads)?),
            ids,
            rate: json["audio"]["sample_rate"].as_u64().unwrap_or(22050) as u32,
            espeak_voice: json["espeak"]["voice"]
                .as_str()
                .unwrap_or("en-us")
                .to_string(),
            scales: [
                inf["noise_scale"].as_f64().unwrap_or(0.667) as f32,
                inf["length_scale"].as_f64().unwrap_or(1.0) as f32,
                inf["noise_w"].as_f64().unwrap_or(0.8) as f32,
            ],
            voice: VoiceInfo::new(id, language, desc),
        })
    }
}

impl Synthesizer for Piper {
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn voices(&self) -> Vec<VoiceInfo> {
        vec![self.voice.clone()]
    }
    fn max_sentence_chars(&self) -> usize {
        250
    }
    fn synthesize(&self, sentence: &str, o: &SpeakOptions) -> Result<Audio> {
        let ph = espeak(sentence, &self.espeak_voice)?;
        let mut ids: Vec<i64> = vec![1];
        for c in ph.chars() {
            if let Some(v) = self.ids.get(&c) {
                ids.extend(v);
                ids.push(0);
            }
        }
        ids.push(2);
        let n = ids.len();
        let scales = [
            self.scales[0],
            self.scales[1] / o.speed.max(0.1),
            self.scales[2],
        ];
        let mut s = self.session.lock().map_err(es)?;
        let out = s
            .run(ort::inputs![
                "input" => Tensor::from_array(([1usize, n], ids)).map_err(es)?,
                "input_lengths" => Tensor::from_array(([1usize], vec![n as i64])).map_err(es)?,
                "scales" => Tensor::from_array(([3usize], scales.to_vec())).map_err(es)?,
            ])
            .map_err(es)?;
        let (_, data) = out["output"].try_extract_tensor::<f32>().map_err(es)?;
        Ok(Audio::new(data.to_vec(), self.rate))
    }
}

// --------------------------------------------------------------- Kitten

const KITTEN_PAD: &str = "$";
const KITTEN_PUNCT: &str = ";:,.!?¡¿—…\"«»“” ";
const KITTEN_LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const KITTEN_IPA: &str = "ɑɐɒæɓʙβɔɕçɗɖðʤəɘɚɛɜɝɞɟʄɡɠɢʛɦɧħɥʜɨɪʝɭɬɫɮʟɱɯɰŋɳɲɴøɵɸθœɶʘɹɺɾɻʀʁɽʂʃʈʧʉʊʋⱱʌɣɤʍχʎʏʑʐʒʔʡʕʢǀǁǂǃˈˌːˑʼʴʰʱʲʷˠˤ˞↓↑→↗↘'̩'ᵻ";

pub struct Kitten {
    session: Mutex<Session>,
    symbols: HashMap<char, i64>,
    style: Vec<f32>,
    rows: usize,
    prior: f32,
    voice: VoiceInfo,
}

impl Kitten {
    pub fn open(dir: &Path, alias: &str, id: &str, desc: &str, threads: usize) -> Result<Kitten> {
        let cfg: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("config.json"))?).map_err(es)?;
        let key = cfg["voice_aliases"][alias]
            .as_str()
            .ok_or_else(|| es("unknown alias"))?
            .to_string();
        let prior = cfg["speed_priors"][&key].as_f64().unwrap_or(1.0) as f32;
        let arrays = npz::read(&std::fs::read(dir.join("voices.npz"))?).map_err(es)?;
        let a = arrays.get(&key).ok_or_else(|| es("voice missing"))?;
        let symbols = format!("{KITTEN_PAD}{KITTEN_PUNCT}{KITTEN_LETTERS}{KITTEN_IPA}")
            .chars()
            .enumerate()
            .map(|(i, c)| (c, i as i64))
            .collect();
        Ok(Kitten {
            session: Mutex::new(session(&dir.join("kitten_tts_nano_v0_8.onnx"), threads)?),
            symbols,
            style: a.data.clone(),
            rows: a.shape[0],
            prior,
            voice: VoiceInfo::new(id, Language::En, desc),
        })
    }
}

impl Synthesizer for Kitten {
    fn sample_rate(&self) -> u32 {
        24_000
    }
    fn voices(&self) -> Vec<VoiceInfo> {
        vec![self.voice.clone()]
    }
    fn max_sentence_chars(&self) -> usize {
        300
    }
    fn synthesize(&self, sentence: &str, o: &SpeakOptions) -> Result<Audio> {
        let ph = espeak(sentence, "en-us")?;
        // Punctuation is separated from the words by a space, as the reference tokenizer does.
        let mut spaced = String::new();
        for c in ph.chars() {
            if !c.is_alphanumeric()
                && !c.is_whitespace()
                && !"ˈˌːˑʰʲʷ̩'".contains(c)
                && c.is_ascii_punctuation()
            {
                spaced.push(' ');
            }
            spaced.push(c);
        }
        let mut ids: Vec<i64> = vec![0];
        ids.extend(
            spaced
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .filter_map(|c| self.symbols.get(&c).copied()),
        );
        ids.push(10);
        ids.push(0);
        let n = ids.len();
        let row = sentence.chars().count().min(self.rows - 1);
        let style = self.style[row * 256..(row + 1) * 256].to_vec();
        let mut s = self.session.lock().map_err(es)?;
        let out = s
            .run(ort::inputs![
                "input_ids" => Tensor::from_array(([1usize, n], ids)).map_err(es)?,
                "style" => Tensor::from_array(([1usize, 256], style)).map_err(es)?,
                "speed" => Tensor::from_array(([1usize], vec![o.speed * self.prior])).map_err(es)?,
            ])
            .map_err(es)?;
        let (_, data) = out["waveform"].try_extract_tensor::<f32>().map_err(es)?;
        let keep = data.len().saturating_sub(5000).max(data.len() / 2);
        Ok(Audio::new(data[..keep].to_vec(), 24_000))
    }
}

// -------------------------------------------------------------- Paradee

pub struct Paradee {
    session: Mutex<Session>,
    vocab: HashMap<char, i64>,
    voice_index: i64,
    voice: VoiceInfo,
}

impl Paradee {
    pub fn open(dir: &Path, voice: &str, desc: &str, threads: usize) -> Result<Paradee> {
        let cfg: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("config.json"))?).map_err(es)?;
        let vocab = cfg["vocab"]
            .as_object()
            .ok_or_else(|| es("no vocab"))?
            .iter()
            .filter_map(|(k, v)| Some((k.chars().next()?, v.as_i64()?)))
            .collect();
        let voice_index = cfg["voices"]
            .as_array()
            .and_then(|a| a.iter().position(|v| v == voice))
            .ok_or_else(|| es("unknown voice"))? as i64;
        Ok(Paradee {
            session: Mutex::new(session(&dir.join("onnx/paradee_int8.onnx"), threads)?),
            vocab,
            voice_index,
            voice: VoiceInfo::new(format!("paradee-{voice}"), Language::En, desc),
        })
    }
}

impl Synthesizer for Paradee {
    fn sample_rate(&self) -> u32 {
        24_000
    }
    fn voices(&self) -> Vec<VoiceInfo> {
        vec![self.voice.clone()]
    }
    fn max_sentence_chars(&self) -> usize {
        200
    }
    fn synthesize(&self, sentence: &str, o: &SpeakOptions) -> Result<Audio> {
        let ph = espeak(sentence, "en-us")?
            .replace('ʲ', "j")
            .replace('r', "ɹ")
            .replace('x', "k")
            .replace('ɬ', "l");
        let mut ids: Vec<i64> = vec![0];
        ids.extend(ph.chars().filter_map(|c| self.vocab.get(&c).copied()));
        ids.push(0);
        if ids.len() > 512 {
            return Err(es("more than 512 tokens"));
        }
        let n = ids.len();
        let mut s = self.session.lock().map_err(es)?;
        let out = s
            .run(ort::inputs![
                "input_ids" => Tensor::from_array(([1usize, n], ids)).map_err(es)?,
                "speed" => Tensor::from_array(([1usize], vec![o.speed])).map_err(es)?,
                "voice" => Tensor::from_array(([1usize], vec![self.voice_index])).map_err(es)?,
            ])
            .map_err(es)?;
        let (_, data) = out["waveform"].try_extract_tensor::<f32>().map_err(es)?;
        Ok(Audio::new(data.to_vec(), 24_000))
    }
}
