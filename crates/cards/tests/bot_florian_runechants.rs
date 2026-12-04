//! Menace de létal de Florian (`fab_ai::b3::menace`) et B1 qui accumule
//! ses Runechants : une vingtaine de Runechants et une attaque pour tuer en
//! un tour ; contre une arcane barrier, chaque carte adverse sert soit à
//! bloquer l'attaque, soit à payer la barrière.

mod commun;
use commun::*;
use fab_ai::b3::{menace, Modele, MENACE};
use fab_ai::creer_agent;
use fab_cards::test_set::id;
use fab_engine::{Choice, DecisionKind};

/// Florian (P0, Nebula Blade, deux Fruits of the Forest : attaques de 5)
/// contre Dorinthea (P1) avec
/// deux équipements à arcane barrier 1 (défense 0) et quatre cartes bleues
/// en main, au début de la phase d'action de P0.
fn florian_contre_quatre_bleues(barriere: bool) -> Partie {
    let arena1: &[&str] = if barriere {
        &["Decimator Great Axe", "Nullrune Hood", "Nullrune Robe"]
    } else {
        &["Decimator Great Axe"]
    };
    let t = partie_vraie(
        ["Florian", "Dorinthea"],
        &[
            ("Sigil of Silphidae", B),
            ("Sigil of Silphidae", B),
            ("Fruits of the Forest", B),
            ("Fruits of the Forest", B),
        ],
        RIEN,
        &[
            ("Sift", B),
            ("Sift", B),
            ("Fyendal's Fighting Spirit", B),
            ("Fyendal's Fighting Spirit", B),
        ],
        RIEN,
        &["Nebula Blade"],
        arena1,
    );
    assert_eq!(t.g.turn_player, P0);
    t
}

fn runechants(t: &mut Partie, n: u8) {
    let r = id(&t.g.db, "Runechant", None);
    t.g.create_tokens(P0, r, n);
}

/// Défense totale de la main de P1 (les quatre bleues).
fn defense_main_p1(t: &Partie) -> i32 {
    let g = &t.g;
    g.player(P1)
        .hand
        .iter()
        .map(|&o| g.def(o).defense.unwrap_or(0) as i32)
        .sum()
}

#[test]
fn sans_runechant_pas_de_menace() {
    let t = florian_contre_quatre_bleues(true);
    assert_eq!(menace(&t.g, P0), None);
}

#[test]
fn quatre_bleues_absorbent_douze_runechants() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 12);
    // Tout pitcher paie les 12 Runechants et laisse passer l'attaque de 5
    // (Fruits of the Forest) ; bloquer avec une Sift (3) laisse passer 2 de
    // l'attaque et 3 Runechants : 5 dans les deux cas.
    let (passe, vie, _) = menace(&t.g, P0).expect("menace");
    assert_eq!(vie, 20.0);
    assert_eq!(passe, 5.0);
}

#[test]
fn au_dela_de_l_absorption_les_runechants_passent() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 20);
    let (passe, _, _) = menace(&t.g, P0).expect("menace");
    // 20 Runechants − 12 absorbés + l'attaque de 5.
    assert_eq!(passe, 13.0);
}

#[test]
fn sans_arcane_barrier_les_cartes_ne_font_que_bloquer() {
    let mut t = florian_contre_quatre_bleues(false);
    runechants(&mut t, 5);
    let (passe, _, _) = menace(&t.g, P0).expect("menace");
    // Aucun Runechant n'est arrêté ; l'attaque de 5 est bloquée.
    assert!(defense_main_p1(&t) > 0);
    assert_eq!(passe, 5.0);
}

#[test]
fn letal_quand_les_runechants_depassent_vie_et_absorption() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 31);
    let (passe, vie, pression) = menace(&t.g, P0).expect("menace");
    assert!(passe >= vie, "{passe} dégâts pour {vie} PV");
    assert!(pression > 1.0);
}

#[test]
fn la_pression_monte_avec_les_runechants() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 4);
    let (_, _, p4) = menace(&t.g, P0).expect("menace");
    runechants(&mut t, 8);
    let (_, _, p12) = menace(&t.g, P0).expect("menace");
    assert!(p12 > p4);
}

#[test]
fn la_menace_est_une_caracteristique_de_b3() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 31);
    let mut vues = Vec::new();
    fab_ai::b3::caracteristiques(&t.g, P0, &mut |c, v| vues.push((c, v)));
    let letal = fab_ai::b3::Carac::Generique(MENACE + 1);
    assert!(vues.contains(&(letal, 1.0)));
    // Le fichier des poids actuel n'a pas encore de poids pour elle : 0.
    let e = Modele::par_defaut().indexer(&t.g.db);
    let _ = e.poids(letal);
}

/// B1 qui accumule (`b1u`) ne déclenche pas 12 Runechants dans une arcane
/// barrier quand le létal est loin : ni Fruits of the Forest, ni Nebula
/// Blade.
#[test]
fn b1_qui_accumule_n_attaque_pas_dans_la_barriere() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 12);
    let d = t.g.pending_decision().expect("décision").clone();
    assert_eq!(d.kind, DecisionKind::Priority);
    let est_attaque = |c: Choice| match c {
        Choice::Play(o) => t.g.def(o).is_attack_card(),
        Choice::Activate(o, i) => t.g.def(o).activated[i as usize].attack,
        _ => false,
    };
    let mut b1u = creer_agent("b1u", 1).unwrap();
    let c = d.options[b1u.choose(&t.g, &d)];
    assert!(
        !est_attaque(c),
        "{c:?} {}",
        match c {
            Choice::Play(o) | Choice::Activate(o, _) => t.g.def(o).name.clone(),
            _ => String::new(),
        }
    );
}

/// Avec assez de Runechants pour le létal, B1 qui accumule attaque.
#[test]
fn b1_qui_accumule_attaque_pour_le_letal() {
    let mut t = florian_contre_quatre_bleues(true);
    runechants(&mut t, 40);
    let d = t.g.pending_decision().expect("décision").clone();
    let mut b1 = creer_agent("b1", 1).unwrap();
    let mut b1u = creer_agent("b1u", 1).unwrap();
    assert_eq!(b1.choose(&t.g, &d), b1u.choose(&t.g, &d));
}

/// Sans arcane barrier adverse, rien n'est absorbé : B1 qui accumule
/// attaque comme B1.
#[test]
fn b1_qui_accumule_attaque_sans_barriere() {
    let mut t = florian_contre_quatre_bleues(false);
    runechants(&mut t, 3);
    let d = t.g.pending_decision().expect("décision").clone();
    let mut b1 = creer_agent("b1", 1).unwrap();
    let mut b1u = creer_agent("b1u", 1).unwrap();
    assert_eq!(b1.choose(&t.g, &d), b1u.choose(&t.g, &d));
}
