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

## Jalon 4 commencé (même branche, à la demande d'Antoine)

Antoine a demandé de passer à l'étape suivante après les tuiles. Le
jalon 3 n'est pas coché (il attend la confirmation d'une partie entière au
doigt, d'Annuler et de la reprise après que l'appli a été tuée).

- **Éditeur de deck** : la page PC met la collection et le deck côte à
  côte (524 points de large sur un écran de 412 : la page débordait). Un
  seul panneau à la fois, choisi par une barre en bas : « Cartes » ou
  « Deck 40/40 » (compte repris de la jauge, vert quand le deck est
  complet). Barre du haut sur deux lignes ; état en toutes lettres
  remplacé par un point jaune sur Enregistrer ; filtres repliés derrière
  « Filtres (n) », chaque ligne de filtres défile de côté ; aide des
  raccourcis clavier retirée ; collection 3 cartes par ligne ; deck qui
  défile d'un bloc, boutons − et + toujours visibles (34 points).
  Toucher une carte l'ajoute (vérifié : 40 → 41) ; appui long = menu.
- **Menus des decks et de l'éditeur** : feuille posée en bas, lignes de
  48 points, sans les indications « clic », « ⇧ clic », « Alt clic ».
  « Voir en grand » : la carte puis son texte dessous.
- **Nouveau deck** : héros 3 par ligne, filtres sur une ligne qui défile.
- **Decks archivés** : boutons sous le nom (le nom touchait l'image) ;
  message « clic droit ou ⋯ » devenu « appui long ou ⋯ ».
- **Téléchargements** : `mobile.js` intercepte les liens `download` vers un
  `blob:` et passe le contenu à `ArsenalAndroid.enregistrer` (nouveau pont
  dans `ActiviteArsenal.kt`), qui écrit dans Téléchargements/Arsenal
  (Android 10 et plus) et l'annonce par un message. Vérifié dans l'aperçu
  avec un pont simulé (nom, type et contenu reçus) ; le code Kotlin est
  compilé par la vérification « apk » de GitHub, **pas essayé sur le
  téléphone**.
- **Import de fichier** (« Importer une partie ») : sélecteur de fichiers
  d'Android (`onShowFileChooser`). Pas essayé sur le téléphone.
- **Bug de la page PC** : la règle `.ct` du didacticiel empile les comptes
  des catégories de l'éditeur en haut à gauche (aussi sur PC). Corrigé
  côté Android seulement ; signalé à Antoine.

Reste du jalon 4 : didacticiel « Apprendre », signalement de bug, import
FaBrary au doigt, presse-papiers, essai sur le téléphone.

## Équipement du bot visible (retour d'Antoine)

Après « Valider l'équipement », la page PC présente l'équipement du bot
tout en bas de la liste de la préparation, et la liste revenait en haut.
`mobile.js` la fait maintenant descendre jusqu'en bas (défilement doux) au
passage à l'étape « deck ». Vérifié dans l'aperçu au format du Pixel 9 :
l'équipement du bot est entièrement visible au-dessus du pied.
