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
- Tests : `crates/cards/tests/bot_imitation.rs`.

## Données existantes

Aucune partie de B3 n'était enregistrée avec ses coups (la Surface ne
garde que des résumés, 660 Ko ; l'auto-jeu ne garde que les positions de
début de tour, en mémoire). Récolte refaite.

## Mesures

Coût : `bi` contre `bi` ≈ 1,6 fois le temps de `b1` contre `b1` (partie
entière, moteur compris).

(à compléter)

## Point de reprise

1. Récolte : `cargo run --release -p fab-sim --bin imitation -- --recolter
   --parties 20 --seed 1 --sortie /tmp/imit/recolte-1.bin` (2 000 parties,
   ≈ 70 min sur 4 threads ; fichier hors dépôt, ≈ 180 Mo).
2. Apprentissage : `... --bin imitation -- --apprendre /tmp/imit/recolte-1.bin
   --sortie /tmp/imit/politique.txt`.
3. Mesure : `fab-sim --tournoi --bots b3-300i1@/tmp/imit/politique.txt b3
   --games 8 --check`, et le témoin à calcul égal (B3 avec autant
   d'itérations de plus que la politique coûte de temps en plus).
