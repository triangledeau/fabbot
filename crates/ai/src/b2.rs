//! B2 : recherche ISMCTS (Information Set Monte Carlo Tree Search).
//!
//! Pour chaque décision qui a plusieurs options, B2 répète un grand nombre
//! de fois (les **itérations**) :
//! 1. **imaginer un monde possible** : une copie de la partie où la main
//!    adverse et l'ordre des decks sont tirés au hasard parmi ce qu'il ne
//!    voit pas ([`crate::determinisation`]) ;
//! 2. **descendre dans l'arbre** des décisions déjà explorées (les siennes et
//!    celles de l'adversaire), en choisissant à chaque fois l'option la plus
//!    prometteuse (formule UCB : bon score moyen, ou peu essayée) parmi les
//!    options légales **dans ce monde** ;
//! 3. **ajouter** une option jamais essayée à l'arbre ;
//! 4. **finir la partie** très vite avec un bot simple (B1 par défaut) pour
//!    les deux joueurs, et noter le résultat (victoire 1, nulle ½, défaite 0 ;
//!    une victoire rapide vaut un peu plus qu'une victoire lente) ;
//! 5. **remonter** ce résultat dans chaque décision du chemin.
//!
//! À la fin, il joue l'option de la racine la plus souvent choisie.
//!
//! **Réglages par défaut** (mesurés, voir `docs/bots.md`) : 300 itérations,
//! arbre limité à la décision présente (`profondeur = 1` : les décisions
//! suivantes sont jouées par B1), parties simulées arrêtées après 4 tours
//! puis estimées (vies + cartes en main). Avec peu d'itérations, un arbre
//! plus profond fait jouer l'adversaire imaginé moins bien que B1, et B1
//! joue mal la fin de partie de certains decks : les deux font perdre des
//! points.
//!
//! C'est la variante « un seul observateur » (SO-ISMCTS, Cowling, Powley et
//! Whitehouse, 2012) : un seul arbre, vu depuis l'information de B2. Comme
//! les options changent d'un monde à l'autre (la main adverse change), on
//! compte pour chaque nœud combien de fois il était **disponible** et on
//! utilise ce nombre dans la formule UCB à la place des visites du parent.
//!
//! Une option est reconnue d'un monde à l'autre par une **clé** : pour une
//! carte en main, dans le deck, l'arsenal, le pitch ou le cimetière, la clé
//! est la carte (nom + couleur) et sa zone, pas l'objet ; deux exemplaires
//! identiques en main donnent donc la même option. Pour un objet de l'arène
//! ou de la pile, la clé est l'objet lui-même.
//!
//! Information : B2 ne lit l'information cachée que pour la **redistribuer**
//! au hasard (voir les approximations dans [`crate::determinisation`]) ; ses
//! simulations se déroulent dans les mondes imaginés, jamais dans la partie
//! réelle.

use crate::b3::{Evaluation, Modele};
use crate::determinisation::determiniser_avec;
use crate::imitation::{ImitationAgent, ModeleImitation};
use crate::impasse::{Impasse, NULLE};
use crate::{Agent, HeuristicAgent, RandomAgent};
use fab_engine::{
    Choice, Decision, DecisionKind, GameState, ObjectId, Outcome, PlayerId, PreventRef, Rng,
    Target, Zone,
};
use std::time::{Duration, Instant};

/// Le bot qui finit les parties simulées (pour les deux joueurs).
#[derive(Clone, Copy, Debug)]
pub enum Politique {
    /// B0 : au hasard (rapide, mais parties peu réalistes).
    Aleatoire,
    /// B1 : heuristique.
    Heuristique,
    /// Politique apprise qui imite B3 ([`crate::imitation`], option `i1`).
    Apprise(&'static ModeleImitation),
}

/// Réglages de B2.
#[derive(Clone, Copy, Debug)]
pub struct ReglagesB2 {
    /// Nombre d'itérations (mondes imaginés et parties simulées) par décision.
    pub iterations: u32,
    /// Durée maximale de réflexion par décision (`None` : seulement le nombre
    /// d'itérations). Avec une durée, les résultats ne sont plus
    /// reproductibles à l'identique (ils dépendent de la vitesse de la machine).
    pub duree_max: Option<Duration>,
    /// Constante d'exploration de la formule UCB (plus grande : essaie plus
    /// souvent les options peu explorées).
    pub exploration: f32,
    /// Bot qui finit les parties simulées.
    pub politique: Politique,
    /// Arrêter les parties simulées après ce nombre de tours et estimer le
    /// résultat (vies et cartes) ; `None` : jouer jusqu'à la fin.
    pub tours_simules: Option<u32>,
    /// Nombre maximal de décisions (à plusieurs options) dans l'arbre, la
    /// racine comprise ; au-delà, la politique joue. 1 = seule la décision
    /// présente est explorée (« Monte Carlo à plat »).
    pub profondeur: u32,
    /// Estimation d'une partie simulée arrêtée : valeur d'une carte en main
    /// ou en arsenal, en points de vie.
    pub valeur_carte: f32,
    /// Estimation apprise (B3, [`crate::b3`]) à la place de la formule fixe
    /// (vie + cartes) ; `None` : la formule fixe de B2.
    pub modele: Option<&'static Modele>,
    /// Écart de note entre une victoire et la même victoire un tour plus
    /// tard dans les parties simulées (voir `resultat_final`) ; 0 : toutes
    /// les victoires se valent (ancien comportement).
    pub bonus_par_tour: f32,
    /// Défense par ensembles ([`crate::defense`]) : nombre de parties
    /// simulées pour choisir tout le bloc d'un coup ; 0 : une carte à la
    /// fois, comme les autres décisions.
    pub defense_ensembles: u32,
    /// Défense par ensembles : une carte est jugée inutile si le bloc garde
    /// sans elle au moins la puissance de l'attaque + cette marge.
    pub marge_defense: i16,
    /// Défense par ensembles : durée des parties simulées qui notent les
    /// blocs (`Some(None)` : jusqu'à la fin ; `None` : comme `tours_simules`).
    pub tours_defense: Option<Option<u32>>,
    /// Essai (option `n1`) : au début de sa phase d'action, ne pas essayer
    /// « passer » quand une attaque est jouable.
    pub sans_passe_debut: bool,
    /// Essai (option `u1`) : dans les parties simulées, B1 accumule les
    /// Runechants (voir `b1::Reglages::accumuler_runechants`).
    pub accumuler_runechants: bool,
    /// Voir plusieurs tours d'avance (option `g`) : dans les parties
    /// simulées, pendant les `guide_tours` premiers tours (celui en cours
    /// compris), les décisions des **deux** joueurs sont prises par un petit
    /// B3 ([`ReglagesB2::guide_iterations`] itérations, ses propres parties
    /// simulées jouées par B1) au lieu de B1 ; ensuite B1 reprend. 0 : B1
    /// partout (B3 ordinaire).
    pub guide_tours: u32,
    /// Itérations du petit B3 qui guide les parties simulées (option `k`).
    pub guide_iterations: u32,
    /// Vérification guidée (option `w`) : après la recherche ordinaire
    /// (parties simulées par B1), les [`ReglagesB2::verif_options`]
    /// options les plus visitées sont rejouées dans `verif_mondes` mondes
    /// imaginés (les mêmes pour chaque option), avec des parties simulées
    /// guidées par le petit B3 pendant [`ReglagesB2::guide_tours`] tours
    /// (2 si 0) ; le bot joue celle qui a la meilleure moyenne. Seulement
    /// pour les décisions de priorité (jouer une carte, attaquer, passer).
    /// 0 : pas de vérification. Avec une vérification, le guide ne sert
    /// qu'à elle (la recherche ordinaire garde B1).
    pub verif_mondes: u32,
    /// Nombre d'options rejouées par la vérification guidée (option `q`).
    pub verif_options: u32,
    /// Vérification guidée (option `z`) : le bot ne quitte le choix de la
    /// recherche ordinaire que si une autre option fait mieux dans les
    /// mêmes mondes avec un écart moyen d'au moins `verif_z` erreurs-types
    /// (comparaison par paires, monde par monde) ; 0 : meilleure moyenne
    /// sans condition (mesuré le 2026-12-04 : 46,5 % contre B3).
    pub verif_z: f32,
    /// Racine appariée (option `x1`) : au lieu de la formule UCB (un monde
    /// neuf par itération), les options de la décision présente sont
    /// comparées **dans les mêmes mondes** imaginés, avec le même hasard,
    /// et éliminées par moitiés (« successive halving »), comme la défense
    /// par ensembles ([`crate::defense`]). Même budget : `iterations`
    /// parties simulées. Seulement avec un nombre d'itérations (pas une
    /// durée), et pas pour la défense par ensembles.
    pub racine_appariee: bool,
    /// Mains probables (option `y1`, voir [`crate::mains_probables`]) : les
    /// cartes que l'adversaire a gardées en main et son arsenal face cachée
    /// sont imaginés avec ces poids ; `None` : tirage uniforme.
    pub mains: Option<&'static crate::mains_probables::Poids>,
    /// Prudence (option `e0.3`, avec `x1` seulement) : la racine appariée
    /// classe les options par (1 − e) × moyenne + e × moyenne de leurs 25 %
    /// pires mondes (idée d'Antoine : tester contre les mains adverses les
    /// plus défavorables, sans devenir paranoïaque) ; 0 : la moyenne seule.
    pub prudence: f32,
}

impl Default for ReglagesB2 {
    fn default() -> Self {
        ReglagesB2 {
            iterations: 300,
            duree_max: None,
            exploration: 0.4,
            politique: Politique::Heuristique,
            tours_simules: Some(4),
            profondeur: 1,
            valeur_carte: 1.5,
            modele: None,
            bonus_par_tour: 0.005,
            defense_ensembles: 0,
            marge_defense: 1,
            tours_defense: None,
            sans_passe_debut: false,
            accumuler_runechants: false,
            guide_tours: 0,
            guide_iterations: 20,
            verif_mondes: 0,
            verif_options: 3,
            verif_z: 2.0,
            racine_appariee: false,
            mains: None,
            prudence: 0.0,
        }
    }
}

/// Défense par ensembles de B3 : parties simulées par bloc (mesuré le
/// 2026-12-02 : +29 Elo contre B3 qui défend une carte à la fois, voir
/// `docs/bots.md`).
pub const DEFENSE_B3: u32 = 600;

impl ReglagesB2 {
    /// Réglages de B3 : ceux de B2, avec l'estimation apprise
    /// (`data/b3/evaluation.txt`).
    pub fn b3() -> Self {
        ReglagesB2 {
            modele: Some(Modele::par_defaut()),
            defense_ensembles: DEFENSE_B3,
            ..ReglagesB2::default()
        }
    }

    /// Comme [`ReglagesB2::depuis_nom`], pour un nom « b3-… » : sans option
    /// `d`, B3 défend par ensembles avec deux fois plus de parties simulées
    /// que d'itérations (600 pour une durée).
    pub fn b3_depuis_nom(texte: &str) -> Option<Self> {
        let mut r = Self::depuis_nom(texte)?;
        r.modele = Some(Modele::par_defaut());
        if !texte.contains('d') {
            r.defense_ensembles = if r.duree_max.is_some() {
                DEFENSE_B3
            } else {
                r.iterations.saturating_mul(2)
            };
        }
        Some(r)
    }

    /// Lit des réglages écrits après « b2- » : un nombre d'itérations
    /// (`1000`) ou une durée (`500ms`), puis des options : `t4` (parties
    /// simulées arrêtées après 4 tours), `a` (parties simulées par B0),
    /// `c0.5` (constante d'exploration), `p2` (profondeur de l'arbre ; `p0` :
    /// sans limite), `v3` (valeur d'une carte pour l'estimation), `t0` :
    /// parties simulées jusqu'à la fin, `r0.01` (bonus par tour d'une
    /// victoire rapide ; `r0` : aucun), `d600` (défense par ensembles avec
    /// 600 parties simulées, voir [`crate::defense`] ; `d0` : une carte à la
    /// fois), `m2` (marge de la défense par ensembles), `n1` (essai : pas de « passer » au début de sa phase d'action quand une attaque est jouable), `u1` (essai : B1 accumule les Runechants dans les parties simulées ; mesuré le 2026-12-04 : neutre), `g2` (parties simulées guidées par un petit B3 pendant 2 tours, voir [`ReglagesB2::guide_tours`]), `k20` (itérations de ce petit B3), `w24` (vérification guidée des meilleures options dans 24 mondes, voir [`ReglagesB2::verif_mondes`]), `q3` (nombre d'options vérifiées), `z2` (écart exigé pour changer d'avis, en erreurs-types), `x1` (racine appariée, voir [`ReglagesB2::racine_appariee`]), `y1` (mains probables, voir [`ReglagesB2::mains`]), `e0.3` (prudence, voir [`ReglagesB2::prudence`]), `h8` (parties
    /// simulées de la défense par ensembles arrêtées après 8 tours ; `h0` :
    /// jusqu'à la fin), `i1` (parties simulées jouées par la politique qui
    /// imite B3, [`crate::imitation`], poids `data/imitation/politique.txt`).
    /// Ex. : `300t6`, `500ms`, `200c1.2`, `400p1`, `300r0`, `300d600`.
    pub fn depuis_nom(texte: &str) -> Option<Self> {
        let mut r = ReglagesB2::default();
        let nombre = |s: &str| -> (String, usize) {
            let n: String = s
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let l = n.len();
            (n, l)
        };
        let (n, l) = nombre(texte);
        let mut reste = &texte[l..];
        if let Some(apres) = reste.strip_prefix("ms") {
            r.duree_max = Some(Duration::from_millis(n.parse().ok()?));
            r.iterations = u32::MAX;
            reste = apres;
        } else {
            r.iterations = n.parse().ok().filter(|&n| n > 0)?;
        }
        while let Some(c) = reste.chars().next() {
            reste = &reste[1..];
            match c {
                'a' => r.politique = Politique::Aleatoire,
                't' | 'c' | 'p' | 'v' | 'r' | 'd' | 'm' | 'h' | 'n' | 'u' | 'g' | 'k' | 'w'
                | 'q' | 'z' | 'x' | 'y' | 'e' | 'i' => {
                    let (n, l) = nombre(reste);
                    reste = &reste[l..];
                    match c {
                        't' => r.tours_simules = Some(n.parse().ok()?).filter(|&t| t > 0),
                        'p' => {
                            r.profondeur =
                                Some(n.parse().ok()?).filter(|&p| p > 0).unwrap_or(u32::MAX)
                        }
                        'v' => r.valeur_carte = n.parse().ok()?,
                        'r' => r.bonus_par_tour = n.parse().ok()?,
                        'd' => r.defense_ensembles = n.parse().ok()?,
                        'm' => r.marge_defense = n.parse().ok()?,
                        'h' => r.tours_defense = Some(Some(n.parse().ok()?).filter(|&t| t > 0)),
                        'n' => r.sans_passe_debut = n.parse::<u8>().ok()? > 0,
                        'u' => r.accumuler_runechants = n.parse::<u8>().ok()? > 0,
                        'g' => r.guide_tours = n.parse().ok()?,
                        'k' => r.guide_iterations = n.parse().ok().filter(|&k| k > 0)?,
                        'w' => r.verif_mondes = n.parse().ok()?,
                        'z' => r.verif_z = n.parse().ok()?,
                        'e' => r.prudence = n.parse::<f32>().ok()?.clamp(0.0, 1.0),
                        'x' => r.racine_appariee = n.parse::<u8>().ok()? > 0,
                        'y' => {
                            r.mains = (n.parse::<u8>().ok()? > 0)
                                .then(crate::mains_probables::Poids::par_defaut)
                        }
                        'q' => r.verif_options = n.parse().ok().filter(|&q| q > 1)?,
                        'i' => {
                            if n.parse::<u8>().ok()? > 0 {
                                r.politique = Politique::Apprise(ModeleImitation::par_defaut());
                            }
                        }
                        _ => r.exploration = n.parse().ok()?,
                    }
                }
                _ => return None,
            }
        }
        Some(r)
    }
}

/// Un nœud de l'arbre : une option choisie dans un certain contexte.
#[derive(Clone, Debug)]
struct Noeud {
    /// Clé de l'option qui mène à ce nœud (voir [`cle`]).
    cle: u64,
    /// Joueur qui a choisi cette option (0 ou 1).
    joueur: u8,
    visites: u32,
    /// Nombre de fois où cette option était légale quand on est passé par
    /// le nœud parent.
    disponible: u32,
    /// Somme des résultats, du point de vue de `joueur`.
    gains: f32,
    enfants: Vec<u32>,
}

impl Noeud {
    fn new(cle: u64, joueur: u8) -> Self {
        Noeud {
            cle,
            joueur,
            visites: 0,
            disponible: 0,
            gains: 0.0,
            enfants: Vec::new(),
        }
    }
}

/// B2 : recherche ISMCTS.
pub struct IsmctsAgent {
    pub reglages: ReglagesB2,
    rng: Rng,
    b1: HeuristicAgent,
    /// La politique apprise (option `i1`) qui finit les parties simulées.
    imitation: Option<ImitationAgent>,
    arbre: Vec<Noeud>,
    /// Le modèle de B3 rangé pour la base de cartes de la partie (adresse de
    /// la base, poids) ; refait si la base change.
    evaluation: Option<(usize, Evaluation)>,
    /// Statistiques : itérations faites depuis la création du bot.
    pub iterations_faites: u64,
    /// Statistiques : décisions où une recherche a eu lieu.
    pub recherches: u64,
    /// Option de la racine que la recherche n'essaie pas (sa clé, voir
    /// [`cle`]) : « passer » quand il mène à l'impasse ([`crate::impasse`]).
    pub racine_exclue: Option<u64>,
    impasse: Impasse,
    /// Défense par ensembles : le bloc choisi pour le maillon en cours.
    pub(crate) plan_defense: Option<crate::defense::PlanDefense>,
    /// Le petit B3 qui guide les parties simulées (option `g`), créé à la
    /// première utilisation.
    guide: Option<Box<IsmctsAgent>>,
    /// Les parties simulées sont-elles guidées en ce moment (toujours avec
    /// l'option `g` seule ; pendant la vérification seulement avec `w`).
    guidage: bool,
    /// Statistiques : vérifications guidées faites, et celles qui ont
    /// changé le choix de la recherche ordinaire.
    pub verifications: u64,
    pub changements: u64,
    /// Mains probables : le suivi de la main adverse dans la vraie partie.
    suivi: crate::mains_probables::Suivi,
}

impl IsmctsAgent {
    pub fn new(graine: u64) -> Self {
        Self::avec(graine, ReglagesB2::default())
    }

    pub fn avec(graine: u64, reglages: ReglagesB2) -> Self {
        IsmctsAgent {
            reglages,
            rng: Rng::new(graine),
            b1: HeuristicAgent {
                reglages: crate::b1::Reglages {
                    accumuler_runechants: reglages.accumuler_runechants,
                    ..Default::default()
                },
            },
            imitation: match reglages.politique {
                Politique::Apprise(m) => Some(ImitationAgent::new(
                    m,
                    HeuristicAgent {
                        reglages: crate::b1::Reglages {
                            accumuler_runechants: reglages.accumuler_runechants,
                            ..Default::default()
                        },
                    },
                )),
                _ => None,
            },
            arbre: Vec::new(),
            evaluation: None,
            iterations_faites: 0,
            recherches: 0,
            racine_exclue: None,
            impasse: Impasse::default(),
            plan_defense: None,
            guide: None,
            guidage: reglages.guide_tours > 0 && reglages.verif_mondes == 0,
            verifications: 0,
            changements: 0,
            suivi: Default::default(),
        }
    }

    /// Tours guidés dans une partie simulée (2 par défaut pour la
    /// vérification).
    fn tours_guides(&self) -> u32 {
        if self.reglages.guide_tours == 0 && self.reglages.verif_mondes > 0 {
            2
        } else {
            self.reglages.guide_tours
        }
    }

    /// Vérification guidée (voir [`ReglagesB2::verif_mondes`]) : rejoue les
    /// meilleures options de la recherche dans les mêmes mondes, avec des
    /// parties simulées guidées ; renvoie l'option de meilleure moyenne.
    fn verifier(
        &mut self,
        state: &GameState,
        moi: PlayerId,
        cles: &[(u64, usize)],
    ) -> Option<usize> {
        let stats = self.racine(cles);
        let mut ordre: Vec<(u32, u64)> = stats
            .iter()
            .zip(cles)
            .filter(|(s, _)| s.visites > 0)
            .map(|(s, &(k, _))| (s.visites, k))
            .collect();
        ordre.sort_by_key(|o| std::cmp::Reverse(o.0));
        ordre.truncate(self.reglages.verif_options.max(2) as usize);
        if ordre.len() < 2 {
            return None;
        }
        // resultats[w][j] : option j dans le monde w (NaN si l'option
        // n'existe pas dans ce monde).
        let n = self.reglages.verif_mondes as usize;
        let mut resultats = vec![vec![f32::NAN; ordre.len()]; n];
        let mut tampon = Vec::new();
        self.guidage = true;
        for ligne in resultats.iter_mut() {
            let monde = self.monde(state, moi);
            let graine = self.rng.next_u64();
            let tour0 = monde.turn;
            for (j, &(_, k)) in ordre.iter().enumerate() {
                let mut g = monde.clone();
                // Même hasard pour chaque option (comparaison plus juste).
                g.rng = Rng::new(graine);
                let Some(d) = g.pending.as_ref() else { break };
                options_par_cle(&g, d, &mut tampon);
                let Some(&(_, i)) = tampon.iter().find(|&&(c, _)| c == k) else {
                    continue;
                };
                let _ = g.apply(i);
                let r = self.simuler(&mut g, tour0);
                ligne[j] = if moi.0 == 0 { r } else { 1.0 - r };
            }
        }
        self.guidage = false;
        self.verifications += 1;
        // Écart moyen de chaque autre option avec le choix de la recherche
        // (ordre[0]), monde par monde, et son erreur-type.
        let mut choix = 0usize;
        let mut meilleur_ecart = 0f32;
        for j in 1..ordre.len() {
            let ecarts: Vec<f32> = resultats
                .iter()
                .map(|l| l[j] - l[0])
                .filter(|e| !e.is_nan())
                .collect();
            if ecarts.len() < 2 {
                continue;
            }
            let m = ecarts.len() as f32;
            let moy = ecarts.iter().sum::<f32>() / m;
            let var = ecarts.iter().map(|e| (e - moy) * (e - moy)).sum::<f32>() / (m - 1.0);
            let et = (var / m).sqrt();
            if moy > meilleur_ecart && moy >= self.reglages.verif_z * et {
                meilleur_ecart = moy;
                choix = j;
            }
        }
        if choix != 0 {
            self.changements += 1;
        }
        let k = ordre[choix].1;
        cles.iter().find(|&&(c, _)| c == k).map(|&(_, i)| i)
    }

    /// Le petit B3 qui guide les parties simulées : B3 avec
    /// `guide_iterations` itérations, sans guide lui-même.
    fn guide(&mut self) -> &mut IsmctsAgent {
        if self.guide.is_none() {
            let k = self.reglages.guide_iterations.max(1);
            let r = ReglagesB2 {
                iterations: k,
                duree_max: None,
                modele: Some(self.reglages.modele.unwrap_or_else(Modele::par_defaut)),
                defense_ensembles: if self.reglages.defense_ensembles > 0 {
                    k.saturating_mul(2)
                } else {
                    0
                },
                tours_defense: None,
                guide_tours: 0,
                verif_mondes: 0,
                mains: None,
                ..self.reglages
            };
            let graine = self.rng.next_u64();
            self.guide = Some(Box::new(IsmctsAgent::avec(graine, r)));
        }
        self.guide.as_mut().expect("guide créé")
    }

    /// Une itération : un monde imaginé, une descente, une partie simulée.
    fn iteration(&mut self, racine: &GameState, moi: PlayerId, cles: &mut Vec<(u64, usize)>) {
        let mut g = self.monde(racine, moi);
        let tour0 = g.turn;
        let mut chemin: Vec<u32> = Vec::with_capacity(32);
        chemin.push(0);
        let mut noeud = 0u32;
        let mut ajoute = false;
        let mut a_essayer: Vec<(u64, usize)> = Vec::new();
        while let Some(d) = g.pending.as_ref() {
            if d.options.len() == 1 {
                let _ = g.apply(0);
                continue;
            }
            if ajoute || chemin.len() as u32 > self.reglages.profondeur {
                break;
            }
            options_par_cle(&g, d, cles);
            a_essayer.clear();
            let mut meilleur: Option<(f32, u32, usize)> = None;
            let c = self.reglages.exploration;
            for &(k, i) in cles.iter() {
                if noeud == 0 && self.racine_exclue == Some(k) {
                    continue;
                }
                let enfant = self.arbre[noeud as usize]
                    .enfants
                    .iter()
                    .copied()
                    .find(|&e| self.arbre[e as usize].cle == k);
                match enfant {
                    None => a_essayer.push((k, i)),
                    Some(e) => {
                        let n = &mut self.arbre[e as usize];
                        n.disponible += 1;
                        let v = n.visites.max(1) as f32;
                        let ucb = n.gains / v + c * ((n.disponible as f32).ln() / v).sqrt();
                        if meilleur.is_none_or(|(m, _, _)| ucb > m) {
                            meilleur = Some((ucb, e, i));
                        }
                    }
                }
            }
            let joueur = d.player.0;
            let (suivant, i) = if a_essayer.is_empty() {
                let (_, e, i) = meilleur.expect("au moins une option");
                (e, i)
            } else {
                let (k, i) = a_essayer[self.rng.below(a_essayer.len() as u32) as usize];
                let e = self.arbre.len() as u32;
                let mut n = Noeud::new(k, joueur);
                n.disponible = 1;
                self.arbre.push(n);
                self.arbre[noeud as usize].enfants.push(e);
                ajoute = true;
                (e, i)
            };
            let _ = g.apply(i);
            noeud = suivant;
            chemin.push(noeud);
        }
        let r = self.simuler(&mut g, tour0);
        for &n in &chemin {
            let n = &mut self.arbre[n as usize];
            n.visites += 1;
            n.gains += if n.joueur == 0 { r } else { 1.0 - r };
        }
        self.iterations_faites += 1;
    }

    /// Un monde imaginé (voir [`crate::determinisation`]) ; avec les mains
    /// probables, les cartes gardées par l'adversaire sont tirées avec les
    /// poids appris.
    pub(crate) fn monde(&mut self, state: &GameState, moi: PlayerId) -> GameState {
        match self.reglages.mains {
            Some(p) => {
                let poids = crate::mains_probables::poids_indexes(p, &state.db);
                let gardees = self.suivi.gardees(state, moi);
                determiniser_avec(state, moi, &mut self.rng, Some((&gardees, &poids)))
            }
            None => determiniser_avec(state, moi, &mut self.rng, None),
        }
    }

    /// Finit la partie avec la politique ; renvoie le résultat pour le joueur 0.
    pub(crate) fn simuler(&mut self, g: &mut GameState, tour0: u32) -> f32 {
        let mut aleatoire = RandomAgent::new(self.rng.next_u64());
        let mut n = 0u32;
        while let Some(d) = g.pending.as_ref() {
            if let Some(t) = self.reglages.tours_simules {
                if g.turn >= tour0 + t {
                    let e = match &self.evaluation {
                        Some((_, e)) if self.reglages.modele.is_some() => {
                            e.estimer_pour_la_recherche(g)
                        }
                        _ => estimer(g, self.reglages.valeur_carte),
                    };
                    // Une estimation reste entre la pire défaite et la
                    // moins bonne victoire (voir `resultat_final`).
                    let m = self.reglages.bonus_par_tour * t.min(TOURS_COMPTES) as f32;
                    return m + e * (1.0 - 2.0 * m);
                }
            }
            let i = if d.options.len() == 1 {
                0
            } else if self.guidage && g.turn < tour0 + self.tours_guides() {
                let d = d.clone();
                self.guide().choose(g, &d)
            } else {
                match self.reglages.politique {
                    Politique::Heuristique => self.b1.choose(g, d),
                    Politique::Aleatoire => aleatoire.choose(g, d),
                    Politique::Apprise(_) => self
                        .imitation
                        .as_mut()
                        .expect("politique apprise créée")
                        .choose(g, d),
                }
            };
            let _ = g.apply(i);
            n += 1;
            if n > 100_000 {
                break;
            }
        }
        resultat_final(g, tour0, self.reglages.bonus_par_tour)
    }
}

/// Au-delà de ce nombre de tours, gagner (ou perdre) plus tard ne change plus
/// la note.
const TOURS_COMPTES: u32 = 10;

/// Note d'une partie simulée finie, pour le joueur 0 : victoire près de 1,
/// défaite près de 0, nulle ½. Une victoire vaut un peu plus si elle arrive
/// plus tôt (et une défaite un peu moins si elle arrive plus tôt) : sans
/// cela, quand toutes les options gagnent, la recherche les voit à égalité et
/// peut remettre un létal à plus tard indéfiniment (bug du létal raté avec
/// Hala, qui activait Hala au lieu d'attaquer avec Zenith Blade). Toute
/// victoire reste au-dessus de toute estimation, toute défaite en dessous.
fn resultat_final(g: &GameState, tour0: u32, bonus_par_tour: f32) -> f32 {
    let tours = g.turn.saturating_sub(tour0).min(TOURS_COMPTES) as f32;
    match g.outcome {
        Some(Outcome::Winner(p)) if p == PlayerId::P0 => 1.0 - bonus_par_tour * tours,
        Some(Outcome::Winner(_)) => bonus_par_tour * tours,
        _ => 0.5,
    }
}

impl Agent for IsmctsAgent {
    fn name(&self) -> &str {
        if self.reglages.modele.is_some() {
            "B3-ismcts-evaluation-apprise"
        } else {
            "B2-ismcts"
        }
    }

    fn choose(&mut self, state: &GameState, decision: &Decision) -> usize {
        if self.reglages.mains.is_some() {
            self.suivi.observer(state, decision.player);
        }
        if decision.options.len() <= 1 {
            return 0;
        }
        if decision.kind == DecisionKind::Defend && self.reglages.defense_ensembles > 0 {
            return self.defendre_par_ensembles(state, decision);
        }
        let cles = cles_des_options(state, decision);
        if cles.len() == 1 {
            return cles[0].1;
        }
        let debut_de_tour = self.impasse.debut_de_tour(state, decision);
        let passer = cles
            .iter()
            .find(|&&(_, i)| decision.options[i] == Choice::Pass)
            .copied();
        let impasse = debut_de_tour.is_some_and(|p| self.impasse.repetee(state, p));
        let attaque_possible = || {
            decision.options.iter().any(|&c| match c {
                Choice::Play(o) => state.def(o).is_attack_card(),
                Choice::Activate(o, _) => state.def(o).types.has(fab_engine::Types::WEAPON),
                _ => false,
            })
        };
        let sans_passe =
            self.reglages.sans_passe_debut && debut_de_tour.is_some() && attaque_possible();
        if impasse || sans_passe {
            self.racine_exclue = passer.map(|(k, _)| k);
        }
        let i = self.chercher(state, decision, &cles);
        self.racine_exclue = None;
        let i = match passer {
            // Passer vaut une nulle : il ne reste que si toutes les autres
            // options valent moins.
            Some((_, p)) if impasse && !sans_passe => {
                let stats = self.racine(&cles);
                let moyenne = cles
                    .iter()
                    .zip(&stats)
                    .find(|(&(_, j), _)| j == i)
                    .map(|(_, s)| s.gains / s.visites.max(1) as f32);
                if moyenne.is_some_and(|m| m >= NULLE) {
                    i
                } else {
                    p
                }
            }
            _ => i,
        };
        if let Some(p) = debut_de_tour {
            self.impasse
                .noter(state, p, decision.options[i] == Choice::Pass);
        }
        i
    }
}

impl IsmctsAgent {
    /// La recherche elle-même : l'option la plus visitée à la racine.
    fn chercher(&mut self, state: &GameState, decision: &Decision, cles: &[(u64, usize)]) -> usize {
        self.preparer(state);
        let debut = Instant::now();
        let moi = decision.player;
        let mut tampon = Vec::new();
        let appariee = self.reglages.racine_appariee && self.reglages.duree_max.is_none();
        if appariee {
            self.racine_par_elimination(state, moi, cles);
        }
        for k in 0..if appariee {
            0
        } else {
            self.reglages.iterations.max(1)
        } {
            if let Some(max) = self.reglages.duree_max {
                // Mesurer l'heure coûte peu, mais pas rien : toutes les 8 itérations.
                if k % 8 == 0 && debut.elapsed() >= max {
                    break;
                }
            }
            self.iteration(state, moi, &mut tampon);
        }
        if self.reglages.verif_mondes > 0 && decision.kind == DecisionKind::Priority {
            if let Some(i) = self.verifier(state, moi, cles) {
                return i;
            }
        }
        match meilleure_option(&self.racine(cles), cles) {
            Some(i) => i,
            None => self.b1.choose(state, decision),
        }
    }
}

/// Statistiques d'une option de la racine après une recherche.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatOption {
    /// Nombre de parties simulées passées par cette option.
    pub visites: u32,
    /// Somme des résultats, du point de vue du joueur qui décide.
    pub gains: f32,
}

impl IsmctsAgent {
    /// Racine appariée (voir [`ReglagesB2::racine_appariee`]) : élimination
    /// successive des options de la racine, toutes jouées dans les mêmes
    /// mondes avec le même hasard. Les résultats sont rangés dans l'arbre
    /// (enfants de la racine) : l'option gardée jusqu'au bout est la plus
    /// visitée, et à égalité (dernière manche) la meilleure moyenne, ce que
    /// choisit [`meilleure_option`].
    fn racine_par_elimination(&mut self, state: &GameState, moi: PlayerId, cles: &[(u64, usize)]) {
        let mut restants: Vec<u64> = cles
            .iter()
            .map(|&(k, _)| k)
            .filter(|&k| self.racine_exclue != Some(k))
            .collect();
        let n = restants.len();
        if n == 0 {
            return;
        }
        let mut gains = vec![0.0f32; cles.len()];
        let mut essais = vec![0u32; cles.len()];
        let mut resultats: Vec<Vec<f32>> = vec![Vec::new(); cles.len()];
        let prudence = self.reglages.prudence;
        let position = |k: u64| cles.iter().position(|&(c, _)| c == k).expect("clé");
        let manches = (usize::BITS - (n.max(2) - 1).leading_zeros()).max(1);
        let par_manche = (self.reglages.iterations / manches).max(1);
        let mut tampon = Vec::new();
        while restants.len() > 1 {
            let mondes = (par_manche / restants.len() as u32).max(2);
            for _ in 0..mondes {
                let monde = self.monde(state, moi);
                let graine = self.rng.next_u64();
                let tour0 = monde.turn;
                for &k in &restants {
                    let mut g = monde.clone();
                    g.rng = Rng::new(graine);
                    let Some(d) = g.pending.as_ref() else { break };
                    options_par_cle(&g, d, &mut tampon);
                    let Some(&(_, i)) = tampon.iter().find(|&&(c, _)| c == k) else {
                        continue;
                    };
                    let _ = g.apply(i);
                    let r = self.simuler(&mut g, tour0);
                    let j = position(k);
                    let r = if moi.0 == 0 { r } else { 1.0 - r };
                    gains[j] += r;
                    essais[j] += 1;
                    if prudence > 0.0 {
                        resultats[j].push(r);
                    }
                    self.iterations_faites += 1;
                }
            }
            let mut note = vec![0f32; cles.len()];
            for &k in &restants {
                let j = position(k);
                let m = gains[j] / essais[j].max(1) as f32;
                note[j] = if prudence > 0.0 && !resultats[j].is_empty() {
                    let v = &mut resultats[j];
                    v.sort_by(f32::total_cmp);
                    let q = v.len().div_ceil(4);
                    let pire = v[..q].iter().sum::<f32>() / q as f32;
                    (1.0 - prudence) * m + prudence * pire
                } else {
                    m
                };
            }
            let moyenne = |k: u64| note[position(k)];
            restants.sort_by(|&a, &b| moyenne(b).total_cmp(&moyenne(a)));
            restants.truncate(restants.len().div_ceil(2).min(restants.len() - 1).max(1));
        }
        // Le gagnant reçoit une visite de plus : il est le plus visité.
        let gagnant = position(restants[0]);
        essais[gagnant] += 1;
        gains[gagnant] += gains[gagnant] / (essais[gagnant] - 1).max(1) as f32;
        for (j, &(k, _)) in cles.iter().enumerate() {
            if essais[j] == 0 {
                continue;
            }
            let e = self.arbre.len() as u32;
            let mut noeud = Noeud::new(k, moi.0);
            noeud.visites = essais[j];
            noeud.disponible = essais[j];
            noeud.gains = gains[j];
            self.arbre.push(noeud);
            self.arbre[0].enfants.push(e);
        }
    }

    /// Prépare une nouvelle recherche sur `state` : arbre vide, évaluation
    /// de B3 rangée pour la base de cartes de la partie. Sert à la recherche
    /// découpée en morceaux du niveau réfléchi ([`crate::reflechi`]) ;
    /// `choose` fait la même chose d'un bloc.
    pub fn preparer(&mut self, state: &GameState) {
        self.recherches += 1;
        if let Some(m) = self.reglages.modele {
            let adresse = std::sync::Arc::as_ptr(&state.db) as usize;
            if self.evaluation.as_ref().is_none_or(|(a, _)| *a != adresse) {
                self.evaluation = Some((adresse, m.indexer(&state.db)));
            }
        }
        self.arbre.clear();
        self.arbre.push(Noeud::new(0, 0));
    }

    /// Fait `n` itérations de plus sur la recherche préparée par
    /// [`IsmctsAgent::preparer`] (pour le joueur `moi`).
    pub fn iterer(&mut self, state: &GameState, moi: PlayerId, n: u32) {
        let mut tampon = Vec::new();
        for _ in 0..n {
            self.iteration(state, moi, &mut tampon);
        }
    }

    /// Statistiques de chaque option de `cles` ([`cles_des_options`]) à la
    /// racine de la recherche en cours (zéro si jamais essayée).
    pub fn racine(&self, cles: &[(u64, usize)]) -> Vec<StatOption> {
        let racine = &self.arbre[0];
        cles.iter()
            .map(|&(k, _)| {
                racine
                    .enfants
                    .iter()
                    .find(|&&e| self.arbre[e as usize].cle == k)
                    .map(|&e| {
                        let n = &self.arbre[e as usize];
                        StatOption {
                            visites: n.visites,
                            gains: n.gains,
                        }
                    })
                    .unwrap_or_default()
            })
            .collect()
    }
}

/// L'option choisie après une recherche : la plus visitée (à égalité :
/// meilleur score moyen) ; `None` si aucune n'a été essayée. `stats` est
/// dans l'ordre de `cles`.
pub fn meilleure_option(stats: &[StatOption], cles: &[(u64, usize)]) -> Option<usize> {
    let mut meilleur: Option<(u32, f32, usize)> = None;
    for (n, &(_, i)) in stats.iter().zip(cles) {
        if n.visites == 0 {
            continue;
        }
        let moy = n.gains / n.visites as f32;
        if meilleur.is_none_or(|(v, m, _)| n.visites > v || (n.visites == v && moy > m)) {
            meilleur = Some((n.visites, moy, i));
        }
    }
    meilleur.map(|(_, _, i)| i)
}

/// Les options de `d` qui comptent vraiment : une par clé (deux exemplaires
/// identiques en main n'en font qu'une), avec la clé et l'index de la
/// première option de cette clé.
pub fn cles_des_options(g: &GameState, d: &Decision) -> Vec<(u64, usize)> {
    let mut cles = Vec::new();
    options_par_cle(g, d, &mut cles);
    cles
}

/// Estimation du résultat d'une partie simulée arrêtée avant la fin, pour le
/// joueur 0 : écart de vie et de cartes disponibles, ramené entre 0 et 1.
pub fn estimer(g: &GameState, valeur_carte: f32) -> f32 {
    let p = |i: usize| {
        let ps = &g.players[i];
        let cartes = ps.hand.len() + ps.arsenal.is_some() as usize;
        ps.life as f32 + valeur_carte * cartes as f32 + 0.25 * ps.deck.len() as f32
    };
    let ecart = p(0) - p(1);
    1.0 / (1.0 + (-ecart / 8.0).exp())
}

/// Les options de `d`, une par clé (la première option de chaque clé).
fn options_par_cle(g: &GameState, d: &Decision, sortie: &mut Vec<(u64, usize)>) {
    sortie.clear();
    for (i, &c) in d.options.iter().enumerate() {
        // Défendre avec un équipement qui n'ajoute aucune défense ne change
        // rien (à part l'exposer) : pas la peine de l'essayer. « Pass »
        // reste toujours possible dans une déclaration de défenseurs.
        if let Choice::Defend(o) = c {
            if crate::equipement_sans_defense(g, o) {
                continue;
            }
        }
        let k = cle(g, d, c);
        if !sortie.iter().any(|&(x, _)| x == k) {
            sortie.push((k, i));
        }
    }
}

/// Clé d'un objet : la carte et sa zone pour une carte « neuve » hors de
/// l'arène (main, deck, arsenal, pitch, cimetière : les exemplaires
/// identiques sont interchangeables), l'objet lui-même sinon.
pub(crate) fn cle_objet(g: &GameState, id: ObjectId) -> u64 {
    let o = g.obj(id);
    match o.zone {
        Zone::Hand | Zone::Deck | Zone::Arsenal | Zone::Pitch | Zone::Graveyard => {
            (1 << 47) | ((o.card.0 as u64) << 8) | ((o.owner.0 as u64) << 6) | o.zone as u64
        }
        _ => id.0 as u64,
    }
}

/// Clé d'une option, la même d'un monde imaginé à l'autre :
/// joueur (1 bit) | type de décision (5) | type d'option (5) | complément (5)
/// | contenu (48).
fn cle(g: &GameState, d: &Decision, c: Choice) -> u64 {
    let (tag, extra, contenu): (u64, u64, u64) = match c {
        Choice::Pass => (0, 0, 0),
        Choice::Yes => (1, 0, 0),
        Choice::No => (2, 0, 0),
        Choice::Play(o) => (3, 0, cle_objet(g, o)),
        Choice::Activate(o, i) => (4, i as u64, cle_objet(g, o)),
        Choice::Pitch(o) => (5, 0, cle_objet(g, o)),
        Choice::Defend(o) => (6, 0, cle_objet(g, o)),
        Choice::Arsenal(o) => (7, 0, cle_objet(g, o)),
        Choice::PitchToBottom(o) => (8, 0, cle_objet(g, o)),
        Choice::Player(p) => (9, 0, p.0 as u64),
        Choice::Target(Target::Player(p)) => (10, 0, p.0 as u64),
        Choice::Target(Target::Object(r)) => (10, 1, cle_objet(g, r.id)),
        Choice::Object(o) => (11, 0, cle_objet(g, o)),
        Choice::Number(n) => (12, 0, n as u64),
        Choice::Mode(m) => (13, 0, m as u64),
        Choice::Trigger(t) => (14, 0, t as u64),
        Choice::Prevent(PreventRef::Effect(e)) => (15, 0, e as u64),
        Choice::Prevent(PreventRef::ArcaneBarrier(o)) => (15, 1, cle_objet(g, o)),
        Choice::Prevent(PreventRef::Ward(o)) => (15, 2, cle_objet(g, o)),
        Choice::Prevent(PreventRef::Spellvoid(o)) => (15, 3, cle_objet(g, o)),
        Choice::Prevent(PreventRef::Static(o)) => (15, 4, cle_objet(g, o)),
        Choice::Prevent(PreventRef::Counter(o)) => (15, 5, cle_objet(g, o)),
        Choice::Zone(p, z) => (16, 0, ((p.0 as u64) << 8) | z as u64),
    };
    ((d.player.0 as u64) << 63)
        | ((d.kind as u64) << 58)
        | (tag << 53)
        | ((extra & 31) << 48)
        | (contenu & ((1 << 48) - 1))
}
