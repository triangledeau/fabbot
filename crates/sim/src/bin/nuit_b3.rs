//! nuit-b3 — une génération d'auto-jeu de B3 par nuit (`docs/nuit.md`).
//!
//! Usage :
//!     cargo run --release -p fab-sim --bin nuit-b3 -- [--apprentissage 200]
//!         [--duel 16] [--bot-apprentissage b3-100] [--seed N] [--threads N]
//!         [--dossier resultats/b3]
//!
//! 1. **Champion** : `<dossier>/champion.txt`, les meilleurs poids trouvés
//!    par les nuits. Il est créé à partir des poids du dépôt
//!    (`data/b3/evaluation.txt`), et recréé si ces poids ont changé depuis
//!    (une session Claude a fait entrer un champion dans le dépôt, ou un
//!    autre agent a appris une nouvelle génération).
//! 2. **Apprentissage** : `--apprentissage` parties par paire de decks du
//!    champion contre lui-même (`fab-sim --apprendre-b3`, B3 à 100
//!    itérations par défaut), d'où des poids **candidats**.
//! 3. **Duel** : `--duel` parties par paire de decks, B3 avec les poids
//!    candidats contre B3 avec le champion (`fab-sim --tournoi`).
//! 4. **Verdict** : le candidat devient champion seulement si le duel le
//!    montre meilleur avec certitude (borne basse de l'intervalle à 95 %
//!    de l'écart d'Elo au-dessus de 0). L'ancien champion est gardé dans
//!    `<dossier>/generations/`, et chaque nuit ajoute une ligne à
//!    `<dossier>/historique.md`.
//!
//! Le programme n'écrit **jamais** dans un fichier suivi par git : un
//! champion meilleur que les poids du dépôt est signalé (« à faire entrer
//! dans le dépôt ») ; une session Claude le copie dans
//! `data/b3/evaluation.txt` par une pull request.
//!
//! La graine change chaque nuit (jours depuis le 1er janvier 1970), pour
//! apprendre sur des parties nouvelles.

use fab_ai::b3::MODELE_B3;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Résultat d'un duel, lu dans la sortie de `fab-sim --tournoi`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Duel {
    /// Score du candidat, en %.
    score: f64,
    /// Écart d'Elo et son intervalle à 95 %.
    elo: f64,
    bas: f64,
    haut: f64,
}

/// Lit la ligne « Score de … : 52.3 % → écart d'Elo +16 (intervalle à
/// 95 % : +1 à +31) » de la sortie d'un tournoi.
fn lire_duel(sortie: &str) -> Option<Duel> {
    let ligne = sortie
        .lines()
        .find(|l| l.starts_with("Score de ") && l.contains("intervalle à 95 %"))?;
    let nombre = |s: &str| -> Option<f64> { s.trim().trim_start_matches('+').parse().ok() };
    let (avant, apres) = ligne.split_once(" % → écart d'Elo ")?;
    let score = nombre(avant.rsplit_once(" : ")?.1)?;
    let (elo, intervalle) = apres.split_once(" (intervalle à 95 % : ")?;
    let (bas, haut) = intervalle.trim_end_matches(')').split_once(" à ")?;
    Some(Duel {
        score,
        elo: nombre(elo)?,
        bas: nombre(bas)?,
        haut: nombre(haut)?,
    })
}

/// Le candidat remplace le champion seulement s'il est meilleur avec
/// certitude : toute la fourchette de l'écart d'Elo est au-dessus de 0.
fn candidat_retenu(d: &Duel) -> bool {
    d.bas > 0.0
}

/// Empreinte d'un texte (FNV-1a 64 bits), pour savoir si les poids du
/// dépôt ont changé. Les fins de ligne sont ignorées (git peut écrire
/// `\r\n` sous Windows).
fn empreinte(texte: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in texte.bytes().filter(|&b| b != b'\r') {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Date du jour (UTC) au format AAAA-MM-JJ, à partir des jours depuis 1970.
fn date(jours: i64) -> String {
    // Algorithme « civil from days » (H. Hinnant).
    let z = jours + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Le dossier du dépôt (deux niveaux au-dessus de `crates/sim`).
fn racine() -> PathBuf {
    let sim = Path::new(env!("CARGO_MANIFEST_DIR"));
    sim.parent()
        .and_then(Path::parent)
        .map_or_else(|| sim.join("../.."), Path::to_path_buf)
}

/// Lance `fab-sim` (le programme voisin de celui-ci) et renvoie sa sortie,
/// en la recopiant au fur et à mesure dans la nôtre.
fn fab_sim(args: &[String]) -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(format!("fab-sim{}", std::env::consts::EXE_SUFFIX));
    println!("> fab-sim {}", args.join(" "));
    let sortie = Command::new(&exe)
        .args(args)
        .output()
        .map_err(|e| format!("lancement de {} : {e}", exe.display()))?;
    let texte = String::from_utf8_lossy(&sortie.stdout).into_owned();
    print!("{texte}");
    eprint!("{}", String::from_utf8_lossy(&sortie.stderr));
    if !sortie.status.success() {
        return Err(format!("fab-sim a échoué ({})", sortie.status));
    }
    Ok(texte)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let valeur = |nom: &str| -> Option<String> {
        args.iter()
            .position(|a| a == nom)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let nombre = |nom: &str, defaut: u64| -> u64 {
        valeur(nom).and_then(|v| v.parse().ok()).unwrap_or(defaut)
    };
    let jours = (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        / 86_400) as i64;
    let apprentissage = nombre("--apprentissage", 200);
    let duel = nombre("--duel", 16);
    let graine = nombre("--seed", jours as u64);
    let bot = valeur("--bot-apprentissage").unwrap_or_else(|| "b3-100".to_string());
    let threads = valeur("--threads");
    let dossier = match valeur("--dossier") {
        Some(d) if Path::new(&d).is_absolute() => PathBuf::from(d),
        Some(d) => racine().join(d),
        None => racine().join("resultats/b3"),
    };
    let jour = date(jours);
    if let Err(e) = nuit(
        &dossier,
        &jour,
        apprentissage,
        duel,
        graine,
        &bot,
        threads.as_deref(),
    ) {
        eprintln!("nuit-b3 : {e}");
        std::process::exit(1);
    }
}

fn nuit(
    dossier: &Path,
    jour: &str,
    apprentissage: u64,
    duel: u64,
    graine: u64,
    bot: &str,
    threads: Option<&str>,
) -> Result<(), String> {
    let debut = Instant::now();
    let ecrire = |chemin: &Path, texte: &str| {
        std::fs::write(chemin, texte).map_err(|e| format!("écriture de {} : {e}", chemin.display()))
    };
    std::fs::create_dir_all(dossier.join("generations"))
        .map_err(|e| format!("création de {} : {e}", dossier.display()))?;
    let champion = dossier.join("champion.txt");
    let base = dossier.join("base.txt");
    let candidat = dossier.join("candidat.txt");
    let historique = dossier.join("historique.md");
    // Chemins passés à fab-sim dans les noms de bots « b3:chemin » (fab-sim
    // coupe au premier « : », donc « b3:C:\... » marche aussi).
    let chemin = |p: &Path| p.to_string_lossy().into_owned();

    // 1. Le champion, à partir des poids du dépôt s'ils ont changé.
    let depot = empreinte(MODELE_B3);
    let base_actuelle = std::fs::read_to_string(&base).unwrap_or_default();
    if !champion.exists() || base_actuelle.trim() != depot {
        if champion.exists() {
            let ancien = dossier.join(format!("generations/{jour}-avant-reprise.txt"));
            let _ = std::fs::copy(&champion, &ancien);
            println!(
                "Les poids du dépôt ont changé : l'ancien champion est gardé dans {}.",
                ancien.display()
            );
        }
        ecrire(&champion, MODELE_B3)?;
        ecrire(&base, &format!("{depot}\n"))?;
        println!("Champion = poids du dépôt (data/b3/evaluation.txt).");
    }
    let champion_texte = std::fs::read_to_string(&champion).unwrap_or_default();
    let deja_meilleur = empreinte(&champion_texte) != depot;

    // 2. Apprentissage par auto-jeu du champion.
    let mut a = vec![
        "--apprendre-b3".to_string(),
        "--games".to_string(),
        apprentissage.to_string(),
        "--bots".to_string(),
        format!("{bot}:{}", chemin(&champion)),
        format!("{bot}:{}", chemin(&champion)),
        "--sortie".to_string(),
        chemin(&candidat),
        "--seed".to_string(),
        graine.to_string(),
    ];
    if let Some(t) = threads {
        a.extend(["--threads".to_string(), t.to_string()]);
    }
    fab_sim(&a)?;

    // 3. Duel : candidat contre champion, avec B3 complet.
    let mut d = vec![
        "--tournoi".to_string(),
        "--bots".to_string(),
        format!("b3:{}", chemin(&candidat)),
        format!("b3:{}", chemin(&champion)),
        "--games".to_string(),
        duel.to_string(),
        "--check".to_string(),
        "--seed".to_string(),
        (graine ^ 0xD0E1).to_string(),
    ];
    if let Some(t) = threads {
        d.extend(["--threads".to_string(), t.to_string()]);
    }
    let sortie = fab_sim(&d)?;
    let r = lire_duel(&sortie).ok_or("résultat du duel introuvable dans la sortie de fab-sim")?;

    // 4. Verdict.
    let retenu = candidat_retenu(&r);
    if retenu {
        let n = std::fs::read_dir(dossier.join("generations"))
            .map(|l| l.count())
            .unwrap_or(0);
        let garde = dossier.join(format!("generations/{jour}-champion-{:02}.txt", n + 1));
        std::fs::copy(&champion, &garde).map_err(|e| format!("copie du champion : {e}"))?;
        let texte = std::fs::read_to_string(&candidat).map_err(|e| e.to_string())?;
        let entete = format!(
            "# Champion des nuits du {jour} (nuit-b3, graine {graine}) : duel contre le champion \
             précédent {:.1} %, {:+.0} Elo ({:+.0} à {:+.0}).\n",
            r.score, r.elo, r.bas, r.haut
        );
        ecrire(&champion, &format!("{entete}{texte}"))?;
    }
    if !historique.exists() {
        ecrire(
            &historique,
            "# Nuits d'auto-jeu de B3 (nuit-b3)\n\n\
             | Nuit | Parties d'apprentissage par paire | Duel (score du candidat) | Écart d'Elo (à 95 %) | Verdict |\n\
             |---|---|---|---|---|\n",
        )?;
    }
    let verdict = if retenu {
        "**nouveau champion**"
    } else {
        "pas mieux, champion gardé"
    };
    let ligne = format!(
        "| {jour} | {apprentissage} ({bot}) | {:.1} % | {:+.0} ({:+.0} à {:+.0}) | {verdict} |\n",
        r.score, r.elo, r.bas, r.haut
    );
    let mut h = std::fs::read_to_string(&historique).unwrap_or_default();
    h.push_str(&ligne);
    ecrire(&historique, &h)?;

    println!();
    println!(
        "=== Bilan de nuit-b3 ({:.0} min) ===",
        debut.elapsed().as_secs_f64() / 60.0
    );
    println!(
        "Duel candidat contre champion : {:.1} %, écart d'Elo {:+.0} (intervalle à 95 % : {:+.0} à {:+.0}).",
        r.score, r.elo, r.bas, r.haut
    );
    if retenu {
        println!("VERDICT : NOUVEAU CHAMPION (meilleur avec certitude).");
    } else {
        println!("VERDICT : pas de progrès certain, le champion est gardé.");
    }
    if retenu || deja_meilleur {
        println!(
            "À FAIRE ENTRER DANS LE DÉPÔT : {} est meilleur que data/b3/evaluation.txt \
             (demander à une session Claude de le reprendre par une pull request).",
            champion.display()
        );
    }
    println!("Historique : {}", historique.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_le_resultat_d_un_tournoi() {
        let sortie = "Durée : 12.0 s — 3 parties/s\n\
            Score de b3:/x/candidat.txt : 53.4 % → écart d'Elo +24 (intervalle à 95 % : +7 à +41)\n\
            Classement Elo (référence b3 = 0) : b3 +24\n";
        let d = lire_duel(sortie).expect("ligne trouvée");
        assert_eq!(
            d,
            Duel {
                score: 53.4,
                elo: 24.0,
                bas: 7.0,
                haut: 41.0
            }
        );
        assert!(candidat_retenu(&d));
    }

    #[test]
    fn un_candidat_dont_la_fourchette_touche_zero_n_est_pas_retenu() {
        let sortie = "Score de b3:c : 51.0 % → écart d'Elo +7 (intervalle à 95 % : -10 à +24)\n";
        let d = lire_duel(sortie).unwrap();
        assert_eq!((d.bas, d.haut), (-10.0, 24.0));
        assert!(!candidat_retenu(&d));
        let pire = "Score de b3:c : 46.9 % → écart d'Elo -22 (intervalle à 95 % : -41 à -3)\n";
        assert!(!candidat_retenu(&lire_duel(pire).unwrap()));
    }

    #[test]
    fn sortie_sans_resultat() {
        assert_eq!(lire_duel("rien\n"), None);
    }

    #[test]
    fn empreinte_ignore_les_fins_de_ligne_windows() {
        assert_eq!(empreinte("a = 1\nb = 2\n"), empreinte("a = 1\r\nb = 2\r\n"));
        assert_ne!(empreinte("a = 1\n"), empreinte("a = 2\n"));
    }

    #[test]
    fn date_depuis_les_jours() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(20_789), "2026-12-02");
        assert_eq!(date(11_016), "2000-02-29");
    }
}
