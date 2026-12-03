# Third-party material

ctts itself is `LGPL-3.0-only WITH LGPL-3.0-linking-exception` (see
`LICENSE.md`). This file lists what else is in the repository or is fetched
by the library, with the licence identifiers their sources state.

## In the repository

| What | Where | Source | Licence |
|---|---|---|---|
| German word readings (names, English loan words, suffix rules) | `crates/ctts-local/data/de_words.tsv`, embedded in `ctts-local` | `apptor/apptor-tiny-tts`, `tinyvoca/g2p_de.py` | Apache-2.0 |
| Reading of the English unknown-word network and of the phoneme inventory | `crates/ctts-local/src/frontend/` (a port of the reference arithmetic) | `n4ze3m/dizione`, `apptor/apptor-tiny-tts` | Apache-2.0 |

## Fetched at run time, on the application's explicit call, checked by size and SHA-256

| File | Source (pinned revision) | Licence |
|---|---|---|
| `tinyvoca-en/model.onnx` | `n4ze3m/tiny-voca` | Apache-2.0 |
| `tinyvoca-en/lexicon.tsv` | same; derived from the CMU Pronouncing Dictionary and other sources, licence files `LICENSE.cmudict` and `LICENSE.homograph-data` in that repository | CMUdict licence, Apache-2.0 |
| `tinyvoca-en/g2p.json`, `g2p.npz`, `config.json` | same | Apache-2.0 |
| `tinyvoca-de/model.onnx`, `model.json`, `g2p.onnx`, `g2p.json` | `apptor/apptor-tiny-tts` | Apache-2.0 |

`chws` and `cnnx` (git dependencies on the owner's forge, `LGPL-3.0-only WITH LGPL-3.0-linking-exception`) bring the model store and the ONNX back end. The ONNX Runtime binaries come in through the `ort` crate (MIT or Apache-2.0)
and Microsoft's ONNX Runtime (MIT); the WebGPU feature adds Dawn (BSD-3-Clause).

## Only in `ctts-lab` (not shipped), for the comparison

Piper voices (MIT repository; per-voice data licences in their model cards),
KittenTTS nano (Apache-2.0), Paradee (Apache-2.0), all through `espeak-rs`
(MIT bindings) which compiles **eSpeak NG (GPL-3.0)**. Nothing in `ctts` or
`ctts-local` depends on `ctts-lab`.
