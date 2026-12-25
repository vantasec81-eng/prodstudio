# PRD — Personal Course Studio

**Version :** 1.0  
**Type :** Application desktop personnelle  
**Plateforme cible :** macOS Apple Silicon (M1 en priorité)  
**Langue de l'interface :** Français  
**Positionnement :** Studio personnel d'enregistrement et de production de formations vidéo.

## 1. Vision du produit

Personal Course Studio est une application desktop qui permet à un formateur de produire des cours vidéo sans maîtriser des logiciels complexes comme OBS Studio.

L'utilisateur doit pouvoir :
1. Ouvrir l'application.
2. Sélectionner son écran ou une fenêtre.
3. Vérifier sa webcam et son microphone.
4. Positionner son visage dans un petit cadre flottant.
5. Commencer l'enregistrement.
6. Terminer et obtenir automatiquement une vidéo MP4.
7. Confier le montage à Claude Code, connecté à son abonnement Claude Pro.

L'application est personnelle et locale. Elle n'est pas conçue comme un SaaS commercial.

## 2. Objectifs principaux

- Simplifier radicalement l'enregistrement de cours.
- Capturer simultanément écran, webcam et microphone.
- Produire une vidéo finale fusionnée automatiquement.
- Conserver l'original et les ressources nécessaires à la récupération.
- Déléguer la post-production à Claude.
- Produire des cours de qualité professionnelle avec un budget logiciel maîtrisé.

## 3. Utilisateurs

Un seul utilisateur principal : le propriétaire de l'application.

Il souhaite enseigner notamment :
- Informatique et cybersécurité.
- Réseaux et Linux.
- Développement et outils numériques.
- Docker et DevSecOps.
- Bureautique et logiciels professionnels.

Aucune gestion multi-utilisateur n'est nécessaire.

## 4. Fonctionnalités

### F01 — Tableau de bord

- Bouton « Nouvel enregistrement ».
- Liste des derniers cours.
- Accès aux projets.
- État du stockage disponible.
- Accès aux paramètres.

### F02 — Préparation

- Sélection de l'écran complet.
- Sélection d'une fenêtre lorsque disponible.
- Sélection de la webcam.
- Sélection du microphone.
- Aperçu webcam.
- Test du microphone avec indicateur de niveau.
- Sélection de la résolution et du FPS.
- Choix du nom du cours.
- Vérification des permissions macOS.

### F03 — Webcam incrustée

- Webcam affichée dans un petit cadre sur l'écran.
- Déplacement dans les quatre coins.
- Taille ajustable.
- Forme rectangulaire ou coins arrondis.
- Position mémorisée pour les prochains enregistrements.

Le positionnement choisi avant le démarrage reste fixe pendant le MVP.

### F04 — Enregistrement

- Démarrer.
- Pause.
- Reprendre.
- Terminer.
- Chronomètre.
- Indicateur de capture.
- Indicateur microphone.
- Gestion des erreurs.
- Préservation des fichiers temporaires en cas d'interruption.

### F05 — Composition automatique

Après l'arrêt :
- Synchroniser écran, webcam et microphone.
- Composer l'incrustation webcam.
- Produire un MP4 H.264/AAC.
- Vérifier que le fichier final est lisible.
- Conserver les pistes sources jusqu'à validation du résultat.

### F06 — Bibliothèque

- Liste des enregistrements.
- Miniature.
- Nom du cours.
- Date.
- Durée.
- Taille.
- État de composition.
- Lecture vidéo.
- Renommage.
- Ouverture du dossier local.
- Suppression avec confirmation.

### F07 — Préparation de post-production

- Envoyer un projet vers Claude.
- Transcrire localement avec Whisper.cpp.
- Générer une transcription horodatée.
- Préparer un dossier de travail isolé.
- Afficher la progression des tâches.
- Présenter les propositions de montage.

### F08 — Montage assisté par Claude

Claude doit pouvoir :
- Analyser la transcription.
- Identifier les silences inutiles.
- Identifier les répétitions.
- Repérer les erreurs de formulation.
- Proposer des coupes.
- Proposer une introduction.
- Générer les titres de chapitres.
- Préparer les sous-titres.
- Produire un plan de montage structuré.
- Demander validation avant application.

Le montage final est réalisé par FFmpeg selon un plan validé.

### F09 — Export

- MP4 1080p.
- Profil 720p facultatif.
- Audio AAC.
- Miniature de la vidéo.
- Export dans un dossier choisi.
- Conservation de l'original.

## 5. Gestion de Claude Pro

L'application utilise l'installation officielle de Claude Code et l'authentification du compte personnel de l'utilisateur.

Règles :
- Pas d'API Anthropic dans le workflow standard.
- Pas de clé API obligatoire.
- Pas de facturation API parallèle.
- Pas de compte Claude créé pour l'application.
- Pas de stockage des identifiants Claude.
- L'utilisateur s'authentifie directement auprès de Claude Code.
- Les limites de l'abonnement sont respectées.
- Si le quota est atteint, la tâche s'arrête proprement.
- Aucun passage automatique à une API payante.
- L'utilisateur peut reprendre une tâche après récupération de l'accès.

L'application doit afficher :
- Claude Code installé ou non.
- Session authentifiée ou non.
- Tâche en cours.
- Progression.
- État d'attente.
- Erreur éventuelle.
- Action de reprise.

Le logiciel ne doit jamais prétendre connaître le quota exact si Claude ne fournit pas cette information de manière officielle et fiable.

## 6. Architecture de post-production

1. Création d'un projet de montage.
2. Transcription locale.
3. Transmission à Claude du contexte, de la transcription et des métadonnées nécessaires.
4. Analyse.
5. Création d'un Edit Decision List (EDL).
6. Validation humaine.
7. Vérification du plan par l'application.
8. Exécution des opérations autorisées par FFmpeg.
9. Prévisualisation.
10. Export final.

Claude ne modifie jamais l'original.

## 7. Interface et design

Direction artistique :
- Premium.
- Moderne.
- Minimaliste.
- Très simple.
- Interface sombre.

Palette :
- Violet principal : #261A66
- Violet lumineux : #7454E8
- Orange : #EF5F18
- Blanc : #FFFFFF
- Fond sombre : #111018
- Surface : #1B1925

L'interface doit éviter les panneaux techniques complexes.

Navigation :
- Accueil.
- Studio d'enregistrement.
- Mes cours.
- Post-production.
- Paramètres.

## 8. Contraintes techniques

- MacBook M1, 8 Go de RAM comme machine de référence.
- Fonctionnement local.
- Pas de serveur obligatoire.
- Pas d'abonnement propre au logiciel.
- Pas de compte utilisateur.
- Pas de synchronisation cloud obligatoire.
- Préservation des fichiers sources.
- Gestion des autorisations macOS.
- Performance maîtrisée pendant les captures.

Résolution initiale recommandée : 1080p à 30 FPS, avec possibilité de 720p.

## 9. Hors périmètre MVP

- Streaming.
- Montage multipiste avancé.
- Collaboration.
- Publication automatique sur les réseaux sociaux.
- Application mobile.
- Hébergement cloud.
- Génération vidéo IA.
- Plateforme commerciale de cours.
- Paiement et gestion d'apprenants.

## 10. Critères d'acceptation

Le MVP est validé lorsque :

1. L'utilisateur peut choisir son écran.
2. L'écran et la webcam sont capturés simultanément.
3. Le microphone fonctionne.
4. Le visage apparaît en incrustation.
5. La pause et la reprise fonctionnent.
6. La synchronisation est correcte.
7. Le MP4 est produit automatiquement.
8. Le fichier final est lisible.
9. Les fichiers sources permettent une récupération.
10. L'application reste utilisable sur Mac M1 8 Go.
11. Claude Code peut recevoir un projet autorisé.
12. Claude produit un plan de montage validable.
13. Le montage est exécuté uniquement après validation.
14. Aucun appel à l'API payante Anthropic n'est effectué dans le workflow Pro.

## 11. Priorités

**P0 — Obligatoire**
- Capture écran.
- Webcam.
- Microphone.
- Incrustation.
- Enregistrement.
- Pause/reprise.
- Composition MP4.
- Bibliothèque locale.

**P1 — Post-production**
- Whisper.cpp.
- Intégration Claude Code Pro.
- EDL.
- Validation des coupes.
- Montage FFmpeg.
- Sous-titres.

**P2 — Améliorations**
- Modèles d'introduction.
- Génération de miniatures.
- Habillage graphique.
- Intégration Canva.
- Presets de cours.

## 12. Définition du succès

L'utilisateur doit pouvoir passer de l'ouverture de l'application à un enregistrement en moins de 30 secondes lorsque les périphériques et permissions sont déjà configurés.

Il doit pouvoir terminer un cours et obtenir un MP4 sans utiliser OBS Studio ni manipuler manuellement FFmpeg.