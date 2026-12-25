# Phase 0 — Faisabilité (24/12/2026)

**Statut : close.** Synchronisation labiale validée par l'utilisateur sur l'enregistrement d'essai (jugement visuel, sans mesure chiffrée).

## Objectif
Vérifier que les technologies retenues fonctionnent sur cette machine (MacBook M1, 8 Go, macOS 27.2.1).

## Résultats réels

| Vérification | Résultat |
|---|---|
| Node 26.10, Rust/Cargo 1.100.1, Swift 6.4.4, Xcode 27.3 | présents |
| FFmpeg 9.1 | présent dans `/opt/homebrew/opt/ffmpeg/bin`, absent du `PATH` ; x264, VideoToolbox, AAC |
| Capture écran (ScreenCaptureKit) | OK, 1440×900 |
| Webcam et micro (AVFoundation) | OK |
| MP4 H.264/AAC composé avec incrustation | OK, décodage complet sans erreur |
| Claude Code 2.1.358, compte Pro, `-p` avec `--json-schema`, sans clé API | OK, sortie structurée |
| Whisper.cpp 1.9.6, modèle `base`, français | OK, 7 s d'audio en 13 s (premier lancement), pic ≈ 376 Mo |
| Appel Rust vers Swift (bibliothèque statique) | OK |
| Tauri 2 | CLI 2.13.1 publiée ; compilation non testée (Phase 1) |
| React, TypeScript, Vite | non testés (Phase 1) |

## Fichiers créés
`poc/capture.swift`, `poc/Info.plist`, `poc/run.sh`, `poc/out/` (enregistrements d'essai), `models/ggml-base.bin` (141 Mo).

## Dépendances ajoutées
Aucun paquet installé. Seul le modèle Whisper a été téléchargé.

## Problèmes rencontrés
- La webcam peut livrer une première image horodatée à 0 : elle est ignorée.
- Écran immobile : la vidéo durait 19,6 s au lieu de 10. Corrigé avec `endSession` ; vérifié sur la classe d'écriture avec des images artificielles (10,000 s), pas encore sur une capture réelle.
- `xcrun` doit être appelé avec `--sdk macosx` (sans cela, le SDK est mal résolu).
- L'API d'écriture `AVAssetWriter` utilisée est dépréciée sous macOS 27 (avertissements).

## Risques restants
- Synchronisation sur un enregistrement long (dérive) : non mesurée.
- Pause/reprise : non prototypée.
- Autorisations macOS de l'application empaquetée : différentes de celles du terminal.
- Niveau du micro : crêtes à -32 puis -27 dB aux premiers essais, -13 dB au dernier.

## Recommandation
Pour la Phase 1, lancer la capture Swift comme processus natif contrôlé par Rust (option prévue dans `STACK.md` §4) : ce prototype en est déjà la base et un plantage de la capture ne fait pas tomber l'application.

## Écarts documentaires
- `PRD.md` §7 propose une palette violette, contraire à `DESSIN.md` et `TASK.md`.
- `TASK.md` cite `DESIGN.md` ; le fichier s'appelle `DESSIN.md`.
