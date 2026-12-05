# 2026-12-05 — Angles neufs pour B3 : racine appariée, mains probables

Agent : Claude (session de projet). Branche : `claude/project-thread-65qsm0`.
Demande d'Antoine : « changer d'angle, penser out of the box » pour le
niveau de jeu, alors que les réglages de la note plafonnent (~51 %).

## Diagnostic (comment B3 cherche)

- Pour chaque décision : 300 itérations. Une itération = un monde imaginé
  (main adverse, arsenal face cachée et ordre des decks tirés au hasard,
  `determinisation.rs`), une option essayée (formule UCB), puis B1 joue
  les deux joueurs pendant 4 tours et la note apprise juge.
- Arbre limité à la décision présente (Monte Carlo « à plat ») ; les
  décisions suivantes du même tour sont jouées par B1 (le `plan` et la
  défense par ensembles corrigent en partie).
- Main adverse : tirée **uniformément** dans son card-pool (moins les
  cartes vues), sans rien déduire de ce que l'adversaire a fait.
- Chaque option est jugée dans des mondes différents : le hasard du monde
  pèse plus que l'écart entre deux options proches. Signe : B3 à 1 000
  itérations bat B3 à 300 de +45 Elo (bruit de mesure, pas manque d'idées).
- B0 jusqu'au bout dans les parties simulées : déjà mesuré, −99 Elo par
  rapport à B1 (`docs/bots.md`).

## Angles proposés (par gain espéré / coût)

1. **Racine appariée** : options comparées dans les mêmes mondes,
   élimination par moitiés. Bon marché. **Fait : +41 Elo.**
2. **Mains probables** (validé par Antoine) : lire la main adverse.
   Première version faite (cartes gardées pendant un tour adverse +
   arsenal, poids appris) : **rien de mesurable**.
3. **Note plus riche** (croisements par matchup, petit réseau appris la
   nuit) : la forme de la note (une somme) limite, pas ses réglages.
   Coût moyen à élevé.
4. **Fins de partie exactes sur 2 tours** (idée d'Antoine) : résoudre
   « mon tour + réponse adverse » dans des mondes tirés, avec un plafond de
   nœuds (au-delà : position « non solvable », B3 ordinaire). Extension de
   `plan` (1 tour exact, létal seul : neutre). Coût élevé, gain incertain.
5. **Bibliothèque d'ouvertures** (idée d'Antoine) : la pioche empêche un
   livre au sens des échecs ; version adaptée : par matchup, précalculer la
   nuit avec beaucoup de calcul les choix des 1-2 premiers tours selon le
   type de main (pitch, arsenal, bloquer ou non) et les mettre en table.
   Coût : une session de code + plusieurs nuits ; gain inconnu.
6. **Parties d'Antoine contre le bot** comme banc d'essai (déjà au backlog).

## Essai 1 : racine appariée (`x1`)

`ReglagesB2::racine_appariee`, `IsmctsAgent::racine_par_elimination`
(`crates/ai/src/b2.rs`) : les options de la racine sont jouées dans les
mêmes mondes, avec le même hasard (même graine du moteur), éliminées par
moitiés ; même budget de parties simulées. Coût en temps : 146 s contre
135 s pour 100 parties B3 contre B3 (+8 %, copies de la partie).

| Essai (400 parties, 10 decks, 4 par paire) | Score | Elo (95 %) |
|---|---|---|
| `b3-300x1` contre `b3`, graine 11 | 54,9 % | +34 (+0 à +68) |
| idem, graine 12 | 54,1 % | +29 (−5 à +63) |
| `b3-300x1` contre `b3-330` (témoin : 10 % de calcul en plus), graine 13 | 58,5 % | +60 (+26 à +95) |
| **total 1 200 parties** | **55,8 %** | **≈ +41 (≈ +21 à +61)** |

Commande : `fab-sim --tournoi --bots b3-300x1 b3 --games 4 --threads 4 --seed 11`.
Nuit : travaux `racine-appariee` (1 000 parties contre `b3-330`) et
`racine-appariee-1000` (le gain tient-il à 1 000 itérations ?).

## Essai 2 : mains probables (`y1`)

`crates/ai/src/mains_probables.rs` : `Suivi` (objets de la main adverse
et premier tour où ils ont été vus ; « gardée » = un tour adverse est
passé depuis), tirage pondéré dans `determinisation::determiniser_avec`,
poids appris par `--bin mains-probables` (400 parties B3 contre B3,
graine 21) dans `data/mains/poids.txt`. Gardées : bleues, réactions de
défense (Autumn's Touch ×4, Reduce to Runechant bleu ×4, Test of
Agility ×3,9) ; arsenal : réactions d'attaque (Chorus of Rotwood ×9,
Overpower ×7, Pummel ×5,5).

| Essai (400 parties) | Score | Elo (95 %) |
|---|---|---|
| `b3-300y1` contre `b3`, graine 11 | 50,2 % | +2 (−32 à +36) |
| idem, graine 12 | 50,9 % | +6 (−28 à +40) |

Aucun gain mesurable. Pistes si on y revient : lire aussi les blocs
(l'adversaire n'a pas bloqué un coup lourd → peu de cartes de défense),
les passes, et l'utiliser avec la racine appariée (`x1y1`) ; poids appris
sur le comportement de B3, à vérifier contre un humain.

## Essai 3 : prudence (`e0.3`, idée d'Antoine)

Tester les options contre les mains adverses les plus défavorables. Le
pire cas pur rendrait le bot paranoïaque ; version mêlée : avec la racine
appariée, chaque option est classée par 0,7 × sa moyenne + 0,3 × la
moyenne de ses 25 % pires mondes (`ReglagesB2::prudence`).

| Essai (400 parties, calcul identique) | Score | Elo (95 %) |
|---|---|---|
| `b3-300x1e0.3` contre `b3-300x1`, graine 41 | 51,1 % | +8 (−26 à +42) |
| idem, graine 42 | 49,6 % | −3 (−37 à +31) |

Neutre (50,4 % sur 800 parties). Option laissée en place (0 par défaut).

## Divers

- L'option `z` (écart de la vérification guidée) n'était pas lue dans le
  nom du bot (`b3-300w32z2` refusé) : corrigé.
- Tests : `crates/cards/tests/mains_probables.rs` (6 tests).

## Suite proposée

- Si la nuit confirme : `x1` dans les réglages par défaut de B3 (à décider
  avec Antoine ; changer B3 change la référence des autres fils).
- Puis angle 3 (note plus riche) ou 4 (fins de partie exactes).
