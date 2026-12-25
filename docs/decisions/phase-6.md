# Phase 6 — Transcription locale (24/12/2026)

**Statut : terminée.** La qualité du texte reste à améliorer avec un modèle plus grand.

## Tâches réalisées
Transcription Whisper.cpp du MP4 final, en français, avec progression ; texte horodaté enregistré dans
`Projects/<cours>/transcript/transcript.json` ; correction ligne par ligne (enregistrée en quittant le
champ) ; saut dans la vidéo depuis un horodatage ; une nouvelle transcription demande confirmation et
garde l'ancienne dans `transcript.previous.json` ; erreurs signalées et suivies dans
`post_production_jobs`. Un seul traitement lourd à la fois (composition ou transcription).

## Fichiers
`src-tauri/src/media/transcribe.rs`, `commands/transcript.rs`, `src/modules/post-production/`,
`src/services/use-job.ts`. Aucune dépendance de code ajoutée.

## Modèle
`~/Library/Application Support/local.personalcoursestudio/models/ggml-base.bin` (141 Mo). Tout autre
`ggml-*.bin` placé dans ce dossier est proposé dans l'application.

## Tests réels
- `pnpm test` : 16/16, dont une transcription réelle d'une voix de synthèse, une correction et une
  nouvelle transcription. Lint, format, build : OK.
- Cours « TEST » (59 s) : 8 segments ; correction enregistrée puis remise à l'identique ; MP4 inchangé.
- Mémoire : environ 376 Mo mesurés avec `base` en Phase 0.

## Limites
- Avec `base`, de nombreuses erreurs sur la vraie voix (noms propres, termes techniques).
- Français uniquement. Vidéo longue non testée. Pas de bouton d'annulation.
- Aucun envoi réseau : l'audio temporaire est supprimé après la transcription.

## Recommandation
Essayer le modèle `small` avant la Phase 7 : la qualité des coupes proposées dépendra du texte.
