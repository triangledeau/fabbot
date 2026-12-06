# 2026-12-06 — Réglages « B3 renforcé » dans les tournois de l'appli

Agent : Claude. Branche : `claude/project-thread-pmzna0`.

## Demande

Antoine voulait voir dans les tournois de l'appli (Entraîner → Tournoi des
bots) ce que donnent les réglages de B3 mesurés meilleurs, jusque-là
accessibles seulement par `fab-sim`.

## Fait

- Menu « Niveau » des tournois (`crates/ui/web/entrainer/entrainer.js`) :
  après B0 à B3, un groupe « B3 renforcé (réglages mesurés, plus lents) »
  avec `b3-1000` (« calcule 3 fois plus »), `b3-300x1` (« compare ses
  coups sur les mêmes mains »), `b3-300i1` (« simule avec son
  imitateur ») et `b3-1000x1i1` (« les trois réglages ensemble »).
- Sous chaque menu, une phrase explique le niveau choisi et sa mesure.
- Résultats et historique : noms courts (« B3 calcul ×3 », « B3 mêmes
  mains », « B3 imitateur », « B3 combiné ») au lieu de `B3-1000X1I1`.
- « 1 parties par paire » corrigé en « 1 partie par paire ».
- Rien à changer côté serveur : `api_tournoi` accepte déjà tout nom de bot
  connu de `fab_ai::creer_agent`. La partie contre le bot garde B3.

## Mesure

`b3-1000x1i1` contre B3, 400 parties : **62,7 %, ≈ +91 Elo (+56 à +127)**,
environ 4 fois le calcul de B3. Détail : `docs/bots.md`, « Les trois
réglages ensemble ». Une première tentative d'une seule traite de 400
parties a été perdue par un redémarrage du conteneur : mesure refaite en
tranches de 100.

## Suite possible

Confirmer la nuit sur la Surface (plus de parties), puis décider avec
Antoine si B3 par défaut devient `b3-1000x1i1` (temps de réflexion
environ 4 fois plus long en partie).
