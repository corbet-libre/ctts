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

    /// The audio at another sample rate (windowed-sinc interpolation with a
    /// low-pass at the lower of the two Nyquist frequencies).
    pub fn resampled(&self, rate: u32) -> Audio {
        if rate == self.sample_rate || self.samples.is_empty() || rate == 0 {
            return Audio::new(
                self.samples.clone(),
                if rate == 0 { self.sample_rate } else { rate },
            );
        }
        let ratio = rate as f64 / self.sample_rate as f64;
        let cutoff = ratio.min(1.0) * 0.97;
        let half = 24.0; // zero crossings on each side, in units of the lower rate
        let reach = (half / cutoff).ceil() as i64;
        let n_out = (self.samples.len() as f64 * ratio).round() as usize;
        let mut out = Vec::with_capacity(n_out);
        for k in 0..n_out {
            let centre = k as f64 / ratio;
            let base = centre.floor() as i64;
            let mut acc = 0.0f64;
            for i in (base - reach + 1)..=(base + reach) {
                let Some(&x) = usize::try_from(i).ok().and_then(|i| self.samples.get(i)) else {
                    continue;
                };
                let d = (i as f64 - centre) * cutoff;
                let sinc = if d.abs() < 1e-9 {
                    1.0
                } else {
                    (std::f64::consts::PI * d).sin() / (std::f64::consts::PI * d)
                };
                let w = 0.5 + 0.5 * (std::f64::consts::PI * d / half).cos();
                if d.abs() < half {
                    acc += x as f64 * sinc * w;
                }
            }
            out.push((acc * cutoff) as f32);
        }
        Audio::new(out, rate)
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
    fn resampling_keeps_pitch_and_length() {
        let sr = 24_000.0f32;
        let tone: Vec<f32> = (0..24_000)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin() * 0.5)
            .collect();
        let a = Audio::new(tone, 24_000).resampled(16_000);
        assert_eq!(a.sample_rate, 16_000);
        assert_eq!(a.samples.len(), 16_000);
        // Rising zero crossings in 14000 samples at 16 kHz: 385 cycles of 440 Hz.
        let mid = &a.samples[1000..15_000];
        let z = mid.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((z as i32 - 385).abs() <= 2, "{z}");
        let rms = (mid.iter().map(|s| s * s).sum::<f32>() / mid.len() as f32).sqrt();
        assert!((rms - 0.3535).abs() < 0.01, "{rms}");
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
