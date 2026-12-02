# 2026-12-02 — B3 défend par ensembles

- Agent : Claude (Claude Code), branche `claude/project-thread-7klew3`.
- Demande : améliorer la défense du bot (point faible de l'épreuve B :
  45 % de meilleurs coups en défense).

## Cause trouvée
Le moteur demande les défenseurs une carte à la fois. B3 cherchait une
seule décision à la fois (`profondeur = 1`) : dans ses parties simulées,
c'est B1 qui finissait la déclaration. « Défendre avec X » valait donc
« X puis le choix de B1 », et un bon bloc à plusieurs cartes lui échappait.

## Fait
- `crates/ai/src/defense.rs` : énumération des blocs (exemplaires
  identiques une fois, pas de carte inutile, marge de 1), notation de tous
  les blocs dans les mêmes mondes, élimination successive, bloc gardé pour
  les décisions suivantes du maillon.
- `ReglagesB2` : `defense_ensembles` (option `d`, 600 pour B3, 0 pour B2) et
  `marge_defense` (option `m`). `b3-300d0` = ancien B3.
- `epreuve-b --blocs` : regret en défense noté sur le **bloc entier**.
- Travaux de nuit : `regret-blocs`, `defense-contre-ancienne`.
- Tests : `crates/cards/tests/bot_defense_ensembles.rs` (6 tests).

## Mesures (conteneur, 4 threads)
- Épreuve B par blocs (81 parties, une défense sur 2, 400 mondes, 855
  positions) : regret 1,13 → 0,80 point par bloc ; écarts nets 9,6 → 7,4 % ;
  gain apparié 0,33 ± 0,11 point. Hala 2,27 → 1,67, Iyslander 2,17 → 1,55.
- Face-à-face `b3-300d600` contre `b3` (ancien), 1 600 parties : 54,2 %,
  **+29 Elo (+12 à +46)**, 0 erreur, 18 nulles à la limite de tours. Même
  vitesse de jeu (environ 0,8 partie/s).

## Pas fait
- Réactions de défense et choix de pitch pendant le tour adverse : toujours
  une décision à la fois.
- Le niveau réfléchi garde l'ancienne défense (il n'utilise pas `choose`).
