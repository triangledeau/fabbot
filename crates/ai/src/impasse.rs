//! Impasse (CR 4.5.4e) : les deux bots passent leur tour main pleine.
//!
//! Les parties simulées par la recherche (B2/B3) sont jouées par B1, qui
//! attaque volontiers. Passer son tour en gardant toute sa main pour
//! défendre y paraît donc souvent bon : l'adversaire imaginé vient
//! s'écraser sur cette défense. Si l'adversaire réel fait le même calcul, les
//! deux passent leur tour, rien ne bouge (personne ne pioche, main pleine) et
//! la partie tourne en rond jusqu'à ce que le moteur la déclare nulle
//! (relevé entre deux B3, Dorinthea contre Florian).
//!
//! La règle de sortie : au début de sa phase d'action, si la position est
//! **la même** qu'au début de son tour précédent, et qu'on avait alors passé
//! sans rien jouer, l'adversaire a lui aussi passé. Repasser mène à la
//! nulle : passer vaut ½, et non ce que disent les parties simulées. Le bot
//! cherche donc la meilleure option **autre que passer**, et ne repasse que
//! si elle vaut moins qu'une nulle.

use fab_engine::{Choice, Decision, DecisionKind, GameState};

/// Valeur d'une nulle pour la recherche (victoire 1, défaite 0).
pub const NULLE: f32 = 0.5;

/// Ce que le bot retient de ses débuts de tour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Impasse {
    /// Dernier début de phase d'action noté : (tour, position, a passé
    /// sans rien jouer).
    dernier: Option<(u32, u64, bool)>,
}

impl Impasse {
    /// Si `d` est la première décision de la phase d'action du joueur actif
    /// (priorité, pile vide, pas de chaîne de combat, « passer » possible),
    /// la position vue par ce joueur ; sinon `None`.
    pub fn debut_de_tour(&self, g: &GameState, d: &Decision) -> Option<u64> {
        let debut = d.kind == DecisionKind::Priority
            && d.player == g.turn_player
            && g.action_phase
            && g.stack.is_empty()
            && !g.combat.open
            && d.options.contains(&Choice::Pass)
            && self.dernier.is_none_or(|(t, _, _)| t != g.turn);
        debut.then(|| position(g, d))
    }

    /// Passer mène-t-il à l'impasse ? Vrai quand la position `pos` (début
    /// de phase d'action) est celle du début de son tour précédent, où le
    /// bot avait passé sans rien jouer.
    pub fn repetee(&self, g: &GameState, pos: u64) -> bool {
        self.dernier
            .is_some_and(|(t, p, passe)| passe && p == pos && t + 2 == g.turn)
    }

    /// Note le début de tour `pos` et le choix fait (`passe` : le bot a
    /// passé, sa phase d'action est finie sans rien jouer).
    pub fn noter(&mut self, g: &GameState, pos: u64, passe: bool) {
        self.dernier = Some((g.turn, pos, passe));
    }
}

/// La position, telle que le joueur qui décide la voit : vies, nombre de
/// cartes dans chaque zone, permanents, et les options qu'il a (ses cartes
/// en main et en arsenal, ses armes). Deux positions égales ne diffèrent
/// que par ce que le joueur ne voit pas, ou par des détails sans effet sur
/// ses choix.
fn position(g: &GameState, d: &Decision) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut m = |x: u64| {
        h ^= x;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    };
    for ps in &g.players {
        m(ps.life as u64);
        m(ps.deck.len() as u64);
        m(ps.hand.len() as u64);
        m(ps.arsenal.is_some() as u64);
        m(ps.graveyard.len() as u64);
        m(ps.banished.len() as u64);
    }
    m(g.permanents.len() as u64);
    m(d.player.0 as u64);
    for &c in &d.options {
        let k = match c {
            Choice::Play(o) => (1 << 40) | g.obj(o).card.0 as u64,
            Choice::Activate(o, i) => (2 << 40) | ((i as u64) << 32) | g.obj(o).card.0 as u64,
            _ => 3 << 40,
        };
        m(k);
    }
    h
}
