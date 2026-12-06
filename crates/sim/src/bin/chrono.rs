//! `chrono` : temps de réflexion du bot par décision, comme dans l'appli
//! (une partie à la fois, un seul fil).
//!
//!     cargo run --release -p fab-sim --bin chrono -- --bots b3c,b3 --parties 4 [--decks ira,hala]
//!
//! Chaque bot joue les deux côtés de `--parties` parties tirées au hasard
//! parmi les paires de decks ; seules les décisions à plusieurs options
//! comptent. Affiche la médiane, le 9e décile, le maximum et le temps du
//! bot sur une partie entière.

#[path = "commun/mod.rs"]
mod commun;

use commun::{lire_decks, table_side, Options};
use fab_ai::side::creer_side;
use fab_ai::{creer_agent, Agent};
use fab_engine::{Decision, FormatConfig, GameState, PlayerId};
use fab_match::{lancer_manche, preparer_manche};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Chrono {
    inner: Box<dyn Agent + Send>,
    temps: Vec<Duration>,
}

impl Agent for Chrono {
    fn name(&self) -> &str {
        "chrono"
    }
    fn choose(&mut self, g: &GameState, d: &Decision) -> usize {
        let t = Instant::now();
        let i = self.inner.choose(g, d);
        if d.options.len() > 1 {
            self.temps.push(t.elapsed());
        }
        i
    }
}

fn main() {
    let o = Options::lire();
    let bots: Vec<String> = o
        .texte("--bots")
        .unwrap_or("b3c,b3")
        .split(',')
        .map(String::from)
        .collect();
    let parties = o.nombre("--parties", 4);
    let seed = o.nombre("--seed", 1);
    let db = Arc::new(fab_cards::real::build());
    let table = table_side(&db);
    let decks = lire_decks(&db, o.texte("--decks"));
    let n = decks.len() as u64;
    let taille = FormatConfig::silver_age().deck_size as usize;
    for bot in &bots {
        let mut tous = Vec::new();
        let mut par_partie = Vec::new();
        for k in 0..parties {
            let graine = seed.wrapping_add(k * 7919);
            let (i, j) = (((graine / n) % n) as usize, (graine % n) as usize);
            let chooser = PlayerId((graine % 2) as u8);
            let mut s0 = creer_side("appris", &db, Some(table.clone()), graine ^ 0x51DE).unwrap();
            let mut s1 = creer_side("appris", &db, Some(table.clone()), graine ^ 0xE51D).unwrap();
            let Ok(m) = preparer_manche(
                &db,
                [&decks[i].pool, &decks[j].pool],
                [&mut *s0, &mut *s1],
                chooser,
                taille,
            ) else {
                continue;
            };
            let Ok(mut g) = lancer_manche(db.clone(), &m, graine, 200) else {
                continue;
            };
            let mut a = Chrono {
                inner: creer_agent(bot, graine ^ 0xA5A5).expect("bot inconnu"),
                temps: Vec::new(),
            };
            let mut b = Chrono {
                inner: creer_agent(bot, graine ^ 0x5A5A).expect("bot inconnu"),
                temps: Vec::new(),
            };
            let _ = fab_ai::play_out(&mut g, [&mut a, &mut b], false);
            for c in [&a, &b] {
                par_partie.push(c.temps.iter().sum::<Duration>());
            }
            println!(
                "{bot} : {} contre {}, {} et {} décisions",
                decks[i].heros,
                decks[j].heros,
                a.temps.len(),
                b.temps.len()
            );
            tous.append(&mut a.temps);
            tous.append(&mut b.temps);
        }
        tous.sort();
        par_partie.sort();
        let q = |v: &[Duration], f: f64| v[((v.len() - 1) as f64 * f) as usize].as_secs_f64();
        println!(
            "== {bot} : {} décisions ; médiane {:.2} s, 9e décile {:.2} s, max {:.2} s ; \
             temps du bot par partie : médiane {:.0} s, max {:.0} s",
            tous.len(),
            q(&tous, 0.5),
            q(&tous, 0.9),
            q(&tous, 1.0),
            q(&par_partie, 0.5),
            q(&par_partie, 1.0),
        );
    }
}
