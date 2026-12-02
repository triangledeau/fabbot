//! Le bot de recherche (B2, B3) ne doit pas remettre à plus tard un létal
//! qu'il peut faire tout de suite. Bug signalé : avec Hala, B3 activait Hala
//! (aiguiser l'épée) au lieu d'attaquer avec Zenith Blade pour le létal, et
//! recommençait à chaque tour. Toutes les options menaient à une victoire
//! dans les parties simulées : à égalité, la recherche gardait la première.

mod commun;
use commun::*;
use fab_ai::creer_agent;
use fab_engine::{Choice, DecisionKind};

/// Hala avec Zenith Blade et une seule carte en main (bleue : 3 ressources) ;
/// l'adversaire est à 3 PV, sans carte en main. Position tirée d'une partie
/// B3 contre B3 (épreuve A, graine 1000014, tour 33) où B3 activait Hala
/// (3 ressources pour aiguiser l'épée) et ne pouvait plus payer l'attaque.
fn hala_a_un_coup_du_letal() -> Partie {
    let mut t = partie_vraie(
        ["Hala", "Hala"],
        &[("Display of Craftsmanship", B), ("On the Horizon", R)],
        &[],
        &[],
        &[],
        &["Zenith Blade"],
        &["Zenith Blade"],
    );
    let jeter: Vec<_> = t.g.player(P0).hand[2..]
        .iter()
        .copied()
        .chain(t.g.player(P1).hand.iter().copied())
        .collect();
    for o in jeter {
        t.g.discard(o);
    }
    let horizon = t.en_main(P0, "On the Horizon", R);
    t.g.put_in_arsenal(horizon);
    for p in [P0, P1] {
        let deck = t.g.player(p).deck.clone();
        for o in deck {
            t.g.put_in_graveyard(o);
        }
    }
    t.g.player_mut(P0).life = 10;
    t.g.player_mut(P1).life = 3;
    assert_eq!(t.g.player(P0).hand.len(), 1);
    assert!(t.g.player(P1).hand.is_empty());
    t
}

fn choisit_zenith_blade(bot: &str, graine: u64) {
    let t = hala_a_un_coup_du_letal();
    assert_eq!(t.kind(), DecisionKind::Priority);
    let zenith = t.equipement(P0, "Zenith Blade");
    let mut agent = creer_agent(bot, graine).unwrap();
    let d = t.g.pending_decision().unwrap().clone();
    let i = agent.choose(&t.g, &d);
    assert!(
        matches!(d.options[i], Choice::Activate(o, _) if o == zenith),
        "{bot} (graine {graine}) choisit {:?} au lieu d'attaquer avec Zenith Blade",
        d.options[i]
    );
}

#[test]
fn b3_attaque_avec_zenith_blade_pour_le_letal_au_lieu_d_activer_hala() {
    for graine in 1..=5 {
        choisit_zenith_blade("b3", graine);
    }
}

#[test]
fn b2_attaque_avec_zenith_blade_pour_le_letal_au_lieu_d_activer_hala() {
    for graine in 1..=5 {
        choisit_zenith_blade("b2", graine);
    }
}

#[test]
fn sans_bonus_de_victoire_rapide_b3_remet_le_letal_a_plus_tard() {
    // Témoin : avec `r0` (toutes les victoires se valent, l'ancien
    // comportement), B3 voit les trois options à égalité et garde la
    // première, activer Hala.
    let t = hala_a_un_coup_du_letal();
    let hala = t.g.player(P0).hero;
    let mut agent = creer_agent("b3-300r0", 1).unwrap();
    let d = t.g.pending_decision().unwrap().clone();
    let i = agent.choose(&t.g, &d);
    assert!(
        matches!(d.options[i], Choice::Activate(o, _) if o == hala),
        "choix : {:?}",
        d.options[i]
    );
}

#[test]
fn le_bonus_de_victoire_rapide_se_regle_par_son_nom() {
    use fab_ai::b2::ReglagesB2;
    assert_eq!(ReglagesB2::default().bonus_par_tour, 0.005);
    assert_eq!(ReglagesB2::depuis_nom("300r0").unwrap().bonus_par_tour, 0.0);
    let r = ReglagesB2::depuis_nom("200t2r0.01").unwrap();
    assert_eq!((r.iterations, r.tours_simules), (200, Some(2)));
    assert_eq!(r.bonus_par_tour, 0.01);
}
