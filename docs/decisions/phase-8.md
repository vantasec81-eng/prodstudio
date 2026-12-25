# Phase 8 — Montage et validation (24/12/2026)

**Statut : construite et vérifiée sur un cours d'essai ; validation de l'utilisateur en attente.**

## Tâches réalisées
Propositions de Claude et coupes manuelles avec horodatages, texte retiré et texte après montage ;
accepter, refuser, modifier ; aperçu qui saute les coupes acceptées ; validation avec confirmation ;
rendu FFmpeg dans une nouvelle vidéo.

## Fichiers et formats
`src-tauri/src/media/edit.rs`, `commands/edit.rs`, `post-production/montage-panel.tsx`.
Brouillon : `Projects/<cours>/edits/draft.json`. Liste de montage validée : `exports/montage-N.edl.json`
et table `edit_decisions`. Vidéo : `exports/montage-N.mp4`. Aucune dépendance ajoutée.

## Tests réels
- `pnpm test` : 24/24 (calcul des passages, coupes invalides refusées, rendu réel 8 s → 5 s avec son,
  source inchangée, pas d'écrasement). Lint et build : OK.
- Cours d'essai dans l'application : coupe de 3 à 7 s, aperçu sauté, rendu 12 s → 8 s, source
  inchangée ; puis cours envoyé à la Corbeille.

## Non testé
Coupes proposées par Claude dans l'interface (l'analyse de « TEST » n'en propose aucune), modification
des bornes au clavier, vidéo longue, écoute des jointures sur une vraie voix.

## Limites
Seules les coupes sont appliquées. Les titres, chapitres, introduction et conclusion proposés restent
du texte. Une seule passe : pas de réorganisation des passages.

## Recommandation
Faire un montage réel sur « TEST » et écouter les jointures, puis Phase 9 (sous-titres et export).

## Ajout : espace de montage (page « Montage »)
Demandé par l'utilisateur ; remplace la carte « Montage » de Post-production.
Grand lecteur, ligne de temps (images et forme d'onde, `media/timeline.rs`), sélection à la souris,
bords ajustables, zoom, annuler/rétablir, raccourcis (Espace, flèches, I, O, X, ⌘Z), texte cliquable.
Fichiers : `src/modules/editing/`.

Vérifié : `pnpm test` 25/25, lint, build ; dans l'application, sur une copie de « TEST » : sélection,
coupe, annuler, rétablir, ajustement d'un bord, affichage de la vidéo et de la ligne de temps.
Non vérifié : saut des coupes dans le nouveau lecteur, export depuis cette page, clic dans le texte,
zoom, fenêtre 1100×700.
Limites : coupes uniquement (ni titres, ni musique, ni réorganisation, ni plusieurs pistes).

## Ajout : montage assisté par Claude
Onglet « Claude » : demande libre, historique, suggestions, annulation. Claude ne peut proposer que des
coupes et des titres (schéma imposé, contrôle en Rust) ; tout arrive « à décider » sur la ligne de
temps, avec « Tout accepter / Tout refuser ». Titres aussi ajoutables à la main ; l'interface les
dessine en image et FFmpeg les superpose (aucune dépendance ; le FFmpeg installé ne sait pas écrire
du texte). Envoyé à Claude : titre, description, transcription, silences, montage en cours, cinq
derniers échanges et la demande. Copie dans `claude/assistant-request.txt`.

Vérifié : `pnpm test` 26/26 (titre visible au bon moment dans le rendu), un appel réel à l'assistant
sur un texte inventé ; dans l'application, sur la copie d'essai : ajout d'un titre, aperçu, export,
titre présent dans la vidéo produite, affichage de l'écran.
Non vérifié : envoi d'une demande depuis l'écran, « Tout accepter / refuser », transcription lancée
depuis le montage, annulation d'une demande.
Limites : ni musique, ni zoom, ni réorganisation ; Claude ne voit pas l'image et la transcription
est par phrases, les bords des coupes sont donc à vérifier à l'écoute.
