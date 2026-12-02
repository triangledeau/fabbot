//! Planifier son tour en entier (chantier 2 de
//! `docs/feuille-de-route-top8.md`).
//!
//! B3 choisit une décision à la fois : pour chaque option, il imagine des
//! mondes et finit la partie avec B1. Les décisions suivantes du même tour
//! (quelle carte ensuite, que pitcher, garder une carte pour bloquer…) sont
//! donc jouées par B1 dans ses simulations, et un enchaînement que B1 ne
//! voit pas (aiguiser Zenith Blade puis attaquer avec le go again, garder
//! les ressources pour l'arme…) échappe à B3.
//!
//! Le **planificateur** fait autrement pendant son propre tour :
//! 1. il imagine `mondes` mondes possibles (main adverse et ordre des decks
//!    tirés au hasard, comme B3 : [`crate::determinisation`]) ;
//! 2. dans chaque monde, il **énumère les façons de finir le tour** à partir
//!    de chaque option (même recherche que le solveur exact des puzzles,
//!    [`crate::tour_exact`] : deux exemplaires identiques essayés une fois,
//!    un ensemble de cartes pitchées essayé une fois par paiement) ; les
//!    décisions de l'adversaire (défense, réactions) sont prises par B1 dans
//!    ce monde ;
//! 3. chaque fin de tour est notée : **1** si l'adversaire est mort, sinon
//!    l'estimation apprise de B3 ([`crate::b3::Evaluation`]) de la position
//!    au début du tour adverse (vies, cartes en main, arsenal, permanents…),
//!    plafonnée sous 1 ;
//! 4. la **meilleure** fin de tour de chaque option (selon cette note) est
//!    ensuite **prolongée** : B1 joue les deux joueurs pendant `tours` tours
//!    (4 par défaut, comme les parties simulées de B3), puis la position est
//!    estimée. Sans cette suite (`t0`), le plan perd contre B3 (45,6 %) :
//!    l'estimation de fin de tour voit mal la menace du tour adverse ;
//! 5. on fait la moyenne sur les mondes et on joue l'option de plus grande
//!    moyenne (un létal ce tour vaut 1, toute autre fin reste sous 1).
//!
//! Mesures (`docs/bots.md`) : contre B3, 53,0 % puis 54,0 % (2 400 parties,
//! environ +26 Elo).
//!
//! Le plan est refait à chaque décision du tour (la position a pu changer :
//! défense adverse, carte piochée).
//!
//! Budget : au plus `budget` noeuds (choix essayés) par monde, partagés
//! entre les options de la racine. Quand le budget d'une option est épuisé,
//! le reste du tour est joué par B1 depuis chaque noeud non exploré (une
//! ligne au lieu de toutes) : chaque option reçoit donc une valeur.
//!
//! Limite connue : dans chaque monde, la recherche « voit » la main adverse
//! imaginée (fusion des stratégies, défaut classique des mondes imaginés).
//! La moyenne sur plusieurs mondes l'atténue.

use crate::b3::{Evaluation, Modele};
use crate::determinisation::determiniser;
use crate::impasse::{Impasse, NULLE};
use crate::tour_exact::cle;
use crate::{Agent, HeuristicAgent, IsmctsAgent};
use fab_engine::{Choice, Decision, DecisionKind, GameState, Outcome, PlayerId, Rng};
use std::collections::HashSet;

/// Réglages du planificateur.
#[derive(Clone, Copy, Debug)]
pub struct ReglagesPlan {
    /// Mondes imaginés par décision.
    pub mondes: u32,
    /// Noeuds au plus par monde (partagés entre les options de la racine).
    pub budget: u64,
    /// `true` (défaut) : le plan choisit toujours (plan « complet ») ;
    /// `false` : le plan ne choisit que s'il trouve un **létal** dans au
    /// moins `seuil` des mondes, sinon B3 choisit (mesuré neutre, voir
    /// `docs/bots.md`).
    pub complet: bool,
    /// Part des mondes où une option doit tuer pour que le plan la joue
    /// (mode létal).
    pub seuil: f32,
    /// 0 : la fin du tour est notée par l'estimation apprise. N > 0 : la
    /// meilleure fin de tour de chaque option est jouée ensuite par B1 (les
    /// deux joueurs) jusqu'au N-ième tour après celui-ci, puis estimée,
    /// comme les parties simulées de B3.
    pub tours: u32,
}

impl Default for ReglagesPlan {
    fn default() -> Self {
        ReglagesPlan {
            mondes: 24,
            budget: 2_000,
            complet: true,
            seuil: 0.5,
            tours: 4,
        }
    }
}

impl ReglagesPlan {
    /// Lit des réglages écrits après « plan- » : `m8` (mondes), `n4000`
    /// (noeuds par monde), `t4` (fins de tour jouées par B1 pendant 4 tours
    /// puis estimées ; `t0` : estimées tout de suite), `l` (létal seulement),
    /// `s50` (seuil du létal, en %), dans n'importe quel ordre. Ex. :
    /// `m48n4000`, `t0`, `l`.
    pub fn depuis_nom(texte: &str) -> Option<Self> {
        let mut r = ReglagesPlan::default();
        let mut reste = texte;
        while let Some(c) = reste.chars().next() {
            reste = &reste[1..];
            if c == 'l' {
                r.complet = false;
                continue;
            }
            let n: String = reste.chars().take_while(|c| c.is_ascii_digit()).collect();
            reste = &reste[n.len()..];
            let n: u64 = n.parse().ok()?;
            if n == 0 && c != 't' {
                return None;
            }
            match c {
                'm' => r.mondes = n as u32,
                'n' => r.budget = n,
                's' if n <= 100 => r.seuil = n as f32 / 100.0,
                't' => r.tours = n as u32,
                _ => return None,
            }
        }
        Some(r)
    }
}

/// La décision fait-elle partie du tour que le planificateur prépare ?
/// Décisions du joueur actif pendant sa phase d'action, et la décision
/// d'arsenal de la fin du tour (pas l'ordre du pitch, sans effet).
pub fn decision_du_tour(g: &GameState, d: &Decision) -> bool {
    d.player == g.turn_player
        && g.outcome.is_none()
        && d.kind != DecisionKind::PitchOrder
        && (g.action_phase || d.kind == DecisionKind::Arsenal)
}

/// Le tour est-il fini (pour la recherche) ?
fn fin_du_tour(g: &GameState, tour0: u32) -> bool {
    match &g.pending {
        None => true,
        Some(d) => g.outcome.is_some() || g.turn != tour0 || d.kind == DecisionKind::PitchOrder,
    }
}

/// Note d'une fin de tour pour `moi` : 1 si `moi` a gagné, 0 s'il a perdu,
/// sinon l'estimation apprise, plafonnée sous 1 (un létal vaut toujours
/// mieux).
fn noter(g: &GameState, moi: PlayerId, eval: &Evaluation) -> f32 {
    match g.outcome {
        Some(Outcome::Winner(p)) => {
            if p == moi {
                1.0
            } else {
                0.0
            }
        }
        Some(_) => 0.5,
        None => {
            let e = eval.estimer_pour_la_recherche(g);
            let e = if moi == PlayerId::P0 { e } else { 1.0 - e };
            e.clamp(0.0, 0.999)
        }
    }
}

/// La recherche dans un monde.
struct Recherche<'a> {
    moi: PlayerId,
    tour0: u32,
    b1: &'a mut HeuristicAgent,
    eval: &'a Evaluation,
    /// Noeuds restants pour l'option de la racine en cours.
    reste: u64,
    pitchs_vus: HashSet<(u64, Vec<u64>)>,
    paiements: u64,
    pub noeuds: u64,
    /// Garder la meilleure fin de tour de l'option en cours.
    garder_fin: bool,
    meilleure_fin: Option<(f32, GameState)>,
}

impl Recherche<'_> {
    /// Note une fin de tour (et la garde si c'est la meilleure).
    fn fin(&mut self, g: GameState) -> f32 {
        let v = noter(&g, self.moi, self.eval);
        if self.garder_fin && self.meilleure_fin.as_ref().is_none_or(|(m, _)| v > *m) {
            self.meilleure_fin = Some((v, g));
        }
        v
    }

    /// Avance tant que ce n'est pas à `moi` de choisir entre plusieurs
    /// options (B1 joue pour l'adversaire).
    fn avancer(&mut self, g: &mut GameState) {
        while !fin_du_tour(g, self.tour0) {
            let d = g.pending.as_ref().expect("décision");
            let i = if d.options.len() == 1 {
                0
            } else if d.player != self.moi {
                let d = d.clone();
                self.b1.choose(g, &d)
            } else {
                return;
            };
            let _ = g.apply(i);
        }
    }

    /// Finit le tour avec B1 pour les deux joueurs et note la fin.
    fn finir_avec_b1(&mut self, mut g: GameState) -> f32 {
        loop {
            self.avancer(&mut g);
            if fin_du_tour(&g, self.tour0) {
                return self.fin(g);
            }
            let d = g.pending.clone().expect("décision");
            let i = self.b1.choose(&g, &d);
            let _ = g.apply(i);
        }
    }

    /// Meilleure note atteignable depuis `g` (avant `avancer`).
    fn explorer(&mut self, mut g: GameState, pitch: Option<(u64, Vec<u64>)>) -> Option<f32> {
        self.avancer(&mut g);
        let en_pitch = !fin_du_tour(&g, self.tour0)
            && g.pending
                .as_ref()
                .is_some_and(|d| d.kind == DecisionKind::Pitch);
        // Fin d'un paiement : ensemble de cartes pitchées déjà essayé ?
        let pitch = match pitch {
            Some((n, mut cles)) if !en_pitch => {
                cles.sort_unstable();
                if !self.pitchs_vus.insert((n, cles)) {
                    return None;
                }
                None
            }
            p => p,
        };
        if fin_du_tour(&g, self.tour0) {
            return Some(self.fin(g));
        }
        if self.reste == 0 {
            return Some(self.finir_avec_b1(g));
        }
        let d = g.pending.clone().expect("décision");
        // B1 d'abord : si le budget s'épuise, sa ligne est au moins essayée.
        let premier = self.b1.choose(&g, &d);
        let mut options: Vec<(u64, usize)> = Vec::with_capacity(d.options.len());
        let k = cle(&g, &d, d.options[premier]);
        options.push((k, premier));
        for (i, &c) in d.options.iter().enumerate() {
            let k = cle(&g, &d, c);
            if !options.iter().any(|&(x, _)| x == k) {
                options.push((k, i));
            }
        }
        let pitch = match pitch {
            Some(p) => Some(p),
            None if en_pitch => {
                self.paiements += 1;
                Some((self.paiements, Vec::new()))
            }
            None => None,
        };
        let mut meilleur: Option<f32> = None;
        for (k, i) in options {
            if meilleur.is_some() && self.reste == 0 {
                break;
            }
            self.reste = self.reste.saturating_sub(1);
            self.noeuds += 1;
            let mut suite = g.clone();
            let _ = suite.apply(i);
            let p = pitch.clone().map(|(n, mut cles)| {
                cles.push(k);
                (n, cles)
            });
            if let Some(v) = self.explorer(suite, p) {
                if meilleur.is_none_or(|m| v > m) {
                    meilleur = Some(v);
                }
                if v >= 1.0 {
                    break;
                }
            }
        }
        meilleur
    }
}

/// Valeur de chaque option `cles` (clé, index) de la décision en attente
/// dans `g` (à `moi` de choisir), dans un monde déjà imaginé `monde` :
/// meilleure fin de tour qui commence par cette option. `None` : option
/// absente de ce monde.
fn valeurs_dans_un_monde(
    monde: &GameState,
    moi: PlayerId,
    cles: &[(u64, usize)],
    budget: u64,
    tours: u32,
    b1: &mut HeuristicAgent,
    eval: &Evaluation,
) -> (Vec<Option<f32>>, u64) {
    let d = monde.pending.clone().expect("décision");
    let mut r = Recherche {
        moi,
        tour0: monde.turn,
        b1,
        eval,
        reste: 0,
        pitchs_vus: HashSet::new(),
        paiements: 0,
        noeuds: 0,
        garder_fin: tours > 0,
        meilleure_fin: None,
    };
    let part = (budget / cles.len().max(1) as u64).max(1);
    let mut v = Vec::with_capacity(cles.len());
    for &(k, _) in cles {
        // L'option de même clé dans ce monde.
        let i = d.options.iter().position(|&c| cle(monde, &d, c) == k);
        let Some(i) = i else {
            v.push(None);
            continue;
        };
        r.reste = part;
        r.noeuds += 1;
        let mut suite = monde.clone();
        let _ = suite.apply(i);
        r.meilleure_fin = None;
        let x = r.explorer(suite, None);
        let x = match (x, r.meilleure_fin.take()) {
            (Some(x), Some((_, fin))) if x < 1.0 && tours > 0 => {
                Some(prolonger(fin, moi, monde.turn + tours, r.b1, eval))
            }
            (x, _) => x,
        };
        v.push(x);
    }
    (v, r.noeuds)
}

/// Joue la suite de la partie avec B1 (les deux joueurs) jusqu'au tour
/// `jusqua`, puis estime : chances de gagner de `moi`.
fn prolonger(
    mut g: GameState,
    moi: PlayerId,
    jusqua: u32,
    b1: &mut HeuristicAgent,
    eval: &Evaluation,
) -> f32 {
    let mut n = 0u32;
    while let Some(d) = g.pending.as_ref() {
        if g.turn >= jusqua || n > 100_000 {
            break;
        }
        let i = if d.options.len() == 1 {
            0
        } else {
            let d = d.clone();
            b1.choose(&g, &d)
        };
        let _ = g.apply(i);
        n += 1;
    }
    // Une victoire plus tard n'est pas un létal de ce tour.
    noter(&g, moi, eval).min(0.999)
}

/// B3 qui planifie son tour : le planificateur pendant son tour
/// ([`decision_du_tour`]), la recherche de B3 pour le reste (défense,
/// réactions pendant le tour adverse).
pub struct PlanAgent {
    pub reglages: ReglagesPlan,
    b3: IsmctsAgent,
    b1: HeuristicAgent,
    rng: Rng,
    modele: &'static Modele,
    evaluation: Option<(usize, Evaluation)>,
    /// Statistiques : décisions planifiées et noeuds explorés.
    pub plans: u64,
    pub noeuds: u64,
    impasse: Impasse,
}

impl PlanAgent {
    pub fn new(graine: u64, reglages: ReglagesPlan, b3: IsmctsAgent) -> Self {
        let modele = b3.reglages.modele.unwrap_or_else(Modele::par_defaut);
        PlanAgent {
            reglages,
            b3,
            b1: HeuristicAgent::new(),
            rng: Rng::new(graine ^ 0x9E37_79B9_7F4A_7C15),
            modele,
            evaluation: None,
            plans: 0,
            noeuds: 0,
            impasse: Impasse::default(),
        }
    }

    /// Pour chaque option de `cles` (dans l'ordre), sur les mondes
    /// imaginés : valeur moyenne et part des mondes où elle mène à un létal.
    pub fn valeurs(&mut self, state: &GameState, cles: &[(u64, usize)]) -> Vec<(f32, f32)> {
        let adresse = std::sync::Arc::as_ptr(&state.db) as usize;
        if self.evaluation.as_ref().is_none_or(|(a, _)| *a != adresse) {
            self.evaluation = Some((adresse, self.modele.indexer(&state.db)));
        }
        let eval = &self.evaluation.as_ref().expect("évaluation").1;
        let moi = state.pending.as_ref().expect("décision").player;
        let mut somme = vec![0.0f32; cles.len()];
        let mut n = vec![0u32; cles.len()];
        let mut letaux = vec![0u32; cles.len()];
        for _ in 0..self.reglages.mondes.max(1) {
            let monde = determiniser(state, moi, &mut self.rng);
            let (v, noeuds) = valeurs_dans_un_monde(
                &monde,
                moi,
                cles,
                self.reglages.budget,
                self.reglages.tours,
                &mut self.b1,
                eval,
            );
            self.noeuds += noeuds;
            for (k, x) in v.into_iter().enumerate() {
                if let Some(x) = x {
                    somme[k] += x;
                    n[k] += 1;
                    letaux[k] += (x >= 1.0) as u32;
                }
            }
        }
        self.plans += 1;
        (0..cles.len())
            .map(|k| {
                if n[k] == 0 {
                    (-1.0, 0.0)
                } else {
                    let n = n[k] as f32;
                    (somme[k] / n, letaux[k] as f32 / n)
                }
            })
            .collect()
    }
}

/// Les options de `d`, une par clé (clé exacte du solveur : rien n'est
/// écarté).
pub fn options_du_plan(g: &GameState, d: &Decision) -> Vec<(u64, usize)> {
    let mut v: Vec<(u64, usize)> = Vec::new();
    for (i, &c) in d.options.iter().enumerate() {
        let k = cle(g, d, c);
        if !v.iter().any(|&(x, _)| x == k) {
            v.push((k, i));
        }
    }
    v
}

impl Agent for PlanAgent {
    fn name(&self) -> &str {
        "B3-plan-du-tour"
    }

    fn choose(&mut self, state: &GameState, decision: &Decision) -> usize {
        if decision.options.len() <= 1 {
            return 0;
        }
        if !decision_du_tour(state, decision) {
            return self.b3.choose(state, decision);
        }
        let cles = options_du_plan(state, decision);
        if cles.len() == 1 {
            return cles[0].1;
        }
        let debut_de_tour = self.impasse.debut_de_tour(state, decision);
        let i = self.planifier(state, decision, &cles, debut_de_tour);
        if let Some(p) = debut_de_tour {
            self.impasse
                .noter(state, p, decision.options[i] == Choice::Pass);
        }
        i
    }
}

impl PlanAgent {
    /// Le choix d'une décision du tour ; `debut_de_tour` : la position, si
    /// c'est le début de la phase d'action (voir [`crate::impasse`]).
    fn planifier(
        &mut self,
        state: &GameState,
        decision: &Decision,
        cles: &[(u64, usize)],
        debut_de_tour: Option<u64>,
    ) -> usize {
        let mut v = self.valeurs(state, cles);
        // Passer dans une position déjà passée des deux côtés mène à
        // l'impasse : il vaut une nulle.
        if debut_de_tour.is_some_and(|p| self.impasse.repetee(state, p)) {
            for (k, &(_, i)) in cles.iter().enumerate() {
                if decision.options[i] == Choice::Pass {
                    v[k] = (NULLE, 0.0);
                }
            }
        }
        // Le meilleur : le plus souvent létal, puis la meilleure moyenne.
        let mut meilleur = 0;
        for k in 1..cles.len() {
            if (v[k].1, v[k].0) > (v[meilleur].1, v[meilleur].0) {
                meilleur = k;
            }
        }
        if self.reglages.complet {
            // Plan complet : la meilleure moyenne (le létal y vaut 1).
            for k in 0..cles.len() {
                if v[k].0 > v[meilleur].0 {
                    meilleur = k;
                }
            }
            return cles[meilleur].1;
        }
        if v[meilleur].1 >= self.reglages.seuil {
            return cles[meilleur].1;
        }
        self.b3.choose(state, decision)
    }
}
