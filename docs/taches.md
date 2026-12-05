# Tâches en cours

Tableau de coordination entre les agents (sessions Claude, Antigravity…).
Règles : `AGENTS.md`, « Travailler à plusieurs ». Chaque agent ajoute sa
ligne en commençant (et la fait arriver sur `main` tout de suite), puis la
retire en finissant.

## En cours

| Début | Agent | Branche | Tâche | Zone touchée (crates, fichiers) |
|---|---|---|---|---|
| 2026-11-26 | Claude | `claude/project-thread-0p5cpk` | Didacticiel « Apprendre » des règles (phase 2 du rapatriement) | `crates/ui/web/apprendre/` (nouveau), `crates/ui/src/api_apprendre.rs` (nouveau), quelques lignes dans `serveur.rs`, `index.html`, `accueil.js` |
| 2026-11-26 | Claude | `claude/vigilant-fermat-iq5cjs` | B2/B3 : estimation qui comprend le blood debt et les cartes bannies (Levia), mesurée contre B2 | `crates/ai/src/b2.rs`, `b3.rs` (recherche seulement), `docs/bots.md` |
| 2026-12-03 | Claude | `claude/project-thread-whq9uf` | B3 / Florian : accumuler les Runechants (menace de létal dans la note de B3, B1 qui accumule dans les parties simulées), réapprentissage et mesure | `crates/ai/src/b3.rs`, `b1.rs`, `b2.rs`, `vue.rs`, `crates/sim/src/main.rs`, `data/b3/` |
| 2026-12-04 | Claude | `claude/project-thread-2nd9xq` | B3 : voir plusieurs tours d'avance (parties simulées guidées par un petit B3 au lieu de B1), mesure contre B3 | `crates/ai/src/b2.rs` (option `g`), `docs/bots.md`, `tools/nuit*` (liste de travaux) |
| 2026-12-05 | Claude | `claude/project-thread-tt09xc` | Chantier 3 : politique apprise qui imite B3 (remplace B1 dans les parties simulées), apprentissage et mesure contre B3 | `crates/ai/src/imitation.rs` (nouveau), quelques lignes dans `b2.rs` et `lib.rs`, `crates/sim/src/bin/imitation.rs` (nouveau), `data/imitation/`, `docs/bots.md` |
| 2026-12-05 | Claude | `claude/project-thread-65qsm0` | Angles neufs pour B3 : diagnostic, essai « racine appariée » (options comparées dans les mêmes mondes, élimination par moitiés), mesure contre B3 | `crates/ai/src/b2.rs` (option `x`), `docs/bots.md`, `docs/journal/` |
| 2026-11-29 | Claude (compte Android) | `claude/lucid-keller-v2bhgx` | Appli Android, jalon 4 : tous les écrans écrits ; attend l'essai d'Antoine sur le téléphone et ses retours (brief : `docs/android.md`) | `crates/android/`, `android/`, `docs/android.md`, `docs/android/` |

## Découpage conseillé des prochaines tâches

Tâches qui peuvent avancer **en parallèle** sans se gêner (zones
différentes). La liste détaillée est dans `docs/suivi.md`, « Prochaine
tâche ».

| Tâche | Zone principale | Peut tourner en même temps que |
|---|---|---|
| B3 : évaluation apprise par auto-jeu | `crates/ai/` (nouveau module), `docs/bots.md` | procédure « nouveau deck », corrections de cartes |
| Procédure « nouveau deck » (10e deck) | `docs/`, `crates/cards/src/real/`, `data/decks/` | B3 |
| Corrections de cartes signalées par le propriétaire | `crates/cards/src/real/<classe>.rs`, `crates/cards/tests/` | tout, sauf un autre agent sur le même deck |
| Améliorations de B2 (Levia, vitesse) | `crates/ai/src/b2.rs`, `determinisation.rs` | procédure « nouveau deck » ; **pas** avec B3 si B3 modifie la même évaluation |
| Phase de side apprise avec B2 | `crates/ai/src/side.rs`, `data/side/` | tout ce qui ne touche pas `data/side/` |
| Interface web | `crates/ui/` | tout |
| Appli Android (brief : `docs/android.md`) | `crates/android/`, `android/` | tout ; relancer le test des sélecteurs si `crates/ui/web/` change |
