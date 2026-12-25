# Vanta Studio

Studio personnel d'enregistrement de cours (macOS Apple Silicon). Documents de référence dans `docs/`.

```sh
pnpm install
pnpm tauri dev      # lancer l'application
pnpm test           # tests Rust
pnpm lint           # ESLint et Clippy
pnpm format         # Prettier et rustfmt
```

`poc/` contient le prototype de capture de la Phase 0.

## Installer l'application

Prérequis, à installer une fois (ils ne sont pas inclus dans l'application) :

```sh
brew install ffmpeg whisper-cpp
```

- Claude Code installé et connecté à un abonnement (`claude auth login`).
- Un modèle Whisper `ggml-*.bin` dans
  `~/Library/Application Support/local.personalcoursestudio/models/`.

```sh
pnpm install
pnpm tauri build
ditto "src-tauri/target/release/bundle/macos/Vanta Studio.app" "/Applications/Vanta Studio.app"
```

Au premier enregistrement, macOS demande l'accès à l'écran, à la caméra et au microphone.

## Mettre à jour

Quitter l'application, puis relancer `pnpm tauri build` et la commande `ditto`. Les cours
(`~/Movies/PersonalCourseStudio`) et la base (`~/Library/Application Support/…`) ne sont pas touchés.

L'application est signée avec le certificat « Apple Development » indiqué dans
`bundle.macOS.signingIdentity` de `src-tauri/tauri.conf.json` : les autorisations restent valables
après une mise à jour. Sur un autre Mac, ou quand le certificat expire, y mettre un autre certificat
(`security find-identity -v -p codesigning`) ; macOS redemandera alors les autorisations.

