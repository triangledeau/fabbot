# 2026-12-04 — Voir plusieurs tours d'avance (Claude, branche `claude/project-thread-2nd9xq`)

## Constat

B3 choisit une décision à la fois : pour chaque option, 300 mondes
imaginés, parties simulées sur 4 tours **jouées par B1 pour les deux
joueurs**, puis note apprise. Il regarde donc 4 tours devant lui, mais en
s'imaginant jouer comme B1. Le bot `plan` (PR 116) cherchait toutes les fins
du tour en cours, puis revenait à B1 : il voyait mieux le tour présent, pas
les suivants (51 % contre le B3 actuel). Les réglages de la note plafonnent
pour la même raison.

## Ce qui est codé (`crates/ai/src/b2.rs`)

- Option `g` (`guide_tours`) et `k` (`guide_iterations`) : dans les parties
  simulées, pendant les `g` premiers tours, les décisions des deux joueurs
  sont prises par un petit B3 (`k` itérations, ses propres parties simulées
  jouées par B1).
- Option `w` (`verif_mondes`) et `q` (`verif_options`, 3 par défaut) :
  « vérification guidée ». B3 fait sa recherche ordinaire, puis rejoue ses
  `q` options les plus visitées dans `w` mondes (les mêmes mondes et le même
  hasard pour chaque option), avec des parties simulées guidées pendant `g`
  tours (2 si `g` absent) ; il joue la meilleure moyenne. Seulement pour les
  décisions de priorité.

## Mesures (conteneur, 4 cœurs, tournoi 10×10 decks, 2 parties par paire)

| Bot contre B3 | Score | Elo | Calcul par partie |
|---|---|---|---|
| `b3-100` (référence, 4 parties par paire) | 40,6 % | −66 (−101 à −32) | ≈ 1,3 s |
| `b3-100g1k10` | 39,0 % | −78 (−129 à −30) | ≈ 55 s |
| `b3-300w24z0` (prend la meilleure moyenne) | 46,5 % | −24 (−73 à +24) | ≈ 70 s |
| `b3-300w32` (change d'avis seulement avec 2 erreurs-types d'écart, ≈ 4 % des décisions), graine 2 | 56,5 % | +45 (−2 à +95) | ≈ 120 s |

| `b3-300w32`, graine 3 | 53,0 % | +21 (−27 à +70) | ≈ 120 s |
| `b3-300w32`, les 400 parties | 54,8 % | ≈ +33 (≈ −2 à +68) | |
| `b3-1000` (témoin : plus de calcul seulement), graine 2 | 56,5 % | +45 (−2 à +95) | ≈ 15 s |

**Nuit du 5 au 6/12 (Surface, 600 parties chacun, graine 11)** :

| Bot contre B3 | Score | Elo |
|---|---|---|
| `b3-300w32` | 53,6 % | +25 (−3 à +53) |
| `b3-1000` (témoin) | 56,4 % | +45 (+17 à +73) |

Total `b3-300w32` sur 1 000 parties : 54,1 % (≈ +28 Elo). 5 h 09 de
Surface contre 32 min pour le témoin.

**Verdict** : les tours guidés n'apportent rien de plus que du calcul ;
piste arrêtée (options gardées, B3 inchangé). Le témoin montre qu'un B3 à
1 000 itérations bat B3 de façon sûre (+45 Elo).

Dans le conteneur, le témoin faisait aussi bien que `b3-300w32` pour 8 fois moins de calcul : à
ce stade, rien ne prouve que les tours guidés apportent plus que du calcul
en plus. La nuit mesure les deux (`plusieurs-tours`, `temoin-calcul`).

Force du petit B3 comme joueur : `b3-10` bat B1 à 58,4 % (+59 Elo),
`b3-30` à 78,5 % (+225).

## Reprise

- Compiler : `cargo build --release -p fab-sim`.
- Mesurer : `fab-sim --tournoi --bots b3-300w32 b3 --games 2 --threads 4 --seed 2`
  (≈ 75 min dans le conteneur).
