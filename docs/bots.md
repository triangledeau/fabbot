# Les bots et leur classement Elo

## Les bots

| Nom | Code | Comment il joue |
|---|---|---|
| **B0** | `RandomAgent` (`crates/ai/src/lib.rs`) | au hasard parmi les options légales ; sert de référence (Elo 0) et de testeur de règles |
| **B1** | `HeuristicAgent` (`crates/ai/src/b1.rs`) | règles fixes, sans recherche (détail ci-dessous) |
| **B2** | `IsmctsAgent` (`crates/ai/src/b2.rs`) | recherche ISMCTS : mondes imaginés + parties simulées par B1 (détail ci-dessous) |
| **B3** | `IsmctsAgent` avec `ReglagesB2::b3()` (`crates/ai/src/b3.rs`) | la recherche de B2, avec une évaluation apprise par auto-jeu (détail ci-dessous) |

### Un bot ne voit que l'information de son joueur

B1 ne lit la partie qu'à travers une **`Vue`** (`crates/ai/src/vue.rs`).
L'état complet y est un champ privé : le code de B1 ne peut pas y toucher.
La `Vue` montre la main du joueur, ses cartes face cachée hors du deck, les
cartes face visible, et des nombres publics (vies, tailles de main, combat,
pile). Lire une carte cachée (main adverse, arsenal adverse, deck) fait
**paniquer** le programme : un test le vérifie, et les parties de test
complètes sur les 9 decks prouvent qu'aucune lecture interdite n'a lieu.

### Les règles de B1

- **À son tour** : il joue d'abord les cartes avec go again (pour garder
  l'action), les actions non-attaque avec go again avant les attaques
  (souvent un bonus pour la prochaine attaque), puis la plus grosse attaque
  (carte ou arme). Il joue ses réactions d'attaque, et ses instants quand il
  attaque.
- **Au tour adverse** : il défend une carte à la fois. Une carte est posée
  si les dégâts évités (+1 si l'attaque est entièrement bloquée, ×1,5 sous
  10 PV) dépassent ce qu'elle coûte : 2,5 pour une carte de la main
  (+0,25 par point de puissance, +0,75 par carte de la main déjà posée),
  0,8 × défense pour un équipement avec blade break, 1 avec battleworn ou
  temper, 0,5 sinon. Contre une attaque mortelle, il pose tout ce qu'il
  faut. Il joue une réaction de défense si elle évite au moins 2 dégâts.
  Il ne défend jamais avec un équipement qui n'ajoute aucune défense
  (défense 0, sans capacité qui en dépende : les Nullrune, Arcane
  Lantern, Aetherstorm Wellingtons) ; B2, B3 et le niveau réfléchi ne
  l'essaient pas non plus (`fab_ai::equipement_sans_defense`).
- **Pitch** : la carte qui paie le reste au plus juste, en gardant les
  cartes les plus fortes.
- **Arsenal** : la carte d'attaque la plus forte (Iyslander : une carte
  Ice bleue non-attaque d'abord).
- **Cible d'une attaque** (CR 1.4.5) : le héros adverse, sauf si l'attaque
  peut détruire un allié adverse (un dragon de Dromai…) dont 2 attaques
  feraient plus de dégâts qu'elle (2 × puissance de l'allié > puissance de
  l'attaque) ; jamais un allié si l'attaque peut tuer le héros. Réglage
  `tours_d_allie` (2). Mesure du 2026-11-26 (tournoi B1 contre B1,
  1 000 parties par paire) : avant, B1 n'attaquait **jamais** un dragon
  (0 sur ≈ 7 000 occasions) ; Dromai contre Ira passe de 90 % à 81 %, les
  autres matchups de Dromai bougent de 1 point au plus (moyenne de Dromai
  87 % → 86 %). Avec 1 ou 3 au lieu de 2 : 86 % et 85 %. B0, B2 et B3
  attaquaient déjà les dragons (61 %, 38 %, 45 % des occasions).
- **Capacités activées** (hors attaques d'arme) : seulement celles du
  héros, des armes et des permanents. Pas « Destroy this » sur un
  équipement, ni « Banish this from your hand », sauf les équipements
  d'Ira (ci-dessous).
- **Go again qui n'est pas écrit sur la carte** (2026-11-26) : B1 lit les
  mots-clés de la carte, alors qu'une partie du go again n'est donnée qu'en
  jeu. Il prévoit désormais : Zenith Blade aiguisée ce tour (première
  attaque du tour), les combos d'Ira (Seek Vengeance après Edge of Autumn,
  Pouncing Qi et Qi Unleashed après Crouching Tiger, Aspect of Tiger: Body
  après une attaque rouge) et Scar for a Scar quand il a moins de vie que
  l'adversaire.
- **Équipements d'Ira** : Pouncing Paws quand un combo du Tigre est en
  main, Tearing Shuko juste avant de jouer le Crouching Tiger, Blood Scent
  quand une carte de la main coûte plus que ses ressources.
- **Sorts arcaniques (Iyslander)** : un sort vaut les dégâts qui passent
  l'arcane barrier adverse (total public de ses équipements, plafonné par
  ce qu'il peut payer). Un sort entièrement arrêté est gardé (défense,
  pitch). Avant un sort, il ajoute les renforts qui servent : Crucible of
  Aetherweave (+1, s'il reste de quoi payer), amp 1 d'Arcane Twining /
  Photon Splicing ou Stir the Aetherwinds quand ils font passer la
  barrière. Il garde en arsenal une carte Ice bleue non-attaque et la joue
  au tour adverse (gelure chez l'adversaire). Frost Spike met sa gelure
  chez l'adversaire.
- **Ordre du pitch sous le deck (pitch stacking)** : il alterne une carte
  à jouer et une carte qui paie, pour que les mains suivantes aient un sort
  et de quoi le payer (effet mesuré faible : le deck de 40 cartes est
  rarement épuisé).
- **Questions des cartes** : « oui », le premier mode, le X maximum. Pour
  une cible : son attaque en cours, puis le héros adverse, puis un objet
  adverse.

**Limites connues** : B1 ne lit pas le texte des cartes. Il ne sait donc pas
si une cible est amie ou ennemie, ni éviter les pièges de son propre deck.
Exemple mesuré : avec Levia, il perd en moyenne **plus de 12 PV par partie
à cause du blood debt** (contre Hala B0), d'où ses mauvais résultats. B2 (la
recherche) doit corriger ce genre de défaut.

### Réglages essayés (B1 modifié contre B1, 81 paires × 200 parties)

| Variante | Écart d'Elo |
|---|---|
| coût de base d'une carte de la main 2,5 au lieu de 2 | **+5** (gardé) |
| coût de base 3 / 1,5 / 4 | +2 / −16 / −56 |
| pas de supplément par point de puissance | −60 |
| répondre « non » aux questions des cartes | −24 |
| ne jamais jouer d'instant | −27 |
| ne jamais mettre en arsenal | +1 (sans effet) |
| activer toutes les capacités non-attaque | +3 (sans effet, la version prudente est gardée) |

### B2 : la recherche (ISMCTS)

Pour chaque décision qui a au moins deux options différentes, B2 répète
300 fois :

1. **imaginer un monde possible** (`crates/ai/src/determinisation.rs`) :
   une copie de la partie où les cartes cachées de l'adversaire (main, deck,
   arsenal face cachée) sont tirées au hasard dans son **card-pool** (ses
   cartes de deck parmi les 55), moins les cartes de son deck déjà vues ;
   l'ordre de son propre deck est mélangé, et le hasard futur (pioches,
   tirages) change de graine ;
2. **choisir une option à essayer** dans ce monde (formule UCB : les
   options au meilleur score moyen, ou encore peu essayées) ;
3. **continuer la partie pendant 4 tours** avec B1 pour les deux joueurs,
   puis **estimer** le résultat : vie + 1,5 par carte en main ou en arsenal
   + 0,25 par carte du deck, l'écart entre les deux joueurs étant ramené
   entre 0 et 1 (une partie finie avant compte 1, ½ ou 0) ;
4. noter le résultat pour l'option essayée.

Il joue ensuite l'option la plus essayée (c'est-à-dire celle qui a le
meilleur score, la formule UCB y revenant le plus souvent). Deux
exemplaires identiques d'une carte en main comptent comme une seule
option.

Le code sait construire un **arbre** de décisions (les siennes et celles de
l'adversaire, variante « un seul observateur » de l'ISMCTS) ; le réglage
`profondeur` le limite. Les mesures ci-dessous montrent qu'avec ce budget,
l'arbre limité à la décision présente (profondeur 1) est le plus fort : dans
un arbre plus profond, l'adversaire imaginé joue moins bien que B1.

**Information** : B2 ne connaît que le **card-pool** de l'adversaire (ses
55 cartes), pas les 40 qu'il a choisies (décision du propriétaire,
2026-11-23 ; plus tard, on pondérera par la fréquence des cartes dans les
decks du méta). Il ne lit pas les cartes cachées : il les **remplace** par
des cartes imaginées. Un test le prouve : deux parties qui ne diffèrent que
par la main adverse et l'ordre des decks donnent exactement le même choix
(`b2_fait_le_meme_choix_quelle_que_soit_la_vraie_main_adverse`).
Approximations : il oublie les cartes cachées vues un instant (cartes
révélées puis reprises) ; les cartes bannies face cachée de l'adversaire
comptent comme vues.

**Réglages** (dans le nom du bot, après `b2-`) : nombre d'itérations
(`b2-1000`) ou durée par décision (`b2-500ms`), puis `t4` (tours simulés,
`t0` : jusqu'à la fin), `p1` (profondeur de l'arbre, `p0` : sans limite),
`c0.4` (exploration), `v1.5` (valeur d'une carte), `a` (parties simulées
par B0). `b2` = `b2-300t4p1c0.4v1.5`. Une durée rend les parties non
reproductibles (elles dépendent de la vitesse de la machine) : les tournois
utilisent un nombre d'itérations.

**Coût** : ≈ 2 s de calcul par partie complète (sur un cœur), contre
0,5 ms pour B1.

#### Réglages essayés (B2 contre B1, 81 paires × 2 ou 4 parties)

| Variante | Score | Elo |
|---|---|---|
| 100 itérations, parties simulées jusqu'à la fin, arbre complet | 59 % | +65 |
| idem, exploration 0,4 / 1,2 | 57 % / 59 % | +52 / +65 |
| idem, parties simulées par B0 | 36 % | −99 |
| 100 itérations, **4 tours simulés**, arbre complet | 77 % | +205 |
| 2 / 3 / 6 tours simulés | 63 % / 68 % / 70 % | +94 / +134 / +145 |
| 4 tours, carte = 3 PV / 0,75 PV | 69 % / 70 % | +141 / +150 |
| 300 itérations, 4 tours, arbre complet | 78 % | +218 |
| 100 itérations, 4 tours, **profondeur 1** | 78 % | +221 |
| idem, profondeur 2 / 3 | 75 % / 75 % | +192 / +187 |
| idem, 5 tours | 78 % | +224 |
| idem, exploration 0,4 / 1,2 | 81 % / 78 % | +250 / +218 |
| 30 itérations, 4 tours, profondeur 1 | 67 % | +122 |
| **300 itérations, 4 tours, profondeur 1** | **84 %** | **+283** |

### B3 : l'évaluation apprise (étape 7)

B3 cherche exactement comme B2 (300 itérations, 4 tours simulés,
profondeur 1). Seule change l'**estimation** des parties simulées arrêtées
après 4 tours : à la place de la formule fixe (vie + 1,5 par carte…), une
évaluation dont les poids sont **appris** sur des parties jouées par les
bots eux-mêmes.

**L'évaluation** : chaque joueur reçoit une note = somme de ses
caractéristiques × leur poids ; les chances de gagner du joueur 0 sont
σ(note₀ − note₁). Caractéristiques : vie, vie sous 10 et sous 5, cartes en
main, arsenal, deck, équipements et leur défense, cartes à blood debt face
visible dans la zone de bannissement, cimetière, bannissement, « c'est son
tour » ; le héros (force du deck) et, propres à chaque héros, sa vie et ses
cartes (main + arsenal) ; chaque permanent contrôlé, **carte par carte**
(Runechant, Frostbite, Ash, dragons, Might…) ; depuis la 3e génération,
le **contenu de la main** (main + arsenal, valeurs imprimées) : nombre
d'attaques, leur puissance totale, défense totale, réactions de défense,
ressources (pitch), et chaque carte, **carte par carte** (« en main
Command and Conquer (red) = … »). Les poids sont lus par nom de
carte dans `data/b3/evaluation.txt` (fichier lisible) : un nouveau deck a
des poids nuls tant qu'on n'a pas refait l'apprentissage.

Pendant la recherche, le terme « force du héros » est retiré : il est le
même pour tous les coups d'une décision, et dans un matchup déséquilibré il
écrasait toutes les estimations près de 0 (Levia : −3,3).

**L'apprentissage** (`--apprendre-b3`) : une position au début de chaque
tour de chaque partie, avec le résultat final ; régression logistique
(Newton, pénalité ridge). Une partie sur 10 est gardée pour mesurer
la qualité des prédictions (perte logarithmique, 0,693 = toujours 50 %).
Trois pénalités sont essayées (λ/4, λ, 4λ ; λ = 10 par défaut) et la
meilleure sur ces parties de test est gardée. Sur les mêmes parties, le
programme apprend aussi des poids **sans** le contenu de la main et les
écrit à côté (`…_sans_main.txt`), pour comparer.

```bash
cargo run --release -p fab-sim -- --apprendre-b3 --games 500
cargo run --release -p fab-sim -- --apprendre-b3 --games 112 --bots b3-100 b3-100
cargo run --release -p fab-sim -- --tournoi --bots b3 b2 --games 16 --check
cargo run --release -p fab-sim -- --tournoi --bots b3 b3:data/b3/generation2.txt --games 32 --check
```

Variantes : `b3-800t1` (mêmes réglages que `b2-…`), `b3:fichier` (autre
fichier de poids).

#### Mesures (2026-11-26, contre B2, 81 paires)

| Poids | Appris sur | Perte (test) | Parties | Score | Elo (intervalle à 95 %) |
|---|---|---|---|---|---|
| formule fixe de B2 | — | 0,595 | | | |
| 1re génération | 40 500 parties B1 contre B1 (900 000 positions, 10 s) | 0,346 | 324 | 51,2 % | +9 (−29 à +47) |
| idem, sans la force du héros dans la recherche | | | 324 | 52,8 % | +19 (−18 à +58) |
| idem, 1 tour simulé, 800 itérations (même temps que B2) | | | 324 | 46,6 % | −24 (−62 à +14) |
| 2e génération | 4 536 parties B3-100 contre B3-100 (88 000 positions, 35 min) | 0,391 | 648 | 53,7 % | +26 (−1 à +53) |
| 2e génération, mesure refaite | | | 1 296 | 56,6 % | +46 (+27 à +65) |
| 3e génération, sans le contenu de la main | 9 072 parties B3-100 (2e gén.) contre B3-100 (153 000 positions, 42 min) | 0,377 | 1 296 | 57,6 % | +53 (+34 à +73) |
| **3e génération, avec le contenu de la main (retenue)** | mêmes parties, λ = 40 | **0,372** | 1 296 | **57,6 %** | **+53 (+34 à +73)** |

Face-à-face direct, plus sensible : **B3 3e génération contre B3 2e
génération : 52,0 % sur 2 592 parties, +14 Elo (intervalle +1 à +28)**,
0 erreur.

**4e génération (2026-11-27, non retenue)** : apprise après les correctifs
de B1 (go again de Zenith Blade et des combos d'Ira, sorts d'Iyslander) sur
9 072 parties B3-100 contre B3-100 (152 637 positions, 63 min ; perte de
test 0,426, non comparable à la 3e génération car les parties ont changé).
Face-à-face contre la 3e génération : **46,9 % sur 1 296 parties, −22 Elo
(−41 à −3)**, 0 erreur. La 3e génération reste dans `data/b3/evaluation.txt`.

**Avec Aurora (2026-11-27, retenue)** : le 10e deck oblige à refaire les
poids (le héros Aurora n'avait pas de poids). 11 200 parties B3-100
(3e génération) contre B3-100 sur les 100 paires (196 147 positions,
69 min ; perte de test 0,4727, λ = 40). Face-à-face contre la 3e génération :
**48,7 % sur 1 600 parties, −9 Elo (−26 à +8)**, 0 erreur : écart non
significatif. Ces poids sont dans `data/b3/evaluation.txt` car eux seuls
connaissent Aurora ; la 3e génération est gardée dans
`data/b3/generation3.txt` (`b3:data/b3/generation3.txt`).

0 erreur. Les poids de 1re génération prédisent bien la fin d'une partie
**jouée par B1** (perte 0,35 contre 0,60 pour la formule fixe), mais
n'aident presque pas la recherche. Ceux de 2e génération, appris sur des
parties de B3, donnent une valeur bien plus grande aux cartes (une carte en
main ≈ 3 PV, contre ≈ 0,4 PV en 1re génération) ; c'est le premier
réglage qui dépasse B2, de peu (la mesure refaite sur deux fois plus de
parties donne +46 : la 1re mesure était basse par hasard). La 3e
génération apporte encore un peu (+14 en face-à-face). Le contenu de la
main améliore un peu les prédictions (perte 0,372 contre 0,377), mais pas
le score contre B2, sur ces 1 296 parties (sans doute parce que les cartes en main comptent
déjà beaucoup par leur nombre, et que la recherche joue de toute façon ces
cartes dans ses parties simulées). Poids notables : une Passing Mirage
(blue) en main vaut −1,2, une Dustup (red) +0,8 (par rapport à une carte
quelconque, qui vaut déjà ≈ +0,3 + le poids du héros). Gardés dans le
dépôt : `data/b3/evaluation.txt` (poids avec Aurora, utilisés par `b3`), `data/b3/generation3.txt` (3e génération),
`data/b3/generation2.txt` (`b3:data/b3/generation2.txt`) et
`data/b3/generation1_b1.txt` (1re génération, `b3:data/b3/generation1_b1.txt`).
Coût : le même que B2 (≈ 2,5 s par partie sur un cœur).

Pistes : les gains d'une génération à l'autre diminuent (+46, puis +14) ;
une 4e génération n'apporterait sans doute pas beaucoup plus. Plus
prometteur : une évaluation qui regarde des **paires** de caractéristiques
(ex. vie de l'adversaire × puissance en main : « peut-il finir ? »), ou
apprendre directement ce que la recherche doit choisir (comme AlphaZero),
ou garder les poids pendant tout le tour au lieu d'évaluer seulement au
début des tours.

### Plan du tour entier (`plan`, chantier 2, 2026-12-02)

Bot `plan` (`fab_ai::plan_tour`) : B3, plus un **planificateur** pour
toutes ses décisions pendant son propre tour (phase d'action et choix de
l'arsenal). B3 garde la défense et les réactions pendant le tour adverse.

Pour chaque décision du tour, le planificateur imagine 24 mondes (comme
B3), et dans chacun **énumère les façons de finir le tour** à partir de
chaque option (même recherche que le solveur des puzzles, au plus 2 000
choix essayés par monde ; au-delà, B1 finit le tour depuis les branches
restantes). L'adversaire imaginé joue avec B1. La meilleure fin de tour de
chaque option (létal = 1, sinon l'évaluation apprise de B3) est ensuite
**prolongée** : B1 joue 4 tours de plus pour les deux joueurs, puis la
position est estimée (comme une partie simulée de B3). L'option de
meilleure moyenne est jouée. Le plan est refait à chaque décision.

Réglages (`plan-…`) : `m24` mondes, `n2000` choix par monde, `t4` tours
de prolongation (`t0` : pas de prolongation), `l` : le plan ne décide que
s'il trouve un létal dans au moins `s50` % des mondes, sinon B3 décide.

| Réglage | Contre B3 | Parties |
|---|---|---|
| `plan-t0m8n4000` (fin de tour estimée tout de suite) | 45,6 % (−30 Elo, −48 à −14) | 1 600 |
| `plan-lt0m8n4000` (létal seulement) | 49,6 % (−3 Elo, −20 à +14) | 1 600 |
| `plan` (= `plan-t4m24n2000`), graine 1 | 53,0 % (+21 Elo, −3 à +45) | 800 |
| `plan`, graine 2 | **54,0 % (+28 Elo, +11 à +45)** | 1 600 |

Lecture : chercher le meilleur enchaînement du tour ne suffit pas, il faut
aussi voir la suite (la menace du tour adverse, les cartes gardées pour
bloquer). Avec la prolongation, le gain est net (≈ +26 Elo sur 2 400
parties). Vitesse : du même ordre que B3 (≈ 3 100 s pour 1 600 parties sur
4 threads, contre ≈ 2 400 s pour le plan sans prolongation).

Épreuve A (100 parties B3 contre B3, mêmes puzzles, `epreuve-a --teste plan`) :

| | B3 | plan |
|---|---|---|
| létaux trouvés, défense passive | 72,4 % (362 / 500) | **90,2 %** (451 / 500) |
| létaux trouvés, défense B1 | 47,2 % (103 / 218) | **95,9 %** (209 / 218) |
| résolus au mieux, passive / B1 | 62,4 % / 60,0 % | 66,6 % / 66,5 % |

Le létal raté avec Hala (B3 active Hala au lieu d'attaquer avec Zenith
Blade, adversaire à 3 PV) venait d'une **égalité** : B3 notait toutes les
options à 100 % (il se croyait gagnant de toute façon) et gardait la
première. Le plan le trouve (test `crates/cards/tests/plan_tour.rs`).
**Corrigé aussi dans B2/B3 le 2026-12-02** : voir « Victoire rapide »
ci-dessous (les chiffres du plan ci-dessus sont contre l'ancien B3).

Pistes : plus de mondes ou de choix par monde (niveau réfléchi) ; utiliser
le plan dans les parties simulées de B3 (trop lent aujourd'hui) ; planifier
aussi la défense (fait pour le bloc : « Défense par ensembles » ci-dessous).

### Victoire rapide dans la recherche de B2/B3 (2026-12-02)

Dans les parties simulées, une victoire vaut **1 − 0,005 par tour écoulé**
et une défaite **0 + 0,005 par tour** (comptés jusqu'à 10 tours) ; les
estimations des parties arrêtées sont ramenées entre la moins bonne
victoire et la pire défaite. À chances égales, la recherche préfère donc
gagner tout de suite. Sans cela, quand toutes les options gagnent, elles
sont à égalité et la première est gardée : B3 activait Hala au lieu
d'attaquer avec Zenith Blade pour le létal, et recommençait à chaque tour
(test `crates/cards/tests/bot_letal.rs`). Option `r` du nom (`b3-300r0` :
ancien comportement, sans bonus).

| Mesure (4 threads) | Ancien B3 (`b3-300r0`) | Nouveau B3 |
|---|---|---|
| Face-à-face, 1 600 parties (100 paires × 16) | | **51,2 %** (+8 Elo, −8 à +25), 0 erreur |
| Épreuve A, létaux trouvés, défense passive | 77,2 % (587 / 760) | **83,5 %** (577 / 691) |
| Épreuve A, létaux trouvés, défense B1 | 55,4 % (169 / 305) | **86,4 %** (191 / 221) |
| Épreuve A, létaux de Hala, passive / B1 | 45,4 % / 17,5 % | **86,0 % / 83,9 %** |
| Épreuve A, résolus au mieux, passive / B1 | 61,9 % / 59,9 % | 60,5 % / 62,3 % |

Épreuve A : 162 parties, graine 1, budget 1 000 000. Les parties sont
jouées par le bot testé, donc les puzzles ne sont pas les mêmes d'une
colonne à l'autre. Dans les puzzles du nouveau B3, deux parties Dorinthea
contre Florian restent bloquées (les deux passent jusqu'à la limite de
tours) ; ce blocage existait déjà : en auto-jeu, 12 parties nulles sur 800
avec le nouveau B3 comme avec l'ancien. Corrigé le jour même, voir
« Impasse ».

### Impasse : les deux bots passent leur tour (2026-12-02)

Dans les parties Dorinthea contre Florian, deux B3 passaient leur tour
main pleine, chacun à son tour, sans fin : personne ne pioche, rien ne
bouge. Cause : les parties simulées sont jouées par B1, qui attaque
volontiers ; garder toute sa main pour défendre y paraît bon (l'adversaire
imaginé vient s'écraser dessus). Exemple (tour 101) : passer 53,5 %, la
meilleure attaque 43 % ; même en jouant les parties simulées jusqu'au bout,
passer reste devant (92 % contre 85 %).

Correction (`fab_ai::impasse`, pour B2/B3, le niveau réfléchi et le bot
« plan ») : au début de sa phase d'action, si la position est celle du
début de son tour précédent, où le bot avait passé sans rien jouer, passer
vaut une nulle (½). La recherche essaie alors les autres options, et le bot
ne repasse que si la meilleure vaut moins qu'une nulle. Le moteur, lui,
déclare la partie nulle quand rien ne bouge pendant 6 tours (CR 4.5.4e,
`docs/moteur.md`), ce qui couvre aussi les decks vides avec une carte
injouable en main (cas vu avec B1) et une boucle du miroir Florian
(Scepter of Pain un tour sur deux, entièrement prévenu, la carte pitchée
repiochée). Le moteur seul aide déjà B3 : ses parties simulées partent du
compteur de tours sans changement de la vraie partie.

Dorinthea contre Florian, B3 contre B3, 200 parties (mêmes graines) :

| Version | Dorinthea | Florian | Nulles | Tours en moyenne |
|---|---|---|---|---|
| Avant | 52,0 % | 40,5 % | 15 (limite de tours) | 45,9 |
| Moteur seul | 56,5 % | 41,0 % | 5 (blocage) | 32,3 |
| Bot seul | 59,0 % | 41,0 % | 0 | 32,4 |
| Les deux | 59,0 % | 41,0 % | 0 | 32,4 |

B1 contre B1 (4 000 parties) : 60 parties allaient à la limite de tours
(decks vides, carte injouable en main) ; elles finissent maintenant nulles
vers le tour 40, sans changer les victoires. B3 contre B3 sur les 100
paires (4 parties par paire, 400 parties) : 7 parties à la limite de tours
avant (dont 4 miroirs Florian), 0 après (4 nulles par blocage, toutes en
miroir Florian).

### Pourquoi B3 passe son tour (2026-12-03)

Mesure : `cargo run --release -p fab-sim --bin passes` (B3 contre B3,
200 parties) : 4,7 % des tours passés sans rien jouer, Florian 18 %,
Iyslander 8 %, Arakni 6 %, les autres 1 à 3 %. Causes : poids « cartes
dans le deck » (+0,20, passer = ne pas piocher) plus fort qu'un Runechant
(+0,13), note linéaire qui ne voit pas l'accumulation de Runechants de
Florian, options à 1 % les unes des autres avec 300 itérations. Essais
contre B3 (800 parties) : `b3-300n1` (pas de passe en début de tour si
une attaque est jouable) 49,3 %, −5 Elo (−29 à +19) ; poids du deck à 0
sans réapprendre 44,5 %, −38 Elo. B3 inchangé. Détail et suite :
`docs/journal/2026-12-03-passes-de-b3.md`.

### Défense par ensembles de B3 (2026-12-02)

Le moteur demande les défenseurs une carte à la fois (« défendre avec X »,
puis « passer »). B3 cherchait une décision à la fois et, dans ses parties
simulées, c'est B1 qui finissait la déclaration : « défendre avec X »
valait donc « X, puis ce que B1 ajouterait ». Depuis le 2026-12-02, B3
choisit **tout son bloc d'un coup** (`fab_ai::defense`) :

1. il énumère les blocs possibles (exemplaires identiques comptés une fois,
   équipements sans défense écartés, règles comme Dominate respectées) ;
2. il écarte les blocs qui contiennent une carte inutile : défense 0, ou
   carte qu'on peut retirer en gardant au moins la puissance de l'attaque
   + 1 (marge pour une réaction adverse) ;
3. il note chaque bloc comme ses autres options (monde imaginé, partie
   finie par B1, arrêtée après 4 tours et estimée), **tous les blocs dans
   les mêmes mondes** (comparaison appariée), par élimination successive :
   à chaque manche, la moitié la moins bonne est écartée ;
4. il déclare le bloc retenu carte après carte, puis passe.

Budget : 600 parties simulées par bloc (deux fois les itérations d'une
décision ordinaire ; un bloc de deux cartes en coûtait 900 avant). Option
`d` du nom : `b3-300d0` = ancien B3 (une carte à la fois), `b3-300d1200`,
`m2` pour la marge. B2 ne change pas. Le bot `plan` en profite (sa défense
est celle de B3) ; le niveau réfléchi garde l'ancienne défense.

| Mesure (4 threads, graine 1) | Ancien B3 (`b3-300d0`) | Nouveau B3 |
|---|---|---|
| Face-à-face, 1 600 parties (100 paires × 16) | | **54,2 %** (+29 Elo, +12 à +46), 0 erreur |
| Épreuve B par blocs : regret moyen par bloc (855 positions) | 1,13 point | **0,80 point** |
| Épreuve B par blocs : écart net | 9,6 % | 7,4 % |
| Hala (le plus de regret) | 2,27 | 1,67 |

Gain apparié de regret, position par position (823 positions communes) :
**0,33 ± 0,11 point par bloc**. Épreuve : `epreuve-b --blocs` (voir
`docs/epreuves.md`).

### Politique qui imite B3 (chantier 3, 2026-12-05)

Les parties simulées de B3 sont jouées par B1 pour les deux joueurs. La
politique `fab_ai::imitation` est un bot presque aussi rapide que B1, appris
sur les **choix de B3** : chaque option d'une décision reçoit une note
(Σ poids × caractéristique : type d'option, « c'est le choix de B1 »,
pitch, coût, puissance, défense, mots-clés, la carte elle-même, contexte
de « passer », défense utile ou en trop…), et les poids maximisent la
probabilité (softmax) des choix de B3. En défense, toute carte du bloc de
B3 pas encore déclarée compte comme un bon choix (B3 choisit le bloc
entier, l'ordre de déclaration n'a pas de sens).

- Bot seul : `bi` ; dans B3 : option `i1` (`b3-300i1`) ; autre fichier de
  poids : `bi@chemin`, `b3-300i1@chemin`. Poids : `data/imitation/politique.txt`.
- Récolte et apprentissage : `fab-sim --bin imitation` (`--recolter`,
  `--apprendre`) ; travaux de nuit `recolte-imitation`, `imitation-i1`,
  `temoin-imitation`.

| Mesure (1re génération, 2 000 parties B3 contre B3) | Résultat |
|---|---|
| Choix de B3 retrouvés (parties de test) | 70,2 % (B1 : 67,9 %) ; défense 62 % (B1 : 54 %) |
| `bi` contre B1, 4 000 parties | 62,5 %, **+89 Elo** (+78 à +100) |
| `b3-300i1` contre B3, 800 parties (graine 31) | 53,7 %, +26 Elo (+2 à +50), 1 304 s |
| Témoin `b3-500` contre B3, mêmes parties | 50,6 %, +4 Elo (−20 à +28), 1 579 s |
| `b3-300i1` contre B3, 800 parties (graine 32) | 54,9 %, +34 Elo (+10 à +58), 1 422 s |
| Témoin `b3-500` contre B3, mêmes parties | 50,6 %, +4 Elo (−20 à +28), 1 554 s |
| **Total `b3-300i1`, 1 600 parties** | **54,3 %, ≈ +30 Elo (+13 à +47)**, moins de calcul que le témoin |
| Total témoin `b3-500`, 1 600 parties | 50,6 %, ≈ +4 Elo (−13 à +21) |

Écart entre `b3-300i1` et le témoin : 3,7 points (z ≈ 2,1), à la limite
de la marge d'erreur. B3 reste le bot par défaut tant que les nuits
(`imitation-i1`, `temoin-imitation`, 1 600 parties chacun) ne l'ont pas
confirmé. Suite : `docs/journal/2026-12-05-imitation-b3.md`.

### Racine appariée et mains probables (2026-12-05, essais)

Deux options de B3, **pas encore par défaut** (journal :
`docs/journal/2026-12-05-racine-appariee.md`).

**Racine appariée (`x1`, `b3-300x1`)** : B3 ordinaire essaie une option
par monde imaginé (formule UCB) ; deux options sont donc jugées dans des
mondes différents, et le hasard du monde (main adverse, pioches) brouille
la comparaison. Avec `x1`, toutes les options de la décision sont jouées
**dans les mêmes mondes, avec le même hasard**, puis éliminées par moitiés
(comme la défense par ensembles). Même nombre de parties simulées
(≈ 8 % de temps en plus : plus de copies de la partie).

| Essai (400 parties chacun, 10 decks) | Score | Elo (95 %) |
|---|---|---|
| `b3-300x1` contre `b3`, graine 11 | 54,9 % | +34 (+0 à +68) |
| idem, graine 12 | 54,1 % | +29 (−5 à +63) |
| `b3-300x1` contre `b3-330` (témoin à calcul égal ou plus), graine 13 | 58,5 % | +60 (+26 à +95) |
| **les 1 200 parties** | **55,8 %** | **≈ +41 (≈ +21 à +61)** |

**Mains probables (`y1`, `b3-300y1`)** : le bot suit les cartes que
l'adversaire **garde en main pendant tout son tour** (même objet, CR 3.0.9)
et, dans ses mondes imaginés, tire ces cartes et son arsenal face cachée
avec des poids appris (`data/mains/poids.txt`, outil
`cargo run --release -p fab-sim --bin mains-probables -- --bot b3 --parties 4`) :
les cartes gardées sont surtout des bleues et des réactions de défense,
l'arsenal surtout des réactions d'attaque. Résultat : 50,2 % et 50,9 %
(800 parties, ≈ +4 Elo) : **aucun gain mesurable**, option laissée en
place pour des essais plus fins (lecture des blocs et des passes).

**Prudence (`e0.3`, avec `x1`)** : options classées par 0,7 × moyenne +
0,3 × moyenne de leurs 25 % pires mondes. Contre `b3-300x1` à calcul
identique : 50,4 % sur 800 parties, **neutre**.

### Les trois réglages ensemble (`b3-1000x1i1`, 2026-12-06)

1 000 itérations, racine appariée (`x1`) et parties simulées jouées par
l'imitateur (`i1`). Contre B3, 4 × 100 parties (graines 41 à 44,
`fab-sim --tournoi --bots b3-1000x1i1 b3 --games 1 --seed 4x`, conteneur
à 4 threads, environ 7 min par tranche) :

| Graine | Score | Elo (95 %) |
|---|---|---|
| 41 | 64,5 % | +104 (+36 à +180) |
| 42 | 62,0 % | +85 (+17 à +160) |
| 43 | 62,0 % | +85 (+17 à +160) |
| 44 | 62,5 % | +89 (+21 à +164) |
| **les 400 parties** | **62,7 % (250 V, 148 D, 2 N)** | **≈ +91 (+56 à +127)** |

Le meilleur réglage mesuré à ce jour (b3-1000 seul : +45 ; x1 : +41 ;
i1 : +30). Coût : environ 4 fois le calcul de B3 (100 parties contre B3
en 420 s, B3 contre B3 en 170 s). Ces quatre
réglages sont proposés dans le menu des tournois de l'appli, sous
« B3 renforcé » (`crates/ui/web/entrainer/entrainer.js`).

**Confirmé puis adopté (2026-12-06, soir)** : tournoi d'Antoine dans
l'appli, `b3-1000x1i1` contre `b3`, **61,2 % sur 640 parties (+79 Elo, +52
à +107)**. Gain surtout avec Bravo, Dromai et Ira (76 à 79 %), presque nul
avec Aurora, Iyslander et Hala (45 à 50 %) ; 9 nuls avec Florian.
Depuis, c'est **le niveau 3 des parties contre le joueur** : alias `b3c`
(`fab_ai::NIVEAU_PARTIE`, réglages `fab_ai::B3_COMBINE`), niveau par défaut
de l'appli, de `fab-web` et de `fab-ui`. **`b3` garde son sens** (l'ancien
B3, 300 itérations) : c'est toujours le témoin des tournois, des épreuves
et des nuits ; dans l'appli il s'appelle « Niveau 3 rapide (ancien B3) ».

Temps de réflexion (`cargo run --release -p fab-sim --bin chrono -- --bots
b3c,b3 --parties 6`, une partie à la fois, conteneur) : `b3c` **0,09 s par
décision en médiane**, 0,18 s au 9e décile, 0,41 s au plus, 9 s de
réflexion par partie en médiane (21 s au plus) ; `b3` : 0,02 s, 0,04 s,
0,10 s, 2 s par partie.

### Fin de partie exacte (`exact`, 2026-12-06)

Bot `exact` (`fab_ai::fin_exacte`) : à chaque décision de son tour, il
cherche une **victoire certaine avant la fin du tour** (recherche « et /
ou » : une de mes options suffit, toutes les réponses de l'adversaire
doivent perdre : blocs, réactions, instants, préventions). La preuve doit
tenir pour **toutes les mains adverses possibles à profil près** (une carte
sans capacité pendant mon tour ne compte que par ses valeurs imprimées),
jusqu'à 300 mains ; au-delà, dans 16 mondes au hasard. Prouvé : il joue la
ligne ; sinon B3 décide. Un filtre coopératif (l'adversaire ne se défend
pas) écarte la plupart des décisions en 1 à 2 ms.

Réglages (`exact-…`, puis `+bot` pour le bot de secours, B3 par défaut) :
`m16` mondes au hasard, `n20000` noeuds par preuve, `f5000` noeuds du
filtre, `p300` plafond des mains par profil (`p0` : mondes au hasard
seulement). Mesure : `cargo run --release -p fab-sim --bin fin-exacte --
--parties 400`.

| Bot | Contre B3 (400 parties) | Tours prouvés | Preuves démenties |
|---|---|---|---|
| `exact-p0` (16 mondes au hasard) | 49,8 % | 87 | 1 |
| `exact` (mains par profil) | 49,8 % | 77 | 0 |
| `exact-f1` (témoin : B3 seul) | 49,8 % | – | – |

Les trois versions donnent les **mêmes parties** (197 victoires,
4 nulles) : B3 trouvait déjà chacun des létaux prouvés. Les preuves
arrivent toujours au dernier tour de la partie. Coût : ≈ 17 % du temps de
jeu. B3 reste le bot par défaut. Suite : preuves sur deux tours (journal
`docs/journal/2026-12-06-fin-exacte.md`).

**Deux tours (2026-12-07)** : `fab_ai::fin_exacte::victoire_forcee` prouve
aussi une victoire avant la fin de mon tour suivant (tout le tour adverse
joué au mieux). Diagnostic `fab-sim --bin deux-tours` sur 60 parties B3
contre B3 : 17 victoires forcées en deux tours, **B3 les a toutes
gagnées à temps**. Non branché dans le bot (rien à gagner). Journal
`docs/journal/2026-12-07-deux-tours.md`.

## La phase de side (étape 6)

Avant chaque partie, chaque joueur choisit son équipement et les 40 cartes
de son deck dans son card-pool de 55 (CR 4.1.4 à 4.1.6, TRP 7.4), dans
l'ordre officiel : premier joueur (CR 4.1.3), arène sans voir celle de
l'adversaire, présentation des arènes (CR 4.1.5), puis deck. Code :
`fab_match::preparer_manche` et le trait `Side` ; façons de choisir des
bots : `crates/ai/src/side.rs`.

| Side | Règle |
|---|---|
| `liste` | la première carte de chaque zone qui trouve sa place, les 40 premières cartes de la liste (l'ancien choix provisoire) |
| `appris` | la table apprise `data/side/b1.txt`, propre à chaque paire de héros (par défaut) |
| `general` | la même table, mais l'entrée « contre n'importe qui » du héros (sert à mesurer) |
| `hasard` | tout au hasard (sert à apprendre) |

**Apprentissage** (`--apprendre-side`, ≈ 3 minutes sur 4 cœurs) : pour
chacune des 81 paires, 20 000 parties B1 contre B1 où le premier deck tire
son équipement (une option par zone) et ses 40 cartes au hasard, l'autre
gardant le choix `liste` (ou, avec `--side-adverse appris`, le choix de
la table actuelle : c'est ainsi qu'a été faite la table du 2026-11-26, pour
qu'un deck apprenne à jouer contre les équipements que l'adversaire prend
vraiment, comme les Nullrune contre Iyslander). Une régression linéaire estime ce que chaque
exemplaire de carte et chaque équipement change aux chances de gagner
(avec « je commence » comme variable à part). L'estimation d'une paire est
tirée vers l'estimation générale du deck (pénalité « ridge » λ = 1 000).
Le choix appris garde le meilleur équipement de chaque zone et les 40
exemplaires les mieux notés.

```bash
cargo run --release -p fab-sim -- --apprendre-side --games 20000 --side-adverse appris
cargo run --release -p fab-sim -- --tournoi --bots b1 b1 --side appris liste --games 4000 --check
```

La table est un fichier texte lisible : pour chaque paire, l'arène choisie,
les cartes laissées hors du deck et, entre crochets, l'écart estimé (en
points de % de victoire par exemplaire) par rapport à la meilleure option de
la zone ou à la moins bonne carte gardée. ⚠️ Ces écarts mesurent ce qui
réussit **à B1** : une carte que B1 joue mal (Arcane Polarity, par exemple)
est mal notée même si elle est bonne entre les mains d'un humain.

### Résultats (2026-11-25, graines différentes de l'apprentissage)

| Mesure | Parties | Score | Écart d'Elo (intervalle à 95 %) |
|---|---|---|---|
| B1 `appris` contre B1 `liste` | 324 000 | **63,5 %** | **+96** (+95 à +98) |
| B1 `general` contre B1 `liste` | 162 000 | 62,0 % | +85 (+83 à +87) |
| B1 `appris` contre B1 `general` (λ = 5 000) | 324 000 | 51,8 % | +12 (+11 à +14) |
| B1 `appris` contre B1 `general` (λ = 1 000, retenu) | 324 000 | 52,0 % | +14 (+13 à +15) |
| B1 `appris` contre B1 `general` (λ = 250) | 324 000 | 52,0 % | +14 (+13 à +15) |
| B2 `appris` contre B2 `liste` | 1 620 | **62,0 %** | **+85** (+68 à +103) |

0 erreur. Le gain vient surtout de l'équipement (ex. Florian : Nebula Blade
plutôt qu'Annals of Sutcliffe, −12,8 points estimés pour Annals ; Ira : Blade
Beckoner Helm plutôt que Mask of the Swarming Claw) et de quelques cartes
que B1 joue mal. B1 `appris` gagne même ses 9 miroirs contre B1 `liste`
(60 à 87 %).

Les tournois (`--tournoi`) et `--decks` utilisent maintenant `--side appris
appris` par défaut ; les chiffres B0 / B1 / B2 plus haut ont été mesurés
avec le choix `liste` des deux côtés.

## Le classement Elo

Si A a `d` points d'Elo de plus que B, A marque en moyenne
`1 / (1 + 10^(−d/400))` point par partie (victoire 1, nulle ½) :
+100 → 64 %, +200 → 76 %, +400 → 91 %, +500 → 95 %.
Calcul : `crates/ai/src/elo.rs` (modèle de Bradley-Terry ; B0 vaut 0).

### Mesurer

```bash
cargo run --release -p fab-sim -- --tournoi --bots b1 b0 --games 1000 --check
```

Le premier bot joue chacun des 9 decks contre le second avec chacun des 9
decks (81 paires, miroirs compris), `--games` parties par paire, en
alternant les places et le joueur qui choisit qui commence. Le simulateur
affiche l'écart d'Elo avec son intervalle à 95 % et la matrice des scores.

`--bots b1 b0` marche aussi avec `--decks a b` (une seule paire). Pour B2 :

```bash
cargo run --release -p fab-sim -- --tournoi --bots b2 b1 --games 20 --check
cargo run --release -p fab-sim -- --tournoi --bots b2 b0 --games 20 --check
```

(≈ 15 et 9 minutes dans le conteneur de Claude, 4 cœurs.)

### Classement commun (2026-11-23)

| Bot | Elo | Mesuré sur |
|---|---|---|
| B0 | 0 | référence |
| B1 | **+511** | 81 000 parties contre B0 |
| B2 | **+796** | 1 620 parties contre B1 (83,9 %, +287 ± 23) et 1 620 contre B0 (98,8 %) |

Calcul commun par Bradley-Terry sur les trois confrontations (contre B0
seul, B2 obtient +770 : à 99 %, l'écart est mal mesuré). Ces mesures sont
faites avec B2 qui imagine la main adverse dans le **card-pool** ; quand il
connaissait les 40 cartes exactes, il faisait 83,6 % contre B1 (même force,
à la précision près).

**B2 contre B1 : 83,9 %, 0 erreur (vérification `--check`), 2 nulles par
blocage.** Score de B2 (%), ligne = deck de B2, colonne = deck de B1
(20 parties par case) :

| B2 \ B1 | ira | hala | dorint. | bravo | iyslan. | florian | levia | dromai | arakni | moy. |
|---|---|---|---|---|---|---|---|---|---|---|
| ira | 100 | 85 | 95 | 90 | 100 | 100 | 100 | 65 | 100 | 93 |
| hala | 85 | 98 | 95 | 90 | 100 | 90 | 100 | 35 | 100 | 88 |
| dorinthea | 100 | 100 | 100 | 100 | 100 | 85 | 100 | 40 | 100 | 92 |
| bravo | 100 | 100 | 100 | 95 | 100 | 95 | 100 | 100 | 100 | 99 |
| iyslander | 80 | 85 | 90 | 85 | 100 | 70 | 95 | 30 | 100 | 82 |
| florian | 100 | 80 | 100 | 100 | 100 | 100 | 100 | 55 | 100 | 93 |
| levia | 50 | 5 | 0 | 30 | 70 | 25 | 80 | 15 | 55 | 37 |
| dromai | 100 | 100 | 100 | 95 | 100 | 100 | 100 | 90 | 100 | 98 |
| arakni | 100 | 52 | 40 | 75 | 100 | 65 | 100 | 35 | 100 | 74 |

Points faibles restants : **Levia** (37 %, le blood debt : B1, qui joue
les décisions suivantes et les parties simulées, ne le comprend pas, et
4 tours simulés sont trop courts pour en voir le coût) et **Arakni**
(74 %). Dromai reste très fort, aussi entre les mains de B1.

**B2 contre B0 : 98,8 %** (1 600 victoires, 18 défaites, 2 nulles,
0 erreur), dont 91 % avec Levia.

### Résultats de B1 (2026-11-23, 81 000 parties, 0 erreur)

**B1 contre B0 : 95,0 % → B1 = +512 Elo** (intervalle à 95 % : +506 à +517).

Score de B1 (%), ligne = deck de B1, colonne = deck de B0 :

| B1 \ B0 | ira | hala | dorint. | bravo | iyslan. | florian | levia | dromai | arakni | moy. |
|---|---|---|---|---|---|---|---|---|---|---|
| ira | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 |
| hala | 100 | 100 | 99 | 100 | 100 | 100 | 100 | 99 | 100 | 100 |
| dorinthea | 99 | 98 | 96 | 98 | 100 | 98 | 100 | 80 | 100 | 96 |
| bravo | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 |
| iyslander | 98 | 99 | 97 | 99 | 100 | 98 | 100 | 88 | 99 | 98 |
| florian | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 96 | 100 | 100 |
| levia | 62 | 44 | 35 | 59 | 96 | 47 | 98 | 61 | 69 | 64 |
| dromai | 99 | 100 | 99 | 100 | 98 | 98 | 100 | 98 | 100 | 99 |
| arakni | 100 | 99 | 99 | 100 | 100 | 98 | 100 | 96 | 100 | 99 |

**B1 contre B1** (score du deck de la ligne contre celui de la colonne) :
ce sont les matchups « joués par B1 ». Ils reflètent surtout ce que B1 sait
faire de chaque deck, **pas** la vraie force des decks.

| ligne \ colonne | ira | hala | dorint. | bravo | iyslan. | florian | levia | dromai | arakni | moy. |
|---|---|---|---|---|---|---|---|---|---|---|
| ira | 50 | 80 | 79 | 23 | 89 | 49 | 96 | 12 | 98 | 64 |
| hala | 19 | 50 | 41 | 5 | 66 | 28 | 100 | 3 | 99 | 46 |
| dorinthea | 22 | 59 | 50 | 20 | 54 | 20 | 100 | 3 | 94 | 47 |
| bravo | 78 | 94 | 81 | 50 | 80 | 50 | 99 | 42 | 99 | 75 |
| iyslander | 11 | 35 | 46 | 19 | 50 | 10 | 94 | 1 | 73 | 38 |
| florian | 51 | 74 | 80 | 52 | 91 | 53 | 96 | 10 | 96 | 67 |
| levia | 5 | 0 | 0 | 1 | 6 | 5 | 50 | 2 | 7 | 8 |
| dromai | 85 | 98 | 97 | 56 | 98 | 89 | 98 | 52 | 99 | 86 |
| arakni | 2 | 1 | 6 | 1 | 27 | 4 | 93 | 1 | 50 | 21 |

Vitesse : ≈ 7 000 parties/s (B1 contre B0) dans le conteneur de Claude
(4 cœurs) ; un tournoi complet de 81 000 parties prend ≈ 12 s.
