//! Tests du bot qui planifie son tour (`fab_ai::plan_tour`).

mod commun;
use commun::*;
use fab_ai::creer_agent;
use fab_ai::tour_exact::{jouer_tour, Defense};
use fab_engine::{Choice, DecisionKind};

/// Hala avec Zenith Blade et une seule carte en main (bleue : 3 ressources) ;
/// l'adversaire est à 3 PV, sans carte en main. Position tirée d'une partie
/// B3 contre B3 (épreuve A, graine 1000014, tour 33) où B3 activait Hala
/// (3 ressources pour aiguiser l'épée) et ne pouvait plus payer l'attaque.
fn hala_a_un_coup_du_letal() -> Partie {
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
    assert_eq!(t.g.player(P0).hand.len(), 1);
    assert!(t.g.player(P1).hand.is_empty());
    t
}

#[test]
fn le_plan_attaque_avec_zenith_blade_pour_le_letal_au_lieu_d_aiguiser() {
    let t = hala_a_un_coup_du_letal();
    assert_eq!(t.kind(), DecisionKind::Priority);
    let zenith = t.equipement(P0, "Zenith Blade");
    let mut plan = creer_agent("plan", 1).unwrap();
    let d = t.g.pending_decision().unwrap().clone();
    let i = plan.choose(&t.g, &d);
    assert!(
        matches!(d.options[i], Choice::Activate(o, _) if o == zenith),
        "choix : {:?}",
        d.options[i]
    );
}

#[test]
fn le_plan_trouve_le_letal_sur_tout_le_tour() {
    let t = hala_a_un_coup_du_letal();
    let mut plan = creer_agent("plan", 1).unwrap();
    let r = jouer_tour(&t.g, &mut *plan, Defense::B1);
    assert!(r.letal);
}
