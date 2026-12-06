# Travaux de nuit sur la Surface

Chantier 0 de `docs/feuille-de-route-top8.md`. Le calcul lourd (tournois,
mesures, épreuves, apprentissage) tourne **la nuit sur la Surface**, sans
session Claude ouverte : il ne coûte aucun token.

**Depuis le 2026-12-02, la nuit sert d'abord à faire progresser le bot**
(auto-jeu de B3, programme `nuit-b3`). Les mesures (tournois, épreuves A
et B, matrice) ne sont relancées que si le bot a changé : avec des graines
fixes, un bot inchangé redonne exactement les mêmes chiffres (nuits du 28/11
au 01/12, toutes identiques).
Le lendemain, une session Claude lit le fichier de résultats (accès au
dossier `C:\Users\abiot\fabbot`), ou le propriétaire l'ouvre lui-même.

## Mise en place (une seule fois)

1. Le dossier `fabbot` doit être sur `main` (comme pour `Jouer.bat`).
2. Double-cliquer sur **`tools\installer-nuit.bat`**. Il crée la tâche
   planifiée Windows « fabbot nuit » : tous les soirs à 23 h 00, arrêt des
   travaux à 7 h 30. Autres heures :
   `tools\installer-nuit.bat -Heure 22:30 -Fin 08:00`.
   Pas besoin de droits administrateur.
3. Essai tout de suite (quelques minutes) : `tools\nuit.bat -Essai`. Le
   résultat est dans `resultats\nuit\AAAA-MM-JJ-essai\resume.md`.

Pour arrêter la programmation : `tools\desinstaller-nuit.bat`. Pour lancer
la liste de nuit à la main, à n'importe quelle heure : double-cliquer sur
`tools\nuit.bat`.

**Conditions** pour que la nuit tourne :
- la Surface **branchée sur secteur** (Windows ne lance pas la tâche sur
  batterie, et l'arrête si le câble est débranché) ;
- la **session Windows ouverte** (l'écran peut être verrouillé : la tâche
  tourne pour l'utilisateur connecté) ;
- le PC allumé ou en veille : la tâche demande à réveiller le PC
  (« réveil programmé »). À la fin de chaque nuit, le script permet les
  « minuteurs de réveil » **sur secteur** (réglage Windows, sans effet sur
  la veille elle-même), pour que ce réveil soit obéi : nuit du 29/11, départ
  à 0 h 20 au lieu de 23 h.

**Veille empêchée seulement pendant le calcul.** Pendant les travaux, et
seulement pendant eux :
1. le script pose une « demande d'alimentation » Windows (on la voit avec
   `powercfg /requests`, raison « fabbot : calcul de nuit ») : pas de mise
   en veille par inactivité, l'écran peut s'éteindre ;
2. sur secteur, la **fermeture du capot ne fait rien** et le **bouton
   d'alimentation éteint seulement l'écran**. Nuit du 30/11 : la Surface
   s'est endormie pendant le calcul (le premier travail, 9 minutes
   d'habitude, a duré 5 h 21) ; une veille demandée par le bouton ou le
   capot passe outre la demande 1.

À la fin des travaux (ou si le script s'arrête sur une erreur), la demande
est retirée et les réglages d'origine du capot et des boutons sont remis :
la Surface peut se rendormir. Si le script a été tué, les réglages
d'origine, notés dans `resultats\nuit\veille-a-retablir.txt`, sont remis au
lancement suivant. Le menu **Démarrer > Mettre en veille** met toujours le
PC en veille : ne pas s'en servir pendant une nuit de calcul. Le `resume.md`
indique l'alimentation (secteur ou batterie), ce que le script a posé, et
les mises en veille notées par Windows pendant la nuit.

**Surface en veille** : en veille moderne, Windows ne réveille pas
toujours la Surface à l'heure (nuit du 27 au 28/11 : rien à 23 h, départ
à 00 h 52 lors d'un réveil automatique). La tâche avait donc aussi deux
déclencheurs « déverrouillage de la session » et « sortie de veille » ; ils
ont été **retirés le 06/12** (la nuit partait à chaque réveil, c'était
gênant). Il ne reste que **23 h**, avec un rattrapage possible par Windows
d'un départ manqué. À chaque déclenchement, `nuit.ps1 -Planifie` vérifie
qu'on est dans la plage 23 h → 6 h 30 (jusqu'à 1 h avant l'heure limite)
et que la nuit n'a pas déjà été lancée (fichier
`resultats\nuit\derniere-nuit.txt`) ; sinon il s'arrête tout de suite,
sans rien écrire. Pour que la nuit parte à coup sûr : laisser la Surface
éveillée vers 23 h, ou lancer `tools\nuit.bat` à la main. Le `resume.md`
indique « Lancement : tâche planifiée » ou « à la main ».

Après une mise à jour de `installer-nuit.ps1`, relancer
`tools\installer-nuit.bat` une fois pour reprogrammer la tâche.

## Ce que fait le script (`tools\nuit.ps1`)

1. Met le jeu à jour (`git pull`) **seulement** si le dossier est sur
   `main` et sans fichier suivi modifié ; sinon il le note et continue avec
   la version présente.
2. Compile en mode optimisé (`cargo build --release -p fab-sim --bins`).
3. Lance les travaux de la liste **un par un** (chacun utilise tous les
   threads), et note pour chacun : heure de début, durée, statut, sortie.
4. À l'heure limite, le travail en cours est arrêté et les suivants ne sont
   pas lancés (pour que le PC soit libre le matin).

Résultats dans `resultats\nuit\AAAA-MM-JJ\` (dossier ignoré par git, propre
à la machine) :
- `resume.md` : **le fichier à lire le matin** : version jouée, une
  section par travail (commande, durée, statut, fin de la sortie), puis un
  bilan ;
- `NN-nom.txt` : la sortie complète de chaque travail ;
- `00-compilation.txt` : la sortie de la compilation ;
- `travaux.txt` : la liste qui a été lancée.

Si le script est lancé deux fois le même jour, le second dossier s'appelle
`AAAA-MM-JJ-2`.

## La liste des travaux

Une ligne par travail, `nom | programme | arguments` ; les lignes qui
commencent par `#` sont ignorées. `programme` est un programme du paquet
`fab-sim` (`fab-sim`, `nuit-b3`, `epreuve-a`…).

Deux sections :
- **`[ameliorer]`** : lancé chaque nuit (faire progresser le bot) ;
- **`[mesurer]`** : lancé seulement si le bot a changé depuis la dernière
  mesure **réussie** de ce travail. « Le bot » = les versions git de
  `crates/engine`, `crates/cards`, `crates/ai`, `crates/fab-match`,
  `crates/sim`, `data/b3`, `data/side`, `data/decks` et `data/cards` ; un
  changement de la ligne du travail compte aussi. Une mesure arrêtée à
  l'heure limite est refaite la nuit suivante. Mémoire des mesures :
  `resultats\nuit\mesures\<nom>.txt` (le `resume.md` d'une nuit sans
  changement renvoie au dossier de la dernière mesure). Hors de `main`,
  avec des fichiers modifiés ou avec l'option `-Mesurer`, tout est mesuré.

Les lignes placées avant toute section sont lancées chaque nuit (c'est le
cas d'une liste du soir `a-faire.txt` sans section).

- **Liste par défaut** : `tools\nuit\travaux.txt` (suivie par git ; une
  session Claude la change par pull request).
- **Liste du soir** : si le fichier `resultats\nuit\a-faire.txt` existe, il
  remplace la liste par défaut **pour une nuit** (il est déplacé dans le
  dossier du jour). Une session Claude peut le déposer directement dans le
  dossier de la Surface, sans pull request : c'est la façon la moins chère
  de commander un calcul pour la nuit suivante.

**Règle** : un travail de nuit n'écrit jamais dans un fichier suivi par
git (`data\b3\evaluation.txt`, `data\side\b1.txt`…), sinon la mise à jour
du lendemain est bloquée. Les apprentissages écrivent dans `resultats\`
(`--sortie resultats\nuit\poids.txt`) ; une session Claude reprend ensuite
le fichier dans une pull request si le résultat est meilleur.

Options de `nuit.bat` / `nuit.ps1` : `-Essai` (liste courte
`tools\nuit\essai.txt`), `-Fin 07:30` (heure limite), `-Discret` (priorité
basse, pour garder le PC utilisable dans la journée), `-SansMiseAJour`,
`-Mesurer` (relancer les mesures même si le bot n'a pas changé).

## L'auto-jeu de B3 (`nuit-b3`)

Chaque nuit, `nuit-b3` (`crates/sim/src/bin/nuit_b3.rs`) tente une
nouvelle génération de l'évaluation de B3 :
1. **champion** = `resultats\b3\champion.txt`, les meilleurs poids trouvés
   par les nuits ; au départ (ou si `data/b3/evaluation.txt` a changé
   depuis), ce sont les poids du dépôt ;
2. **apprentissage** : 200 parties par paire de decks (20 000 parties) du
   champion contre lui-même, B3 à 100 itérations (`fab-sim --apprendre-b3`),
   sur des graines nouvelles chaque nuit ; d'où des poids **candidats** ;
3. **duel** : 16 parties par paire (1 600 parties), B3 candidat contre B3
   champion ;
4. **verdict** : le candidat devient champion seulement s'il est meilleur
   **avec certitude** (toute la fourchette à 95 % de l'écart d'Elo
   au-dessus de 0). L'ancien champion est gardé dans
   `resultats\b3\generations\` ; chaque nuit ajoute une ligne à
   `resultats\b3\historique.md`.

`nuit-b3` n'écrit jamais dans le dépôt. Quand le `resume.md` dit « À FAIRE
ENTRER DANS LE DÉPÔT », une session Claude copie `resultats\b3\champion.txt`
dans `data/b3/evaluation.txt` (en gardant l'ancien dans `data/b3/`), relance
les tests et fait une pull request ; la nuit suivante, le bot ayant changé,
les mesures sont refaites.

**À savoir** : les dernières générations apprises de la même façon ont peu
ou pas progressé (3e génération +14 Elo, 4e −22 puis −9 : voir
`docs/bots.md`). Beaucoup de nuits diront sans doute « pas mieux » ; les
gros gains attendus viennent des chantiers de code de la feuille de route
(létal de Hala, défense, planification du tour entier), faits par des
sessions Claude. La nuit qui suit chacun de ces changements les mesure
d'elle-même.

## Liste par défaut actuelle

| Section | Travail | Pourquoi | Durée sur la Surface |
|---|---|---|---|
| améliorer | `auto-jeu-b3` : `nuit-b3`, 200 parties par paire puis duel de 16 par paire | faire progresser l'évaluation de B3 | ≈ 2 h 30 à 3 h (à mesurer) |
| mesurer | `controle-b1` : B1 contre B1, 1 000 parties par paire, vérifiées | détecter une erreur de règles après une mise à jour | ≈ 20 s |
| mesurer | `b3-contre-b2` : 16 parties par paire | suivre le niveau de B3 | ≈ 35 min |
| mesurer | `puzzles-a` : épreuve A, 162 parties B3 contre B3, puzzles exacts (`docs/epreuves.md`) | taux de puzzles résolus et de létaux trouvés par B3 | ≈ 16 min |
| mesurer | `regret-b` : épreuve B, 81 parties, une décision sur 5, 2 000 mondes (`docs/epreuves.md`) | regret de B3 par type de décision et par deck | ≈ 45 min |
| mesurer | `plan-contre-b3`, `puzzles-plan` : bot « plan » contre B3, puis ses puzzles | suivre le bot qui planifie son tour | ≈ 1 h 10 |
| mesurer | `regret-blocs-b3` : épreuve B `--blocs`, 40 parties, une défense sur 6, référence B3 rapide (`--simulation b3-30`) | regret de B3 en défense, sans le biais de la référence B1 | ≈ 1 h (à mesurer) |
| mesurer | `matrice-b3` : B3 contre B3, 20 parties par paire (100 ne tenait pas dans la nuit du 2/12) | matrice des matchups (± 22 points par case) ; donne aussi la vitesse | ≈ 45 min |

Une nuit sans changement du bot dure donc ≈ 3 h, puis la Surface peut se
rendormir. Une nuit après un changement dure ≈ 8 h 30 : si elle part en
retard, la matrice (en dernier) est arrêtée à 7 h 30 et refaite la nuit
suivante. L'ancien travail `vitesse-b3` est retiré : la matrice donne la
vitesse.
