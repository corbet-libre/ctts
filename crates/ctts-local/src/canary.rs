// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The canary: one fixed sentence per language, spoken on every accelerator
//! that opens. The frame durations the model predicts are deterministic
//! (only the noise of the waveform is random), so an accelerator whose
//! durations differ from the CPU reference, or whose audio is silent,
//! non-finite or of the wrong length, is refused and the next one is tried.

use crate::frontend::{Phonemes, Vocab};
use crate::runner::{self, Utterance};
use chws::Session;
use ctts::Language;

pub fn text(language: Language) -> &'static str {
    match language {
        Language::En => "The quick brown fox jumps over the lazy dog.",
        Language::De => "Der schnelle braune Fuchs springt über den faulen Hund.",
    }
}

/// Total frames (of 256 samples) the CPU predicts for [`text`] at speed 1.0,
/// voice 0, measured with `ctts-lab canary`.
fn reference_frames(language: Language) -> i64 {
    match language {
        Language::En => 267,
        Language::De => 291,
    }
}

pub fn check(
    language: Language,
    r: &dyn Session,
    ph: &Phonemes,
    _vocab: &Vocab,
) -> Result<String, String> {
    let out = runner::run(
        r,
        &Utterance {
            tokens: ph.ids.clone(),
            stress: ph.stress.clone(),
            voice: 0,
            speed: 1.0,
        },
    )?;
    if out.samples.iter().any(|s| !s.is_finite()) {
        return Err("non-finite samples".into());
    }
    let peak = out.samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak < 0.02 {
        return Err(format!("audio is silent (peak {peak})"));
    }
    let frames: i64 = out.durations.iter().sum();
    if (out.samples.len() as i64 - frames * 256).abs() > 2 * 256 {
        return Err(format!("{} samples for {frames} frames", out.samples.len()));
    }
    let want = reference_frames(language);
    if want > 0 && (frames - want).abs() * 100 > want * 3 {
        return Err(format!("{frames} frames, the CPU reference is {want}"));
    }
    Ok(format!("canary: {frames} frames, peak {peak:.2}"))
}
