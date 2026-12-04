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

## Point de reprise

En cours : variantes ciblées sur Florian (Florian seul change de bot,
adversaire `b3:menace40`, 24 parties contre chacun des 9 autres decks) :
`u1`, simulations raccourcies `t2` et `t1` (la note juge alors la position
juste après le tour de Florian), B3 actuel.

Commande type :
`fab-sim --decks florian ira --bots b3-300t1:poids.txt b3:poids.txt --games 24 --threads 4`
