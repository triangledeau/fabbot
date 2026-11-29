// Arsenal sur Android : adaptation de la page PC au téléphone.
//
// Servi par l'appli à /android/mobile.js et ajouté à la fin du <head> de
// la page (crates/android/src/serveur.rs). Règle : toute adaptation passe
// par ce fichier et mobile.css, jamais par crates/ui/web/.
//
// Les sélecteurs de la page PC utilisés ici (querySelector, closest,
// getElementById…) sont vérifiés par crates/android/tests/selecteurs.rs.
// Les classes créées ici commencent par « android ».
//
// Jalon 3 (docs/android.md, maquette docs/android/maquette-jalon-3.html) :
// - partie : barre du haut (menu, score, journal), colonne de droite du PC
//   rangée dans un tiroir, appui long sur une carte = fiche de la carte,
//   permanents identiques regroupés (×N) ;
// - Jouer : visage du héros centré sur les yeux, symbole « réglé pour le bot ».
"use strict";

(function () {
  // Marque la page : mobile.css ne s'applique qu'à html.android, la page
  // PC reste donc inchangée hors de l'appli.
  const html = document.documentElement;
  html.classList.add("android");

  const SVG = {
    menu: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h16"/></svg>',
    annuler: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 14 4 9l5-5"/><path d="M4 9h11a5 5 0 0 1 0 10h-3"/></svg>',
    journal: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h11a2 2 0 0 1 2 2v16H8a2 2 0 0 1-2-2z"/><path d="M6 19a2 2 0 0 1 2-2h11M10 8h6M10 12h6"/></svg>',
  };
  // Tête de robot verte, cochée : « réglé pour le bot ».
  const ROBOT = '<svg class="android-robot" viewBox="0 0 32 32" role="img" aria-label="Réglé pour le bot"><title>Réglé pour le bot</title>'
    + '<path d="M16 3v4" stroke="#63c98b" stroke-width="2" stroke-linecap="round"/><circle cx="16" cy="3" r="1.8" fill="#63c98b"/>'
    + '<rect x="5" y="8" width="20" height="16" rx="5" fill="none" stroke="#63c98b" stroke-width="2"/>'
    + '<circle cx="11.5" cy="15" r="2.2" fill="#63c98b"/><circle cx="18.5" cy="15" r="2.2" fill="#63c98b"/>'
    + '<path d="M11 20h8M2.5 13v5" stroke="#63c98b" stroke-width="2" stroke-linecap="round"/>'
    + '<circle cx="25" cy="24" r="6" fill="#63c98b"/><path d="M22.2 24.2l2 2 3.8-4" fill="none" stroke="#0a0d13" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>';

  // Point entre les yeux de chaque héros, en fraction de la carte (image
  // « large » de LSS, 546 × 763), noté à la main le 2026-11-28. Un héros
  // absent de la table (deck maison) prend le point par défaut.
  const YEUX = {
    FR_IRA001: [0.50, 0.205], FR_MPW004: [0.437, 0.225], FR_SDO001: [0.55, 0.212],
    FR_SBR001: [0.436, 0.295], FR_SIY001: [0.543, 0.199], FR_ROS002: [0.436, 0.234],
    FR_IAR002: [0.50, 0.225], UPR002: [0.50, 0.245], FR_SAR001: [0.38, 0.238],
    FR_ROS008: [0.565, 0.244],
  };
  const YEUX_DEFAUT = [0.5, 0.22];

  // ---------- Jouer : tuiles de decks ----------
  // Carte affichée à 420 points de large ; les yeux à 60 points du bord
  // gauche, au milieu de la hauteur de la tuile (50 points).
  function tuilesDeDecks(racine) {
    for (const t of racine.querySelectorAll(".dk")) {
      if (t.dataset.android) continue;
      t.dataset.android = "1";
      const art = t.querySelector(".dart");
      if (art) {
        const [x, y] = YEUX[art.dataset.art] || YEUX_DEFAUT;
        const L = 420, H = L * 763 / 546;
        art.style.setProperty("--android-x", (60 - x * L).toFixed(1) + "px");
        art.style.setProperty("--android-y", (25 - y * H).toFixed(1) + "px");
      }
      // Sous-titre « Héros · Source » : le nom du héros est déjà sur la
      // tuile, on garde la source (elle tient alors sur la ligne).
      const sous = t.querySelector(".sub");
      if (sous && !sous.children.length && sous.textContent.includes(" · ")) {
        sous.title = sous.textContent;
        sous.textContent = sous.textContent.slice(sous.textContent.indexOf(" · ") + 3);
      }
      const pastilles = [...t.querySelectorAll(".pills .pill")];
      if (pastilles.some((p) => p.classList.contains("ok") && /réglé pour le bot/.test(p.textContent))) {
        t.classList.add("android-bot");
        const plus = t.querySelector(".more");
        if (plus) plus.insertAdjacentHTML("beforebegin", ROBOT);
      }
      // Card-pool complet : rien à signaler ; incomplet : le compte reste.
      for (const p of pastilles) if (/^\s*(\d+)\s*\/\s*\1\s*$/.test(p.textContent)) p.classList.add("android-plein");
    }
  }

  // ---------- Accueil : illustrations centrées sur le visage ----------
  // L'illustration remplit la tuile ; on la zoome (deux fois la largeur de
  // la tuile) et on place le point des yeux (table YEUX) à droite, sans
  // jamais laisser voir le cadre de la carte : ni le bandeau du nom (15 %
  // du haut de la carte), ni les bords (4 % de chaque côté). Un visage
  // très haut sur la carte reste donc un peu au-dessus du centre.
  const suivies = new WeakSet();
  const tailleTuiles = new ResizeObserver((entrees) => { for (const e of entrees) cadrerTuile(e.target); });
  // accueil.js pose l'image (style --art) quand la liste des héros arrive.
  const imageTuiles = new MutationObserver((ms) => { for (const m of ms) cadrerTuile(m.target); });
  function cadrerTuile(art) {
    const m = (art.style.getPropertyValue("--art") || "").match(/\/large\/([^./'"]+)\./);
    const W = art.clientWidth, H = art.clientHeight;
    if (!m || !W || !H) return;
    const [fx, fy] = YEUX[m[1]] || YEUX_DEFAUT;
    const L = Math.max(W * 2, H * 1.6), Hc = L * 763 / 546;
    // Visage aux deux tiers de la largeur : le titre est à gauche.
    const x = Math.min(-0.04 * L, Math.max(W - 0.96 * L, W * 0.66 - fx * L));
    const y = Math.min(-0.15 * Hc, Math.max(H - 0.55 * Hc, H / 2 - fy * Hc));
    art.style.setProperty("--android-taille", L.toFixed(1) + "px");
    art.style.setProperty("--android-x", x.toFixed(1) + "px");
    art.style.setProperty("--android-y", y.toFixed(1) + "px");
  }
  function tuilesAccueil() {
    for (const art of document.querySelectorAll("#v-accueil .ht .pic .art")) {
      if (!suivies.has(art)) {
        suivies.add(art);
        tailleTuiles.observe(art);
        imageTuiles.observe(art, { attributes: true, attributeFilter: ["style"] });
      }
      cadrerTuile(art);
    }
  }

  // ---------- Préparation de la manche (choix des 40 cartes) ----------
  // La page PC reconstruit toute la liste à chaque toucher : la liste
  // revenait en haut. On garde sa position tant qu'on reste à la même
  // étape de la même manche.
  const prepDefilement = { cle: null, haut: 0 };
  document.addEventListener("scroll", (e) => {
    if (e.target instanceof Element && e.target.matches("#preparation .abody")) prepDefilement.haut = e.target.scrollTop;
  }, true);
  function preparation() {
    const s = document.getElementById("preparation");
    // Au doigt, le « clic droit » de la page PC est l'appui long.
    for (const t of s ? s.querySelectorAll(".toast") : []) {
      if (t.textContent.includes("Clic droit")) t.textContent = t.textContent.replace("Clic droit", "Appui long");
    }
    const corps = s && s.querySelector(".abody");
    if (!corps || corps.dataset.android) return;
    corps.dataset.android = "1";
    const e = typeof etat !== "undefined" && etat ? etat : null;
    const cle = e && e.preparation ? `${e.match ? e.match.jouees : ""}|${e.preparation.etape}` : "";
    if (cle === prepDefilement.cle) corps.scrollTop = prepDefilement.haut;
    else {
      prepDefilement.cle = cle;
      prepDefilement.haut = 0;
      // Équipement validé : celui du bot vient d'être présenté, tout en bas
      // de la liste. On y descend pour qu'il se voie (demande d'Antoine du
      // 2026-11-29).
      if (s.querySelector(".eqslot.bot")) {
        requestAnimationFrame(() => corps.scrollTo({ top: corps.scrollHeight, behavior: "smooth" }));
      }
    }
    // Textes explicatifs retirés : de « Manche 1 · Départ : … · Le bot
    // commence. », on garde qui commence ; les renvois aux règles entre
    // parenthèses disparaissent.
    const src = s.querySelector(".asrc");
    if (src) {
      const m = src.textContent.match(/(Vous commencez|Le bot commence|Le bot choisit qui commence)\./);
      src.textContent = m ? m[0] : "";
    }
    for (const t of s.querySelectorAll(".aquestion > span, .eqslot > span")) {
      const court = t.textContent.replace(/\s*\([^)]*\)\s*$/, "");
      if (court !== t.textContent) t.textContent = court;
    }
  }

  // ---------- Partie ----------
  let barre = null;
  function creerBarre() {
    const jeu = document.querySelector("#v-partie main.jeu");
    if (!jeu || barre) return;
    barre = document.createElement("div");
    barre.className = "android-barre";
    barre.innerHTML = `<button type="button" class="android-b-menu" aria-label="Menu">${SVG.menu}</button>`
      + '<div class="android-titre"><b class="android-score"></b><span class="android-manche"></span></div>'
      + `<button type="button" class="android-b-annuler" aria-label="Annuler mon dernier choix">${SVG.annuler}</button>`
      + `<button type="button" class="android-b-journal" aria-label="Journal">${SVG.journal}</button>`;
    jeu.prepend(barre);
    barre.querySelector(".android-b-menu").addEventListener("click", () => ouvrir("menu"));
    barre.querySelector(".android-b-journal").addEventListener("click", () => ouvrir("journal"));
    // Annuler : le bouton « Annuler mon dernier choix » de la page PC.
    barre.querySelector(".android-b-annuler").addEventListener("click", () => {
      const a = document.getElementById("b-annuler");
      if (a && !a.disabled) a.click();
    });

    const voile = document.createElement("div");
    voile.className = "android-voile";
    voile.addEventListener("click", fermerTout);
    document.getElementById("v-partie").appendChild(voile);

    // L'aperçu de carte (#detail) quitte la colonne de droite : il devient
    // la fiche qui monte du bas. partie.js le retrouve par son identifiant.
    const detail = document.getElementById("detail");
    if (detail) document.getElementById("v-partie").appendChild(detail);

    // Le menu se referme quand on quitte la partie (lien Accueil…).
    const cote = document.querySelector("#v-partie .cote");
    if (cote) cote.addEventListener("click", (e) => { if (e.target.closest("a[href]")) fermerTout(); });
    document.addEventListener("arsenal:vue", fermerTout);
  }

  // Titre de la barre : « Hala 1 – 0 Dromai » (score du match, s'il a
  // plusieurs manches) et « Manche 2 » dessous.
  function majTitre() {
    if (!barre) return;
    // etat : l'état de la partie, variable globale de partie/partie.js.
    const e = typeof etat !== "undefined" && etat && !etat.aucune_partie ? etat : null;
    const vous = e && e.vous ? e.vous.heros : "", bot = e && e.bot ? e.bot.heros : "";
    const score = (document.getElementById("score") || {}).textContent || "";
    const m = score.match(/vous\s+(\d+)\s*–\s*(\d+)\s+bot/);
    const b = barre.querySelector(".android-score"), s = barre.querySelector(".android-manche");
    const gauche = vous || "Vous", droite = bot || "le bot";
    const cle = [gauche, droite, m ? m[1] + "-" + m[2] : ""].join("|");
    // Rien ne change dans la barre si le titre est le même (sinon
    // l'observateur de la page serait relancé sans fin).
    if (b.dataset.cle !== cle) {
      b.dataset.cle = cle;
      b.textContent = gauche + " ";
      if (m) { const n = document.createElement("span"); n.textContent = `${m[1]} – ${m[2]}`; b.append(n, " "); }
      else b.append("contre ");
      b.append(droite);
    }
    const a = document.getElementById("b-annuler"), ba = barre.querySelector(".android-b-annuler");
    if (a && ba.disabled !== a.disabled) ba.disabled = a.disabled;
    const info = (document.getElementById("info") || {}).textContent || "";
    if (s.textContent !== info) s.textContent = info;
  }

  // Tiroirs (menu à gauche, journal à droite) et fiche de carte. Le bouton
  // Retour d'Android les referme (une entrée d'historique sans changer
  // l'adresse, donc sans changer de volet).
  function ouvert() {
    return html.classList.contains("android-tiroir-menu") || html.classList.contains("android-tiroir-journal") || html.classList.contains("android-fiche");
  }
  function ouvrir(quoi) {
    const deja = ouvert();
    html.classList.remove("android-tiroir-menu", "android-tiroir-journal", "android-fiche");
    html.classList.add(quoi === "fiche" ? "android-fiche" : "android-tiroir-" + quoi);
    if (quoi === "journal") { const j = document.getElementById("journal"); if (j) j.scrollTop = j.scrollHeight; }
    if (!deja) history.pushState({ android: quoi }, "");
  }
  function fermerTout() {
    if (!ouvert()) return;
    html.classList.remove("android-tiroir-menu", "android-tiroir-journal", "android-fiche");
    if (history.state && history.state.android) history.back();
  }
  window.addEventListener("popstate", () => {
    html.classList.remove("android-tiroir-menu", "android-tiroir-journal", "android-fiche");
  });

  // Appui long sur une carte (la vôtre, celle du bot, sur la chaîne, dans
  // la pile…) : deux façons de la voir en grand, au choix dans le menu ☰
  // (demande d'Antoine du 2026-11-29) :
  // - « loupe » (par défaut) : la carte en grand au-dessus du doigt, tant
  //   que le doigt reste immobile ; elle disparaît dès qu'il bouge ou se lève ;
  // - « fiche » : la fiche qui monte du bas, avec la carte et son texte
  //   officiel (partie.js remplit #detail au survol ; on lui envoie ce survol).
  const CLE_MODE = "android-carte-en-grand";
  let mode = "loupe";
  try { if (localStorage.getItem(CLE_MODE) === "fiche") mode = "fiche"; } catch (err) { /* stockage indisponible : la loupe */ }
  const APPUI_LONG = { loupe: 300, fiche: 450 };
  // appui : carte touchée, en attente ; loupe : la loupe affichée.
  let appui = null, loupe = null, ignorerClicJusqua = 0;
  function fiche(carte) {
    carte.dispatchEvent(new MouseEvent("mouseenter"));
    const d = document.getElementById("detail");
    if (!d) return;
    // Le bouton Fermer est hors de #detail : partie.js en remplace le
    // contenu quand le texte officiel arrive.
    if (!document.querySelector(".android-fermer")) {
      const f = document.createElement("button");
      f.type = "button";
      f.className = "android-fermer";
      f.textContent = "Fermer";
      f.addEventListener("click", fermerTout);
      document.getElementById("v-partie").appendChild(f);
    }
    d.scrollTop = 0;
    ouvrir("fiche");
  }
  function montrerLoupe(carte, x, y) {
    cacherLoupe();
    const l = document.createElement("div");
    l.className = "android-loupe";
    l.setAttribute("aria-hidden", "true");
    const img = carte.querySelector(":scope > img");
    if (img && img.src) {
      // L'image déjà chargée tout de suite, et par-dessus l'image « large »
      // de LSS, plus nette, dès qu'elle arrive.
      for (const src of [img.src, img.src.replace("/normal/", "/large/")]) {
        if (src === l.lastChild?.src) continue;
        const g = document.createElement("img");
        g.alt = "";
        g.referrerPolicy = "no-referrer";
        g.addEventListener("error", () => g.remove(), { once: true });
        g.src = src;
        l.appendChild(g);
      }
      const p = carte.querySelector(".pastilles");
      if (p) { const q = p.cloneNode(true); q.className = "android-loupe-pastilles"; l.appendChild(q); }
    } else {
      // Carte sans image : son cadre dessiné, agrandi.
      const q = carte.cloneNode(true);
      q.classList.remove("sel", "on", "jouable", "engage");
      q.classList.add("android-loupe-carte");
      l.appendChild(q);
    }
    // Au-dessus du doigt, sinon dessous ; jamais hors de l'écran.
    const W = Math.min(window.innerWidth * 0.62, 280), H = W / 0.716;
    const gauche = Math.min(Math.max(8, x - W / 2), window.innerWidth - W - 8);
    let haut = y - H - 36;
    if (haut < 8) haut = Math.min(y + 36, window.innerHeight - H - 8);
    haut = Math.max(8, haut);
    l.style.cssText = `left:${gauche}px;top:${haut}px;width:${W}px;height:${H}px;transform-origin:${x - gauche}px ${y - haut}px`;
    document.body.appendChild(l);
    loupe = { l, x, y };
  }
  function cacherLoupe() {
    if (!loupe) return;
    loupe.l.remove();
    loupe = null;
  }
  // Une fiche s'ouvre aussi au toucher simple d'une carte qui ne propose
  // aucune action (carte du bot, cimetière ouvert…) : rien d'autre à faire.
  function annulerAppui() { if (appui) { clearTimeout(appui.t); appui = null; } }
  document.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse") return;
    cacherLoupe();
    const c = e.target.closest && e.target.closest("#v-partie .carte, #d-zone .carte, #v-apprendre .ct");
    if (!c || c.classList.contains("cachee")) return;
    // Didacticiel : la loupe seulement (pas de fiche), et seulement sur une
    // carte dont l'image est chargée.
    const didacticiel = c.classList.contains("ct");
    if (didacticiel && !c.querySelector(":scope > img")) return;
    annulerAppui();
    const x = e.clientX, y = e.clientY;
    appui = {
      x, y, t: setTimeout(() => {
        appui = null;
        // Le clic qui suit (au lever du doigt) n'agit pas sur la partie.
        ignorerClicJusqua = Infinity;
        if (mode === "fiche" && !didacticiel) fiche(c); else montrerLoupe(c, x, y);
      }, APPUI_LONG[mode]),
    };
  }, true);
  function bouge(x, y) {
    if (appui && Math.hypot(x - appui.x, y - appui.y) > 10) annulerAppui();
    if (loupe && Math.hypot(x - loupe.x, y - loupe.y) > 8) cacherLoupe();
  }
  document.addEventListener("pointermove", (e) => bouge(e.clientX, e.clientY), true);
  // Si la page défile sous le doigt, le navigateur n'envoie plus que ceux-là.
  document.addEventListener("touchmove", (e) => { if (e.touches[0]) bouge(e.touches[0].clientX, e.touches[0].clientY); }, { capture: true, passive: true });
  const fin = () => {
    annulerAppui();
    cacherLoupe();
    if (ignorerClicJusqua === Infinity) ignorerClicJusqua = performance.now() + 500;
  };
  document.addEventListener("pointerup", fin, true);
  document.addEventListener("pointercancel", fin, true);
  window.addEventListener("scroll", cacherLoupe, true);
  document.addEventListener("click", (e) => {
    if (performance.now() >= ignorerClicJusqua) return;
    ignorerClicJusqua = 0;
    e.preventDefault();
    e.stopPropagation();
  }, true);

  // Le choix loupe / fiche, dans le menu ☰ (parmi les options de la partie).
  function optionCarteEnGrand() {
    const g = document.getElementById("gopts");
    if (!g || g.querySelector("#android-o-fiche")) return;
    const lab = document.createElement("label");
    lab.title = "Sans cette case : la carte en grand au-dessus du doigt, tant qu'il reste immobile";
    lab.innerHTML = '<input type="checkbox" id="android-o-fiche"> Appui long : fiche avec le texte de la carte';
    const c = lab.querySelector("input");
    c.checked = mode === "fiche";
    c.addEventListener("change", () => {
      mode = c.checked ? "fiche" : "loupe";
      try { localStorage.setItem(CLE_MODE, mode); } catch (err) { /* réglage pour cette session seulement */ }
    });
    const avant = g.querySelector("button");
    g.insertBefore(lab, avant);
  }
  document.addEventListener("contextmenu", (e) => {
    if (e.target.closest && e.target.closest("#v-partie")) e.preventDefault();
  });
  // Toucher simple d'une carte sans action : la fiche directement.
  document.addEventListener("click", (e) => {
    const c = e.target.closest && e.target.closest("#plateau .carte");
    if (!c || c.classList.contains("cachee") || c.classList.contains("jouable")) return;
    if (c.closest(".hand") || c.classList.contains("on") || c.classList.contains("sel")) return;
    if (c.closest("button.z")) return; // cimetière, banni : la liste s'ouvre
    fiche(c);
  });

  // Permanents : les exemplaires identiques (même nom, mêmes compteurs) qui
  // ne proposent aucune action sont regroupés en une carte « ×N ». La page
  // PC ne regroupe qu'à partir de 4 (carte .pile-perm) : on garde son
  // nombre et on regroupe aussi par 2 et 3.
  function regrouperPermanents() {
    for (const p of document.querySelectorAll("#plateau .perms")) {
      if (p.dataset.android) continue;
      p.dataset.android = "1";
      const groupes = new Map();
      for (const c of p.children) {
        if (!c.classList.contains("carte") || c.classList.contains("jouable") || c.classList.contains("on") || c.classList.contains("sel")) continue;
        const cle = (c.getAttribute("title") || "").replace(/(\n| · )?\d+ exemplaires$/, "") + "|" + c.className.replace(/\b(pile-perm|engage)\b/g, "");
        const nb = c.querySelector(".nb-perm");
        const n = nb ? parseInt(nb.textContent.replace(/\D/g, ""), 10) || 1 : 1;
        const g = groupes.get(cle);
        if (!g) groupes.set(cle, { c, n });
        else { g.n += n; c.classList.add("android-cache"); }
      }
      for (const { c, n } of groupes.values()) {
        if (n < 2) continue;
        const nb = c.querySelector(".nb-perm");
        if (nb) nb.textContent = "×" + n;
        else { const s = document.createElement("span"); s.className = "android-nb"; s.textContent = "×" + n; c.appendChild(s); }
      }
    }
  }

  // Zone de la question et des boutons (#ruban) : repliée sur une ligne de
  // boutons qui défile de côté ; la poignée du haut la déplie vers le haut
  // (glisser ou toucher). Elle se replie d'elle-même à la décision suivante.
  function zoneDesBoutons() {
    const r = document.getElementById("ruban"), p = document.getElementById("plateau");
    if (!r || !p || r.querySelector(".android-poignee")) return;
    const poignee = document.createElement("div");
    poignee.className = "android-poignee";
    poignee.setAttribute("role", "button");
    poignee.setAttribute("aria-label", "Afficher tous les boutons");
    r.prepend(poignee);
    const deplier = (oui) => {
      html.classList.toggle("android-ruban-ouvert", oui);
      poignee.setAttribute("aria-label", oui ? "Replier les boutons" : "Afficher tous les boutons");
      if (!oui) r.scrollTop = 0;
    };
    // Hauteur de la zone repliée : la rangée du plateau garde cette hauteur.
    new ResizeObserver(() => {
      if (!html.classList.contains("android-ruban-ouvert") && r.offsetHeight) p.style.setProperty("--android-ruban-h", r.offsetHeight + "px");
    }).observe(r);
    let geste = null;
    poignee.addEventListener("pointerdown", (e) => {
      geste = { y: e.clientY, fait: false };
      poignee.setPointerCapture(e.pointerId);
    });
    poignee.addEventListener("pointermove", (e) => {
      if (!geste || geste.fait) return;
      const dy = geste.y - e.clientY;
      if (Math.abs(dy) < 24) return;
      geste.fait = true;
      deplier(dy > 0);
    });
    poignee.addEventListener("pointerup", () => {
      if (geste && !geste.fait) deplier(!html.classList.contains("android-ruban-ouvert"));
      geste = null;
    });
    poignee.addEventListener("pointercancel", () => { geste = null; });
    // Nouvelle décision du moteur (pas un simple bloqueur posé) : on replie.
    let cle = null;
    const options = document.getElementById("options");
    new MutationObserver((changements) => {
      // Cartes à choisir hors du plateau (Decompose : cartes du cimetière ;
      // ordre sous le deck) : la page PC les met parmi les boutons, ce qui
      // empilait les cartes et étirait les boutons sur toute la hauteur.
      // On les sort sur leur propre ligne, au-dessus des boutons. Seul un
      // nouveau rendu (des boutons ajoutés) remplace cette ligne.
      if (changements.some((m) => m.addedNodes.length)) {
        for (const x of r.querySelectorAll(":scope > .android-cartes")) x.remove();
        const cartes = options.querySelector(":scope > .order");
        if (cartes) { cartes.classList.add("android-cartes"); r.insertBefore(cartes, options); }
      }
      const e = typeof etat !== "undefined" && etat ? etat : null;
      const k = e ? `${e.film_no}|${e.decision ? e.decision.genre : ""}` : "";
      if (k !== cle) { cle = k; deplier(false); }
      // « Passer » toujours au même endroit : le dernier bouton, à droite,
      // qui ne défile pas avec les autres (mobile.css, .android-passer).
      const passe = e && e.decision ? e.decision.options.find((x) => x.passer) : null;
      for (const b of document.querySelectorAll("#options > button")) {
        b.classList.toggle("android-passer", !!passe && b.dataset.i === String(passe.i));
      }
    }).observe(options, { childList: true });
  }

  // ---------- Éditeur de deck (jalon 4) ----------
  // Un seul panneau à la fois : la collection (« Cartes ») ou le deck
  // (« Deck », avec le compte des 40 cartes). mobile.css montre l'un ou
  // l'autre selon la classe android-ed-deck de #ed-vue.
  function editeur() {
    const v = document.getElementById("ed-vue");
    if (!v) return;
    let barre = v.querySelector(":scope > .android-ed-onglets");
    if (!barre) {
      barre = document.createElement("nav");
      barre.className = "android-ed-onglets";
      barre.setAttribute("aria-label", "Panneau de l'éditeur");
      barre.innerHTML = '<button type="button" data-android-panneau="cartes">Cartes</button>' +
        '<button type="button" data-android-panneau="deck">Deck<b></b></button>';
      barre.addEventListener("click", (e) => {
        const b = e.target.closest("[data-android-panneau]");
        if (!b) return;
        v.classList.toggle("android-ed-deck", b.dataset.androidPanneau === "deck");
        editeur();
      });
      v.appendChild(barre);
      // Les boutons du deck qui filtrent la collection montrent la collection.
      v.addEventListener("click", (e) => {
        if (e.target.closest("#ed-dbody [data-montrer]")) { v.classList.remove("android-ed-deck"); editeur(); }
      });
    }
    // Bouton « Filtres » à côté de la recherche, avec le nombre de filtres
    // actifs (boutons enfoncés, mots-clés).
    const fbar = document.getElementById("ed-fbar");
    const cherche = fbar && fbar.querySelector(".search");
    if (cherche) {
      let bf = fbar.querySelector(".android-filtres-btn");
      if (!bf) {
        bf = document.createElement("button");
        bf.type = "button";
        bf.className = "android-filtres-btn";
        bf.innerHTML = "Filtres<b></b>";
        bf.addEventListener("click", () => {
          bf.setAttribute("aria-expanded", String(fbar.classList.toggle("android-filtres")));
        });
        bf.setAttribute("aria-expanded", "false");
        cherche.after(bf);
      }
      const n = fbar.querySelectorAll('.tg[aria-pressed="true"]:not([data-ff]), .tg[data-fk]').length;
      const t = n ? String(n) : "";
      if (bf.lastChild.textContent !== t) bf.lastChild.textContent = t;
    }
    const deck = v.classList.contains("android-ed-deck");
    for (const b of barre.querySelectorAll("button")) {
      b.setAttribute("aria-pressed", String((b.dataset.androidPanneau === "deck") === deck));
    }
    // Compte du deck repris de la jauge « Deck » du panneau (« 40 / 40 »).
    const jauge = v.querySelector('#ed-dhead .mt[data-cat="d"]');
    const compte = barre.querySelector("b");
    const texte = jauge ? jauge.querySelector(".v").textContent.replace(/\s+/g, "") : "";
    if (compte.textContent !== texte) compte.textContent = texte;
    compte.classList.toggle("android-ok", !!jauge && !!jauge.querySelector(".m.ok"));
  }

  // ---------- Téléchargements ----------
  // La page enregistre un fichier en cliquant un lien <a download> vers un
  // blob: (sauvegarde de partie, liste de deck, export de tournoi). Une
  // WebView n'en fait rien : on passe le contenu à l'appli (pont
  // ArsenalAndroid, ActiviteArsenal.kt), qui l'écrit dans Téléchargements.
  // Dans l'aperçu sur PC, le pont n'existe pas : le navigateur télécharge.
  function telechargementsVersAndroid() {
    const pont = window.ArsenalAndroid;
    if (!pont || typeof pont.enregistrer !== "function") return;
    const clic = HTMLAnchorElement.prototype.click;
    HTMLAnchorElement.prototype.click = function () {
      const href = this.href || "";
      if (!this.hasAttribute("download") || !/^(blob|data):/.test(href)) return clic.call(this);
      const nom = this.getAttribute("download") || "arsenal.txt";
      fetch(href)
        .then((r) => r.blob())
        .then((b) => new Promise((ok, ko) => {
          const l = new FileReader();
          l.onload = () => ok([b.type, String(l.result).split(",")[1] || ""]);
          l.onerror = () => ko(l.error);
          l.readAsDataURL(b);
        }))
        .then(([type, base64]) => pont.enregistrer(nom, type, base64))
        .catch(() => alert("Impossible d’enregistrer « " + nom + " »."));
    };
  }

  // ---------- Signalement de bug ----------
  // La page enregistre le signalement dans sauvegardes/bugs/, qui est sur
  // le téléphone dans le dossier privé de l'appli : personne ne peut l'y
  // lire. Après chaque signalement réussi, une copie part dans
  // Téléchargements/Arsenal (route /android/bug du serveur de l'appli),
  // pour qu'Antoine puisse l'envoyer.
  function bugsVersTelechargements() {
    const pont = window.ArsenalAndroid;
    if (!pont || typeof pont.enregistrer !== "function" || window.fetch.android) return;
    const f = window.fetch;
    window.fetch = function (url, opts) {
      const p = f.apply(this, arguments);
      if (url !== "/api/bug" || !opts || opts.method !== "POST") return p;
      p.then((r) => (r.ok ? r.clone().json() : null))
        .then((v) => {
          if (!v || !v.nom) return;
          const nom = v.nom + ".json";
          return f("/android/bug?nom=" + encodeURIComponent(v.nom))
            .then((r) => (r.ok ? r.text() : Promise.reject(new Error(String(r.status)))))
            .then((texte) => {
              pont.enregistrer(nom, "application/json", btoa(unescape(encodeURIComponent(texte))));
              // Le message de la page donne le chemin du dossier privé.
              setTimeout(() => {
                const m = document.getElementById("bug-msg");
                if (m) m.textContent = "Enregistré. Copie dans Téléchargements/Arsenal : " + nom + ". Merci !";
              }, 0);
            });
        })
        .catch(() => alert("Signalement enregistré, mais sa copie dans Téléchargements a échoué."));
      return p;
    };
    window.fetch.android = true;
  }

  // ---------- Presse-papiers ----------
  // « Copier » (export d'une liste de deck) : la page appelle
  // navigator.clipboard.writeText, que la WebView peut refuser ; avec le
  // pont, c'est le presse-papiers d'Android qui reçoit le texte.
  function pressePapiersAndroid() {
    const pont = window.ArsenalAndroid;
    if (!pont || typeof pont.copier !== "function") return;
    const ecrire = (t) => (pont.copier(String(t)) ? Promise.resolve() : Promise.reject(new Error("copie refusée")));
    try {
      if (navigator.clipboard) Object.defineProperty(navigator.clipboard, "writeText", { value: ecrire, configurable: true });
      else Object.defineProperty(navigator, "clipboard", { value: { writeText: ecrire }, configurable: true });
    } catch (err) { /* la page garde son message d'échec */ }
  }
  // Importer une liste (FaBrary…) : un bouton « Coller » au-dessus du
  // champ, plus simple que l'appui long dans le champ.
  const CHAMPS_A_COLLER = ["#dk-i-texte", "#ed-imp"];
  function lirePressePapiers() {
    const pont = window.ArsenalAndroid;
    if (pont && typeof pont.coller === "function") return Promise.resolve(pont.coller());
    if (navigator.clipboard && navigator.clipboard.readText) return navigator.clipboard.readText();
    return Promise.reject(new Error("presse-papiers indisponible"));
  }
  function boutonsColler() {
    for (const sel of CHAMPS_A_COLLER) {
      const champ = document.querySelector(sel);
      if (!champ || champ.previousElementSibling?.classList.contains("android-coller")) continue;
      const b = document.createElement("button");
      b.type = "button";
      b.className = "btn android-coller";
      b.textContent = "Coller la liste copiée";
      b.addEventListener("click", () => {
        lirePressePapiers()
          .then((t) => {
            if (!t || !t.trim()) { alert("Le presse-papiers est vide : copie d’abord la liste (sur FaBrary : « Copy » → « Copy deck list »)."); return; }
            champ.value = t;
            champ.dispatchEvent(new Event("input", { bubbles: true }));
          })
          .catch(() => alert("Impossible de lire le presse-papiers : fais un appui long dans le champ, puis « Coller »."));
      });
      champ.before(b);
    }
  }

  // ---------- Textes qui parlent de la souris ----------
  // Messages des decks et de l'éditeur : au doigt, le clic droit est
  // l'appui long, et on ne glisse pas de carte (le toucher l'ajoute).
  const TEXTES_AU_DOIGT = [
    ["#dk-l-arch .vide", "(clic droit ou ⋯ sur sa tuile)", "(appui long ou ⋯ sur sa tuile)"],
    ["#ed-dbody .tip", "Glisse une carte ici ou utilise le clic droit.", "Touche une carte dans « Cartes » ou fais un appui long dessus."],
    // Barre de Jouer : des libellés courts, pour qu'elle tienne sur une ligne.
    ["#dk-b-importer", "Importer une liste", "Importer"],
    ["#dk-b-imprimer", "Imprimer un deck", "Imprimer"],
    ['#dk-vue .top a[href="#archives"]', "Decks archivés", "Archives"],
    ["#dk-dlg-b .muted", "(Ctrl+Z pour revenir)", "(Annuler, dans la barre du haut, pour revenir)"],
  ];
  function textesAuDoigt() {
    for (const [sel, de, vers] of TEXTES_AU_DOIGT) {
      for (const el of document.querySelectorAll(sel)) {
        for (const n of el.childNodes) {
          if (n.nodeType === 3 && n.textContent.includes(de)) n.textContent = n.textContent.replace(de, vers);
        }
      }
    }
  }

  // ---------- Apprendre ----------
  // Le tapis du didacticiel (1 280 × 720 unités) prend toute la largeur de
  // l'écran : mobile.css lit cette échelle.
  function echelleApprendre() {
    html.style.setProperty("--android-ap-s", String(window.innerWidth / 1280));
  }
  // Le didacticiel dit « clique » : au doigt, on touche. Le texte du guide
  // arrive mot à mot (un <span> par mot) : « Clique » et « sur » sont deux
  // mots ; « Clique sur la carte » devient « Touche la carte ».
  const CLIQUE = /^([Cc])lique$/;
  function apprendreAuDoigt() {
    const v = document.getElementById("v-apprendre");
    if (!v || !v.querySelector(".ap-lecon")) return;
    for (const m of v.querySelectorAll(".ap-dit .mt, .ap-consigne .mt")) {
      const r = CLIQUE.exec(m.textContent);
      if (!r) continue;
      m.textContent = r[1] === "C" ? "Touche" : "touche";
      const espace = m.nextSibling, sur = espace && espace.nextSibling;
      if (espace && espace.nodeType === 3 && sur && sur.nodeType === 1 && sur.textContent === "sur") { espace.remove(); sur.remove(); }
    }
    for (const el of v.querySelectorAll(".ap-indice, .ap-q, .ap-dit, .ap-consigne")) {
      for (const n of el.childNodes) {
        if (n.nodeType === 3 && /[Cc]lique/.test(n.textContent)) {
          n.textContent = n.textContent.replace(/([Cc])lique sur/g, (t, c) => (c === "C" ? "Touche" : "touche")).replace(/([Cc])lique/g, (t, c) => (c === "C" ? "Touche" : "touche"));
        }
      }
    }
    // Récapitulatif d'un chapitre : la liste, illisible à l'échelle du
    // tapis, est recopiée sous le tapis, dans le guide.
    const recap = v.querySelector(".ap-recap ol"), guide = v.querySelector("#ap-guide .ap-dit");
    if (recap && guide && !guide.parentNode.querySelector(".android-recap")) {
      const liste = recap.cloneNode(true);
      liste.className = "android-recap";
      for (const li of liste.children) li.removeAttribute("style");
      guide.after(liste);
    }
    // Noms des zones : « Cimetière » ne tient pas entre deux zones.
    for (const s of v.querySelectorAll(".ap-slot span")) if (s.textContent === "Cimetière") s.textContent = "Cim.";
  }

  // Toucher un mot du jeu (souligné) : sa définition sous le texte du
  // guide ; le toucher encore la retire.
  document.addEventListener("click", (e) => {
    const m = e.target.closest && e.target.closest("#v-apprendre .ap-mot");
    if (!m) return;
    const guide = m.closest("#ap-guide");
    if (!guide) return;
    // Le mot seul, sans l'infobulle que la page PC ajoute dedans.
    const mot = [...m.childNodes].filter((n) => !(n.classList && n.classList.contains("ap-def"))).map((n) => n.textContent).join("").trim();
    const avant = guide.querySelector(".android-def");
    const meme = avant && avant.dataset.mot === mot;
    if (avant) avant.remove();
    for (const x of guide.querySelectorAll(".ap-mot.android-actif")) x.classList.remove("android-actif");
    if (meme) return;
    const d = document.createElement("div");
    d.className = "android-def";
    d.dataset.mot = mot;
    const b = document.createElement("b");
    b.textContent = mot.charAt(0).toUpperCase() + mot.slice(1) + " : ";
    d.append(b, m.dataset.def || "");
    (guide.querySelector(".ap-retour") || guide.querySelector(".ap-choix") || guide.querySelector(".ap-consigne") || guide.querySelector(".ap-dit")).after(d);
    m.classList.add("android-actif");
  });

  // ---------- Mise en route ----------
  function apresRendu() {
    regrouperPermanents();
    majTitre();
    tuilesAccueil();
    editeur();
    textesAuDoigt();
    apprendreAuDoigt();
    boutonsColler();
    const dk = document.getElementById("dk-vue");
    if (dk) tuilesDeDecks(dk);
  }
  let prevu = false;
  const observateur = new MutationObserver(() => {
    if (prevu) return;
    prevu = true;
    requestAnimationFrame(() => { prevu = false; apresRendu(); });
  });
  // Les animations de la page PC (finition.js, FX.apres) relèvent la
  // position des cartes juste après chaque rendu. Le regroupement doit être
  // fait avant : sinon les exemplaires cachés (×N) sont vus comme de
  // nouvelles cartes et s'envolent à chaque coup.
  function avantLesAnimations() {
    if (typeof FX === "undefined" || !FX || typeof FX.apres !== "function" || FX.apres.android) return;
    const apres = FX.apres;
    FX.apres = function (...args) {
      regrouperPermanents();
      return apres.apply(this, args);
    };
    FX.apres.android = true;
  }
  function demarrer() {
    avantLesAnimations();
    telechargementsVersAndroid();
    bugsVersTelechargements();
    pressePapiersAndroid();
    // Préparation : tout de suite après la reconstruction (avant que
    // l'écran ne soit redessiné), pour que la liste ne saute pas.
    const prep = document.getElementById("preparation");
    if (prep) new MutationObserver(preparation).observe(prep, { childList: true });
    echelleApprendre();
    window.addEventListener("resize", echelleApprendre);
    creerBarre();
    zoneDesBoutons();
    optionCarteEnGrand();
    observateur.observe(document.body, { childList: true, subtree: true, characterData: true });
    apresRendu();
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", demarrer);
  else demarrer();
})();
