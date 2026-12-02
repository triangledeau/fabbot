//! Impasse (CR 4.5.4e) : deux B3 qui passent leur tour main pleine, chacun
//! comptant sur l'autre pour venir attaquer (voir `fab_ai::impasse`).

mod commun;
use commun::*;
use fab_ai::b2::{cles_des_options, ReglagesB2};
use fab_ai::impasse::Impasse;
use fab_ai::IsmctsAgent;
use fab_engine::{Choice, DecisionKind};

/// Dorinthea contre Florian, decks et mains pleins (position relevée entre
/// deux B3), avancée jusqu'au début de la phase d'action de P0 au tour 3 :
/// les deux joueurs ont passé leur tour 1 et 2 sans rien jouer.
fn mains_pleines() -> Partie {
    let mut t = partie_vraie(
        ["Dorinthea", "Florian"],
        &[
            ("Sift", B),
            ("Felling Swing", B),
            ("Fyendal's Fighting Spirit", B),
            ("On the Horizon", R),
        ],
        RIEN,
        &[
            ("Reduce to Runechant", R),
            ("Sigil of Silphidae", B),
            ("Reduce to Runechant", Y),
            ("Rootbound Carapace", R),
        ],
        RIEN,
        &["Decimator Great Axe", "Nullrune Hood", "Nullrune Robe"],
        &["Nebula Blade", "Nullrune Gloves"],
    );
    t.finir_le_tour();
    t.finir_le_tour();
    assert_eq!(t.g.turn, 3);
    t
}

/// Position de début de tour de P0 vue par `imp` (doit en être un).
fn debut(t: &Partie, imp: &Impasse) -> u64 {
    let d = t.g.pending_decision().expect("décision");
    assert_eq!(d.kind, DecisionKind::Priority);
    imp.debut_de_tour(&t.g, d).expect("début de phase d'action")
}

#[test]
fn passer_deux_fois_dans_la_meme_position_est_une_impasse() {
    let mut t = mains_pleines();
    let mut imp = Impasse::default();
    let p = debut(&t, &imp);
    imp.noter(&t.g, p, true);
    // Une seule note par tour : la décision suivante du même tour n'est pas
    // un début de tour.
    let d = t.g.pending_decision().unwrap();
    assert_eq!(imp.debut_de_tour(&t.g, d), None);
    t.finir_le_tour();
    t.finir_le_tour();
    assert_eq!(t.g.turn, 5);
    let p5 = debut(&t, &imp);
    assert_eq!(p5, p);
    assert!(imp.repetee(&t.g, p5));
}

#[test]
fn pas_d_impasse_si_le_bot_avait_joue_quelque_chose() {
    let mut t = mains_pleines();
    let mut imp = Impasse::default();
    let p = debut(&t, &imp);
    imp.noter(&t.g, p, false);
    t.finir_le_tour();
    t.finir_le_tour();
    let p5 = debut(&t, &imp);
    assert!(!imp.repetee(&t.g, p5));
}

#[test]
fn pas_d_impasse_si_la_position_a_change() {
    let mut t = mains_pleines();
    let mut imp = Impasse::default();
    let p = debut(&t, &imp);
    imp.noter(&t.g, p, true);
    t.finir_le_tour();
    t.finir_le_tour();
    // L'adversaire a perdu un point de vie entre-temps.
    t.g.player_mut(P1).life -= 1;
    let p5 = debut(&t, &imp);
    assert!(!imp.repetee(&t.g, p5));
}

#[test]
fn la_recherche_n_essaie_pas_l_option_exclue_de_la_racine() {
    let t = mains_pleines();
    let d = t.g.pending_decision().unwrap().clone();
    let cles = cles_des_options(&t.g, &d);
    let (passer, _) = *cles
        .iter()
        .find(|&&(_, i)| d.options[i] == Choice::Pass)
        .expect("passer");
    let mut b3 = IsmctsAgent::avec(
        7,
        ReglagesB2 {
            iterations: 60,
            ..ReglagesB2::b3()
        },
    );
    b3.racine_exclue = Some(passer);
    b3.preparer(&t.g);
    b3.iterer(&t.g, P0, 60);
    let stats = b3.racine(&cles);
    for (s, &(k, _)) in stats.iter().zip(&cles) {
        if k == passer {
            assert_eq!(s.visites, 0);
        }
    }
    assert_eq!(stats.iter().map(|s| s.visites).sum::<u32>(), 60);
}
