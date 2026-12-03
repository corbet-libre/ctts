// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The model files as chws [`Pack`]s: where they come from (pinned
//! revisions), their exact sizes and checksums. [`fetch`] downloads what is
//! missing into the cache directory (only when the application calls it),
//! verifies size and SHA-256 while writing and renames atomically; everything
//! afterwards works offline.

use chws::{FileSpec, Pack, Store};
use ctts::{Error, Language, Result};
use std::path::{Path, PathBuf};

macro_rules! file {
    ($n:literal, $u:literal, $s:literal, $h:literal) => {
        FileSpec {
            name: $n,
            url_path: $u,
            sha256: $h,
            size: $s,
        }
    };
}

/// English: tiny-voca (model, config, dictionary, unknown-word network).
pub const EN: Pack = Pack {
    id: "tinyvoca-en",
    base_url: "https://huggingface.co/n4ze3m/tiny-voca/resolve/5fe06641d0afecb3c04bc9faca2cf64d9b2b1600",
    files: &[
        file!(
            "model.onnx",
            "onnx/model.onnx",
            21_386_372,
            "fe6d918791a15b82e37465981d7f27a070e46b46635e5a3482fc8dff87a1ae46"
        ),
        file!(
            "config.json",
            "config.json",
            2_129,
            "27bcbf322fc428581f0e959be1c141dd7751c61f4fed5eded326e779b215f69c"
        ),
        file!(
            "lexicon.tsv",
            "phonemizer/lexicon.tsv",
            3_454_357,
            "3fc930345c6b3cabc533981c4b212fa309eec83913fcdbd42919338270d64b06"
        ),
        file!(
            "g2p.json",
            "phonemizer/g2p.json",
            834,
            "c518fd839ea0109c0b2b4f778c17506bf0d7653557b8b8c97a4c8dd9883d4432"
        ),
        file!(
            "g2p.npz",
            "phonemizer/g2p.npz",
            1_840_104,
            "eb3fd519ff00e72d850928d2fccb968adc36134bca2f3bda09de7e794c2ed01b"
        ),
    ],
    licence: "Apache-2.0",
};

/// German: apptor-tiny-tts (model, its metadata, letter-to-sound network).
pub const DE: Pack = Pack {
    id: "tinyvoca-de",
    base_url: "https://huggingface.co/apptor/apptor-tiny-tts/resolve/0b6962273a1d6618f250cdbd621b56ba04b62cef",
    files: &[
        file!(
            "model.onnx",
            "apptor-tiny-tts-de.onnx",
            21_379_442,
            "594d7536b0138957167bd2a6c9e1ca0301f726e981cab14296799444abdb5e46"
        ),
        file!(
            "model.json",
            "apptor-tiny-tts-de.json",
            943,
            "50835666366dafb41e8d865deba76405e76523623df85cf24329e5e7fb9401c8"
        ),
        file!(
            "g2p.onnx",
            "apptor-g2p-de.onnx",
            12_364_141,
            "d981694e7a03030b2169be46b2094775dde4ec5a3e9406c92a3fc8f1ed8bbec3"
        ),
        file!(
            "g2p.json",
            "apptor-g2p-de.json",
            3_007,
            "82759d03b9ff4ae01112a470bb4b34960b3471187a3dd6060292c4fc232fd6d5"
        ),
    ],
    licence: "Apache-2.0",
};

/// The pack of one language.
pub fn pack(lang: Language) -> &'static Pack {
    match lang {
        Language::En => &EN,
        Language::De => &DE,
    }
}

/// Total bytes of a language pack on disk, data embedded in the library
/// (the German reading list) not counted.
pub fn pack_bytes(lang: Language) -> u64 {
    pack(lang).files.iter().map(|f| f.size).sum()
}

/// Whether every file of the pack is in `dir` with the right size.
pub fn present(dir: &Path, lang: Language) -> bool {
    Store::at(dir).is_cached(pack(lang))
}

/// The directory of a language pack inside `dir`, or an error saying that it
/// is incomplete. Never touches the network.
pub fn locate(dir: &Path, lang: Language) -> Result<PathBuf> {
    Store::at(dir)
        .locate(pack(lang))
        .map_err(|e| Error::Model(e.to_string()))
}

/// Download what is missing of the packs for `langs` into `dir`.
#[cfg(feature = "download")]
pub fn fetch(dir: &Path, langs: &[Language]) -> Result<()> {
    let store = Store::at(dir);
    for &l in langs {
        store
            .fetch(pack(l))
            .map_err(|e| Error::Model(e.to_string()))?;
    }
    Ok(())
}
