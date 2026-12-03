// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Tests that need the model files. They run when the cache holds them
//! (`CTTS_MODEL_CACHE`, default `models/cache` of the workspace) and are
//! skipped with a note otherwise.

use ctts::{Language, SpeakOptions, Speaker};
use ctts_local::{DeviceRequest, LocalTts, Options, fetch};
use std::path::PathBuf;

fn cache() -> Option<PathBuf> {
    let dir = std::env::var_os("CTTS_MODEL_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/cache"));
    if Language::ALL.iter().all(|&l| fetch::present(&dir, l)) {
        Some(dir)
    } else {
        eprintln!("skipped: model files not in {}", dir.display());
        None
    }
}

fn open() -> Option<LocalTts> {
    let dir = cache()?;
    Some(
        LocalTts::open(
            dir,
            &Language::ALL,
            &Options::default()
                .device(DeviceRequest::Only(ctts_local::Accelerator::Cpu))
                .threads(4),
        )
        .unwrap(),
    )
}

#[test]
fn both_languages_speak_with_both_voices() {
    let Some(tts) = open() else { return };
    let speaker = Speaker::new(tts);
    for (lang, text) in [
        (Language::En, "Revenue grew 25% in the third quarter."),
        (Language::De, "Der Umsatz stieg im dritten Quartal um 25 %."),
    ] {
        for voice in [None, Some(format!("{lang}-m2"))] {
            let mut o = SpeakOptions::default().language(lang);
            if let Some(v) = voice {
                o = o.voice(v);
            }
            let a = speaker.speak(text, &o).unwrap();
            assert_eq!(a.sample_rate, 24_000);
            assert!(
                a.seconds() > 1.5 && a.seconds() < 8.0,
                "{lang}: {}",
                a.seconds()
            );
            assert!(a.peak() > 0.1 && a.peak() <= 0.99 + 1e-6);
            assert!(a.samples.iter().all(|s| s.is_finite()));
        }
    }
}

#[test]
fn speed_changes_the_length() {
    let Some(tts) = open() else { return };
    let speaker = Speaker::new(tts);
    let slow = speaker
        .speak("Next slide, please.", &SpeakOptions::default().speed(0.8))
        .unwrap();
    let fast = speaker
        .speak("Next slide, please.", &SpeakOptions::default().speed(1.3))
        .unwrap();
    assert!(
        slow.seconds() > fast.seconds() * 1.3,
        "{} vs {}",
        slow.seconds(),
        fast.seconds()
    );
}

#[test]
fn long_text_streams_sentence_by_sentence() {
    let Some(tts) = open() else { return };
    let speaker = Speaker::new(tts);
    let text = "First point. Second point has 3 items: one, two and three. Third point?";
    let chunks: Vec<_> = speaker
        .stream(text, &SpeakOptions::default())
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(chunks.len(), 3);
    assert!(chunks.iter().all(|c| !c.audio.is_empty()));
    assert!(!chunks[1].spoken.contains(char::is_numeric));
}

#[test]
fn a_very_long_sentence_is_cut_and_still_spoken() {
    let Some(tts) = open() else { return };
    let speaker = Speaker::new(tts);
    let long = "the quick brown fox jumps over the lazy dog, ".repeat(12);
    let a = speaker.speak(&long, &SpeakOptions::default()).unwrap();
    assert!(a.seconds() > 20.0, "{}", a.seconds());
}

#[test]
fn unknown_voice_and_unloaded_language_are_errors() {
    let Some(dir) = cache() else { return };
    let tts = LocalTts::open(
        dir,
        &[Language::En],
        &Options::default().device(DeviceRequest::Only(ctts_local::Accelerator::Cpu)),
    )
    .unwrap();
    let speaker = Speaker::new(tts);
    assert!(
        speaker
            .speak("Hello.", &SpeakOptions::default().voice("nobody"))
            .is_err()
    );
    assert!(
        speaker
            .speak("Hallo.", &SpeakOptions::default().language(Language::De))
            .is_err()
    );
}

#[test]
fn the_selection_records_why() {
    let Some(tts) = open() else { return };
    let s = tts.selection(Language::En).unwrap();
    assert_eq!(s.chosen, Some(ctts_local::Accelerator::Cpu));
    assert!(s.why().contains("canary"));
}

#[test]
fn the_pack_sizes_fit_the_bar() {
    let mib = |l| fetch::pack_bytes(l) as f64 / 1048576.0;
    assert!(
        mib(Language::En) + mib(Language::De) < 64.0,
        "{}",
        mib(Language::En) + mib(Language::De)
    );
}
