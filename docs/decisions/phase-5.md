# Phase 5 — Composition et export MP4 (24/12/2026)

**Statut : close.** Synchronisation du MP4 validée par l'utilisateur.

## Tâches réalisées
Assemblage des segments, incrustation de la webcam (coin et taille choisis, angles arrondis),
H.264/AAC, volume normalisé (-16 LUFS), progression, miniature, vérification (durée et décodage
complet), lancement automatique après « Terminer », bouton « Créer le MP4 » pour reprendre.
Les sources ne sont jamais modifiées ; un MP4 existant n'est jamais écrasé.

## Fichiers
`src-tauri/src/media/compose.rs`, `commands/compose.rs`, `library/scan.rs`,
`src/modules/library/`, `src/modules/recording/use-capture.ts`. Aucune dépendance ajoutée.

## Tests réels
- `pnpm test` : 15/15, dont une composition complète (durée, coin, angles arrondis, segment
  interrompu sans webcam, pas d'écrasement). Lint, format, build : OK.
- Enregistrement « TEST » de l'utilisateur : MP4 de 59,2 s, 1728×1080, 42 Mo, -16,3 LUFS,
  crête -1,4 dB ; sommes de contrôle des sources identiques avant et après.
- Parcours complet avec une fenêtre d'essai : enregistrement puis MP4 créé automatiquement.

## Limites
- Seul le dernier enregistrement d'un cours est composé.
- Quitter l'application pendant la composition l'annule ; elle se relance depuis « Mes cours ».
- Pas de bouton d'annulation.
- Une vidéo longue (30 min et plus) n'a pas été testée : temps et mémoire non mesurés.
- FFmpeg de Homebrew requis.
