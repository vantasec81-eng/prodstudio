# TASK.md
# Personal Course Studio — Development Roadmap

## 1. Objectif du projet

Développer une application desktop personnelle permettant de :

- Enregistrer l'écran du Mac.
- Enregistrer la webcam en incrustation.
- Enregistrer le microphone.
- Fusionner les flux dans une vidéo MP4.
- Organiser les cours enregistrés.
- Utiliser Claude Code avec l'abonnement Claude Pro de l'utilisateur pour analyser et améliorer les vidéos.
- Exporter des formations vidéo finalisées.

L'application doit fonctionner localement sur macOS, particulièrement sur un MacBook M1 avec 8 Go de RAM.

## 2. Documents de référence

Avant toute implémentation, lire intégralement :

- `PRD.md`
- `STACK.md`
- `STRUCTURE.md`
- `DESIGN.md`
- `CLAUDE.md`
- `TASK.md`

En cas de contradiction, signaler le problème avant de continuer.

Respecter le Design System :
**Deep Black + Burnt Orange + Copper.**

Aucune couleur violette.

---

# PHASE 0 — Préparation et validation technique

## Objectif

Vérifier que les technologies retenues sont réellement compatibles avec la machine et les fonctionnalités nécessaires.

### Tâches

- [ ] Vérifier la version de macOS.
- [ ] Vérifier la compatibilité de Tauri 2.
- [ ] Vérifier React, TypeScript et Vite.
- [ ] Vérifier Rust et Cargo.
- [ ] Vérifier la disponibilité de FFmpeg.
- [ ] Vérifier la faisabilité de ScreenCaptureKit.
- [ ] Vérifier l'accès à la webcam.
- [ ] Vérifier l'accès au microphone.
- [ ] Vérifier la faisabilité du pont Swift/Rust.
- [ ] Vérifier Whisper.cpp sur Apple Silicon.
- [ ] Vérifier la compatibilité de Claude Code avec l'authentification Claude Pro.

### Proof of Concept obligatoire

Avant de développer l'application complète :

1. Capturer l'écran avec ScreenCaptureKit.
2. Capturer la webcam.
3. Capturer le microphone.
4. Produire un petit fichier MP4.
5. Vérifier la synchronisation audio/vidéo.
6. Tester Claude Code avec l'authentification personnelle de l'utilisateur.

### Critères de validation

- [ ] Capture écran fonctionnelle.
- [ ] Webcam fonctionnelle.
- [ ] Microphone fonctionnel.
- [ ] MP4 lisible.
- [ ] Synchronisation acceptable.
- [ ] Claude Code utilisable avec le compte Claude Pro.
- [ ] Aucun besoin d'une clé API Anthropic pour le workflow prévu.

Ne pas passer à l'implémentation complète si un point technique critique échoue.

---

# PHASE 1 — Initialisation du projet

## Objectif

Créer la base technique de l'application.

### Tâches

- [ ] Initialiser le projet Tauri 2.
- [ ] Configurer React.
- [ ] Configurer TypeScript.
- [ ] Configurer Vite.
- [ ] Configurer Tailwind CSS.
- [ ] Installer shadcn/ui.
- [ ] Configurer Rust.
- [ ] Configurer les commandes Tauri.
- [ ] Configurer les chemins locaux.
- [ ] Configurer SQLite.
- [ ] Créer la structure de dossiers.
- [ ] Configurer les outils de lint et de formatage.
- [ ] Ajouter une gestion centralisée des erreurs.

### Critères de validation

- [ ] Application desktop démarrable.
- [ ] Communication React/Rust fonctionnelle.
- [ ] Base SQLite initialisée.
- [ ] Structure conforme à `STRUCTURE.md`.
- [ ] Aucun secret dans le code source.

---

# PHASE 2 — Interface et Design System

## Objectif

Construire l'interface visuelle avant d'intégrer les fonctionnalités natives.

### Tâches

- [ ] Configurer les couleurs officielles.
- [ ] Configurer la typographie Inter.
- [ ] Créer la sidebar.
- [ ] Créer le dashboard.
- [ ] Créer les cartes.
- [ ] Créer les boutons.
- [ ] Créer les champs de saisie.
- [ ] Créer les badges de statut.
- [ ] Créer les notifications.
- [ ] Créer les modales de confirmation.
- [ ] Créer les états vides.
- [ ] Créer les états de chargement.
- [ ] Créer les états d'erreur.
- [ ] Vérifier l'affichage sur MacBook 13 pouces.

### Critères de validation

- [ ] Design cohérent avec `DESIGN.md`.
- [ ] Aucun violet.
- [ ] Interface responsive pour la fenêtre desktop.
- [ ] Navigation fonctionnelle.
- [ ] Composants réutilisables.

---

# PHASE 3 — Gestion des projets et bibliothèque

## Objectif

Permettre de créer et gérer les cours.

### Tâches

- [ ] Créer un cours.
- [ ] Modifier le nom d'un cours.
- [ ] Enregistrer les métadonnées.
- [ ] Afficher la bibliothèque.
- [ ] Afficher les miniatures.
- [ ] Afficher les durées.
- [ ] Afficher les tailles des fichiers.
- [ ] Ajouter une recherche.
- [ ] Ajouter des filtres.
- [ ] Ouvrir un dossier de cours.
- [ ] Lire une vidéo.
- [ ] Supprimer un cours avec confirmation.
- [ ] Gérer les fichiers orphelins.

### Critères de validation

- [ ] Création et modification fonctionnelles.
- [ ] Données conservées après redémarrage.
- [ ] Bibliothèque synchronisée avec les fichiers locaux.
- [ ] Suppression sécurisée.

---

# PHASE 4 — Capture vidéo et audio

## Objectif

Construire le système d'enregistrement principal.

### Tâches

#### Capture écran

- [ ] Demander les autorisations macOS nécessaires.
- [ ] Lister les écrans disponibles.
- [ ] Lister les fenêtres disponibles si supportées.
- [ ] Sélectionner une source.
- [ ] Afficher un aperçu.
- [ ] Capturer l'écran.

#### Webcam

- [ ] Lister les caméras.
- [ ] Sélectionner une caméra.
- [ ] Afficher l'aperçu.
- [ ] Régler la taille.
- [ ] Positionner l'incrustation.
- [ ] Gérer les erreurs de périphérique.

#### Microphone

- [ ] Lister les microphones.
- [ ] Sélectionner un périphérique.
- [ ] Afficher le niveau sonore.
- [ ] Tester le microphone.
- [ ] Capturer l'audio.

#### Enregistrement

- [ ] Démarrer.
- [ ] Mettre en pause.
- [ ] Reprendre.
- [ ] Arrêter.
- [ ] Afficher le chronomètre.
- [ ] Afficher les indicateurs d'état.
- [ ] Sauvegarder les flux sources.
- [ ] Gérer les interruptions.
- [ ] Gérer la récupération après crash.

### Critères de validation

- [ ] Écran capturé correctement.
- [ ] Webcam capturée correctement.
- [ ] Microphone capturé correctement.
- [ ] Audio et vidéo synchronisés.
- [ ] Pause et reprise fonctionnelles.
- [ ] Sources préservées.
- [ ] Récupération possible après interruption.

---

# PHASE 5 — Composition et export MP4

## Objectif

Assembler les flux et générer une vidéo finale.

### Tâches

- [ ] Synchroniser les flux.
- [ ] Composer l'écran et la webcam.
- [ ] Positionner correctement l'incrustation.
- [ ] Encoder en H.264.
- [ ] Encoder l'audio en AAC.
- [ ] Générer le MP4.
- [ ] Afficher la progression.
- [ ] Générer une miniature.
- [ ] Vérifier l'intégrité du fichier.
- [ ] Vérifier la lecture.
- [ ] Conserver les sources jusqu'à validation du MP4.

### Critères de validation

- [ ] MP4 lisible.
- [ ] Son correctement synchronisé.
- [ ] Webcam correctement positionnée.
- [ ] Qualité vidéo acceptable.
- [ ] Aucun écrasement de l'enregistrement original.
- [ ] Export récupérable après erreur.

---

# PHASE 6 — Transcription locale

## Objectif

Préparer le contenu pour l'analyse de Claude.

### Tâches

- [ ] Intégrer Whisper.cpp.
- [ ] Télécharger ou fournir localement un modèle compatible.
- [ ] Transcrire l'audio.
- [ ] Produire des timestamps.
- [ ] Générer une transcription structurée.
- [ ] Permettre la correction manuelle.
- [ ] Sauvegarder la transcription.
- [ ] Gérer les erreurs de transcription.

### Critères de validation

- [ ] Transcription locale fonctionnelle.
- [ ] Aucun envoi audio à un service cloud par défaut.
- [ ] Timestamps disponibles.
- [ ] Texte modifiable.
- [ ] Consommation mémoire maîtrisée.

---

# PHASE 7 — Intégration de Claude Code

## Objectif

Permettre à Claude d'analyser les cours enregistrés et de proposer une post-production.

### Tâches

- [ ] Vérifier l'installation de Claude Code.
- [ ] Vérifier l'authentification Claude Pro.
- [ ] Créer le superviseur de processus.
- [ ] Lancer Claude Code de manière contrôlée.
- [ ] Communiquer avec le processus.
- [ ] Suivre les événements.
- [ ] Gérer les interruptions.
- [ ] Gérer les limites d'utilisation.
- [ ] Préserver les travaux en cours.
- [ ] Permettre une reprise manuelle.

### Capacités de Claude

- [ ] Analyser la transcription.
- [ ] Repérer les silences inutiles.
- [ ] Repérer les répétitions.
- [ ] Signaler les erreurs orales potentielles.
- [ ] Proposer des coupures.
- [ ] Proposer des titres de chapitres.
- [ ] Générer des sous-titres.
- [ ] Proposer une introduction.
- [ ] Proposer une conclusion.
- [ ] Produire un plan de montage structuré.

### Sécurité

- [ ] Accès limité au dossier du projet.
- [ ] Aucun accès libre au système.
- [ ] Aucun accès direct à SQLite.
- [ ] Aucune suppression automatique des sources.
- [ ] Aucune commande arbitraire non autorisée.
- [ ] Aucun contournement des limites Claude Pro.
- [ ] Aucun fallback vers une API payante.

### Critères de validation

- [ ] Claude Code fonctionne avec l'abonnement personnel.
- [ ] Analyse structurée.
- [ ] Résultats sauvegardés.
- [ ] Interruption sans perte de données.
- [ ] Reprise contrôlée.

---

# PHASE 8 — Système de montage et validation

## Objectif

Permettre à l'utilisateur de contrôler les modifications proposées par Claude.

### Tâches

- [ ] Créer le format EDL.
- [ ] Afficher les propositions de coupure.
- [ ] Afficher les timestamps.
- [ ] Accepter une proposition.
- [ ] Refuser une proposition.
- [ ] Modifier une proposition.
- [ ] Prévisualiser les changements.
- [ ] Valider le montage.
- [ ] Envoyer les décisions validées à FFmpeg.

### Règles

- L'original reste intact.
- Les modifications sont réversibles.
- Les décisions sont enregistrées.
- L'utilisateur conserve le contrôle final.
- Les explications pédagogiques importantes sont préservées.

### Critères de validation

- [ ] EDL valide.
- [ ] Timestamps vérifiés.
- [ ] Aperçu fonctionnel.
- [ ] Validation humaine obligatoire.
- [ ] Montage reproductible.

---

# PHASE 9 — Sous-titres et export final

## Objectif

Produire des cours prêts à être utilisés.

### Tâches

- [ ] Générer des sous-titres.
- [ ] Permettre leur correction.
- [ ] Générer un fichier SRT.
- [ ] Intégrer les sous-titres si demandé.
- [ ] Générer le MP4 final.
- [ ] Proposer une qualité d'export.
- [ ] Afficher la progression.
- [ ] Vérifier le fichier final.
- [ ] Enregistrer l'historique des exports.

### Critères de validation

- [ ] MP4 final lisible.
- [ ] Sous-titres synchronisés.
- [ ] Qualité sélectionnable.
- [ ] Original préservé.
- [ ] Historique disponible.

---

# PHASE 10 — Tests et fiabilisation

## Objectif

Vérifier la stabilité de l'application.

### Tests fonctionnels

- [ ] Création de cours.
- [ ] Enregistrement court.
- [ ] Enregistrement long.
- [ ] Pause et reprise.
- [ ] Débranchement de webcam.
- [ ] Déconnexion du microphone.
- [ ] Interruption système.
- [ ] Export MP4.
- [ ] Lecture du résultat.
- [ ] Transcription.
- [ ] Analyse Claude.
- [ ] Validation des modifications.
- [ ] Export final.

### Tests techniques

- [ ] Gestion mémoire.
- [ ] Gestion CPU.
- [ ] Gestion du stockage.
- [ ] Gestion des erreurs.
- [ ] Sécurité des processus.
- [ ] Persistance SQLite.
- [ ] Récupération après crash.
- [ ] Vérification des autorisations macOS.

### Critères de validation

- [ ] Aucun bug bloquant connu.
- [ ] Aucune perte silencieuse de fichier.
- [ ] Pas de surcharge mémoire excessive.
- [ ] Fonctionnement stable sur MacBook M1 8 Go.

---

# PHASE 11 — Packaging macOS

## Objectif

Créer une application installable localement.

### Tâches

- [ ] Configurer l'identité de l'application.
- [ ] Créer l'icône.
- [ ] Configurer les permissions macOS.
- [ ] Générer le build de production.
- [ ] Vérifier le lancement.
- [ ] Vérifier les autorisations après installation.
- [ ] Vérifier le stockage local.
- [ ] Documenter l'installation.
- [ ] Documenter les mises à jour.

### Critères de validation

- [ ] Application installable.
- [ ] Application démarrable.
- [ ] Permissions fonctionnelles.
- [ ] Capture fonctionnelle après installation.
- [ ] Données conservées lors des mises à jour.

---

# 3. Ordre obligatoire de développement

Respecter cet ordre :

1. Phase 0 — Faisabilité.
2. Phase 1 — Initialisation.
3. Phase 2 — Interface.
4. Phase 3 — Bibliothèque.
5. Phase 4 — Capture.
6. Phase 5 — Composition.
7. Phase 6 — Transcription.
8. Phase 7 — Claude Code.
9. Phase 8 — Montage.
10. Phase 9 — Export final.
11. Phase 10 — Tests.
12. Phase 11 — Packaging.

Ne pas commencer une phase dépendante avant la validation de ses prérequis.

# 4. Règles de travail pour Claude Code

- Lire les documents du projet avant chaque nouvelle session.
- Travailler sur une phase à la fois.
- Ne pas déclarer une tâche terminée sans vérification.
- Ne pas remplacer une fonctionnalité réelle par une simulation.
- Ne pas inventer de résultats de tests.
- Ne pas ajouter de dépendance sans justification.
- Éviter les architectures excessivement complexes.
- Privilégier les solutions compatibles Apple Silicon.
- Préserver les fichiers originaux.
- Documenter les décisions techniques importantes.
- Signaler les blocages avant de poursuivre.

# 5. Rapport obligatoire à la fin de chaque phase

Produire un rapport contenant :

1. Objectif de la phase.
2. Tâches réalisées.
3. Fichiers créés ou modifiés.
4. Dépendances ajoutées.
5. Tests exécutés.
6. Résultats réels des tests.
7. Problèmes identifiés.
8. Risques restants.
9. Tâches non terminées.
10. Recommandation pour la prochaine phase.

Ne jamais marquer une phase comme terminée si ses critères de validation ne sont pas satisfaits.

# 6. Définition du MVP

Le MVP est terminé lorsque l'utilisateur peut :

- Créer un cours.
- Sélectionner son écran.
- Utiliser sa webcam en incrustation.
- Enregistrer son microphone.
- Démarrer, mettre en pause et arrêter l'enregistrement.
- Obtenir un MP4 synchronisé.
- Retrouver ses vidéos dans la bibliothèque.
- Lire ses enregistrements.

La post-production avec Claude constitue la deuxième grande étape après la validation du système d'enregistrement.

# 7. Priorité absolue

**Construire d'abord un studio d'enregistrement fiable. Ensuite, construire l'assistant intelligent de post-production.**

La qualité de capture, la synchronisation, la sauvegarde et la préservation des fichiers originaux sont prioritaires sur les effets visuels et les fonctionnalités IA.