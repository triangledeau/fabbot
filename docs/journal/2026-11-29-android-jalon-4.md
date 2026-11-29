# 2026-11-29 — Appli Android, suite du jalon 4

- **Agent** : Claude (compte Android)
- **Branche** : `claude/lucid-keller-v2bhgx`
- **Brief** : `docs/android.md` (sections 9 et 10)

## Fait

Tout est dans `crates/android/` et `android/` ; rien de la page PC n'a
changé.

- **Apprendre** (`mobile.css`, `mobile.js`). Le didacticiel dessine un
  tapis de 1 280 × 720 que la page PC réduit au plus à 40 % : sur 412
  points de large, il débordait à droite et les héros n'étaient pas
  centrés. Sur le téléphone, le tapis prend toute la largeur (échelle
  `--android-ap-s` = largeur / 1 280, environ 0,32). Les textes dessinés
  sur le tapis (PV, ressources, étiquettes des zooms, noms des zones,
  flèche de la carte à toucher) sont grossis en unités du tapis ; la
  liste du récapitulatif passe dans le guide, sous le tapis. Le guide
  suit le tapis, les boutons sont en bas (48 points). « Clique » devient
  « Touche » (le texte arrive mot à mot : « Clique sur la carte » devient
  « Touche la carte »). Toucher un mot souligné affiche sa définition sous
  le texte (l'infobulle PC sortait de l'écran). Appui long sur une carte
  du tapis : la loupe de la partie.
- **Signalement de bug**. Sur le téléphone, `sauvegardes/bugs/` est dans
  le dossier privé de l'appli : personne ne pouvait lire le signalement.
  Nouvelle route du serveur de l'appli, `GET /android/bug?nom=bug-…`
  (refuse tout nom qui n'est pas `bug-<chiffres>`), et `mobile.js` dépose
  une copie dans Téléchargements/Arsenal après chaque signalement réussi.
  Fenêtre au doigt. Test : `un_signalement_de_bug_se_relit_par_son_nom_et_rien_d_autre`.
- **Presse-papiers**. Le pont Kotlin `ArsenalAndroid` gagne `copier` et
  `coller` (`ClipboardManager`) ; `mobile.js` fait passer
  `navigator.clipboard.writeText` de la page par `copier`.
- **Import FaBrary**. Bouton « Coller la liste copiée » au-dessus du champ
  des deux fenêtres d'import (Jouer → Importer, éditeur → Importer).
  Essayé dans l'aperçu avec la liste de Hala au format FaBrary : nom du
  deck rempli tout seul, « Jouable contre le bot », deck créé ; dans
  l'éditeur, « 55 cartes importées ».
- **Nouveau match** (bouton « Nouveau » de l'accueil) : un réglage par
  ligne, listes et boutons au doigt.
- **Barre de Jouer** : elle défilait de côté (704 points pour 412) et
  cachait Importer, Imprimer et Archives. Elle tient sur une ligne :
  Accueil en icône, « ＋ Nouveau deck » retiré (la tuile est juste
  dessous), libellés courts.

## Vérifié

Aperçu PC (`cargo run -p fab-android --bin apercu`) dans Chromium au
format du Pixel 9 (412 × 851, tactile), pont Android simulé. Captures
relues : sommaire et leçons 1.1, 1.3 (entière, avec quiz et
récapitulatif), 2.3, 3.5 (scène sur le moteur jusqu'à « Réussi ! ») ;
définition d'un mot ; loupe ; signalement de bug ; import dans Jouer et
dans l'éditeur ; Nouveau match ; barre de Jouer.

## Pas vérifié

Sur le téléphone : tout ce qui précède, en particulier le presse-papiers
réel d'Android, la copie du signalement dans Téléchargements, l'appui
long et les définitions au toucher. Le Kotlin est compilé par le
workflow `android.yml` (pas de SDK Android dans cette session).

## Non repris (ajouté à la section 9.2)

Apprendre : la barre de progression des étapes (« Étape n / N » reste) et
les flèches du clavier.
