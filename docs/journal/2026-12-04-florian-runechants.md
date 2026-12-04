# 2026-12-04 — Florian accumule ses Runechants

Agent : Claude. Branche : `claude/project-thread-whq9uf`.

## Demande du propriétaire (expert du jeu)

Florian veut tuer en un tour avec une grosse vingtaine de Runechants et une
attaque. Il doit jouer chaque tour des cartes qui créent des Runechants, et
savoir **ne pas attaquer** pour les accumuler : sinon l'Arcane Barrier
adverse absorbe ses petites attaques. Ce qu'AB absorbe dépend des cartes en
main de l'adversaire (4 bleues = 12 Runechants) ; il faut compter aussi la
puissance de l'attaque qui déclenche les Runechants et la défense adverse
contre elle (une carte adverse sert soit à bloquer, soit à payer AB).

## Ce qui est codé

- `fab_ai::b3::menace(g, p)` : Runechants de `p` + plus grosse attaque
  (main, arsenal, armes ; puissance imprimée) contre la défense adverse :
  équipements, cartes de la main (chacune bloque **ou** paie, meilleure
  répartition, toutes les combinaisons essayées), réaction de défense en
  arsenal, points de ressource. CR 8.3.8 : AB N fait payer N pour
  prévenir N **d'un événement** ; un Runechant = un événement de 1, donc
  chaque Runechant coûte la plus petite barrière des sources adverses
  (en pratique 1 : nos AB sont des AB 1 cumulées). Main adverse : celle du
  monde imaginé dans la recherche, la vraie à l'apprentissage.
- 6 caractéristiques génériques de B3 (à son tour / au tour adverse) :
  « dégâts qui passent » (plafonné à la vie adverse), « létal » (0/1),
  « pression » = (Runechants + attaque) / (vie + tout ce que la défense
  peut empêcher). Poids 0 dans le fichier actuel : **B3 inchangé**.
- `--apprendre-b3` écrit aussi `<sortie>_sans_menace.txt` (mêmes parties,
  sans ces caractéristiques) pour mesurer leur effet seul.
- B1 qui accumule (`b1::Reglages::accumuler_runechants`, bot `b1u`, option
  `u1` de B3 pour les parties simulées) : contre une AB, B1 ne déclenche pas
  ses Runechants par une attaque tant que le létal n'est pas probable (main
  adverse cachée : 3 de blocage ou 2 ressources par carte).
- Tests : `crates/cards/tests/bot_florian_runechants.rs`.

## Mesures (conteneur Claude, 4 threads)

| Essai | Résultat |
|---|---|
| `b1u` contre `b1`, 400 parties par paire | −17 Elo ; Florian 23 % au lieu de 47 %. Variantes (attaquer avec ≤ 1 ou ≤ 2 Runechants, si l'adversaire a ≤ 1 carte, si le létal est à 4 PV) : toutes pires (27 à 32 %). B1 seul accumule mal. |
| Apprentissage 40 parties par paire (4 000 parties b3-100) | poids « létal » **+2,64** (≈ 23 PV), « pression (tour adverse) » +0,78 ; perte de test 0,4309 contre 0,4318 sans menace |
| `b3:menace40` contre `b3:menace40_sans_menace`, 800 parties | **+10 Elo (−14 à +34)**, pas significatif ; Florian 45 % contre 47 % |
| `b3-300u1` contre `b3`, 800 parties | **0 Elo (−24 à +24)** ; Florian 46 % contre 49 % |

Poids et journaux : `/mnt/project-files/florian-runechants/` (hors dépôt).

### Florian seul (Florian change de bot, adversaire `b3:menace40`)

24 parties contre chacun des 9 autres decks (216 parties, ± 7 points à
95 %), deux séries de graines :

| Bot de Florian | Graine 11 | Graine 12 |
|---|---|---|
| `b3` (poids actuels) | 51,4 % | 54,1 % |
| `b3:menace40` | 40,2 % | 42,1 % |
| `b3-300u1:menace40` | 51,4 % | 51,4 % |
| `b3-300u1` (poids actuels) | — | 54,6 % |
| `b3-300t2:menace40` (simulations de 2 tours) | 36,5 % | — |
| `b3-300t1:menace40` (simulations de 1 tour) | 20,3 % | — |

Lecture :
- les poids appris sur 4 000 parties jouent moins bien Florian que les
  poids actuels (appris sur 11 200 parties puis par les nuits) : le petit
  apprentissage est en cause, pas la menace (avec / sans menace sur les
  mêmes parties : +10 Elo) ;
- avec ces poids, les simulations qui accumulent (`u1`) rendent +10 points
  à Florian ; avec les poids actuels (menace à 0), `u1` ne change rien ;
- raccourcir les simulations est nettement pire.

Aucun essai ne bat B3 actuel avec certitude : **B3 ne change pas**.

## Ce qui est fusionné, et la nuit

Le code est neutre pour B3 tant que les poids de la menace valent 0
(vérifié : `--tournoi --bots b3 b3 --games 1 --seed 5`, sortie identique
octet pour octet avant et après). Il est fusionné pour que l'auto-jeu de
nuit (`nuit-b3`, 20 000 parties) apprenne les poids de la menace sur
beaucoup plus de parties ; le nouveau champion n'est gardé que s'il gagne
son duel avec certitude. Nouveau travail de nuit `florian-u1` (section
[mesurer] de `tools/nuit/travaux.txt`) : `b3-300u1` contre `b3`, les deux
avec le champion.

## Point de reprise

1. Lire `resultats\b3\historique.md` et `resultats\nuit\<date>\resume.md`
   sur la Surface : le candidat a-t-il appris des poids de menace non nuls,
   et gagné son duel ? Résultat de `florian-u1` (ligne Florian de la
   matrice).
2. Si la menace apprise sur 20 000 parties joue mieux Florian : la faire
   entrer dans `data/b3/evaluation.txt` (PR), puis mesurer `u1` avec.
3. Pistes si rien ne bouge : apprendre les poids sur des parties où Florian
   accumule (`--bots b3-100u1 b3-100`) pour que la note voie des positions
   de létal ; la recherche de B3 ne regarde qu'un coup puis laisse B1 jouer
   4 tours : un plan « accumuler puis tuer » sur plusieurs tours lui
   échappe (voir le bot `plan`).

Commande Florian seul :
`fab-sim --decks florian ira --bots b3-300u1 b3 --games 24 --threads 4`
(attention : dans le miroir Florian–Florian, la ligne « Victoires » cite
deux fois Florian).
