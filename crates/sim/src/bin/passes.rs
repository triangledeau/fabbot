//! passes — combien de fois un bot passe-t-il tout son tour sans rien
//! jouer, et dans quelles positions ?
//!
//! Usage :
//!     cargo run --release -p fab-sim --bin passes -- [--bot b3]
//!         [--parties 2] [--decks ira,hala,...] [--seed 1] [--threads N]
//!         [--exemples 10] [--sortie fichier.tsv]
//!
//! Chaque paire de decks (dans les deux sens) joue `--parties` parties
//! `--bot` contre `--bot` (phase de side apprise). À chaque début de phase
//! d'action, on note : le héros, ses cartes en main + arsenal, s'il pouvait
//! jouer une carte ou activer quelque chose (arme, héros, équipement), et
//! s'il a passé tout de suite (tour passé sans rien jouer). Affiche la part
//! des tours passés, par héros et par nombre de cartes en main.

#[path = "commun/mod.rs"]
mod commun;

use commun::{debut_de_tour, lire_decks, table_side, Options};
use fab_ai::side::creer_side;
use fab_ai::{creer_agent, Agent};
use fab_engine::{CardDb, Choice, Decision, FormatConfig, GameState, ObjectId, PlayerId, Types};
use fab_match::{lancer_manche, preparer_manche};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Un début de tour noté.
#[derive(Clone)]
struct Note {
    heros: String,
    adverse: String,
    graine: u64,
    tour: u32,
    cartes: usize,
    /// Peut jouer une attaque (carte ou arme).
    peut_attaquer: bool,
    passe: bool,
    vies: (i32, i32),
    main: String,
    options: String,
}

struct Espion<F: FnMut(&GameState, &Decision) -> bool> {
    inner: Box<dyn Agent + Send>,
    debut: F,
    notes: Vec<Note>,
    adverse: String,
    graine: u64,
    /// Garder la position du début de ce tour (`--montrer`).
    garder: Option<u32>,
    gardee: Option<(GameState, Decision)>,
}

fn nom(g: &GameState, id: ObjectId) -> String {
    let d = g.def(id);
    match d.color {
        Some(c) => format!("{} ({:?})", d.name, c),
        None => d.name.clone(),
    }
}

fn est_attaque(g: &GameState, c: Choice) -> bool {
    match c {
        Choice::Play(o) => g.def(o).is_attack_card(),
        Choice::Activate(o, _) => g.def(o).types.has(Types::WEAPON),
        _ => false,
    }
}

impl<F: FnMut(&GameState, &Decision) -> bool> Agent for Espion<F> {
    fn name(&self) -> &str {
        "espion"
    }
    fn choose(&mut self, g: &GameState, d: &Decision) -> usize {
        let debut = (self.debut)(g, d);
        if debut && self.garder == Some(g.turn) {
            self.gardee = Some((g.clone(), d.clone()));
        }
        let i = self.inner.choose(g, d);
        if debut {
            let p = d.player;
            let ps = g.player(p);
            let mut main: Vec<String> = ps.hand.iter().map(|&o| nom(g, o)).collect();
            if let Some(a) = ps.arsenal {
                main.push(format!("[arsenal] {}", nom(g, a)));
            }
            let options: Vec<String> = d
                .options
                .iter()
                .map(|&c| match c {
                    Choice::Play(o) => format!("jouer {}", nom(g, o)),
                    Choice::Activate(o, k) => format!("activer {} ({k})", nom(g, o)),
                    Choice::Pass => "passer".into(),
                    c => format!("{c:?}"),
                })
                .collect();
            let adv = g.player(PlayerId(1 - p.0));
            self.notes.push(Note {
                heros: g.def(ps.hero).name.clone(),
                adverse: self.adverse.clone(),
                graine: self.graine,
                tour: g.turn,
                cartes: ps.hand.len() + ps.arsenal.is_some() as usize,
                peut_attaquer: d.options.iter().any(|&c| est_attaque(g, c)),
                passe: d.options[i] == Choice::Pass,
                vies: (ps.life, adv.life),
                main: main.join(", "),
                options: options.join(" | "),
            });
        }
        i
    }
}

fn partie(
    db: &Arc<CardDb>,
    table: &Arc<fab_ai::side::TableSide>,
    decks: [&commun::Deck; 2],
    bot: &str,
    graine: u64,
    garder: Option<u32>,
) -> (Vec<Note>, Option<(GameState, Decision)>) {
    let chooser = PlayerId((graine % 2) as u8);
    let mut s0 = creer_side("appris", db, Some(table.clone()), graine ^ 0x51DE).expect("side");
    let mut s1 = creer_side("appris", db, Some(table.clone()), graine ^ 0xE51D).expect("side");
    let taille = FormatConfig::silver_age().deck_size as usize;
    let Ok(m) = preparer_manche(
        db,
        [&decks[0].pool, &decks[1].pool],
        [&mut *s0, &mut *s1],
        chooser,
        taille,
    ) else {
        return (Vec::new(), None);
    };
    let Ok(mut g) = lancer_manche(db.clone(), &m, graine, 200) else {
        return (Vec::new(), None);
    };
    let mut a = Espion {
        inner: creer_agent(bot, graine ^ 0xA5A5).expect("bot"),
        debut: debut_de_tour(),
        notes: Vec::new(),
        adverse: decks[1].heros.clone(),
        graine,
        garder,
        gardee: None,
    };
    let mut b = Espion {
        inner: creer_agent(bot, graine ^ 0x5A5A).expect("bot"),
        debut: debut_de_tour(),
        notes: Vec::new(),
        adverse: decks[0].heros.clone(),
        graine,
        garder,
        gardee: None,
    };
    let _ = fab_ai::play_out(&mut g, [&mut a, &mut b], false);
    let mut v = a.notes;
    v.append(&mut b.notes);
    (v, a.gardee.or(b.gardee))
}

/// `--montrer graine:tour` : rejoue la partie, puis refait la recherche de
/// B3 au début de ce tour avec beaucoup d'itérations, pour chaque modèle de
/// `--modeles` (fichiers de poids ; `defaut` = `data/b3/evaluation.txt`).
fn montrer(o: &Options, quoi: &str) {
    let (graine, tour) = quoi.split_once(':').expect("--montrer graine:tour");
    let graine: u64 = graine.parse().expect("graine");
    let tour: u32 = tour.parse().expect("tour");
    let seed = o.nombre("--seed", 1);
    let bot = o.texte("--bot").unwrap_or("b3").to_string();
    let db = Arc::new(fab_cards::real::build());
    let table = table_side(&db);
    let decks = lire_decks(&db, o.texte("--decks"));
    let n = decks.len() as u64;
    let paire = (graine - seed) / 1000;
    let (i, j) = ((paire / n) as usize, (paire % n) as usize);
    let (_, gardee) = partie(
        &db,
        &table,
        [&decks[i], &decks[j]],
        &bot,
        graine,
        Some(tour),
    );
    let (g, d) = gardee.expect("position introuvable");
    let p = d.player;
    let ps = g.player(p);
    let adv = g.player(PlayerId(1 - p.0));
    println!(
        "{} ({} PV, deck {}) contre {} ({} PV, deck {}), tour {tour}",
        g.def(ps.hero).name,
        ps.life,
        ps.deck.len(),
        g.def(adv.hero).name,
        adv.life,
        adv.deck.len()
    );
    let main: Vec<String> = ps.hand.iter().map(|&x| nom(&g, x)).collect();
    println!("Main : {}", main.join(", "));
    if let Some(a) = ps.arsenal {
        println!("Arsenal : {}", nom(&g, a));
    }
    let iterations = o.nombre("--iterations", 3000) as u32;
    let cles = fab_ai::b2::cles_des_options(&g, &d);
    for m in o.texte("--modeles").unwrap_or("defaut").split(',') {
        let mut r = fab_ai::b2::ReglagesB2::b3();
        if m != "defaut" {
            r.modele = Some(fab_ai::b3::Modele::depuis_fichier(m).expect("modèle"));
        }
        if let Some(t) = o.texte("--tours") {
            r.tours_simules = Some(t.parse::<u32>().unwrap()).filter(|&t| t > 0);
        }
        let mut a = fab_ai::IsmctsAgent::avec(graine ^ 77, r);
        a.preparer(&g);
        a.iterer(&g, p, iterations);
        println!("\nModèle {m} ({iterations} itérations) :");
        for (st, &(_, k)) in a.racine(&cles).iter().zip(&cles) {
            let txt = match d.options[k] {
                Choice::Play(x) => format!("jouer {}", nom(&g, x)),
                Choice::Activate(x, q) => format!("activer {} ({q})", nom(&g, x)),
                Choice::Pass => "passer".into(),
                c => format!("{c:?}"),
            };
            println!(
                "  {:<45} {:>5} visites, {:.1} %",
                txt,
                st.visites,
                100.0 * st.gains / st.visites.max(1) as f32
            );
        }
    }
}

fn main() {
    let o = Options::lire();
    if let Some(q) = o.texte("--montrer") {
        montrer(&o, q);
        return;
    }
    let bot = o.texte("--bot").unwrap_or("b3").to_string();
    let parties = o.nombre("--parties", 2);
    let seed = o.nombre("--seed", 1);
    let threads = o.threads();
    let exemples = o.nombre("--exemples", 10) as usize;
    let db = Arc::new(fab_cards::real::build());
    let table = table_side(&db);
    let decks = Arc::new(lire_decks(&db, o.texte("--decks")));
    let n = decks.len();
    let mut travaux: Vec<(usize, usize, u64)> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            for k in 0..parties {
                let graine = seed.wrapping_add(((i * n + j) as u64) * 1000 + k);
                travaux.push((i, j, graine));
            }
        }
    }
    let travaux = Arc::new(travaux);
    let suivant = Arc::new(AtomicU64::new(0));
    let toutes = Arc::new(Mutex::new(Vec::<Note>::new()));
    let debut = std::time::Instant::now();
    let mut fils = Vec::new();
    for _ in 0..threads {
        let (db, table, decks, travaux, suivant, toutes) = (
            db.clone(),
            table.clone(),
            decks.clone(),
            travaux.clone(),
            suivant.clone(),
            toutes.clone(),
        );
        let bot = bot.clone();
        fils.push(std::thread::spawn(move || loop {
            let k = suivant.fetch_add(1, Ordering::Relaxed) as usize;
            let Some(&(i, j, graine)) = travaux.get(k) else {
                break;
            };
            let (v, _) = partie(&db, &table, [&decks[i], &decks[j]], &bot, graine, None);
            toutes.lock().unwrap().extend(v);
            if (k + 1).is_multiple_of(20) {
                eprintln!(
                    "{} / {} parties ({:.0} s)",
                    k + 1,
                    travaux.len(),
                    debut.elapsed().as_secs_f32()
                );
            }
        }));
    }
    for f in fils {
        f.join().unwrap();
    }
    let notes = toutes.lock().unwrap().clone();
    println!(
        "Bot {bot}, {} parties, {} débuts de tour, {:.0} s",
        travaux.len(),
        notes.len(),
        debut.elapsed().as_secs_f32()
    );
    // Par héros.
    let mut par: BTreeMap<String, [u64; 6]> = BTreeMap::new();
    for x in &notes {
        let e = par.entry(x.heros.clone()).or_default();
        e[0] += 1;
        e[1] += x.passe as u64;
        e[2] += (x.passe && x.peut_attaquer) as u64;
        e[3] += (x.passe && x.peut_attaquer && x.cartes >= 4) as u64;
        e[4] += x.peut_attaquer as u64;
        e[5] += (x.cartes >= 4 && x.peut_attaquer) as u64;
    }
    println!("\n| Héros | Tours | Passés | Passés en pouvant attaquer | … avec 4 cartes ou plus |");
    println!("|---|---|---|---|---|");
    let mut tot = [0u64; 6];
    for (h, e) in &par {
        for k in 0..6 {
            tot[k] += e[k];
        }
        ligne(h, e);
    }
    ligne("Total", &tot);
    // Par nombre de cartes.
    let mut parc: BTreeMap<usize, [u64; 3]> = BTreeMap::new();
    for x in &notes {
        let e = parc.entry(x.cartes).or_default();
        e[0] += x.peut_attaquer as u64;
        e[1] += (x.passe && x.peut_attaquer) as u64;
    }
    println!("\n| Cartes (main + arsenal) | Tours où il peut attaquer | Passés |");
    println!("|---|---|---|");
    for (c, e) in &parc {
        println!(
            "| {c} | {} | {} ({:.1} %) |",
            e[0],
            e[1],
            100.0 * e[1] as f64 / e[0].max(1) as f64
        );
    }
    // Exemples.
    let passes: Vec<&Note> = notes
        .iter()
        .filter(|x| x.passe && x.peut_attaquer && x.cartes >= 4)
        .collect();
    println!("\nExemples (passe avec 4 cartes ou plus en pouvant attaquer) :");
    let pas = (passes.len() / exemples.max(1)).max(1);
    for x in passes.iter().step_by(pas).take(exemples) {
        println!(
            "- {} contre {} (graine {}, tour {}, vies {} / {}) : main {} ; options : {}",
            x.heros, x.adverse, x.graine, x.tour, x.vies.0, x.vies.1, x.main, x.options
        );
    }
    if let Some(f) = o.texte("--sortie") {
        let mut s = String::from("heros\tadverse\tgraine\ttour\tcartes\tpeut_attaquer\tpasse\tvie\tvie_adverse\tmain\toptions\n");
        for x in &notes {
            s += &format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                x.heros,
                x.adverse,
                x.graine,
                x.tour,
                x.cartes,
                x.peut_attaquer,
                x.passe,
                x.vies.0,
                x.vies.1,
                x.main,
                x.options
            );
        }
        std::fs::write(f, s).expect("écriture");
    }
}

fn ligne(h: &str, e: &[u64; 6]) {
    let pc = |a: u64, b: u64| 100.0 * a as f64 / b.max(1) as f64;
    println!(
        "| {h} | {} | {} ({:.1} %) | {} ({:.1} % des tours où il peut attaquer) | {} ({:.1} %) |",
        e[0],
        e[1],
        pc(e[1], e[0]),
        e[2],
        pc(e[2], e[4]),
        e[3],
        pc(e[3], e[5])
    );
}
