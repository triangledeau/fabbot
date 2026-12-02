//! Fin de partie par blocage (CR 4.5.4d-e) : quand plus personne ne peut
//! (ou ne veut) faire avancer la partie, elle est nulle au lieu de tourner
//! jusqu'à la limite de tours du simulateur.

mod commun;
use commun::*;
use fab_engine::{EndReason, Outcome, PlayerId, Zone};

/// Les deux decks vides, P0 garde en main une carte qu'il ne peut pas jouer
/// (Lay Low, réaction de défense, alors que personne n'attaque : son arme
/// coûte 3 et Lay Low ne rapporte que 2 en pitch), P1 n'a plus rien.
/// Position relevée dans une vraie partie Dorinthea contre Florian.
fn decks_vides_carte_injouable_en_main() -> Partie {
    let mut t = partie_vraie(
        ["Dorinthea", "Florian"],
        &[("Lay Low", Y)],
        RIEN,
        RIEN,
        RIEN,
        &["Decimator Great Axe", "Nullrune Hood", "Nullrune Robe"],
        &["Nebula Blade", "Blossom of Spring", "Well Grounded"],
    );
    for p in PlayerId::BOTH {
        let garde: Vec<_> =
            t.g.player(p)
                .hand
                .iter()
                .copied()
                .filter(|&o| t.g.def(o).name == "Lay Low")
                .collect();
        let jetees: Vec<_> =
            t.g.player(p)
                .hand
                .iter()
                .chain(t.g.player(p).deck.iter())
                .copied()
                .filter(|o| !garde.contains(o))
                .collect();
        for &o in &jetees {
            t.g.obj_mut(o).zone = Zone::Graveyard;
        }
        let ps = t.g.player_mut(p);
        ps.deck.clear();
        ps.hand = garde;
        ps.graveyard.extend(jetees);
    }
    t.g.player_mut(P0).life = 5;
    t.g.player_mut(P1).life = 14;
    t.g.refresh_priority();
    t
}

#[test]
fn cr_4_5_4d_blocage_decks_vides_et_carte_injouable_en_main() {
    let mut t = decks_vides_carte_injouable_en_main();
    assert_eq!(t.g.player(P0).hand.len(), 1);
    for _ in 0..40 {
        if t.g.is_over() {
            break;
        }
        t.finir_le_tour();
    }
    assert_eq!(t.g.outcome, Some(Outcome::Draw));
    assert_eq!(t.g.end_reason, Some(EndReason::Stalemate));
    assert!(t.g.turn < 12, "tour {}", t.g.turn);
    assert_eq!([t.g.player(P0).life, t.g.player(P1).life], [5, 14]);
}

#[test]
fn cr_4_5_4e_impasse_les_deux_joueurs_passent_leur_tour_main_pleine() {
    // Decks pleins, mains pleines : chacun passe son tour sans rien jouer,
    // personne ne pioche, rien ne bouge. Position relevée entre deux B3
    // (Dorinthea contre Florian), qui allait jusqu'à la limite de tours.
    let mut t = partie_vraie(
        ["Dorinthea", "Florian"],
        &[("Sift", B), ("Felling Swing", B), ("On the Horizon", R)],
        RIEN,
        &[("Reduce to Runechant", R), ("Sigil of Silphidae", B)],
        RIEN,
        &["Decimator Great Axe", "Nullrune Hood", "Nullrune Robe"],
        &["Nebula Blade", "Nullrune Gloves"],
    );
    for _ in 0..40 {
        if t.g.is_over() {
            break;
        }
        t.finir_le_tour();
    }
    assert_eq!(t.g.outcome, Some(Outcome::Draw));
    assert_eq!(t.g.end_reason, Some(EndReason::Stalemate));
    assert!(t.g.turn < 12, "tour {}", t.g.turn);
    assert!(!t.g.player(P0).deck.is_empty() && !t.g.player(P1).deck.is_empty());
}

#[test]
fn cr_4_5_4_une_partie_qui_avance_ne_finit_pas_en_blocage() {
    // Des attaques qui touchent changent les vies : pas de blocage.
    let mut t = partie_vraie(
        ["Dorinthea", "Florian"],
        RIEN,
        RIEN,
        RIEN,
        RIEN,
        &["Decimator Great Axe"],
        &["Nebula Blade"],
    );
    for _ in 0..8 {
        t.finir_le_tour();
        t.g.player_mut(P1).life -= 1;
    }
    assert!(!t.g.is_over());
}

#[test]
fn cr_4_5_4e_impasse_une_carte_pitchee_puis_repiochee_ne_fait_pas_avancer() {
    // Miroir Florian relevé entre deux B3 : un tour sur deux, un joueur
    // pitche une carte (Scepter of Pain, entièrement prévenu), elle revient
    // sous son deck puis dans sa main. Les vies ne bougent pas.
    let mut t = partie_vraie(
        ["Dorinthea", "Florian"],
        &[("Sift", B), ("Felling Swing", B), ("On the Horizon", R)],
        RIEN,
        &[("Reduce to Runechant", R), ("Sigil of Silphidae", B)],
        RIEN,
        &["Decimator Great Axe"],
        &["Nebula Blade"],
    );
    for _ in 0..40 {
        if t.g.is_over() {
            break;
        }
        if t.g.turn % 4 == 2 {
            // Comme un pitch pendant le tour adverse (Arcane Barrier) : une carte
            // de la main passe sous le deck, repiochée à la fin du tour suivant.
            let o = t.g.player_mut(P0).hand.pop().unwrap();
            t.g.obj_mut(o).zone = Zone::Deck;
            t.g.player_mut(P0).deck.insert(0, o);
        }
        t.finir_le_tour();
    }
    assert_eq!(t.g.end_reason, Some(EndReason::Stalemate));
    assert!(t.g.turn < 14, "tour {}", t.g.turn);
}
