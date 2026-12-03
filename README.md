# ctts

Text to speech on the device, on the best hardware it has. English and German,
two voices each, streamed sentence by sentence so that speech can start before a
long text is finished. No product knowledge, no cloud, no eSpeak.

Licensed under `LGPL-3.0-only WITH LGPL-3.0-linking-exception`; see `LICENSE.md`.
Third-party material and its licences: `THIRD-PARTY.md`.

| Crate | What |
|---|---|
| `ctts` | The interface: `Synthesizer` trait, `Speaker` (streaming, pauses), `Audio` (PCM, WAV, resampling), text normalisation and sentence splitting for English and German. `std` only; builds for `wasm32`. |
| `ctts-local` | The voices: the tiny-voca family (4.5 M parameters, 24 kHz) on ONNX Runtime through the common libraries `chws` and `cnnx` (device selection with fallback, model store with checksums), own text front ends. |
| `ctts-lab` | Measurement and the listening page; not shipped. |

## Ten lines

```rust
use ctts::{Language, SpeakOptions, Speaker};
use ctts_local::{LocalTts, Options};

let tts = LocalTts::download_with("/var/cache/ctts", &[Language::En, Language::De], &Options::default())?;
println!("{}", tts.selection(Language::En).unwrap().why());           // what runs where, and why
let speaker = Speaker::new(tts);
let opts = SpeakOptions::default().language(Language::De).voice("de-m2").speed(1.1);
for chunk in speaker.stream("Der Umsatz stieg im 3. Quartal um 25 %.", &opts) {
    let chunk = chunk?;                       // one sentence: chunk.audio (mono f32, 24 kHz), chunk.text,
    play(&chunk.audio, chunk.pause_after);    // chunk.spoken (the normalised words), chunk.pause_after (s)
}
speaker.speak("Hello.", &SpeakOptions::default())?.save_wav("hello.wav")?;   // or all at once
```

`Audio::resampled(16_000)` gives a 16 kHz copy (the speech to text side wants
that); `Audio::to_wav_bytes()` and `save_wav` write 16 bit mono WAV.
Voices: `en-f2`, `en-m2`, `de-f2`, `de-m2` (`Synthesizer::voices()` lists them
with their language). `SpeakOptions::normalize(false)` skips the normalisation
for text that is already spoken-form.

## What it reads sensibly

Numbers (cardinals to 10^15, decimals, thousands separators in each language's
convention, years), ordinals (German ordinals follow the preposition:
"am 3. Mai" is "am dritten Mai"), percentages, currencies and magnitudes
(`$4.2M`, `4,2 Mio. Euro`), times, dates in each language's order, ranges,
fractions, units (`km/h`, `°C`, `GB`), symbols (`&`, `+`, `=`, `@`, `#3`),
abbreviations (`Dr.`, `z. B.`, `usw.`, `etc.`), well known acronyms
(spelled letter by letter or kept as words from explicit lists), versions, URLs
and e-mail addresses. All of it is tested without a model
(`cargo test -p ctts`).

## How the model is obtained

Never at build time and never implicitly. `LocalTts::download_with` (or
`ctts_local::fetch::fetch`) is an explicit call of the application: it fetches
the files missing from the cache directory from their official public source
(Hugging Face, pinned to a revision), checks size and SHA-256, renames them
into place atomically, and everything works offline afterwards.
`LocalTts::open` never touches the network.

| Pack | Files | On disk |
|---|---|---|
| English | `n4ze3m/tiny-voca`: model 20.4, dictionary 3.3, letter-to-sound 1.8 MiB | 25.4 MiB |
| German | `apptor/apptor-tiny-tts`: model 20.4, letter-to-sound 11.8 MiB (+ the word list, 8 KB, compiled in) | 32.2 MiB |
| Both | | 57.6 MiB (bar: 64) |

Build with `--no-default-features --features static-runtime` to drop the
downloader (`ureq`), or with `load-dynamic` to bring your own ONNX Runtime.
Accelerators are opt-in features (`webgpu`, `cuda`, `openvino`, ...), see
`docs/accelerators.md`.

## What it costs

Measured on the build machine (CPU, 4 threads, other jobs running): 60 to 110
times faster than real time, 130 to 180 MiB resident, 0.5 s to open a pack. The
first sentence of a text is ready after one sentence's synthesis (about 30 to
60 ms for a short one). `auto` picks the CPU: the WebGPU path works and passes
its canary but is slower for these models. Details and the comparison with
Piper, KittenTTS and Paradee: `docs/SURVEY.md`.

## Known limits

* The voices are synthetic and clear, not studio quality; the German voice can
  show a light buzz on some sentences (stated by its author). English words in
  German text are read with German sounds, except a list of common loan words.
* The English front end omits the reference's sentence level rules (weak
  forms, linking), so function words are plainer than in the reference.
* A sentence longer than the model's 512 phoneme tokens is cut at clause marks
  and spoken in pieces.
* The numbers are measured on one machine; the browser build, the NPU and the
  CUDA, DirectML, Core ML paths were not run (see `docs/accelerators.md`).

## The lab and the listening page

```
cargo build --release -p ctts-lab
target/release/ctts-lab fetch                     # models/cache
target/release/ctts-lab compare --models models   # needs the candidate models too, see docs/SURVEY.md
target/release/ctts-lab speak --lang de --voice de-f2 --text "Nächste Folie." --out folie.wav --rate 16000
target/release/ctts-lab phrases --in docs/command-phrases.tsv --outdir out/phrases --rate 16000
```

`out/listen/index.html` is plain HTML with audio files beside it: serve the
folder, nothing external is loaded.
