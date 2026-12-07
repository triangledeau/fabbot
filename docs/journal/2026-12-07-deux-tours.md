# 2026-12-07 — Victoires forcées en deux tours (diagnostic)

- Agent : Claude (session de projet), branche `claude/project-thread-6u77ky`.
- Suite de `2026-12-06-fin-exacte.md`, choix d'Antoine : « preuves sur deux
  tours ».

## Ce qui est fait

- `Preuve::sur_plusieurs_tours` : la recherche « et / ou » traverse le tour
  adverse (tous ses choix : attaques, cartes jouées, cartes gardées, arsenal)
  et va jusqu'à la fin de mon tour suivant. Au début de mon dernier tour, un
  filtre coopératif coupe les branches où même un adversaire passif survit.
  Pendant son tour, l'adversaire essaie d'abord de passer (garder ses cartes
  réfute souvent). Approximation : l'ordre des cartes pitchées remises sous
  le deck avant le dernier tour est choisi par B1.
- `victoire_forcee(position, joueur, tours, …)` : preuve dans tous les
  mondes (mains adverses par profil, profils stricts quand la recherche
  traverse son tour : une carte qui fait quelque chose quand il la joue est
  distinguée).
- Programme `fab-sim --bin deux-tours` : parties B3 contre B3, chaque début
  de tour examiné (victoire forcée ce tour, sinon en deux tours), puis ce que
  B3 a fait.
- 3 tests de plus dans `crates/cards/tests/fin_exacte.rs` (17 en tout).

## Mesure (60 parties B3 contre B3, graine 2, adversaire à 15 PV au plus)

`deux-tours --parties 60 --vie-max 15 --reglages m8n1000000 --seed 2`
(376 s sur 4 threads) :

| | positions | B3 a gagné à temps |
|---|---|---|
| victoire forcée ce tour | 24 | 23 |
| victoire forcée en deux tours (pas ce tour) | 17 (12 sur toutes les mains adverses) | **17** (aucune perdue, aucune retardée) |
| budget atteint (1 million de noeuds par monde) | 196 | – |

Temps : 1,9 s par position en moyenne, 20 s au plus.

**Conclusion** : comme pour le létal d'un tour, B3 convertit déjà toutes les
victoires forcées en deux tours que le solveur trouve. Les brancher dans le
bot n'apporterait rien contre B3 : pas fait. Les parties se perdent plus
tôt, dans des positions où personne n'a encore de victoire forcée.

Limites : 196 positions sur 625 dépassent le budget (adversaire avec une
main pleine : son tour a trop de façons d'être joué) ; elles peuvent cacher
d'autres victoires forcées, mais rien n'indique que B3 les rate.

## Suite possible

Le levier n'est pas la fin de partie. Pistes déjà mesurées comme gagnantes :
calcul (`b3-1000`), racine appariée (`x1`), imitation (`i1`), réunies dans
`b3c`. L'idée Obscuro (sous-partie résolue sur des mondes plausibles) vise le
milieu de partie et l'information cachée : c'est là qu'il faudrait la tester.
