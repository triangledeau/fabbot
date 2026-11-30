# 2026-11-30 — Médaillon de PV abîmé par le didacticiel

- **Agent** : Claude
- **Branche** : `claude/gallant-ptolemy-9lr84e`
- **Signalé par Antoine** : « Les compteurs de PV ont changé, ils sont
  moches, et les PV sont pas centrés. »

## Cause

`apprendre/apprendre.css` (didacticiel, 2026-11-27) avait une règle `.pv`
non limitée à son volet. Chargée après `partie/partie.css`, elle ajoutait
au médaillon de PV de la partie (`.z .pv`) ce que celui-ci ne fixait pas
lui-même :

- sur PC : `left: 50%` (le médaillon quittait le coin de la carte pour
  le milieu) et un padding inégal (`3px 12px 3px 6px`) ;
- sur le téléphone, en plus, la règle `html.android .pv` de
  `crates/android/web/mobile.css` (prévue pour le didacticiel) : bord de
  4 px, padding `4px 22px 4px 10px`, médaillon élargi de 32 à 40 px et
  nombre décalé de 4 px vers la droite.

## Correction

Les règles `.pv` du didacticiel sont limitées à `#v-apprendre`, sur PC
(`apprendre.css`) et sur le téléphone (`mobile.css`). Rien d'autre ne
change.

## Vérification (Playwright, aperçu PC et aperçu Android 412 × 915)

| | Avant | Après |
|---|---|---|
| PC : padding, bord | 3/12/3/6 px, 2 px | 0, 2 px |
| PC : position | milieu du bas de la carte | coin bas droit (débord de 11 px), comme le 2026-11-26 |
| Téléphone : taille, bord, padding | 40 px, 4 px, 4/22/4/10 px | 32 px, 2 px, 0 |
| Téléphone : nombre décalé | 4 px à droite | 0 |

Le didacticiel n'est pas touché : tout y est dessiné dans `#v-apprendre`.
