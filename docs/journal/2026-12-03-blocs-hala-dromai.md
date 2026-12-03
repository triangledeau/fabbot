# 2026-12-03 — Blocs de Hala et Dromai

- Agent : Claude (Claude Code), branche `claude/project-thread-wpkap7`.
- Demande : la nuit du 2/12 disait « B3 ne trouve le meilleur bloc que
  dans 37 % des cas, surtout avec Hala et Dromai » ; analyser, corriger,
  mesurer contre B3.

## Analyse
- `epreuve-b --blocs` sait maintenant tester plusieurs bots sur les mêmes
  positions et la même référence (`--teste b3,b3-300h8,...`), et détailler
  une position (`--montrer graine:décision`).
- 162 parties, une défense sur 2, 400 mondes, référence B1 (1 859
  positions, 18 min sur 4 threads). Regret moyen par bloc :
  `b3` 0,89 ; deux fois plus de calcul (`d1200`) 0,80 ; marge 0 ou 2 :
  0,93 / 0,96 ; parties simulées jusqu'à la fin (`h0`, nouvelle option) :
  **0,39** (Hala 1,57 → 0,20, Dromai 2,18 → 0,32) ; 8 tours (`h8`) 0,51.
  Le bruit n'est pas en cause, l'horizon de 4 tours l'est… vu par B1.
- Dans les écarts nets, B3 met plus de cartes que la référence 63 fois
  sur 139 (Hala 16 sur 35, Dromai 8 sur 12).

## Vérification en vrai (face-à-face contre B3, 1 600 parties, graine 5)
- `b3-300h0` : 41,4 %, **−60 Elo** (−78 à −43), Hala −93, 0 erreur.
- `b3-300h8` : 49,2 %, −5 Elo (−22 à +12), 0 erreur.
Bloquer « comme B1 le voudrait » fait perdre : la référence B1 est
biaisée (B1 finit mal les parties, et les longues parties simulées
amplifient ses erreurs).

## Référence B3
`--simulation b3-30` (parties finies par un B3 à 30 itérations), 40
parties, une défense sur 6, 40 mondes : 188 positions, 2 h 40 sur 4
threads. Regret : `b3` −0,25, `h0` +0,15, `h8` +0,04, `d1200` −0,21 point
(Hala : 0,30 / 2,14 / −0,65 / 0,42 ; Dromai −3,5 / 0,5 / −1,0 / −3,5).
Très bruité (± 20 points par position), mais l'ordre suit le face-à-face
et B3 n'y a plus de regret mesurable.

## Fait
- Option `h` des réglages de B3 (`tours_defense`) : durée des parties
  simulées de la défense par ensembles ; défaut inchangé (comme `t`).
  Test : `l_option_h_regle_la_duree_des_parties_simulees_de_la_defense`.
- `epreuve-b` : `--teste` à plusieurs bots (avec `--blocs`), `--montrer`.
- Nuit : `regret-blocs` (référence B1) et `defense-contre-ancienne`
  (confirmé) remplacés par `regret-blocs-b3` ; matrice B3 contre B3 à 20
  parties par paire (≈ 45 min au lieu de 4 h, ± 22 points par case).

## Pas fait / pistes
- Aucune correction de B3 : pas d'erreur de bloc démontrée en vrai.
- L'épreuve B ordinaire (`regret-b`) a la même référence B1 : ses
  conclusions par décision sont à revérifier avec `--simulation b3-30`.
- Pour vraiment trouver les blocs faibles : la référence B3 sur beaucoup
  plus de positions (nuits), puis face-à-face.
