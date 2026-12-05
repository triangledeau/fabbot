//! Politique apprise qui **imite B3** (chantier 3 de la feuille de route).
//!
//! B3 finit ses parties simulées avec B1, un bot à règles fixes : B3 ne
//! voit donc pas plus loin que la qualité de B1. Ici, on apprend un bot
//! presque aussi rapide que B1 qui **prédit le choix de B3** :
//!
//! 1. **récolte** : des parties B3 contre B3 ; à chaque décision à
//!    plusieurs options, on note les caractéristiques de chaque option
//!    ([`caracteristiques_options`]) et l'option que B3 a choisie
//!    (`fab-sim --bin imitation -- --recolter`) ;
//! 2. **apprentissage** : chaque option reçoit une note Σ poids ×
//!    caractéristique ; la probabilité de choisir une option est
//!    e^note / Σ e^note (« softmax », régression logistique à plusieurs
//!    options), et on cherche les poids qui donnent la plus grande
//!    probabilité aux choix de B3 ([`apprendre`]) ;
//! 3. **jeu** : [`ImitationAgent`] prend l'option de plus haute note. Il
//!    calcule le choix de B1 (c'est une caractéristique) : la politique
//!    part donc de B1 et apprend à s'en écarter là où B3 s'en écarte.
//!
//! Les poids sont écrits par **nom** dans un fichier texte lisible
//! (`data/imitation/politique.txt`), comme ceux de B3 : une ligne
//! `type de décision | caractéristique = poids`. Un type de décision
//! absent du fichier est joué comme B1 ; un fichier qui ne donne que
//! « choix de B1 = 1 » donne exactement B1.
//!
//! Information : comme B1, la politique ne lit la partie qu'à travers une
//! [`Vue`] (l'information de son joueur).

use crate::side::nom_carte;
use crate::vue::Vue;
use crate::{Agent, HeuristicAgent};
use fab_engine::state::CombatStep;
use fab_engine::{
    CardDb, CardId, Choice, Decision, DecisionKind, GameState, Keywords, ObjectId, Target, Types,
    Zone,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Types de décision, dans l'ordre des index ([`index_type_decision`]).
pub const TYPES_DECISION: [&str; 16] = [
    "premier joueur",
    "priorité",
    "coût optionnel",
    "valeur de X",
    "mode",
    "cible",
    "pitch",
    "défense",
    "effet",
    "premier déclenchement",
    "ordre des déclenchements",
    "arsenal",
    "ordre du pitch",
    "cible d'attaque",
    "prévention",
    "remplacement",
];

/// Types d'option, dans l'ordre des index ([`index_type_option`]).
pub const TYPES_OPTION: [&str; 16] = [
    "passer",
    "oui",
    "non",
    "jouer",
    "activer",
    "pitcher",
    "défendre",
    "arsenal",
    "sous le deck",
    "joueur",
    "cible",
    "objet",
    "nombre",
    "mode",
    "déclenchement",
    "prévention ou zone",
];

/// Les caractéristiques génériques d'une option (en plus du type
/// d'option, index 0 à 15, et de la carte elle-même).
pub const GENERIQUES: [&str; 35] = [
    "choix de B1",
    "valeur de pitch",
    "coût",
    "puissance",
    "défense",
    "carte d'attaque",
    "go again",
    "réaction de défense",
    "réaction d'attaque",
    "instant",
    "action sans attaque",
    "depuis l'arsenal",
    "objet de l'arène",
    "adverse",
    "à moi",
    "numéro",
    // Contexte, sur l'option « passer » seulement.
    "passer × points d'action",
    "passer × ressources flottantes",
    "passer × cartes en main",
    "passer × mon tour",
    "passer × combat ouvert",
    "passer × vie / 10",
    "passer × vie adverse / 10",
    "passer × options",
    "passer × arsenal occupé",
    // Défense.
    "défense utile",
    "défense en trop",
    "défendre × vie sous 10",
    "passer × dégâts restants",
    "passer × dégâts mortels",
    // Pitch.
    "pitch en trop",
    "pitch suffisant",
    // Jouer.
    "payable sans pitcher",
    "attaque mortelle",
    "jouer × étape de réaction",
];

/// Index des caractéristiques génériques (dans le code d'une caractéristique).
mod gen {
    pub const G_CHOIX_DE_B1: u32 = 16; // choix de B1
    pub const G_VALEUR_DE_PITCH: u32 = 17; // valeur de pitch
    pub const G_COUT: u32 = 18; // coût
    pub const G_PUISSANCE: u32 = 19; // puissance
    pub const G_DEFENSE: u32 = 20; // défense
    pub const G_CARTE_D_ATTAQUE: u32 = 21; // carte d'attaque
    pub const G_GO_AGAIN: u32 = 22; // go again
    pub const G_REACTION_DE_DEFENSE: u32 = 23; // réaction de défense
    pub const G_REACTION_D_ATTAQUE: u32 = 24; // réaction d'attaque
    pub const G_INSTANT: u32 = 25; // instant
    pub const G_ACTION_SANS_ATTAQUE: u32 = 26; // action sans attaque
    pub const G_DEPUIS_L_ARSENAL: u32 = 27; // depuis l'arsenal
    pub const G_OBJET_DE_L_ARENE: u32 = 28; // objet de l'arène
    pub const G_ADVERSE: u32 = 29; // adverse
    pub const G_A_MOI: u32 = 30; // à moi
    pub const G_NUMERO: u32 = 31; // numéro
    pub const G_PASSER_POINTS_D_ACTION: u32 = 32; // passer × points d'action
    pub const G_PASSER_RESSOURCES_FLOTTANTES: u32 = 33; // passer × ressources flottantes
    pub const G_PASSER_CARTES_EN_MAIN: u32 = 34; // passer × cartes en main
    pub const G_PASSER_MON_TOUR: u32 = 35; // passer × mon tour
    pub const G_PASSER_COMBAT_OUVERT: u32 = 36; // passer × combat ouvert
    pub const G_PASSER_VIE_10: u32 = 37; // passer × vie / 10
    pub const G_PASSER_VIE_ADVERSE_10: u32 = 38; // passer × vie adverse / 10
    pub const G_PASSER_OPTIONS: u32 = 39; // passer × options
    pub const G_PASSER_ARSENAL_OCCUPE: u32 = 40; // passer × arsenal occupé
    pub const G_DEFENSE_UTILE: u32 = 41; // défense utile
    pub const G_DEFENSE_EN_TROP: u32 = 42; // défense en trop
    pub const G_DEFENDRE_VIE_SOUS_10: u32 = 43; // défendre × vie sous 10
    pub const G_PASSER_DEGATS_RESTANTS: u32 = 44; // passer × dégâts restants
    pub const G_PASSER_DEGATS_MORTELS: u32 = 45; // passer × dégâts mortels
    pub const G_PITCH_EN_TROP: u32 = 46; // pitch en trop
    pub const G_PITCH_SUFFISANT: u32 = 47; // pitch suffisant
    pub const G_PAYABLE_SANS_PITCHER: u32 = 48; // payable sans pitcher
    pub const G_ATTAQUE_MORTELLE: u32 = 49; // attaque mortelle
    pub const G_JOUER_ETAPE_DE_REACTION: u32 = 50; // jouer × étape de réaction
}
use gen::*;

/// Nombre total de caractéristiques génériques par type de décision.
pub const NB_GEN: usize = TYPES_OPTION.len() + GENERIQUES.len();

pub fn index_type_decision(k: DecisionKind) -> u8 {
    use DecisionKind::*;
    match k {
        FirstPlayer => 0,
        Priority => 1,
        OptionalCost => 2,
        ChooseX => 3,
        Mode => 4,
        Target => 5,
        Pitch => 6,
        Defend => 7,
        Effect => 8,
        TriggerFirst => 9,
        TriggerOrder => 10,
        Arsenal => 11,
        PitchOrder => 12,
        AttackTarget => 13,
        Prevention => 14,
        Replacement => 15,
    }
}

pub fn index_type_option(c: Choice) -> u8 {
    match c {
        Choice::Pass => 0,
        Choice::Yes => 1,
        Choice::No => 2,
        Choice::Play(_) => 3,
        Choice::Activate(..) => 4,
        Choice::Pitch(_) => 5,
        Choice::Defend(_) => 6,
        Choice::Arsenal(_) => 7,
        Choice::PitchToBottom(_) => 8,
        Choice::Player(_) => 9,
        Choice::Target(_) => 10,
        Choice::Object(_) => 11,
        Choice::Number(_) => 12,
        Choice::Mode(_) => 13,
        Choice::Trigger(_) => 14,
        Choice::Prevent(_) | Choice::Zone(..) => 15,
    }
}

/// Code d'une caractéristique (indépendant de la partie, dépend de la base
/// de cartes pour les cartes) :
/// - générique : `type de décision × 256 + index` (index < [`NB_GEN`]) ;
/// - carte : bit 31 | type de décision (4 bits) << 26 | type d'option
///   (4 bits) << 22 | carte (16 bits).
pub fn code_generique(kind: u8, k: u32) -> u32 {
    (kind as u32) << 8 | k
}

pub fn code_carte(kind: u8, typ: u8, c: CardId) -> u32 {
    1 << 31 | (kind as u32) << 26 | (typ as u32) << 22 | c.0 as u32
}

/// Nom lisible d'un code (pour le fichier de poids).
pub fn nom_code(db: &CardDb, code: u32) -> String {
    if code >> 31 == 1 {
        let kind = (code >> 26 & 0xF) as usize;
        let typ = (code >> 22 & 0xF) as usize;
        let c = CardId((code & 0xFFFF) as u16);
        format!(
            "{} | {} | carte {}",
            TYPES_DECISION[kind],
            TYPES_OPTION[typ],
            nom_carte(db, c)
        )
    } else {
        let kind = (code >> 8) as usize;
        let k = (code & 0xFF) as usize;
        let nom = if k < TYPES_OPTION.len() {
            format!("type {}", TYPES_OPTION[k])
        } else {
            GENERIQUES[k - TYPES_OPTION.len()].to_string()
        };
        format!("{} | {}", TYPES_DECISION[kind], nom)
    }
}

/// L'objet (carte) dont parle une option, s'il y en a un.
fn objet_de(c: Choice) -> Option<ObjectId> {
    match c {
        Choice::Play(o)
        | Choice::Activate(o, _)
        | Choice::Pitch(o)
        | Choice::Defend(o)
        | Choice::Arsenal(o)
        | Choice::PitchToBottom(o)
        | Choice::Object(o) => Some(o),
        Choice::Target(Target::Object(r)) => Some(r.id),
        _ => None,
    }
}

/// Les caractéristiques de chaque option de `d`, pour le joueur qui
/// décide : `f(option, code, valeur)`. `b1` : l'index de l'option que B1
/// choisirait.
pub fn caracteristiques_options(
    gs: &GameState,
    d: &Decision,
    b1: usize,
    f: &mut impl FnMut(usize, u32, f32),
) {
    let v = Vue::new(gs, d.player);
    let kind = index_type_decision(d.kind);
    let gen = |k: u32| code_generique(kind, k);
    let moi = v.moi();
    let adv = v.adversaire();
    // Contexte commun.
    let maillon = v.maillon();
    let restant = maillon.filter(|m| m.defenseur == moi).map(|m| {
        let def: i16 = v.defenseurs().iter().map(|&c| v.defense(c).max(0)).sum();
        (v.puissance(m.attaque) - def).max(0) as i32
    });
    let reste_a_payer = v.reste_a_payer();
    let flottantes = v.points_de_ressource() as u32;
    let reaction = v.etape() == Some(CombatStep::Reaction);
    for (i, &c) in d.options.iter().enumerate() {
        let typ = index_type_option(c);
        f(i, gen(typ as u32), 1.0);
        if i == b1 {
            f(i, gen(G_CHOIX_DE_B1), 1.0);
        }
        match c {
            Choice::Pass => {
                f(i, gen(G_PASSER_POINTS_D_ACTION), v.points_d_action() as f32);
                f(i, gen(G_PASSER_RESSOURCES_FLOTTANTES), flottantes as f32);
                f(i, gen(G_PASSER_CARTES_EN_MAIN), v.ma_main().len() as f32);
                if v.mon_tour() {
                    f(i, gen(G_PASSER_MON_TOUR), 1.0);
                }
                if v.combat_ouvert() {
                    f(i, gen(G_PASSER_COMBAT_OUVERT), 1.0);
                }
                f(i, gen(G_PASSER_VIE_10), v.vie(moi) as f32 / 10.0);
                f(i, gen(G_PASSER_VIE_ADVERSE_10), v.vie(adv) as f32 / 10.0);
                f(i, gen(G_PASSER_OPTIONS), d.options.len() as f32);
                if gs.player(moi).arsenal.is_some() {
                    f(i, gen(G_PASSER_ARSENAL_OCCUPE), 1.0);
                }
                if let Some(r) = restant {
                    f(i, gen(G_PASSER_DEGATS_RESTANTS), r as f32);
                    if r >= v.vie(moi) {
                        f(i, gen(G_PASSER_DEGATS_MORTELS), 1.0);
                    }
                }
            }
            Choice::Player(p) | Choice::Target(Target::Player(p)) | Choice::Zone(p, _) => {
                f(i, gen(if p == moi { G_A_MOI } else { G_ADVERSE }), 1.0);
            }
            Choice::Number(n) | Choice::Mode(n) | Choice::Trigger(n) => {
                f(i, gen(G_NUMERO), n as f32);
            }
            _ => {}
        }
        let Some(o) = objet_de(c) else { continue };
        if !v.visible(o) {
            continue;
        }
        let carte = v.carte(o);
        let obj = gs.obj(o);
        f(i, code_carte(kind, typ, obj.card), 1.0);
        f(i, gen(G_VALEUR_DE_PITCH), carte.pitch_value() as f32);
        let attaque = carte.is_attack_card();
        let puissance = if attaque || matches!(obj.zone, Zone::Weapon) {
            v.puissance(o).max(0)
        } else {
            0
        };
        f(i, gen(G_PUISSANCE), puissance as f32);
        f(i, gen(G_DEFENSE), v.defense(o).max(0) as f32);
        if attaque {
            f(i, gen(G_CARTE_D_ATTAQUE), 1.0);
        }
        if v.mots_cles(o).has(Keywords::GO_AGAIN) {
            f(i, gen(G_GO_AGAIN), 1.0);
        }
        if carte.types.has(Types::DEFENSE_REACTION) {
            f(i, gen(G_REACTION_DE_DEFENSE), 1.0);
        }
        if carte.types.has(Types::ATTACK_REACTION) {
            f(i, gen(G_REACTION_D_ATTAQUE), 1.0);
        }
        if carte.types.has(Types::INSTANT) {
            f(i, gen(G_INSTANT), 1.0);
        }
        if carte.is_action() && !attaque {
            f(i, gen(G_ACTION_SANS_ATTAQUE), 1.0);
        }
        match obj.zone {
            Zone::Arsenal => f(i, gen(G_DEPUIS_L_ARSENAL), 1.0),
            Zone::Hand | Zone::Deck | Zone::Pitch | Zone::Graveyard | Zone::Banished => {}
            _ => f(i, gen(G_OBJET_DE_L_ARENE), 1.0),
        }
        if obj.controller != moi {
            f(i, gen(G_ADVERSE), 1.0);
        } else if matches!(c, Choice::Target(_) | Choice::Object(_)) {
            f(i, gen(G_A_MOI), 1.0);
        }
        match c {
            Choice::Play(_) | Choice::Activate(..) => {
                let cout = match c {
                    Choice::Activate(_, k) => v.cout_activation(o, k),
                    _ => v.cout(o),
                };
                f(i, gen(G_COUT), cout as f32);
                if cout <= flottantes {
                    f(i, gen(G_PAYABLE_SANS_PITCHER), 1.0);
                }
                if puissance as i32 >= v.vie(adv) {
                    f(i, gen(G_ATTAQUE_MORTELLE), 1.0);
                }
                if reaction {
                    f(i, gen(G_JOUER_ETAPE_DE_REACTION), 1.0);
                }
            }
            Choice::Defend(_) => {
                let def = v.defense(o).max(0) as i32;
                let r = restant.unwrap_or(0);
                f(i, gen(G_DEFENSE_UTILE), def.min(r) as f32);
                f(i, gen(G_DEFENSE_EN_TROP), (def - r).max(0) as f32);
                if v.vie(moi) <= 10 {
                    f(i, gen(G_DEFENDRE_VIE_SOUS_10), 1.0);
                }
            }
            Choice::Pitch(_) => {
                let p = carte.pitch_value() as i32;
                let reste = reste_a_payer.unwrap_or(1) as i32;
                f(i, gen(G_PITCH_EN_TROP), (p - reste).max(0) as f32);
                if p >= reste {
                    f(i, gen(G_PITCH_SUFFISANT), 1.0);
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Poids.

/// Les poids appris, rangés par nom (indépendants de la base de cartes).
#[derive(Clone, Debug, Default)]
pub struct ModeleImitation {
    pub poids: Vec<(String, f32)>,
}

/// Fichier des poids par défaut.
pub const MODELE_IMITATION: &str = include_str!("../../../data/imitation/politique.txt");

impl ModeleImitation {
    /// Lit un fichier de poids (`nom = poids` par ligne, `#` : commentaire).
    pub fn lire(texte: &str) -> Result<Self, String> {
        crate::b3::Modele::lire(texte).map(|m| ModeleImitation { poids: m.poids })
    }

    pub fn par_defaut() -> &'static ModeleImitation {
        static M: OnceLock<ModeleImitation> = OnceLock::new();
        M.get_or_init(|| {
            ModeleImitation::lire(MODELE_IMITATION).expect("data/imitation/politique.txt valide")
        })
    }

    /// Un modèle lu dans un fichier (une fois par chemin).
    pub fn depuis_fichier(chemin: &str) -> Result<&'static ModeleImitation, String> {
        static CACHE: OnceLock<Mutex<HashMap<String, &'static ModeleImitation>>> = OnceLock::new();
        let mut cache = CACHE.get_or_init(Default::default).lock().unwrap();
        if let Some(m) = cache.get(chemin) {
            return Ok(m);
        }
        let texte =
            std::fs::read_to_string(chemin).map_err(|e| format!("lecture de {chemin} : {e}"))?;
        let m: &'static ModeleImitation = Box::leak(Box::new(ModeleImitation::lire(&texte)?));
        cache.insert(chemin.to_string(), m);
        Ok(m)
    }

    /// Les poids rangés par code pour la base `db` (gardés en cache par
    /// modèle et par base).
    pub fn indexer(&'static self, db: &CardDb) -> Arc<PoidsImitation> {
        type Cle = (usize, usize);
        static CACHE: OnceLock<Mutex<HashMap<Cle, Arc<PoidsImitation>>>> = OnceLock::new();
        let cle = (self as *const _ as usize, db as *const _ as usize);
        let mut cache = CACHE.get_or_init(Default::default).lock().unwrap();
        cache
            .entry(cle)
            .or_insert_with(|| Arc::new(self.indexer_sans_cache(db)))
            .clone()
    }

    fn indexer_sans_cache(&self, db: &CardDb) -> PoidsImitation {
        let par_nom: HashMap<&str, f32> =
            self.poids.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        let mut p = PoidsImitation {
            generique: vec![0.0; 16 * 256],
            cartes: vec![0.0; 256 * db.len()],
            nb_cartes: db.len(),
        };
        for kind in 0..16u8 {
            for k in 0..NB_GEN as u32 {
                let code = code_generique(kind, k);
                if let Some(&w) = par_nom.get(nom_code(db, code).as_str()) {
                    p.generique[code as usize] = w;
                }
            }
        }
        // Un type de décision absent du fichier (jamais vu à l'apprentissage) :
        // la politique y joue comme B1.
        for (kind, nom) in TYPES_DECISION.iter().enumerate() {
            let prefixe = format!("{nom} | ");
            if !self.poids.iter().any(|(k, _)| k.starts_with(&prefixe)) {
                p.generique[code_generique(kind as u8, G_CHOIX_DE_B1) as usize] = 1.0;
            }
        }
        // Cartes : seulement les noms présents dans le fichier.
        let mut par_carte: HashMap<String, Vec<CardId>> = HashMap::new();
        for i in 0..db.len() {
            let c = CardId(i as u16);
            par_carte.entry(nom_carte(db, c)).or_default().push(c);
        }
        for (nom, &w) in &par_nom {
            let mut morceaux = nom.splitn(3, " | ");
            let (Some(k), Some(t), Some(reste)) =
                (morceaux.next(), morceaux.next(), morceaux.next())
            else {
                continue;
            };
            let Some(carte) = reste.strip_prefix("carte ") else {
                continue;
            };
            let (Some(kind), Some(typ)) = (
                TYPES_DECISION.iter().position(|n| *n == k),
                TYPES_OPTION.iter().position(|n| *n == t),
            ) else {
                continue;
            };
            for &c in par_carte.get(carte).map(|v| v.as_slice()).unwrap_or(&[]) {
                p.cartes[(kind * 16 + typ) * db.len() + c.0 as usize] = w;
            }
        }
        p
    }
}

/// Les poids rangés par code (rapides à lire).
#[derive(Clone, Debug)]
pub struct PoidsImitation {
    generique: Vec<f32>,
    /// Par (type de décision × 16 + type d'option) × nombre de cartes + carte.
    cartes: Vec<f32>,
    nb_cartes: usize,
}

impl PoidsImitation {
    pub fn poids(&self, code: u32) -> f32 {
        if code >> 31 == 1 {
            let ligne = (code >> 22 & 0xFF) as usize;
            self.cartes
                .get(ligne * self.nb_cartes + (code & 0xFFFF) as usize)
                .copied()
                .unwrap_or(0.0)
        } else {
            self.generique.get(code as usize).copied().unwrap_or(0.0)
        }
    }

    /// L'option de plus haute note (la première en cas d'égalité).
    pub fn choisir(&self, g: &GameState, d: &Decision, b1: usize, notes: &mut Vec<f32>) -> usize {
        notes.clear();
        notes.resize(d.options.len(), 0.0);
        caracteristiques_options(g, d, b1, &mut |i, code, x| notes[i] += self.poids(code) * x);
        let mut best = 0;
        for i in 1..notes.len() {
            if notes[i] > notes[best] {
                best = i;
            }
        }
        best
    }
}

/// Le bot qui imite B3 (nom court `bi`, ou `bi@chemin` pour un autre
/// fichier de poids).
pub struct ImitationAgent {
    modele: &'static ModeleImitation,
    poids: Option<(usize, Arc<PoidsImitation>)>,
    b1: HeuristicAgent,
    notes: Vec<f32>,
}

impl ImitationAgent {
    pub fn new(modele: &'static ModeleImitation, b1: HeuristicAgent) -> Self {
        ImitationAgent {
            modele,
            poids: None,
            b1,
            notes: Vec::new(),
        }
    }
}

impl Agent for ImitationAgent {
    fn name(&self) -> &str {
        "imitation de B3"
    }

    fn choose(&mut self, state: &GameState, d: &Decision) -> usize {
        let b1 = self.b1.choose(state, d);
        if d.options.len() < 2 {
            return b1;
        }
        let adresse = &*state.db as *const CardDb as usize;
        if self.poids.as_ref().is_none_or(|(a, _)| *a != adresse) {
            self.poids = Some((adresse, self.modele.indexer(&state.db)));
        }
        let (_, p) = self.poids.as_ref().expect("poids rangés");
        p.choisir(state, d, b1, &mut self.notes)
    }
}

// ---------------------------------------------------------------------------
// Apprentissage.

/// Une décision récoltée : les caractéristiques de ses options et l'option
/// choisie par le bot imité.
#[derive(Clone, Debug, Default)]
pub struct Exemple {
    pub kind: u8,
    pub nb_options: u16,
    pub choisi: u16,
    /// Le choix de B1 (pour comparer).
    pub b1: u16,
    /// (option, code, valeur).
    pub caracs: Vec<(u16, u32, f32)>,
    /// Options aussi justes que `choisi` (vide : seulement `choisi`). Voir
    /// [`regrouper_defenses`].
    pub acceptables: Vec<u16>,
}

impl Exemple {
    /// Récolte d'une décision : `choisi` est l'option prise par le bot imité.
    pub fn nouveau(g: &GameState, d: &Decision, b1: usize, choisi: usize) -> Self {
        let mut caracs = Vec::new();
        caracteristiques_options(g, d, b1, &mut |i, code, x| caracs.push((i as u16, code, x)));
        Exemple {
            kind: index_type_decision(d.kind),
            nb_options: d.options.len() as u16,
            choisi: choisi as u16,
            b1: b1 as u16,
            caracs,
            acceptables: Vec::new(),
        }
    }

    /// L'option `o` est-elle un bon choix (celui du bot imité ou un choix
    /// équivalent) ?
    pub fn juste(&self, o: usize) -> bool {
        if self.acceptables.is_empty() {
            o == self.choisi as usize
        } else {
            self.acceptables.contains(&(o as u16))
        }
    }

    /// Code de la carte de l'option `o` pour une décision de défense.
    fn carte_defendue(&self, o: u16) -> Option<u32> {
        self.caracs
            .iter()
            .find(|&&(i, c, _)| i == o && c >> 31 == 1 && (c >> 22 & 0xF) == 6)
            .map(|&(_, c, _)| c)
    }

    /// Écriture binaire (petit-boutiste) : kind, nb, choisi, b1, n, puis n ×
    /// (option, code, valeur).
    pub fn ecrire(&self, w: &mut Vec<u8>) {
        w.push(self.kind);
        w.extend_from_slice(&self.nb_options.to_le_bytes());
        w.extend_from_slice(&self.choisi.to_le_bytes());
        w.extend_from_slice(&self.b1.to_le_bytes());
        w.extend_from_slice(&(self.caracs.len() as u32).to_le_bytes());
        for &(o, c, x) in &self.caracs {
            w.extend_from_slice(&o.to_le_bytes());
            w.extend_from_slice(&c.to_le_bytes());
            w.extend_from_slice(&x.to_le_bytes());
        }
    }

    pub fn lire(r: &mut &[u8]) -> Option<Self> {
        fn prendre<'a>(r: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
            if r.len() < n {
                return None;
            }
            let (a, b) = r.split_at(n);
            *r = b;
            Some(a)
        }
        let u16_ = |r: &mut &[u8]| prendre(r, 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        let u32_ = |r: &mut &[u8]| {
            prendre(r, 4).map(|b| u32::from_le_bytes(b.try_into().expect("4 octets")))
        };
        let kind = prendre(r, 1)?[0];
        let nb_options = u16_(r)?;
        let choisi = u16_(r)?;
        let b1 = u16_(r)?;
        let n = u32_(r)? as usize;
        let mut caracs = Vec::with_capacity(n);
        for _ in 0..n {
            let o = u16_(r)?;
            let c = u32_(r)?;
            let x = f32::from_bits(u32_(r)?);
            caracs.push((o, c, x));
        }
        Some(Exemple {
            kind,
            nb_options,
            choisi,
            b1,
            caracs,
            acceptables: Vec::new(),
        })
    }
}

/// Défense : B3 choisit tout son bloc d'un coup puis le déclare carte par
/// carte, dans un ordre sans importance. Pour chaque décision d'une suite de
/// défenses (les exemples d'un joueur dans l'ordre, une suite se termine
/// par « passer »), toute carte du bloc pas encore déclarée est un bon
/// choix ; « passer » seulement quand le bloc est complet.
pub fn regrouper_defenses(exemples: &mut [Exemple]) {
    let defense = index_type_decision(DecisionKind::Defend);
    let mut debut = 0;
    let mut i = 0;
    while i < exemples.len() {
        if exemples[i].kind != defense {
            debut = i + 1;
            i += 1;
            continue;
        }
        let e = &exemples[i];
        let fin_de_suite = e.carte_defendue(e.choisi).is_none();
        if fin_de_suite {
            let suite = &mut exemples[debut..=i];
            let bloc: Vec<u32> = suite
                .iter()
                .filter_map(|e| e.carte_defendue(e.choisi))
                .collect();
            for k in 0..suite.len() {
                let mut reste = bloc.clone();
                for e in &suite[..k] {
                    if let Some(c) = e.carte_defendue(e.choisi) {
                        if let Some(j) = reste.iter().position(|&r| r == c) {
                            reste.swap_remove(j);
                        }
                    }
                }
                if reste.is_empty() {
                    continue;
                }
                let e = &mut suite[k];
                e.acceptables = (0..e.nb_options)
                    .filter(|&o| e.carte_defendue(o).is_some_and(|c| reste.contains(&c)))
                    .collect();
                if !e.acceptables.contains(&e.choisi) {
                    e.acceptables.push(e.choisi);
                }
            }
            debut = i + 1;
        }
        i += 1;
    }
}

/// Résultat d'un apprentissage.
pub struct Appris {
    /// (code, poids), poids non nuls.
    pub poids: Vec<(u32, f64)>,
}

/// Note de chaque option d'un exemple avec des poids rangés par index.
fn notes(e: &Exemple, idx: &HashMap<u32, usize>, w: &[f64], out: &mut Vec<f64>) {
    out.clear();
    out.resize(e.nb_options as usize, 0.0);
    for &(o, c, x) in &e.caracs {
        if let Some(&j) = idx.get(&c) {
            out[o as usize] += w[j] * x as f64;
        }
    }
}

/// Apprend les poids par descente de gradient (AdaGrad, `epoques` passages
/// sur les données, pénalité `lambda` × Σ poids² / nb d'exemples). Les
/// poids partent de « choix de B1 = 1 » (la politique de départ est B1).
pub fn apprendre(exemples: &[Exemple], epoques: usize, pas: f64, lambda: f64) -> Appris {
    let mut idx: HashMap<u32, usize> = HashMap::new();
    let mut codes: Vec<u32> = Vec::new();
    for e in exemples {
        for &(_, c, _) in &e.caracs {
            idx.entry(c).or_insert_with(|| {
                codes.push(c);
                codes.len() - 1
            });
        }
    }
    let n = codes.len();
    let mut w = vec![0.0f64; n];
    for (j, &c) in codes.iter().enumerate() {
        if c >> 31 == 0 && (c & 0xFF) == G_CHOIX_DE_B1 {
            w[j] = 1.0;
        }
    }
    let mut g2 = vec![1e-8f64; n];
    let reg = lambda / exemples.len().max(1) as f64;
    let mut s = Vec::new();
    let mut ordre: Vec<usize> = (0..exemples.len()).collect();
    let mut rng = fab_engine::Rng::new(12345);
    for _ in 0..epoques {
        // Mélange (Fisher-Yates).
        for i in (1..ordre.len()).rev() {
            let j = (rng.next_u64() % (i as u64 + 1)) as usize;
            ordre.swap(i, j);
        }
        for &k in &ordre {
            let e = &exemples[k];
            notes(e, &idx, &w, &mut s);
            let m = s.iter().cloned().fold(f64::MIN, f64::max);
            let mut z = 0.0;
            for x in s.iter_mut() {
                *x = (*x - m).exp();
                z += *x;
            }
            for x in s.iter_mut() {
                *x /= z;
            }
            // Gradient de −log Σ_{a juste} p_a : Σ (p_o − q_o) x, avec
            // q_o = p_o / Σ_{a juste} p_a pour une option juste, 0 sinon.
            let pj: f64 = (0..s.len()).filter(|&o| e.juste(o)).map(|o| s[o]).sum();
            for &(o, c, x) in &e.caracs {
                let j = idx[&c];
                let q = if e.juste(o as usize) {
                    s[o as usize] / pj
                } else {
                    0.0
                };
                let mut gr = (s[o as usize] - q) * x as f64;
                gr += reg * w[j];
                g2[j] += gr * gr;
                w[j] -= pas * gr / g2[j].sqrt();
            }
        }
    }
    Appris {
        poids: codes
            .into_iter()
            .zip(w)
            .filter(|(_, w)| w.abs() > 1e-6)
            .collect(),
    }
}

/// Mesures sur des exemples : (perte logarithmique moyenne, part des choix
/// prédits, part des choix de B1 égaux au choix imité), par type de
/// décision et au total (index 16).
pub fn mesurer(exemples: &[Exemple], poids: &[(u32, f64)]) -> Vec<(u64, f64, u64, u64)> {
    let idx: HashMap<u32, usize> = poids
        .iter()
        .enumerate()
        .map(|(j, (c, _))| (*c, j))
        .collect();
    let w: Vec<f64> = poids.iter().map(|p| p.1).collect();
    let mut r = vec![(0u64, 0.0f64, 0u64, 0u64); 17];
    let mut s = Vec::new();
    for e in exemples {
        notes(e, &idx, &w, &mut s);
        let mut best = 0;
        for i in 1..s.len() {
            if s[i] > s[best] {
                best = i;
            }
        }
        let m = s.iter().cloned().fold(f64::MIN, f64::max);
        let z: f64 = s.iter().map(|x| (x - m).exp()).sum();
        let pj: f64 = (0..s.len())
            .filter(|&o| e.juste(o))
            .map(|o| (s[o] - m).exp())
            .sum();
        let perte = -(pj / z).ln();
        for k in [e.kind as usize, 16] {
            r[k].0 += 1;
            r[k].1 += perte;
            r[k].2 += e.juste(best) as u64;
            r[k].3 += e.juste(e.b1 as usize) as u64;
        }
    }
    r
}

/// Le fichier de poids (lisible), poids triés par type de décision.
pub fn ecrire_modele(db: &CardDb, poids: &[(u32, f64)], entete: &str) -> String {
    let mut lignes: Vec<(u32, String, f64)> = poids
        .iter()
        .map(|&(c, w)| {
            let kind = if c >> 31 == 1 { c >> 26 & 0xF } else { c >> 8 };
            (kind, nom_code(db, c), w)
        })
        .collect();
    lignes.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut s = String::new();
    for l in entete.lines() {
        s.push_str("# ");
        s.push_str(l);
        s.push('\n');
    }
    for (_, nom, w) in lignes {
        s.push_str(&format!("{nom} = {w:+.4}\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_index_des_caracteristiques_suivent_la_liste() {
        assert_eq!(G_CHOIX_DE_B1 as usize, TYPES_OPTION.len());
        assert_eq!(G_JOUER_ETAPE_DE_REACTION as usize, NB_GEN - 1);
        assert_eq!(GENERIQUES[(G_PITCH_EN_TROP - 16) as usize], "pitch en trop");
    }
}
