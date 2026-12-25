use std::process::Command;

fn main() {
    build_capture_helper();
    tauri_build::build()
}

/// Compile l'assistant Swift à l'emplacement attendu par Tauri pour un binaire associé.
fn build_capture_helper() {
    println!("cargo:rerun-if-changed=swift/capture.swift");
    let target = std::env::var("TARGET").expect("TARGET absent");
    std::fs::create_dir_all("binaries").expect("dossier binaries");
    let status = Command::new("xcrun")
        .args([
            "--sdk",
            "macosx",
            "swiftc",
            "-parse-as-library",
            "-O",
            "-suppress-warnings",
        ])
        .args([
            "-target",
            "arm64-apple-macos15.0",
            "swift/capture.swift",
            "-o",
        ])
        .arg(format!("binaries/capture-helper-{target}"))
        .status()
        .expect("xcrun introuvable");
    assert!(
        status.success(),
        "compilation de l'assistant de capture échouée"
    );
}
