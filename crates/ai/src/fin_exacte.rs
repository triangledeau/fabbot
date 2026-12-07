//! Fin de partie exacte : repérer un **létal garanti** et le jouer.
//!
//! B3 cherche par échantillons : il essaie chaque option dans quelques
//! centaines de parties simulées où l'adversaire est joué par B1. Il peut
//! donc rater une victoire certaine (une ligne précise que les parties
//! simulées ne trouvent pas), ou jouer une ligne qui ne tue que si
//! l'adversaire défend mal.
//!
//! Ce module fait une **recherche exhaustive** du reste du tour, avec un
//! budget fixe, à chaque décision du joueur pendant son tour :
//! - à **mes** décisions, il suffit qu'**une** option gagne (noeud « ou ») ;
//! - aux décisions de l'**adversaire** (défense, réactions, instants,
//!   préventions, arcane barrier…), **toutes** ses options doivent perdre
//!   (noeud « et ») : l'adversaire répond au mieux, en voyant tout ;
//! - le tour est gagné si l'adversaire est mort avant la fin du tour
//!   (décision d'arsenal ou d'ordre du pitch, changement de tour).
//!
//! L'information cachée est imaginée. **Main et arsenal adverses** : toutes
//! les mains possibles sont essayées, **à profil près** (idée d'Antoine,
//! 06/12) : une carte sans capacité utilisable pendant mon tour
//! ([`carte_simple`]) ne compte que par ses valeurs imprimées (couleur,
//! pitch, défense, types…), les cartes à capacité (réactions de défense,
//! instants, préventions, déclenchements en bloquant) sont distinguées une
//! à une ([`mains_par_profil`]). Les mains les plus dangereuses sont
//! essayées d'abord. S'il y a plus de `plafond` mains possibles (grosse
//! main en début de partie), on se contente de `mondes` mondes tirés au
//! hasard ([`crate::determinisation`]). L'ordre des decks et le hasard
//! futur sont tirés au hasard dans chaque monde. Quand une option est
//! prouvée gagnante dans tous les mondes, le bot la joue ; sinon (ou si le
//! budget est épuisé), il laisse B3 choisir. La preuve est refaite à chaque
//! décision (l'adversaire a pu révéler des cartes en défendant).
//!
//! Mesure (2026-12-06, 400 parties contre B3) : 77 tours prouvés, aucune
//! preuve démentie, mais **aucune partie changée** : B3 trouvait déjà
//! chacun de ces létaux (voir `docs/bots.md`, « Fin de partie exacte »).
//!
//! Filtre rapide : avant la preuve, une recherche **coopérative** (toutes
//! les décisions, y compris celles de l'adversaire, choisies au mieux pour
//! moi) dans un seul monde. Si même là aucune ligne ne tue, aucune preuve
//! n'est possible : B3 choisit tout de suite. C'est le cas de presque
//! toutes les décisions d'une partie, d'où un coût faible.
//!
//! Réductions (sans perte, sauf mention) :
//! - deux options de même clé (exemplaires identiques) : une seule essayée
//!   ([`crate::tour_exact::cle`]) ;
//! - un paiement : chaque **ensemble** de cartes pitchées essayé une fois
//!   (l'ordre du pitch ne compte pas avant la fin du tour) ;
//! - une déclaration de défense (CR 7.3.2, les cartes sont déclarées une
//!   par une puis « Pass ») : chaque **ensemble** de défenseurs essayé une
//!   fois (ordre croissant des clés). Perte possible : une carte dont l'effet
//!   dépendrait de l'ordre de déclaration (aucune connue).
//!
//! Limite connue : dans chaque monde, la recherche connaît la main adverse
//! imaginée, et mes choix suivants peuvent en dépendre (« fusion des
//! stratégies »). Comme la preuve est refaite à chaque décision et doit
//! tenir dans tous les mondes, le risque est faible ; si la preuve tombe en
//! cours de tour, B3 reprend la main.

use crate::determinisation::determiniser;
use crate::plan_tour::decision_du_tour;
use crate::tour_exact::cle;
use crate::{Agent, HeuristicAgent};
use fab_engine::{
    CardId, Choice, Decision, DecisionKind, GameState, ObjectId, Outcome, PlayerId, Rng, Types,
};
use std::collections::HashSet;

/// Réglages du solveur.
#[derive(Clone, Copy, Debug)]
pub struct ReglagesExact {
    /// Mondes imaginés où la preuve doit tenir.
    pub mondes: u32,
    /// Noeuds au plus pour prouver une option dans un monde.
    pub budget: u64,
    /// Noeuds au plus pour le filtre coopératif.
    pub filtre: u64,
    /// Mains adverses par profil : si le nombre de mains possibles (voir
    /// [`mains_par_profil`]) est au plus `plafond`, la preuve doit tenir
    /// dans **toutes** ; au-delà (ou `plafond` = 0), dans `mondes` mondes
    /// tirés au hasard.
    pub plafond: u32,
}

impl Default for ReglagesExact {
    fn default() -> Self {
        ReglagesExact {
            mondes: 16,
            budget: 20_000,
            filtre: 5_000,
            plafond: 300,
        }
    }
}

impl ReglagesExact {
    /// Lit des réglages écrits après « exact- » : `m16` (mondes), `n20000`
    /// (noeuds par preuve), `f5000` (noeuds du filtre), `p300` (plafond des
    /// mains par profil ; `p0` : mondes au hasard seulement), dans n'importe
    /// quel ordre. Ex. : `m32n50000`.
    pub fn depuis_nom(texte: &str) -> Option<Self> {
        let mut r = ReglagesExact::default();
        let mut reste = texte;
        while let Some(c) = reste.chars().next() {
            reste = &reste[1..];
            let n: String = reste.chars().take_while(|c| c.is_ascii_digit()).collect();
            reste = &reste[n.len()..];
            let n: u64 = n.parse().ok()?;
            if n == 0 && c != 'p' {
                return None;
            }
            match c {
                'p' => r.plafond = n as u32,
                'm' => r.mondes = n as u32,
                'n' => r.budget = n,
                'f' => r.filtre = n,
                _ => return None,
            }
        }
        Some(r)
    }
}

/// Qui choisit aux décisions de l'adversaire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// L'adversaire répond au mieux pour lui (preuve).
    Adverse,
    /// L'adversaire choisit au mieux pour moi (filtre : borne optimiste).
    Cooperatif,
}

/// Verdict d'une recherche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Victoire certaine ce tour (dans ce monde).
    Gagne,
    /// Pas de victoire certaine ce tour (recherche complète).
    Pas,
    /// Budget épuisé avant de conclure.
    Inconnu,
}

/// Recherche « et / ou » dans un monde.
pub struct Preuve<'a> {
    moi: PlayerId,
    tour0: u32,
    mode: Mode,
    b1: &'a mut HeuristicAgent,
    reste: u64,
    pitchs_vus: HashSet<(u64, Vec<u64>)>,
    paiements: u64,
    /// Dernier tour de la recherche (`tour0` : le tour en cours seulement).
    tour_fin: u32,
    /// Noeuds du filtre coopératif refait au début de mon dernier tour
    /// (recherche sur plusieurs tours).
    filtre: u64,
    /// Noeuds explorés.
    pub noeuds: u64,
}

impl<'a> Preuve<'a> {
    pub fn new(
        g: &GameState,
        moi: PlayerId,
        mode: Mode,
        budget: u64,
        b1: &'a mut HeuristicAgent,
    ) -> Self {
        Preuve {
            moi,
            tour0: g.turn,
            mode,
            b1,
            reste: budget,
            pitchs_vus: HashSet::new(),
            paiements: 0,
            tour_fin: g.turn,
            filtre: 0,
            noeuds: 0,
        }
    }

    /// La recherche va jusqu'à la fin du `tours`-ième tour après celui-ci
    /// (2 : le tour adverse puis mon tour suivant). Au début de mon dernier
    /// tour, un filtre coopératif de `filtre` noeuds écarte vite les
    /// branches où même un adversaire qui ne se défend pas survit.
    ///
    /// Approximations : l'ordre des cartes pitchées remises sous le deck
    /// (CR 4.4.3c) avant le dernier tour est choisi par B1 (une seule
    /// branche) ; les pioches viennent du deck du monde imaginé.
    pub fn sur_plusieurs_tours(mut self, tours: u32, filtre: u64) -> Self {
        self.tour_fin = self.tour0 + tours;
        self.filtre = filtre;
        self
    }

    /// La recherche est-elle finie dans `g` ?
    fn fini(&self, g: &GameState) -> bool {
        match &g.pending {
            None => true,
            Some(d) => {
                g.outcome.is_some()
                    || g.turn > self.tour_fin
                    || (g.turn == self.tour_fin
                        && matches!(d.kind, DecisionKind::Arsenal | DecisionKind::PitchOrder))
            }
        }
    }

    /// Ce noeud est-il un noeud « ou » (il suffit d'une option) ?
    fn ou(&self, d: &Decision) -> bool {
        d.player == self.moi || self.mode == Mode::Cooperatif
    }

    /// Verdict depuis `g` (position quelconque du tour).
    pub fn verdict(&mut self, g: GameState) -> Verdict {
        match self.explorer(g, None, None, false) {
            Some(true) => Verdict::Gagne,
            Some(false) => Verdict::Pas,
            None => Verdict::Inconnu,
        }
    }

    /// `Some(true)` : gagné ; `Some(false)` : pas gagné ; `None` : budget
    /// épuisé. `pitch` : le paiement en cours (numéro, clés pitchées) ;
    /// `bloc` : la dernière clé déclarée en défense dans la déclaration en
    /// cours ; `filtre_fait` : le filtre de mon dernier tour est passé.
    fn explorer(
        &mut self,
        mut g: GameState,
        pitch: Option<(u64, Vec<u64>, bool)>,
        bloc: Option<u64>,
        filtre_fait: bool,
    ) -> Option<bool> {
        // Décisions à une seule option ; ordre du pitch avant le dernier
        // tour : B1.
        while !self.fini(&g) {
            let d = g.pending.as_ref().expect("décision");
            if d.options.len() == 1 {
                let _ = g.apply(0);
            } else if d.kind == DecisionKind::PitchOrder {
                let d = d.clone();
                let i = self.b1.choose(&g, &d);
                let _ = g.apply(i);
            } else {
                break;
            }
        }
        let fini = self.fini(&g);
        let en_pitch = !fini
            && g.pending
                .as_ref()
                .is_some_and(|d| d.kind == DecisionKind::Pitch);
        // Fin d'un paiement : ensemble de cartes pitchées déjà essayé ? Son
        // verdict est déjà compté chez le payeur : valeur neutre.
        let pitch = match pitch {
            Some((n, mut cles, ou)) if !en_pitch => {
                cles.sort_unstable();
                if !self.pitchs_vus.insert((n, cles)) {
                    return Some(!ou);
                }
                None
            }
            p => p,
        };
        if fini {
            return Some(matches!(g.outcome, Some(Outcome::Winner(p)) if p == self.moi));
        }
        let d = g.pending.clone().expect("décision");
        // Début de mon dernier tour : si même un adversaire coopératif
        // survit, cette branche est perdue.
        let mut filtre_fait = filtre_fait;
        if !filtre_fait
            && self.mode == Mode::Adverse
            && self.tour_fin > self.tour0
            && g.turn == self.tour_fin
            && d.player == self.moi
        {
            filtre_fait = true;
            let mut f = Preuve::new(&g, self.moi, Mode::Cooperatif, self.filtre, self.b1);
            let v = f.verdict(g.clone());
            self.noeuds += f.noeuds;
            self.reste = self.reste.saturating_sub(f.noeuds);
            if v == Verdict::Pas {
                return Some(false);
            }
        }
        let ou = self.ou(&d);
        // Ordre : le choix de B1 d'abord (bonne défense pour l'adversaire,
        // ligne naturelle pour moi : coupe vite).
        // Pendant son propre tour, l'adversaire essaie d'abord de passer
        // (garder ses cartes pour bloquer réfute souvent la preuve).
        let premier = if !ou && g.turn_player != self.moi {
            d.index_of(Choice::Pass)
                .unwrap_or_else(|| self.b1.choose(&g, &d))
        } else {
            self.b1.choose(&g, &d)
        };
        let mut options: Vec<(u64, usize)> = Vec::with_capacity(d.options.len());
        for i in std::iter::once(premier).chain(0..d.options.len()) {
            let c = d.options[i];
            let k = cle(&g, &d, c);
            if options.iter().any(|&(x, _)| x == k) {
                continue;
            }
            // Défense : ensembles de défenseurs dans l'ordre croissant des
            // clés (exemplaires identiques : même clé, permis).
            if d.kind == DecisionKind::Defend
                && matches!(c, Choice::Defend(_))
                && bloc.is_some_and(|b| k < b)
            {
                continue;
            }
            options.push((k, i));
        }
        let pitch = match pitch {
            Some(p) => Some(p),
            None if en_pitch => {
                self.paiements += 1;
                Some((self.paiements, Vec::new(), ou))
            }
            None => None,
        };
        let mut inconnu = false;
        for (k, i) in options {
            if self.reste == 0 {
                return None;
            }
            self.reste -= 1;
            self.noeuds += 1;
            let mut suite = g.clone();
            let _ = suite.apply(i);
            let p = pitch.clone().map(|(n, mut cles, o)| {
                cles.push(k);
                (n, cles, o)
            });
            let b = match d.options[i] {
                Choice::Defend(_) if d.kind == DecisionKind::Defend => Some(k),
                _ => None,
            };
            match self.explorer(suite, p, b, filtre_fait) {
                Some(v) if v == ou => return Some(v),
                Some(_) => {}
                None => inconnu = true,
            }
        }
        if inconnu {
            None
        } else {
            Some(!ou)
        }
    }
}

/// Une carte cachée de l'adversaire « sans capacité pendant mon tour » :
/// ni instant, ni réaction de défense, aucun déclenchement (« when this
/// defends… »), aucune capacité activée, aucun effet sur sa propre
/// défense, aucun remplacement, aucune prévention (arcane barrier, ward,
/// spellvoid), pas de carte double ou retournable. Pendant mon tour, elle
/// ne sert qu'à bloquer ou à pitcher : seules ses valeurs imprimées
/// comptent (idée d'Antoine, 06/12).
pub fn carte_simple(g: &GameState, c: CardId) -> bool {
    carte_simple_pour(g, c, false)
}

/// Comme [`carte_simple`] ; `son_tour` : la carte doit aussi être sans
/// effet quand l'adversaire la **joue** pendant son tour (aucune capacité
/// de résolution, mode, cible, coût additionnel ou variable, condition) :
/// seules ses valeurs imprimées comptent (attaque, coût, mots-clés…).
pub fn carte_simple_pour(g: &GameState, c: CardId, son_tour: bool) -> bool {
    let d = g.db.get(c);
    if son_tour
        && !(d.resolve.is_empty()
            && d.modes.is_empty()
            && d.targets.is_empty()
            && d.additional_cost.is_none()
            && d.effect_cost.is_empty()
            && d.play_condition.is_none()
            && d.cost_mod.is_none()
            && d.attack_mod.is_none()
            && d.aura.is_none()
            && !d.x_cost
            && !d.arcane_damage)
    {
        return false;
    }
    !d.types.has(Types::INSTANT)
        && !d.types.has(Types::DEFENSE_REACTION)
        && d.triggers.is_empty()
        && d.granted.is_empty()
        && d.activated.is_empty()
        && d.self_mod.is_none()
        && d.replacements.is_empty()
        && d.arcane_barrier == 0
        && d.ward == 0
        && d.spellvoid == 0
        && d.flip.is_none()
        && d.split.is_none()
}

/// Le profil d'une carte simple : toutes ses valeurs imprimées (couleur,
/// pitch, coût, attaque, défense, types, sous-types, mots-clés…), sans le
/// nom ni le texte. Deux cartes simples de même profil sont
/// interchangeables pendant mon tour (sauf carte qui citerait un nom).
fn profil(g: &GameState, c: CardId) -> String {
    let d = g.db.get(c);
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}",
        d.color,
        d.pitch,
        d.cost,
        d.power,
        d.defense,
        d.types,
        d.subtypes,
        d.supertypes,
        d.keywords,
        d.traits
    )
}

/// Toutes les mains (et cartes d'arsenal face cachée) que l'adversaire de
/// `moi` peut avoir, **à profil près** : chaque carte à capacité est
/// distinguée, les cartes simples sont regroupées par profil. Chaque
/// entrée : les cartes de la main (une carte représentant chaque profil),
/// puis celle de l'arsenal s'il y en a une. `None` si plus de `plafond`
/// mains.
pub fn mains_par_profil(g: &GameState, moi: PlayerId, plafond: usize) -> Option<Vec<Vec<CardId>>> {
    mains_par_profil_pour(g, moi, plafond, false)
}

/// Comme [`mains_par_profil`] ; `son_tour` : profils stricts
/// ([`carte_simple_pour`]), pour une recherche qui traverse le tour
/// adverse.
pub fn mains_par_profil_pour(
    g: &GameState,
    moi: PlayerId,
    plafond: usize,
    son_tour: bool,
) -> Option<Vec<Vec<CardId>>> {
    let adv = moi.opponent();
    let main = g.player(adv).hand.len();
    let arsenal = g.player(adv).arsenal.is_some_and(|a| g.obj(a).face_down);
    let possibles = crate::determinisation::cartes_possibles(g, moi);
    // Groupes : (carte représentante, exemplaires, carte simple).
    let mut groupes: Vec<(CardId, usize, bool, String)> = Vec::new();
    for c in possibles {
        let simple = carte_simple_pour(g, c, son_tour);
        let cle = if simple {
            profil(g, c)
        } else {
            format!("#{}", c.0)
        };
        match groupes.iter_mut().find(|x| x.3 == cle) {
            Some(x) => x.1 += 1,
            None => groupes.push((c, 1, simple, cle)),
        }
    }
    // Les mains les plus dangereuses d'abord : cartes à capacité, puis
    // grosse défense (les preuves fausses tombent plus vite).
    groupes.sort_by_key(|x| {
        (
            x.2,
            std::cmp::Reverse(g.db.get(x.0).defense.unwrap_or(0)),
            x.3.clone(),
        )
    });
    let mut mains: Vec<Vec<CardId>> = Vec::new();
    if !enumerer(&groupes, 0, main, &mut Vec::new(), &mut mains, plafond) {
        return None;
    }
    if !arsenal {
        return Some(mains);
    }
    // Arsenal face cachée : seule une carte à capacité (réaction de
    // défense, instant) peut y servir pendant mon tour ; une carte simple
    // quelconque représente les autres.
    let mut avec_arsenal = Vec::new();
    for m in mains {
        let mut une_simple = false;
        for x in &groupes {
            let pris = m.iter().filter(|&&c| c == x.0).count();
            if pris >= x.1 || (x.2 && une_simple) {
                continue;
            }
            une_simple |= x.2;
            let mut v = m.clone();
            v.push(x.0);
            avec_arsenal.push(v);
            if avec_arsenal.len() > plafond {
                return None;
            }
        }
    }
    Some(avec_arsenal)
}

/// Énumère les multi-ensembles de `reste` cartes pris dans `groupes[k..]`.
fn enumerer(
    groupes: &[(CardId, usize, bool, String)],
    k: usize,
    reste: usize,
    main: &mut Vec<CardId>,
    sortie: &mut Vec<Vec<CardId>>,
    plafond: usize,
) -> bool {
    if reste == 0 {
        sortie.push(main.clone());
        return sortie.len() <= plafond;
    }
    if k == groupes.len() {
        return true;
    }
    let max = groupes[k].1.min(reste);
    for n in (0..=max).rev() {
        for _ in 0..n {
            main.push(groupes[k].0);
        }
        let ok = enumerer(groupes, k + 1, reste - n, main, sortie, plafond);
        for _ in 0..n {
            main.pop();
        }
        if !ok {
            return false;
        }
    }
    true
}

/// Un monde imaginé (deck, hasard) où l'adversaire a la main `cartes`
/// (puis la carte de son arsenal face cachée, s'il y en a une).
fn monde_avec_main(
    state: &GameState,
    moi: PlayerId,
    cartes: &[CardId],
    rng: &mut Rng,
) -> GameState {
    let mut m = determiniser(state, moi, rng);
    let adv = moi.opponent();
    let mut objets: Vec<ObjectId> = m.player(adv).hand.clone();
    if let Some(a) = m.player(adv).arsenal.filter(|&a| m.obj(a).face_down) {
        objets.push(a);
    }
    for (&o, &c) in objets.iter().zip(cartes) {
        if m.obj(o).card != c {
            m.set_card(o, c);
        }
    }
    m
}

/// La position `state` (à `moi` de décider) est-elle une victoire forcée
/// avant la fin du `tours`-ième tour après celui-ci (0 : ce tour), dans
/// tous les mondes ? Mondes : toutes les mains adverses à profil près si
/// elles sont au plus `plafond`, complétées jusqu'à `mondes` mondes (ordre
/// des decks et hasard tirés au hasard) ; sinon `mondes` mondes au hasard.
/// Renvoie le verdict, les noeuds explorés et `true` si toutes les mains
/// adverses ont été essayées.
pub fn victoire_forcee(
    state: &GameState,
    moi: PlayerId,
    tours: u32,
    reglages: &ReglagesExact,
    rng: &mut Rng,
    b1: &mut HeuristicAgent,
) -> (Verdict, u64, bool) {
    let mut noeuds = 0;
    // Filtre coopératif dans un monde (ce tour seulement : sur deux tours,
    // un adversaire coopératif meurt presque toujours, le filtre ne coupe
    // rien ; il est refait au début de mon dernier tour, dans la preuve).
    let m0 = determiniser(state, moi, rng);
    let mut f = Preuve::new(&m0, moi, Mode::Cooperatif, reglages.filtre, b1)
        .sur_plusieurs_tours(tours, reglages.filtre);
    let v = if tours == 0 {
        f.verdict(m0.clone())
    } else {
        Verdict::Gagne
    };
    noeuds += f.noeuds;
    if v != Verdict::Gagne {
        return (v.min_pas(), noeuds, false);
    }
    let mains = if reglages.plafond > 0 {
        mains_par_profil_pour(state, moi, reglages.plafond as usize, tours > 0)
    } else {
        None
    };
    let exhaustif = mains.is_some();
    let n = match &mains {
        Some(m) => m.len().max(reglages.mondes as usize),
        None => reglages.mondes.max(1) as usize,
    };
    let mut inconnu = false;
    for k in 0..n {
        let monde = match &mains {
            Some(m) => monde_avec_main(state, moi, &m[k % m.len()], rng),
            None => determiniser(state, moi, rng),
        };
        let mut p = Preuve::new(&monde, moi, Mode::Adverse, reglages.budget, b1)
            .sur_plusieurs_tours(tours, reglages.filtre);
        let v = p.verdict(monde.clone());
        noeuds += p.noeuds;
        match v {
            Verdict::Gagne => {}
            Verdict::Pas => return (Verdict::Pas, noeuds, exhaustif),
            Verdict::Inconnu => {
                inconnu = true;
                break;
            }
        }
    }
    let v = if inconnu {
        Verdict::Inconnu
    } else {
        Verdict::Gagne
    };
    (v, noeuds, exhaustif)
}

impl Verdict {
    /// Le verdict du filtre coopératif, vu comme verdict de la preuve :
    /// « pas » si le filtre ne trouve rien (complet), « inconnu » s'il bute
    /// sur le budget.
    fn min_pas(self) -> Verdict {
        match self {
            Verdict::Inconnu => Verdict::Inconnu,
            _ => Verdict::Pas,
        }
    }
}

/// L'option `k` (clé) de la décision en attente dans `monde` est-elle une
/// victoire certaine ce tour ? `None` : option absente de ce monde.
fn prouver_option(
    monde: &GameState,
    moi: PlayerId,
    k: u64,
    budget: u64,
    b1: &mut HeuristicAgent,
    noeuds: &mut u64,
) -> Option<Verdict> {
    let d = monde.pending.as_ref().expect("décision");
    let i = d.options.iter().position(|&c| cle(monde, d, c) == k)?;
    let mut suite = monde.clone();
    let _ = suite.apply(i);
    let mut p = Preuve::new(monde, moi, Mode::Adverse, budget, b1);
    let v = p.verdict(suite);
    *noeuds += p.noeuds;
    Some(v)
}

/// Statistiques du solveur (pour les mesures).
#[derive(Clone, Copy, Debug, Default)]
pub struct StatsExact {
    /// Décisions examinées (pendant mon tour).
    pub decisions: u64,
    /// Décisions où le filtre coopératif a trouvé un létal possible.
    pub filtre_passe: u64,
    /// Décisions jouées par le solveur (létal prouvé).
    pub prouvees: u64,
    /// Parmi elles, celles où B3 aurait joué une autre option.
    pub differentes_de_b3: u64,
    /// Noeuds explorés au total.
    pub noeuds: u64,
    /// Décisions (filtre passé, rien de prouvé) où une preuve a buté sur
    /// le budget.
    pub budget_atteint: u64,
    /// Preuves trouvées en essayant toutes les mains adverses (à profil
    /// près), et mondes vérifiés pour l'ensemble des preuves.
    pub exhaustives: u64,
    pub mondes_prouves: u64,
    /// Temps passé dans le solveur (secondes).
    pub secondes: f64,
}

/// Le bot : le solveur pendant mon tour, `interne` (B3 en principe) pour le
/// reste et quand rien n'est prouvé.
pub struct ExactAgent {
    pub reglages: ReglagesExact,
    interne: Box<dyn Agent + Send>,
    b1: HeuristicAgent,
    rng: Rng,
    pub stats: StatsExact,
    /// Demander aussi le choix de `interne` quand le solveur joue (pour
    /// compter les décisions où il aurait joué autrement ; coûteux).
    pub comparer: bool,
    /// Les tours où une décision a été prouvée gagnante (pour vérifier,
    /// après la partie, que la victoire est bien venue ce tour-là).
    pub tours_prouves: Vec<u32>,
    nom: String,
}

impl ExactAgent {
    pub fn new(graine: u64, reglages: ReglagesExact, interne: Box<dyn Agent + Send>) -> Self {
        let nom = format!("exact+{}", interne.name());
        ExactAgent {
            reglages,
            interne,
            b1: HeuristicAgent::new(),
            rng: Rng::new(graine ^ 0x5DEE_CE66_D1CE_4E5B),
            stats: StatsExact::default(),
            comparer: false,
            tours_prouves: Vec::new(),
            nom,
        }
    }

    /// L'index d'une option prouvée gagnante (dans tous les mondes), si le
    /// solveur en trouve une.
    pub fn chercher(&mut self, state: &GameState, decision: &Decision) -> Option<usize> {
        let moi = decision.player;
        let cles = crate::plan_tour::options_du_plan(state, decision);
        // Filtre coopératif dans un monde.
        let monde0 = determiniser(state, moi, &mut self.rng);
        let mut p = Preuve::new(
            &monde0,
            moi,
            Mode::Cooperatif,
            self.reglages.filtre,
            &mut self.b1,
        );
        let v = p.verdict(monde0.clone());
        self.stats.noeuds += p.noeuds;
        if v != Verdict::Gagne {
            return None;
        }
        self.stats.filtre_passe += 1;
        // Les mondes : toutes les mains adverses à profil près si elles ne
        // sont pas trop nombreuses, sinon des mondes tirés au hasard.
        let mains = if self.reglages.plafond > 0 {
            mains_par_profil(state, moi, self.reglages.plafond as usize)
        } else {
            None
        };
        let exhaustif = mains.is_some();
        let mondes: Vec<GameState> = match mains {
            Some(mains) => mains
                .iter()
                .map(|m| monde_avec_main(state, moi, m, &mut self.rng))
                .collect(),
            None => {
                let mut v = vec![monde0];
                for _ in 1..self.reglages.mondes.max(1) {
                    v.push(determiniser(state, moi, &mut self.rng));
                }
                v
            }
        };
        // Chaque option, prouvée monde par monde (arrêt au premier échec ;
        // le monde qui a fait tomber l'option précédente est essayé en
        // premier).
        let mut budget_atteint = false;
        let mut pire = 0usize;
        'options: for &(k, i) in &cles {
            for n in 0..mondes.len() {
                let w = (pire + n) % mondes.len();
                let v = prouver_option(
                    &mondes[w],
                    moi,
                    k,
                    self.reglages.budget,
                    &mut self.b1,
                    &mut self.stats.noeuds,
                );
                if v != Some(Verdict::Gagne) {
                    budget_atteint |= v == Some(Verdict::Inconnu);
                    pire = w;
                    continue 'options;
                }
            }
            self.stats.mondes_prouves += mondes.len() as u64;
            self.stats.exhaustives += exhaustif as u64;
            return Some(i);
        }
        self.stats.budget_atteint += budget_atteint as u64;
        None
    }
}

impl Agent for ExactAgent {
    fn name(&self) -> &str {
        &self.nom
    }

    fn choose(&mut self, state: &GameState, decision: &Decision) -> usize {
        if decision.options.len() <= 1 {
            return 0;
        }
        if !decision_du_tour(state, decision) || decision.kind == DecisionKind::Arsenal {
            return self.interne.choose(state, decision);
        }
        self.stats.decisions += 1;
        let t = std::time::Instant::now();
        let trouve = self.chercher(state, decision);
        self.stats.secondes += t.elapsed().as_secs_f64();
        match trouve {
            Some(i) => {
                self.stats.prouvees += 1;
                if self.tours_prouves.last() != Some(&state.turn) {
                    self.tours_prouves.push(state.turn);
                }
                if self.comparer {
                    let j = self.interne.choose(state, decision);
                    if cle(state, decision, decision.options[j])
                        != cle(state, decision, decision.options[i])
                    {
                        self.stats.differentes_de_b3 += 1;
                    }
                }
                i
            }
            None => self.interne.choose(state, decision),
        }
    }

    fn suivi(&self) -> Option<std::sync::Arc<crate::reflechi::Suivi>> {
        self.interne.suivi()
    }
}
