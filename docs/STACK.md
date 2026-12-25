# STACK — Personal Course Studio

## 1. Objectif technique

Construire une application desktop personnelle, locale, fluide et stable sur macOS Apple Silicon, particulièrement sur MacBook M1 avec 8 Go de RAM.

Priorités :
1. Fiabilité de la capture.
2. Synchronisation audio/vidéo.
3. Faible consommation mémoire.
4. Simplicité de l'interface.
5. Compatibilité avec Claude Code.
6. Aucun coût API obligatoire.

## 2. Stack principale

### Desktop : Tauri 2

Responsabilités :
- Fenêtre native.
- Cycle de vie de l'application.
- Permissions.
- Communication frontend/backend.
- Gestion des événements.
- Accès contrôlé aux ressources locales.

Site : https://tauri.app/

### Frontend : React + TypeScript

Responsabilités :
- Interface utilisateur.
- Préparation de l'enregistrement.
- Prévisualisation.
- Commandes.
- Bibliothèque.
- Gestion des tâches de post-production.

Bibliothèques proposées :
- React.
- TypeScript.
- Vite.
- Tailwind CSS.
- motion.dev
- https://gsap.com/
- shadcn/ui.
- Zustand pour les états globaux si nécessaire.
- TanStack Query uniquement si utile pour les opérations asynchrones.

### Backend : Rust

Responsabilités :
- Gestion des captures.
- Synchronisation.
- Gestion des périphériques.
- Contrôle des processus.
- Gestion des fichiers.
- Composition multimédia.
- Sécurité.
- Base de données.

### Capture d'écran : ScreenCaptureKit

Technologie native Apple pour capturer :
- Écran complet.
- Fenêtre.
- Contenu d'affichage sélectionné.

Elle nécessite une intégration native macOS, probablement via un composant Swift appelé depuis le backend Rust.

Documentation :
https://developer.apple.com/documentation/screencapturekit

### Webcam : AVFoundation

Responsabilités :
- Détection des caméras.
- Sélection du périphérique.
- Capture vidéo.
- Contrôle de la résolution.
- Gestion des permissions.

Documentation :
https://developer.apple.com/documentation/avfoundation

### Microphone : CoreAudio / AVFoundation

Responsabilités :
- Détection des périphériques audio.
- Sélection du microphone.
- Capture audio.
- Mesure du niveau sonore.
- Synchronisation des timestamps.

La capture audio système est hors MVP initial.

### Composition : FFmpeg

Responsabilités :
- Encodage H.264.
- Encodage AAC.
- Fusion de la webcam et de l'écran.
- Synchronisation.
- Découpage.
- Sous-titres.
- Export.

Site :
https://ffmpeg.org/

FFmpeg doit être intégré ou distribué conformément à sa licence et à celle des bibliothèques utilisées. Le choix de compilation et de distribution devra être validé avant packaging.

### Transcription : Whisper.cpp

Responsabilités :
- Transcription locale.
- Horodatage.
- Génération de sous-titres.
- Préparation du contexte pour Claude.

Dépôt :
https://github.com/ggml-org/whisper.cpp

Le modèle de transcription doit être configurable selon la mémoire disponible.

### Base de données : SQLite

Responsabilités :
- Cours.
- Sessions.
- Métadonnées.
- Tâches.
- Exports.
- Historique des montages.

Les vidéos ne sont jamais stockées dans SQLite.

Documentation :
https://www.sqlite.org/

### Assistant : Claude Code CLI

Responsabilités :
- Analyse du cours.
- Analyse de la transcription.
- Préparation des coupes.
- Création des titres et chapitres.
- Production d'un Edit Decision List.
- Assistance à la post-production.

Authentification :
Compte personnel Claude Pro de l'utilisateur.

Le logiciel ne doit pas utiliser la Claude API dans le workflow normal.

Documentation :
https://docs.anthropic.com/en/docs/claude-code/overview

## 3. Gestion de Claude Pro

Architecture :

```text
Personal Course Studio
        |
        v
Claude Supervisor
        |
        v
Official Claude Code CLI
        |
        v
User's authenticated Claude account
        |
        v
Claude Pro usage allowance
```

Règles :
- Installation officielle de Claude Code.
- Authentification réalisée par l'utilisateur.
- Utilisation du plan Pro selon les conditions Anthropic en vigueur.
- Aucun stockage de mot de passe ou de token de session par l'application.
- Aucun appel direct à l'API Anthropic.
- Aucune facturation par token via une clé API.
- Arrêt propre en cas de limite d'utilisation.
- Reprise manuelle après retour de disponibilité.

Le quota exact ne doit pas être estimé ou inventé par l'application.

L'architecture doit être validée avec la version actuelle de Claude Code et les conditions du plan Pro avant d'implémenter l'orchestration automatisée.

## 4. Communication interne

Frontend vers Rust :
- Commandes Tauri.
- Événements Tauri.
- État des tâches.

Rust vers capture native :
- Pont Swift/Rust ou processus natif contrôlé.
- Communication IPC locale.
- Messages structurés.

Rust vers FFmpeg :
- Processus local contrôlé.
- Arguments construits par l'application.
- Aucun argument de commande arbitraire provenant de Claude.

Rust vers Claude :
- Processus Claude Code officiel.
- Répertoire de travail isolé.
- Outils autorisés.
- Sortie structurée.
- Validation des résultats.

## 5. Paramètres de performance

Profil standard :
- 1080p.
- 30 FPS.
- H.264.
- AAC.
- MP4.

Profil économique :
- 720p.
- 30 FPS.
- Encodage adapté à la charge CPU.

Le backend doit éviter de charger toutes les vidéos en mémoire.

Utiliser :
- Traitement par flux.
- Fichiers temporaires.
- File d'attente de composition.
- Limitation des processus concurrents.
- Nettoyage contrôlé des temporaires.

## 6. Dépendances à éviter

Ne pas introduire sans justification :
- Electron.
- Docker obligatoire.
- PostgreSQL.
- Redis.
- Services cloud obligatoires.
- Infrastructure serveur.
- Abonnement API IA.
- Système complexe de plugins.

## 7. Sécurité

- Permissions macOS explicites.
- Accès aux seuls dossiers autorisés.
- Séparation des répertoires de travail.
- Validation des chemins.
- Pas de shell libre pour Claude.
- Pas d'accès direct de Claude à SQLite.
- Validation stricte de l'EDL.
- Pas de suppression automatique des sources.
- Journaux sans secrets.

## 8. Décisions à confirmer avant développement

- Stratégie précise d'intégration Swift/Rust.
- Méthode de synchronisation des timestamps.
- Format temporaire des flux.
- Mode de distribution de FFmpeg.
- Méthode d'authentification et d'orchestration Claude Code compatible Pro.
- Gestion des permissions ScreenCaptureKit.
- Récupération après crash.
- Taille des modèles Whisper compatibles avec 8 Go de RAM.

Ces choix doivent être validés par un prototype technique avant le développement complet.