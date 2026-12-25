# Phase 11 — Packaging macOS (24/12/2026)

**Statut : non close.** Autorisations et capture après installation à vérifier par l'utilisateur.

## Réalisé
`pnpm tauri build` : application de 14 Mo, signature locale, macOS 15 minimum, installée dans
`/Applications`. Installation et mise à jour documentées dans le README.

## Vérifié
Signature valide ; l'application démarre ; cours conservés après réinstallation ; Claude, FFmpeg et
Whisper répondent sans le PATH du terminal.

## Non vérifié
Affichage de la version installée (écran verrouillé) ; demandes d'autorisation ; capture.

## Limite
FFmpeg et whisper.cpp ne sont pas inclus : ils viennent de Homebrew. Les distribuer avec
l'application demanderait de trancher la question des licences (docs/STACK.md).

## Corrigé après le premier essai de l'utilisateur
Caméra et micro refusés sans demande : signature « hardened runtime » sans les droits
`device.camera` et `device.audio-input` (journal TCC). Ajout de `src-tauri/Entitlements.plist`,
présent sur l'application et l'assistant de capture. Autorisation à confirmer par l'utilisateur.

Avec l'accord de l'utilisateur, signature par son certificat « Apple Development » : l'identité de
l'application ne change plus d'une version à l'autre. Les anciennes autorisations (écran, caméra,
micro) de cette seule application ont été effacées avec `tccutil reset` ; elles sont à accorder à
nouveau une fois.
