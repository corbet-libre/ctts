// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! ctts backend: the tiny-voca family of voices (4.5 M parameters, 24 kHz,
//! English and German, two voices each) on ONNX Runtime, on the best
//! hardware the device has.
//!
//! Open a [`LocalTts`] on the languages you need, hand it to
//! [`ctts::Speaker`], and stream text:
//!
//! ```ignore
//! use ctts::{Language, SpeakOptions, Speaker};
//! use ctts_local::{LocalTts, Options};
//!
//! let tts = LocalTts::download_with("/var/cache/ctts", &[Language::En, Language::De], &Options::default())?;
//! println!("{}", tts.selection(Language::En).unwrap().why());
//! let speaker = Speaker::new(tts);
//! for chunk in speaker.stream("Slide 3 has 25 % more.", &SpeakOptions::default()) {
//!     let chunk = chunk?;
//!     // play chunk.audio (mono f32 at chunk.audio.sample_rate) ...
//! }
//! # Ok::<(), ctts::Error>(())
//! ```
//!
//! Model files are fetched only by [`LocalTts::download_with`] or
//! [`fetch::fetch`] (an explicit call of the application), checked by size
//! and SHA-256, and work offline afterwards. No eSpeak NG is involved: the
//! text front ends are in [`frontend`].

pub mod canary;
pub mod device;
pub mod fetch;
pub mod frontend;
mod ort_backend;
pub mod probe;
pub mod select;

pub use device::{Accelerator, DeviceRequest, Kind, Platform};
pub use select::{
    Attempt, Backend, Outcome, Presence, Rendered, Runner, Selection, Utterance, select,
};

use ctts::{Audio, Error, Language, Result, SpeakOptions, Synthesizer, VoiceInfo};
use frontend::{Phonemes, Vocab, de::German, en::English, g2p_en::G2p};
use ort_backend::{OrtBackend, es};
use std::path::Path;
use std::sync::Mutex;

/// Sample rate of every voice of the family.
pub const SAMPLE_RATE: u32 = 24_000;
/// The model reads at most 512 phoneme tokens per call; stay below.
const MAX_TOKENS: usize = 480;

/// How to open the models: on which device, with how many threads.
#[derive(Clone, Debug)]
pub struct Options {
    /// What to run on. Default [`DeviceRequest::Auto`].
    pub device: DeviceRequest,
    /// Intra-op threads of the CPU provider (0 lets the runtime decide).
    pub threads: usize,
    /// Run the canary on every accelerator before choosing it (default).
    pub verify: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            device: DeviceRequest::Auto,
            threads: 0,
            verify: true,
        }
    }
}

impl Options {
    pub fn device(mut self, device: DeviceRequest) -> Self {
        self.device = device;
        self
    }
    pub fn threads(mut self, threads: usize) -> Self {
        self.threads = threads;
        self
    }
    pub fn verify(mut self, verify: bool) -> Self {
        self.verify = verify;
        self
    }
}

fn model_err(e: impl std::fmt::Display) -> Error {
    Error::Model(e.to_string())
}

fn backend_err(e: impl std::fmt::Display) -> Error {
    Error::Backend(e.to_string())
}

enum Front {
    En(Box<English>),
    De(Box<German>),
}

impl Front {
    fn phonemize(&self, text: &str) -> std::result::Result<Phonemes, String> {
        match self {
            Front::En(f) => f.phonemize(text),
            Front::De(f) => f.phonemize(text),
        }
    }
}

struct Pack {
    language: Language,
    front: Front,
    runner: Box<dyn Runner>,
    selection: Selection,
    voices: Vec<String>,
}

/// The voices of the loaded language packs on the best accelerator that
/// opened and passed the canary.
pub struct LocalTts {
    packs: Vec<Pack>,
    // `Runner`s are Sync, the frontends hold a Mutex cache: nothing else to guard.
    _unused: Mutex<()>,
}

fn read(dir: &Path, rel: &str) -> Result<String> {
    std::fs::read_to_string(dir.join(rel)).map_err(|e| model_err(format!("{rel}: {e}")))
}

fn english_vocab(config: &str) -> Result<(Vocab, Vec<String>)> {
    let c: serde_json::Value = serde_json::from_str(config).map_err(model_err)?;
    let vocab = c["vocab"]
        .as_object()
        .ok_or_else(|| model_err("config.json has no vocab"))?;
    let ids = vocab
        .iter()
        .map(|(k, v)| {
            v.as_i64()
                .map(|i| (k.clone(), i))
                .ok_or_else(|| model_err("bad vocab id"))
        })
        .collect::<Result<_>>()?;
    let voices = c["voices"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Ok((Vocab { ids }, voices))
}

fn german_vocab(meta: &str) -> Result<(Vocab, Vec<String>)> {
    let c: serde_json::Value = serde_json::from_str(meta).map_err(model_err)?;
    let symbols = c["symbols"]
        .as_array()
        .ok_or_else(|| model_err("model json has no symbols"))?
        .iter()
        .map(|v| v.as_str().unwrap_or("").to_string());
    let voices = c["voices"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Ok((Vocab::from_ordered(symbols), voices))
}

impl LocalTts {
    /// Open the packs of `langs` from `dir` (laid out as [`fetch::fetch`]
    /// leaves it). Fails when a file is missing.
    pub fn open(dir: impl AsRef<Path>, langs: &[Language], options: &Options) -> Result<LocalTts> {
        let dir = dir.as_ref();
        let mut packs = Vec::new();
        for &language in langs {
            if !fetch::present(dir, language) {
                return Err(model_err(format!(
                    "the {language} model files are not complete in {}; call fetch first",
                    dir.display()
                )));
            }
            let (front, voices, vocab) = match language {
                Language::En => {
                    let (vocab, voices) = english_vocab(&read(dir, "tinyvoca-en/config.json")?)?;
                    let npz = std::fs::read(dir.join("tinyvoca-en/g2p.npz"))?;
                    let g2p =
                        G2p::load(&read(dir, "tinyvoca-en/g2p.json")?, &npz).map_err(model_err)?;
                    let lex = read(dir, "tinyvoca-en/lexicon.tsv")?;
                    (
                        Front::En(Box::new(English::load(&lex, Some(g2p), vocab.clone()))),
                        voices,
                        vocab,
                    )
                }
                Language::De => {
                    let (vocab, voices) = german_vocab(&read(dir, "tinyvoca-de/model.json")?)?;
                    let session = ort_backend::cpu_session(&dir.join("tinyvoca-de/g2p.onnx"), 1)
                        .map_err(model_err)?;
                    let session = Mutex::new(session);
                    let model: frontend::de::CharModel = Box::new(move |ids: &[i64]| {
                        let mut s = session.lock().map_err(|_| "lock poisoned".to_string())?;
                        let t = ort::value::Tensor::from_array(([1usize, ids.len()], ids.to_vec()))
                            .map_err(es)?;
                        let out = s.run(ort::inputs!["chars" => t]).map_err(es)?;
                        let (shape, data) = out["logp"].try_extract_tensor::<f32>().map_err(es)?;
                        let classes = *shape.last().ok_or("scalar output")? as usize;
                        Ok(data
                            .chunks_exact(classes)
                            .map(|row| {
                                row.iter()
                                    .enumerate()
                                    .fold(
                                        (0, f32::NEG_INFINITY),
                                        |b, (i, &v)| if v > b.1 { (i, v) } else { b },
                                    )
                                    .0
                            })
                            .collect())
                    });
                    let g = German::load(
                        &read(dir, "tinyvoca-de/g2p.json")?,
                        include_str!("../data/de_words.tsv"),
                        model,
                        vocab.clone(),
                    )
                    .map_err(model_err)?;
                    (Front::De(Box::new(g)), voices, vocab)
                }
            };
            let backend = OrtBackend {
                model: dir.join(match language {
                    Language::En => "tinyvoca-en/model.onnx",
                    Language::De => "tinyvoca-de/model.onnx",
                }),
                threads: options.threads,
                platform: Platform::current(),
            };
            let verify = |r: &dyn Runner| -> std::result::Result<String, String> {
                if !options.verify {
                    return Ok("canary skipped".into());
                }
                let ph = front.phonemize(canary::text(language))?;
                canary::check(language, r, &ph, &vocab)
            };
            let (runner, selection) =
                select(options.device, Platform::current(), &backend, &verify)
                    .map_err(|s| Error::Backend(s.why()))?;
            packs.push(Pack {
                language,
                front,
                runner,
                selection,
                voices,
            });
        }
        Ok(LocalTts {
            packs,
            _unused: Mutex::new(()),
        })
    }

    /// Download what is missing into `cache`, then [`LocalTts::open`].
    #[cfg(feature = "download")]
    pub fn download_with(
        cache: impl AsRef<Path>,
        langs: &[Language],
        options: &Options,
    ) -> Result<LocalTts> {
        fetch::fetch(cache.as_ref(), langs)?;
        Self::open(cache, langs, options)
    }

    /// What was chosen for a language and why every earlier accelerator was not.
    pub fn selection(&self, language: Language) -> Option<&Selection> {
        self.packs
            .iter()
            .find(|p| p.language == language)
            .map(|p| &p.selection)
    }

    /// Phonemes of `text` as the front end of `language` makes them (for
    /// diagnostics and tests).
    pub fn phonemes(&self, language: Language, text: &str) -> Result<Phonemes> {
        let p = self.pack(language)?;
        p.front.phonemize(text).map_err(backend_err)
    }

    /// The model's predicted length of every phoneme token of `text` in
    /// frames of 256 samples, for voice number `voice` (0 or 1). Frame
    /// durations are deterministic (only the waveform noise is random), so
    /// they are what a port or a new device is compared by.
    pub fn frames(&self, language: Language, voice: i64, text: &str) -> Result<Vec<i64>> {
        let pack = self.pack(language)?;
        let ph = pack.front.phonemize(text).map_err(backend_err)?;
        let out = pack
            .runner
            .run(&Utterance {
                tokens: ph.ids,
                stress: ph.stress,
                voice,
                speed: 1.0,
            })
            .map_err(backend_err)?;
        Ok(out.durations)
    }

    fn pack(&self, language: Language) -> Result<&Pack> {
        self.packs
            .iter()
            .find(|p| p.language == language)
            .ok_or_else(|| Error::Unsupported(format!("the {language} pack is not loaded")))
    }

    fn render(&self, pack: &Pack, voice: i64, speed: f32, text: &str, depth: u32) -> Result<Audio> {
        let ph = pack.front.phonemize(text).map_err(|e| {
            if e.contains("nothing to pronounce") {
                Error::EmptyText
            } else {
                backend_err(e)
            }
        })?;
        if ph.ids.len() > MAX_TOKENS {
            // Too long for one call: cut at clause marks and join.
            let pieces = ctts::split::clauses(text, (text.chars().count() / 2).max(20));
            if pieces.len() > 1 && depth < 6 {
                let mut all = Audio::new(Vec::new(), SAMPLE_RATE);
                for p in pieces {
                    let p = ctts::split::ensure_terminal(&p);
                    all.append(&self.render(pack, voice, speed, &p, depth + 1)?, 0.12);
                }
                return Ok(all);
            }
            return Err(Error::Backend(format!(
                "{} phoneme tokens in one sentence",
                ph.ids.len()
            )));
        }
        let out = pack
            .runner
            .run(&Utterance {
                tokens: ph.ids,
                stress: ph.stress,
                voice,
                speed,
            })
            .map_err(backend_err)?;
        let mut audio = Audio::new(out.samples, SAMPLE_RATE);
        audio.limit_peak(0.99);
        Ok(audio)
    }
}

impl Synthesizer for LocalTts {
    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn voices(&self) -> Vec<VoiceInfo> {
        let mut v = Vec::new();
        for p in &self.packs {
            for (i, name) in p.voices.iter().enumerate() {
                let kind = if name.starts_with('F') {
                    "female"
                } else {
                    "male"
                };
                let (accent, pos) = match p.language {
                    Language::En => ("American English", i),
                    Language::De => ("German", i),
                };
                let _ = pos;
                v.push(VoiceInfo::new(
                    format!("{}-{}", p.language, name.to_lowercase()),
                    p.language,
                    format!("{kind}, {accent}, synthetic"),
                ));
            }
        }
        v
    }

    fn max_sentence_chars(&self) -> usize {
        220
    }

    fn synthesize(&self, sentence: &str, options: &SpeakOptions) -> Result<Audio> {
        let pack = self.pack(options.language)?;
        let index = match &options.voice {
            None => 0,
            Some(id) => {
                let name = id
                    .strip_prefix(&format!("{}-", options.language))
                    .unwrap_or(id);
                pack.voices
                    .iter()
                    .position(|v| v.eq_ignore_ascii_case(name))
                    .ok_or_else(|| {
                        Error::Unsupported(format!("no voice {id:?} for {}", options.language))
                    })?
            }
        };
        let speed = options.speed.clamp(0.5, 2.0);
        self.render(pack, index as i64, speed, sentence, 0)
    }
}
