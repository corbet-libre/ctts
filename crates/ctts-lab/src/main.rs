// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! ctts-lab: fetch the models, speak a text into a WAV file, render a list
//! of phrases, run the canary, print phonemes.

mod bench;
mod cands;

use ctts::{Language, SpeakOptions, Speaker};
use ctts_local::{DeviceRequest, LocalTts, Options, fetch};
use std::path::PathBuf;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn langs(args: &[String]) -> Vec<Language> {
    match arg(args, "--lang") {
        Some(l) => l.split(',').filter_map(|s| s.parse().ok()).collect(),
        None => Language::ALL.to_vec(),
    }
}

fn open(args: &[String]) -> Result<LocalTts, ctts::Error> {
    let cache = PathBuf::from(arg(args, "--cache").unwrap_or_else(|| "models/cache".into()));
    let device: DeviceRequest = arg(args, "--device")
        .unwrap_or_default()
        .parse()
        .map_err(|e| ctts::Error::Unsupported(format!("{e}")))?;
    let threads = arg(args, "--threads")
        .and_then(|t| t.parse().ok())
        .unwrap_or(4);
    LocalTts::open(
        cache,
        &langs(args),
        &Options::default().device(device).threads(threads),
    )
}

fn run() -> Result<(), ctts::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "fetch" => {
            let cache =
                PathBuf::from(arg(&args, "--cache").unwrap_or_else(|| "models/cache".into()));
            fetch::fetch(&cache, &langs(&args))?;
            for l in langs(&args) {
                println!(
                    "{l}: {:.1} MiB on disk",
                    fetch::pack_bytes(l) as f64 / 1048576.0
                );
            }
        }
        "speak" => {
            let tts = open(&args)?;
            let lang: Language = arg(&args, "--lang")
                .unwrap_or("en".into())
                .parse()
                .map_err(|e| ctts::Error::Unsupported(format!("{e}")))?;
            let mut o = SpeakOptions::default().language(lang);
            if let Some(v) = arg(&args, "--voice") {
                o = o.voice(v);
            }
            if let Some(s) = arg(&args, "--speed").and_then(|s| s.parse().ok()) {
                o = o.speed(s);
            }
            let text =
                arg(&args, "--text").ok_or_else(|| ctts::Error::Unsupported("--text".into()))?;
            let rate: u32 = arg(&args, "--rate")
                .and_then(|r| r.parse().ok())
                .unwrap_or(24_000);
            let speaker = Speaker::new(tts);
            let audio = speaker.speak(&text, &o)?.resampled(rate);
            audio.save_wav(arg(&args, "--out").unwrap_or("out.wav".into()))?;
            println!("{:.2} s at {} Hz", audio.seconds(), audio.sample_rate);
        }
        "phrases" => {
            // --in FILE: one phrase per line, `lang<TAB>voice<TAB>name<TAB>text`; or
            // `lang<TAB>text` (voice default, name from the text).
            let tts = open(&args)?;
            let speaker = Speaker::new(tts);
            let rate: u32 = arg(&args, "--rate")
                .and_then(|r| r.parse().ok())
                .unwrap_or(16_000);
            let dir = PathBuf::from(arg(&args, "--outdir").unwrap_or("out/phrases".into()));
            std::fs::create_dir_all(&dir)?;
            let input = std::fs::read_to_string(
                arg(&args, "--in").ok_or_else(|| ctts::Error::Unsupported("--in".into()))?,
            )?;
            for (n, line) in input
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .enumerate()
            {
                let f: Vec<&str> = line.split('\t').collect();
                let (lang, voice, text) = match f.len() {
                    2 => (f[0], None, f[1]),
                    3 => (f[0], Some(f[1]), f[2]),
                    _ => continue,
                };
                let lang: Language = lang
                    .parse()
                    .map_err(|e| ctts::Error::Unsupported(format!("{e}")))?;
                let mut o = SpeakOptions::default().language(lang);
                if let Some(v) = voice.filter(|v| !v.is_empty()) {
                    o = o.voice(v);
                }
                let slug: String = text
                    .to_lowercase()
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else { '_' })
                    .collect();
                let name = format!("{n:03}_{lang}_{}.wav", slug.trim_matches('_'));
                let audio = speaker.speak(text, &o)?.resampled(rate);
                audio.save_wav(dir.join(&name))?;
                println!("{name}\t{:.2} s", audio.seconds());
            }
        }
        "phonemes" => {
            let tts = open(&args)?;
            let lang: Language = arg(&args, "--lang")
                .unwrap_or("en".into())
                .parse()
                .map_err(|e| ctts::Error::Unsupported(format!("{e}")))?;
            let text = arg(&args, "--text").unwrap_or_default();
            let spoken = ctts::normalize::normalize(&text, lang);
            let p = tts.phonemes(lang, &spoken)?;
            println!(
                "{spoken}\n{}\nunknown: {:?}",
                p.symbols.join(" "),
                p.unknown
            );
        }
        "bench" => {
            let id = arg(&args, "--cand").unwrap_or_default();
            let models = PathBuf::from(arg(&args, "--models").unwrap_or("models".into()));
            let out = bench::out_dir(arg(&args, "--out"));
            let threads = arg(&args, "--threads")
                .and_then(|t| t.parse().ok())
                .unwrap_or(4);
            let device: DeviceRequest = arg(&args, "--device")
                .unwrap_or_default()
                .parse()
                .map_err(|e| ctts::Error::Unsupported(format!("{e}")))?;
            println!("{}", bench::child(&id, &models, &out, threads, device)?);
        }
        "compare" => {
            let models = PathBuf::from(arg(&args, "--models").unwrap_or("models".into()));
            let out = bench::out_dir(arg(&args, "--out"));
            let threads = arg(&args, "--threads")
                .and_then(|t| t.parse().ok())
                .unwrap_or(4);
            let only = arg(&args, "--only").map(|o| o.split(',').map(String::from).collect());
            bench::compare(&models, &out, threads, only)?;
        }
        "page" => bench::page_only(&bench::out_dir(arg(&args, "--out")))?,
        "frames" => {
            // Frame durations of every line of --in (`lang<TAB>voice-index<TAB>text`), one
            // line of output each: `lang voice total-frames per-token-sum-hash`.
            let tts = open(&args)?;
            let input = std::fs::read_to_string(
                arg(&args, "--in").ok_or_else(|| ctts::Error::Unsupported("--in".into()))?,
            )?;
            for line in input
                .lines()
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
            {
                let f: Vec<&str> = line.split('\t').collect();
                if f.len() != 3 {
                    continue;
                }
                let lang: Language = f[0]
                    .parse()
                    .map_err(|e| ctts::Error::Unsupported(format!("{e}")))?;
                let spoken = ctts::normalize::normalize(f[2], lang);
                let spoken = ctts::split::ensure_terminal(&spoken);
                let d = tts.frames(lang, f[1].parse().unwrap_or(0), &spoken)?;
                let list: Vec<String> = d.iter().map(|x| x.to_string()).collect();
                println!(
                    "{}\t{}\t{}\t{}",
                    f[0],
                    f[1],
                    d.iter().sum::<i64>(),
                    list.join(",")
                );
            }
        }
        "selection" => {
            let tts = open(&args)?;
            for l in langs(&args) {
                println!(
                    "{l}: {}",
                    tts.selection(l).map(|s| s.why()).unwrap_or_default()
                );
            }
        }
        _ => println!(
            "ctts-lab fetch|speak|phrases|phonemes|selection [--cache DIR] [--lang en,de] [--device auto|cpu|webgpu] [--threads N]\n  speak --lang en --voice en-f2 --text T --out F.wav [--rate 16000] [--speed 1.0]\n  phrases --in FILE --outdir DIR [--rate 16000]   (lines: lang<TAB>text or lang<TAB>voice<TAB>text)"
        ),
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
