//! fab-ui — jouer contre le bot dans le terminal.
//!
//! Usage :
//!     cargo run --release -p fab-ui -- [--deck ira|hala|dorinthea|bravo|iyslander|florian|levia|dromai|arakni] [--bot …] [--niveau b0|b1|b2|b3|b3c] [--graine N]
//!
//! Par défaut : vous jouez Hala, le bot joue Dorinthea, graine tirée de l'heure.
//! Le bot est le « B3 combiné » par défaut (`b3c`, le plus fort mesuré : B3
//! qui calcule 3 fois plus, compare ses coups sur les mêmes mains et simule
//! avec son imitateur, voir `docs/bots.md`) ; `--niveau b3` donne l'ancien
//! B3, environ 4 fois plus rapide ; `--niveau b0` le fait jouer
//! au hasard, `--niveau b1` donne le bot heuristique, `--niveau b2` la
//! recherche sans évaluation apprise (variantes : `b2-500ms`, `b2-1000`…).

use fab_ai::{creer_agent, BOTS};
use fab_engine::PlayerId;
use fab_ui::jeu::{Fin, Interface};
use fab_ui::textes::Textes;
use std::io::{self, Write};

fn main() {
    // Interface texte : la commande `t` demande le numéro des cartes.
    fab_ui::vue::montrer_numeros(true);
    let args: Vec<String> = std::env::args().collect();
    let valeur = |nom: &str| {
        args.iter()
            .position(|a| a == nom)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let deck = valeur("--deck").unwrap_or_else(|| "hala".into());
    let autre = if deck.eq_ignore_ascii_case("hala") {
        "dorinthea"
    } else {
        "hala"
    };
    let deck_bot = valeur("--bot").unwrap_or_else(|| autre.into());
    let graine = valeur("--graine")
        .and_then(|g| g.parse().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1)
        });

    let mut g = match fab_ui::nouvelle_partie(&deck, &deck_bot, graine) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Erreur : {e}");
            std::process::exit(1);
        }
    };
    let niveau = valeur("--niveau").unwrap_or_else(|| fab_ai::NIVEAU_PARTIE.into());
    let Some(mut bot) = creer_agent(&niveau, graine ^ 0x5A5A) else {
        eprintln!(
            "Erreur : niveau de bot inconnu « {niveau} » (connus : {}, b2-N)",
            BOTS.join(", ")
        );
        std::process::exit(1);
    };
    let textes = Textes::charger();
    println!(
        "fab-ui — vous ({deck}) contre le bot {} ({deck_bot}), graine {graine}",
        bot.name()
    );
    println!("(rejouer la même partie : --graine {graine})");
    if textes.is_none() {
        println!("Textes officiels des cartes absents : lancez « bash tools/fetch_cards.sh » pour la commande « t ».");
    }
    let mut ui = Interface {
        humain: PlayerId::P0,
        bot: &mut *bot,
        textes: textes.as_ref(),
    };
    let stdin = io::stdin();
    let mut entree = stdin.lock();
    let mut sortie = io::stdout();
    match ui.jouer(&mut g, &mut entree, &mut sortie) {
        Ok(Fin::Terminee) => {}
        Ok(Fin::Abandon) => println!("Partie abandonnée."),
        Err(e) => {
            let _ = sortie.flush();
            eprintln!("Erreur : {e}");
            std::process::exit(1);
        }
    }
}
