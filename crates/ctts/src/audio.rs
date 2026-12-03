// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

use crate::Result;
use std::io::Write;
use std::path::Path;

/// Mono PCM samples in -1.0..=1.0 with their sample rate.
#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl Audio {
    pub fn new(samples: Vec<f32>, sample_rate: u32) -> Self {
        Audio {
            samples,
            sample_rate,
        }
    }

    pub fn silence(seconds: f32, sample_rate: u32) -> Self {
        Audio::new(
            vec![0.0; (seconds.max(0.0) * sample_rate as f32) as usize],
            sample_rate,
        )
    }

    pub fn seconds(&self) -> f32 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.samples.len() as f32 / self.sample_rate as f32
        }
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Largest absolute sample value.
    pub fn peak(&self) -> f32 {
        self.samples.iter().fold(0.0, |m, s| m.max(s.abs()))
    }

    /// Scale down so that the peak does not exceed `limit` (never scales up).
    /// Non-finite samples become 0. Models may overshoot 1.0 now and then.
    pub fn limit_peak(&mut self, limit: f32) {
        for s in &mut self.samples {
            if !s.is_finite() {
                *s = 0.0;
            }
        }
        let p = self.peak();
        if p > limit && p > 0.0 {
            let k = limit / p;
            self.samples.iter_mut().for_each(|s| *s *= k);
        }
    }

    /// Append `other` (same sample rate), optionally after `gap` seconds of
    /// silence.
    pub fn append(&mut self, other: &Audio, gap: f32) {
        debug_assert_eq!(self.sample_rate, other.sample_rate);
        if !self.samples.is_empty() {
            self.samples.resize(
                self.samples.len() + (gap.max(0.0) * self.sample_rate as f32) as usize,
                0.0,
            );
        }
        self.samples.extend_from_slice(&other.samples);
    }

    /// 16-bit samples, clipped to range.
    pub fn to_i16(&self) -> Vec<i16> {
        self.samples
            .iter()
            .map(|&s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16)
            .collect()
    }

    /// A complete 16-bit mono WAV file.
    pub fn to_wav_bytes(&self) -> Vec<u8> {
        let data_len = (self.samples.len() * 2) as u32;
        let mut v = Vec::with_capacity(44 + data_len as usize);
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data_len).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes()); // PCM
        v.extend_from_slice(&1u16.to_le_bytes()); // mono
        v.extend_from_slice(&self.sample_rate.to_le_bytes());
        v.extend_from_slice(&(self.sample_rate * 2).to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&data_len.to_le_bytes());
        for s in self.to_i16() {
            v.extend_from_slice(&s.to_le_bytes());
        }
        v
    }

    pub fn write_wav(&self, mut w: impl Write) -> Result<()> {
        w.write_all(&self.to_wav_bytes())?;
        Ok(())
    }

    pub fn save_wav(&self, path: impl AsRef<Path>) -> Result<()> {
        std::fs::write(path, self.to_wav_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_right() {
        let a = Audio::new(vec![0.0, 0.5, -0.5, 1.5], 22_050);
        let w = a.to_wav_bytes();
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), 22_050);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()), 8);
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(
            u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize,
            w.len() - 8
        );
        // 1.5 is clipped, not wrapped.
        assert_eq!(i16::from_le_bytes(w[50..52].try_into().unwrap()), 32767);
    }

    #[test]
    fn peak_limit_scales_down_only() {
        let mut a = Audio::new(vec![0.2, -2.0, f32::NAN], 8000);
        a.limit_peak(0.99);
        assert!((a.peak() - 0.99).abs() < 1e-6);
        assert_eq!(a.samples[2], 0.0);
        let mut q = Audio::new(vec![0.1, -0.2], 8000);
        q.limit_peak(0.99);
        assert_eq!(q.samples, vec![0.1, -0.2]);
    }

    #[test]
    fn append_inserts_the_gap() {
        let mut a = Audio::new(vec![1.0; 100], 1000);
        a.append(&Audio::new(vec![1.0; 50], 1000), 0.1);
        assert_eq!(a.samples.len(), 250);
        assert_eq!(a.samples[100], 0.0);
        assert!((a.seconds() - 0.25).abs() < 1e-6);
    }
}
