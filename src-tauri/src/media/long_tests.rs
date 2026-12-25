//! Charge d'un long cours, sur une vidéo fournie par `PCS_LONG_VIDEO`.
//! `cargo test --release --manifest-path src-tauri/Cargo.toml -- --ignored long_course --nocapture`
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

use super::{duration_ms, edit, find_tool, subtitles, timeline, transcribe};
use crate::claude;

#[test]
#[ignore]
fn long_course_goes_through_the_whole_chain() {
    let video = PathBuf::from(std::env::var("PCS_LONG_VIDEO").expect("PCS_LONG_VIDEO"));
    let model = PathBuf::from(std::env::var("HOME").unwrap())
        .join("Library/Application Support/local.personalcoursestudio/models/ggml-base.bin");
    let base = std::env::temp_dir().join(format!("pcs-long-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let duration = duration_ms(&video).unwrap() as f64 / 1000.0;
    let step =
        |name: &str, since: Instant| println!("{name} : {:.0} s", since.elapsed().as_secs_f64());

    let t = Instant::now();
    let peaks = timeline::peaks(&video, duration).unwrap();
    timeline::filmstrip(&video, duration, &base).unwrap();
    step("ligne de temps", t);

    let t = Instant::now();
    transcribe::transcribe(&video, &model, &base, |_| {}).unwrap();
    let lines = transcribe::load(&base).unwrap().unwrap().segments;
    step("transcription", t);

    let t = Instant::now();
    let silences = claude::silences(&video);
    let prompt = claude::prompt("Long", "", duration, &lines, &silences);
    step("silences", t);

    // Une coupe de 3 s par minute.
    let cuts: Vec<(f64, f64)> = (1..(duration / 60.0) as u32)
        .map(|m| (f64::from(m) * 60.0, f64::from(m) * 60.0 + 3.0))
        .collect();
    let kept = edit::kept_ranges(duration, &cuts).unwrap();
    let cues = subtitles::cues(&lines, &kept);
    let strip = base.join("0.png");
    assert!(Command::new(find_tool("ffmpeg").unwrap())
        .args([
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "color=black@0.0:s=1728x160,format=rgba"
        ])
        .args(["-frames:v", "1"])
        .arg(&strip)
        .status()
        .unwrap()
        .success());
    for i in 1..=cues.len() {
        std::fs::copy(&strip, base.join(format!("{i}.png"))).unwrap();
    }
    let list = base.join("list.txt");
    std::fs::write(&list, subtitles::concat_list(&cues)).unwrap();
    let overlays = (0..10)
        .map(|i| edit::Overlay {
            image: strip.clone(),
            start: f64::from(i) * 100.0,
            end: f64::from(i) * 100.0 + 4.0,
        })
        .collect();
    // Un visuel toutes les cinq minutes.
    let inserts = (0..7)
        .map(|i| edit::Insert {
            image: strip.clone(),
            start: f64::from(i) * 250.0 + 5.0,
            end: f64::from(i) * 250.0 + 15.0,
            centre: (0.5, 0.4),
            fade_in: true,
            fade_out: true,
            zoom: true,
        })
        .collect();
    let options = edit::Options {
        inserts,
        transitions: Vec::new(),
        overlays,
        subtitles: edit::Subtitles::Burned(list),
        quality: edit::Quality::Source,
        look: Default::default(),
        strong: Vec::new(),
    };
    let t = Instant::now();
    let target = base.join("export.mp4");
    edit::render(&video, &kept, &options, &target, |_| {}).unwrap();
    step("export", t);

    let expected: f64 = kept.iter().map(|(a, b)| b - a).sum();
    let got = duration_ms(&target).unwrap() as f64 / 1000.0;
    println!(
        "durée {duration:.0} s, {} pics, {} phrases, {} sous-titres, {} coupes, texte Claude {} Ko, export {got:.1} s (attendu {expected:.1})",
        peaks.len(), lines.len(), cues.len(), cuts.len(), prompt.len() / 1024
    );
    assert!((got - expected).abs() < 1.0);
    std::fs::remove_dir_all(base).unwrap();
}
