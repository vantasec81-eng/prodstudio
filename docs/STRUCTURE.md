# STRUCTURE — Personal Course Studio

## 1. Architecture générale

Application desktop locale, organisée en modules indépendants.

Architecture recommandée :

- Frontend : React + TypeScript.
- Desktop : Tauri 2.
- Backend : Rust.
- Capture native macOS : ScreenCaptureKit, AVFoundation et CoreAudio.
- Composition : FFmpeg.
- Transcription : Whisper.cpp.
- Assistant : Claude Code CLI.
- Données : SQLite.
- Fichiers : stockage local.

Le frontend ne gère pas directement les opérations sensibles de capture ou de fichiers. Il communique avec Rust via des commandes Tauri contrôlées.

## 2. Arborescence cible

```text
personal-course-studio/
│
├── src/
│   ├── app/
│   │   ├── App.tsx
│   │   ├── router.tsx
│   │   └── providers/
│   │
│   ├── components/
│   │   ├── layout/
│   │   ├── ui/
│   │   ├── media/
│   │   └── feedback/
│   │
│   ├── modules/
│   │   ├── dashboard/
│   │   ├── recording/
│   │   │   ├── components/
│   │   │   ├── hooks/
│   │   │   ├── services/
│   │   │   ├── types/
│   │   │   └── pages/
│   │   │
│   │   ├── library/
│   │   ├── projects/
│   │   ├── post-production/
│   │   ├── export/
│   │   └── settings/
│   │
│   ├── services/
│   │   ├── recording-api.ts
│   │   ├── project-api.ts
│   │   └── claude-api.ts
│   │
│   ├── stores/
│   ├── types/
│   └── styles/
│
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   │
│   │   ├── commands/
│   │   │   ├── recording.rs
│   │   │   ├── devices.rs
│   │   │   ├── projects.rs
│   │   │   ├── media.rs
│   │   │   └── claude.rs
│   │   │
│   │   ├── recording/
│   │   │   ├── manager.rs
│   │   │   ├── screen.rs
│   │   │   ├── webcam.rs
│   │   │   ├── microphone.rs
│   │   │   ├── synchronizer.rs
│   │   │   └── recovery.rs
│   │   │
│   │   ├── media/
│   │   │   ├── composer.rs
│   │   │   ├── ffmpeg.rs
│   │   │   ├── validator.rs
│   │   │   └── thumbnail.rs
│   │   │
│   │   ├── claude/
│   │   │   ├── supervisor.rs
│   │   │   ├── process.rs
│   │   │   ├── protocol.rs
│   │   │   ├── permissions.rs
│   │   │   ├── workspace.rs
│   │   │   └── tasks.rs
│   │   │
│   │   ├── transcription/
│   │   │   ├── whisper.rs
│   │   │   └── subtitles.rs
│   │   │
│   │   ├── database/
│   │   │   ├── connection.rs
│   │   │   ├── migrations/
│   │   │   └── repositories/
│   │   │
│   │   ├── filesystem/
│   │   ├── security/
│   │   └── errors/
│   │
│   ├── capabilities/
│   ├── permissions/
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── resources/
│   ├── ffmpeg/
│   ├── whisper/
│   ├── fonts/
│   └── templates/
│
├── docs/
│   ├── PRD.md
│   ├── STRUCTURE.md
│   ├── STACK.md
│   ├── CLAUDE.md
│   └── decisions/
│
├── tests/
│   ├── frontend/
│   ├── backend/
│   └── integration/
│
├── scripts/
│
├── .gitignore
├── package.json
├── tsconfig.json
└── README.md
```

Cette structure est une cible logique. Elle ne signifie pas que tous les fichiers doivent être créés dès le départ.

## 3. Flux d'enregistrement

```text
Recording UI
    |
    v
Tauri Recording Commands
    |
    v
Recording Manager
    |
    +---- ScreenCaptureKit
    |
    +---- AVFoundation
    |
    +---- CoreAudio
    |
    v
Timestamped Media Streams
    |
    v
Temporary Recording Workspace
    |
    v
Media Synchronizer
    |
    v
FFmpeg Composer
    |
    v
MP4 Validator
    |
    v
Local Library
```

## 4. Flux Claude

```text
Completed Course
      |
      v
Create Post-Production Project
      |
      v
Whisper.cpp Transcription
      |
      v
Claude Code Supervisor
      |
      v
Claude Analysis
      |
      v
Edit Decision List
      |
      v
Rust Validation
      |
      v
User Approval
      |
      v
FFmpeg Execution
      |
      v
Final Course Video
```

## 5. Stockage local

Répertoire applicatif recommandé :

```text
~/Movies/PersonalCourseStudio/
│
├── Recordings/
│   └── course-id/
│       ├── source/
│       ├── final/
│       └── metadata.json
│
├── Projects/
│   └── course-id/
│       ├── transcript/
│       ├── claude/
│       ├── edits/
│       ├── subtitles/
│       └── exports/
│
└── Thumbnails/
```

Les ressources temporaires doivent être isolées par session.

La vidéo source ne doit jamais être écrasée par un export.

## 6. Modèle de données conceptuel

### courses
- id
- title
- description
- created_at
- updated_at
- status

### recording_sessions
- id
- course_id
- started_at
- ended_at
- duration_ms
- status
- resolution
- fps
- webcam_position

### media_assets
- id
- course_id
- session_id
- asset_type
- file_path
- size_bytes
- duration_ms
- created_at

### post_production_jobs
- id
- course_id
- status
- provider
- started_at
- completed_at
- error_code

### edit_decisions
- id
- course_id
- decision_version
- content_json
- approved_at
- created_at

### exports
- id
- course_id
- file_path
- format
- resolution
- status
- created_at

## 7. Gestion des états

Enregistrement :

```text
IDLE
  |
PREPARING
  |
RECORDING
  |
PAUSED
  |
FINALIZING
  |
COMPOSING
  |
VALIDATING
  |
COMPLETED
```

Une erreur peut conduire vers :

```text
RECOVERABLE_ERROR
FATAL_ERROR
RECOVERY_REQUIRED
```

Post-production :

```text
PENDING
TRANSCRIBING
ANALYZING
PLAN_READY
AWAITING_APPROVAL
EDITING
EXPORTING
COMPLETED
PAUSED_LIMIT
FAILED
```

## 8. Principes d'architecture

- Séparation claire du frontend et des opérations natives.
- Aucun accès libre au système de fichiers.
- Chaque session possède son propre espace temporaire.
- Les opérations longues sont asynchrones.
- Progression communiquée à l'interface.
- Erreurs explicites et récupérables.
- Conservation des originaux.
- Validation des opérations de montage.
- Claude n'a jamais un accès illimité au système.
- Les exports sont reproductibles à partir des sources et décisions validées.