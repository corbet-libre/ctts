# Survey of small text-to-speech models

Date: 2026-12-03. Bar: at most 64 MiB on disk in the form the library loads
(a voice or a language pack counts), real time or faster on a laptop CPU,
English and German, a licence that allows open and closed products.

Every figure is marked **[m]** measured by us on this machine (32 cores shared
with other work, load average about 20 during the runs; ONNX Runtime 1.2x via
`ort` 2.0.0-rc.15, CPU, 4 threads) or **[s]** stated by its source (model card,
paper, repository). MiB are 2^20 bytes. "xRT" is seconds of audio per second of
compute with the text front end included.

## The table

| Candidate | Params | On disk, variant we would load | Languages (really) | Weights licence | Needs at run time (licence) | From Rust | Fits | Measured here |
|---|---|---|---|---|---|---|---|---|
| **tiny-voca** (n4ze3m) | 4.5 M [s] | model 20.4 + dictionary 3.3 + letter-to-sound 1.8 = **25.4 MiB** [m] | English; 2 voices (F2, M2), 24 kHz | Apache-2.0 [s] | dizione data: CMUdict-derived dictionary and a 0.46 M parameter GRU (Apache-2.0, CMU licence file shipped) | `ort`; front end ported to Rust by us | yes | 100 / 111 xRT (F2 / M2), 132 MiB peak, load 0.5 s |
| **apptor-tiny-tts** | 4.5 M [s] | model 20.4 + letter-to-sound 11.8 = **32.2 MiB** [m] (optional Vocos post-filter +15.9) | German only (English words read with German sounds); 2 voices, 24 kHz | Apache-2.0 [s] | its own ONNX letter-to-sound and word list (Apache-2.0); eSpeak NG was used only to label the training data | `ort`; front end ported to Rust by us | yes | 64 / 64 xRT, 177 / 143 MiB peak, load 0.5 s |
| Piper medium (VITS) | about 16 M (from the 63 MB fp32 file) | 60.3 MiB per voice [m] | one language per file: en_US, de_DE, many others | MIT for the repository [s]; each voice has its own data licence: joe CC0, ljspeech public domain, thorsten CC0, ryan and hfc_* CC BY-NC-SA 4.0 [s] | **eSpeak NG phonemiser (GPL-3.0)** | `ort` + eSpeak | yes, one language at a time (two languages = 120 MiB) | 30 xRT (en joe), 28 (ljspeech), 32 (de thorsten); 275 to 312 MiB peak |
| KittenTTS nano 0.8 int8 | 15 M [s] | model 23.2 + voices 3.1 = **26.3 MiB** [m] (micro fp32 39.5, mini 74.6) | English only; 8 voices | Apache-2.0 [s] | **eSpeak NG (GPL-3.0)** | `ort` + eSpeak | yes | 17 / 15 xRT, 194 to 210 MiB peak |
| Paradee 8M v1.2 int8 | 7.9 M [s] | **8.1 MiB** [m] | English only; 4 voices (2 US, 2 UK) | Apache-2.0 [s] | misaki phonemiser (Apache-2.0, Python, not ported); we fed it eSpeak output (GPL-3.0) as kokoro-js does | `ort` + a phonemiser | yes | 68 / 69 xRT, 304 to 311 MiB peak |
| Kokoro-82M ONNX | 82 M [s] | smallest useful file (q8f16) 82.0 MiB [m] + voices 0.5 MiB each | American and British English, Spanish, French, Hindi, Italian, Japanese, Portuguese, Chinese voices; **no German** voice file in the repository [m] | Apache-2.0 [s] | eSpeak NG or misaki | `ort` | **no** (82 MiB) | not measured; already hosted on the owner's GPU platform |
| Kyutai Pocket TTS | 100 M [s] | English 2M variant 44.5, 7M 63.4; German 208.9; community ONNX int8 export: main model alone 72.8 MiB [m] | English, French, German, Italian, Portuguese, Spanish [s] | CC BY 4.0, access gated [s] | its own Mimi codec; no phonemiser | safetensors (candle) or community ONNX | German **no**; English 2M/7M yes | not measured: no ONNX or Rust route for the small English variants, gated download |
| phonon-31m-en / phonon-40m-de (Gradium) | 31 M / 40 M [s] | q8 GGUF 61.5 MiB / 71.1 MiB [m] | English / German | Apache-2.0 / **CC BY-NC 4.0** [s] | GGUF runtime (`ptts`) | not ONNX | en yes, de no (size and licence) | not measured |
| tiny-voca-de (marselnenaj) | 4.5 M [s] | 19.5 MB per voice [s] | German only | Apache-2.0 [s] | eSpeak NG (GPL-3.0) by default [s] | `ort` | yes | not measured (apptor-tiny-tts does the same without eSpeak) |
| Supertonic 2 / 3 | 99 M [s] | ONNX 251 MiB (fp32) [m] | many incl. German | OpenRAIL-M [s] | none | `ort` | no | not measured |
| BlueTTS | not stated | not stated | Hebrew, English, German, Spanish, Italian, Russian, Yiddish [s] | code MIT, weights: none stated [s] | polyg2p | `ort` | unknown | not measured |
| Inflect Micro v3 / Atom v3, mesm-tts, Paradee-derived | 0.2 to 12 M [s] | 0.6 to 46 MiB [m] | English only | Apache-2.0 [s] | python front ends | PyTorch or custom | size yes, German no | not measured |

Not examined because they fail the bar by size or language on their model
cards: Chatterbox (far above the bar, hosted on the owner's GPU platform),
Parler-TTS multilingual, F5-TTS German ONNX, MOSS-TTS-Nano, KaniTTS, NeuTTS.

## One paragraph per candidate

**tiny-voca (English)** is a FastSpeech 2 style model: a four block
transformer encoder reads phonemes, a duration predictor and two frame level
transformers predict pitch, voicing and energy, and a source-filter
synthesiser (a pulse train and noise shaped by a predicted cepstral filter,
25 862 parameters) produces the waveform, so there is no separate neural
vocoder. It was trained on 17.6 hours of speech generated by Qwen3-TTS (two
designed voices, no real speaker). The model card ranks it fifth of 45 on the
Open TTS leaderboard by word error rate (0.74 %, UTMOS 4.43, 20 Nov 2026
snapshot, **[s]**). It takes phoneme ids and a stress value per phoneme, a
voice, a speed and two pitch controls, and returns the waveform and the
frame durations. The weak point is the text front end, which is a Python
package (`dizione`); we ported its dictionary lookup and its unknown-word
network to Rust and left out its sentence level rules (weak forms, linking),
so unknown words and function words are read more plainly than the reference.

**apptor-tiny-tts (German)** is the same architecture retrained from scratch
for German on 12 hours of Qwen3-TTS speech, with two voices. Its German
letter-to-sound is a 12 MB convolution plus bidirectional GRU network
(ONNX) that reproduces eSpeak's German readings (98 % of held-out words
**[s]**) without eSpeak at run time, plus a hand written list of about 200
names and English loan words. The model card states 5.0 % word error rate and
a light buzz on some sentences, which a 15.9 MiB Vocos post-filter reduces at
a cost in speed; we did not include the post-filter. English words are read
with German sounds. The two models are one code path in ctts-local: same
inputs, same outputs, different inventory of 67 against 76 symbols.

**Piper medium** is the established VITS family. Its voices sound natural
for their size but each is a 60 MiB file for one voice in one language, so
English plus German is 120 MiB, over the bar as a pair. The run-time
dependency on eSpeak NG (GPL-3.0) is the finding that matters: a library that
links it is not an LGPL library with a permissive voice any more, and calling
`espeak-ng` as a separate process leaves the application with a GPL tool to
ship. Per-voice data licences differ, some are non-commercial.

**KittenTTS nano 0.8** is a StyleTTS 2 derived model with eight voices in a
3.1 MiB file of style vectors indexed by text length. Measured here: 15 to
17 times real time, a lead silence of 0.4 to 0.8 s, a DC offset of 0.03 to
0.04 in every sentence and, for one voice, abrupt endings on four of eleven
sentences; it is English only and needs eSpeak.

**Paradee 8M** distils Kokoro-82M into 7.9 M parameters in one 8.1 MiB int8
file with four voices. It is the smallest and, after tiny-voca, the fastest
here. Its phoneme inventory is Kokoro's (misaki), which has no Rust port; we
fed it eSpeak IPA as kokoro-js does, which the card says mispronounces some
vowels in British words. English only.

**Not under the bar.** Kokoro-82M (82 MiB, no German voice), Pocket TTS German
(209 MiB, CC BY 4.0, gated), phonon-40m-de (CC BY-NC) and Supertonic (251 MiB)
all fail one of size, language or licence. The Pocket TTS English 2M and 7M
variants (44.5 and 63.4 MiB) are under the bar but English only, and have no
ONNX export we could verify.

## Measured: speed, memory, load (CPU, 4 threads)

From `out/listen/results.json`, all six texts of the listening page (about 40
to 74 s of audio per candidate), one process per candidate, a warm-up
sentence not counted:

| Candidate | xRT | peak RSS MiB | load s | audio s |
|---|---|---|---|---|
| tiny-voca en F2 | 100 | 132 | 0.51 | 42 |
| tiny-voca en M2 | 111 | 131 | 0.48 | 38 |
| Piper en joe | 30 | 275 | 0.97 | 43 |
| Piper en ljspeech | 28 | 275 | 1.28 | 43 |
| KittenTTS Bella | 17 | 210 | 0.42 | 74 |
| KittenTTS Jasper | 15 | 194 | 0.36 | 50 |
| Paradee af_heart | 68 | 304 | 0.38 | 50 |
| Paradee am_puck | 69 | 311 | 0.39 | 50 |
| apptor de F2 | 64 | 177 | 0.46 | 53 |
| apptor de M2 | 64 | 143 | 0.47 | 45 |
| Piper de thorsten | 32 | 312 | 0.88 | 51 |

Run to run variation with other jobs on the machine is about 30 %; tiny-voca
en F2 measured 57 to 100 xRT on different runs. Threads: 1 thread 59 xRT, 4
threads 92, 8 threads 91 (en F2, loaded machine). The WebGPU path on the RX
6800 and the NPU are in [accelerators.md](accelerators.md); the finding is that
the GPU is slower than the CPU for these models.

## Measured: mechanical checks of the waveforms

Nobody listened; the checks (definitions on the listening page) ran on every
sentence of every candidate, raw model output before levelling:

* tiny-voca (both languages, all four voices), Piper (all three voices) and
  Paradee (both voices): **no flags** on any of the six texts.
* KittenTTS Bella: lead silence 0.76 to 0.82 s and a DC offset of 0.037 in
  every sentence; one sentence at an odd speaking rate (list item, 5.9
  characters per second). Jasper: DC offset in every sentence, abrupt ending
  in 4 of the sentences.
* No candidate produced non-finite samples. Tiny-voca overshoots full scale
  now and then (the card says about one sentence in twenty); the library
  scales the peak to 0.99 like the reference does.

What the checks cannot see: wrong words, odd stress, buzz. A speech-to-text
round trip with cstt would measure word errors; it was not run (cstt was not
ready).

## Licence findings

* **eSpeak NG is GPL-3.0** (confirmed on the repository). Piper, KittenTTS,
  Paradee-with-eSpeak and kokoro-js style front ends all need it at run time.
  A copyleft component that would spread to the application: reported, not
  worked around. ctts-local does not use it; the lab tool does, for the
  comparison only, and is not shipped.
* The two models ctts-local runs, their letter-to-sound models and their
  word lists are Apache-2.0 on their cards; the English dictionary derives
  from CMUdict (its licence file is in the model repository; see
  THIRD-PARTY.md). The training audio of both is synthetic.
* tiny-voca stamps an inaudible watermark into every German output and asks
  that the voices are not passed off as real people (apptor card). Not an
  obstacle, to be disclosed.
* The English model's card and `LICENSE` file say Apache-2.0; the training
  dataset is CC BY 4.0. Some forks (tiny-voca-multilingual) disagree with
  themselves between MIT and Apache-2.0; we do not use them.
