//! Défendre par ensembles : choisir **toutes** ses cartes de défense d'un
//! coup.
//!
//! Le moteur demande les défenseurs une carte à la fois (« défendre avec
//! X », puis « passer »). B3 cherche une décision à la fois et, dans ses
//! parties simulées, c'est **B1** qui finit la déclaration : la valeur de
//! « défendre avec X » est donc celle de « X, puis ce que B1 ajouterait ».
//! Un bon bloc à deux cartes que B1 ne compléterait pas bien échappe à B3
//! (épreuve B : B3 ne joue le meilleur coup en défense que 45 % du temps).
//!
//! Ici, à la première décision de défense d'un maillon, le bot :
//! 1. **énumère les ensembles** de défenseurs possibles (deux exemplaires
//!    identiques comptent pour un ; les équipements qui n'ajoutent aucune
//!    défense sont écartés, comme dans la recherche de B3) ;
//! 2. écarte les ensembles qui contiennent une carte **inutile** : défense 0,
//!    ou qui pourrait être retirée en laissant encore au moins la puissance
//!    de l'attaque + `marge` de défense (la marge garde un peu de place pour
//!    une réaction adverse qui augmente la puissance) ;
//! 3. note chaque ensemble comme une option de B3 (mondes imaginés, partie
//!    finie par B1 pour les deux joueurs, arrêtée après 4 tours et estimée
//!    par l'évaluation apprise) ; tous les ensembles sont notés **dans les
//!    mêmes mondes** (comparaison appariée, bien moins bruitée) ;
//! 4. procède par **élimination successive** (« successive halving ») : à
//!    chaque manche, chaque ensemble restant est joué dans les mêmes
//!    nouveaux mondes, et la moitié la moins bonne est écartée ;
//! 5. joue l'ensemble retenu, carte après carte, puis passe (le choix est
//!    gardé pour les décisions suivantes du même maillon).
//!
//! Les réactions de défense (après la déclaration) restent des décisions
//! ordinaires de B3.

use crate::b2::IsmctsAgent;
use crate::determinisation::determiniser;
use fab_engine::{Choice, Decision, DecisionKind, GameState, ObjectId, PlayerId};

/// Au-delà, on garde les ensembles les plus petits (rarement atteint).
const ENSEMBLES_MAX: usize = 64;

/// Le choix gardé pour les décisions suivantes du même maillon.
#[derive(Clone, Debug)]
pub(crate) struct PlanDefense {
    maillon: (u32, usize, usize, ObjectId),
    ensemble: Vec<ObjectId>,
}

/// Identifie le maillon en cours : tour, début de la chaîne, numéro du
/// maillon, attaque.
fn maillon(g: &GameState) -> Option<(u32, usize, usize, ObjectId)> {
    let l = g.active_link()?;
    Some((
        g.turn,
        g.combat.log_start,
        g.combat.links.len(),
        l.attack.id,
    ))
}

/// Les ensembles de défenseurs à essayer (cartes **ajoutées** à celles déjà
/// déclarées), l'ensemble vide compris (« passer »).
pub fn ensembles_candidats(g: &GameState, d: &Decision, marge: i16) -> Vec<Vec<ObjectId>> {
    let Some(l) = g.active_link() else {
        return vec![Vec::new()];
    };
    let puissance = g.power(l.attack.id);
    let deja: i16 = l
        .defenders
        .iter()
        .chain(g.declared_defenders.iter())
        .map(|&c| g.defense(c).max(0))
        .sum();
    // Les candidats, groupés par clé (exemplaires identiques ensemble).
    let mut groupes: Vec<(u64, Vec<ObjectId>)> = Vec::new();
    for &c in &d.options {
        let Choice::Defend(o) = c else { continue };
        if crate::equipement_sans_defense(g, o) || g.defense(o) <= 0 {
            continue;
        }
        let k = crate::b2::cle_objet(g, o);
        match groupes.iter_mut().find(|(x, _)| *x == k) {
            Some((_, v)) => v.push(o),
            None => groupes.push((k, vec![o])),
        }
    }
    let mut sortie = Vec::new();
    let mut courant = Vec::new();
    enumerer(&groupes, 0, &mut courant, &mut sortie);
    sortie.retain(|e: &Vec<ObjectId>| {
        let total: i16 = deja + e.iter().map(|&c| g.defense(c).max(0)).sum::<i16>();
        e.iter()
            .all(|&c| total - g.defense(c).max(0) < puissance + marge)
    });
    sortie.retain(|e| legal(g, e));
    if sortie.len() > ENSEMBLES_MAX {
        sortie.sort_by_key(|e| e.len());
        sortie.truncate(ENSEMBLES_MAX);
    }
    sortie
}

fn enumerer(
    groupes: &[(u64, Vec<ObjectId>)],
    i: usize,
    courant: &mut Vec<ObjectId>,
    sortie: &mut Vec<Vec<ObjectId>>,
) {
    if i == groupes.len() {
        sortie.push(courant.clone());
        return;
    }
    let objets = &groupes[i].1;
    for n in 0..=objets.len() {
        let avant = courant.len();
        courant.extend_from_slice(&objets[..n]);
        enumerer(groupes, i + 1, courant, sortie);
        courant.truncate(avant);
    }
}

/// L'ensemble peut-il être déclaré en entier (ex. : Dominate, une seule
/// carte de la main) ?
fn legal(g: &GameState, e: &[ObjectId]) -> bool {
    let mut x = g.clone();
    declarer(&mut x, e)
}

/// Déclare les défenseurs de `e`, puis passe. `false` si une carte ne peut
/// pas être déclarée.
pub fn declarer(g: &mut GameState, e: &[ObjectId]) -> bool {
    for &o in e {
        let Some(i) = g.pending.as_ref().and_then(|d| {
            if d.kind == DecisionKind::Defend {
                d.index_of(Choice::Defend(o))
            } else {
                None
            }
        }) else {
            return false;
        };
        if g.apply(i).is_err() {
            return false;
        }
    }
    if let Some(i) = g.pending.as_ref().and_then(|d| {
        if d.kind == DecisionKind::Defend {
            d.index_of(Choice::Pass)
        } else {
            None
        }
    }) {
        let _ = g.apply(i);
    }
    true
}

/// L'index du meilleur ensemble de `ensembles`, par élimination successive,
/// en environ `budget` parties simulées.
pub(crate) fn meilleur_ensemble(
    bot: &mut IsmctsAgent,
    g: &GameState,
    moi: PlayerId,
    ensembles: &[Vec<ObjectId>],
    budget: u32,
) -> usize {
    let n = ensembles.len();
    if n <= 1 {
        return 0;
    }
    let mut gains = vec![0.0f32; n];
    let mut essais = vec![0u32; n];
    let mut restants: Vec<usize> = (0..n).collect();
    let manches = (usize::BITS - (n - 1).leading_zeros()).max(1);
    let par_manche = (budget / manches).max(1);
    while restants.len() > 1 {
        let mondes = (par_manche / restants.len() as u32).max(2);
        for _ in 0..mondes {
            let monde = determiniser(g, moi, bot.rng_mut());
            let tour0 = monde.turn;
            for &i in &restants {
                let mut x = monde.clone();
                declarer(&mut x, &ensembles[i]);
                let r = bot.simuler(&mut x, tour0);
                gains[i] += if moi == PlayerId::P0 { r } else { 1.0 - r };
                essais[i] += 1;
            }
        }
        restants.sort_by(|&a, &b| {
            let ma = gains[a] / essais[a] as f32;
            let mb = gains[b] / essais[b] as f32;
            mb.total_cmp(&ma)
        });
        restants.truncate(restants.len().div_ceil(2).min(restants.len() - 1).max(1));
    }
    restants[0]
}

impl IsmctsAgent {
    /// Décision de défense par ensembles (voir le module).
    pub(crate) fn defendre_par_ensembles(&mut self, state: &GameState, d: &Decision) -> usize {
        let id = maillon(state);
        let deja = &state.declared_defenders;
        let suivant = |p: &PlanDefense| -> Option<usize> {
            if Some(p.maillon) != id || !deja.iter().all(|o| p.ensemble.contains(o)) {
                return None;
            }
            match p.ensemble.iter().find(|o| !deja.contains(o)) {
                Some(&o) => d.index_of(Choice::Defend(o)),
                None => d.index_of(Choice::Pass),
            }
        };
        if let Some(i) = self.plan_defense.as_ref().and_then(suivant) {
            return i;
        }
        let ensembles = ensembles_candidats(state, d, self.reglages.marge_defense);
        if ensembles.len() > 1 {
            self.preparer(state);
        }
        let tours = self.reglages.tours_simules;
        if let Some(t) = self.reglages.tours_defense {
            self.reglages.tours_simules = t;
        }
        let k = meilleur_ensemble(
            self,
            state,
            d.player,
            &ensembles,
            self.reglages.defense_ensembles,
        );
        self.reglages.tours_simules = tours;
        let p = PlanDefense {
            maillon: id.unwrap_or((state.turn, 0, 0, ObjectId(0))),
            ensemble: deja
                .iter()
                .copied()
                .chain(ensembles[k].iter().copied())
                .collect(),
        };
        let i = suivant(&p);
        self.plan_defense = Some(p);
        i.or_else(|| d.index_of(Choice::Pass)).unwrap_or(0)
    }
}

/// Clé d'un ensemble de défenseurs, la même pour deux exemplaires
/// identiques d'une carte (triée).
pub fn cle_ensemble(g: &GameState, e: &[ObjectId]) -> Vec<u64> {
    let mut v: Vec<u64> = e.iter().map(|&o| crate::b2::cle_objet(g, o)).collect();
    v.sort_unstable();
    v
}

/// Le bloc qu'un bot déclare depuis la position `g` (décision de défense
/// en attente) : on le laisse choisir jusqu'à la fin de la déclaration.
pub fn bloc_du_bot(g: &GameState, bot: &mut dyn crate::Agent) -> Vec<ObjectId> {
    let mut x = g.clone();
    let moi = g.pending.as_ref().map(|d| d.player);
    let mut bloc = Vec::new();
    while let Some(d) = x.pending.clone() {
        if d.kind != DecisionKind::Defend || Some(d.player) != moi {
            break;
        }
        let i = bot.choose(&x, &d);
        match d.options[i] {
            Choice::Defend(o) => bloc.push(o),
            _ => {
                let _ = x.apply(i);
                break;
            }
        }
        if x.apply(i).is_err() {
            break;
        }
    }
    bloc
}
