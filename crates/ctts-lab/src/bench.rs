// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! The comparison: the same six texts through every candidate, with speed,
//! memory and mechanical checks of the audio, and the listening page.

use crate::cands::{Kitten, Paradee, Piper};
use ctts::{Audio, Language, SpeakOptions, Speaker, Synthesizer};
use ctts_local::{DeviceRequest, LocalTts, Options};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// (key, what it is, English text, German text)
pub const TEXTS: [(&str, &str, &str, &str); 6] = [
    (
        "plain",
        "plain sentence",
        "The meeting starts in the conference room on the second floor.",
        "Die Besprechung beginnt im Konferenzraum im zweiten Stock.",
    ),
    (
        "title",
        "slide title with a number and a percentage",
        "Q3 revenue grew 25% to $4.2 million",
        "Umsatz im 3. Quartal um 25 % auf 4,2 Mio. Euro gestiegen",
    ),
    (
        "abbr",
        "abbreviation and a date",
        "Dr. Smith will present the results on March 14, 2026, at 3:30 p.m.",
        "Dr. Meier stellt die Ergebnisse am 14. März 2026 um 15:30 Uhr vor, z. B. im Saal 2.",
    ),
    (
        "paragraph",
        "paragraph of about sixty words",
        "Our team spent the last year rebuilding the product from the ground up. We replaced the old database, rewrote the search, and cut the average page load from four seconds to under one. Customers noticed straight away: support requests fell by a third, and the number of active users has doubled since the spring. Next, we want to make the whole thing work offline.",
        "Unser Team hat im vergangenen Jahr das Produkt von Grund auf neu gebaut. Wir haben die alte Datenbank ersetzt, die Suche neu geschrieben und die durchschnittliche Ladezeit von vier Sekunden auf unter eine Sekunde gesenkt. Die Kunden haben es sofort gemerkt: Die Anfragen beim Support sind um ein Drittel gesunken, und die Zahl der aktiven Nutzer hat sich seit dem Frühjahr verdoppelt. Als Nächstes soll alles auch ohne Internet funktionieren.",
    ),
    (
        "question",
        "question",
        "Did you really think the new design would ship before the end of the year?",
        "Hast du wirklich geglaubt, dass das neue Design noch vor Jahresende fertig wird?",
    ),
    (
        "list",
        "list of three short items",
        "Lower cost\nHigher quality\nShorter waiting time",
        "Geringere Kosten\nHöhere Qualität\nKürzere Wartezeit",
    ),
];

pub struct Meta {
    pub id: &'static str,
    pub language: Language,
    pub name: &'static str,
    pub voice: &'static str,
    pub size_mib: f64,
    pub licence: &'static str,
    pub needs_espeak: bool,
    pub note: &'static str,
}

pub const CANDIDATES: &[Meta] = &[
    Meta {
        id: "tv-en-f2",
        language: Language::En,
        name: "tiny-voca (ctts-local)",
        voice: "F2, female",
        size_mib: 25.4,
        licence: "Apache-2.0 weights and code; lexicon from CMUdict",
        needs_espeak: false,
        note: "4.5 M parameters; on disk: model 20.4 + dictionary 3.3 + letter-to-sound 1.8 MiB",
    },
    Meta {
        id: "tv-en-m2",
        language: Language::En,
        name: "tiny-voca (ctts-local)",
        voice: "M2, male",
        size_mib: 25.4,
        licence: "Apache-2.0 weights and code; lexicon from CMUdict",
        needs_espeak: false,
        note: "same model, second voice",
    },
    Meta {
        id: "piper-en-joe",
        language: Language::En,
        name: "Piper medium",
        voice: "joe, male",
        size_mib: 60.3,
        licence: "MIT (repository); voice data CC0",
        needs_espeak: true,
        note: "VITS, about 22 M parameters",
    },
    Meta {
        id: "piper-en-ljspeech",
        language: Language::En,
        name: "Piper medium",
        voice: "ljspeech, female",
        size_mib: 60.6,
        licence: "MIT (repository); voice data public domain",
        needs_espeak: true,
        note: "VITS, trained from scratch on LJ Speech",
    },
    Meta {
        id: "kitten-bella",
        language: Language::En,
        name: "KittenTTS nano 0.8 int8",
        voice: "Bella, female",
        size_mib: 26.3,
        licence: "Apache-2.0",
        needs_espeak: true,
        note: "StyleTTS 2 family, 15 M parameters; model 23.2 + voices 3.1 MiB (8 voices)",
    },
    Meta {
        id: "kitten-jasper",
        language: Language::En,
        name: "KittenTTS nano 0.8 int8",
        voice: "Jasper, male",
        size_mib: 26.3,
        licence: "Apache-2.0",
        needs_espeak: true,
        note: "same model, second voice",
    },
    Meta {
        id: "paradee-heart",
        language: Language::En,
        name: "Paradee 8M v1.2 int8",
        voice: "af_heart, female",
        size_mib: 8.1,
        licence: "Apache-2.0",
        needs_espeak: true,
        note: "Kokoro-82M distilled to 7.9 M parameters; phonemes here from eSpeak, the reference uses misaki",
    },
    Meta {
        id: "paradee-puck",
        language: Language::En,
        name: "Paradee 8M v1.2 int8",
        voice: "am_puck, male",
        size_mib: 8.1,
        licence: "Apache-2.0",
        needs_espeak: true,
        note: "same model, second voice",
    },
    Meta {
        id: "tv-de-f2",
        language: Language::De,
        name: "apptor-tiny-tts (ctts-local)",
        voice: "F2, female",
        size_mib: 32.2,
        licence: "Apache-2.0 weights, code and letter-to-sound; eSpeak only used to label the training data",
        needs_espeak: false,
        note: "4.5 M parameters; on disk: model 20.4 + letter-to-sound 11.8 MiB",
    },
    Meta {
        id: "tv-de-m2",
        language: Language::De,
        name: "apptor-tiny-tts (ctts-local)",
        voice: "M2, male",
        size_mib: 32.2,
        licence: "Apache-2.0 weights, code and letter-to-sound",
        needs_espeak: false,
        note: "same model, second voice",
    },
    Meta {
        id: "piper-de-thorsten",
        language: Language::De,
        name: "Piper medium",
        voice: "thorsten, male",
        size_mib: 60.3,
        licence: "MIT (repository); voice data CC0",
        needs_espeak: true,
        note: "VITS, about 22 M parameters",
    },
];

fn lang_name(l: Language) -> &'static str {
    match l {
        Language::En => "English",
        Language::De => "German",
    }
}

pub fn meta(id: &str) -> Option<&'static Meta> {
    CANDIDATES.iter().find(|m| m.id == id)
}

fn build(
    id: &str,
    models: &Path,
    threads: usize,
    device: DeviceRequest,
) -> ctts::Result<Box<dyn Synthesizer>> {
    let cache = models.join("cache");
    let opt = Options::default().device(device).threads(threads);
    let p = |rel: &str| models.join(rel);
    Ok(match id {
        "tv-en-f2" | "tv-en-m2" => Box::new(LocalTts::open(cache, &[Language::En], &opt)?),
        "tv-de-f2" | "tv-de-m2" => Box::new(LocalTts::open(cache, &[Language::De], &opt)?),
        "piper-en-joe" => Box::new(Piper::open(
            &p("piper/en_US-joe-medium.onnx"),
            Language::En,
            "joe",
            "male",
            threads,
        )?),
        "piper-en-ljspeech" => Box::new(Piper::open(
            &p("piper/en_US-ljspeech-medium.onnx"),
            Language::En,
            "ljspeech",
            "female",
            threads,
        )?),
        "piper-de-thorsten" => Box::new(Piper::open(
            &p("piper/de_DE-thorsten-medium.onnx"),
            Language::De,
            "thorsten",
            "male",
            threads,
        )?),
        "kitten-bella" => Box::new(Kitten::open(
            &p("kitten"),
            "Bella",
            "bella",
            "female",
            threads,
        )?),
        "kitten-jasper" => Box::new(Kitten::open(
            &p("kitten"),
            "Jasper",
            "jasper",
            "male",
            threads,
        )?),
        "paradee-heart" => Box::new(Paradee::open(&p("paradee"), "af_heart", "female", threads)?),
        "paradee-puck" => Box::new(Paradee::open(&p("paradee"), "am_puck", "male", threads)?),
        _ => return Err(ctts::Error::Unsupported(format!("candidate {id}"))),
    })
}

fn voice_for(id: &str) -> Option<&'static str> {
    Some(match id {
        "tv-en-f2" => "en-f2",
        "tv-en-m2" => "en-m2",
        "tv-de-f2" => "de-f2",
        "tv-de-m2" => "de-m2",
        _ => return None,
    })
}

fn peak_rss_mib() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        })
        .map(|kb| kb / 1024.0)
        .unwrap_or(0.0)
}

/// Mechanical checks of one chunk of audio. The thresholds are stated in the
/// listening page.
pub fn analyse(a: &Audio, spoken_chars: usize) -> Value {
    let sr = a.sample_rate as usize;
    let x = &a.samples;
    let frame = (sr / 100).max(1); // 10 ms
    let rms: Vec<f32> = x
        .chunks(frame)
        .map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt())
        .collect();
    let thr = 0.003f32; // about -50 dBFS
    let first = rms.iter().position(|&r| r > thr).unwrap_or(rms.len());
    let last = rms
        .iter()
        .rposition(|&r| r > thr)
        .map(|i| i + 1)
        .unwrap_or(0);
    let lead_ms = first * 10;
    let trail_ms = (rms.len() - last.min(rms.len())) * 10;
    let mut longest = 0usize;
    let mut run = 0usize;
    if last > first {
        for &r in &rms[first..last] {
            if r <= thr {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
    }
    let mut voiced: Vec<f32> = rms.iter().copied().filter(|&r| r > thr).collect();
    voiced.sort_by(|a, b| a.total_cmp(b));
    let median = voiced.get(voiced.len() / 2).copied().unwrap_or(0.0);
    // Cut-off: the last 20 ms are still loud, or the last sample is far from zero.
    let tail = &x[x.len().saturating_sub(sr / 50)..];
    let tail_rms = (tail.iter().map(|s| s * s).sum::<f32>() / tail.len().max(1) as f32).sqrt();
    let abrupt = !x.is_empty() && (tail_rms > 0.35 * median || x[x.len() - 1].abs() > 0.1);
    let peak = a.peak();
    let over = x.iter().filter(|s| s.abs() > 1.0).count();
    let mut clip_runs = 0usize;
    let mut run = 0;
    for s in x {
        if s.abs() >= 0.98 {
            run += 1;
            if run == 3 {
                clip_runs += 1;
            }
        } else {
            run = 0;
        }
    }
    let nonfinite = x.iter().filter(|s| !s.is_finite()).count();
    let dc = x.iter().map(|&s| s as f64).sum::<f64>() / x.len().max(1) as f64;
    let secs = a.seconds();
    let cps = spoken_chars as f32 / secs.max(0.01);
    let mut flags: Vec<&str> = Vec::new();
    if nonfinite > 0 {
        flags.push("non-finite samples");
    }
    if over > 0 || clip_runs > 0 {
        flags.push("clipping");
    }
    if longest > 70 {
        flags.push("long silence inside");
    }
    if abrupt {
        flags.push("abrupt ending");
    }
    if lead_ms > 500 || trail_ms > 800 {
        flags.push("long lead/trail silence");
    }
    if !(5.0..=30.0).contains(&cps) {
        flags.push("odd speaking rate");
    }
    if dc.abs() > 0.02 {
        flags.push("DC offset");
    }
    json!({
        "seconds": secs, "peak": peak, "over_1": over, "clip_runs": clip_runs,
        "lead_ms": lead_ms, "trail_ms": trail_ms, "longest_inner_silence_ms": longest * 10,
        "tail_rms_ratio": if median > 0.0 { tail_rms / median } else { 0.0 },
        "chars_per_second": cps, "dc": dc, "flags": flags,
    })
}

/// Bring the audio to a common loudness for the listening page (RMS of the
/// speech frames 0.08, peak at most 0.95), so that a louder candidate does not
/// sound better for that reason alone. Checks run on the unleveled audio.
fn level(a: &mut Audio) {
    let loud: Vec<f32> = a
        .samples
        .iter()
        .copied()
        .filter(|s| s.abs() > 0.003)
        .collect();
    if loud.is_empty() {
        return;
    }
    let rms = (loud.iter().map(|s| s * s).sum::<f32>() / loud.len() as f32).sqrt();
    let k = 0.08 / rms;
    a.samples.iter_mut().for_each(|s| *s *= k);
    a.limit_peak(0.95);
}

/// Child process: one candidate, all six texts of its language.
pub fn child(
    id: &str,
    models: &Path,
    out: &Path,
    threads: usize,
    device: DeviceRequest,
) -> ctts::Result<Value> {
    let m = meta(id).ok_or_else(|| ctts::Error::Unsupported(id.into()))?;
    let t0 = Instant::now();
    let synth = build(id, models, threads, device)?;
    let speaker = Speaker::from_boxed(synth);
    let load_s = t0.elapsed().as_secs_f64();
    let mut opts = SpeakOptions::default().language(m.language);
    if let Some(v) = voice_for(id) {
        opts = opts.voice(v);
    }
    // Warm-up on a short text, not counted.
    let _ = speaker.speak(
        if m.language == Language::En {
            "Warm up."
        } else {
            "Aufwärmen."
        },
        &opts,
    )?;
    let dir = out.join("audio").join(id);
    std::fs::create_dir_all(&dir)?;
    let mut rows = Vec::new();
    let (mut total_audio, mut total_wall) = (0.0f64, 0.0f64);
    for (key, _what, en, de) in TEXTS {
        let text = if m.language == Language::En { en } else { de };
        let t = Instant::now();
        let mut chunks = Vec::new();
        for c in speaker.stream(text, &opts) {
            chunks.push(c?);
        }
        let wall = t.elapsed().as_secs_f64();
        let sr = speaker.sample_rate();
        let mut all = Audio::new(Vec::new(), sr);
        let mut gap = 0.0;
        let mut per_chunk = Vec::new();
        for c in &chunks {
            all.append(&c.audio, gap);
            gap = c.pause_after;
            per_chunk.push(analyse(&c.audio, c.spoken.chars().count()));
        }
        let mut shown = all.clone();
        level(&mut shown);
        shown.save_wav(dir.join(format!("{key}.wav")))?;
        total_audio += all.seconds() as f64;
        total_wall += wall;
        let flags: Vec<String> = per_chunk
            .iter()
            .flat_map(|v| v["flags"].as_array().cloned().unwrap_or_default())
            .filter_map(|f| f.as_str().map(String::from))
            .collect();
        rows.push(json!({
            "key": key, "seconds": all.seconds(), "wall": wall, "rtf": all.seconds() as f64 / wall,
            "chunks": chunks.len(), "spoken": chunks.iter().map(|c| c.spoken.clone()).collect::<Vec<_>>(),
            "whole": analyse(&all, chunks.iter().map(|c| c.spoken.chars().count()).sum()),
            "per_chunk": per_chunk, "flags": flags,
        }));
    }
    Ok(json!({
        "id": id, "load_s": load_s, "peak_rss_mib": peak_rss_mib(), "threads": threads,
        "device": format!("{device}"), "audio_s": total_audio, "wall_s": total_wall,
        "rtf": total_audio / total_wall, "texts": rows,
    }))
}

/// Parent: run every candidate in its own process, write results.json and the page.
pub fn compare(
    models: &Path,
    out: &Path,
    threads: usize,
    only: Option<Vec<String>>,
) -> ctts::Result<()> {
    let exe = std::env::current_exe()?;
    std::fs::create_dir_all(out)?;
    let mut results = Vec::new();
    for m in CANDIDATES {
        if only.as_ref().is_some_and(|o| !o.iter().any(|x| x == m.id)) {
            continue;
        }
        eprintln!("== {}", m.id);
        let o = std::process::Command::new(&exe)
            .args(["bench", "--cand", m.id, "--models"])
            .arg(models)
            .arg("--out")
            .arg(out)
            .args(["--threads", &threads.to_string()])
            .env("PIPER_ESPEAKNG_DATA_DIRECTORY", models.join("espeak"))
            .output()?;
        if !o.status.success() {
            eprintln!("{} failed: {}", m.id, String::from_utf8_lossy(&o.stderr));
            continue;
        }
        let line = String::from_utf8_lossy(&o.stdout);
        if let Ok(v) = serde_json::from_str::<Value>(line.lines().last().unwrap_or("")) {
            results.push(v);
        }
    }
    std::fs::write(
        out.join("results.json"),
        serde_json::to_string_pretty(&results).unwrap_or_default(),
    )?;
    write_page(out, &results)?;
    Ok(())
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Regenerate the page from an existing results.json.
pub fn page_only(out: &Path) -> ctts::Result<()> {
    let v: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(out.join("results.json"))?)
        .map_err(|e| ctts::Error::Backend(e.to_string()))?;
    write_page(out, &v)
}

fn write_page(out: &Path, results: &[Value]) -> ctts::Result<()> {
    let mut h = String::new();
    h.push_str(r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>ctts listening page</title><style>
:root{--bg:#fafaf7;--fg:#1c1c1a;--mute:#66665f;--line:#d8d8d0;--warn:#a4430a;--ok:#2f6b2f;--card:#fff}
@media (prefers-color-scheme:dark){:root{--bg:#161614;--fg:#ececE6;--mute:#9a9a90;--line:#3a3a35;--warn:#e8915a;--ok:#7fc27f;--card:#1f1f1c}}
body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 system-ui,sans-serif;padding:16px}
main{max-width:1500px;margin:0 auto}h1{font-size:1.5rem}h2{margin-top:2.2rem;font-size:1.2rem}
table{border-collapse:collapse;width:100%;background:var(--card)}th,td{border:1px solid var(--line);padding:6px 8px;vertical-align:top;font-size:13px}
th{text-align:left;background:var(--bg)}td.t{min-width:170px;max-width:240px}audio{width:210px;height:34px;display:block}
.m{color:var(--mute);font-size:12px}.w{color:var(--warn)}.ok{color:var(--ok)}.scroll{overflow-x:auto}
code{font-size:12px}ul{margin:.3rem 0 .3rem 1.2rem;padding:0}
</style></head><body><main><h1>ctts: which voice sounds right</h1>
<p>Same six texts through every candidate that fits the 64 MiB bar, on the CPU with 4 threads (a 32-core workstation limited to 4 threads, shared with other jobs). Every candidate gets the same text normalisation, sentence splitting and pauses from ctts, so differences you hear are the voices and their pronunciation. Press play in any cell; nothing loads until you do. All files are brought to the same loudness (the checks below ran on the raw output).</p>
<p class="m">Under each name: size on disk (everything needed to speak that language), licence, speed (seconds of audio per second of compute, all six texts, CPU 4 threads, front end included), peak memory of the process, and the mechanical checks. Checks are on the waveform only (nobody listened): <b>clipping</b> = samples beyond full scale or 3+ consecutive samples at 0.98+; <b>long silence inside</b> = more than 0.7 s below -50 dBFS inside one sentence; <b>abrupt ending</b> = the last 20 ms of a sentence are still loud (above 35 % of the median speech level) or end far from zero; <b>odd speaking rate</b> = outside 5 to 30 characters per second; <b>long lead/trail silence</b> = over 0.5 s at the start or 0.8 s at the end. A flag is a reason to listen closely, not a verdict.</p>
"#);
    for lang in [Language::En, Language::De] {
        let cols: Vec<(&Meta, &Value)> = CANDIDATES
            .iter()
            .filter(|m| m.language == lang)
            .filter_map(|m| results.iter().find(|r| r["id"] == m.id).map(|r| (m, r)))
            .collect();
        if cols.is_empty() {
            continue;
        }
        h.push_str(&format!(
            "<h2>{}</h2><div class=\"scroll\"><table><tr><th>text</th>",
            lang_name(lang)
        ));
        for (m, r) in &cols {
            h.push_str(&format!(
                "<th><b>{}</b><br>{}<br><span class=\"m\">{:.1} MiB &middot; {}<br>{:.0}x real time &middot; {:.0} MiB peak &middot; load {:.2} s<br>{}{}</span></th>",
                esc(m.name), esc(m.voice), m.size_mib, esc(m.licence),
                r["rtf"].as_f64().unwrap_or(0.0), r["peak_rss_mib"].as_f64().unwrap_or(0.0), r["load_s"].as_f64().unwrap_or(0.0),
                esc(m.note),
                if m.needs_espeak { "<br><span class=\"w\">needs eSpeak NG (GPL-3.0) at run time</span>" } else { "<br><span class=\"ok\">no eSpeak, no copyleft component</span>" },
            ));
        }
        h.push_str("</tr>");
        for (key, what, en, de) in TEXTS {
            let text = if lang == Language::En { en } else { de };
            h.push_str(&format!(
                "<tr><td class=\"t\"><b>{}</b><br>{}</td>",
                esc(what),
                esc(&text.replace('\n', " / "))
            ));
            for (m, r) in &cols {
                let row = r["texts"]
                    .as_array()
                    .and_then(|a| a.iter().find(|t| t["key"] == key));
                let (secs, rtf, flags) = row
                    .map(|t| {
                        let mut f: Vec<String> = t["flags"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.as_str().map(String::from))
                                    .collect()
                            })
                            .unwrap_or_default();
                        f.sort();
                        f.dedup();
                        (
                            t["seconds"].as_f64().unwrap_or(0.0),
                            t["rtf"].as_f64().unwrap_or(0.0),
                            f,
                        )
                    })
                    .unwrap_or((0.0, 0.0, vec![]));
                h.push_str(&format!(
                    "<td><audio controls preload=\"none\" src=\"audio/{}/{key}.wav\"></audio><span class=\"m\">{secs:.1} s &middot; {rtf:.0}x</span> {}</td>",
                    m.id,
                    if flags.is_empty() { "<span class=\"ok m\">no flags</span>".to_string() } else { format!("<span class=\"w m\">{}</span>", esc(&flags.join(", "))) },
                ));
            }
            h.push_str("</tr>");
        }
        h.push_str("</table></div>");
    }
    h.push_str(r#"<h2>What is not here</h2><ul>
<li>Kokoro-82M is the best-sounding small model but its smallest useful file is 82 MiB (int8 with fp16) and it has no German voice; Chatterbox is far above the bar. Both run on the owner's GPU platform already.</li>
<li>Kyutai Pocket TTS speaks German, but its smallest German model is 208 MiB (the 100 M parameter flow model), and its weights are CC BY 4.0 with a gated download. Only its English 2M and 7M variants (45 and 63 MiB) are under the bar.</li>
<li>phonon-40m (German) is CC BY-NC 4.0, which rules it out; phonon-31m-en is 61.5 MiB (q8, GGUF, not ONNX) and English only.</li>
<li>Supertonic 2/3 (OpenRAIL-M, 251 MiB) and BlueTTS (size not published) were not measured.</li>
</ul><p class="m">Generated by <code>ctts-lab compare</code>; raw numbers in <code>results.json</code> next to this page.</p></main></body></html>"#);
    std::fs::write(out.join("index.html"), h)?;
    Ok(())
}

pub fn out_dir(args_out: Option<String>) -> PathBuf {
    PathBuf::from(args_out.unwrap_or_else(|| "out/listen".into()))
}
