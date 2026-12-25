# Phase 3 — Projets et bibliothèque (24/12/2026)

**Statut : terminée.**

## Tâches réalisées
Création et modification d'un cours, métadonnées (base et `metadata.json`), bibliothèque avec miniature,
durée et taille, recherche sans accents, filtres, ouverture du dossier, lecture, suppression confirmée
vers la Corbeille, dossiers orphelins (restauration) et dossiers disparus (signalés).

## Fichiers créés ou modifiés
`src-tauri/src/{library,media,commands,errors,database}/`, `lib.rs`, `Cargo.toml`, `tauri.conf.json`,
`src/modules/library/`, `src/modules/dashboard/`, `src/services/`, `src/types/`, `components/ui/dialog.tsx`.

## Dépendances ajoutées
`trash` (suppression récupérable), `serde_json` (métadonnées), option Tauri `protocol-asset`.

## Tests et résultats
- `pnpm test` : 9/9. `pnpm build`, `pnpm lint`, `pnpm format:check` : OK.
- Dans l'application, par un script temporaire qui clique les boutons, avec des cours d'essai : création,
  miniature, durée, taille, lecture, renommage, recherche, filtre, données conservées après redémarrage,
  suppression (dossier retrouvé dans la Corbeille, lignes retirées de la base).
- « Ouvrir le dossier » : déclenché sans erreur ; la fenêtre du Finder n'a pas été contrôlée.
- Restauration d'un orphelin et dossier disparu : testés en Rust, pas à l'écran.

## Choix
- La vidéo d'un cours est le MP4 le plus récent de `Recordings/<id>/final/` (là où écrira la Phase 5).
- La lecture n'est autorisée que sur `final/*.mp4` et les miniatures.

## Risques
- FFmpeg est cherché dans les dossiers Homebrew ; sans lui, ni durée ni miniature. Mode de distribution
  à décider avant le packaging.
- La liste relit le disque à chaque affichage : à revoir si la bibliothèque devient très grande.

## Recommandation
Phase 4 : capture, à partir de `poc/capture.swift` lancé par Rust, avec pause et reprise (non prototypées).
