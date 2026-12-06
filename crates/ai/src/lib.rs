//! # fab-ai — les bots
//!
//! Tous les joueurs (bots et humain) implémentent [`Agent`] : ils reçoivent
//! l'état et la décision en attente, et renvoient l'index de l'option choisie.
//!
//! Paliers prévus :
//! - B0 [`RandomAgent`] : aléatoire, sert de référence et de testeur de règles ;
//! - B1 [`HeuristicAgent`] : heuristique simple, sans recherche ;
//! - B2 [`IsmctsAgent`] : recherche ISMCTS (mondes imaginés + parties simulées par B1) ;
//! - B3 (même recherche que B2, [`b3`]) : estimation apprise par auto-jeu ;
//! - niveau réfléchi ([`reflechi`]) : la recherche de B3 sur tous les cœurs,
//!   jusqu'à quelques minutes par décision selon la complexité.

use fab_engine::{Decision, GameState, Rng};

pub mod b1;
pub mod b2;
pub mod b3;
pub mod defense;
pub mod determinisation;
pub mod elo;
pub mod fin_exacte;
pub mod imitation;
pub mod impasse;
pub mod mains_probables;
pub mod plan_tour;
pub mod reflechi;
pub mod side;
pub mod tour_exact;
pub mod vue;

pub use b1::HeuristicAgent;
pub use b2::IsmctsAgent;

/// Les bots disponibles, par leur nom court (`b0`, `b1`, `b2`). B2 accepte
/// aussi un nombre d'itérations par décision : `b2-1000`.
pub const BOTS: [&str; 4] = ["b0", "b1", "b2", "b3"];

/// Niveau proposé par défaut au joueur qui affronte le bot (appli, `fab-ui`) :
/// « B3 combiné », alias [`B3_COMBINE`]. Depuis le 2026-12-06 : 61,2 % contre
/// B3 sur 640 parties (+79 Elo, de +52 à +107), environ 4 fois plus de calcul.
/// `b3` reste l'ancien B3, témoin des tournois et des nuits.
pub const NIVEAU_PARTIE: &str = "b3c";

/// Réglages du « B3 combiné » (`b3c`) : calcul ×3 (1 000 itérations), racine
/// appariée (`x1`), parties simulées par l'imitateur de B3 (`i1`).
pub const B3_COMBINE: &str = "b3-1000x1i1";

/// Crée un bot à partir de son nom court ; `graine` règle son hasard.
///
/// Variantes de B2 (voir [`b2::ReglagesB2::depuis_nom`]) : `b2-1000`
/// (1000 itérations par décision), `b2-500ms` (une demi-seconde par
/// décision), `b2-200t4` (parties simulées arrêtées après 4 tours),
/// `b2-200a` (parties simulées par B0).
///
/// `b3c` : « B3 combiné » ([`B3_COMBINE`]), niveau par défaut en partie.
///
/// Niveau réfléchi (voir [`reflechi::ReglagesReflechi::depuis_nom`]) :
/// `reflechi` (2 minutes au plus par décision), `reflechi-30s`,
/// `reflechi-5m`. Il n'est pas dans [`BOTS`] : trop lent pour les tournois.
pub fn creer_agent(nom: &str, graine: u64) -> Option<Box<dyn Agent + Send>> {
    // « B3 combiné », le niveau des parties contre le joueur.
    if nom.eq_ignore_ascii_case(NIVEAU_PARTIE) {
        return creer_agent(B3_COMBINE, graine);
    }
    // Létal garanti joué devant un autre bot (B3 par défaut) : `exact`,
    // `exact-m16n20000`, `exact+b3-1000` (voir [`fin_exacte`]).
    if let Some(r) = nom.strip_prefix("exact") {
        let (r, interne) = match r.split_once('+') {
            Some((r, i)) => (r, i),
            None => (r, "b3"),
        };
        let r = match r.strip_prefix('-') {
            Some(t) => fin_exacte::ReglagesExact::depuis_nom(t)?,
            None if r.is_empty() => fin_exacte::ReglagesExact::default(),
            None => return None,
        };
        let interne = creer_agent(interne, graine)?;
        return Some(Box::new(fin_exacte::ExactAgent::new(graine, r, interne)));
    }
    // Politique qui imite B3 avec un autre fichier de poids : `bi@chemin`,
    // ou `b3-300i1@chemin` (parties simulées jouées par cette politique).
    let (nom, imitation) = match nom.split_once('@') {
        Some((n, f)) => (n, Some(imitation::ModeleImitation::depuis_fichier(f).ok()?)),
        None => (nom, None),
    };
    if nom.eq_ignore_ascii_case("bi") {
        let m = imitation.unwrap_or_else(imitation::ModeleImitation::par_defaut);
        return Some(Box::new(imitation::ImitationAgent::new(
            m,
            HeuristicAgent::new(),
        )));
    }
    // B3 avec un autre fichier de poids : `b3:chemin` ou `b3-300t2:chemin`.
    let (nom, fichier) = match nom.split_once(':') {
        Some((n, f)) => (n.to_lowercase(), Some(f)),
        None => (nom.to_lowercase(), None),
    };
    if let Some(r) = reflechi::ReglagesReflechi::depuis_nom(&nom) {
        if fichier.is_some() {
            return None;
        }
        return Some(Box::new(reflechi::ReflechiAgent::new(graine, r)));
    }
    // B3 qui planifie son tour : `plan`, ou `plan-m16n20000` (mondes, noeuds).
    if let Some(r) = nom.strip_prefix("plan") {
        let r = match r.strip_prefix('-') {
            Some(t) => plan_tour::ReglagesPlan::depuis_nom(t)?,
            None if r.is_empty() => plan_tour::ReglagesPlan::default(),
            None => return None,
        };
        let mut b3 = b2::ReglagesB2::b3();
        if let Some(f) = fichier {
            b3.modele = Some(b3::Modele::depuis_fichier(f).ok()?);
        }
        let b3 = IsmctsAgent::avec(graine, b3);
        return Some(Box::new(plan_tour::PlanAgent::new(graine, r, b3)));
    }
    let mut reglages = match nom.as_str() {
        "b0" => return Some(Box::new(RandomAgent::new(graine))),
        "b1" => return Some(Box::new(HeuristicAgent::new())),
        // Essai : B1 qui accumule les Runechants (plan de Florian).
        "b1u" => {
            let mut b1 = HeuristicAgent::new();
            b1.reglages.accumuler_runechants = true;
            return Some(Box::new(b1));
        }
        "b2" => b2::ReglagesB2::default(),
        "b3" => b2::ReglagesB2::b3(),
        _ => {
            if let Some(r) = nom.strip_prefix("b2-") {
                b2::ReglagesB2::depuis_nom(r)?
            } else {
                b2::ReglagesB2::b3_depuis_nom(nom.strip_prefix("b3-")?)?
            }
        }
    };
    if let Some(f) = fichier {
        reglages.modele = Some(b3::Modele::depuis_fichier(f).ok()?);
    }
    if let Some(m) = imitation {
        reglages.politique = b2::Politique::Apprise(m);
    }
    Some(Box::new(IsmctsAgent::avec(graine, reglages)))
}

/// Le nom désigne-t-il un bot connu ?
pub fn bot_connu(nom: &str) -> bool {
    creer_agent(nom, 0).is_some()
}

pub trait Agent {
    /// Nom affiché dans les classements Elo et les journaux.
    fn name(&self) -> &str;

    /// Renvoie l'index de l'option choisie dans `decision.options`.
    ///
    /// ⚠️ Un bot ne doit utiliser que l'information à laquelle son joueur a
    /// droit (pas la main adverse ni l'ordre du deck) : les bots heuristiques
    /// ne lisent `state` qu'à travers une [`vue::Vue`].
    fn choose(&mut self, state: &GameState, decision: &Decision) -> usize;

    /// Le suivi de la réflexion (jauge de la page, « Joue maintenant ») ;
    /// seul le niveau réfléchi en a un.
    fn suivi(&self) -> Option<std::sync::Arc<reflechi::Suivi>> {
        None
    }
}

/// B0 : choisit uniformément parmi les options légales.
pub struct RandomAgent {
    rng: Rng,
}

impl RandomAgent {
    pub fn new(seed: u64) -> Self {
        RandomAgent {
            rng: Rng::new(seed),
        }
    }
}

impl Agent for RandomAgent {
    fn name(&self) -> &str {
        "B0-aleatoire"
    }

    fn choose(&mut self, _state: &GameState, decision: &Decision) -> usize {
        self.rng.below(decision.options.len() as u32) as usize
    }
}

/// Joue une partie jusqu'au bout entre deux agents.
///
/// Si `check` est vrai, vérifie la cohérence de l'état après chaque décision
/// et renvoie une erreur au premier problème (utilisé par les tests massifs).
pub fn play_out(
    g: &mut GameState,
    agents: [&mut dyn Agent; 2],
    check: bool,
) -> Result<u32, String> {
    let [a0, a1] = agents;
    let mut decisions = 0u32;
    while let Some(d) = g.pending_decision() {
        let d = d.clone();
        let agent: &mut dyn Agent = if d.player.0 == 0 { &mut *a0 } else { &mut *a1 };
        let i = agent.choose(g, &d);
        g.apply(i).map_err(|e| format!("{e:?}"))?;
        decisions += 1;
        if check {
            let errs = g.check_invariants();
            if !errs.is_empty() {
                return Err(format!(
                    "après la décision {decisions} ({:?}) : {errs:?}",
                    d.options[i]
                ));
            }
        }
        if decisions > 200_000 {
            return Err("partie anormalement longue".into());
        }
    }
    Ok(decisions)
}

/// Un équipement qui n'apporterait rien en défendant : défense 0, et aucune
/// capacité qui pourrait en dépendre (déclencheur, modification de sa
/// propre défense, remplacement, capacité activée). Ex. : les Nullrune
/// (défense 0, « Arcane Barrier 1 », qui marche qu'ils défendent ou non).
/// Défendre avec reste légal, mais les bots ne l'envisagent pas.
pub fn equipement_sans_defense(g: &GameState, id: fab_engine::ObjectId) -> bool {
    let c = g.def(id);
    c.types.has(fab_engine::Types::EQUIPMENT)
        && g.defense(id) <= 0
        && c.triggers.is_empty()
        && c.granted.is_empty()
        && c.self_mod.is_none()
        && c.replacements.is_empty()
        && c.activated.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use fab_engine::{Choice, DecisionKind, PlayerId};

    #[test]
    fn le_bot_aleatoire_choisit_toujours_une_option_valide() {
        let db = std::sync::Arc::new(fab_engine::CardDb::new());
        let _ = db;
        let decision = Decision {
            player: PlayerId::P0,
            kind: DecisionKind::Priority,
            options: vec![Choice::Pass, Choice::Pass, Choice::Pass],
        };
        let mut bot = RandomAgent::new(9);
        for _ in 0..1000 {
            let i = bot.rng.below(decision.options.len() as u32) as usize;
            assert!(i < 3);
        }
    }

    #[test]
    fn le_niveau_de_partie_b3c_est_le_b3_combine() {
        assert!(bot_connu(NIVEAU_PARTIE));
        assert!(bot_connu("B3C"));
        assert!(bot_connu(B3_COMBINE));
        // L'ancien B3 reste disponible sous son nom, témoin des mesures.
        assert!(bot_connu("b3"));
    }
}
