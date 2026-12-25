# Phase 2 — Interface et Design System (24/12/2026)

**Statut : close.** L'utilisateur a demandé la Phase 3 sans signaler de problème de navigation.

## Tâches réalisées
Couleurs officielles (dans `src/styles/index.css` uniquement), Inter embarquée, barre latérale réductible,
tableau de bord, cartes, boutons, champs, badges de statut, notifications, confirmation, états vide,
chargement et erreur, cinq pages. Commandes Rust : espace disque et derniers cours.

## Fichiers créés ou modifiés
`src/app/`, `src/components/{layout,feedback,ui}/`, `src/modules/`, `src/services/`, `src/types/`,
`src/styles/index.css`, `src-tauri/src/{commands,database,filesystem}/`, `Cargo.toml`, `lib.rs`.

## Dépendances ajoutées
`@fontsource-variable/inter` (police locale, sans réseau), `lucide-react` (icônes), `sonner`
(notifications), `libc` (espace disque). `next-themes`, ajouté par shadcn, a été retiré.

## Tests et résultats
- `pnpm build`, `pnpm lint`, `pnpm format:check` : OK. `pnpm test` : 5/5.
- Affichage vérifié par capture : accueil (1440 px et 1100×700), composants, états, confirmation.
- Contrastes : jugés à l'œil, non mesurés. Navigation au clavier : non testée.

## Choix
- Aucune donnée simulée : les fonctions des phases suivantes sont annoncées comme à venir.
- Claude Code est affiché « non vérifié » jusqu'à son intégration.
- La recherche est désactivée jusqu'à la Phase 3. La confirmation servira à la suppression (Phase 3).
- Pas de bibliothèque de routage : cinq pages, un état React suffit.

## Tâches non terminées
Aucune.

## Recommandation
Phase 3 : création et gestion des cours, bibliothèque, miniatures, recherche, suppression confirmée.
