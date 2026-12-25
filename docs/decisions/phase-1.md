# Phase 1 — Initialisation (24/12/2026)

**Statut : terminée.**

## Objectif
Créer la base technique de l'application.

## Tâches réalisées
Tauri 2.13, React 19, TypeScript 6.0, Vite 8, Tailwind 4, shadcn/ui (bouton), commande Tauri `get_app_status`,
dossiers `~/Movies/PersonalCourseStudio/`, SQLite avec migrations versionnées (six tables), ESLint, Clippy,
Prettier, rustfmt, erreurs centralisées (`{ code, message }`).

## Fichiers créés
`src/`, `src-tauri/`, `package.json`, `vite.config.ts`, `tsconfig.json`, `eslint.config.js`,
`components.json`, `index.html`, `.gitignore`, `.prettierrc`, `README.md`.

## Dépendances ajoutées
- Liste JavaScript : `package.json`. shadcn apporte `radix-ui`, `class-variance-authority` et `cn`
  (paquet officiel `shadcn-ui/cn`).
- Rust : `tauri`, `serde`, `thiserror`, `rusqlite` (option `bundled` : SQLite figé avec l'application).

## Tests et résultats
| Test | Résultat |
|---|---|
| `pnpm build` (types et Vite) | OK |
| `pnpm test` : migrations, clés étrangères, dossiers sans écrasement | 3/3 |
| `pnpm lint`, `pnpm format:check` | OK |
| `pnpm tauri dev` : fenêtre affichée, réponse Rust, base au schéma 1 | OK |
| Compilation Rust à neuf dans un terminal normal | OK |

## Décisions
- Base SQLite dans `~/Library/Application Support/local.personalcoursestudio/`, médias dans `~/Movies`.
- TypeScript 6.0 et non 7 : `typescript-eslint` ne prend pas encore en charge la 7.
- Tauri 2 stable et non la 3.0 alpha.
- Seuls les dossiers utiles de `STRUCTURE.md` sont créés ; les modules viendront avec leur phase.

## Problèmes et risques
- La version empaquetée (`pnpm tauri build`), dont sa politique CSP, n'est pas testée.
- Le dossier n'est pas encore un dépôt Git.
- La police Inter n'est pas embarquée (Phase 2).

## Tâches non terminées
Aucune pour cette phase.

## Recommandation
Phase 2 : couleurs et Inter, barre latérale, tableau de bord, composants et états (vide, chargement, erreur).
