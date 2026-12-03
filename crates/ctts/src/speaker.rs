// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

use crate::{Audio, Error, Language, Result, normalize, split};
use std::collections::VecDeque;

/// One voice a synthesizer offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceInfo {
    pub id: String,
    pub language: Language,
    /// A few words for a person choosing: "female, American".
    pub description: String,
}

impl VoiceInfo {
    pub fn new(id: impl Into<String>, language: Language, description: impl Into<String>) -> Self {
        VoiceInfo {
            id: id.into(),
            language,
            description: description.into(),
        }
    }
}

/// How to speak.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeakOptions {
    /// Language of the text. Default English.
    pub language: Language,
    /// Voice id from [`Synthesizer::voices`]; `None` takes the first voice of
    /// the language.
    pub voice: Option<String>,
    /// 1.0 is the model's natural pace, 1.2 is faster, 0.8 slower.
    pub speed: f32,
    /// Turn numbers, dates, abbreviations and symbols into words first
    /// (default). Turn off when the text is already spoken-form.
    pub normalize: bool,
}

impl Default for SpeakOptions {
    fn default() -> Self {
        SpeakOptions {
            language: Language::En,
            voice: None,
            speed: 1.0,
            normalize: true,
        }
    }
}

impl SpeakOptions {
    pub fn language(mut self, language: Language) -> Self {
        self.language = language;
        self
    }
    pub fn voice(mut self, voice: impl Into<String>) -> Self {
        self.voice = Some(voice.into());
        self
    }
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }
    pub fn normalize(mut self, normalize: bool) -> Self {
        self.normalize = normalize;
        self
    }
}

/// A speech model: one already normalised sentence in, audio out. Everything
/// around it (normalisation, splitting, streaming, pauses) is [`Speaker`]'s.
pub trait Synthesizer: Send + Sync {
    /// Sample rate of the audio this synthesizer returns.
    fn sample_rate(&self) -> u32;
    /// The voices on offer, with their languages.
    fn voices(&self) -> Vec<VoiceInfo>;
    /// The longest sentence (in characters, after normalisation) the model
    /// takes in one call; [`Speaker`] cuts longer ones at clause marks.
    fn max_sentence_chars(&self) -> usize;
    /// Speak one sentence. `sentence` is normalised and ends in a mark.
    fn synthesize(&self, sentence: &str, options: &SpeakOptions) -> Result<Audio>;
}

/// The audio of one sentence of a longer text.
#[derive(Clone, Debug)]
pub struct Chunk {
    /// Position of the sentence in the text, from 0.
    pub index: usize,
    /// The sentence as written (clauses of a cut sentence are separate chunks).
    pub text: String,
    /// What the model was given: the normalised form.
    pub spoken: String,
    pub audio: Audio,
    /// Seconds of silence that belong after this chunk (a play-out loop
    /// waits this long; [`Speaker::speak`] inserts it).
    pub pause_after: f32,
}

/// Speaks text through a [`Synthesizer`].
pub struct Speaker {
    inner: Box<dyn Synthesizer>,
}

impl Speaker {
    pub fn new(synthesizer: impl Synthesizer + 'static) -> Self {
        Speaker {
            inner: Box::new(synthesizer),
        }
    }

    pub fn from_boxed(synthesizer: Box<dyn Synthesizer>) -> Self {
        Speaker { inner: synthesizer }
    }

    pub fn synthesizer(&self) -> &dyn Synthesizer {
        self.inner.as_ref()
    }

    pub fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    pub fn voices(&self) -> Vec<VoiceInfo> {
        self.inner.voices()
    }

    /// Speak `text` sentence by sentence. The first chunk is ready as soon as
    /// the first sentence is synthesised; nothing later is computed until the
    /// iterator is advanced.
    pub fn stream<'a>(&'a self, text: &str, options: &SpeakOptions) -> SentenceStream<'a> {
        let pending: VecDeque<String> = split::sentences(text, options.language).into();
        SentenceStream {
            speaker: self,
            options: options.clone(),
            pending,
            ready: VecDeque::new(),
            index: 0,
            failed: false,
        }
    }

    /// Speak all of `text` and return it as one piece of audio, with pauses.
    pub fn speak(&self, text: &str, options: &SpeakOptions) -> Result<Audio> {
        let mut all = Audio::new(Vec::new(), self.sample_rate());
        let mut gap = 0.0;
        for chunk in self.stream(text, options) {
            let chunk = chunk?;
            all.append(&chunk.audio, gap);
            gap = chunk.pause_after;
        }
        if all.is_empty() {
            return Err(Error::EmptyText);
        }
        Ok(all)
    }
}

/// Iterator over the [`Chunk`]s of a text. Stops after the first error.
pub struct SentenceStream<'a> {
    speaker: &'a Speaker,
    options: SpeakOptions,
    pending: VecDeque<String>,
    /// Pieces of the current sentence still to be spoken: (written, spoken).
    ready: VecDeque<(String, String)>,
    index: usize,
    failed: bool,
}

/// Silence after a sentence, by its closing mark.
fn pause_for(spoken: &str) -> f32 {
    match spoken.trim_end().chars().last() {
        Some('.') => 0.30,
        Some('?') | Some('!') => 0.35,
        Some(',') | Some(';') | Some(':') | Some('—') => 0.12,
        _ => 0.25,
    }
}

impl SentenceStream<'_> {
    fn refill(&mut self) {
        while self.ready.is_empty() {
            let Some(sentence) = self.pending.pop_front() else {
                return;
            };
            let spoken = if self.options.normalize {
                normalize::normalize(&sentence, self.options.language)
            } else {
                sentence.clone()
            };
            if !spoken.chars().any(char::is_alphanumeric) {
                continue; // nothing to pronounce (a lone mark, a rule line)
            }
            let max = self.speaker.inner.max_sentence_chars().max(20);
            let pieces = if spoken.chars().count() > max {
                split::clauses(&spoken, max)
            } else {
                vec![spoken]
            };
            let whole = pieces.len() == 1;
            for piece in pieces {
                let piece = split::ensure_terminal(&piece);
                let written = if whole {
                    sentence.clone()
                } else {
                    piece.clone()
                };
                self.ready.push_back((written, piece));
            }
        }
    }
}

impl Iterator for SentenceStream<'_> {
    type Item = Result<Chunk>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed {
            return None;
        }
        self.refill();
        let (text, spoken) = self.ready.pop_front()?;
        match self.speaker.inner.synthesize(&spoken, &self.options) {
            Ok(audio) => {
                let index = self.index;
                self.index += 1;
                Some(Ok(Chunk {
                    index,
                    text,
                    pause_after: pause_for(&spoken),
                    spoken,
                    audio,
                }))
            }
            Err(e) => {
                self.failed = true;
                Some(Err(e))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Records what it was asked to say; one sample per character.
    struct Recorder {
        calls: Mutex<Vec<String>>,
        max: usize,
        fail_on: Option<&'static str>,
    }
    impl Synthesizer for std::sync::Arc<Recorder> {
        fn sample_rate(&self) -> u32 {
            100
        }
        fn voices(&self) -> Vec<VoiceInfo> {
            vec![VoiceInfo::new("v", Language::En, "test")]
        }
        fn max_sentence_chars(&self) -> usize {
            self.max
        }
        fn synthesize(&self, s: &str, _: &SpeakOptions) -> Result<Audio> {
            if self.fail_on.is_some_and(|f| s.contains(f)) {
                return Err(Error::Backend("boom".into()));
            }
            self.calls.lock().unwrap().push(s.to_string());
            Ok(Audio::new(vec![0.1; s.chars().count()], 100))
        }
    }

    fn rec(max: usize, fail_on: Option<&'static str>) -> std::sync::Arc<Recorder> {
        std::sync::Arc::new(Recorder {
            calls: Mutex::new(vec![]),
            max,
            fail_on,
        })
    }

    #[test]
    fn streaming_is_lazy() {
        let r = rec(400, None);
        let sp = Speaker::new(r.clone());
        let mut it = sp.stream("One. Two. Three.", &SpeakOptions::default());
        let first = it.next().unwrap().unwrap();
        assert_eq!(first.index, 0);
        assert_eq!(
            r.calls.lock().unwrap().len(),
            1,
            "later sentences not yet synthesised"
        );
        assert_eq!(it.count(), 2);
        assert_eq!(r.calls.lock().unwrap().len(), 3);
    }

    #[test]
    fn speak_joins_with_pauses() {
        let sp = Speaker::new(rec(400, None));
        let a = sp.speak("Hi. Yo.", &SpeakOptions::default()).unwrap();
        // "Hi." and "Yo." are 3 samples each, 0.30 s (= 30 samples) between.
        assert_eq!(a.samples.len(), 3 + 30 + 3);
    }

    #[test]
    fn empty_text_is_an_error() {
        let sp = Speaker::new(rec(400, None));
        assert!(matches!(
            sp.speak("  ", &SpeakOptions::default()),
            Err(Error::EmptyText)
        ));
        assert!(matches!(
            sp.speak("...", &SpeakOptions::default()),
            Err(Error::EmptyText)
        ));
    }

    #[test]
    fn an_error_ends_the_stream() {
        let sp = Speaker::new(rec(400, Some("bad")));
        let v: Vec<_> = sp
            .stream("Good. This is bad. Fine.", &SpeakOptions::default())
            .collect();
        assert_eq!(v.len(), 2);
        assert!(v[0].is_ok() && v[1].is_err());
    }
}
