# Phase 9 — Sous-titres et export final (24/12/2026)

**Statut : non close.** Le parcours d'export à l'écran n'a pas été essayé (Mac verrouillé).

## Réalisé
Sous-titres tirés de la transcription (corrigeable dans Post-production), découpés à 84 caractères et
reportés après coupes ; SRT ; piste activable ou texte incrusté ; qualité origine, 1080p, 720p ;
progression ; vérification du fichier ; historique avec ouverture dans le Finder et copie dans
Téléchargements (au lieu d'un choix libre de dossier, pour ne pas ajouter de dépendance).

## Fichiers
`media/subtitles.rs`, `media/edit.rs`, `commands/edit.rs`, `editing/{export-dialog,export-list,subtitle-image}`.

## Tests réels
`pnpm test` 28/28 : sous-titre incrusté visible au bon moment, piste `mov_text`, 720p (source réduite),
durée exacte, source inchangée. Vidéo de 35 min : 685 sous-titres incrustés, export en 323 s.

## Problème trouvé et corrigé
La liste d'images des sous-titres allongeait l'export d'une seconde : la durée est désormais bornée.

## Limites
Synchronisation à la précision des phrases de Whisper. Une phrase à moitié coupée garde tout son texte.
Des sous-titres incrustés peuvent toucher la webcam si elle est placée en bas à gauche.
