# Reprise (notes du 25/12/2026)

## Ce qui a été fait
- **Audit des Claude Video Skills** : rapport complet dans `docs/decisions/audit-video-skills.md`.
- **Git** : dépôt local créé sur `main`, premier commit `d97c819`. Auteur `Nwaar
  <vantasec81@gmail.com>`, réglé pour ce dépôt seulement. Aucun dépôt distant.

## Conclusion de l'audit
- Aucun dépôt à intégrer comme dépendance ; FFmpeg reste le compositeur.
- À reprendre en Rust : la détection des prises répétées (`findRetakes` de MakeMyClip, licence MIT,
  mention de copyright à conserver), dans `src-tauri/src/media/dynamic.rs`.
- HyperFrames : PoC seulement si les gabarits SVG animés ne suffisent pas.
- MakeMyClip, motion-skills, remotion-dev/skills : références.
- À ne pas intégrer : `iart-motion`, MCP iArt, cloud HeyGen, Remotion dans l'application.

## Prochaine étape
**Étape 0 :** monter un vrai cours de 20 minutes de bout en bout (enregistrement avec webcam et
micro, transcription, montage, export). Vérifier la synchronisation son/image et noter ce qui coince.
Un commit par correction.

Ensuite : 1. prises répétées et contrôle des coupes ; 2. volume en deux passes et chapitres dans le
MP4 ; 3. gabarits SVG plus animés ; 4. PoC HyperFrames si nécessaire.

## À savoir
- Sauvegarde : le dépôt est local, il ne protège pas d'une panne du disque.
- Avant toute publication : `src-tauri/tauri.conf.json` contient l'adresse iCloud et l'identifiant du
  certificat Apple, présents dans l'historique.
- Le `ffmpeg` Homebrew n'a pas `drawtext` ni `libass` ; `ffmpeg-full` les a.
