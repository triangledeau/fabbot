# 2026-12-06 — Fin de partie exacte (létal garanti)

- Agent : Claude (session de projet), branche `claude/project-thread-6u77ky`.
- Demande d'Antoine : que le bot repère le moment où il peut « brute
  forcer » la partie et gagner à coup sûr, pour tous les héros.

## Ce qui est fait

- `fab_ai::fin_exacte` : recherche « et / ou » du reste du tour. Mes
  décisions : une option gagnante suffit. Décisions de l'adversaire (blocs,
  réactions, instants, préventions) : toutes doivent perdre. Gagné = adversaire
  mort avant la fin du tour.
- Réductions : exemplaires identiques essayés une fois, ensembles de cartes
  pitchées et ensembles de défenseurs (au lieu des ordres), choix de B1 en
  premier.
- Filtre coopératif (l'adversaire joue pour moi) dans un monde : s'il n'y a
  même pas de létal là, B3 décide tout de suite (1 à 2 ms).
- **Mains adverses par profil** (idée d'Antoine) : une carte sans capacité
  utilisable pendant mon tour ne compte que par ses valeurs imprimées ; les
  cartes à capacité restent distinctes. Toutes les mains possibles sont
  essayées (jusqu'à 300 ; au-delà, 16 mondes au hasard), les plus
  dangereuses d'abord. Les mondes qui ont fait tomber une option sont
  réessayés en premier.
- Bot `exact` (= `exact-m16n20000f5000p300+b3`) : joue la ligne prouvée,
  sinon B3. Programme de mesure `fab-sim --bin fin-exacte`.
- 14 tests : `crates/cards/tests/fin_exacte.rs`.

## Mesures (400 parties contre B3, graine 1, 10 decks, 4 threads)

| Version | Score | Tours prouvés | Preuves sur toutes les mains | Preuves démenties | Temps du solveur |
|---|---|---|---|---|---|
| 16 mondes au hasard | 49,8 % | 87 | – | 1 (main jamais imaginée) | 17 % du temps de jeu |
| mains par profil (`exact`) | 49,8 % | 77 | 154 décisions sur 215 | **0** | 17 % |
| témoin : filtre coupé (`exact-f1`, B3 seul) | 49,8 % | – | – | – | 0 % |

Les trois donnent **exactement** les mêmes résultats (197 victoires,
4 nulles) : le solveur n'a changé l'issue d'aucune partie. Sur les
décisions prouvées, B3 aurait joué autre chose 42 fois sur 225, mais il
gagnait quand même ce tour-là. B3 trouve donc déjà les létaux d'un tour ;
le gain ne viendra pas de là.

Premier tour prouvé, par deck du bot exact (tours comptés comme le moteur,
chaque tour de joueur compte 1) : la preuve arrive **toujours au dernier
tour** de la partie. Médiane de fin de partie : tour 18 (Aurora 12,
Iyslander 14, Levia 15, Ira 16, Arakni 16, Dromai 19, Bravo 20, Florian 21,
Hala 24, Dorinthea 26). 39 % des victoires ont un létal prouvé au dernier
tour ; les autres : trop de mains possibles, budget, ou victoire qui dépend
de la défense adverse.

## Suite proposée

1. Prouver sur **deux tours** (« il ne peut pas survivre à mon prochain
   tour, quoi qu'il fasse ») : il faut traverser sa pioche et tout son tour.
   Idées d'Antoine à utiliser : balance de valeur (bornes : dégâts et
   prévention qui restent dans son deck), mains par profil.
2. Inspiration Obscuro (Zhang et Sandholm, 2024) transmise par Antoine :
   résolution d'une petite sous-partie autour de la position, sur un
   échantillon de mondes plausibles, en tenant compte de ce que l'adversaire
   sait de nous. À adapter (pioche au hasard, beaucoup de choix par tour).

B3 par défaut inchangé.
