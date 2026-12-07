//! deux-tours — diagnostic des victoires forcées en deux tours
//! (`fab_ai::fin_exacte::victoire_forcee`).
//!
//! Usage :
//!     cargo run --release -p fab-sim --bin deux-tours -- [--parties 40]
//!         [--bot b3] [--reglages m16n200000f5000p300] [--decks ira,hala,...]
//!         [--seed 1] [--threads N]
//!
//! Joue `--parties` parties `--bot` contre `--bot` et garde le début de la
//! phase d'action de chaque tour. Pour chaque position, le solveur cherche :
//! 1. une victoire forcée **ce tour** ;
//! 2. sinon, une victoire forcée **avant la fin de mon tour suivant**
//!    (l'adversaire joue tout son tour au mieux entre les deux).
//!
//! Puis il regarde ce que le bot a fait : a-t-il gagné avant la fin de son
//! tour suivant ? plus tard ? perdu ? Une victoire forcée en deux tours que
//! le bot ne convertit pas est un coup que le solveur pourrait gagner.

#[path = "commun/mod.rs"]
mod commun;

use commun::{debut_de_tour, heros, lire_decks, partie_avec_positions_et_fin, table_side, Options};
use fab_ai::fin_exacte::{victoire_forcee, ReglagesExact, Verdict};
use fab_ai::{bot_connu, HeuristicAgent};
use fab_cards::real;
use fab_engine::{Outcome, Rng};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// Une position examinée.
struct Ligne {
    graine: u64,
    tour: u32,
    heros: String,
    adverse: String,
    vie_adverse: i32,
    /// Verdict ce tour, puis en deux tours (si pas gagné ce tour).
    un: Verdict,
    deux: Option<Verdict>,
    exhaustif: bool,
    secondes: f64,
    noeuds: u64,
    /// Le joueur actif a gagné la partie, et à quel tour.
    gagne: bool,
    fin: u32,
}

fn main() {
    let o = Options::lire();
    let parties = o.nombre("--parties", 40);
    let seed0 = o.nombre("--seed", 1);
    let threads = o.threads();
    let bot = o.texte("--bot").unwrap_or("b3").to_lowercase();
    // Positions examinées : adversaire à `--vie-max` PV au plus.
    let vie_max = o.nombre("--vie-max", 40) as i32;
    if !bot_connu(&bot) {
        eprintln!("bot inconnu « {bot} »");
        std::process::exit(2);
    }
    let reglages = match o.texte("--reglages") {
        Some(t) => ReglagesExact::depuis_nom(t).unwrap_or_else(|| {
            eprintln!("réglages illisibles « {t} »");
            std::process::exit(2)
        }),
        None => ReglagesExact {
            budget: 200_000,
            ..ReglagesExact::default()
        },
    };
    let db = std::sync::Arc::new(real::build());
    let table = table_side(&db);
    let decks = lire_decks(&db, o.texte("--decks"));
    let n = decks.len() as u64;
    println!(
        "deux-tours — {parties} parties {bot} contre {bot} ({n} decks), réglages {reglages:?}, \
         {threads} threads, graine {seed0}"
    );
    let debut = Instant::now();
    let suivant = AtomicU64::new(0);
    let fini = AtomicU64::new(0);
    let tous: Mutex<Vec<Ligne>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            let (db, table, decks, bot, reglages) = (&db, &table, &decks, &bot, &reglages);
            let (suivant, fini, tous) = (&suivant, &fini, &tous);
            s.spawn(move || loop {
                let k = suivant.fetch_add(1, Ordering::Relaxed);
                if k >= parties {
                    break;
                }
                let paire = k % (n * n);
                let (i, j) = ((paire / n) as usize, (paire % n) as usize);
                let graine = seed0.wrapping_mul(1_000_003).wrapping_add(k);
                let pools = [&decks[i].pool, &decks[j].pool];
                let (positions, fin) = match partie_avec_positions_et_fin(
                    db,
                    table,
                    pools,
                    bot,
                    graine,
                    [debut_de_tour(), debut_de_tour()],
                ) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("ERREUR partie graine {graine} : {e}");
                        continue;
                    }
                };
                let mut rng = Rng::new(graine ^ 0xD2D2);
                let mut b1 = HeuristicAgent::new();
                let mut v = Vec::new();
                for g in &positions {
                    let moi = g.turn_player;
                    if g.player(moi.opponent()).life > vie_max {
                        continue;
                    }
                    let t = Instant::now();
                    let (un, n1, ex1) = victoire_forcee(g, moi, 0, reglages, &mut rng, &mut b1);
                    let (deux, n2, ex2) = if un == Verdict::Gagne {
                        (None, 0, false)
                    } else {
                        let (d, n, e) = victoire_forcee(g, moi, 2, reglages, &mut rng, &mut b1);
                        (Some(d), n, e)
                    };
                    v.push(Ligne {
                        graine,
                        tour: g.turn,
                        heros: heros(g, moi),
                        adverse: heros(g, moi.opponent()),
                        vie_adverse: g.player(moi.opponent()).life,
                        un,
                        deux,
                        exhaustif: if deux.is_some() { ex2 } else { ex1 },
                        secondes: t.elapsed().as_secs_f64(),
                        noeuds: n1 + n2,
                        gagne: matches!(fin.outcome, Some(Outcome::Winner(p)) if p == moi),
                        fin: fin.turn,
                    });
                }
                tous.lock().unwrap().extend(v);
                let f = fini.fetch_add(1, Ordering::Relaxed) + 1;
                eprintln!(
                    "… {f}/{parties} parties, {:.0} s",
                    debut.elapsed().as_secs_f64()
                );
            });
        }
    });
    let mut tous = tous.into_inner().unwrap();
    tous.sort_by_key(|l| (l.graine, l.tour));
    let secs = debut.elapsed().as_secs_f64();
    let compte = |f: &dyn Fn(&Ligne) -> bool| tous.iter().filter(|l| f(l)).count();
    let un = compte(&|l| l.un == Verdict::Gagne);
    let un_converti = compte(&|l| l.un == Verdict::Gagne && l.gagne && l.fin == l.tour);
    let deux = compte(&|l| l.deux == Some(Verdict::Gagne));
    let deux_converti =
        compte(&|l| l.deux == Some(Verdict::Gagne) && l.gagne && l.fin <= l.tour + 2);
    let deux_plus_tard =
        compte(&|l| l.deux == Some(Verdict::Gagne) && l.gagne && l.fin > l.tour + 2);
    let deux_perdu = compte(&|l| l.deux == Some(Verdict::Gagne) && !l.gagne);
    let deux_inconnu = compte(&|l| l.deux == Some(Verdict::Inconnu));
    let deux_exh = compte(&|l| l.deux == Some(Verdict::Gagne) && l.exhaustif);
    let temps: f64 = tous.iter().map(|l| l.secondes).sum();
    let max = tous.iter().map(|l| l.secondes).fold(0.0, f64::max);
    let noeuds: u64 = tous.iter().map(|l| l.noeuds).sum();
    println!(
        "\nDurée : {secs:.0} s, {} positions (début de tour)",
        tous.len()
    );
    println!("Victoire forcée ce tour : {un} (le bot l'a jouée : {un_converti})");
    println!(
        "Victoire forcée en deux tours (pas ce tour) : {deux}, dont {deux_exh} sur toutes les \
         mains adverses ; le bot a gagné avant la fin de son tour suivant : {deux_converti}, \
         plus tard : {deux_plus_tard}, a perdu : {deux_perdu}"
    );
    println!("Budget atteint sur deux tours : {deux_inconnu}");
    println!(
        "Temps du solveur : {temps:.0} s en tout, {:.2} s par position en moyenne, {max:.1} s au \
         plus ; {noeuds} noeuds",
        temps / tous.len().max(1) as f64
    );
    println!("\nVictoires forcées en deux tours :");
    for l in tous.iter().filter(|l| l.deux == Some(Verdict::Gagne)) {
        println!(
            "- graine {}, tour {}, {} contre {} ({} PV) : {} au tour {}{}",
            l.graine,
            l.tour,
            l.heros,
            l.adverse,
            l.vie_adverse,
            if l.gagne { "gagnée" } else { "PERDUE" },
            l.fin,
            if l.exhaustif {
                ""
            } else {
                " (mondes au hasard)"
            }
        );
    }
}
