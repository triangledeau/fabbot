# 2026-12-02 — B3 planifie son tour entier (chantier 2)

Agent : Claude, branche `claude/project-thread-gqy9bs`.

## Fait

- Nouveau bot `plan` (`crates/ai/src/plan_tour.rs`) : B3 + planificateur
  pour toutes ses décisions pendant son tour (24 mondes imaginés, toutes les
  façons de finir le tour dans chaque monde, meilleure fin de tour prolongée
  4 tours par B1 puis estimée). Réglages `plan-…` (voir `docs/bots.md`).
- `epreuve-a` et `epreuve-b` : option `--teste <bot>` (un autre bot testé
  sur les mêmes puzzles / positions que B3).
- Test du létal raté avec Hala (`crates/cards/tests/plan_tour.rs`).
- Travaux de nuit `plan-contre-b3` et `puzzles-plan` (section [mesurer] de
  `tools/nuit/travaux.txt`).

## Le létal raté avec Hala

Graine 1000014, tour 33 (Hala contre Hala, 10 decks) : Hala a une carte
bleue en main, l'adversaire est à 3 PV sans main. B3 note les trois options
(activer Hala, Zenith Blade, passer) à 100 % (il croit gagner de toute
façon) et garde la première à égalité : il active Hala, ne peut plus payer
l'attaque, et cela recommence à chaque tour. Le plan trouve le létal. La
correction de B3 lui-même (départage des égalités) est traitée dans un
autre fil.

## Mesures (conteneur, 4 threads)

| Bot contre B3 | Score | Parties |
|---|---|---|
| plan sans prolongation (`plan-t0m8n4000`) | 45,6 % (−30 Elo) | 1 600 |
| plan « létal seulement » (`plan-lt0m8n4000`) | 49,6 % (−3 Elo) | 1 600 |
| `plan` graine 1 | 53,0 % (+21, −3 à +45) | 800 |
| `plan` graine 2 | 54,0 % (+28, +11 à +45) | 1 600 |

Épreuve A (100 parties, mêmes puzzles) : létaux trouvés 72,4 → 90,2 %
(défense passive), 47,2 → 95,9 % (défense B1) ; résolus au mieux 62,4 →
66,6 % et 60,0 → 66,5 %.

Épreuve B (100 parties, une décision sur 5, 400 mondes, mêmes positions) :
regret moyen **plus élevé** pour `plan` (0,40 point contre 0,20 ; priorité
de son tour 0,59 contre 0,16, pitch 0,82 contre 0,21). Lecture : la
référence de l'épreuve B note chaque option en jouant **toute la suite avec
B1**, y compris la fin du tour ; elle mesure donc l'accord avec « une
décision à la fois, puis B1 », exactement la façon de faire de B3 que le
plan remplace. Le match direct (+26 Elo) et les puzzles sont les mesures
qui comptent ici ; l'épreuve B devra avoir une référence qui planifie aussi
le tour pour juger le plan.

## Pas fait

- `plan` n'est pas encore proposé dans l'application (niveau du bot de
  `Jouer.bat`) : à décider après la mesure de nuit sur la Surface.
- Plan de la défense, plan dans le niveau réfléchi.
