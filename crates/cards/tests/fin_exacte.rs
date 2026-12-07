//! Tests du solveur de fin de partie (`fab_ai::fin_exacte`) : létal
//! garanti contre toute défense.

mod commun;
use commun::*;
use fab_ai::fin_exacte::{
    carte_simple, carte_simple_pour, mains_par_profil, victoire_forcee, ExactAgent, Mode, Preuve,
    ReglagesExact, Verdict,
};
use fab_ai::{creer_agent, Agent, HeuristicAgent};
use fab_engine::Rng;
use fab_engine::{Choice, Decision, DecisionKind, GameState};

/// P0 : une attaque sans go again (Frappe, 4), une attaque avec go again
/// (Assaut, 3), deux cartes bleues pour payer. P1 garde `blocs` Rempart
/// (défense 4) en main et a `vie` points de vie.
fn position(vie: i32, blocs: usize) -> Partie {
    let mut t = partie(
        &[
            ("Essai Frappe", R),
            ("Essai Assaut", R),
            ("Essai Rempart", B),
            ("Essai Rempart", B),
        ],
        RIEN,
        &[
            ("Essai Rempart", B),
            ("Essai Rempart", B),
            ("Essai Rempart", B),
            ("Essai Rempart", B),
        ],
        RIEN,
        &[],
        &[],
    );
    let jeter: Vec<_> = t.g.player(P1).hand[blocs..].to_vec();
    for o in jeter {
        t.g.discard(o);
    }
    t.g.player_mut(P1).life = vie;
    assert_eq!(t.g.player(P1).hand.len(), blocs);
    assert_eq!(t.kind(), DecisionKind::Priority);
    t
}

fn verdict(t: &Partie, mode: Mode, budget: u64) -> Verdict {
    let mut b1 = HeuristicAgent::new();
    Preuve::new(&t.g, P0, mode, budget, &mut b1).verdict(t.g.clone())
}

#[test]
fn sans_carte_en_main_l_adversaire_a_sept_pv_meurt_a_coup_sur() {
    // Assaut (3, go again) puis Frappe (4) : 7 dégâts, rien pour bloquer.
    assert_eq!(
        verdict(&position(7, 0), Mode::Adverse, 100_000),
        Verdict::Gagne
    );
}

#[test]
fn a_huit_pv_il_n_y_a_pas_de_letal() {
    assert_eq!(
        verdict(&position(8, 0), Mode::Adverse, 100_000),
        Verdict::Pas
    );
    assert_eq!(
        verdict(&position(8, 0), Mode::Cooperatif, 100_000),
        Verdict::Pas
    );
}

#[test]
fn un_bloqueur_en_main_empeche_le_letal_mais_pas_en_cooperatif() {
    // Le Rempart (défense 4) bloque une des deux attaques : 7 dégâts
    // impossibles contre une bonne défense…
    let t = position(7, 1);
    assert_eq!(verdict(&t, Mode::Adverse, 100_000), Verdict::Pas);
    // … mais possibles si l'adversaire ne bloque pas (borne du filtre).
    assert_eq!(verdict(&t, Mode::Cooperatif, 100_000), Verdict::Gagne);
}

#[test]
fn le_letal_tient_quelle_que_soit_l_attaque_bloquee() {
    // 3 PV : bloquer l'Assaut laisse passer la Frappe (4), bloquer la
    // Frappe laisse passer l'Assaut (3). Toutes les défenses perdent.
    assert_eq!(
        verdict(&position(3, 1), Mode::Adverse, 100_000),
        Verdict::Gagne
    );
    // Deux bloqueurs : les deux attaques sont bloquées.
    assert_eq!(
        verdict(&position(3, 2), Mode::Adverse, 100_000),
        Verdict::Pas
    );
}

#[test]
fn la_preuve_s_arrete_au_budget() {
    assert_eq!(verdict(&position(7, 0), Mode::Adverse, 1), Verdict::Inconnu);
}

#[test]
fn le_bot_exact_joue_l_attaque_avec_go_again_pour_le_letal() {
    let t = position(7, 0);
    let assaut = t.en_main(P0, "Essai Assaut", R);
    let d = t.g.pending_decision().unwrap().clone();
    let mut bot = ExactAgent::new(1, ReglagesExact::default(), Box::new(B1Envoi));
    let i = bot.choose(&t.g, &d);
    assert_eq!(d.options[i], Choice::Play(assaut));
    assert_eq!(bot.stats.prouvees, 1);
}

/// B1, envoyable entre threads, pour les tests.
struct B1Envoi;

impl Agent for B1Envoi {
    fn name(&self) -> &str {
        "b1"
    }
    fn choose(&mut self, g: &GameState, d: &Decision) -> usize {
        HeuristicAgent::new().choose(g, d)
    }
}

#[test]
fn sans_letal_prouve_le_bot_exact_laisse_choisir_l_autre_bot() {
    struct TemoinEnvoi(std::sync::Arc<std::sync::atomic::AtomicU32>);
    impl Agent for TemoinEnvoi {
        fn name(&self) -> &str {
            "témoin"
        }
        fn choose(&mut self, _g: &GameState, d: &Decision) -> usize {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            d.index_of(Choice::Pass).unwrap_or(0)
        }
    }
    let appels = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
    let t = position(7, 1);
    let d = t.g.pending_decision().unwrap().clone();
    let mut bot = ExactAgent::new(
        1,
        ReglagesExact::default(),
        Box::new(TemoinEnvoi(appels.clone())),
    );
    let i = bot.choose(&t.g, &d);
    assert_eq!(d.options[i], Choice::Pass);
    assert_eq!(appels.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(bot.stats.prouvees, 0);
    assert_eq!(bot.stats.filtre_passe, 1);
}

#[test]
fn le_bot_exact_gagne_le_tour_contre_b1() {
    let mut t = position(3, 1);
    let mut bot = creer_agent("exact+b1", 1).unwrap();
    let mut b1 = HeuristicAgent::new();
    while t.g.outcome.is_none() && t.g.turn == 1 {
        let d = t.g.pending_decision().unwrap().clone();
        let i = if d.player == P0 {
            bot.choose(&t.g, &d)
        } else {
            b1.choose(&t.g, &d)
        };
        t.g.apply(i).unwrap();
    }
    assert!(matches!(t.g.outcome, Some(fab_engine::Outcome::Winner(p)) if p == P0));
}

#[test]
fn le_solveur_ne_change_pas_la_partie() {
    let t = position(7, 0);
    let avant = format!("{:?}", t.g.pending_decision());
    let _ = verdict(&t, Mode::Adverse, 100_000);
    let d = t.g.pending_decision().unwrap().clone();
    let mut bot = creer_agent("exact+b1", 1).unwrap();
    let _ = bot.choose(&t.g, &d);
    assert_eq!(format!("{:?}", t.g.pending_decision()), avant);
    assert_eq!(t.vie(P1), 7);
}

#[test]
fn les_noms_du_bot_exact_sont_reconnus() {
    assert!(creer_agent("exact", 1).is_some());
    assert!(creer_agent("exact-m8n5000f1000", 1).is_some());
    assert!(creer_agent("exact+b1", 1).is_some());
    assert!(creer_agent("exact-m4+b3-30", 1).is_some());
    assert!(creer_agent("exact-x3", 1).is_none());
    assert!(creer_agent("exactb3", 1).is_none());
}

/// Vraie position (épreuve A, graine 1000014, tour 33) : Hala avec Zenith
/// Blade et une seule carte bleue en main, l'adversaire à 3 PV sans carte.
/// B3 aiguisait l'épée (3 ressources) et ne pouvait plus payer l'attaque.
#[test]
fn hala_attaque_avec_zenith_blade_pour_le_letal_garanti() {
    let mut t = partie_vraie(
        ["Hala", "Hala"],
        &[("Display of Craftsmanship", B)],
        &[],
        &[],
        &[],
        &["Zenith Blade"],
        &["Zenith Blade"],
    );
    let jeter: Vec<_> = t.g.player(P0).hand[1..]
        .iter()
        .copied()
        .chain(t.g.player(P1).hand.iter().copied())
        .collect();
    for o in jeter {
        t.g.discard(o);
    }
    t.g.player_mut(P1).life = 3;
    let zenith = t.equipement(P0, "Zenith Blade");
    let d = t.g.pending_decision().unwrap().clone();
    let mut bot = ExactAgent::new(1, ReglagesExact::default(), Box::new(B1Envoi));
    let i = bot.choose(&t.g, &d);
    assert!(
        matches!(d.options[i], Choice::Activate(o, _) if o == zenith),
        "choix : {:?}",
        d.options[i]
    );
    assert_eq!(bot.stats.prouvees, 1);
}

/// P1, à `vie` PV, garde une carte cachée : un Essai Assaut (défense 2).
/// Son deck : `reste`, puis le remplissage du harnais (Essai Rempart,
/// défense 4). P0 : Assaut (3, go again) puis Frappe (4).
fn main_cachee(reste: (&str, Option<fab_engine::card::Color>), vie: i32) -> Partie {
    let mut t = partie(
        &[
            ("Essai Frappe", R),
            ("Essai Assaut", R),
            ("Essai Rempart", B),
            ("Essai Rempart", B),
        ],
        RIEN,
        &[
            ("Essai Assaut", R),
            ("Essai Assaut", R),
            ("Essai Assaut", R),
            ("Essai Assaut", R),
        ],
        &[reste],
        &[],
        &[],
    );
    let jeter: Vec<_> = t.g.player(P1).hand[1..].to_vec();
    for o in jeter {
        t.g.discard(o);
    }
    t.g.player_mut(P1).life = vie;
    t
}

#[test]
fn une_reaction_de_defense_n_est_pas_une_carte_simple() {
    let t = position(7, 0);
    let rempart = t.g.db.find("Essai Rempart", B).unwrap();
    let parade = t.g.db.find("Essai Parade", R).unwrap();
    assert!(carte_simple(&t.g, rempart));
    assert!(!carte_simple(&t.g, parade));
}

#[test]
fn les_mains_possibles_sont_toutes_essayees() {
    // À 4 PV, la vraie main (un Assaut, défense 2) perd : bloquer l'une
    // des attaques laisse passer au moins 5. Mais la carte cachée peut
    // aussi être la Parade (réaction de défense 4) ou un Rempart
    // (défense 4), qui bloquent la Frappe : l'adversaire survit à 3.
    let t = main_cachee(("Essai Parade", R), 4);
    let mains = mains_par_profil(&t.g, P0, 300).unwrap();
    let parade = t.g.db.find("Essai Parade", R).unwrap();
    assert_eq!(mains.len(), 3);
    assert!(mains.contains(&vec![parade]));
    let d = t.g.pending_decision().unwrap().clone();
    let mut bot = ExactAgent::new(1, ReglagesExact::default(), Box::new(B1Envoi));
    let _ = bot.choose(&t.g, &d);
    assert_eq!(bot.stats.prouvees, 0);
    // À 3 PV, un Assaut ou un Rempart en main : toutes les mains perdent.
    let t = main_cachee(("Essai Assaut", R), 3);
    assert_eq!(mains_par_profil(&t.g, P0, 300).unwrap().len(), 2);
    let d = t.g.pending_decision().unwrap().clone();
    let mut bot = ExactAgent::new(1, ReglagesExact::default(), Box::new(B1Envoi));
    let _ = bot.choose(&t.g, &d);
    assert_eq!(bot.stats.prouvees, 1);
    assert_eq!(bot.stats.exhaustives, 1);
}

#[test]
fn trop_de_mains_possibles_rend_none() {
    let t = main_cachee(("Essai Parade", R), 4);
    assert!(mains_par_profil(&t.g, P0, 1).is_none());
}

#[test]
fn victoire_forcee_ce_tour_et_sur_deux_tours() {
    let mut b1 = HeuristicAgent::new();
    let mut rng = Rng::new(3);
    let r = ReglagesExact::default();
    // 7 PV sans carte : létal ce tour, donc aussi « avant la fin de mon
    // tour suivant ».
    let t = position(7, 0);
    assert_eq!(
        victoire_forcee(&t.g, P0, 0, &r, &mut rng, &mut b1).0,
        Verdict::Gagne
    );
    assert_eq!(
        victoire_forcee(&t.g, P0, 2, &r, &mut rng, &mut b1).0,
        Verdict::Gagne
    );
    // 8 PV : pas de létal ce tour.
    let t = position(8, 0);
    assert_eq!(
        victoire_forcee(&t.g, P0, 0, &r, &mut rng, &mut b1).0,
        Verdict::Pas
    );
}

#[test]
fn sur_deux_tours_la_recherche_traverse_le_tour_adverse_jusqu_au_bout() {
    // À 8 PV sans carte, P0 fait au plus 7 ce tour, et son deck ne contient
    // que des Rempart (blocs) : même un adversaire coopératif survit à
    // deux tours. La recherche doit le montrer complètement (« pas »,
    // pas « budget atteint »), en traversant le tour de P1.
    let t = position(8, 0);
    let mut b1 = HeuristicAgent::new();
    let mut p =
        Preuve::new(&t.g, P0, Mode::Cooperatif, 2_000_000, &mut b1).sur_plusieurs_tours(2, 5_000);
    assert_eq!(p.verdict(t.g.clone()), Verdict::Pas);
    // Plus de noeuds que pour ce tour seul.
    let mut b1 = HeuristicAgent::new();
    let mut q = Preuve::new(&t.g, P0, Mode::Cooperatif, 2_000_000, &mut b1);
    assert_eq!(q.verdict(t.g.clone()), Verdict::Pas);
    assert!(p.noeuds > q.noeuds);
}

#[test]
fn sur_son_tour_une_attaque_a_effet_n_est_pas_simple() {
    let t = position(7, 0);
    let rempart = t.g.db.find("Essai Rempart", B).unwrap();
    assert!(carte_simple_pour(&t.g, rempart, true));
    // Une carte avec une capacité de résolution compte sur son tour.
    let etincelle = t.g.db.find("Essai Étincelle", R).unwrap();
    assert!(!carte_simple_pour(&t.g, etincelle, true));
}
