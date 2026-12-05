//! imitation — récolte des choix de B3 et apprentissage de la politique qui
//! l'imite (chantier 3, `fab_ai::imitation`).
//!
//! Récolte (parties `--bot` contre lui-même, toutes les paires de decks,
//! side appris ; chaque décision à plusieurs options est écrite avec le
//! choix du bot) :
//!
//!     cargo run --release -p fab-sim --bin imitation -- --recolter
//!         --parties 4 [--bot b3] [--seed 1] [--threads N]
//!         --sortie resultats/imitation/recolte-1.bin
//!
//! Sans `--seed`, la graine est le numéro du jour (une nuit = des parties
//! nouvelles) ; si `--sortie` est un dossier, le fichier s'appelle
//! `recolte-<graine>.bin`.
//!
//! Sans `--seed`, la graine est le numéro du jour (une nuit = des parties
//! nouvelles) ; si `--sortie` est un dossier, le fichier s'appelle
//! `recolte-<graine>.bin`.
//!
//! Le fichier est écrit au fil des parties (une partie interrompue est
//! perdue, les autres restent) ; `--parties` est le nombre de parties par
//! paire de decks.
//!
//! Apprentissage (une partie sur 10 gardée pour le test) :
//!
//!     cargo run --release -p fab-sim --bin imitation -- --apprendre
//!         recolte-1.bin recolte-2.bin ... --sortie politique.txt
//!         [--epoques 8] [--pas 0.05] [--lambda 1]
//!
//! Le programme affiche, par type de décision, la part des choix de B3 que
//! la politique apprise retrouve, contre la part que B1 retrouve.

mod commun;

use commun::{lire_decks, table_side, Options};
use fab_ai::b1::HeuristicAgent;
use fab_ai::imitation::{self, Exemple, TYPES_DECISION};
use fab_ai::side::{creer_side, nom_carte};
use fab_ai::{creer_agent, Agent};
use fab_cards::real;
use fab_engine::{CardDb, CardId, FormatConfig, PlayerId};
use fab_match::{lancer_manche, preparer_manche};
use std::collections::HashMap;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const MAGIE: &[u8; 8] = b"FABIMIT1";

fn main() {
    let o = Options::lire();
    if o.drapeau("--recolter") {
        recolter(&o);
    } else if o.drapeau("--apprendre") {
        apprendre(&o);
    } else {
        eprintln!("--recolter ou --apprendre (voir l'en-tête de crates/sim/src/bin/imitation.rs)");
        std::process::exit(2);
    }
}

/// En-tête du fichier : la table des noms de cartes de la base qui a servi
/// (les codes des cartes en dépendent).
fn entete(db: &CardDb) -> Vec<u8> {
    let mut w = MAGIE.to_vec();
    w.extend_from_slice(&(db.len() as u32).to_le_bytes());
    for i in 0..db.len() {
        let n = nom_carte(db, CardId(i as u16));
        w.extend_from_slice(&(n.len() as u16).to_le_bytes());
        w.extend_from_slice(n.as_bytes());
    }
    w
}

fn recolter(o: &Options) {
    let parties = o.nombre("--parties", 2);
    let bot = o.texte("--bot").unwrap_or("b3").to_string();
    // Sans --seed : le numéro du jour, pour récolter des parties nouvelles
    // chaque nuit.
    let jour = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_secs() / 86_400);
    let seed0 = o.nombre("--seed", jour);
    let threads = o.threads();
    // Un dossier (se termine par / ou \, ou existe déjà) : fichier
    // recolte-<graine>.bin dedans.
    let sortie = o
        .texte("--sortie")
        .expect("--sortie fichier.bin ou dossier");
    let dossier = sortie.ends_with('/') || sortie.ends_with('\\');
    let sortie = if dossier || std::path::Path::new(sortie).is_dir() {
        std::path::Path::new(sortie)
            .join(format!("recolte-{seed0}.bin"))
            .to_string_lossy()
            .into_owned()
    } else {
        sortie.to_string()
    };
    let db = Arc::new(real::build());
    let table = table_side(&db);
    let decks = lire_decks(&db, o.texte("--decks"));
    let n = decks.len() as u64;
    let total = n * n * parties;
    if let Some(d) = std::path::Path::new(&sortie).parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let mut f = std::fs::File::create(&sortie).expect("création du fichier");
    f.write_all(&entete(&db)).expect("écriture");
    let f = Mutex::new(f);
    println!(
        "imitation — récolte : {total} parties {bot} contre {bot} ({parties} par paire de \
         {n} decks), {threads} threads, graine {seed0} → {sortie}"
    );
    let debut = Instant::now();
    let suivant = AtomicU64::new(0);
    let finies = AtomicU64::new(0);
    let exemples = AtomicU64::new(0);
    let erreurs = AtomicU64::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let k = suivant.fetch_add(1, Ordering::Relaxed);
                if k >= total {
                    break;
                }
                let case = (k / parties) as usize;
                let (a, b) = (case / n as usize, case % n as usize);
                let graine = (seed0 ^ 0x1A17_A710)
                    .wrapping_mul(1_000_003)
                    .wrapping_add(k);
                match une_partie(&db, &table, [&decks[a].pool, &decks[b].pool], &bot, graine) {
                    Ok(ex) => {
                        let mut w = Vec::new();
                        for e in &ex {
                            w.extend_from_slice(&(k as u32).to_le_bytes());
                            e.ecrire(&mut w);
                        }
                        f.lock().unwrap().write_all(&w).expect("écriture");
                        exemples.fetch_add(ex.len() as u64, Ordering::Relaxed);
                    }
                    Err(e) => {
                        erreurs.fetch_add(1, Ordering::Relaxed);
                        eprintln!("ERREUR partie {k} : {e}");
                    }
                }
                let fin = finies.fetch_add(1, Ordering::Relaxed) + 1;
                if fin.is_multiple_of(50) || fin == total {
                    println!(
                        "  {fin}/{total} parties, {} décisions, {:.0} s",
                        exemples.load(Ordering::Relaxed),
                        debut.elapsed().as_secs_f64()
                    );
                }
            });
        }
    });
    println!(
        "Fini : {} décisions de {} parties en {:.0} s ({} erreurs).",
        exemples.load(Ordering::Relaxed),
        finies.load(Ordering::Relaxed),
        debut.elapsed().as_secs_f64(),
        erreurs.load(Ordering::Relaxed)
    );
}

/// Un agent qui note ses décisions à plusieurs options.
struct Recolteur {
    inner: Box<dyn Agent + Send>,
    b1: HeuristicAgent,
    exemples: Vec<Exemple>,
}

impl Agent for Recolteur {
    fn name(&self) -> &str {
        "récolteur"
    }
    fn choose(&mut self, g: &fab_engine::GameState, d: &fab_engine::Decision) -> usize {
        let i = self.inner.choose(g, d);
        if d.options.len() > 1 {
            let b1 = self.b1.choose(g, d);
            self.exemples.push(Exemple::nouveau(g, d, b1, i));
        }
        i
    }
}

fn une_partie(
    db: &Arc<CardDb>,
    table: &Arc<fab_ai::side::TableSide>,
    pools: [&fab_engine::CardPool; 2],
    bot: &str,
    graine: u64,
) -> Result<Vec<Exemple>, String> {
    let chooser = PlayerId((graine % 2) as u8);
    let mut s0 = creer_side("appris", db, Some(table.clone()), graine ^ 0x51DE).expect("side");
    let mut s1 = creer_side("appris", db, Some(table.clone()), graine ^ 0xE51D).expect("side");
    let taille = FormatConfig::silver_age().deck_size as usize;
    let m = preparer_manche(db, pools, [&mut *s0, &mut *s1], chooser, taille)
        .map_err(|(p, e)| format!("choix du joueur {} : {e:?}", p.0 + 1))?;
    let mut g = lancer_manche(db.clone(), &m, graine, 200).map_err(|e| format!("{e:?}"))?;
    let nouveau = |k: u64| Recolteur {
        inner: creer_agent(bot, graine ^ k).expect("bot"),
        b1: HeuristicAgent::new(),
        exemples: Vec::new(),
    };
    let mut a = nouveau(0xA5A5);
    let mut b = nouveau(0x5A5A);
    fab_ai::play_out(&mut g, [&mut a, &mut b], false)?;
    let mut v = a.exemples;
    v.append(&mut b.exemples);
    Ok(v)
}

/// Lit un fichier de récolte ; les codes de cartes sont traduits vers la
/// base `db` (par nom). Renvoie (partie, exemple).
fn lire_recolte(db: &CardDb, chemin: &str) -> Vec<(u32, Exemple)> {
    let octets = std::fs::read(chemin).unwrap_or_else(|e| panic!("lecture de {chemin} : {e}"));
    let mut r: &[u8] = &octets;
    assert!(r.starts_with(MAGIE), "{chemin} : pas un fichier de récolte");
    r = &r[8..];
    let n = u32::from_le_bytes(r[..4].try_into().unwrap()) as usize;
    r = &r[4..];
    let mut actuel: HashMap<String, u16> = HashMap::new();
    for i in (0..db.len()).rev() {
        actuel.insert(nom_carte(db, CardId(i as u16)), i as u16);
    }
    let mut table: Vec<Option<u16>> = Vec::with_capacity(n);
    for _ in 0..n {
        let l = u16::from_le_bytes([r[0], r[1]]) as usize;
        let nom = std::str::from_utf8(&r[2..2 + l]).expect("nom en UTF-8");
        table.push(actuel.get(nom).copied());
        r = &r[2 + l..];
    }
    let mut v = Vec::new();
    while r.len() >= 4 {
        let partie = u32::from_le_bytes(r[..4].try_into().unwrap());
        r = &r[4..];
        let Some(mut e) = Exemple::lire(&mut r) else {
            break; // fin tronquée (récolte interrompue)
        };
        e.caracs.retain_mut(|(_, c, _)| {
            if *c >> 31 == 0 {
                return true;
            }
            match table.get((*c & 0xFFFF) as usize).copied().flatten() {
                Some(id) => {
                    *c = (*c & !0xFFFF) | id as u32;
                    true
                }
                None => false,
            }
        });
        v.push((partie, e));
    }
    // Défenses : regrouper les suites, partie par partie (les exemples d'une
    // partie sont écrits d'un bloc, joueur par joueur).
    let mut debut = 0;
    for i in 1..=v.len() {
        if i == v.len() || v[i].0 != v[debut].0 {
            let mut bloc: Vec<Exemple> = v[debut..i].iter().map(|(_, e)| e.clone()).collect();
            imitation::regrouper_defenses(&mut bloc);
            for (k, e) in bloc.into_iter().enumerate() {
                v[debut + k].1 = e;
            }
            debut = i;
        }
    }
    v
}

fn apprendre(o: &Options) {
    let args: Vec<String> = std::env::args().collect();
    let i = args.iter().position(|a| a == "--apprendre").unwrap();
    let fichiers: Vec<&String> = args[i + 1..]
        .iter()
        .take_while(|a| !a.starts_with("--"))
        .collect();
    let sortie = o.texte("--sortie").expect("--sortie politique.txt");
    let epoques = o.nombre("--epoques", 8) as usize;
    let pas: f64 = o.texte("--pas").map_or(0.05, |s| s.parse().expect("--pas"));
    let lambda: f64 = o
        .texte("--lambda")
        .map_or(1.0, |s| s.parse().expect("--lambda"));
    let db = real::build();
    let mut app = Vec::new();
    let mut test = Vec::new();
    for (k, f) in fichiers.iter().enumerate() {
        for (partie, e) in lire_recolte(&db, f) {
            // Une partie sur 10 pour le test (différente selon le fichier).
            if (partie as u64 + k as u64 * 3) % 10 == 7 {
                test.push(e);
            } else {
                app.push(e);
            }
        }
    }
    println!(
        "imitation — apprentissage : {} décisions d'apprentissage, {} de test, {epoques} \
         époques, pas {pas}, λ = {lambda}",
        app.len(),
        test.len()
    );
    let debut = Instant::now();
    let appris = imitation::apprendre(&app, epoques, pas, lambda);
    println!(
        "{} poids non nuls, {:.0} s",
        appris.poids.len(),
        debut.elapsed().as_secs_f64()
    );
    let afficher = |titre: &str, ex: &[Exemple]| {
        println!("\n{titre} : type de décision | décisions | perte | choix de B3 retrouvés (politique / B1)");
        for (k, (n, perte, ok, b1)) in imitation::mesurer(ex, &appris.poids)
            .into_iter()
            .enumerate()
        {
            if n == 0 {
                continue;
            }
            let nom = TYPES_DECISION.get(k).copied().unwrap_or("TOTAL");
            println!(
                "  {nom:<26} {n:>8} {:>7.3} {:>6.1} % / {:>5.1} %",
                perte / n as f64,
                100.0 * ok as f64 / n as f64,
                100.0 * b1 as f64 / n as f64
            );
        }
    };
    afficher("Apprentissage", &app);
    afficher("Test", &test);
    let entete = format!(
        "Politique qui imite B3 (crates/ai/src/imitation.rs) : une ligne « type de décision | caractéristique = poids ».\n\
         Produit par : cargo run --release -p fab-sim --bin imitation -- --apprendre {} --epoques {epoques} --pas {pas} --lambda {lambda}\n\
         {} décisions d'apprentissage, {} de test.",
        fichiers.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "),
        app.len(),
        test.len()
    );
    std::fs::write(
        sortie,
        imitation::ecrire_modele(&db, &appris.poids, &entete),
    )
    .expect("écriture des poids");
    println!("\nPoids écrits dans {sortie}.");
}
