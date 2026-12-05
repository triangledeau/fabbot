//! Mains probables : imaginer la main adverse selon ce qu'il a **gardé**.
//!
//! La déterminisation ordinaire ([`crate::determinisation`]) tire la main
//! adverse au hasard dans ce qui reste de son card-pool : toutes les cartes
//! y ont la même chance. Un bon joueur, lui, lit la main adverse : une carte
//! que l'adversaire a **gardée en main pendant tout son tour** (il pouvait la
//! jouer et ne l'a pas fait) n'est pas une carte quelconque ; c'est plus
//! souvent une réaction de défense, une carte bleue gardée pour payer, une
//! instant… Une carte qu'il vient de piocher, elle, est vraiment au hasard.
//!
//! Ce module :
//! - **suit** les cartes de la main adverse ([`Suivi`]) : une carte de sa
//!   main est un objet (CR 3.0.9 : il reste le même tant qu'il ne change pas
//!   de zone). Le bot note le premier tour où il l'a vue dans sa main ; si un
//!   tour de l'adversaire est passé depuis, la carte est **gardée**.
//!   C'est une information publique (on voit l'adversaire garder la même
//!   carte), pas la carte elle-même ;
//! - tire les cartes **gardées** (et l'arsenal face cachée, choisi lui
//!   aussi) avec des **poids** par carte ([`Poids`]) : combien de fois plus
//!   souvent que le hasard cette carte se trouve parmi les cartes gardées
//!   (ou en arsenal), d'après des parties d'auto-jeu (`--bin mains-probables`
//!   de `fab-sim`). Les autres cartes cachées sont tirées comme avant.
//!
//! Le bot ne lit jamais la vraie main : seulement quels objets restent dans
//! la main adverse et depuis quand.

use crate::side::nom_carte;
use fab_engine::{CardDb, CardId, GameState, ObjectId, PlayerId, Rng};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Le suivi des cartes de la main adverse, vu par un joueur.
#[derive(Clone, Debug, Default)]
pub struct Suivi {
    /// Objet de la main adverse → (génération, premier tour où il a été vu).
    vus: HashMap<ObjectId, (u32, u32)>,
    dernier_tour: u32,
}

impl Suivi {
    /// À appeler à chaque décision de `moi` (partie réelle).
    pub fn observer(&mut self, g: &GameState, moi: PlayerId) {
        if g.turn < self.dernier_tour {
            // Nouvelle partie.
            self.vus.clear();
        }
        self.dernier_tour = g.turn;
        let main = &g.player(moi.opponent()).hand;
        self.vus.retain(|o, _| main.contains(o));
        for &o in main {
            let gen = g.obj(o).gen;
            match self.vus.get(&o) {
                Some(&(x, _)) if x == gen => {}
                _ => {
                    self.vus.insert(o, (gen, g.turn));
                }
            }
        }
    }

    /// Les cartes de la main adverse gardées pendant au moins un de ses
    /// tours (triées).
    pub fn gardees(&self, g: &GameState, moi: PlayerId) -> Vec<ObjectId> {
        let adv = moi.opponent();
        // Joueur du tour u : les tours alternent (les tours en plus sont
        // rares ; approximation).
        let joueur = |u: u32| {
            if (g.turn - u).is_multiple_of(2) {
                g.turn_player
            } else {
                g.turn_player.opponent()
            }
        };
        let mut v: Vec<ObjectId> = g
            .player(adv)
            .hand
            .iter()
            .copied()
            .filter(|o| {
                self.vus.get(o).is_some_and(|&(gen, t1)| {
                    gen == g.obj(*o).gen && t1 < g.turn && (t1..g.turn).any(|u| joueur(u) == adv)
                })
            })
            .collect();
        v.sort_unstable();
        v
    }
}

/// Les poids appris : par carte (nom + couleur), combien de fois plus
/// souvent que le hasard elle est parmi les cartes gardées, et en arsenal
/// face cachée.
#[derive(Clone, Debug, Default)]
pub struct Poids {
    pub cartes: HashMap<String, (f32, f32)>,
}

/// Les poids par défaut (`data/mains/poids.txt`).
pub const POIDS_MAINS: &str = include_str!("../../../data/mains/poids.txt");

impl Poids {
    /// Lit un fichier : une ligne `nom<TAB>gardée<TAB>arsenal` par carte,
    /// `#` pour les commentaires.
    pub fn lire(texte: &str) -> Result<Self, String> {
        let mut cartes = HashMap::new();
        for (num, ligne) in texte.lines().enumerate() {
            if ligne.trim().is_empty() || ligne.starts_with('#') {
                continue;
            }
            let morceaux: Vec<&str> = ligne.split('\t').collect();
            if morceaux.len() != 3 {
                return Err(format!("ligne {} : trois colonnes attendues", num + 1));
            }
            let lire = |s: &str| {
                s.trim()
                    .parse::<f32>()
                    .map_err(|e| format!("ligne {} : {e}", num + 1))
            };
            cartes.insert(
                morceaux[0].to_string(),
                (lire(morceaux[1])?, lire(morceaux[2])?),
            );
        }
        Ok(Poids { cartes })
    }

    pub fn par_defaut() -> &'static Poids {
        static P: OnceLock<Poids> = OnceLock::new();
        P.get_or_init(|| Poids::lire(POIDS_MAINS).expect("data/mains/poids.txt valide"))
    }

    /// Les poids rangés par carte de `db` (1 pour une carte inconnue).
    pub fn indexer(&self, db: &CardDb) -> Vec<(f32, f32)> {
        (0..db.len())
            .map(|i| {
                let c = CardId(i as u16);
                self.cartes
                    .get(&nom_carte(db, c))
                    .copied()
                    .unwrap_or((1.0, 1.0))
            })
            .collect()
    }
}

/// Tire une carte de `possibles` avec les poids `w`, et la retire.
pub(crate) fn tirer(
    possibles: &mut Vec<CardId>,
    w: impl Fn(CardId) -> f32,
    rng: &mut Rng,
) -> CardId {
    let total: f32 = possibles.iter().map(|&c| w(c).max(0.0)).sum();
    if total <= 0.0 {
        let k = rng.below(possibles.len() as u32) as usize;
        return possibles.swap_remove(k);
    }
    let mut x = (rng.next_u64() >> 11) as f32 / (1u64 << 53) as f32 * total;
    for k in 0..possibles.len() {
        x -= w(possibles[k]).max(0.0);
        if x <= 0.0 {
            return possibles.swap_remove(k);
        }
    }
    possibles.pop().expect("au moins une carte")
}

/// Comptes pour apprendre les poids (outil `mains-probables`).
#[derive(Clone, Debug, Default)]
pub struct Comptes {
    /// Par carte : (parmi les gardées, en arsenal face cachée, parmi les
    /// cartes cachées).
    pub par_carte: HashMap<String, [u64; 3]>,
    pub totaux: [u64; 3],
}

impl Comptes {
    /// Compte une position réelle vue par `moi` (le suivi de `moi` doit
    /// avoir observé la partie jusque-là).
    pub fn compter(&mut self, g: &GameState, moi: PlayerId, suivi: &Suivi) {
        let adv = moi.opponent();
        let ps = g.player(adv);
        let mut ajouter = |o: ObjectId, k: usize| {
            let n = nom_carte(&g.db, g.obj(o).card);
            self.par_carte.entry(n).or_default()[k] += 1;
            self.totaux[k] += 1;
        };
        for o in suivi.gardees(g, moi) {
            ajouter(o, 0);
        }
        if let Some(o) = ps.arsenal.filter(|&a| g.obj(a).face_down) {
            ajouter(o, 1);
        }
        for &o in ps.hand.iter().chain(ps.deck.iter()) {
            ajouter(o, 2);
        }
        if let Some(o) = ps.arsenal.filter(|&a| g.obj(a).face_down) {
            ajouter(o, 2);
        }
    }

    pub fn ajouter(&mut self, autre: &Comptes) {
        for (n, c) in &autre.par_carte {
            let e = self.par_carte.entry(n.clone()).or_default();
            for k in 0..3 {
                e[k] += c[k];
            }
        }
        for k in 0..3 {
            self.totaux[k] += autre.totaux[k];
        }
    }

    /// Le fichier de poids : rapport (fréquence parmi les gardées /
    /// fréquence parmi les cachées), lissé vers 1 (`lissage` observations
    /// fictives au rapport 1), borné entre 0,1 et 10.
    pub fn fichier(&self, lissage: f64) -> String {
        let mut noms: Vec<&String> = self.par_carte.keys().collect();
        noms.sort();
        let mut s = String::from(
            "# Poids des mains probables (crates/ai/src/mains_probables.rs).\n\
             # carte\tgardée\tarsenal : combien de fois plus souvent que le hasard.\n",
        );
        for n in noms {
            let c = self.par_carte[n];
            let f_cache = c[2] as f64 / self.totaux[2].max(1) as f64;
            let rapport = |k: usize| {
                let attendu = f_cache * self.totaux[k] as f64;
                ((c[k] as f64 + lissage) / (attendu + lissage)).clamp(0.1, 10.0)
            };
            s.push_str(&format!("{n}\t{:.3}\t{:.3}\n", rapport(0), rapport(1)));
        }
        s
    }
}

/// Poids par carte d'une base (gardée, arsenal), indexés par `CardId`.
pub type PoidsIndexes = Vec<(f32, f32)>;

/// Cache des poids indexés : (adresse des poids, adresse de la base).
type Cache = HashMap<(usize, usize), std::sync::Arc<PoidsIndexes>>;

/// Cache des poids indexés par base de cartes.
pub(crate) fn poids_indexes(p: &'static Poids, db: &CardDb) -> std::sync::Arc<PoidsIndexes> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let cle = (p as *const Poids as usize, db as *const CardDb as usize);
    let mut c = CACHE.get_or_init(Default::default).lock().expect("cache");
    c.entry(cle)
        .or_insert_with(|| std::sync::Arc::new(p.indexer(db)))
        .clone()
}
