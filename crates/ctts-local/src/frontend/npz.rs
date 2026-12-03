// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! A reader for NumPy `.npz` archives that are stored (not compressed) and
//! hold little-endian `float32` arrays, which is what the English
//! letter-to-sound weights are. Nothing else is supported.

use std::collections::HashMap;

/// One array: its shape and its values in row-major order.
#[derive(Clone, Debug)]
pub struct Array {
    pub shape: Vec<usize>,
    pub data: Vec<f32>,
}

fn u16_at(b: &[u8], i: usize) -> Result<usize, String> {
    b.get(i..i + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]) as usize)
        .ok_or_else(|| "truncated archive".to_string())
}

fn u32_at(b: &[u8], i: usize) -> Result<usize, String> {
    b.get(i..i + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
        .ok_or_else(|| "truncated archive".to_string())
}

/// All arrays of the archive by name (without `.npy`).
pub fn read(bytes: &[u8]) -> Result<HashMap<String, Array>, String> {
    // End of central directory: the last 22 bytes, unless a comment follows.
    let eocd = (0..bytes.len().saturating_sub(21))
        .rev()
        .find(|&i| bytes[i..].starts_with(&[0x50, 0x4b, 0x05, 0x06]))
        .ok_or("not a zip archive")?;
    let count = u16_at(bytes, eocd + 10)?;
    let mut at = u32_at(bytes, eocd + 16)?;
    let mut out = HashMap::new();
    for _ in 0..count {
        if bytes.get(at..at + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            return Err("bad central directory".into());
        }
        let method = u16_at(bytes, at + 10)?;
        let size = u32_at(bytes, at + 20)?;
        let name_len = u16_at(bytes, at + 28)?;
        let extra_len = u16_at(bytes, at + 30)?;
        let comment_len = u16_at(bytes, at + 32)?;
        let local = u32_at(bytes, at + 42)?;
        let name = std::str::from_utf8(bytes.get(at + 46..at + 46 + name_len).ok_or("truncated")?)
            .map_err(|e| e.to_string())?
            .to_string();
        at += 46 + name_len + extra_len + comment_len;
        if method != 0 {
            return Err(format!("{name}: compressed archives are not supported"));
        }
        let data_start = local + 30 + u16_at(bytes, local + 26)? + u16_at(bytes, local + 28)?;
        let body = bytes
            .get(data_start..data_start + size)
            .ok_or("truncated member")?;
        out.insert(
            name.trim_end_matches(".npy").to_string(),
            parse_npy(body).map_err(|e| format!("{name}: {e}"))?,
        );
    }
    Ok(out)
}

fn parse_npy(b: &[u8]) -> Result<Array, String> {
    if !b.starts_with(b"\x93NUMPY") {
        return Err("not an npy member".into());
    }
    let (hlen, start) = match b.get(6) {
        Some(1) => (u16_at(b, 8)?, 10),
        Some(_) => (u32_at(b, 8)?, 12),
        None => return Err("truncated".into()),
    };
    let header = std::str::from_utf8(b.get(start..start + hlen).ok_or("truncated header")?)
        .map_err(|e| e.to_string())?;
    if !header.contains("'<f4'") || header.contains("'fortran_order': True") {
        return Err(format!("unsupported array: {header}"));
    }
    let open = header.find("'shape': (").ok_or("no shape")? + "'shape': (".len();
    let close = header[open..].find(')').ok_or("bad shape")? + open;
    let shape: Vec<usize> = header[open..close]
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().parse::<usize>().map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let n: usize = shape.iter().product();
    let raw = b
        .get(start + hlen..start + hlen + n * 4)
        .ok_or("truncated data")?;
    let data = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect();
    Ok(Array { shape, data })
}
