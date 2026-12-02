# 2026-12-02 — Parties bloquées Dorinthea contre Florian

Agent : Claude. Branche : `claude/project-thread-ft8ka9`.

## Le problème

Des parties Dorinthea contre Florian allaient jusqu'à la limite de 200
tours et finissaient nulles (12 sur 800 en auto-jeu B3).

## Trois causes

1. **Blocage non reconnu (moteur, vu avec B1)** : decks vides, Dorinthea
   garde Lay Low en main (réaction de défense ; elle ne rapporte que 2 en
   pitch, l'arme coûte 3), Florian n'a plus rien. Personne ne peut agir,
   mais le blocage n'était détecté que mains vides.
2. **Impasse entre deux B3** : chacun passe son tour main pleine, rien ne
   bouge. Les parties simulées sont jouées par B1, qui attaque : garder sa
   main pour défendre y paraît meilleur (tour 101 : passer 53,5 %, meilleure
   attaque 43 % ; parties simulées jusqu'au bout : 92 % contre 85 %).
3. **Boucle dans le miroir Florian** : un tour sur deux, Scepter of Pain
   entièrement prévenu par Arcane Barrier ; la carte pitchée revient sous
   le deck puis en main. Les vies ne bougent plus.

## Corrections

- Moteur (`no_progress`, `crates/engine/src/flow.rs`, causes 1 et 3) : partie nulle
  (CR 4.5.4d-e) quand, pendant 6 tours, ni les vies, ni les cimetières, ni
  les bannissements, ni le nombre de permanents, ni le nombre de cartes
  deck + main + arsenal de chaque joueur ne changent. Tests :
  `crates/cards/tests/regles_blocage.rs` (4 tests, 3 échouaient avant).
- Bots (`crates/ai/src/impasse.rs`, branché dans B2/B3, le niveau réfléchi
  et le bot « plan ») : au début de sa phase d'action, si la position est
  celle de son tour précédent où il avait passé sans rien jouer, passer
  vaut une nulle ; la recherche essaie les autres options et le bot ne
  repasse que si la meilleure vaut moins de ½. Tests :
  `crates/cards/tests/bot_impasse.rs`.

## Mesures

Dorinthea contre Florian, B3 contre B3, 200 parties, mêmes graines :

| Version | Dorinthea | Florian | Nulles | Tours |
|---|---|---|---|---|
| Avant | 52,0 % | 40,5 % | 15 (limite) | 45,9 |
| Moteur seul | 56,5 % | 41,0 % | 5 (blocage) | 32,3 |
| Bot seul | 59,0 % | 41,0 % | 0 | 32,4 |
| Les deux | 59,0 % | 41,0 % | 0 | 32,4 |

Le moteur seul aide déjà B3 : ses parties simulées partent de la position
réelle, avec le compteur de tours sans changement ; repasser y mène à une
nulle.

B1 contre B1 (4 000 parties) : 60 parties à la limite de tours avant,
0 après (nulles par blocage vers le tour 40), victoires inchangées.

B3 contre B3, 100 paires × 4 parties : 7 parties à la limite de tours
avant, 0 après (4 nulles par blocage, toutes en miroir Florian ; la
signature finale du moteur ne change pas les chiffres Dorinthea–Florian
ci-dessus).
