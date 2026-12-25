# Phase 10 — Tests et fiabilisation (24/12/2026)

**Statut : non close.** Des essais matériels restent à faire.

## Résultats sur MacBook M1 8 Go
| Essai | Résultat |
| --- | --- |
| Enregistrement de 35 min (fenêtre d'essai, sans caméra ni micro) | 2099,8 s sur 2100, 53 Mo max, CPU 3 % |
| Vidéo synthétique de 35 min : ligne de temps | 3 s |
| — transcription (`base`) | 118 s, 714 Mo max (whisper) |
| — export, 34 coupes, 10 titres, 685 sous-titres | 323 s, 216 Mo max (ffmpeg) |
| — texte envoyé à Claude (non envoyé) | 40 Ko |

## Corrigé
L'écran pouvait se mettre en veille pendant un cours (2 min sur batterie) : l'assistant de capture
bloque désormais la veille, constaté avec `pmset -g assertions`.

## Constaté
- Un premier long essai s'est arrêté à 57 s (« impossible de trouver des écrans ou des fenêtres ») ;
  cause non établie. L'essai suivant est allé au bout.
- Un second relevé des écrans lancé hors de l'application coupe la capture (reproduit). L'application
  réutilise sa dernière liste pendant un enregistrement.

## Non testé
Long enregistrement avec webcam et micro (synchronisation sur la durée) ; débranchement de la webcam
ou du micro ; veille forcée, capot fermé, écran verrouillé ; disque plein pendant un export ; analyse
réelle d'un long cours par Claude.
