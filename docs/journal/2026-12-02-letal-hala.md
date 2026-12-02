# 2026-12-02 — Létal raté avec Hala

Agent : Claude. Branche : `claude/project-thread-o9r6za`.

## Le bug

Position de l'épreuve A (graine 1000014, tour 33, Hala contre Hala) :
Hala à 10 PV, main = Display of Craftsmanship bleue, arsenal On the
Horizon, decks vides ; adversaire à 3 PV sans main. B3 activait Hala
(3 ressources) au lieu d'attaquer avec Zenith Blade, ne pouvait plus payer
l'attaque, et recommençait à chaque tour. Diagnostic partagé par le fil
« planifier le tour entier ».

## Cause

Les trois options (activer Hala, Zenith Blade, passer) gagnaient dans
toutes les parties simulées : 100 visites et 100 % chacune. À égalité,
`meilleure_option` garde la première.

## Correction

`crates/ai/src/b2.rs` (sert à B2 et B3) : `resultat_final` note une
victoire 1 − 0,005 × tours écoulés (défaite 0,005 × tours, au plus 10
tours) ; les estimations sont ramenées entre les deux. Réglage
`bonus_par_tour`, option `r` du nom (`b3-300r0` = ancien comportement).

Tests : `crates/cards/tests/bot_letal.rs` (B2 et B3 sur 5 graines,
témoin `b3-300r0`, lecture de l'option). Le test échouait avant la
correction (B2 et B3 activaient Hala).

## Mesures (cloud, 4 threads)

- Face-à-face `b3` contre `b3-300r0`, 16 parties par paire (1 600) :
  51,2 % (+8 Elo, −8 à +25), 21 nulles, 0 erreur, 1 927 s.
- Épreuve A (162 parties, graine 1, budget 1 000 000), ancien → nouveau :
  létaux trouvés passive 77,2 → 83,5 %, B1 55,4 → 86,4 % ; Hala
  passive 45,4 → 86,0 %, B1 17,5 → 83,9 %. Résolus au mieux : passive
  61,9 → 60,5 %, B1 59,9 → 62,3 %.
- Dorinthea « résolus au mieux » baisse (73 → 52 %) à cause de deux
  parties bloquées contre Florian (les deux passent ~90 tours). Vérifié :
  en auto-jeu, 12 nulles sur 800 parties avec le nouveau B3 comme avec
  l'ancien ; le blocage n'est pas dû à cette correction. Piste à part.

B3 contre B2 n'a pas été refait : la correction change aussi B2, le
face-à-face contre l'ancien B3 est la mesure directe.
