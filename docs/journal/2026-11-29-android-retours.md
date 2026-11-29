# 2026-11-29 — Appli Android, jalon 3 : retours d'Antoine

- **Agent** : Claude (session cloud).
- **Branche** : `claude/loving-bardeen-x6pxet` (nom imposé par la session).

## Travail fait

Tout dans `crates/android/web/mobile.css` et `mobile.js` (aucun changement
dans `crates/ui/web/`).

1. **Accueil** : les tuiles ne gardent que leur titre (Jouer, Apprendre,
   Entraîner) ; l'illustration remplit toute la tuile, zoomée à deux fois
   la largeur de la tuile et centrée sur le visage du héros (table `YEUX`,
   déjà notée pour les tuiles de decks). Le cadre de la carte (bandeau du
   nom, bords) n'est jamais visible : un visage très haut sur la carte
   reste un peu au-dessus du centre. Le pied « Dernier tournoi » est
   retiré ; le match en cours garde Reprendre / Nouveau, en haut à droite
   de la tuile Jouer.
2. **Préparation de la manche** : 5 cartes du deck par ligne, agrandies
   (environ 70 points de large sur le Pixel 9 au lieu de 46) ; équipement
   agrandi dans la même proportion. Textes retirés : « Départ : … » (on
   garde « Vous commencez. » / « Le bot commence. »), exemplaires mis de
   côté, « prêt à jouer », aide de l'équipement, renvois au CR entre
   parenthèses, ligne d'aide du toucher. Le message « Clic droit pour en
   désactiver un » devient « Appui long… ».
3. **La liste ne remonte plus** quand on touche une carte : la page PC
   reconstruit la liste à chaque changement ; `mobile.js` remet la
   position juste après, avant que l'écran ne soit redessiné.
4. **Partie** : « Passer » à droite de la ligne de boutons (il ne défile
   toujours pas).
5. **Loupe** (nouveau, par défaut) : appui de 0,3 s sur une carte = la
   carte en grand au-dessus du doigt (dessous si la place manque), qui
   grossit en 0,12 s depuis le doigt ; elle disparaît dès que le doigt
   bouge ou se lève, sans déclencher d'action. Image « large » de LSS
   par-dessus l'image déjà chargée ; valeurs modifiées (puissance,
   défense, compteurs) en pastilles en bas. L'ancienne fiche reste au
   choix : menu ☰, case « Appui long : fiche avec le texte de la carte »
   (mémorisée sur le téléphone).

## Vérifié

- Aperçu PC au format du Pixel 9 (Chromium, tactile émulé) : captures de
  l'accueil, de la préparation (haut et bas de la liste), de la partie, de
  la loupe (carte de la main, héros du bot), du menu ; position de la liste
  gardée après un toucher (400 → 400) ; loupe qui disparaît au mouvement ;
  toucher simple d'une carte jouable toujours actif ; mode fiche.
- `cargo fmt`, `clippy`, `cargo test --workspace`.

## Pas vérifié

- Sur le téléphone : la loupe dans la WebView (en particulier quand la
  page défile sous le doigt), la netteté des illustrations de l'accueil
  zoomées.

## Deuxième lot (après l'essai de l'APK)

- **Animation bizarre avec les Runechants** : à chaque redessin (donc à
  chaque « Passer »), les exemplaires regroupés en « ×2 » ou « ×3 » par
  l'appli s'envolaient depuis le héros. Cause : les animations de la page
  PC (`FX.apres`, `partie/finition.js`) relèvent les cartes juste après le
  rendu, et le regroupement de l'appli venait une image plus tard. Il est
  maintenant fait juste avant les animations. Mesuré : 2 cartes en vol à
  chaque redessin avant, 0 après.
- **Compte des jetons invisible** : la page PC cache tout ce qui est posé
  sur l'image d'une carte ; le « ×N » de l'appli reste maintenant visible.
- **Noms des zones** centrés ; « Cimetière » abrégé en « Cim. ».
- **Decompose** : les cartes du cimetière à choisir étaient empilées dans
  la ligne des boutons (zone de 454 points de haut, boutons étirés). Elles
  sont sur leur propre ligne, qui défile de côté (zone de 201 points) ;
  toucher une carte la choisit, comme le bouton.
