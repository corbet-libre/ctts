// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The model files: where they come from, their exact sizes and checksums.
//! [`fetch`] downloads what is missing into the cache directory (only when
//! the application calls it), verifies size and SHA-256 and renames
//! atomically; everything afterwards works offline.

use ctts::Language;
#[cfg(feature = "download")]
use ctts::{Error, Result};
#[cfg(feature = "download")]
use std::path::Path;

/// One file of a language pack.
pub struct PackFile {
    /// Path inside the cache directory.
    pub path: &'static str,
    /// Download address (a pinned revision).
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

macro_rules! file {
    ($p:literal, $u:expr, $s:literal, $h:literal) => {
        PackFile {
            path: $p,
            url: $u,
            size: $s,
            sha256: $h,
        }
    };
}

pub const EN_FILES: &[PackFile] = &[
    file!(
        "tinyvoca-en/model.onnx",
        concat!(
            "https://huggingface.co/n4ze3m/tiny-voca/resolve/5fe06641d0afecb3c04bc9faca2cf64d9b2b1600",
            "/onnx/model.onnx"
        ),
        21_386_372,
        "fe6d918791a15b82e37465981d7f27a070e46b46635e5a3482fc8dff87a1ae46"
    ),
    file!(
        "tinyvoca-en/config.json",
        concat!(
            "https://huggingface.co/n4ze3m/tiny-voca/resolve/5fe06641d0afecb3c04bc9faca2cf64d9b2b1600",
            "/config.json"
        ),
        2_129,
        "27bcbf322fc428581f0e959be1c141dd7751c61f4fed5eded326e779b215f69c"
    ),
    file!(
        "tinyvoca-en/lexicon.tsv",
        concat!(
            "https://huggingface.co/n4ze3m/tiny-voca/resolve/5fe06641d0afecb3c04bc9faca2cf64d9b2b1600",
            "/phonemizer/lexicon.tsv"
        ),
        3_454_357,
        "3fc930345c6b3cabc533981c4b212fa309eec83913fcdbd42919338270d64b06"
    ),
    file!(
        "tinyvoca-en/g2p.json",
        concat!(
            "https://huggingface.co/n4ze3m/tiny-voca/resolve/5fe06641d0afecb3c04bc9faca2cf64d9b2b1600",
            "/phonemizer/g2p.json"
        ),
        834,
        "c518fd839ea0109c0b2b4f778c17506bf0d7653557b8b8c97a4c8dd9883d4432"
    ),
    file!(
        "tinyvoca-en/g2p.npz",
        concat!(
            "https://huggingface.co/n4ze3m/tiny-voca/resolve/5fe06641d0afecb3c04bc9faca2cf64d9b2b1600",
            "/phonemizer/g2p.npz"
        ),
        1_840_104,
        "eb3fd519ff00e72d850928d2fccb968adc36134bca2f3bda09de7e794c2ed01b"
    ),
];

pub const DE_FILES: &[PackFile] = &[
    file!(
        "tinyvoca-de/model.onnx",
        concat!(
            "https://huggingface.co/apptor/apptor-tiny-tts/resolve/0b6962273a1d6618f250cdbd621b56ba04b62cef",
            "/apptor-tiny-tts-de.onnx"
        ),
        21_379_442,
        "594d7536b0138957167bd2a6c9e1ca0301f726e981cab14296799444abdb5e46"
    ),
    file!(
        "tinyvoca-de/model.json",
        concat!(
            "https://huggingface.co/apptor/apptor-tiny-tts/resolve/0b6962273a1d6618f250cdbd621b56ba04b62cef",
            "/apptor-tiny-tts-de.json"
        ),
        943,
        "50835666366dafb41e8d865deba76405e76523623df85cf24329e5e7fb9401c8"
    ),
    file!(
        "tinyvoca-de/g2p.onnx",
        concat!(
            "https://huggingface.co/apptor/apptor-tiny-tts/resolve/0b6962273a1d6618f250cdbd621b56ba04b62cef",
            "/apptor-g2p-de.onnx"
        ),
        12_364_141,
        "d981694e7a03030b2169be46b2094775dde4ec5a3e9406c92a3fc8f1ed8bbec3"
    ),
    file!(
        "tinyvoca-de/g2p.json",
        concat!(
            "https://huggingface.co/apptor/apptor-tiny-tts/resolve/0b6962273a1d6618f250cdbd621b56ba04b62cef",
            "/apptor-g2p-de.json"
        ),
        3_007,
        "82759d03b9ff4ae01112a470bb4b34960b3471187a3dd6060292c4fc232fd6d5"
    ),
];

/// The files of one language pack.
pub fn files(lang: Language) -> &'static [PackFile] {
    match lang {
        Language::En => EN_FILES,
        Language::De => DE_FILES,
    }
}

/// Total bytes of a language pack on disk, data embedded in the library
/// (the German reading list) not counted.
pub fn pack_bytes(lang: Language) -> u64 {
    files(lang).iter().map(|f| f.size).sum()
}

/// Whether every file of the pack is in `dir` with the right size.
pub fn present(dir: &std::path::Path, lang: Language) -> bool {
    files(lang).iter().all(|f| {
        std::fs::metadata(dir.join(f.path))
            .map(|m| m.len() == f.size)
            .unwrap_or(false)
    })
}

/// Download what is missing of the packs for `langs` into `dir`.
#[cfg(feature = "download")]
pub fn fetch(dir: &Path, langs: &[Language]) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    use std::sync::Mutex;
    static DOWNLOADING: Mutex<()> = Mutex::new(());
    let _guard = DOWNLOADING.lock().unwrap_or_else(|p| p.into_inner());
    let model = |e: &dyn std::fmt::Display| Error::Model(e.to_string());
    for &lang in langs {
        for f in files(lang) {
            let target = dir.join(f.path);
            if std::fs::metadata(&target)
                .map(|m| m.len() == f.size)
                .unwrap_or(false)
            {
                continue;
            }
            std::fs::create_dir_all(target.parent().unwrap_or(dir))?;
            let resp = ureq::get(f.url).call().map_err(|e| model(&e))?;
            let part = target.with_extension(format!("part{}", std::process::id()));
            let mut out = std::fs::File::create(&part)?;
            let mut body = resp.into_body().into_reader();
            let mut hash = Sha256::new();
            let mut buf = vec![0u8; 1 << 16];
            let mut n = 0u64;
            loop {
                let k = body.read(&mut buf)?;
                if k == 0 {
                    break;
                }
                hash.update(&buf[..k]);
                std::io::Write::write_all(&mut out, &buf[..k])?;
                n += k as u64;
            }
            drop(out);
            let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if n != f.size || digest != f.sha256 {
                let _ = std::fs::remove_file(&part);
                return Err(Error::Model(format!(
                    "{}: got {n} bytes with sha256 {digest}, expected {} bytes with {}",
                    f.path, f.size, f.sha256
                )));
            }
            std::fs::rename(&part, &target)?;
        }
    }
    Ok(())
}
