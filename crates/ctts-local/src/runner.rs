// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The one place that knows the voice model's inputs and outputs: what an
//! utterance is, and how it becomes tensors for a chws [`Session`].

use chws::{Session, Tensor};

/// What the model is given for one utterance: phoneme ids with their stress
/// values, the voice (a position in the model's voice list) and the pace.
#[derive(Clone, Debug, PartialEq)]
pub struct Utterance {
    pub tokens: Vec<i64>,
    pub stress: Vec<i64>,
    pub voice: i64,
    /// 1.0 as the model predicts; larger is faster.
    pub speed: f32,
}

/// What the model returns: mono samples and the length of each token in
/// frames (deterministic, so it is what the canary compares).
#[derive(Clone, Debug)]
pub struct Rendered {
    pub samples: Vec<f32>,
    pub durations: Vec<i64>,
}

fn shape_err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Run the model on one utterance.
pub fn run(session: &dyn Session, u: &Utterance) -> Result<Rendered, String> {
    let n = u.tokens.len();
    if n == 0 || u.stress.len() != n {
        return Err("empty or inconsistent utterance".into());
    }
    let tokens = Tensor::i64(vec![1, n], u.tokens.clone()).map_err(shape_err)?;
    let stress = Tensor::i64(vec![1, n], u.stress.clone()).map_err(shape_err)?;
    let voice = Tensor::i64(vec![1], vec![u.voice]).map_err(shape_err)?;
    let speed = Tensor::f32(vec![1], vec![u.speed]).map_err(shape_err)?;
    let pitch_shift = Tensor::f32(vec![1], vec![0.0]).map_err(shape_err)?;
    let pitch_range = Tensor::f32(vec![1], vec![1.0]).map_err(shape_err)?;
    let outs = session.run(
        &[
            ("tokens", &tokens),
            ("stress", &stress),
            ("voice", &voice),
            ("speed", &speed),
            ("pitch_shift", &pitch_shift),
            ("pitch_range", &pitch_range),
        ],
        &["audio", "durations"],
    )?;
    let find = |name: &str| {
        outs.iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t)
            .ok_or_else(|| format!("the model gave no `{name}`"))
    };
    let samples = find("audio")?
        .as_f32()
        .ok_or("`audio` is not f32")?
        .to_vec();
    let durations = find("durations")?
        .as_i64()
        .ok_or("`durations` is not i64")?
        .to_vec();
    Ok(Rendered { samples, durations })
}
