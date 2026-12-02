# 2026-12-02 — Nuits qui font progresser le bot

Agent : Claude, branche `claude/project-thread-d3x68g`.

## Constat

- Nuits du 29/11 au 01/12 : mêmes chiffres que le 28/11 (B3 contre B2
  55,9 %, puzzles 61,9 %, regret 0,60, défense 45 %), car le bot n'a pas
  changé depuis le 27/11 et les graines sont fixes : les nuits remesuraient
  le même bot.
- Nuit du 30/11 (dossier `2026-11-30-2`) : départ 23 h 00, mais le premier
  travail (9 minutes d'habitude) a duré 5 h 21 : la Surface s'est endormie
  pendant le calcul malgré `SetThreadExecutionState`. La matrice a été
  arrêtée à 7 h 30, puzzles et regret pas lancés.
- Nuit du 29/11 (dossier `2026-11-30`) : départ à 0 h 20 au lieu de 23 h
  (réveil programmé pas obéi).

## Travail fait

- **`nuit-b3`** (`crates/sim/src/bin/nuit_b3.rs`) : une génération
  d'auto-jeu par nuit. Champion = `resultats\b3\champion.txt` (au départ
  les poids du dépôt) ; apprentissage du champion contre lui-même (200
  parties par paire, B3 à 100 itérations, graine nouvelle chaque nuit) ;
  duel candidat contre champion (16 parties par paire, B3 complet) ;
  nouveau champion seulement si toute la fourchette à 95 % de l'écart
  d'Elo est au-dessus de 0. Historique dans `resultats\b3\historique.md`.
  N'écrit jamais dans le dépôt : un champion meilleur est signalé « À FAIRE
  ENTRER DANS LE DÉPÔT ». 5 tests (lecture du duel, verdict, empreinte,
  date). Essayé de bout en bout dans le conteneur (1 partie par paire :
  ≈ 1 min 30) et, avec un faux `fab-sim`, le chemin « nouveau champion ».
- **`tools/nuit.ps1`** :
  - sections `[ameliorer]` (chaque nuit) et `[mesurer]` (seulement si la
    signature du bot, faite des arbres git des dossiers du moteur, des
    cartes, des bots, des decks et des poids, a changé depuis la dernière
    mesure **réussie** de ce travail ; `resultats\nuit\mesures\`) ; option
    `-Mesurer` pour forcer ;
  - veille : demande d'alimentation Windows (`PowerCreateRequest`,
    système + exécution), `SetThreadExecutionState`, et sur secteur capot
    « ne rien faire » et bouton d'alimentation « éteindre l'écran »
    pendant le calcul ; tout est retiré dans un bloc `finally`, et les
    réglages d'origine (notés dans `resultats\nuit\veille-a-retablir.txt`)
    remis aussi au lancement suivant si le script a été tué ;
  - le `resume.md` indique l'alimentation (secteur ou batterie) et les
    mises en veille notées par Windows pendant la nuit ;
  - minuteurs de réveil permis sur secteur à la fin de la nuit (pour le
    départ de 23 h).
- **Liste par défaut** : `auto-jeu-b3` en `[ameliorer]` ; contrôle B1,
  B3 contre B2, épreuves A et B, matrice en `[mesurer]` (matrice en
  dernier, la plus longue) ; `vitesse-b3` retiré (la matrice donne la
  vitesse).

## À savoir

Les générations apprises de la même façon plafonnent (+14, puis −22 et
−9 Elo) : beaucoup de nuits diront sans doute « pas mieux ». Les gros gains
attendus viennent des chantiers de code (létal de Hala, défense,
planification du tour entier) ; la nuit qui suit chacun les mesure d'elle-même.

## Essais sur la Surface (02/12 matin, clone à part, `main` non touché)

- 1er essai : `nuit.bat -Essai` fini en 4 min 17 s (compilation 1 min 06,
  `nuit-b3` en petit 2 min 02) ; sections et saut des mesures vérifiés
  (2e lancement : mesure « sautée (bot inchangé) », amélioration lancée).
- Deux défauts trouvés et corrigés : (1) capot et boutons sont des réglages
  **masqués** sur la Surface, que `powercfg /query` n'affiche pas : lecture
  par `powercfg /qh` ; (2) « journal de Windows illisible » : PowerShell
  transformait la liste vide des mises en veille en `$null`.
- `powercfg /requests` demande des droits administrateur : la demande
  d'alimentation n'a pas pu être vue de l'extérieur.
