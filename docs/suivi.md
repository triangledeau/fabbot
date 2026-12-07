# Suivi du projet

Ce fichier est **le point de départ de chaque nouvelle conversation**. Il dit
où en est le projet, ce qui reste en suspens et quoi faire ensuite. L'agent
qui finit une tâche le met à jour (seulement les lignes concernées).
**Plusieurs agents** (sessions Claude, Antigravity) peuvent travailler en
même temps : règles dans `AGENTS.md`, qui fait quoi dans `docs/taches.md`.

## Où en est-on

| Étape | Contenu | Statut |
|---|---|---|
| 0 | Mise en place, squelette | ✅ |
| 1 | Cœur des règles + système d'effets | ✅ (manques connus listés dans `docs/rules/README.md`) |
| 2 | Deux premiers decks complets + interface texte | ✅ (cartes à valider par le propriétaire avec l'interface) |
| 3 | Les 7 autres decks + simulateur rapide | ✅ (Ira, Bravo, Iyslander, Florian, Levia, Dromai, Arakni ; cartes à valider par le propriétaire) |
| 4 | Bots B1 (heuristique) et B2 (ISMCTS) + classement Elo | ✅ B0 = 0, B1 = +511, B2 = +785 |
| 5 | Interface web locale + annulation | ✅ (`fab-web`, à essayer par le propriétaire) |
| 6 | Matchs + choix équipement/deck (« phase de side ») | ✅ bots (choix appris, +96 Elo) et page web (écran avant chaque manche) ; à essayer par le propriétaire |
| 7 | Bot B3 (évaluation apprise) + procédure « nouveau deck » | ✅ B3 (3e génération) = B2 + 53 Elo (+34 à +73) ; procédure : `docs/nouveau-deck.md` |
| 8 | Rapatriement de l'Arsenal JS dans la page web (plan : `docs/rapatriement-arsenal.md`) | 🔄 lots 0 (accueil Arsenal, page en plusieurs fichiers, navigation par #), 1 (images des cartes en VF, noms français), 2 (plateau animé, tapis de jeu), 3 (sauvegarde et reprise), 4a (decks maison, import FaBrary), 4b (éditeur de deck), 4c (ajustement avant la manche), 5 (impression des proxies, en partie), 8 (entraîner : tournoi, SPRT, apprentissage dans la page) et 9 (conseil du bot, évaluation, Bot contre Bot, signalement de bug) faits : phase 1 finie ; puis reprise complète de l'interface, écran par écran (`docs/rapatriement-interface.md`, 2026-11-26) ; avancement lot par lot dans le plan |
| 9 | Appli Android d'Arsenal (moteur et bot sur le téléphone, page PC dans une WebView) | 🔄 jalons 0 et 1 finis ; jalons 2 et 3 finis (APK sur le Pixel 9, partie au doigt essayée par Antoine) ; jalon 4 écrit (éditeur, decks, Apprendre, import FaBrary, bug, presse-papiers), à essayer sur le téléphone (`docs/android.md`, section 10) |

**Branche de départ :** `main` (depuis le 2026-11-26, Claude crée et
fusionne lui-même la pull request à la fin de chaque tâche ; l'étape 7 est
fusionnée).

**Jouer dans le navigateur :** double-cliquer sur **`Jouer.bat`** (mise à
jour, textes des cartes, compilation et ouverture du navigateur en un
clic ; plateau, clic sur les cartes, bouton
« Annuler », texte officiel au survol, journal ; bot B1 par défaut,
`--niveau b2` ou bouton « Nouveau match » pour changer). **Étape 6 :** un
match se joue en plusieurs manches (2 manches gagnantes par défaut) et,
avant chaque manche, un écran fait choisir qui commence (si c'est à vous),
votre équipement, puis vos 40 cartes parmi les 55. Mode d'emploi :
`docs/interface.md`.

**Jouer contre le bot dans le terminal :** `cargo run --release -p fab-ui` (mode d'emploi :
`docs/interface.md`) ; `--niveau b1` pour le bot heuristique, `--niveau b2`
pour le bot qui cherche (une fraction de seconde par décision ; `b2-1000` ou
`b2-500ms` pour le rendre plus fort).

**Bots et Elo :** `docs/bots.md` (règles de B1, tournoi, résultats).
Tournoi : `cargo run --release -p fab-sim -- --tournoi --bots b1 b0 --games 1000 --check`.

**Étape 7 :** **B3** = la recherche de B2 avec une estimation **apprise**
par auto-jeu (poids lisibles dans `data/b3/evaluation.txt`, appris sur
des parties de B3 contre B3 ; **3e génération** depuis le 2026-11-26,
avec le contenu de la main) : **B3 contre B2 : 57,6 % sur 1 296 parties
(+53 Elo, intervalle +34 à +73), 0 erreur** ; contre la 2e génération :
52,0 % sur 2 592 parties (+14 Elo, +1 à +28) ; `--niveau b3` dans
`fab-ui`, menu « niveau » de la page web. Gain modeste : détail et pistes
dans `docs/bots.md`. **Ajouter un deck** : `docs/nouveau-deck.md` (liste
dans `data/decks/en_cours/`, `verifier-deck`, cartes, puis le fichier passe
dans `data/decks/` et il est pris en compte partout ; tables des bots à
refaire).

**Chiffres actuels :** 797 tests au vert. **B2 contre B1 : 83,9 % sur les
81 paires des 9 decks (1 620 parties, 0 erreur) → +287 Elo** ; B2 contre
B0 : 98,8 %. Classement commun : **B0 = 0, B1 = +511, B2 = +796**. B2
imagine la main adverse dans le **card-pool de 55** (pas les 40 choisies).
Il ne gagne que 37 % avec Levia (blood debt toujours mal compris) et 74 %
avec Arakni, 82 à 99 % avec les autres decks. Détail et réglages essayés :
`docs/bots.md`.

Étape 4, B1 : **B1 contre B0 : 95,0 % sur les
81 paires des 9 decks (81 000 parties, 0 erreur) → B1 = +512 Elo**
(intervalle à 95 % : +506 à +517). B1 gagne 96 à 100 % avec 8 decks, mais
seulement 64 % avec Levia : il perd plus de 12 PV par partie à cause du
blood debt (B1 ne lit pas le texte des cartes). Détail : `docs/bots.md`.

Chiffres de l'étape 3 : Simulateur, bots **aléatoires**
(ces pourcentages ne disent rien des vrais matchups) : Arakni contre chacun
des 8 autres decks et en miroir, 100 000 parties vérifiées (`--check`) par
paire, **0 erreur** ; ≈ 7 000 à 17 000 parties/s dans le conteneur de Claude
(4 cœurs). Arakni gagne 21 % contre Ira, 49 % contre Hala, 54 % contre
Dorinthea, 52 % contre Bravo, 99 % contre Iyslander, 51 % contre Florian,
98 % contre Levia, 7 % contre Dromai. Nouveau : le simulateur compte à part
les nulles par **blocage** (CR 4.5.4d) ; elles étaient comptées avec « 2
héros à 0 ». Détection élargie : decks et mains vides et aucune vie qui
change pendant 6 tours (avant, ces parties allaient jusqu'à la limite de 200
tours, surtout avec Arakni et Dromai dont le héros a des capacités
déclenchées). Avec les bots aléatoires, 3 à 11 % des parties d'Arakni
finissent ainsi (une carte injouable reste en arsenal).

**Phase de side des bots (étape 6)** : chaque bot choisit son équipement
et ses 40 cartes avec une **table apprise** par simulation
(`data/side/b1.txt`, une entrée par paire de héros, lisible ; méthode et
mesures : `docs/bots.md`, « La phase de side »). **B1 avec la table contre
B1 avec le choix « liste » : 63,5 % sur 324 000 parties (+96 Elo, 0
erreur).** **B2 avec la table contre B2 « liste » : 62,0 % sur 1 620 parties (+85 Elo, intervalle +68 à +103).** Les tournois du simulateur utilisent la table par
défaut (`--side liste liste` pour l'ancien choix).

**Choix « liste »** (`real::default_loadout`, ancien choix provisoire,
toujours utilisé par les tests et par l'humain dans le terminal) : la première carte de chaque
emplacement d'arène dans l'ordre de la liste (Hala : Helm of Unity, Edge Laden
Plate, Gauntlets of Unity, Pillar of Unity ; Dorinthea : Helm of Unity,
Plating of Unity, Gauntlets of Unity, Refraction Bolters), et les 40 premières
cartes de la liste. Les mains d'armes sont respectées (CR 8.2.2b) : Florian
prend Nebula Blade (2H) et donc aucun off-hand (Annals of Sutcliffe, listée
« Off-Hand », est en fait une arme 2H). Une arme à une main listée en 2
exemplaires est équipée deux fois si les mains le permettent (Arakni : deux
Mark of the Huntsman).

**Deck Aurora (2026-11-27)** : 24 cartes codées et testées (`real/lightning.rs`), deck dans
`data/decks/10_aurora.txt` (intégré : table de side et poids B3 refaits, voir
`docs/journal/2026-11-27-integration-aurora.md`). Haiku : 17 justes sur 24 ; Sonnet a repris les 7 autres.
Voir `docs/journal/2026-11-27-encodage-aurora.md`.

## Questions ouvertes pour le propriétaire

**Decks maison, classes et talents (réglé le 2026-11-26) :** règles
confirmées par le propriétaire : une carte demande au héros toutes ses
classes et tous ses talents (une carte « Draconic Ninja » n'est pas pour un
héros seulement Ninja) ; pour une carte hybride, un seul des deux côtés
suffit ; « Essence of X » sur le héros ajoute le talent X. Code :
`Collection::hors_classe` (`crates/ui/src/api_decks.rs`). Depuis le
2026-11-27, la collection de l'éditeur couvre tout le pool Silver Age
(`data/cards/collection.tsv`, depuis le fichier officiel LSS) et la
spécialisation (CR 8.3.7) est vérifiée.

**Étape 6, à regarder :** le fichier `data/side/b1.txt` (choix appris des
bots, paire par paire, avec l'écart estimé de chaque carte laissée hors du
deck). Ces choix reflètent ce qui réussit **à B1** : par exemple B1 retire
souvent Arcane Polarity, Reinforce the Line ou Oasis Respite, sans doute
parce qu'il les joue mal. Si un choix vous paraît absurde pour un humain,
dites-le : c'est une piste pour améliorer B1. Une question de règle :
CR 4.1.4a dit « up to one arena-card for each of their … weapon zones » ;
le moteur accepte deux armes à une main (Arakni : deux Mark of the
Huntsman), comme le choix provisoire le faisait déjà. Est-ce bien ça ?

Aucune question bloquante. Bots : par défaut, `fab-ui` garde le bot B0
(au hasard), plus utile pour vérifier les cartes ; `--niveau b1` / `b2`
donnent les bots plus forts. Préférez-vous B2 par défaut ?

**B2 et l'information cachée** (réponse du 2026-11-23, appliquée) : B2
imagine les cartes cachées de l'adversaire dans son card-pool de 55, moins
les cartes déjà vues. Plus tard : pondérer par la fréquence des cartes dans
les decks du méta.

1. **Agents of Chaos** : « a random Agent of Chaos » tire au hasard (chances
   égales) parmi les **six** demi-héros du trait (Black Widow, Funnel Web,
   Orb-Weaver, Redback, Tarantula, Trap-Door), même s'ils ne sont pas dans le
   card-pool de 55 (CR 2.13.4). Le total de vie ne change pas.
2. **Mark of the Huntsman** + Bite / Hurl / Danger Digits : la dague a
   touché puis elle est détruite ; sa capacité « When this hits a hero, you
   may choose to destroy this and mark them » se résout ensuite. Le moteur
   laisse quand même **marquer** le héros (« destroy this » échoue). Est-ce
   bien ça ? (`TODO(règles)` dans le code.)
3. **« When this hits a marked hero »** (Mark of the Black Widow / Funnel
   Web) et le go again d'**Arakni** : la marque disparaît pendant la touche
   (CR 9.3.3) ; le moteur regarde si le héros était marqué **juste avant**
   la touche, donc ces effets fonctionnent.
4. **Bite** (« you may have target dagger … ») : le « you may » est le choix
   de la cible ; sans cible, rien ne se passe.
5. **Concoct Disorder** : un héros dont l'arsenal est déjà occupé (ou le
   deck vide) ne met rien en arsenal ; seules les cartes vraiment mises
   comptent pour le go again.
6. **Public Bounty** : « the next time you attack a marked hero » s'applique
   quand l'attaque est déclarée (cible connue) ; si la prochaine attaque vise
   un héros non marqué, l'effet attend une attaque suivante du tour.
7. **Arakni, Trap-Door** : la carte trouvée est bannie face cachée ; si c'est
   un piège (Lair of the Spider), elle peut être jouée pendant le reste de ce
   tour et pendant le tour de l'adversaire.
8. **Double Trouble** : compte les réactions d'attaque **jouées ou
   activées par vous** sur le maillon de Double Trouble (cartes, capacités des
   Agents, Danger Digits, Prey Spotters, Stalker's Steps).

Sept choix faits pour Dromai, à confirmer :

1. **Phantasm sur une attaque de dragon** : CR 8.3.13 dit « destroy this ».
   Pour une attaque d'allié (attaque-proxy), le moteur détruit **l'allié**
   (le dragon va au cimetière, son Ash disparaît, la chaîne se ferme si
   c'était avant les dégâts, CR 7.7.2c). Est-ce bien ça ?
2. **Aether Ashwing** (Arcane Barrier 1) et **Sand Cover** (ward 4 sur une
   Ash) : « you » est le contrôleur du permanent (CR 1.1.2b) ; ils protègent
   donc le **héros**, pas l'allié lui-même. Une Ash avec ward est détruite
   pour prévenir des dégâts faits à votre héros.
3. **Invoke X** dont l'Ash ciblée a disparu : la carte entre quand même dans
   l'arène, face dragon, sans Ash dessous (donc sans phantasm) (CR 5.3.6a,
   8.2.13a). Une Invoke ne peut pas être jouée sans Ash à cibler.
4. **Miragai / Passing Mirage** : « your first dragon (Illusionist) attack
   each turn » = la première attaque de ce type du tour, même si elle a eu
   lieu avant que Miragai / Passing Mirage soit en jeu (alors aucune autre
   attaque n'en profite ce tour).
5. **Cromai** (« Once per turn, when Cromai attacks or leaves the arena ») :
   s'il a déjà attaqué ce tour, il ne redonne pas de point d'action en
   quittant l'arène le même tour.
6. **Oasis Respite** : « a source of your choice » est choisie à la
   résolution parmi les objets publics de l'arène et de la pile (des deux
   joueurs).
7. **Plusieurs wards sur les mêmes dégâts** : si détruire l'un d'eux
   déclenche une capacité (Silken Shroud, Wave of Reality, Essence of
   Ancestry: Body), le joueur choisit l'ordre, même si tous seront utilisés
   (pour Essence of Ancestry, l'ordre décide si une autre aura Illusionist
   est encore là quand elle quitte l'arène).

Six choix faits pour Levia, à confirmer :

1. **Puissance « 6 or more » hors de l'arène** : pour une carte de la main,
   du deck, du cimetière ou du pitch (défaussée, bannie, pitchée), on lit la
   puissance **imprimée** (CR 1.7.4 : ses capacités statiques ne
   fonctionnent pas hors de l'arène). Ex. un Feasting Shadowbeast jaune (5)
   n'est pas une carte de 6 quand on le bannit, même si un 6 a déjà été
   banni ce tour. Dans l'arène (Hell Hammer, carte sur la chaîne), on lit la
   puissance actuelle.
2. **« You've banished » / « put into your banished zone »** : le premier
   compte les cartes que **vous** avez bannies (Feasting Shadowbeast, Feeding
   Frenzy, Goremass Summoning, Blasmophet), le second les cartes arrivées
   dans **votre** zone de bannissement, quel que soit le responsable (Levia,
   Graveling Growl, Hooves). Une carte bannie « au lieu d'aller au
   cimetière » (Embraforged Gauntlet, Engulfing Shadows) est bannie par son
   propriétaire.
3. **Hex Gauntlet** peut se retourner lui-même face cachée (il est déjà dans
   la zone de bannissement quand sa capacité se résout).
4. **Blasmophet, the Insatiable Hunger** n'a pas de capacité « Attack » dans
   le texte officiel : il ne peut pas attaquer (mais on peut l'attaquer).
   Unique (CR 8.3.48a) : si Goremass Summoning en crée un 2e, le joueur
   choisit celui qu'il garde.
5. **Gate to i'Arathael + Blasmophet** (CR 5.1.3d) : une carte qui a une
   permission « this turn » (Gate) l'utilise ; la permission « once per
   turn » de Blasmophet reste disponible pour une autre carte.
6. **Countdown to Extinction** : la question « chercher un Darkest Hour ? »
   est posée à chaque touche, même sans Darkest Hour dans le deck (aucun de
   nos decks n'en a) ; si oui, le deck est mélangé.

Correction de règle au passage : on ne gagne plus de point d'action hors de
sa phase d'action (CR 1.13.2b), ex. Hooves détruit pendant la phase de fin.

Cinq choix faits pour Florian, à confirmer :

1. **Meld** (Arcane Seeds // Life) : jouée fusionnée, la carte a les types
   Action et Instant (CR 8.3.38c). Le moteur la traite comme une **action**
   (pile vide, pendant votre tour, 1 point d'action, CR 8.1.1). Pendant le
   tour adverse, seul le côté Life est proposé. Est-ce bien ça ?
2. **Florian** : « If you would create … aura tokens » ne concerne que les
   tokens que **Florian crée** lui-même : un Frostbite créé chez lui par
   Iyslander (CR 8.5.2c, contrôlé par Florian) n'est pas doublé.
3. **Cartes Earth bannies face cachée** : elles comptent pour Florian, Helm
   of Lignum Vitae et Well Grounded (on lit leur texte imprimé). Colors of
   Aria n'est Earth que face visible. Faut-il plutôt ne compter que les
   cartes face visible ?
4. **Annals of Sutcliffe** : « pitched this way » = seulement les cartes
   pitchées pour payer cette activation (des ressources restées d'un
   paiement précédent ne comptent pas).
5. **Sigil of Silphidae** : la cible (« target hero ») est choisie quand la
   capacité se déclenche, même s'il n'y a aucune autre aura à bannir ; le
   choix de bannir se fait à la résolution.

Trois choix faits pour Iyslander, à confirmer :

1. **Frost Spike** : « Create a Frostbite token in an exposed head, chest,
   arms, or legs zone ». Le joueur de Frost Spike choisit à la résolution
   (ce n'est pas une cible) **n'importe quelle** zone exposée, la sienne ou
   celle de l'adversaire ; le Frostbite entre sous le contrôle du joueur à
   qui appartient la zone (CR 8.5.2c) et occupe la zone jusqu'à sa
   destruction. Est-ce bien ça ?
2. **« As though it were an instant »** (Iyslander depuis l'arsenal, Stir the
   Aetherwinds) : le moteur utilise toujours la permission quand elle existe
   (elle évite seulement de dépenser un point d'action). Pour Stir, la
   permission et le bonus de dégâts sont « consommés » par la prochaine
   action Wizard non-attaque jouée, qu'elle ait été jouée comme instant ou non.
3. **Ice Eternal** : la fusion (révéler une carte Ice) est demandée après le
   paiement des ressources (CR 5.1.9 : les coûts d'effet se paient après) ;
   seules les cartes Ice encore en main peuvent être révélées.

Deux choix faits pour Bravo, à confirmer en jouant :

1. **Heave** (Thunder Quake) : CR 5.4.7b dit que le joueur décide de
   déclencher la capacité cachée, puis la couche se résout. Le moteur pose une
   seule question (« payer 3 ? ») à la résolution, et ne déclenche heave que
   si c'est possible (arsenal vide, 3 ressources sans pitcher la carte
   elle-même). Si vous refusez, l'adversaire a vu passer la carte.
2. **Bravo** : sa capacité n'est proposée que s'il y a une carte face cachée
   dans l'arsenal (l'activer sans carte serait légal, mais ne ferait rien
   d'autre que coûter 2 ressources).

Questions réglées le 2026-11-22 (réponses du propriétaire, citées en
commentaire dans le code) : action non-attaque à l'étape de résolution
(interdite, CR 7.0.1a), détruit puis banni (reste « détruit », CR 1.9.3a),
ward sans dégâts restants (CR 1.9.1b), Steelblade Shunt, Decimator Great Axe,
Flurry + Dorinthea, On the Horizon, cartes bannies face cachée (visibles par
leur propriétaire, CR 3.0.3a), combo « last attack », Crouching Tiger (une
carte, pas un token), Blessing of Qi (CR 6.2.2a), Aspect of Tiger: Body.
Liste officielle Silver Age (bannies, héros mis sur la touche) copiée dans
`config/silver_age.toml` : aucune carte de nos decks n'est concernée.
Correction : **Shove Off** ne peut plus viser une carte d'un maillon
précédent si l'épée a quitté ce maillon (notes de Mastery Pack Warrior).

## Prochaine tâche

**Les trois réglages ensemble (2026-12-06)** : `b3-1000x1i1` fait
**62,7 % contre B3 sur 400 parties (≈ +91 Elo, +56 à +127)**, environ 4
fois le calcul de B3 ; proposé avec `b3-1000`, `b3-300x1` et `b3-300i1`
dans le menu des tournois de l'appli (« B3 renforcé »). Confirmé par
Antoine le soir : 61,2 % sur 640 parties (+79 Elo, +52 à +107).
**Changement de référence (2026-12-06) : en partie contre le joueur, le
niveau 3 par défaut est désormais `b3c` (= `b3-1000x1i1`, « B3 combiné »).
Le nom `b3` garde son sens (ancien B3, 300 itérations) et reste le témoin
des tournois, épreuves et nuits** : ne pas le remplacer par `b3c` dans les
mesures. Environ 0,1 s par décision (`fab-sim --bin chrono`). L'appli
Android garde `b3` (zone de l'autre compte). Journaux :
`docs/journal/2026-12-06-tournois-b3-renforce.md`,
`docs/journal/2026-12-06-b3-combine-par-defaut.md`.

**Chantier 3 : un bot simple qui imite B3 (2026-12-05, 1re génération
fusionnée, à confirmer par les nuits)** : politique apprise sur les choix
de B3 (`fab_ai::imitation`, bot `bi`, option `i1` : `b3-300i1`) à la place
de B1 dans les parties simulées. `bi` bat B1 de +89 Elo ; `b3-300i1` fait
**54,3 % contre B3 sur 1 600 parties (≈ +30 Elo, +13 à +47)**, pour moins
de calcul que le témoin `b3-500` (50,6 %). Écart avec le témoin à la limite
de la marge d'erreur : B3 par défaut inchangé, travaux de nuit
`imitation-i1` et `temoin-imitation` (et `recolte-imitation` pour la 2e
génération). Récolte et apprentissage : `fab-sim --bin imitation`. Point
de reprise et suite : `docs/journal/2026-12-05-imitation-b3.md`.

**Fin de partie exacte (2026-12-06)** : bot `exact`
(`fab_ai::fin_exacte`) qui prouve un létal de ce tour contre toute
défense et toutes les mains adverses possibles (cartes regroupées par
profil, idée d'Antoine), sinon laisse B3 jouer. 0 preuve démentie sur 400
parties, mais **aucune partie changée** contre B3 (49,8 %, parties
identiques au témoin) : B3 trouve déjà ces létaux. Suite proposée : preuves
sur deux tours (balance de valeur, inspiration Obscuro). Journal :
`docs/journal/2026-12-06-fin-exacte.md`. **Deux tours (2026-12-07)** :
17 victoires forcées en deux tours trouvées sur 60 parties B3 contre B3,
toutes gagnées à temps par B3 : pas de gain possible en fin de partie,
piste close (`fab-sim --bin deux-tours`, journal
`docs/journal/2026-12-07-deux-tours.md`).

**Angles neufs pour B3 (2026-12-05, branche
`claude/project-thread-65qsm0`)** : option `x1` (« racine appariée » :
les options d'une décision comparées dans les mêmes mondes imaginés,
élimination par moitiés, même calcul) : **55,8 % sur 1 200 parties contre
B3 (≈ +41 Elo, +21 à +61)**, dont 58,5 % contre un B3 qui calcule 10 % de
plus. Pas encore par défaut : à confirmer la nuit (`racine-appariee`,
`racine-appariee-1000`) puis à décider avec Antoine. Option `y1` (mains
probables : cartes gardées par l'adversaire tirées avec des poids
appris) : 50,5 % sur 800 parties, rien de mesurable. Autres angles
(note plus riche, fins de partie exactes sur 2 tours, ouvertures par
matchup) et point de reprise : `docs/journal/2026-12-05-racine-appariee.md`.

**Voir plusieurs tours d'avance (2026-12-04 au 06/12, arrêté)** : dans
les parties simulées de B3, les deux joueurs sont joués par B1. Essai :
les faire jouer par un petit B3 (options `g` et `w` de B3, inchangé par
défaut). Meilleure version `b3-300w32` (B3, puis ses 3 meilleures options
rejouées dans 32 mondes avec 2 tours guidés ; change d'avis seulement avec
un écart net) : 54,1 % contre B3 sur 1 000 parties (≈ +28 Elo), pour
≈ 30 fois le calcul de B3. Le témoin `b3-1000` (plus d'itérations
seulement) fait mieux : **56,4 % sur 600 parties, +45 Elo (+17 à +73)**,
pour ≈ 3 fois le calcul. Les tours guidés n'apportent rien de plus que du
calcul : piste arrêtée. Suite possible : B3 à 1 000 itérations comme
niveau de l'appli (à décider), puis chantier 3 (B1 qui imite B3).
Journal : `docs/journal/2026-12-04-plusieurs-tours.md`.

**Chantier 2 « planifier le tour entier » (2026-12-02, fait)** : bot
`plan` (`fab_ai::plan_tour`), **+26 Elo contre B3** (54,0 % sur 1 600
parties, 53,0 % sur 800 autres), létaux trouvés dans les puzzles 47 → 96 %
contre la défense B1. Détail : `docs/bots.md`, « Plan du tour entier », et
`docs/journal/2026-12-02-plan-du-tour.md`. Mesures de nuit du 2/12 et
du 6/12 : 51 % contre B3 (+8 Elo, −9 à +25), pas de gain ; retiré de la
liste de nuit le 2026-12-07.

**Létal raté avec Hala corrigé dans B2/B3 (2026-12-02)** : une victoire
rapide vaut un peu plus dans la recherche (égalités départagées). Létaux
trouvés dans l'épreuve A contre la défense B1 : 55 → 86 % (Hala 18 → 84 %) ;
face-à-face nouveau contre ancien B3 : 51,2 % (+8 Elo, non significatif).
Détail : `docs/bots.md`, « Victoire rapide » ; journal
`docs/journal/2026-12-02-letal-hala.md`. Les mesures du plan contre B3
sont à refaire contre ce nouveau B3.

**Parties bloquées Dorinthea contre Florian corrigées (2026-12-02)** : le
moteur déclare nulle une partie où rien ne bouge pendant 6 tours
(CR 4.5.4d-e), et B2/B3 ne repassent plus leur tour dans une position déjà
passée des deux côtés si agir vaut mieux qu'une nulle. Dorinthea–Florian
(B3, 200 parties) : 15 nulles → 0. Détail : `docs/bots.md`, « Impasse » ;
journal `docs/journal/2026-12-02-impasse-dorinthea-florian.md`.

**Pourquoi B3 passe son tour (2026-12-03, étude)** : B3 passe tout son
tour sans rien jouer dans 4,7 % des tours, Florian 18 %. Causes : poids
« cartes dans le deck » trop fort, Runechants sous-évalués (note linéaire),
options trop proches. Interdire ce passe : neutre (−5 Elo) ; poids du deck à
0 sans réapprendre : −38 Elo. Aucun changement de B3. Suite : note de
« menace de létal » pour Florian (Runechants + attaque contre vie + ce que
l'adversaire peut absorber), à réapprendre. Outil `fab-sim --bin passes` ;
journal `docs/journal/2026-12-03-passes-de-b3.md`.

**Florian accumule ses Runechants (2026-12-04, en cours)** :
caractéristiques « menace de létal » dans la note de B3
(`fab_ai::b3::menace`, poids 0 dans `data/b3/evaluation.txt` : B3
inchangé) et B1 qui accumule (option `u1` de B3, bot `b1u`). Aucun essai ne
bat B3 avec certitude (menace apprise sur 4 000 parties : +10 Elo, −14 à
+34 ; `u1` : 0 Elo). L'auto-jeu de nuit apprend maintenant la menace ; nuit
`florian-u1` ajoutée. Point de reprise :
`docs/journal/2026-12-04-florian-runechants.md`.

**Défense de B3 par ensembles (2026-12-02)** : B3 choisit tout son bloc
d'un coup au lieu d'une carte à la fois (`fab_ai::defense`). **+29 Elo
contre l'ancien B3** (54,2 % sur 1 600 parties, intervalle +12 à +46) ;
regret en défense, bloc par bloc : 1,13 → 0,80 point par bloc (nouvelle
épreuve `epreuve-b --blocs`). Détail : `docs/bots.md`, « Défense par
ensembles » ; journal `docs/journal/2026-12-02-defense-par-ensembles.md`.
Confirmé la nuit du 2/12 (+30 Elo, +14 à +48). Suite
possible : faire de même pour les réactions de défense et le pitch du tour
adverse, et défendre en pensant aux cartes à garder pour le tour suivant
(arsenal).

**Blocs de Hala et Dromai (2026-12-03)** : le « 37 % de meilleurs blocs,
Hala et Dromai les pires » de la nuit venait surtout de la référence de
l'épreuve (parties finies par B1). Défendre comme elle (parties simulées
jusqu'à la fin, `b3-300h0`) **perd 60 Elo** contre B3 (Hala −93) ; à 8
tours (`h8`) : −5 Elo, pas de gain ; deux fois plus de calcul : rien.
Avec une référence B3 rapide (`--simulation b3-30`), le regret de B3 en
défense est nul. Aucune correction de B3 retenue ; nouveau travail de nuit
`regret-blocs-b3`, matrice B3 contre B3 ramenée à 20 parties par paire.
Détail : `docs/epreuves.md`, « La référence B1 est biaisée en défense » ;
journal `docs/journal/2026-12-03-blocs-hala-dromai.md`. **Attention :**
l'épreuve B ordinaire (`regret-b`) utilise la même référence B1 ; ses
chiffres par décision sont à prendre avec prudence.

Niveau réfléchi fait le 2026-11-27 (chantier 4, `fab_ai::reflechi`, journal
`docs/journal/2026-11-27-niveau-reflechi.md`) : reste à mesurer sa force selon
le temps de réflexion (épreuves A/B, position par position).

**Pour le propriétaire :** jouer quelques parties avec
`cargo run --release -p fab-ui`, vérifier les cartes de Hala et Dorinthea
(commande `t <n>` pour le texte officiel) et passer celles qui sont justes en
`Validated` dans `docs/cards/STATUS.md` ; signaler tout comportement faux.

Vérifier aussi les cartes d'Ira (`cargo run --release -p fab-ui -- --deck ira`),
de Bravo (`--deck bravo`), d'Iyslander (`--deck iyslander`), de Florian
(`--deck florian`), de Levia (`--deck levia`), de Dromai (`--deck dromai`)
et d'Arakni (`--deck arakni`) ; `t <n>` donne le texte officiel (pour un
dragon, celui de sa face arrière).

Essayer aussi le bot B1 (`--niveau b1`) et dire s'il fait des choix
absurdes à corriger simplement.

Essayer aussi le bot B2 (`--niveau b2`) et noter ses erreurs flagrantes.

**Pour le propriétaire (étape 5) :** essayer l'interface web
(double-cliquer sur `Jouer.bat`) et dire ce qui gêne : lisibilité du plateau, informations manquantes,
clics peu pratiques. C'est désormais le moyen le plus simple de vérifier
les cartes.

**Pour le propriétaire (étape 6) :** jouer un match dans la page web
(`Jouer.bat`) et essayer l'écran de choix avant chaque manche ; dire ce
qui gêne. Relire `data/side/b1.txt`.

**Pour le propriétaire (étape 7) :** essayer B3 (`--niveau b3`, ou le
menu de la page web) ; relire `docs/nouveau-deck.md` et dire si un 10e deck
est voulu (donner sa liste).

**Pour le propriétaire (étape 8) :** ouvrir `Jouer.bat` : la page
commence par l'accueil Arsenal ; parcourir les écrans et comparer à la
liste `docs/rapatriement-interface.md` ; pour l'impression complète,
copier `proxies-de-rathe.html` dans `data/outils/`.

**Pour Claude (étape 8) :** suivre `docs/rapatriement-arsenal.md`, lot par
lot dans l'ordre validé (colonne « Avancement ») ; phase 1 finie ;
la suite (lot 6 puzzles, lot 7 didacticiel) attend les choix du
propriétaire.

**Analyse Iyslander / Hala / Ira avec B3 (2026-11-26)** :
`docs/analyses/2026-11-26-iyslander-hala-ira-b3.md`. B3 contre B3 : Iyslander
21 %, Hala 42 %, Ira 60 %. **Correctifs appliqués le 2026-11-27** (B1 : go
again de Zenith Blade et des combos d'Ira, Scar for a Scar, équipements d'Ira,
sorts d'Iyslander qui passent l'arcane barrier, gelures au tour adverse,
pitch stacking ; table de side réapprise contre la table) : B3 contre B3,
Ira 70 %, Hala 47 %, Iyslander 41 %. Poids de B3 de 4e génération essayés,
moins bons (−22 Elo), non retenus. Réponse du propriétaire : AB3 contre
Iyslander est réaliste.

**Feuille de route vers un bot top 8 (2026-11-27)** : `docs/feuille-de-route-top8.md` (10 decks connus seulement, calcul sur la Surface ; première étape : mesurer avec des puzzles exacts et le regret contre un bot lent).
**Chantier 0 fait (2026-11-27)** : script de nuit pour la Surface, `tools/nuit.bat` (mode d'emploi `docs/nuit.md`), résultats dans `resultats/nuit/AAAA-MM-JJ/resume.md` ; programmation par `tools/installer-nuit.bat` (à lancer une fois par le propriétaire). Suite : chantier 1 (épreuves A et B).
**Chantier 1, épreuve A faite (2026-11-27)** : puzzles exacts du tour (`fab-sim --bin epreuve-a`, solveur `fab_ai::tour_exact`, mode d'emploi `docs/epreuves.md`, dans la liste de nuit). Première mesure (81 parties B3 contre B3, 1 452 puzzles par défense) : B3 résout au mieux 61 % des puzzles ; létaux trouvés 80 % (défense passive comme défense B1), loin du seuil « top 8 » (95 % et 100 %) ; Florian le plus loin (46 %, 4,2 PV laissés par tour). Épreuve B faite aussi (`epreuve-b`, regret contre une référence plus longue) : regret moyen 0,60 point de % par décision (3 130 positions), le plus fort en **défense** (0,88) et pour **Hala** (1,08) ; détails dans `docs/epreuves.md`. Chantier 1 terminé : refaire la feuille de route sur ces chiffres (nuits sur la Surface d'abord).
**Nuits qui font progresser le bot (2026-12-02, fait)** : la nuit lance d'abord l'auto-jeu de B3 (`nuit-b3` : apprentissage du champion contre lui-même, duel, nouveau champion seulement si meilleur avec certitude, résultats dans `resultats\b3\historique.md`), et ne relance les mesures (section `[mesurer]` de `tools/nuit/travaux.txt`) que si le bot a changé ; veille empêchée seulement pendant le calcul (demande d'alimentation, capot et bouton sans effet sur secteur, réglages remis à la fin ; essayé sur la Surface). Mode d'emploi : `docs/nuit.md`, journal `docs/journal/2026-12-02-nuits-qui-font-progresser.md`. Quand un `resume.md` dit « À FAIRE ENTRER DANS LE DÉPÔT » : copier `resultats\b3\champion.txt` dans `data/b3/evaluation.txt` par une pull request.

**Pour Claude :** l'étape 7 est finie ; il n'y a plus d'étape prévue.
Prochaine tâche proposée (B3 3e génération faite le 2026-11-26 : les
gains diminuent, pistes dans `docs/bots.md`) : **améliorer B2/B3 avec
Levia** (B3 ne gagne que 12 % avec Levia contre B2 : blood debt), ou **un 10e deck** si le propriétaire en donne la liste (suivre
`docs/nouveau-deck.md`). Pistes pour la phase de side : apprendre avec B2
plutôt que B1, tenir compte du premier joueur et de l'arène adverse
(variables croisées), refaire l'apprentissage contre l'adversaire qui
utilise lui-même la table. Pistes d'amélioration de B2, à mesurer plus tard : une estimation qui compte le
blood debt et les cartes bannies (Levia), garder l'arbre d'une décision à la
suivante, aller plus vite (plus d'itérations pour le même temps), pondérer
les cartes imaginées par leur fréquence dans les decks du méta.

## Journal des sessions

Une session = un fichier `docs/journal/AAAA-MM-JJ-<sujet>.md` (voir
`AGENTS.md`, « Travailler à plusieurs »). Historique jusqu'au 2026-11-26 :
`docs/journal/historique.md`.
