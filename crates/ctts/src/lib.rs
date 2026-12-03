// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! ctts: text to speech.
//!
//! This crate is the interface and everything that needs no model: the
//! [`Language`] and [`Audio`] types, text [`normalize`]ation for English and
//! German (numbers, dates, times, currency, percentages, abbreviations and
//! symbols become words), the [`split`] of a text into sentences, WAV output,
//! and [`Speaker`], which streams a text sentence by sentence through any
//! [`Synthesizer`]. The neural voices live in `ctts-local`.
//!
//! ```
//! use ctts::{Audio, Language, SpeakOptions, Speaker, Synthesizer, VoiceInfo, Result};
//!
//! // A synthesizer that "speaks" a tenth of a second of silence per word.
//! struct Silent;
//! impl Synthesizer for Silent {
//!     fn sample_rate(&self) -> u32 { 16_000 }
//!     fn voices(&self) -> Vec<VoiceInfo> {
//!         vec![VoiceInfo::new("silent", Language::En, "silence")]
//!     }
//!     fn max_sentence_chars(&self) -> usize { 400 }
//!     fn synthesize(&self, sentence: &str, _: &SpeakOptions) -> Result<Audio> {
//!         let words = sentence.split_whitespace().count();
//!         Ok(Audio::new(vec![0.0; words * 1_600], 16_000))
//!     }
//! }
//!
//! let speaker = Speaker::new(Silent);
//! for chunk in speaker.stream("Slide 3 has 25% more. Next slide.", &SpeakOptions::default()) {
//!     let chunk = chunk?;
//!     println!("{}: {:.1} s", chunk.text, chunk.audio.seconds());
//! }
//! # Ok::<(), ctts::Error>(())
//! ```

mod audio;
mod error;
mod language;
pub mod normalize;
mod speaker;
pub mod split;

pub use audio::Audio;
pub use error::{Error, Result};
pub use language::Language;
pub use speaker::{Chunk, SentenceStream, SpeakOptions, Speaker, Synthesizer, VoiceInfo};
