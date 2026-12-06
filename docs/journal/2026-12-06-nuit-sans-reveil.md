# 2026-12-06 — Nuit : plus de départ au réveil de la Surface

- Agent : Claude (session de projet), branche `claude/project-thread-e1qw3f`.
- Demande d'Antoine : arrêter le script qui se déclenchait à chaque sortie
  de veille de la Surface (« super saoulant »).

## Ce qui est fait

- Sur la Surface (déjà fait par Antoine le 06/12) : déclencheurs
  « déverrouillage » et « sortie de veille » retirés de la tâche
  « fabbot nuit ».
- `tools/installer-nuit.ps1` : un seul déclencheur, 23 h (réglages
  inchangés : réveil du PC demandé, rattrapage d'un départ manqué, 10 h au
  plus, jamais deux nuits en même temps). Réinstaller ne remet donc pas les
  déclencheurs retirés.
- `tools/nuit.ps1` : commentaires seulement.
- `docs/nuit.md` : paragraphe « Surface en veille » mis à jour.

## À savoir

- Si la Surface dort à 23 h et que Windows ne la réveille pas, la nuit peut
  partir en retard ou pas du tout. Pour être sûr : laisser la Surface
  éveillée vers 23 h, ou lancer `tools\nuit.bat` à la main.
