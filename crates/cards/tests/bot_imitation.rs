//! Tests de la politique qui imite B3 (chantier 3, `fab_ai::imitation`).

mod commun;
use commun::*;
use fab_ai::b2::{Politique, ReglagesB2};
use fab_ai::imitation::{
    apprendre, code_carte, code_generique, ecrire_modele, index_type_decision, Exemple,
    ImitationAgent, ModeleImitation,
};
use fab_ai::{creer_agent, Agent, HeuristicAgent};
use fab_cards::{decks, real};
use fab_engine::{GameSetup, GameState, Loadout};
use std::sync::Arc;

fn partie_reelle(db: &Arc<fab_engine::CardDb>, a: usize, b: usize, graine: u64) -> GameState {
    let d: Vec<Loadout> = decks::noms()
        .iter()
        .map(|n| real::default_loadout_pool(db, &decks::charger_pool(db, n).unwrap()))
        .collect();
    let setup = GameSetup {
        players: [d[a].clone(), d[b].clone()],
        chooser: P0,
        seed: graine,
        shuffle: true,
        max_turns: 200,
    };
    GameState::new(db.clone(), setup).unwrap()
}

#[test]
fn une_politique_reduite_au_choix_de_b1_joue_exactement_comme_b1() {
    let db = Arc::new(real::build());
    // Fichier vide : chaque type de décision est joué comme B1.
    let m: &'static ModeleImitation =
        Box::leak(Box::new(ModeleImitation::lire("# vide\n").unwrap()));
    let mut bi = ImitationAgent::new(m, HeuristicAgent::new());
    let mut b1 = HeuristicAgent::new();
    for (a, b) in [(0, 1), (2, 5), (4, 7)] {
        let mut g = partie_reelle(&db, a, b, 7 + a as u64);
        let mut n = 0;
        while let Some(d) = g.pending_decision().cloned() {
            let i = bi.choose(&g, &d);
            assert_eq!(i, b1.choose(&g, &d), "décision {n} ({:?})", d.kind);
            g.apply(i).unwrap();
            n += 1;
            assert!(n < 20_000);
        }
    }
}

#[test]
fn le_fichier_de_la_politique_se_lit_et_connait_les_types_de_decision() {
    let m = ModeleImitation::par_defaut();
    assert!(m.poids.iter().any(|(k, _)| k == "priorité | choix de B1"));
    assert!(m.poids.iter().any(|(k, _)| k == "défense | choix de B1"));
    assert!(creer_agent("bi", 1).is_some());
}

#[test]
fn l_option_i1_fait_jouer_les_parties_simulees_par_la_politique() {
    let r = ReglagesB2::depuis_nom("300i1").expect("réglages");
    assert!(matches!(r.politique, Politique::Apprise(_)));
    let r = ReglagesB2::depuis_nom("300i0").expect("réglages");
    assert!(matches!(r.politique, Politique::Heuristique));
    assert!(creer_agent("b3-30i1", 1).is_some());
    // Une partie courte de B3 avec la politique tourne sans erreur.
    let db = Arc::new(real::build());
    let mut g = partie_reelle(&db, 0, 1, 3);
    let mut a = creer_agent("b3-10i1", 1).unwrap();
    let mut b = creer_agent("b1", 2).unwrap();
    let mut n = 0;
    while let Some(d) = g.pending_decision().cloned() {
        let i = if d.player == P0 {
            a.choose(&g, &d)
        } else {
            b.choose(&g, &d)
        };
        g.apply(i).unwrap();
        n += 1;
        if n > 300 {
            break;
        }
    }
}

#[test]
fn un_exemple_s_ecrit_et_se_relit_a_l_identique() {
    let db = Arc::new(real::build());
    let g = partie_reelle(&db, 1, 3, 5);
    let d = g.pending_decision().cloned().unwrap();
    let e = Exemple::nouveau(&g, &d, 0, d.options.len() - 1);
    let mut w = Vec::new();
    e.ecrire(&mut w);
    let mut r: &[u8] = &w;
    let f = Exemple::lire(&mut r).expect("relu");
    assert!(r.is_empty());
    assert_eq!(f.kind, e.kind);
    assert_eq!(f.choisi, e.choisi);
    assert_eq!(f.b1, e.b1);
    assert_eq!(f.caracs, e.caracs);
}

#[test]
fn l_apprentissage_retrouve_une_preference_et_le_fichier_la_rejoue() {
    // Le bot imité choisit toujours la dernière option, B1 la première :
    // une fois appris, la politique doit choisir la dernière.
    let db = Arc::new(real::build());
    let mut exemples = Vec::new();
    let mut positions = Vec::new();
    let mut b1 = HeuristicAgent::new();
    for graine in 0..6 {
        let mut g = partie_reelle(&db, 0, 3, graine);
        let mut n = 0;
        while let Some(d) = g.pending_decision().cloned() {
            let i = b1.choose(&g, &d);
            if d.options.len() > 1 && i != d.options.len() - 1 {
                exemples.push(Exemple::nouveau(&g, &d, i, d.options.len() - 1));
                positions.push((g.clone(), d.clone(), i));
            }
            g.apply(i).unwrap();
            n += 1;
            if n > 400 {
                break;
            }
        }
    }
    assert!(exemples.len() > 50);
    let appris = apprendre(&exemples, 30, 0.2, 0.1);
    let texte = ecrire_modele(&db, &appris.poids, "essai");
    let m: &'static ModeleImitation =
        Box::leak(Box::new(ModeleImitation::lire(&texte).expect("relu")));
    let mut bot = ImitationAgent::new(m, HeuristicAgent::new());
    let bons = positions
        .iter()
        .filter(|(g, d, _)| bot.choose(g, d) == d.options.len() - 1)
        .count();
    assert!(
        bons * 10 >= positions.len() * 8,
        "{bons} / {} choix retrouvés",
        positions.len()
    );
}

#[test]
fn les_codes_separent_cartes_et_caracteristiques_generiques() {
    let k = index_type_decision(fab_engine::DecisionKind::Pitch);
    let c = code_carte(k, 5, fab_engine::CardId(42));
    assert_eq!(c >> 31, 1);
    assert_eq!(c & 0xFFFF, 42);
    assert_eq!(code_generique(k, 3) >> 31, 0);
}

#[test]
fn en_defense_toute_carte_du_bloc_pas_encore_declaree_est_un_bon_choix() {
    use fab_ai::imitation::regrouper_defenses;
    let k = index_type_decision(fab_engine::DecisionKind::Defend);
    // Options : 0 passer, 1 carte A, 2 carte B, 3 carte C.
    let carte = |o: u16, c: u16| (o, code_carte(k, 6, fab_engine::CardId(c)), 1.0);
    let ex = |options: &[(u16, u16)], choisi: u16| Exemple {
        kind: k,
        nb_options: options.len() as u16 + 1,
        choisi,
        b1: 0,
        caracs: options.iter().map(|&(o, c)| carte(o, c)).collect(),
        acceptables: Vec::new(),
    };
    // B3 déclare B puis A, puis passe (bloc {A, B}).
    let mut v = vec![
        ex(&[(1, 10), (2, 11), (3, 12)], 2),
        ex(&[(1, 10), (2, 12)], 1),
        ex(&[(1, 12)], 0),
    ];
    regrouper_defenses(&mut v);
    assert!(v[0].juste(1) && v[0].juste(2) && !v[0].juste(3) && !v[0].juste(0));
    assert!(v[1].juste(1) && !v[1].juste(2) && !v[1].juste(0));
    assert!(v[2].juste(0) && !v[2].juste(1));
}
