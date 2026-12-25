# Phase 4 — Capture vidéo et audio (24/12/2026)

**Statut : close.** Synchronisation voix et lèvres validée par l'utilisateur sur la webcam brute.

## Tâches réalisées
Liste des écrans, fenêtres, caméras et micros ; aperçu et niveau du micro ; taille et position de la
webcam (mémorisées) ; démarrer, pause, reprise, arrêt, chronomètre ; sources conservées ; sessions
interrompues marquées au redémarrage ; erreurs de périphérique signalées ; 2 Go libres exigés.

## Fonctionnement
`src-tauri/swift/capture.swift` est un binaire associé, compilé par `build.rs` et piloté par Rust
(commandes sur l'entrée standard, événements JSON en sortie). Chaque pause clôt un segment :
`Recordings/<cours>/source/<session>/screen-NNN.mov`, `camera-NNN.mov`, `segment-NNN.json`
(`camera_offset_s`, `duration_s`) et `session.json` (position et taille de la webcam).

## Dépendances ajoutées
Aucune.

## Tests réels (fenêtre d'essai, sans caméra ni micro)
| Test | Résultat |
|---|---|
| `pnpm test` (dont pilotage avec un faux assistant), lint, format, build | 14/14, OK |
| Démarrer, changer de page, pause 4 s, reprise, arrêt, dans l'application | 2 segments lisibles (9,8 s et 4,0 s), session `completed` |
| Assistant tué en cours d'enregistrement (9 s) | fichier lisible, 8,1 s conservées |
| Fenêtre absente | erreur claire, aucun fichier |

## Problèmes trouvés et corrigés
- Une fenêtre introuvable faisait basculer sur l'écran entier. Pendant un essai, la capture de l'écran
  a ainsi été lancée puis arrêtée ; aucune vidéo n'a été écrite. Le repli a été supprimé.
- ScreenCaptureKit restait parfois sans réponse : délais limites, appels un par un.
- Lister les périphériques pendant une capture la coupait : liste resservie depuis la mémoire.
- L'aperçu (Core Image) figeait l'enregistrement : vignettes sur leur propre file.

## Essai de l'utilisateur avec caméra et micro (session « TEST »)
- Session `completed`, 59,2 s en deux segments (43,7 s et 15,5 s), pause et reprise comprises.
- Écran 1728×1080, webcam 1280×720 avec son ; les quatre fichiers ont été analysés.
- Décalage webcam/écran : 0,23 s puis 0,02 s ; décalage + durée webcam = durée écran dans les deux cas.
- Son : moyenne -32 dB, crêtes -12 dB (faible mais présent).
- Clap non repéré sur les images : synchronisation son/image non mesurée.

## Non testé
- Synchronisation écran/webcam à l'image (se verra sur le MP4 de la Phase 5).
- Débranchement d'un périphérique, enregistrement long, veille du Mac.
- Autorisations de l'application empaquetée.

## Limites
- Micro seul (sans webcam) non pris en charge.
- Pas encore de MP4 final : la composition est la Phase 5, le cours reste « Brouillon ».

## Recommandation
Phase 5 : composition du MP4 à partir des segments, avec normalisation du volume.
