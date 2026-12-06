//! fin-exacte — mesure du solveur de fin de partie (`fab_ai::fin_exacte`).
//!
//! Usage :
//!     cargo run --release -p fab-sim --bin fin-exacte -- [--parties 162]
//!         [--bot exact] [--contre b3] [--comparer] [--decks ira,hala,...]
//!         [--seed 1] [--threads N]
//!
//! Joue `--parties` parties `--bot` (un bot `exact…`, voir
//! `fab_ai::creer_agent`) contre `--contre`, en parcourant les paires de
//! decks ; chaque paire est jouée deux fois avec la même graine, le bot
//! `exact` de chaque côté (parties appariées). Affiche :
//! - le score du bot `exact` (victoires, nulles) et l'écart d'Elo ;
//! - combien de décisions de son tour le solveur a examinées, combien ont
//!   passé le filtre coopératif, combien ont été prouvées gagnantes ;
//! - avec `--comparer`, combien de ces décisions B3 aurait jouées
//!   autrement ;
//! - les **preuves démenties** : tours où une décision a été prouvée
//!   gagnante mais où la partie n'a pas été gagnée ce tour-là (main
//!   adverse jamais imaginée, ou stratégie qui dépendait de la main
//!   imaginée) ; elles doivent rester rares ;
//! - le temps passé dans le solveur.

#[path = "commun/mod.rs"]
mod commun;

use commun::{heros, lire_decks, table_side, Options};
use fab_ai::fin_exacte::{ExactAgent, ReglagesExact, StatsExact};
use fab_ai::side::creer_side;
use fab_ai::{bot_connu, creer_agent, Agent};
use fab_cards::real;
use fab_engine::{FormatConfig, Outcome, PlayerId};
use fab_match::{lancer_manche, preparer_manche};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Default)]
struct Bilan {
    parties: u64,
    victoires: u64,
    nulles: u64,
    stats: StatsExact,
    tours_prouves: u64,
    dementis: Vec<String>,
    secondes_parties: f64,
    /// Par partie : (deck du bot exact, deck adverse, tour de la fin, premier
    /// tour prouvé, partie gagnée).
    parties_detail: Vec<(usize, usize, u32, Option<u32>, bool)>,
}

fn lire_exact(nom: &str) -> Option<(ReglagesExact, String)> {
    let r = nom.strip_prefix("exact")?;
    let (r, interne) = match r.split_once('+') {
        Some((r, i)) => (r, i.to_string()),
        None => (r, "b3".to_string()),
    };
    let r = match r.strip_prefix('-') {
        Some(t) => ReglagesExact::depuis_nom(t)?,
        None if r.is_empty() => ReglagesExact::default(),
        None => return None,
    };
    Some((r, interne))
}

fn main() {
    let o = Options::lire();
    let parties = o.nombre("--parties", 162);
    let seed0 = o.nombre("--seed", 1);
    let threads = o.threads();
    let bot = o.texte("--bot").unwrap_or("exact").to_lowercase();
    let contre = o.texte("--contre").unwrap_or("b3").to_lowercase();
    let comparer = o.drapeau("--comparer");
    let Some((reglages, interne)) = lire_exact(&bot) else {
        eprintln!("--bot : bot « exact… » attendu, pas « {bot} »");
        std::process::exit(2);
    };
    if !bot_connu(&interne) || !bot_connu(&contre) {
        eprintln!("bot inconnu");
        std::process::exit(2);
    }
    let db = std::sync::Arc::new(real::build());
    let table = table_side(&db);
    let decks = lire_decks(&db, o.texte("--decks"));
    let n = decks.len() as u64;
    println!(
        "fin-exacte — {parties} parties {bot} contre {contre} ({n} decks), réglages {reglages:?}, \
         {threads} threads, graine {seed0}"
    );
    let debut = Instant::now();
    let suivant = AtomicU64::new(0);
    let fini = AtomicU64::new(0);
    let bilan = Mutex::new(Bilan::default());
    std::thread::scope(|s| {
        for _ in 0..threads {
            let (db, table, decks, contre, interne) = (&db, &table, &decks, &contre, &interne);
            let (suivant, fini, bilan) = (&suivant, &fini, &bilan);
            s.spawn(move || loop {
                let k = suivant.fetch_add(1, Ordering::Relaxed);
                if k >= parties {
                    break;
                }
                let paire = (k / 2) % (n * n);
                let (i, j) = ((paire / n) as usize, (paire % n) as usize);
                let graine = seed0.wrapping_mul(1_000_003).wrapping_add(k / 2);
                // Le bot exact joue le joueur `siege`.
                let siege = PlayerId((k % 2) as u8);
                let t0 = Instant::now();
                let chooser = PlayerId((graine % 2) as u8);
                let mut s0 =
                    creer_side("appris", db, Some(table.clone()), graine ^ 0x51DE).expect("side");
                let mut s1 =
                    creer_side("appris", db, Some(table.clone()), graine ^ 0xE51D).expect("side");
                let taille = FormatConfig::silver_age().deck_size as usize;
                let pools = [&decks[i].pool, &decks[j].pool];
                let Ok(m) = preparer_manche(db, pools, [&mut *s0, &mut *s1], chooser, taille)
                else {
                    eprintln!("ERREUR side graine {graine}");
                    continue;
                };
                let Ok(mut g) = lancer_manche(db.clone(), &m, graine, 200) else {
                    eprintln!("ERREUR manche graine {graine}");
                    continue;
                };
                let mut exact = ExactAgent::new(
                    graine ^ 0xE7AC,
                    reglages,
                    creer_agent(interne, graine ^ 0xA5A5).expect("bot"),
                );
                exact.comparer = comparer;
                let mut autre = creer_agent(contre, graine ^ 0x5A5A).expect("bot");
                let r = if siege.0 == 0 {
                    fab_ai::play_out(&mut g, [&mut exact as &mut dyn Agent, &mut *autre], false)
                } else {
                    fab_ai::play_out(&mut g, [&mut *autre, &mut exact as &mut dyn Agent], false)
                };
                if let Err(e) = r {
                    eprintln!("ERREUR partie graine {graine} : {e}");
                    continue;
                }
                let gagne = matches!(g.outcome, Some(Outcome::Winner(p)) if p == siege);
                let nulle = !matches!(g.outcome, Some(Outcome::Winner(_)));
                let mut b = bilan.lock().unwrap();
                b.parties += 1;
                b.victoires += gagne as u64;
                b.nulles += nulle as u64;
                b.secondes_parties += t0.elapsed().as_secs_f64();
                let st = exact.stats;
                b.stats.decisions += st.decisions;
                b.stats.filtre_passe += st.filtre_passe;
                b.stats.prouvees += st.prouvees;
                b.stats.differentes_de_b3 += st.differentes_de_b3;
                b.stats.noeuds += st.noeuds;
                b.stats.budget_atteint += st.budget_atteint;
                b.stats.exhaustives += st.exhaustives;
                b.stats.mondes_prouves += st.mondes_prouves;
                b.stats.secondes += st.secondes;
                b.tours_prouves += exact.tours_prouves.len() as u64;
                let (de, da) = if siege.0 == 0 { (i, j) } else { (j, i) };
                b.parties_detail.push((
                    de,
                    da,
                    g.turn,
                    exact.tours_prouves.first().copied(),
                    gagne,
                ));
                for &t in &exact.tours_prouves {
                    if !(gagne && g.turn == t) {
                        b.dementis.push(format!(
                            "graine {graine}, siège {}, {} contre {}, tour {t} (fin : tour {}, {})",
                            siege.0 + 1,
                            heros(&g, siege),
                            heros(&g, siege.opponent()),
                            g.turn,
                            if gagne { "gagnée" } else { "pas gagnée" }
                        ));
                    }
                }
                drop(b);
                let f = fini.fetch_add(1, Ordering::Relaxed) + 1;
                if f % 10 == 0 || f == parties {
                    eprintln!(
                        "… {f}/{parties} parties, {:.0} s",
                        debut.elapsed().as_secs_f64()
                    );
                }
            });
        }
    });
    let b = bilan.into_inner().unwrap();
    let secs = debut.elapsed().as_secs_f64();
    let np = b.parties.max(1) as f64;
    let score = (b.victoires as f64 + 0.5 * b.nulles as f64) / np;
    let et = (score * (1.0 - score) / np).sqrt();
    let elo = |p: f64| -400.0 * (1.0 / p.clamp(1e-6, 1.0 - 1e-6) - 1.0).log10();
    println!("\nDurée : {secs:.0} s");
    println!(
        "Score de {bot} contre {contre} : {:.1} % sur {} parties ({} victoires, {} nulles), \
         Elo {:+.0} (de {:+.0} à {:+.0})",
        100.0 * score,
        b.parties,
        b.victoires,
        b.nulles,
        elo(score),
        elo(score - 1.96 * et),
        elo(score + 1.96 * et)
    );
    let st = b.stats;
    println!(
        "Décisions de son tour examinées : {} ; filtre passé : {} ; prouvées gagnantes : {} \
         ({} tours) ; budget atteint sans preuve : {}",
        st.decisions, st.filtre_passe, st.prouvees, b.tours_prouves, st.budget_atteint
    );
    println!(
        "Preuves sur toutes les mains adverses (à profil près) : {} sur {} ({} mondes vérifiés)",
        st.exhaustives, st.prouvees, st.mondes_prouves
    );
    if comparer {
        println!(
            "Décisions prouvées où B3 aurait joué autre chose : {}",
            st.differentes_de_b3
        );
    }
    println!(
        "Temps du solveur : {:.1} s sur {:.0} s de parties ({:.1} %), {:.2} ms par décision \
         examinée, {} noeuds",
        st.secondes,
        b.secondes_parties,
        100.0 * st.secondes / b.secondes_parties.max(1e-9),
        1000.0 * st.secondes / st.decisions.max(1) as f64,
        st.noeuds
    );
    afficher_tours(&b, &decks);
    println!("Preuves démenties : {}", b.dementis.len());
    for d in &b.dementis {
        println!("- {d}");
    }
}

/// Longueur des parties et tour de la première preuve, en tout et par deck
/// du bot exact.
fn afficher_tours(b: &Bilan, decks: &[commun::Deck]) {
    let mediane = |mut v: Vec<u32>| -> String {
        if v.is_empty() {
            return "–".into();
        }
        v.sort_unstable();
        v[v.len() / 2].to_string()
    };
    let ligne = |nom: &str, ps: Vec<&(usize, usize, u32, Option<u32>, bool)>| {
        let fins: Vec<u32> = ps.iter().map(|p| p.2).collect();
        let gagnees = ps.iter().filter(|p| p.4).count();
        let prouvees: Vec<u32> = ps.iter().filter_map(|p| p.3).collect();
        let avance: Vec<u32> = ps
            .iter()
            .filter_map(|p| p.3.map(|t| p.2.saturating_sub(t)))
            .collect();
        format!(
            "| {nom} | {} | {} | {} | {} ({:.0} % des victoires) | {} | {} |",
            ps.len(),
            mediane(fins),
            gagnees,
            prouvees.len(),
            100.0 * prouvees.len() as f64 / gagnees.max(1) as f64,
            mediane(prouvees),
            avance.iter().filter(|&&a| a > 0).count()
        )
    };
    println!(
        "\nTours comptés comme le moteur : chaque tour de joueur compte 1 (le tour 9 est le 5e tour \
         du premier joueur).\n"
    );
    println!(
        "| deck du bot exact | parties | tour de fin (médiane) | victoires | victoires prouvées \
         | 1er tour prouvé (médiane) | preuves avant le dernier tour |\n|---|---|---|---|---|---|---|"
    );
    println!("{}", ligne("tous", b.parties_detail.iter().collect()));
    for (k, d) in decks.iter().enumerate() {
        println!(
            "{}",
            ligne(
                &d.heros,
                b.parties_detail.iter().filter(|p| p.0 == k).collect()
            )
        );
    }
    // Répartition du tour de fin et du tour de la première preuve.
    let mut fins = std::collections::BTreeMap::<u32, (u32, u32)>::new();
    for p in &b.parties_detail {
        fins.entry(p.2).or_default().0 += 1;
        if let Some(t) = p.3 {
            fins.entry(t).or_default().1 += 1;
        }
    }
    println!("\n| tour | parties finies à ce tour | premières preuves à ce tour |\n|---|---|---|");
    for (t, (f, pr)) in fins {
        println!("| {t} | {f} | {pr} |");
    }
}
