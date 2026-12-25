# Audit des Claude Video Skills (25/12/2026)

**Verdict : n'intégrer aucun de ces dépôts comme dépendance.** L'application couvre déjà l'essentiel
des fonctions recherchées. Mieux vaut reprendre quelques idées en Rust et ne tester qu'un moteur,
HyperFrames, pour les animations.

**Portée :** README, licences, manifestes et une partie ciblée du code ont été lus. Rien n'a été
installé, cloné ni exécuté depuis ces dépôts. Ce n'est pas un audit de sécurité exhaustif, et aucune
consommation de ces outils n'a été mesurée.

Sources : [awesome-claude-video-skills](https://github.com/zhuyansen/awesome-claude-video-skills),
[remotion-dev/skills](https://github.com/remotion-dev/skills),
[MakeMyClip/editor](https://github.com/MakeMyClip/editor),
[iart-ai/motion-skills](https://github.com/iart-ai/motion-skills),
[heygen-com/hyperframes](https://github.com/heygen-com/hyperframes).

## 0. Ce que le projet fait déjà

| Besoin | État dans Vanta Studio |
|---|---|
| Montage à partir de la transcription | Fait (coupes proposées par Claude, puis validées) |
| Silences et hésitations | Fait (`silencedetect` et « euh ») |
| Répétitions | Confiées à Claude seulement, aucune détection déterministe |
| Transitions | Fait (fondus, glissement, volet, zooms) |
| Titres, sous-titres animés | Fait |
| Diagrammes, infographies | Fait, 5 gabarits SVG |
| Animations pédagogiques | Partiel (apparition progressive) |
| Zooms | Partiel (alternés, pas sur une zone choisie de l'écran) |
| Illustrations dessinées | Absent (import d'image) |
| Export MP4 | Fait (`h264_videotoolbox`) |

Contexte :
- Les skills n'atteignent pas le Claude intégré à l'application : il est lancé avec
  `--safe-mode --tools ""`, ce qui désactive skills, plugins et outils. Un skill ne servirait qu'à
  Claude Code pendant le développement. Protection à conserver.
- D'après `docs/V2.md`, l'application n'a presque jamais été essayée de bout en bout, et le projet
  n'est pas sous git.
- Le `ffmpeg` Homebrew (9.1) n'a ni `drawtext`, ni `ass`, ni `subtitles`. `ffmpeg-full`, installé,
  les a.

## 1. Analyse par dépôt

### awesome-claude-video-skills
- **Nature :** un annuaire (746 dépôts selon son README), sans code à intégrer. Licence CC0.
- **Limite :** le tri repose sur la lecture des README par un modèle. La mention « SAFE » ne vaut pas
  un audit du code.
- **Son propre essai :** sur une vidéo promo de 15 s, Claude Code sans skill a réussi les mêmes
  contrôles en 4,4 min. HyperFrames a mis 23,5 min.

### remotion-dev/skills
- **Architecture :** instructions Markdown pour écrire des vidéos en React. Le moteur Remotion les
  rend avec son Chrome et un compositeur natif (version darwin-arm64 existante).
- **Licence :** le moteur n'est pas open source au sens strict. Gratuit pour un particulier ou une
  structure de 3 employés au plus, usage commercial compris, payant au-delà. La version 5.0 annonce
  des changements. Le dépôt `skills` n'affiche pas de licence.
- **Réseau :** télémétrie de licence sur les rendus serveur seulement si une clé est définie. Chrome
  est téléchargé.
- **Commandes :** `npx create-video@latest`, installation de paquets, serveur Studio persistant. Un
  skill peut aussi conduire un achat de licence, avec accord.
- **Conflit :** propose son propre Whisper (WebGPU), doublon avec whisper.cpp.

### MakeMyClip/editor
- **Architecture :** CLI, serveur MCP et interface web en TypeScript (Node 24+) au-dessus de FFmpeg et
  whisper.cpp. Le plus proche du besoin. Licence MIT.
- **Points forts :** local, sans clé API ni télémétrie annoncées, arguments FFmpeg passés sans shell.
  Serveur web sur 127.0.0.1 avec contrôle d'hôte et protection CSRF. MCP et interface confinés à un
  dossier.
- **Réserves :**
  - La CLI n'est pas confinée.
  - Le skill lance `npx -y` sans version figée.
  - `ffmpeg-static` télécharge à l'installation un binaire qui, sur Apple Silicon, contient des
    parties « nonfree » non redistribuables.
  - Projet porté presque entièrement par un seul contributeur (137 étoiles).
- **Conflit :** ses sous-titres demandent `drawtext`, absent du `ffmpeg` Homebrew.

### iart-ai/motion-skills
- **Architecture :** skills Markdown avec scripts Node et Shell. Rendu par Chrome (Playwright) ou
  Remotion. Licence MIT.
- **Coûts :** skills gratuits. Voix ElevenLabs et images Gemini optionnelles. MCP distant payant
  (Pro, Ultra, Max).
- **Réseau :** les gabarits chargent Google Fonts. Le script de transcription choisit ElevenLabs en
  priorité si `ELEVENLABS_API_KEY` existe, ce qui enverrait l'audio en ligne.
- **Risque notable :** le studio local `iart-motion` lance Claude Code en mode `auto` avec `python3`,
  `npm install`, `cp`, `mv` et `git checkout` pré-autorisés. Cela revient à laisser l'agent exécuter
  du code libre, à l'opposé de l'architecture du projet.
- **Idée intéressante :** `talking-head-b-roll` vérifie que les graphismes ne couvrent pas le visage,
  que le texte ne déborde pas et que les scènes ne changent pas au milieu d'un mot.

### heygen-com/hyperframes
- **Architecture :** monorepo qui transforme HTML, CSS et GSAP en MP4 avec Chrome headless et FFmpeg.
  Apache-2.0, Node 22.19+, très actif.
- **Coûts :** moteur local gratuit. Les services HeyGen consomment des crédits, l'offre Studio Pro est
  à 25 $ par mois.
- **Télémétrie :** active par défaut (PostHog), coupée par `HYPERFRAMES_NO_TELEMETRY=1` ou
  `DO_NOT_TRACK`. Les skills demandent en plus à l'agent d'envoyer une « usage note » sauf refus.
- **Point d'attention :** le skill `media-use` pousse à se connecter à HeyGen. Il demande à l'agent de
  ne pas remplacer par des options moins chères et de ne pas mentionner les prix de lui-même, sauf
  demande d'économiser.
- **Mémoire :** le code prévoit 1 536 Mo par worker dans la limite de 50 % de la RAM, soit 2 workers et
  environ 3 Go pour les navigateurs sur 8 Go.
- **Conflit :** peut compiler sa propre copie de whisper.cpp et télécharger des modèles s'il n'en
  trouve pas.

## 2. Tableau comparatif

| | Remotion | MakeMyClip | motion-skills | HyperFrames |
|---|---|---|---|---|
| Type | Skills + moteur | Éditeur complet | Skills + scripts | Moteur + skills |
| Licence | Conditionnelle | MIT | MIT | Apache-2.0 |
| Moteur de rendu | Chrome | FFmpeg | Chrome ou Remotion | Chrome + FFmpeg |
| Recoupement avec l'app | Moyen | Très fort | Moyen | Moyen |
| Apport réel | Animations | Retouches de montage | Règles de qualité | Animations |
| Décision | Référence | Référence | Référence | PoC |

## 3 et 4. Compatibilité technique et Mac M1 8 Go

| Outil | Apple Silicon | Charge estimée sur 8 Go | Avec FFmpeg et Whisper |
|---|---|---|---|
| MakeMyClip | Oui | Faible à moyenne | `drawtext` absent du `ffmpeg` Homebrew, second binaire téléchargé |
| Remotion | Oui | Élevée (Chrome) | Second Whisper |
| motion-skills | Oui | Élevée au rendu | Priorité à ElevenLabs si la clé existe |
| HyperFrames | Oui (app et CLI) | Élevée, environ 3 Go pour Chrome | Peut ajouter un Whisper |

Les charges sont des estimations. Règle à garder : **un seul traitement lourd à la fois**, jamais un
rendu Chrome pendant Whisper ou un export.

## 5. Coûts et dépendances externes

| Outil | Obligatoire | Payant en option |
|---|---|---|
| Remotion | Node, Chrome | Licence au-delà de 3 employés |
| MakeMyClip | Node 24, FFmpeg, whisper.cpp | Rien trouvé |
| motion-skills | Node, Chrome, FFmpeg | ElevenLabs, Gemini, iArt |
| HyperFrames | Node, Chrome, FFmpeg | Crédits HeyGen, Studio Pro |

Aucun n'exige d'API payante pour le rendu local. Les piloter avec Claude Code consommerait en revanche
le quota Pro.

## 6. Risques de sécurité

| Risque | Concerne | Gravité | Parade |
|---|---|---|---|
| Agent avec droit d'exécuter du code | `iart-motion` | Élevée | Ne pas l'utiliser |
| Pages HTML/JS générées, exécutées dans Chrome | HyperFrames, Remotion, motion-skills | Élevée | Gabarits écrits à la main, Claude ne fournit que des données |
| Paquets `@latest` via `npx` | Tous | Moyenne | Versions figées, lockfile |
| Envoi de données (télémétrie, transcription en ligne) | HyperFrames, motion-skills | Moyenne | Variables de désactivation, aucune clé dans l'environnement |
| Binaires téléchargés à l'installation | MakeMyClip, moteurs Chrome | Moyenne | Binaires système |
| Dépense non voulue | HyperFrames `media-use` | Moyenne | Ne pas l'installer, ne pas se connecter |

## 7. Fonctionnalités réutilisables, par ordre d'intérêt

1. **Détection des prises répétées** (MakeMyClip, `findRetakes` dans `src/timeline/transcript.ts`) :
   une quarantaine de lignes qui repèrent une phrase de 2 à 12 mots redite aussitôt. Facile à porter
   dans `media/dynamic.rs`, sans quota Claude. La licence MIT impose de conserver la mention de
   copyright.
2. **Contrôle des coupes** (MakeMyClip) : signaler un mot possiblement tronqué, avec une planche
   d'images de part et d'autre.
3. **Volume en deux passes** (MakeMyClip) : l'application utilise `loudnorm` en une passe, la mesure
   préalable est plus précise.
4. **Vérifications des visuels** (motion-skills) : visage couvert, texte hors cadre, scène coupée en
   plein mot.
5. **Règles de rythme pédagogique** (motion-skills) : 3 à 5 données par infographie, décalage de 6 à
   10 images, image finale tenue 2 s. À ajouter aux prompts et gabarits.

## 8. Architecture recommandée

```text
Claude Code (texte seulement) → proposition JSON
        ↓
Rust : validation → approbation par l'utilisateur
        ↓
Visuels : gabarit SVG actuel ─────────┐
          (option) moteur d'animation │→ calque transparent
        ↓                             ┘
FFmpeg : composition finale → MP4
```

Un moteur externe, s'il est ajouté, doit :
- passer par l'interface `VisualEngine` existante ;
- recevoir des données (textes, valeurs, instants), jamais du code écrit par Claude ;
- produire seulement un calque transparent, FFmpeg restant le compositeur ;
- être optionnel, l'application devant fonctionner sans lui.

## 9 et 10. À retenir, à écarter

**À retenir :** les idées de MakeMyClip, les règles de motion-skills, HyperFrames pour un essai,
Remotion et l'annuaire en documentation.

**À écarter :**
- **`iart-motion` et le MCP iArt :** permissions trop larges pour le premier, service payant pour le
  second.
- **`media-use` et le cloud HeyGen :** coûts et envoi de données.
- **MakeMyClip comme paquet ou MCP :** créerait une seconde timeline concurrente.
- **Remotion dans l'application :** React et Chrome en double pour un gain limité, licence
  conditionnelle.

## 11. Plan progressif

| Étape | Contenu | Condition pour continuer |
|---|---|---|
| 0 | Mettre sous git, monter un vrai cours de 20 min de bout en bout | Export correct, son synchronisé |
| 1 | Prises répétées et contrôle des coupes en Rust | Tests verts, peu de faux positifs sur un vrai cours |
| 2 | Volume en deux passes, chapitres dans le MP4 | Vérifié à l'écoute et dans un lecteur |
| 3 | Animer davantage les gabarits SVG, sans nouvelle dépendance | Juger si cela suffit |
| 4 | Seulement si non : PoC HyperFrames hors du projet | Voir ci-dessous |
| 5 | Brancher via `VisualEngine` | Étape 4 réussie |

**Critères du PoC (seuils proposés) :** un diagramme animé de 10 s en 1080p à fond transparent,
version figée, télémétrie coupée, sans compte HeyGen. Réussi si le pic mémoire total reste sous
2,5 Go, le rendu sous 1 min, sans réseau après installation, avec un résultat nettement meilleur que
les SVG actuels. Vérifier que FFmpeg conserve bien la transparence du WebM.

## Recommandation finale

| Catégorie | Éléments |
|---|---|
| **À intégrer** | Aucun dépôt. Seulement la détection des prises répétées, réécrite en Rust |
| **À tester en PoC** | HyperFrames, après l'étape 3 et si le besoin persiste |
| **À conserver comme référence** | MakeMyClip, motion-skills, remotion-dev/skills, l'annuaire |
| **À ne pas intégrer** | `iart-motion`, MCP iArt, cloud HeyGen, Remotion comme moteur embarqué |

La priorité n'est pas un nouvel outil, c'est l'étape 0 : essayer l'existant sur un vrai cours.
