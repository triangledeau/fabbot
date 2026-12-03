//! Défense par ensembles (`fab_ai::defense`) : le bot choisit tout son bloc
//! d'un coup, puis le déclare carte après carte.

mod commun;
use commun::*;
use fab_ai::b2::ReglagesB2;
use fab_ai::defense::{bloc_du_bot, cle_ensemble, ensembles_candidats};
use fab_ai::IsmctsAgent;
use fab_engine::{Choice, DecisionKind, ObjectId, Zone};

/// P0 attaque avec la carte donnée (payée avec un Rempart) ; P1 (main
/// donnée, Helm of Unity, défense 1) doit déclarer ses défenseurs.
fn attaque_contre_p1(
    attaque: (&str, Option<fab_engine::card::Color>),
    main1: &[(&str, Option<fab_engine::card::Color>)],
    vie_p1: i32,
) -> Partie {
    let mut t = partie_vraie(
        ["Essai Héros", "Essai Héros"],
        &[
            attaque,
            ("Essai Rempart", B),
            ("Essai Rempart", B),
            ("Essai Rempart", B),
        ],
        RIEN,
        main1,
        RIEN,
        &[],
        &["Helm of Unity"],
    );
    t.g.player_mut(P1).life = vie_p1;
    let a = t.en_main(P0, attaque.0, attaque.1);
    t.choisir(Choice::Play(a));
    if t.kind() == DecisionKind::Pitch {
        let r = t.en_main(P0, "Essai Rempart", B);
        t.choisir(Choice::Pitch(r));
    }
    t.passer_jusqua(DecisionKind::Defend);
    assert_eq!(t.joueur(), P1);
    t
}

fn b3_par_ensembles(graine: u64) -> IsmctsAgent {
    IsmctsAgent::avec(
        graine,
        ReglagesB2 {
            iterations: 60,
            defense_ensembles: 120,
            ..ReglagesB2::b3()
        },
    )
}

fn noms(t: &Partie, e: &[ObjectId]) -> Vec<String> {
    let c: Vec<Choice> = e.iter().map(|&o| Choice::Defend(o)).collect();
    t.noms(&c)
}

fn de_la_main(t: &Partie, e: &[ObjectId]) -> usize {
    e.iter().filter(|&&o| t.g.obj(o).zone == Zone::Hand).count()
}

#[test]
fn deux_exemplaires_identiques_ne_donnent_qu_un_ensemble() {
    // Essai Frappe rouge : 4 de puissance. Deux Remparts (4) identiques.
    let t = attaque_contre_p1(
        ("Essai Frappe", R),
        &[("Essai Rempart", B), ("Essai Rempart", B)],
        20,
    );
    let d = t.g.pending_decision().unwrap().clone();
    let ensembles = ensembles_candidats(&t.g, &d, 1);
    let mut cles: Vec<Vec<u64>> = ensembles.iter().map(|e| cle_ensemble(&t.g, e)).collect();
    let n = cles.len();
    cles.sort();
    cles.dedup();
    assert_eq!(cles.len(), n, "ensembles en double");
    // L'ensemble vide (« passer ») est toujours là.
    assert!(ensembles.iter().any(|e| e.is_empty()));
    // Un seul ensemble « un Rempart ».
    let un_rempart = ensembles
        .iter()
        .filter(|e| e.len() == 1 && de_la_main(&t, e) == 1)
        .count();
    assert_eq!(un_rempart, 1);
}

#[test]
fn un_ensemble_ne_contient_pas_de_carte_inutile() {
    // 4 de puissance : Rempart (4) + Helm (1) laisse 4 sans le casque, soit
    // au moins la puissance + la marge de 0 : le casque y est inutile.
    let t = attaque_contre_p1(("Essai Frappe", R), &[("Essai Rempart", B)], 20);
    let d = t.g.pending_decision().unwrap().clone();
    let ensembles = ensembles_candidats(&t.g, &d, 0);
    assert!(
        !ensembles.iter().any(|e| e.len() == 2),
        "{:?}",
        ensembles.iter().map(|e| noms(&t, e)).collect::<Vec<_>>()
    );
    // Avec une marge de 1 (une réaction adverse pourrait ajouter 1), le
    // bloc Rempart + casque redevient possible.
    let ensembles = ensembles_candidats(&t.g, &d, 1);
    assert!(ensembles.iter().any(|e| e.len() == 2));
}

#[test]
fn un_ensemble_respecte_dominate() {
    // Essai Écrasement rouge : 6 de puissance, dominate (une seule carte de
    // la main).
    let t = attaque_contre_p1(
        ("Essai Écrasement", R),
        &[("Essai Rempart", B), ("Essai Frappe", R)],
        20,
    );
    let d = t.g.pending_decision().unwrap().clone();
    let ensembles = ensembles_candidats(&t.g, &d, 1);
    assert!(ensembles.len() >= 3);
    for e in &ensembles {
        assert!(de_la_main(&t, e) <= 1, "{:?}", noms(&t, e));
    }
}

#[test]
fn b3_par_ensembles_bloque_une_attaque_mortelle() {
    // 6 de puissance, 5 PV : il faut au moins 2 de défense.
    let t = attaque_contre_p1(
        ("Essai Écrasement", R),
        &[("Essai Rempart", B), ("Essai Frappe", R)],
        5,
    );
    for graine in 0..3 {
        let mut bot = b3_par_ensembles(graine);
        let bloc = bloc_du_bot(&t.g, &mut bot);
        let total: i16 = bloc.iter().map(|&o| t.g.defense(o)).sum();
        assert!(total >= 2, "graine {graine} : {:?}", noms(&t, &bloc));
    }
}

#[test]
fn b3_par_ensembles_declare_tout_son_bloc_puis_passe() {
    let t = attaque_contre_p1(
        ("Essai Frappe", R),
        &[
            ("Essai Rempart", B),
            ("Essai Rempart", B),
            ("Essai Frappe", B),
        ],
        20,
    );
    let mut bot = b3_par_ensembles(7);
    let mut u = Partie { g: t.g.clone() };
    let mut declares = Vec::new();
    let mut passe = false;
    for _ in 0..10 {
        let Some(d) = u.g.pending_decision().cloned() else {
            break;
        };
        if d.kind != DecisionKind::Defend {
            break;
        }
        let c = d.options[fab_ai::Agent::choose(&mut bot, &u.g, &d)];
        u.choisir(c);
        match c {
            Choice::Defend(o) => declares.push(o),
            _ => {
                passe = true;
                break;
            }
        }
    }
    assert!(passe || u.kind() != DecisionKind::Defend);
    // Le bloc déclaré est l'un des ensembles candidats.
    let d = t.g.pending_decision().unwrap().clone();
    let cle = cle_ensemble(&t.g, &declares);
    assert!(ensembles_candidats(&t.g, &d, 1)
        .iter()
        .any(|e| cle_ensemble(&t.g, e) == cle));
}

#[test]
fn b3_defend_par_ensembles_par_defaut_et_d0_rend_l_ancien_b3() {
    assert_eq!(ReglagesB2::b3().defense_ensembles, 600);
    assert_eq!(
        ReglagesB2::default().defense_ensembles,
        0,
        "B2 ne change pas"
    );
    assert_eq!(
        ReglagesB2::b3_depuis_nom("300").unwrap().defense_ensembles,
        600
    );
    assert_eq!(
        ReglagesB2::b3_depuis_nom("100").unwrap().defense_ensembles,
        200
    );
    assert_eq!(
        ReglagesB2::b3_depuis_nom("300d0")
            .unwrap()
            .defense_ensembles,
        0
    );
    let r = ReglagesB2::b3_depuis_nom("300d900m2").unwrap();
    assert_eq!((r.defense_ensembles, r.marge_defense), (900, 2));
}

#[test]
fn l_option_h_regle_la_duree_des_parties_simulees_de_la_defense() {
    assert_eq!(ReglagesB2::b3().tours_defense, None, "comme les autres");
    assert_eq!(
        ReglagesB2::b3_depuis_nom("300h8").unwrap().tours_defense,
        Some(Some(8))
    );
    assert_eq!(
        ReglagesB2::b3_depuis_nom("300h0").unwrap().tours_defense,
        Some(None),
        "h0 : jusqu'à la fin"
    );
}
