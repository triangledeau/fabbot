# ===========================================================================
#  fabbot : travaux de nuit sur la Surface (chantier 0 de la feuille de route)
#
#  Lance, l'un apres l'autre, les travaux de la liste (tournois, mesures...),
#  et ecrit les resultats dans resultats\nuit\AAAA-MM-JJ\ :
#    resume.md        : le resume a lire le matin (une section par travail)
#    NN-nom.txt       : la sortie complete de chaque travail
#    travaux.txt      : la liste qui a ete lancee
#
#  Liste des travaux, par ordre de priorite :
#    1. resultats\nuit\a-faire.txt s'il existe (liste du soir, deposee par
#       une session Claude ou a la main ; deplacee dans le dossier du jour) ;
#    2. sinon tools\nuit\travaux.txt (liste par defaut, suivie par git).
#  Format d'une ligne :   nom | programme | arguments
#  (programme = un programme du paquet fab-sim : fab-sim, nuit-b3...)
#  Sections de la liste :
#    [ameliorer] : travaux lances chaque nuit (entrainement du bot) ;
#    [mesurer]   : travaux lances seulement si le bot a change depuis leur
#                  derniere mesure reussie (resultats\nuit\mesures\) ;
#                  sinon les memes graines redonneraient les memes chiffres.
#  Les lignes avant toute section sont lancees chaque nuit.
#
#  Veille : empechee seulement pendant les travaux (demande d'alimentation
#  Windows, et sur secteur capot et bouton d'alimentation sans effet), puis
#  reglages d'origine remis : la Surface peut se rendormir ensuite.
#
#  Options :
#    -Essai         : liste courte tools\nuit\essai.txt (quelques minutes),
#                     pour verifier que tout marche ;
#    -Fin 07:30     : heure limite ; un travail encore en cours est arrete,
#                     les suivants ne sont pas lances ;
#    -Discret       : priorite basse (pour garder le PC utilisable le jour) ;
#    -SansMiseAJour : ne fait pas le « git pull » ;
#    -Planifie      : lancement par la tache planifiee (23 h, ou rattrapage
#                     d'un depart manque) : le script ne fait rien hors de la
#                     plage -Heure .. -Fin (moins 1 h), ni si la nuit a deja
#                     ete lancee ;
#    -Heure 23:00   : debut de la plage (avec -Planifie) ;
#    -Mesurer       : lance aussi les mesures si le bot n'a pas change.
#  Mode d'emploi : docs\nuit.md
# ===========================================================================
param(
    [switch]$Essai,
    [string]$Fin = "07:30",
    [switch]$Discret,
    [switch]$SansMiseAJour,
    [switch]$Planifie,
    [string]$Heure = "23:00",
    [switch]$Mesurer
)

$ErrorActionPreference = "Continue"
$racine = Split-Path -Parent $PSScriptRoot
Set-Location $racine

# --- Lancement planifié : une seule fois par nuit, dans la plage horaire -----
# La tâche planifiée part à 23 h. Les déclencheurs « déverrouillage » et
# « réveil » du PC ont été retirés le 06/12 ; Windows peut encore rattraper
# un départ manqué (Surface en veille à 23 h). Hors de la plage, ou si la
# nuit a déjà été lancée, on s'arrête tout de suite.
if ($Planifie) {
    $maintenant = Get-Date
    $hDebut = [datetime]::ParseExact($Heure, "HH:mm", $null).TimeOfDay
    $hFin = [datetime]::ParseExact($Fin, "HH:mm", $null).TimeOfDay
    $soir = $maintenant.Date
    if ($hFin -le $hDebut -and $maintenant.TimeOfDay -lt $hFin) { $soir = $soir.AddDays(-1) }
    $ouverture = $soir.Add($hDebut)
    $fermeture = $soir.Add($hFin)
    if ($fermeture -le $ouverture) { $fermeture = $fermeture.AddDays(1) }
    # Moins d'une heure avant la fin : pas la peine de commencer.
    if ($maintenant -lt $ouverture -or $maintenant -gt $fermeture.AddHours(-1)) { exit 0 }
    $baseNuit = Join-Path $racine "resultats\nuit"
    New-Item -ItemType Directory -Force -Path $baseNuit | Out-Null
    $marque = Join-Path $baseNuit "derniere-nuit.txt"
    $cle = $soir.ToString("yyyy-MM-dd")
    if ($Essai) { $cle += "-essai" }
    if ((Test-Path $marque) -and ((Get-Content $marque -TotalCount 1) -eq $cle)) { exit 0 }
    Set-Content -Path $marque -Value $cle -Encoding ASCII
}

# --- Veille : empêchée seulement pendant le calcul ---------------------------
# Trois protections, retirées à la fin des travaux (bloc finally plus bas)
# pour que la Surface puisse se rendormir ensuite :
#  1. une « demande d'alimentation » Windows (visible avec powercfg /requests) :
#     pas de veille par inactivité (l'écran peut s'éteindre) ;
#  2. le même effet par SetThreadExecutionState (première version du script) ;
#  3. sur secteur, la fermeture du capot ne fait rien et le bouton
#     d'alimentation éteint seulement l'écran. La nuit du 30/11, la Surface
#     s'est endormie pendant le calcul (de 23 h 09 à 4 h 12 environ) malgré 2 :
#     une veille demandée par le bouton ou le capot passe outre. Les réglages
#     d'origine sont notés dans resultats\nuit\veille-a-retablir.txt et remis
#     à la fin (ou au lancement suivant, si le script a été tué).
# Le menu Démarrer > Mettre en veille, lui, met toujours le PC en veille.
Add-Type -Namespace Fabbot -Name Veille -MemberDefinition @"
[DllImport("kernel32.dll")]
public static extern uint SetThreadExecutionState(uint esFlags);
[StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
public struct Raison {
    public uint Version;
    public uint Flags;
    [MarshalAs(UnmanagedType.LPWStr)] public string Texte;
}
[DllImport("kernel32.dll", SetLastError = true)]
public static extern IntPtr PowerCreateRequest(ref Raison raison);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool PowerSetRequest(IntPtr demande, int type);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool PowerClearRequest(IntPtr demande, int type);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool CloseHandle(IntPtr h);
"@
try { Add-Type -AssemblyName System.Windows.Forms } catch { }
$script:demandeVeille = [IntPtr]::Zero
$fichierVeille = Join-Path $racine "resultats\nuit\veille-a-retablir.txt"
# Réglages sur secteur pendant le calcul : alias powercfg, valeur voulue,
# valeur de repli si Windows refuse la première.
$reglagesBoutons = @(
    @("LIDACTION", 0, 0),       # fermeture du capot : ne rien faire
    @("PBUTTONACTION", 4, 0),   # bouton d'alimentation : éteindre l'écran (sinon : ne rien faire)
    @("SBUTTONACTION", 0, 0)    # bouton de veille : ne rien faire
)
function Lire-ReglageSecteur([string]$groupe, [string]$alias) {
    # /qh et non /query : sur la Surface, capot et boutons sont des réglages
    # « masqués », que /query n'affiche pas (essai du 02/12).
    $txt = (& powercfg.exe /qh SCHEME_CURRENT $groupe $alias 2>$null | Out-String)
    if ($LASTEXITCODE -ne 0) { return $null }
    # Première valeur « 0x... » = réglage sur secteur, la seconde = sur batterie.
    $m = [regex]::Match($txt, '0x([0-9a-fA-F]{8})')
    if (-not $m.Success) { return $null }
    return [Convert]::ToInt32($m.Groups[1].Value, 16)
}
function Ecrire-ReglageSecteur([string]$groupe, [string]$alias, [int]$valeur) {
    & powercfg.exe /setacvalueindex SCHEME_CURRENT $groupe $alias $valeur 2>$null | Out-Null
    return ($LASTEXITCODE -eq 0)
}
function Retablir-Boutons {
    if (-not (Test-Path $fichierVeille)) { return "" }
    $faits = @()
    foreach ($l in (Get-Content $fichierVeille)) {
        $p = $l.Split("=")
        if ($p.Count -ne 2) { continue }
        if (Ecrire-ReglageSecteur "SUB_BUTTONS" $p[0].Trim() ([int]($p[1].Trim()))) { $faits += $p[0].Trim() }
    }
    & powercfg.exe /setactive SCHEME_CURRENT 2>$null | Out-Null
    Remove-Item $fichierVeille -ErrorAction SilentlyContinue
    return ($faits -join ", ")
}
function Empecher-Veille {
    $notes = @()
    try {
        $r = New-Object Fabbot.Veille+Raison
        $r.Version = 0
        $r.Flags = 1   # POWER_REQUEST_CONTEXT_SIMPLE_STRING
        $r.Texte = "fabbot : calcul de nuit (tools\nuit.ps1)"
        $h = [Fabbot.Veille]::PowerCreateRequest([ref]$r)
        if ($h -ne [IntPtr]::Zero -and $h -ne [IntPtr]::new(-1)) {
            $script:demandeVeille = $h
            # 1 = PowerRequestSystemRequired, 3 = PowerRequestExecutionRequired
            $ok1 = [Fabbot.Veille]::PowerSetRequest($h, 1)
            $ok3 = [Fabbot.Veille]::PowerSetRequest($h, 3)
            $notes += "demande d'alimentation " + $(if ($ok1) { "posée" } else { "**refusée**" }) + $(if ($ok3) { "" } else { " (exécution refusée)" })
        } else {
            $notes += "demande d'alimentation **impossible**"
        }
    } catch {
        $notes += "demande d'alimentation **en erreur** ($($_.Exception.Message))"
    }
    # ES_CONTINUOUS | ES_SYSTEM_REQUIRED : le PC reste éveillé (l'écran peut s'éteindre).
    [void][Fabbot.Veille]::SetThreadExecutionState([uint32]"0x80000001")
    # Le fichier est écrit AVANT chaque changement : si le script est tué, le
    # lancement suivant remet les réglages d'origine.
    [void](Retablir-Boutons)
    $changes = @()
    foreach ($b in $reglagesBoutons) {
        $v = Lire-ReglageSecteur "SUB_BUTTONS" $b[0]
        if ($null -eq $v -or $v -eq $b[1]) { continue }
        Add-Content -Path $fichierVeille -Value "$($b[0])=$v" -Encoding ASCII
        if ((Ecrire-ReglageSecteur "SUB_BUTTONS" $b[0] $b[1]) -or (Ecrire-ReglageSecteur "SUB_BUTTONS" $b[0] $b[2])) {
            $changes += $b[0]
        }
    }
    & powercfg.exe /setactive SCHEME_CURRENT 2>$null | Out-Null
    if ($changes.Count -gt 0) { $notes += "capot et boutons sans effet pendant le calcul (" + ($changes -join ", ") + ")" }
    else { $notes += "capot et boutons : rien à changer, ou réglage refusé par Windows" }
    return ($notes -join " ; ")
}
function Retablir-Veille {
    if ($script:demandeVeille -ne [IntPtr]::Zero) {
        [void][Fabbot.Veille]::PowerClearRequest($script:demandeVeille, 1)
        [void][Fabbot.Veille]::PowerClearRequest($script:demandeVeille, 3)
        [void][Fabbot.Veille]::CloseHandle($script:demandeVeille)
        $script:demandeVeille = [IntPtr]::Zero
    }
    [void][Fabbot.Veille]::SetThreadExecutionState([uint32]"0x80000000")
    return (Retablir-Boutons)
}
# Mises en veille et réveils notés par Windows depuis $depuis (journal Système).
function Veilles-Depuis([datetime]$depuis) {
    try {
        $ev = Get-WinEvent -ErrorAction Stop -FilterHashtable @{
            LogName = "System"; ProviderName = "Microsoft-Windows-Kernel-Power"
            Id = 42, 107, 506, 507; StartTime = $depuis
        }
    } catch {
        # « , » : sinon PowerShell transforme un tableau vide renvoyé en $null.
        if ($_.FullyQualifiedErrorId -like "NoMatchingEventsFound*") { return ,@() }
        return $null
    }
    $lignes = @()
    foreach ($e in ($ev | Sort-Object TimeCreated)) {
        $quoi = switch ($e.Id) { 42 { "mise en veille" } 506 { "mise en veille (veille moderne)" } 107 { "réveil" } 507 { "réveil (veille moderne)" } }
        $lignes += ($e.TimeCreated.ToString("dd/MM HH:mm") + " : " + $quoi)
    }
    return ,$lignes
}

# --- Heure limite -----------------------------------------------------------
$debut = Get-Date
$limite = [datetime]::ParseExact($Fin, "HH:mm", $null)
$limite = $debut.Date.Add($limite.TimeOfDay)
if ($limite -le $debut) { $limite = $limite.AddDays(1) }

# --- Dossier du jour ----------------------------------------------------------
$base = Join-Path $racine "resultats\nuit"
New-Item -ItemType Directory -Force -Path $base | Out-Null
$nomJour = $debut.ToString("yyyy-MM-dd")
if ($Essai) { $nomJour += "-essai" }
$dossier = Join-Path $base $nomJour
$k = 2
while (Test-Path $dossier) { $dossier = Join-Path $base "$nomJour-$k"; $k++ }
New-Item -ItemType Directory -Force -Path $dossier | Out-Null
$resume = Join-Path $dossier "resume.md"

function Ecrire([string]$texte) {
    Add-Content -Path $resume -Value $texte -Encoding UTF8
    Write-Host $texte
}
function Duree([timespan]$t) {
    if ($t.TotalHours -ge 1) { return "{0} h {1:00} min" -f [int][math]::Floor($t.TotalHours), $t.Minutes }
    if ($t.TotalMinutes -ge 1) { return "{0} min {1:00} s" -f [int][math]::Floor($t.TotalMinutes), $t.Seconds }
    return "{0:0.0} s" -f $t.TotalSeconds
}

$titre = if ($Essai) { "Essai du script de nuit" } else { "Nuit du " + $debut.ToString("dd/MM/yyyy") }
Ecrire "# $titre"
Ecrire ""
Ecrire ("- Début : " + $debut.ToString("dd/MM/yyyy HH:mm") + " ; heure limite : " + $limite.ToString("dd/MM HH:mm"))
Ecrire ("- Machine : $env:COMPUTERNAME, " + [Environment]::ProcessorCount + " threads")
if ($Planifie) { Ecrire "- Lancement : tâche planifiée (plage $Heure à $Fin)" } else { Ecrire "- Lancement : à la main" }

# --- Mise à jour (seulement sur main, sans modification en cours) -----------
$git = Get-Command git -ErrorAction SilentlyContinue
if ($git) {
    $branche = (& git rev-parse --abbrev-ref HEAD 2>$null)
    $modifs = (& git status --porcelain --untracked-files=no 2>$null)
    if ($SansMiseAJour) {
        Ecrire "- Mise à jour : non demandée (-SansMiseAJour)"
    } elseif ($branche -ne "main") {
        Ecrire "- Mise à jour : **non faite**, le dossier est sur la branche « $branche » et pas sur main"
    } elseif ($modifs) {
        Ecrire "- Mise à jour : **non faite**, des fichiers suivis sont modifiés (git status)"
    } else {
        $sortie = (& git pull --ff-only -q 2>&1 | Out-String).Trim()
        if ($LASTEXITCODE -eq 0) { Ecrire "- Mise à jour : faite (git pull)" }
        else { Ecrire "- Mise à jour : **échec** ($sortie)" }
    }
    $commit = (& git log -1 --format="%h %ad %s" --date=format:"%d/%m %H:%M" 2>$null)
    Ecrire "- Version : $branche, $commit"
} else {
    Ecrire "- git introuvable : pas de mise à jour"
}

# --- Liste des travaux ---------------------------------------------------------
# Sections : [ameliorer] (chaque nuit) et [mesurer] (seulement si le bot a
# changé depuis la dernière mesure réussie de ce travail).
$aFaire = Join-Path $base "a-faire.txt"
if ($Essai) {
    $liste = Join-Path $racine "tools\nuit\essai.txt"
    Copy-Item $liste (Join-Path $dossier "travaux.txt")
} elseif (Test-Path $aFaire) {
    $liste = Join-Path $dossier "travaux.txt"
    Move-Item $aFaire $liste
    Ecrire "- Liste : resultats\nuit\a-faire.txt (liste du soir)"
} else {
    $liste = Join-Path $racine "tools\nuit\travaux.txt"
    Copy-Item $liste (Join-Path $dossier "travaux.txt")
    Ecrire "- Liste : tools\nuit\travaux.txt (liste par défaut)"
}
$travaux = @()
$section = "ameliorer"
foreach ($l in (Get-Content -Path $liste -Encoding UTF8)) {
    $l = $l.Trim()
    if ($l -eq "" -or $l.StartsWith("#")) { continue }
    if ($l -match '^\[(.+)\]$') {
        $nomSection = $Matches[1].Trim().ToLower().Replace("é", "e")
        if ($nomSection -eq "ameliorer" -or $nomSection -eq "mesurer") { $section = $nomSection }
        else { Ecrire "- Section inconnue ignorée : $l (connues : [ameliorer], [mesurer])" }
        continue
    }
    $p = $l.Split("|")
    if ($p.Count -lt 3) { Ecrire "- Ligne ignorée (format « nom | programme | arguments ») : $l"; continue }
    $travaux += [pscustomobject]@{ Nom = $p[0].Trim(); Prog = $p[1].Trim(); Args = ($p[2..($p.Count - 1)] -join "|").Trim(); Mesure = ($section -eq "mesurer") }
}
Ecrire ("- Travaux : " + $travaux.Count)

# --- Le bot a-t-il changé ? ----------------------------------------------------
# Signature du bot = versions (arbres git) des dossiers qui décident de son
# jeu et des mesures. Une mesure n'est relancée que si cette signature, ou
# la ligne du travail, a changé depuis sa dernière exécution réussie
# (resultats\nuit\mesures\<nom>.txt). Sans git, sur une autre branche que
# main ou avec des fichiers modifiés : on mesure toujours.
$signature = $null
if ($git -and ($branche -eq "main") -and -not $modifs) {
    $morceaux = @()
    foreach ($d in @("crates/engine", "crates/cards", "crates/ai", "crates/fab-match", "crates/sim", "data/b3", "data/side", "data/decks", "data/cards")) {
        $h = (& git rev-parse "HEAD:$d" 2>$null)
        if ($LASTEXITCODE -ne 0) { $morceaux = $null; break }
        $morceaux += $h
    }
    if ($morceaux) { $signature = ($morceaux -join ",") }
}
$dossierMesures = Join-Path $base "mesures"
New-Item -ItemType Directory -Force -Path $dossierMesures | Out-Null
function Cle-Mesure($t) { return "$signature | $($t.Prog) $($t.Args)" }
function Mesure-Faite($t) {
    if ($Mesurer -or $Essai -or -not $signature) { return $null }
    $f = Join-Path $dossierMesures "$($t.Nom).txt"
    if (-not (Test-Path $f)) { return $null }
    $c = @(Get-Content $f -Encoding UTF8)
    if ($c.Count -ge 2 -and $c[0] -eq (Cle-Mesure $t)) { return $c[1] }
    return $null
}
$aMesurer = @($travaux | Where-Object { $_.Mesure -and -not (Mesure-Faite $_) }).Count
$mesures = @($travaux | Where-Object { $_.Mesure }).Count
if ($mesures -gt 0) {
    if ($aMesurer -eq 0) { Ecrire "- Mesures : **bot inchangé** depuis les dernières mesures, elles ne sont pas relancées (option -Mesurer pour les forcer)" }
    else { Ecrire "- Mesures : $aMesurer sur $mesures à faire (bot changé depuis la dernière mesure, ou mesure pas encore finie)" }
}

# --- Veille empêchée jusqu'à la fin des travaux ----------------------------------
try { Ecrire ("- Alimentation : " + [System.Windows.Forms.SystemInformation]::PowerStatus.PowerLineStatus.ToString().Replace("Online", "sur secteur").Replace("Offline", "**sur batterie**")) }
catch { }
Ecrire ("- Veille : " + (Empecher-Veille))
try {

# --- Compilation ---------------------------------------------------------------
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) { Ecrire ""; Ecrire "**Arrêt : Rust (cargo) n'est pas installé.**"; exit 1 }
$logCompil = Join-Path $dossier "00-compilation.txt"
$t0 = Get-Date
& cmd.exe /c "cargo build --release -p fab-sim --bins > `"$logCompil`" 2>&1"
if ($LASTEXITCODE -ne 0) {
    Ecrire ""
    Ecrire "**Arrêt : la compilation a échoué** (voir 00-compilation.txt)."
    Ecrire '```'
    Get-Content $logCompil -Encoding UTF8 -Tail 30 | ForEach-Object { Ecrire $_ }
    Ecrire '```'
    exit 1
}
Ecrire ("- Compilation : " + (Duree ((Get-Date) - $t0)))

# --- Les travaux, un par un ------------------------------------------------------
$n = 0
$bilan = @()
foreach ($t in $travaux) {
    $n++
    $num = "{0:00}" -f $n
    $log = Join-Path $dossier "$num-$($t.Nom).txt"
    Ecrire ""
    Ecrire "## $num. $($t.Nom)"
    Ecrire ""
    Ecrire "``$($t.Prog) $($t.Args)``"
    Ecrire ""
    if ($t.Mesure) {
        $deja = Mesure-Faite $t
        if ($deja) {
            Ecrire "Non lancé : le bot n'a pas changé depuis cette mesure ($deja)."
            $bilan += "| $num | $($t.Nom) | sauté (bot inchangé) | |"
            continue
        }
    }
    if ((Get-Date) -ge $limite) {
        Ecrire "Non lancé : heure limite atteinte."
        $bilan += "| $num | $($t.Nom) | non lancé (heure limite) | |"
        continue
    }
    $exe = Join-Path $racine "target\release\$($t.Prog).exe"
    if (-not (Test-Path $exe)) {
        Ecrire "Non lancé : programme « $($t.Prog) » introuvable."
        $bilan += "| $num | $($t.Nom) | programme introuvable | |"
        continue
    }
    # cmd /c : la sortie est copiée telle quelle (accents en UTF-8).
    $prio = if ($Discret) { "start `"`" /b /wait /belownormal " } else { "" }
    $ligne = "$prio`"$exe`" $($t.Args) > `"$log`" 2>&1"
    $tDebut = Get-Date
    $proc = Start-Process -FilePath "cmd.exe" -ArgumentList "/c", "`"$ligne`"" -WindowStyle Hidden -PassThru
    $arrete = $false
    while (-not $proc.WaitForExit(15000)) {
        if ((Get-Date) -ge $limite) {
            & taskkill.exe /T /F /PID $proc.Id | Out-Null
            $arrete = $true
            break
        }
    }
    $proc.WaitForExit()
    $d = Duree ((Get-Date) - $tDebut)
    if ($arrete) { $statut = "arrêté à l'heure limite" }
    elseif ($proc.ExitCode -eq 0) { $statut = "fini" }
    else { $statut = "**erreur (code $($proc.ExitCode))**" }
    Ecrire ("Début " + $tDebut.ToString("HH:mm") + ", durée $d : $statut.")
    $bilan += "| $num | $($t.Nom) | $statut | $d |"
    if ($t.Mesure -and $signature -and -not $Essai -and $statut -eq "fini") {
        $ou = "resultats\nuit\" + (Split-Path -Leaf $dossier) + "\$num-$($t.Nom).txt, " + $tDebut.ToString("dd/MM/yyyy")
        Set-Content -Path (Join-Path $dossierMesures "$($t.Nom).txt") -Value @((Cle-Mesure $t), $ou) -Encoding UTF8
    }
    if (Test-Path $log) {
        $lignes = @(Get-Content $log -Encoding UTF8)
        Ecrire ""
        Ecrire '```'
        if ($lignes.Count -gt 60) {
            Ecrire "[... $($lignes.Count - 40) premières lignes dans $num-$($t.Nom).txt ...]"
            $lignes = $lignes[($lignes.Count - 40)..($lignes.Count - 1)]
        }
        $lignes | ForEach-Object { Ecrire $_ }
        Ecrire '```'
    }
}

# --- Bilan ---------------------------------------------------------------------------
$finNuit = Get-Date
Ecrire ""
Ecrire "## Bilan"
Ecrire ""
Ecrire "| # | Travail | Statut | Durée |"
Ecrire "|---|---|---|---|"
$bilan | ForEach-Object { Ecrire $_ }
Ecrire ""
Ecrire ("Fin : " + $finNuit.ToString("dd/MM/yyyy HH:mm") + ", durée totale " + (Duree ($finNuit - $debut)) + ".")
$veilles = Veilles-Depuis $debut
if ($null -eq $veilles) { Ecrire "Mises en veille pendant la nuit : journal de Windows illisible." }
elseif ($veilles.Count -eq 0) { Ecrire "Mises en veille pendant la nuit : aucune." }
else {
    Ecrire "**Mises en veille pendant la nuit** (journal de Windows) :"
    $veilles | ForEach-Object { Ecrire "- $_" }
}
# Départ de 23 h : la tâche planifiée demande à réveiller le PC, mais Windows
# n'obéit aux « minuteurs de réveil » que s'ils sont permis (nuit du 29/11 :
# départ à 0 h 20 au lieu de 23 h). On les permet sur secteur seulement
# (réglage permanent, sans effet sur la veille elle-même).
$reveil = Lire-ReglageSecteur "SUB_SLEEP" "RTCWAKE"
if ($null -ne $reveil -and $reveil -ne 1) {
    if (Ecrire-ReglageSecteur "SUB_SLEEP" "RTCWAKE" 1) {
        & powercfg.exe /setactive SCHEME_CURRENT 2>$null | Out-Null
        Ecrire "Minuteurs de réveil sur secteur : permis (avant : $reveil), pour que la nuit suivante parte à l'heure."
    } else { Ecrire "Minuteurs de réveil sur secteur : réglage refusé par Windows." }
}
} finally {
    # Toujours exécuté (fin normale, arrêt sur erreur, Ctrl+C) : la Surface
    # peut de nouveau se mettre en veille.
    $remis = Retablir-Veille
    $msg = "Veille de nouveau permise" + $(if ($remis) { " (réglages remis : $remis)" } else { "" }) + "."
    Add-Content -Path $resume -Value $msg -Encoding UTF8
    Write-Host $msg
}
