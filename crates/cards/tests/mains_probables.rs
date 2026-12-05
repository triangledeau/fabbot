//! Tests des mains probables (`fab_ai::mains_probables`) et de la racine
//! appariée de B3 : suivi des cartes gardées par l'adversaire, tirage
//! pondéré des mondes imaginés.

mod commun;
use commun::*;
use fab_ai::b2::ReglagesB2;
use fab_ai::determinisation::{determiniser, determiniser_avec, objets_caches};
use fab_ai::mains_probables::Suivi;
use fab_cards::decklist::Decklist;
use fab_cards::real;
use fab_engine::{GameSetup, GameState, ObjectId, PlayerId, Rng};
use std::sync::Arc;

/// Une partie entre deux vrais decks, jouée au hasard ; `observer` est
/// appelé à chaque décision.
fn partie(
    a: usize,
    b: usize,
    graine: u64,
    decisions: usize,
    mut observer: impl FnMut(&GameState),
) -> GameState {
    let db = Arc::new(real::build());
    let decks: Vec<_> = fab_cards::decks::tous()
        .into_iter()
        .map(|d| {
            let list = Decklist::parse(&std::fs::read_to_string(d.fichier).unwrap()).unwrap();
            real::default_loadout(&db, &list).unwrap()
        })
        .collect();
    let setup = GameSetup {
        players: [decks[a].clone(), decks[b].clone()],
        chooser: P0,
        seed: graine,
        shuffle: true,
        max_turns: 200,
    };
    let mut g = GameState::new(db, setup).unwrap();
    let mut r = Rng::new(graine);
    for _ in 0..decisions {
        let Some(d) = g.pending_decision() else { break };
        observer(&g);
        let i = r.below(d.options.len() as u32) as usize;
        g.apply(i).unwrap();
    }
    g
}

#[test]
fn au_premier_tour_aucune_carte_adverse_n_est_gardee() {
    let mut suivi = Suivi::default();
    let g = partie(0, 3, 1, 3, |_| {});
    suivi.observer(&g, P0);
    assert_eq!(g.turn, 1);
    assert!(suivi.gardees(&g, P0).is_empty());
}

#[test]
fn une_carte_gardee_est_dans_la_main_adverse_depuis_un_de_ses_tours() {
    for graine in 0..6 {
        // Le suivi de P0, et l'historique : à quel tour chaque objet de la
        // main de P1 a été vu (même objet, même génération).
        let mut suivi = Suivi::default();
        let mut vus: Vec<(ObjectId, u32, u32)> = Vec::new();
        partie(1, 2, graine, 400, |g| {
            suivi.observer(g, P0);
            for &o in &g.player(P1).hand {
                let gen = g.obj(o).gen;
                if !vus.iter().any(|&(x, gx, _)| x == o && gx == gen) {
                    vus.push((o, gen, g.turn));
                }
            }
            for o in suivi.gardees(g, P0) {
                assert!(g.player(P1).hand.contains(&o));
                let &(_, _, t1) = vus
                    .iter()
                    .find(|&&(x, gx, _)| x == o && gx == g.obj(o).gen)
                    .expect("objet vu");
                assert!(
                    t1 < g.turn,
                    "carte gardée vue pour la première fois ce tour"
                );
            }
        });
    }
}

#[test]
fn sans_lecture_la_determinisation_ne_change_pas() {
    let g = partie(0, 3, 3, 40, |_| {});
    let moi = g.pending_decision().unwrap().player;
    let a = determiniser(&g, moi, &mut Rng::new(5));
    let b = determiniser_avec(&g, moi, &mut Rng::new(5), None);
    let cartes = |x: &GameState| x.objects.iter().map(|o| o.card).collect::<Vec<_>>();
    assert_eq!(cartes(&a), cartes(&b));
    assert_eq!(a.player(moi.opponent()).hand, b.player(moi.opponent()).hand);
}

#[test]
fn une_carte_tres_probable_est_imaginee_plus_souvent_dans_les_cartes_gardees() {
    // On trouve une position où l'adversaire a des cartes gardées.
    for graine in 0..20 {
        let mut suivi = Suivi::default();
        let mut trouve: Option<(GameState, PlayerId)> = None;
        partie(1, 2, graine, 300, |g| {
            if trouve.is_some() {
                return;
            }
            let moi = g.pending_decision().unwrap().player;
            if moi != P0 {
                return;
            }
            suivi.observer(g, moi);
            if !suivi.gardees(g, moi).is_empty() {
                trouve = Some((g.clone(), moi));
            }
        });
        let Some((g, moi)) = trouve else { continue };
        let gardees = suivi.gardees(&g, moi);
        // La carte favorisée : la première des cartes cachées adverses.
        let adv = moi.opponent();
        let caches = objets_caches(&g, moi);
        let cible = g
            .obj(*caches.iter().find(|o| g.obj(**o).owner == adv).unwrap())
            .card;
        let mut poids = vec![(1.0f32, 1.0f32); g.db.len()];
        poids[cible.0 as usize] = (1000.0, 1.0);
        let mut r = Rng::new(9);
        let (mut avec, mut sans) = (0, 0);
        for _ in 0..200 {
            let d = determiniser_avec(&g, moi, &mut r, Some((&gardees, &poids)));
            avec += gardees.iter().filter(|&&o| d.obj(o).card == cible).count();
            assert!(
                d.check_invariants().is_empty(),
                "{:?}",
                d.check_invariants()
            );
            assert_eq!(d.player(adv).hand.len(), g.player(adv).hand.len());
            let d = determiniser(&g, moi, &mut r);
            sans += gardees.iter().filter(|&&o| d.obj(o).card == cible).count();
        }
        assert!(avec > 2 * sans.max(10), "avec {avec}, sans {sans}");
        return;
    }
    panic!("aucune position avec des cartes gardées");
}

#[test]
fn les_options_x_et_y_se_lisent_dans_le_nom_du_bot() {
    let r = ReglagesB2::b3_depuis_nom("300x1y1").unwrap();
    assert!(r.racine_appariee);
    assert!(r.mains.is_some());
    let r = ReglagesB2::b3_depuis_nom("300w32z2").unwrap();
    assert_eq!(r.verif_z, 2.0);
    let r = ReglagesB2::b3_depuis_nom("300x1e0.3").unwrap();
    assert_eq!(r.prudence, 0.3);
    let r = ReglagesB2::b3_depuis_nom("300").unwrap();
    assert_eq!(r.prudence, 0.0);
    assert!(!r.racine_appariee && r.mains.is_none());
}

#[test]
fn b3_avec_racine_appariee_et_mains_probables_finit_une_partie() {
    let g0 = partie(0, 3, 4, 0, |_| {});
    let mut g = g0.clone();
    let mut a = fab_ai::creer_agent("b3-20x1y1", 1).unwrap();
    let mut b = fab_ai::creer_agent("b3-20x1y1", 2).unwrap();
    fab_ai::play_out(&mut g, [&mut *a, &mut *b], true).unwrap();
    assert!(g.outcome.is_some());
}
