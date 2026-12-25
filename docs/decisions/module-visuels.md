# Module « Visuels pédagogiques » (24/12/2026)

Demande : `docs/MODULE-VISUELS.md`. **Statut : construit ; l'usage avec un vrai cours reste à faire.**

## Choix
Claude renvoie une description (type, titre, éléments, moment, position, phrase citée), jamais du SVG
ni du code. L'application dessine le SVG avec la palette du projet, le transforme en image et FFmpeg
l'insère (fondu de 0,4 s, zoom de 5 % facultatif sur le visuel).

- Cinq gabarits : étapes, organigramme, frise, comparaison, cartes à icônes. Ils couvrent schémas,
  diagrammes, infographies, organigrammes, frises, comparaisons et icônes. Il n'y a **pas
  d'illustration dessinée** : pour cela, importer une image.
- Moteurs externes : interface `VisualEngine` (`visual-engine.ts`) ; aucun moteur en ligne branché.
  L'import d'une image (Canva, autre générateur) passe par elle.
- Contre l'invention : citation et chiffres vérifiés contre le texte, avec avertissement. La
  vérification ne juge pas le sens : la relecture reste nécessaire.

## Fichiers
`claude/visuals.rs`, `media/edit.rs`, `commands/{assistant,edit}.rs`,
`editing/{visual-engine,visual-svg,visual-list,visual-preview}`. Aucune dépendance ajoutée.

## Tests réels
- `pnpm test` 29/29 : validation, avertissements, visuel présent seulement pendant sa durée, fondu.
- Un appel réel à Claude sur un texte inventé : un schéma en trois étapes, citation exacte.
- Les cinq gabarits rendus et contrôlés à l'œil.
- Dans l'application : deux visuels placés à la main, « Tout accepter », export ; visuel présent dans
  la vidéo, durée inchangée.

## Non vérifié
Bouton « Proposer des visuels » dans l'application, import d'image, modification des textes, aperçu
à l'écran (la capture de la fenêtre est restée noire).
