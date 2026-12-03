// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The canary: one fixed sentence per language, spoken on every accelerator
//! that opens, as a chws [`Spec`]. The frame durations the model predicts are
//! deterministic (only the noise of the waveform is random), so they are
//! compared with the recorded CPU durations token by token (`IntWithin` one
//! frame, for a device that rounds differently); the audio only has to be
//! finite and not silent, and as long as the frames say. An accelerator that
//! fails any of it is refused and the next one is tried.

use crate::frontend::Phonemes;
use chws::Session;
use chws::Tensor;
use chws::conformance::{Expect, Spec, Tolerance, check_specs};
use ctts::Language;

pub fn text(language: Language) -> &'static str {
    match language {
        Language::En => "The quick brown fox jumps over the lazy dog.",
        Language::De => "Der schnelle braune Fuchs springt über den faulen Hund.",
    }
}

/// Per-token frame durations of [`text`] on the CPU (voice 0, speed 1.0),
/// recorded with `ctts-lab frames`.
fn reference_frames(language: Language) -> &'static [i64] {
    match language {
        Language::En => &[
            27, 3, 8, 0, 6, 4, 9, 6, 0, 3, 4, 14, 9, 0, 6, 13, 4, 9, 0, 6, 7, 4, 4, 10, 0, 10, 4,
            6, 0, 3, 8, 0, 5, 13, 5, 11, 0, 7, 24, 8, 0, 7,
        ],
        Language::De => &[
            27, 3, 5, 8, 0, 11, 4, 10, 4, 11, 0, 6, 4, 14, 4, 10, 0, 5, 8, 6, 5, 0, 10, 4, 3, 7, 6,
            6, 0, 7, 4, 7, 0, 4, 6, 9, 0, 7, 15, 4, 6, 7, 0, 6, 11, 8, 6, 0, 3,
        ],
    }
}

/// The canary as a conformance spec for the phonemes `ph` of [`text`].
pub fn spec(language: Language, ph: &Phonemes) -> Result<Spec, String> {
    let n = ph.ids.len();
    let want = reference_frames(language);
    if want.len() != n {
        return Err(format!("{n} tokens, the reference has {}", want.len()));
    }
    let e = |x: Result<Tensor, chws::tensor::ShapeError>| x.map_err(|e| e.to_string());
    Ok(Spec::new(
        "canary",
        vec![
            ("tokens".into(), e(Tensor::i64(vec![1, n], ph.ids.clone()))?),
            (
                "stress".into(),
                e(Tensor::i64(vec![1, n], ph.stress.clone()))?,
            ),
            ("voice".into(), e(Tensor::i64(vec![1], vec![0]))?),
            ("speed".into(), e(Tensor::f32(vec![1], vec![1.0]))?),
            ("pitch_shift".into(), e(Tensor::f32(vec![1], vec![0.0]))?),
            ("pitch_range".into(), e(Tensor::f32(vec![1], vec![1.0]))?),
        ],
    )
    .expect(
        "durations",
        Expect::IntWithin {
            want: e(Tensor::i64(vec![1, n], want.to_vec()))?,
            max_abs: 1,
        },
    )
    .expect("audio", Expect::NotSilent { min_peak: 0.02 })
    .relation("samples = frames * 256", |o| {
        let audio = o.require("audio")?;
        let frames: i64 = o
            .require("durations")?
            .as_i64()
            .ok_or("durations are not i64")?
            .iter()
            .sum();
        let samples = audio.shape.iter().product::<usize>() as i64;
        if (samples - frames * 256).abs() > 2 * 256 {
            return Err(format!("{samples} samples for {frames} frames"));
        }
        Ok(())
    }))
}

pub fn check(language: Language, r: &dyn Session, ph: &Phonemes) -> Result<String, String> {
    let spec = spec(language, ph)?;
    check_specs(r, &[spec], Tolerance::SAME_WEIGHTS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chws::select::fake::Fixed;

    fn phonemes(n: usize) -> Phonemes {
        Phonemes {
            symbols: vec![String::new(); n],
            ids: vec![1; n],
            stress: vec![0; n],
            unknown: vec![],
        }
    }

    #[test]
    fn the_reference_has_one_duration_per_token() {
        for (l, n) in [(Language::En, 42), (Language::De, 49)] {
            assert_eq!(reference_frames(l).len(), n);
            assert!(spec(l, &phonemes(n)).is_ok());
            assert!(
                spec(l, &phonemes(n + 1)).is_err(),
                "a different phoneme sequence is refused"
            );
        }
    }

    #[test]
    fn a_session_that_answers_with_the_wrong_outputs_is_refused() {
        let s = spec(Language::En, &phonemes(42)).unwrap();
        assert!(check_specs(&Fixed(1.0), &[s], Tolerance::SAME_WEIGHTS).is_err());
    }
}
