# 2026-11-29 — Appli Android, jalon 3 : tuiles de l'accueil en bandeaux

- **Agent** : Claude (session cloud).
- **Branche** : `claude/wonderful-hypatia-6whhcr` (nom imposé par la session).

## Demande d'Antoine

Après essai sur le Pixel 9 : « affine les tuiles de la page d'accueil ».
Précisé à sa demande : **plus fines, c'est-à-dire moins hautes**.

## Travail fait

Seulement dans `crates/android/web/mobile.css` et `mobile.js`.

- Les trois tuiles ne se partagent plus toute la hauteur restante : chacune
  fait 16 % de la hauteur de l'écran (entre 96 et 160 points), soit
  136 points sur un écran de 851 au lieu de 223. Le logo grandit (jusqu'à
  80 % de la largeur) et l'ensemble est centré verticalement.
- Dans un bandeau bas, le titre en bas à gauche couvrait le menton : le
  visage est maintenant placé aux deux tiers de la largeur (table `YEUX`,
  inchangée), le titre est à gauche, centré en hauteur, sur un fondu sombre
  qui part de la gauche.
- Tuile Jouer avec un match en cours : titre en haut à gauche, Reprendre /
  Nouveau en bas à gauche, 48 points de haut (44 avant, sous le minimum de
  la section 7).

## Vérifié

- Aperçu PC (Chromium, tactile émulé, rapport 2,625) en 412 × 851, 412 × 923
  et 412 × 700 : pas de défilement, rien ne déborde ni ne se chevauche,
  titres entiers et lisibles, visages visibles.
- `cargo fmt`, `clippy`, `cargo test --workspace`.

## Pas vérifié

- Sur le téléphone : à regarder avec l'APK construit depuis `main`.
