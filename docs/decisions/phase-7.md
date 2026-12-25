# Phase 7 — Intégration de Claude Code (24/12/2026)

**Statut : close.** Analyse réelle lancée par l'utilisateur et jugée satisfaisante (4 chapitres, 8 points, aucune coupe).

## Tâches réalisées
Détection de l'installation et de l'abonnement ; superviseur (`claude -p`, sortie en flux) ;
annulation ; limite d'utilisation avec heure de réinitialisation officielle et reprise manuelle ;
analyse (résumé, objectifs, coupes, chapitres, points à vérifier, introduction, conclusion) validée
par Rust et affichée en lecture seule ; confirmation avant tout envoi.

## Sécurité
- `--safe-mode --strict-mcp-config --tools ""` : constaté au lancement, seul l'outil interne de
  réponse structurée, aucun serveur MCP, aucune clé API.
- Variables d'API et de fournisseurs tiers retirées de l'environnement.
- Arrêt si la limite est refusée ou si un usage facturé en supplément commence.
- Envoyé : titre, description, transcription horodatée, silences mesurés localement. Copie exacte
  dans `Projects/<cours>/claude/request.txt`. Jamais la vidéo ni le son.
- Résultat dans `analysis.json` (l'ancien dans `analysis.previous.json`).

## Fichiers
`src-tauri/src/claude/`, `commands/analysis.rs`, `src/modules/post-production/analysis-panel.tsx`.
Aucune dépendance ajoutée.

## Tests réels
- `pnpm test` : 22/22 (dont un faux Claude : succès, limite, supplément, erreur, annulation, clé API).
- Un appel réel sur un texte inventé : proposition conforme, une coupe et deux chapitres.
- Lint, format, build : OK. Écran de confirmation vérifié sans envoi.

## Non testé
- Analyse d'un vrai cours dans l'application, annulation et limite réelles.
- Cours long (taille du texte envoyé, durée de réponse).

## Reporté
La génération des sous-titres se fera localement en Phase 9, à partir de la transcription.
