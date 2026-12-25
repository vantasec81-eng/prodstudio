# Module « Animations et transitions » (24/12/2026)

Demande : `docs/MODULE-TRANSITIONS.md`. **Statut : construit ; non essayé dans la fenêtre de l'application.**

## Choix
- **La durée ne change jamais.** Une transition est un calque posé sur la vidéo : noir (ouverture,
  fermeture) ou dernière image du plan précédent (fondu enchaîné, glissement, volet, zooms). Sous-titres,
  titres et visuels restent synchrones sans recalcul.
- **Pas de vrai crossfade audio** : il faudrait chevaucher deux passages (désynchronisation) ou rejouer
  du son retiré. « Fondu du son » descend puis remonte (0,3 s au plus) ; par défaut la voix est intacte.
- « Coupe franche » ne produit aucun filtre ; la décision reste inscrite dans la liste de montage.
- L'image de raccord est extraite à part puis supprimée : pas de mise en mémoire de la vidéo.
- Claude reçoit le texte, les silences, le montage, les chapitres et les instants de changement d'image
  (mesurés sur le Mac). Rust écarte les types inconnus et les propositions à moins de 8 s les unes des
  autres, et signale un moment sans rupture ou un effet répété.
- Aperçu : extrait 720p au plus, rendu par le même code que l'export, sans titres ni visuels.
- Animations : titres en fondu, apparition progressive des éléments d'un visuel (le dernier apparu est
  surligné, sans zoom).

## Non fait
- Annotations libres sur l'image, zoom sur une zone de l'écran, animation des sous-titres.

## Tests réels
- `pnpm test` : durée inchangée et pixels contrôlés pour chaque type, volume des fondus, toutes les
  couches ensemble avec une coupe (sous-titres en piste puis incrustés), fenêtre d'aperçu.
- Un appel réel à Claude sur un texte inventé : un fondu enchaîné au changement de chapitre.
- Étapes des cinq gabarits rendues et regardées.

## Non vérifié
Onglet Transitions, aperçu à l'écran, bouton de proposition dans l'application, export d'un vrai cours,
temps et mémoire sur un long cours avec de nombreuses transitions (le volet est le plus coûteux).

## Ajout du 25/12/2026 : import et montage automatique
- « Importer une vidéo » (Mes cours) : choix par la fenêtre macOS, copie convertie en
  `final/import.mp4` (1920 points au plus, 30 images/s, son normalisé). L'original n'est que lu.
- « Montage automatique » (Montage) : transcription si besoin, puis une seule demande à Claude ;
  les propositions restent à valider avant l'export.
- Limites : coupes à la phrase près ; vidéos HDR d'iPhone non converties (couleurs possiblement ternes).
- Testé : import d'une vidéo verticale synthétique, un appel réel à Claude. Non essayé dans la fenêtre.

## Style « Dynamique » (25/12/2026)
Onglet « Style » du montage : vertical 9:16 (cadrage réglable), zooms alternés et sur les phrases
fortes, sous-titres animés mot à mot (choisis à l'export).
- Coupes mesurées sans Claude : blancs de plus de 0,45 s et « euh » reconnus. Claude ajoute faux départs,
  accroche et phrases fortes. Tout reste à valider.
- Instants des mots : seconde passe Whisper (`transcript/words.json`), début ramené après les silences.
- Les sous-titres suivent le texte corrigé.
- Limite constatée : avec le modèle `base`, « euh » peut être écrit « eux ».
- Mesure : 100 coupes, 3 min en 1080p vers le vertical, environ 1 Go de mémoire au plus.
- Non essayé dans la fenêtre de l'application ; non essayé sur une vraie vidéo face caméra.
