# 2026-12-05 — Chantier 3 : un bot simple qui imite B3

Agent : Claude. Branche : `claude/project-thread-tt09xc`.

## Idée

B3 finit ses parties simulées avec B1 (règles fixes) pour les deux
joueurs : il ne voit pas plus loin que la qualité de B1. Le chantier 3
(`docs/feuille-de-route-top8.md`) remplace B1 par une politique **apprise
en imitant B3**, presque aussi rapide que B1.

## Ce qui est codé

- `fab_ai::imitation` : chaque option d'une décision reçoit des
  caractéristiques (type d'option, « c'est le choix de B1 », valeur de
  pitch, coût, puissance, défense, mots-clés, la carte elle-même par type
  de décision, contexte de « passer », défense utile / en trop, pitch en
  trop…). Note = Σ poids × caractéristique ; probabilité = softmax.
  Apprentissage par AdaGrad sur la perte logarithmique des choix de B3.
- Poids par nom dans `data/imitation/politique.txt` (fichier de départ :
  seul « choix de B1 » = 1, donc la politique joue exactement comme B1,
  vérifié par un test).
- Bot `bi` (`bi@chemin` : autre fichier), option `i1` de B2/B3 (parties
  simulées jouées par la politique), `b3-300i1@chemin`.
- `fab-sim --bin imitation` : `--recolter` (parties B3 contre B3, chaque
  décision à plusieurs options écrite avec le choix de B3, fichier binaire
  écrit au fil des parties) et `--apprendre f1.bin f2.bin --sortie p.txt`
  (une partie sur 10 gardée pour le test ; affiche par type de décision la
  part des choix de B3 retrouvés, politique contre B1).
- Au passage : l'option `z` de B3 (`b3-300w32z3`) n'était pas lue (nom
  refusé) ; corrigé.
- Poids de la 1re génération dans `data/imitation/politique.txt` (B3 par
  défaut ne s'en sert pas : seulement `bi` et l'option `i1`).
- Tests : `crates/cards/tests/bot_imitation.rs`.

## Données existantes

Aucune partie de B3 n'était enregistrée avec ses coups (la Surface ne
garde que des résumés, 660 Ko ; l'auto-jeu ne garde que les positions de
début de tour, en mémoire). Récolte refaite.

## Mesures

Conteneur de Claude, 4 threads.

Coût : par décision, la politique coûte à peu près comme B1 (≈ 2 µs) ;
une partie `bi` contre `bi` dure plus longtemps (595 décisions au lieu de
375 : elle défend et pitche davantage). Dans B3, `b3-300i1` a calculé
moins longtemps que le témoin `b3-500` (1 304 s et 1 422 s contre 1 579 s
et 1 554 s pour 800 parties).

Imitation (2 000 parties de récolte, 1 sur 10 gardée pour le test) : choix
de B3 retrouvés 70,2 % (B1 : 67,9 %). Gain surtout en défense (62,3 %
contre 54,2 %) et sur les cibles (70 % contre 67 %) ; priorité 78,6 %
contre 78,5 % (les attaques et les passes restent celles de B1). Avec 500
parties seulement : 69,4 % ; plus de parties n'aide presque plus, ce sont
les caractéristiques qui limitent.

| Mesure | Résultat |
|---|---|
| `bi` (500 parties de récolte) contre B1, 4 000 parties | 58,9 %, +63 Elo |
| `bi` (2 000 parties) contre B1, 4 000 parties | 62,5 %, +89 Elo (+78 à +100) |
| `b3-300i1` (500) contre B3, 200 parties | 53,2 % (bruit) |
| `b3-300i1` (2 000) contre B3, graines 31 et 32, 1 600 parties | 53,7 % et 54,9 % → **54,3 %, ≈ +30 Elo (+13 à +47)** |
| Témoin `b3-500` contre B3, mêmes graines | 50,6 % et 50,6 % → 50,6 %, ≈ +4 Elo |

Conclusion honnête : la politique rend B3 meilleur contre B3 (intervalle
au-dessus de 0) pour moins de calcul que 500 itérations, mais l'écart avec
le témoin (3,7 points, z ≈ 2,1) est à la limite de la marge d'erreur.
**B3 par défaut inchangé** ; les nuits confirment (`imitation-i1` et
`temoin-imitation`, 1 600 parties chacun sur la Surface).

## Suite proposée

1. Si les nuits confirment : B3 par défaut = `b3-300i1` (une ligne dans
   `ReglagesB2::b3`), puis refaire les mesures qui dépendent de B3.
2. Boucle d'amélioration : récolter avec `b3-300i1` (meilleur que B3),
   réapprendre (2e génération), remesurer ; la récolte de nuit
   (`recolte-imitation`) fournit les données.
3. Caractéristiques de priorité (attaquer ou passer, ordre des attaques) :
   c'est là que la politique copie encore B1.
4. Imiter le niveau réfléchi plutôt que B3 (feuille de route).
5. Essayer `i1` avec l'option `x1` (racine appariée, autre fil du
   2026-12-05) : les deux changent des choses différentes.

## Point de reprise

1. Récolte : `cargo run --release -p fab-sim --bin imitation -- --recolter
   --parties 20 --seed 1 --sortie /tmp/imit/recolte-1.bin` (2 000 parties,
   ≈ 53 min sur 4 threads ; fichier hors dépôt, 131 Mo ; les nuits en
   écrivent dans `resultats\imitation\` sur la Surface).
2. Apprentissage : `... --bin imitation -- --apprendre /tmp/imit/recolte-1.bin
   --sortie /tmp/imit/politique.txt`.
3. Mesure : `fab-sim --tournoi --bots b3-300i1@/tmp/imit/politique.txt b3
   --games 8 --check`, et le témoin à calcul égal (B3 avec autant
   d'itérations de plus que la politique coûte de temps en plus).
