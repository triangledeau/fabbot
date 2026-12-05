//! mains-probables — apprend les poids des mains probables
//! (`crates/ai/src/mains_probables.rs`) sur des parties d'auto-jeu.
//!
//! Usage :
//!     cargo run --release -p fab-sim --bin mains-probables -- [--bot b3]
//!         [--parties 2] [--decks ira,hala,...] [--seed 1] [--threads N]
//!         [--lissage 20] [--sortie data/mains/poids.txt]
//!
//! Chaque paire de decks (dans les deux sens) joue `--parties` parties
//! `--bot` contre `--bot`. À chaque décision d'un joueur, on suit la main
//! adverse comme le ferait le bot (cartes gardées pendant un tour adverse),
//! puis on compte, dans la **vraie** partie, quelles cartes sont gardées,
//! en arsenal face cachée, et cachées en tout. Le poids d'une carte est le
//! rapport entre sa fréquence parmi les gardées (ou en arsenal) et sa
//! fréquence parmi les cartes cachées.

#[path = "commun/mod.rs"]
mod commun;

use commun::{lire_decks, partie_avec_positions, table_side, Options};
use fab_ai::mains_probables::{Comptes, Suivi};
use fab_engine::{Decision, GameState, PlayerId};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

fn main() {
    let o = Options::lire();
    let bot = o.texte("--bot").unwrap_or("b3").to_string();
    let parties = o.nombre("--parties", 2);
    let graine0 = o.nombre("--seed", 1);
    let threads = o.threads();
    let lissage = o
        .texte("--lissage")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20.0);
    let sortie = o
        .texte("--sortie")
        .unwrap_or("data/mains/poids.txt")
        .to_string();
    let db = Arc::new(fab_cards::real::build());
    let decks = lire_decks(&db, o.texte("--decks"));
    let table = table_side(&db);
    let n = decks.len() as u64;
    let total = n * n * parties;
    println!("mains-probables : {bot} contre {bot}, {total} parties, {threads} threads");
    let suivant = AtomicU64::new(0);
    let comptes = Mutex::new(Comptes::default());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let job = suivant.fetch_add(1, Ordering::Relaxed);
                if job >= total {
                    break;
                }
                let case = job / parties;
                let (a, b) = ((case / n) as usize, (case % n) as usize);
                let graine = graine0.wrapping_mul(1_000_003).wrapping_add(job);
                let local = Rc::new(RefCell::new(Comptes::default()));
                let espion = |p: u8| {
                    let local = local.clone();
                    let mut suivi = Suivi::default();
                    move |g: &GameState, d: &Decision| {
                        let moi = PlayerId(p);
                        if d.player == moi {
                            suivi.observer(g, moi);
                            local.borrow_mut().compter(g, moi, &suivi);
                        }
                        false
                    }
                };
                let r = partie_avec_positions(
                    &db,
                    &table,
                    [&decks[a].pool, &decks[b].pool],
                    &bot,
                    graine,
                    [espion(0), espion(1)],
                );
                if let Err(e) = r {
                    eprintln!("graine {graine} : {e}");
                }
                comptes.lock().unwrap().ajouter(&local.borrow());
            });
        }
    });
    let c = comptes.into_inner().unwrap();
    println!(
        "Positions : {} cartes gardées, {} en arsenal, {} cachées",
        c.totaux[0], c.totaux[1], c.totaux[2]
    );
    std::fs::write(&sortie, c.fichier(lissage)).expect("écriture");
    println!("Poids écrits dans {sortie}");
}
