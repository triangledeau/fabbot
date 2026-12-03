# Les épreuves : mesurer le niveau du bot

Chantier 1 de `docs/feuille-de-route-top8.md`. Les Elo de `docs/bots.md`
comparent les bots entre eux ; les épreuves cherchent **où** le bot perd
des points, décision par décision. Elles tournent sans session Claude (liste
de nuit `tools/nuit/travaux.txt`, voir `docs/nuit.md`).

## Épreuve A : puzzles à solution exacte

Programme : `cargo run --release -p fab-sim --bin epreuve-a`. Solveur :
`fab_ai::tour_exact`.

### Principe

Pendant son tour, un joueur ne découvre presque rien (la pioche arrive en
fin de tour). Si on **fixe la défense** de l'adversaire, le tour devient un
problème à un seul joueur, entièrement déterminé : le solveur **essaie
toutes les façons de jouer le tour** (cartes, ordre, pitch, arme, cibles,
réponses aux questions des cartes) et garde la meilleure.

1. Le programme joue des parties B3 contre B3 (phase de side apprise, comme
   le tournoi) et garde la position du **début de la phase d'action** de
   chaque tour (pile vide, pas de combat).
2. Pour chaque position et chaque défense, le solveur trouve le maximum :
   **tuer** l'adversaire ce tour si c'est possible, sinon lui faire perdre le
   plus de points de vie. Le tour s'arrête à la décision d'arsenal (CR
   4.4.3b, après les déclenchements de début de phase de fin).
3. B3 joue le **même** tour, dans le **même** monde (même main adverse, même
   ordre des decks, même hasard), contre la même défense. B3, lui, ne voit
   que son information ordinaire.

Les deux défenses :

| Défense | L'adversaire… | Ce que le puzzle mesure |
|---|---|---|
| `passive` | ne défend avec aucune carte, ne joue rien ; ses autres choix (arcane barrier, ordre des déclenchements) sont faits par B1 | l'enchaînement pur : ordre des attaques, go again, pitch, arme, combos |
| `b1` | prend toutes ses décisions avec B1 (qui ne voit que son information) | le tour contre une défense réaliste et fixe |

### Lire le résultat

Une table par défense, une ligne par deck (le deck du joueur dont c'est le
tour) :

- **puzzles** : positions testées ; **complets** : le solveur a tout essayé
  (sinon le budget `--budget`, en noeuds, est atteint ; ces puzzles sont
  écartés des taux) ;
- **max = 0** : puzzles où aucune ligne ne retire de point de vie ;
- **résolus au mieux** : B3 fait aussi bien que le maximum (létal si le
  létal existe, sinon autant de dégâts) ;
- **manque moyen** : points de vie que B3 laisse en moyenne par rapport au
  maximum (0 quand il trouve le létal) ;
- **létaux trouvés** : puzzles où un létal existait, et combien B3 en a
  joué ;
- puis les **pires puzzles**, létaux manqués d'abord, avec la meilleure
  ligne et la ligne de B3 en clair (graine et tour pour les retrouver).

`--details fichier.tsv` écrit une ligne par puzzle (tableur).

### Ce qu'il faut garder en tête

- L'objectif du puzzle (dégâts de ce tour) **n'est pas** tout le jeu : garder
  une carte pour défendre ou pour l'arsenal peut valoir mieux que 2 dégâts.
  Un puzzle « non résolu » n'est donc pas toujours une erreur. Les **létaux
  manqués contre la défense `b1`** sont les plus parlants : tuer vaut
  toujours mieux.
- Contre la défense `passive`, un létal manqué n'est souvent pas une erreur :
  un vrai adversaire défendrait. Cette défense sert à voir si B3 **sait**
  enchaîner ses cartes.
- Le solveur connaît la vraie main adverse et l'ordre des decks (c'est ce qui
  rend la solution exacte) ; B3 non. Contre la défense `b1`, une partie de
  l'écart vient donc de l'information cachée. Une carte qui pioche pendant le
  tour donne aussi au solveur une information que B3 n'a pas.
- Réductions du solveur : deux exemplaires identiques en main ne sont essayés
  qu'une fois ; pour un même paiement, chaque **ensemble** de cartes pitchées
  n'est essayé qu'une fois (l'ordre de pitch n'est pas essayé : seul l'ordre
  dans la zone de pitch, sans effet avant la fin du tour, est perdu).
- Le seuil « top 8 » proposé (feuille de route) : ≥ 95 % des puzzles
  d'attaque résolus au mieux, 100 % des létaux trouvés.

### Options

| Option | Défaut | Rôle |
|---|---|---|
| `--parties N` | 81 | parties jouées (81 = chaque paire de decks une fois) |
| `--bot nom` | `b3` | le bot des parties (et le bot testé, sauf `--teste`) |
| `--teste nom` | `--bot` | un autre bot testé sur les **mêmes** puzzles (ex. `plan`) |
| `--defense liste` | `passive,b1` | défenses, séparées par des virgules |
| `--budget N` | 200000 | noeuds au plus par puzzle |
| `--decks liste` | les 9 de `data/decks/` | decks utilisés |
| `--seed N` | 1 | graine (mêmes graines et même code : mêmes puzzles) |
| `--threads N` | tous | threads |
| `--details fichier` | — | une ligne par puzzle (TSV) |

### Pas encore fait

- Les 15 puzzles de value de l'Arsenal JS (lot 6 du rapatriement).
- Les puzzles de **défense** (que bloquer contre une attaque connue).
- Une défense « parfaite » (l'adversaire choisit au mieux contre chaque
  ligne, recherche min-max) : donnerait des **létaux forcés** exacts.

### Première mesure (2026-11-27)

81 parties B3 contre B3 (chaque paire une fois), budget 200 000 noeuds,
1 452 puzzles par défense, 96 % complets (journal :
`docs/journal/2026-11-27-epreuve-a.md`).

| Défense | résolus au mieux | manque moyen | létaux trouvés |
|---|---|---|---|
| passive | 61,4 % | 1,67 PV | 80,1 % (249 / 311) |
| b1 | 61,1 % | 1,26 PV | 80,0 % (76 / 95) |

## Épreuve B : regret contre une référence plus longue

Programme : `cargo run --release -p fab-sim --bin epreuve-b`.

### Principe

1. **Banque de positions** : des parties B3 contre B3 (mêmes graines que
   l'épreuve A). Parmi les décisions où B3 a vraiment le choix (au moins
   deux options différentes : deux exemplaires identiques comptent pour
   une), une sur `--une-sur` est gardée avec le choix de B3. Mêmes graines
   et même code : mêmes positions.
2. **Référence** : chaque option est notée sur les **mêmes** `--mondes`
   mondes imaginés (main adverse et ordre des decks tirés au hasard selon
   ce que voit le joueur, comme B3 : la référence ne triche pas), puis la
   partie est finie par B1 pour les deux joueurs **jusqu'à la fin** (B3,
   lui, s'arrête après 4 tours et estime). Le même hasard sert à toutes
   les options d'un monde (comparaison appariée).
3. **Regret** : chances de gagner de la meilleure option moins celles de
   l'option de B3, en points de %. La meilleure option est choisie sur les
   mondes pairs et le regret mesuré sur les mondes impairs : sans cela,
   prendre le maximum de notes bruitées gonflerait le regret.

### Lire le résultat

Deux tables (par type de décision, par deck du joueur qui décide) :

- **regret moyen** : points de % de chances de gagner perdus en moyenne
  par décision ;
- **écart net** : part des décisions où la référence préfère nettement une
  autre option (écart de plus de 2 erreurs types). Par hasard seul, on en
  attend environ 2 à 3 % : seul l'excédent compte ;
- **bot = meilleure option** : B3 a fait le choix de la référence ;
- puis les 20 plus gros écarts nets en clair (graine, numéro de décision).
  Attention, parmi 3 000 positions, quelques-uns sont dus au hasard :
  vérifier en relançant avec plus de mondes avant de corriger.

### Ce qu'il faut garder en tête

- La référence n'est **pas** la vérité : elle joue la suite avec B1, dont
  on connaît les défauts. Elle voit plus loin que B3 (jusqu'à la fin, et
  bien plus de parties), mais une option que B1 joue mal sera mal notée.
  `--simulation b3-30 --tours 4` change la référence (plus lente).
- Le seuil « top 8 » proposé : regret moyen < 1 point par décision
  importante.

### Options

| Option | Défaut | Rôle |
|---|---|---|
| `--parties N` | 81 | parties jouées (81 = chaque paire une fois) |
| `--une-sur K` | 10 | une décision gardée sur K |
| `--mondes N` | 400 | mondes imaginés par position (la moitié sert au choix, l'autre à la mesure) |
| `--simulation nom` | `b1` | bot qui finit les parties de la référence |
| `--tours N` | 0 | 0 : jusqu'à la fin ; N : N tours puis évaluation de B3 |
| `--bot nom` | `b3` | bot des parties (et bot testé, sauf `--teste`) |
| `--teste nom` | `--bot` | un autre bot testé sur les **mêmes** positions (ex. `plan`) |
| `--decks`, `--seed`, `--threads`, `--details` | | comme l'épreuve A |
| `--blocs` | non | épreuve de la défense seule, **bloc par bloc** (voir ci-dessous) |
| `--marge-ref N` | 3 | avec `--blocs` : marge des blocs notés par la référence |

### Première mesure (2026-11-27)

81 parties, une décision sur 5, 400 mondes : 3 130 positions en 489 s
(4 threads), 0 erreur. Regret moyen **0,60 point** par décision ; B3 fait
le choix de la référence dans 79 % des cas ; écart net 5,3 %.

| Type de décision | positions | regret moyen | écart net |
|---|---|---|---|
| défense | 1 004 | 0,88 | 8,1 % |
| pitch | 234 | 0,78 | 5,6 % |
| arsenal | 84 | 0,64 | 4,8 % |
| priorité (tour adverse) | 556 | 0,59 | 5,4 % |
| priorité (son tour) | 853 | 0,41 | 2,9 % |

Par deck : Hala 1,08 (9,5 % d'écarts nets), Iyslander 0,79, Florian 0,66,
Arakni 0,58, Dorinthea et Levia 0,55, Ira et Bravo 0,44, Dromai 0,32.

### Défense bloc par bloc (`--blocs`, 2026-12-02)

L'épreuve ordinaire note la **première carte** d'une déclaration de
défense, la suite étant jouée par B1 : elle mesure mal un bot qui choisit
tout son bloc. Avec `--blocs`, la banque ne garde que les premières
décisions de défense d'un maillon (une sur `--une-sur`), et l'option notée
est le **bloc entier** : la référence note tous les blocs sans carte
inutile (`fab_ai::defense::ensembles_candidats`, marge `--marge-ref`) plus
le bloc du bot testé (rejoué depuis la position jusqu'à « passer »), sur
les mêmes mondes, parties finies par B1. Même calcul du regret (choix sur
les mondes pairs, mesure sur les impairs).

Mesure (81 parties, une défense sur 2, 400 mondes, environ 9 min par bot
sur 4 threads) : ancien B3 (`--teste b3-300d0`) 1,13 point de regret par
bloc, 9,6 % d'écarts nets ; B3 qui défend par ensembles 0,80 point, 7,4 %.

### La référence B1 est biaisée en défense (2026-12-03)

La nuit du 2/12 (`regret-blocs`) donnait « B3 trouve le meilleur bloc
dans 37 % des cas, Hala et Dromai les pires (1,71 et 2,21 points) », et
surtout « B3 bloque trop » : dans les écarts nets, le bot met plus de
cartes que la référence 63 fois sur 139. Mais cette référence finit les
parties avec **B1** ; un bot qui défend comme elle (notes des blocs sur
des parties simulées jusqu'à la fin, réglage `h0`) a un regret bien plus
bas sur ces positions (0,39 contre 0,89 ; Hala 0,20, Dromai 0,32), et il
**perd** en vrai :

| Bot (défense de B3 changée seulement) | Regret, référence B1 (1 859 positions) | Face-à-face contre B3, 1 600 parties |
|---|---|---|
| `b3` (parties simulées de 4 tours) | 0,89 | |
| `b3-300h0` (jusqu'à la fin) | 0,39 | **41,4 % (−60 Elo, −78 à −43)**, Hala −93 |
| `b3-300h8` (8 tours) | 0,51 | 49,2 % (−5 Elo, −22 à +12) |
| `b3-300d1200` (deux fois plus de calcul) | 0,80 | |

Avec une référence qui finit les parties par un **B3 rapide**
(`--simulation b3-30`, 40 parties, une défense sur 6, 40 mondes, 188
positions, 2 h 40 sur 4 threads), le regret de B3 est nul (−0,25 point ;
Hala 0,30, Dromai −3,5, très bruité : ± 20 points par position), et
l'ordre des bots suit le face-à-face (`h0` +0,40 point de plus que B3,
Hala +1,8). Conclusion : le « 37 % » et le classement Hala/Dromai venaient
surtout de la référence. Pour la défense, utiliser `--simulation b3-30`
(travail de nuit `regret-blocs-b3`) et confirmer par un face-à-face.

`--teste` accepte plusieurs bots séparés par des virgules (avec `--blocs`
seulement) : la référence note une seule fois les blocs de tous, et un
tableau compare leurs regrets, avec le gain apparié sur le premier.
`--montrer graine:décision` détaille une position (mains, vies, attaque,
note de chaque bloc).

### Pas encore fait

- Une référence sans B1 pour les autres décisions (parties finies par
  B3, beaucoup plus lente ; fait pour la défense, voir ci-dessus).
- Garder la banque dans un fichier (aujourd'hui : refaite à partir des
  graines ; un changement du moteur ou de B3 change les positions).
