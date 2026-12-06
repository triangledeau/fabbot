# 2026-12-06 — Le B3 combiné devient le niveau 3 des parties

- Agent : Claude (fil « Passer B3 combiné par défaut »)
- Branche : `claude/project-thread-s3k8xq`

## Pourquoi
Tournoi d'Antoine dans l'appli : `b3-1000x1i1` contre `b3`, 61,2 % sur 640
parties (+79 Elo, de +52 à +107), après +91 Elo sur 400 parties dans la
journée. Antoine a accepté d'en faire le B3 par défaut en partie.

## Ce qui change
- `fab_ai::NIVEAU_PARTIE = "b3c"`, alias de `fab_ai::B3_COMBINE =
  "b3-1000x1i1"` dans `creer_agent`. Un seul endroit à changer si un
  meilleur réglage arrive ; les sauvegardes gardent « b3c ».
- Niveau par défaut `b3c` : page Jouer (`decks.js`, les choix enregistrés
  repassent une fois à `b3c`, marque `n4`), écran de partie (`partie.js`),
  conseil et « jouer pour moi » (`extras.js`), serveur (`/api/conseil`,
  `/api/auto`), `fab-web --niveau`, `fab-ui --niveau`.
- L'ancien B3 reste proposé : « Niveau 3 rapide (ancien B3) ».
- **`b3` ne change pas de sens** : tournois, épreuves et travaux de nuit
  (`tools/nuit/travaux.txt`, rien à modifier) gardent l'ancien B3 comme
  témoin. Une note le rappelle en tête de `travaux.txt`.
- Pas touché : l'appli Android (`crates/android/src/lib.rs` garde `b3`),
  zone de l'autre compte.
- Nouvel outil `fab-sim --bin chrono` : temps de réflexion par décision.

## Mesures
`cargo run --release -p fab-sim --bin chrono -- --bots b3c,b3 --parties 6`
(conteneur, une partie à la fois, 1 288 décisions à plusieurs options) :

| Bot | Médiane | 9e décile | Max | Réflexion par partie (médiane / max) |
|---|---|---|---|---|
| `b3c` | 0,09 s | 0,18 s | 0,41 s | 9 s / 21 s |
| `b3` | 0,02 s | 0,04 s | 0,10 s | 2 s / 6 s |

Essai de `fab-web` compilé : nouvelle partie sans niveau → `b3c` ; partie
complète Hala contre Dorinthea jouée par l'API (mes coups par B1) :
attente après un coup 0,13 s au 9e décile, 0,29 s au plus.
