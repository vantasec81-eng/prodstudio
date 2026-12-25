# DESIGN.md
# Personal Course Studio — Design System

## 1. Direction artistique

Créer une application desktop de création et de production de formations vidéo avec une identité visuelle :

**Dark Premium – Black, Burnt Orange & Copper**

L'interface doit transmettre :
- Professionnalisme
- Élégance
- Puissance
- Créativité
- Simplicité
- Technologie

L'application doit ressembler à un véritable studio de production vidéo moderne, et non à un tableau de bord administratif classique.

### Principes fondamentaux

- Interface sombre par défaut.
- Orange brûlé comme couleur identitaire.
- Cuivre pour apporter une touche premium.
- Contrastes lisibles.
- Interface minimaliste et organisée.
- Animations discrètes et fluides.
- Aucune couleur violette.
- Éviter les effets lumineux excessifs.

---

## 2. Palette de couleurs officielle

### Couleurs principales

| Nom | Code | Utilisation |
|---|---|---|
| Deep Black | `#100D0B` | Fond principal |
| Dark Charcoal | `#191512` | Fond des panneaux |
| Burnt Orange | `#351407` | Orange très sombre |
| Deep Ember | `#6B2A0C` | Surfaces et éléments actifs |
| Copper | `#C45A24` | Couleur secondaire |
| Bright Orange | `#F07832` | Actions importantes |
| Warm White | `#F5F0EB` | Texte principal |
| Muted Gray | `#A69B93` | Texte secondaire |
| Border | `#30251F` | Bordures |

### Couleurs fonctionnelles

| État | Couleur |
|---|---|
| Succès | `#22C55E` |
| Attention | `#E9A23B` |
| Erreur | `#EF4444` |
| Information | `#38BDF8` |

### Règle d'utilisation

- 75 % : surfaces sombres.
- 20 % : surfaces intermédiaires.
- 5 % : accents lumineux.

L'orange lumineux doit être réservé aux actions importantes, aux indicateurs et aux éléments interactifs.

---

## 3. Typographie

Police principale : **Inter**

Polices de secours :
- SF Pro Display
- SF Pro Text
- Arial

### Hiérarchie

| Élément | Taille |
|---|---|
| Grand titre | 28–32 px |
| Titre de section | 20–24 px |
| Sous-titre | 16–18 px |
| Texte normal | 13–15 px |
| Métadonnées | 11–12 px |

Utiliser des graisses de police modérées. Éviter les textes trop gras et les majuscules excessives.

---

## 4. Structure générale de l'application

L'interface utilise une navigation latérale fixe et une zone de travail principale.

### Sidebar

Éléments de navigation :

1. Accueil
2. Enregistrement
3. Mes cours
4. Post-production
5. Paramètres

En bas :
- Statut de Claude Code
- Espace disque disponible
- Version de l'application

### Style de la sidebar

- Fond : `#100D0B`
- Bordure droite : `#30251F`
- Texte inactif : `#A69B93`
- Élément actif : fond `#351407`
- Indicateur actif : `#F07832`
- Icônes simples et cohérentes.

---

## 5. Dashboard — Accueil

L'accueil doit permettre de commencer rapidement une nouvelle formation.

### Contenu

- Message de bienvenue.
- Bouton principal « Nouvel enregistrement ».
- Derniers cours enregistrés.
- Projets en attente de post-production.
- Espace disque disponible.
- État de Claude Code.

### Carte principale

Le bouton « Nouvel enregistrement » doit être l'élément visuellement dominant.

Style :
- Fond orange brûlé.
- Texte blanc chaud.
- Icône de caméra.
- Coins arrondis.
- Effet de survol discret.

Les cartes doivent utiliser des surfaces anthracite, des bordures subtiles et des ombres très légères.

---

## 6. Écran de configuration d'enregistrement

Créer une interface simple en deux zones :

### Zone gauche : configuration

- Sélection de l'écran ou de la fenêtre.
- Sélection de la webcam.
- Sélection du microphone.
- Résolution vidéo.
- Fréquence d'images.
- Position de la webcam.
- Nom du cours.

### Zone droite : aperçu

Afficher un aperçu en direct de :
- L'écran sélectionné.
- La webcam en incrustation.
- Le cadrage final.

### Bouton principal

« Commencer l'enregistrement »

Utiliser Bright Orange `#F07832` pour le bouton principal.

---

## 7. Webcam en incrustation

La webcam apparaît dans un petit cadre superposé à l'écran.

### Apparence

- Coins arrondis.
- Bordure subtile.
- Ombre légère.
- Fond sombre.
- Redimensionnement possible.
- Déplacement dans les quatre coins.

Position par défaut : en bas à droite.

Pendant l'enregistrement, conserver une interface discrète pour ne pas gêner la lecture du contenu.

---

## 8. Écran d'enregistrement

L'écran d'enregistrement doit être épuré.

### Éléments visibles

- Aperçu vidéo.
- Webcam incrustée.
- Chronomètre.
- Indicateur microphone.
- Indicateur de capture écran.
- Pause.
- Reprise.
- Arrêt.

### État d'enregistrement

Utiliser un indicateur rouge discret pour signaler que l'enregistrement est actif.

Le bouton d'arrêt doit être facilement accessible.

Éviter les animations qui consomment inutilement les ressources du Mac.

---

## 9. Bibliothèque — Mes cours

Afficher les cours sous forme de cartes visuelles.

Chaque carte contient :
- Miniature vidéo.
- Nom du cours.
- Date de création.
- Durée.
- Taille du fichier.
- Statut de post-production.

### Actions

- Lire la vidéo.
- Renommer.
- Ouvrir le dossier.
- Lancer la post-production.
- Supprimer avec confirmation.

Prévoir une recherche et un filtrage par statut.

---

## 10. Post-production avec Claude

Créer une interface de travail inspirée d'un studio de montage.

### Organisation

Zone principale :
- Lecteur vidéo.
- Aperçu du montage.
- Transcription.

Panneau latéral :
- Analyse de Claude.
- Coupures proposées.
- Chapitres.
- Sous-titres.
- Progression des tâches.

### États visuels

- En attente.
- Transcription en cours.
- Analyse par Claude.
- Plan de montage disponible.
- Validation nécessaire.
- Montage en cours.
- Export en cours.
- Terminé.
- Limite Claude atteinte.

### Validation humaine

Les modifications proposées doivent être présentées clairement.

L'utilisateur doit pouvoir :
- Accepter une modification.
- Refuser une modification.
- Modifier une proposition.
- Valider le montage final.

Ne jamais modifier ou supprimer automatiquement l'enregistrement original.

---

## 11. Paramètres

Organiser les paramètres par catégories.

### Caméra
- Caméra sélectionnée.
- Résolution.
- Aperçu.
- Position et taille de l'incrustation.

### Microphone
- Périphérique audio.
- Volume d'entrée.
- Test du microphone.

### Capture écran
- Écran ou fenêtre.
- Résolution.
- Fréquence d'images.

### Qualité vidéo
- 720p.
- 1080p.
- 30 FPS.
- Qualité d'export.

### Stockage
- Dossier des enregistrements.
- Espace disponible.
- Gestion des fichiers temporaires.

### Claude Code
- Statut de connexion.
- Vérification de disponibilité.
- Démarrage du traitement.
- État des tâches.
- Gestion des interruptions liées aux limites d'utilisation.

Ne jamais afficher une quantité de quota inventée.

### Confidentialité
- Stockage local.
- Gestion des fichiers.
- Autorisations macOS.
- Aucune transmission cloud sans accord explicite.

---

## 12. Boutons et composants

### Bouton principal

- Fond : `#F07832`
- Texte : `#100D0B`
- Rayon : 10 px
- Hauteur : 42–46 px

### Bouton secondaire

- Fond : `#30251F`
- Texte : `#F5F0EB`
- Bordure subtile.

### Bouton destructif

- Fond sombre.
- Accent rouge `#EF4444`.
- Confirmation obligatoire.

### Champs de saisie

- Fond : `#191512`
- Bordure : `#30251F`
- Texte : `#F5F0EB`
- Focus : `#C45A24`

### Cartes

- Fond : `#191512`
- Bordure : `#30251F`
- Rayon : 12–16 px
- Espacement intérieur confortable.

---

## 13. Animations et interactions

Utiliser des animations discrètes.

### Transitions

- Durée : 150–250 ms.
- Apparition progressive des panneaux.
- Hover léger sur les cartes.
- Transitions douces entre les pages.

### Effets autorisés

- Légère variation de luminosité.
- Ombre douce.
- Progression animée.
- Indicateur de chargement.
- Micro-interactions sur les boutons.

### À éviter

- Animations excessives.
- Effets néon permanents.
- Dégradés multicolores.
- Transitions longues.
- Animations inutiles pendant l'enregistrement.

---

## 14. États vides, erreurs et chargement

Chaque écran doit prévoir :

### État vide

Exemple : aucune vidéo enregistrée.

Afficher :
- Une illustration simple.
- Un message explicatif.
- Une action principale.

### Chargement

Utiliser :
- Skeleton loaders.
- Indicateurs de progression.
- Messages d'état précis.

### Erreur

Afficher :
- Une explication compréhensible.
- Une action de récupération.
- Une possibilité de réessayer.

Ne jamais masquer silencieusement une erreur d'enregistrement ou de sauvegarde.

---

## 15. Accessibilité et ergonomie

- Contraste suffisant entre texte et arrière-plan.
- Textes lisibles.
- Icônes accompagnées de libellés lorsque nécessaire.
- Navigation au clavier.
- États de focus visibles.
- Zones cliquables confortables.
- Ne pas utiliser uniquement la couleur pour communiquer un état.

---

## 16. Fenêtre desktop

L'application doit être conçue pour macOS.

### Dimensions

- Largeur minimale : 1100 px.
- Hauteur minimale : 700 px.
- Taille recommandée : 1440 × 900 px.

L'interface doit rester utilisable sur un écran de MacBook 13 pouces.

La navigation latérale doit pouvoir être réduite si l'espace disponible devient insuffisant.

---

## 17. Règles de cohérence visuelle

1. Ne jamais introduire de violet.
2. Ne pas multiplier les couleurs d'accent.
3. Utiliser l'orange lumineux avec parcimonie.
4. Conserver des fonds très sombres.
5. Respecter une hiérarchie visuelle claire.
6. Utiliser les mêmes rayons de bordure dans toute l'application.
7. Maintenir une cohérence entre les icônes.
8. Favoriser la simplicité plutôt que la décoration.
9. Privilégier la fluidité sur les animations spectaculaires.
10. Toujours préserver la lisibilité.

---

## 18. Résultat attendu

Personal Course Studio doit donner l'impression d'utiliser un studio vidéo professionnel, compact et moderne.

L'utilisateur doit pouvoir :
- Configurer sa caméra et son microphone.
- Capturer son écran.
- Enregistrer ses formations.
- Retrouver ses vidéos.
- Lancer la post-production avec Claude.
- Valider les modifications.
- Exporter ses cours en MP4.

**Identité finale : Deep Black + Burnt Orange + Copper.**

Une interface premium, minimaliste, chaleureuse et technologique.