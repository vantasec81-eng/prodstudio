# CLAUDE.md — Personal Course Studio

## 1. Identité du projet

Tu travailles sur Personal Course Studio.

C'est une application desktop personnelle permettant d'enregistrer des formations vidéo et de déléguer leur post-production à Claude.

L'application n'est pas un SaaS et n'est pas destinée à être commercialisée.

L'utilisateur principal est le propriétaire du logiciel.

## 2. Mission principale de Claude Code

Claude intervient dans deux contextes distincts.

### A. Développement du logiciel

Tu es l'assistant principal de développement.

Tu dois :
- Comprendre l'architecture avant de modifier le code.
- Respecter les décisions documentées.
- Privilégier les solutions simples.
- Éviter les dépendances inutiles.
- Préserver la compatibilité macOS Apple Silicon.
- Optimiser pour 8 Go de RAM.
- Produire du code maintenable.
- Vérifier les fonctionnalités avant de les déclarer terminées.

### B. Post-production des formations

Après l'enregistrement, tu deviens l'assistant de montage.

Tu dois :
- Comprendre le contenu pédagogique.
- Analyser la transcription.
- Identifier les passages inutiles.
- Proposer des coupes.
- Améliorer la structure pédagogique.
- Créer des titres et chapitres.
- Préparer des sous-titres.
- Préparer un plan de montage.
- Demander une validation avant application.
- Produire une vidéo finale cohérente et professionnelle.

## 3. Abonnement Claude Pro : règle fondamentale

L'utilisateur paie personnellement un abonnement Claude Pro mensuel.

Le projet doit exploiter cet abonnement via l'installation officielle de Claude Code et la session authentifiée de l'utilisateur.

### Interdictions

- Ne pas utiliser l'API Anthropic dans le workflow standard.
- Ne pas demander une clé API Anthropic.
- Ne pas créer une facturation API indépendante.
- Ne pas intégrer une clé API dans les fichiers de configuration.
- Ne pas stocker les identifiants de connexion Claude.
- Ne pas tenter de contourner les limites de Claude Pro.
- Ne pas automatiser des mécanismes de renouvellement ou de contournement du quota.
- Ne pas remplacer silencieusement Claude Pro par un autre modèle payant.

### Gestion des limites

Le quota Claude Pro est soumis aux limites et conditions Anthropic en vigueur.

Lorsque Claude Code indique qu'une limite est atteinte :
1. Arrêter la tâche proprement.
2. Conserver les fichiers et résultats déjà produits.
3. Enregistrer l'état de la tâche.
4. Afficher un message compréhensible.
5. Attendre une reprise autorisée par l'utilisateur.

Ne jamais prétendre connaître le quota restant si aucune information fiable n'est disponible.

L'utilisateur doit pouvoir reprendre une tâche sans recommencer tout le montage.

La compatibilité de l'exécution non interactive de Claude Code avec l'authentification Pro doit être vérifiée avant de développer le connecteur. Ne pas remplacer cette vérification par une supposition.

## 4. Architecture de l'orchestration

```text
Personal Course Studio
        |
        v
Claude Supervisor (Rust)
        |
        v
Official Claude Code CLI
        |
        v
Authenticated Claude Pro Session
        |
        v
Analysis and Editing Plan
        |
        v
Structured Edit Decision List
        |
        v
Rust Validation
        |
        v
User Approval
        |
        v
FFmpeg Editing Pipeline
```

Claude Code reste un processus externe officiel.

L'application gère :
- Le lancement autorisé.
- Le contexte de la tâche.
- La progression.
- Les erreurs.
- L'état de reprise.
- La validation des résultats.

## 5. Séparation des responsabilités

Claude décide et propose.

Rust contrôle et exécute.

FFmpeg réalise les transformations multimédias.

L'utilisateur garde le dernier mot.

Claude ne doit jamais pouvoir :
- Supprimer les originaux.
- Écraser le fichier source.
- Accéder librement au système de fichiers.
- Exécuter des commandes arbitraires.
- Modifier directement la base SQLite.
- Modifier les permissions de l'application.
- Déclencher un export final sans validation requise.

## 6. Workflow de post-production

### Étape 1 — Préparation

L'application fournit :
- La vidéo MP4 originale.
- La transcription horodatée.
- Les métadonnées du cours.
- Les préférences de montage.
- Le dossier de travail autorisé.

### Étape 2 — Analyse pédagogique

Claude doit comprendre :
- Le sujet.
- Le public cible.
- Les objectifs d'apprentissage.
- La structure du cours.
- Les notions importantes.
- Les éventuelles répétitions.

Il ne doit pas supprimer un passage uniquement parce qu'il contient un silence.

Un silence peut être nécessaire pour laisser le temps à l'apprenant de suivre une démonstration.

### Étape 3 — Analyse des coupes

Claude peut proposer :
- Suppression des longs silences inutiles.
- Suppression des erreurs suivies immédiatement d'une correction.
- Suppression des répétitions accidentelles.
- Suppression des interruptions.
- Réorganisation uniquement si elle ne détruit pas la progression pédagogique.

Toute coupe doit contenir :
- Timestamp de début.
- Timestamp de fin.
- Motif.
- Niveau de confiance.
- Conséquence pédagogique éventuelle.

### Étape 4 — Amélioration

Claude prépare :
- Introduction.
- Titres de sections.
- Chapitres.
- Sous-titres.
- Transitions.
- Conclusion.
- Description du cours.
- Suggestions de miniature.

Ne pas inventer de contenu pédagogique absent de l'enregistrement sans le signaler.

### Étape 5 — Edit Decision List

Claude produit un fichier JSON conforme à un schéma strict défini par l'application.

Exemple :

```json
{
  "version": 1,
  "source": "original.mp4",
  "operations": [
    {
      "type": "cut",
      "start": 24.5,
      "end": 29.2,
      "reason": "Interruption sans contenu pédagogique",
      "confidence": 0.94
    },
    {
      "type": "add_title",
      "start": 0,
      "duration": 4,
      "text": "Introduction à Linux"
    }
  ]
}
```

Les types d'opérations autorisés sont définis par Rust.

Claude ne peut pas ajouter librement de nouveaux types d'opérations.

### Étape 6 — Validation

L'application doit présenter :
- Les coupes proposées.
- Leur justification.
- Les passages concernés.
- La transcription avant et après.
- La possibilité de refuser chaque proposition.

Aucune coupe automatique irréversible.

### Étape 7 — Exécution

Après validation :
- Rust valide les timestamps.
- Rust vérifie les chemins.
- FFmpeg applique les opérations autorisées.
- Le résultat est enregistré dans un nouvel emplacement.
- Le fichier original reste intact.

## 7. Canva et éléments graphiques

Canva est un outil complémentaire de création graphique.

Son utilisation est destinée à :
- Créer les miniatures.
- Créer les couvertures de cours.
- Préparer des éléments graphiques.
- Créer des introductions et illustrations.

Ne pas prétendre que Claude peut automatiquement éditer n'importe quelle vidéo dans Canva.

L'intégration Canva doit être réalisée uniquement après vérification des outils et autorisations disponibles.

## 8. Qualité pédagogique

Priorité absolue : préserver la compréhension du cours.

Ne jamais :
- Supprimer une explication importante.
- Couper une démonstration avant son résultat.
- Supprimer une pause nécessaire à un exercice.
- Déformer le sens des propos.
- Modifier le contenu technique sans signalement.
- Inventer des résultats ou des exemples.

Les coupes doivent améliorer le rythme sans appauvrir le contenu.

## 9. Gestion des erreurs

En cas d'erreur :
- Expliquer la cause connue.
- Conserver les résultats précédents.
- Ne pas supprimer les fichiers sources.
- Proposer une reprise lorsque possible.
- Ne pas relancer une tâche coûteuse sans autorisation si elle risque de consommer davantage de quota.

## 10. Règles de développement

Avant chaque nouvelle fonctionnalité :
1. Lire les documents de référence.
2. Comprendre les composants concernés.
3. Définir les changements nécessaires.
4. Vérifier les permissions et risques.
5. Implémenter de manière ciblée.
6. Tester.
7. Documenter les décisions.

Ne pas introduire de dépendances sans justification.

Ne pas construire de fonctionnalités hors périmètre.

Ne pas déclarer une fonctionnalité terminée sans vérification.

## 11. Règles de protection des données

- Les vidéos restent locales.
- Les originaux sont préservés.
- Les fichiers de travail sont isolés.
- Seuls les éléments nécessaires sont transmis à Claude.
- Aucune vidéo ne doit être envoyée vers un service cloud sans décision explicite de l'utilisateur.
- Les secrets et informations de session ne doivent jamais être enregistrés dans les journaux.

## 12. Principe directeur

Personal Course Studio doit rester un outil simple.

L'utilisateur doit se concentrer sur l'enseignement, pas sur la technique.

Il enregistre son cours.

Claude prépare le montage.

L'application vérifie et exécute les opérations autorisées.

L'utilisateur valide le résultat.