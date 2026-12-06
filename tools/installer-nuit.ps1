# fabbot : programme tools\nuit.ps1 chaque soir (tâche planifiée Windows
# « fabbot nuit », pour l'utilisateur actuel, sans droits administrateur).
# Lancé par installer-nuit.bat. Mode d'emploi : docs\nuit.md
param([string]$Heure = "23:00", [string]$Fin = "07:30")
$ErrorActionPreference = "Stop"
$script = Join-Path $PSScriptRoot "nuit.ps1"
$action = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$script`" -Planifie -Heure $Heure -Fin $Fin" `
    -WorkingDirectory (Split-Path -Parent $PSScriptRoot)
# Un seul déclencheur : l'heure prévue. Les déclencheurs « déverrouillage
# de la session » et « sortie de veille » ont été retirés le 06/12 : Antoine
# les trouvait gênants (la nuit partait à chaque réveil de la Surface).
# nuit.ps1 -Planifie ne fait rien hors de la plage horaire ni si la nuit a
# déjà été lancée.
$quand = New-ScheduledTaskTrigger -Daily -At $Heure
# Réveille le PC s'il dort ; rattrape un départ manqué ; ne démarre pas sur
# batterie (réglage Windows par défaut) ; au plus 10 heures ; jamais deux
# nuits en même temps.
$reglages = New-ScheduledTaskSettingsSet -WakeToRun -StartWhenAvailable -ExecutionTimeLimit (New-TimeSpan -Hours 10) -MultipleInstances IgnoreNew
$description = "fabbot : tournois et mesures de nuit (tools\nuit.ps1)"
Register-ScheduledTask -TaskName "fabbot nuit" -Action $action -Trigger $quand -Settings $reglages `
    -Description $description -Force | Out-Null
$info = Get-ScheduledTask -TaskName "fabbot nuit" | Get-ScheduledTaskInfo
Write-Host ("Travaux de nuit programmés chaque soir à $Heure (arrêt à $Fin). Prochain lancement : " + $info.NextRunTime)
Write-Host "Si la Surface dort à $Heure, Windows tente de la réveiller ; un départ manqué peut être rattrapé au réveil suivant (jusqu'à 1 h avant $Fin)."
Write-Host "Laisser la Surface branchée sur secteur et la session Windows ouverte (l'écran peut être verrouillé)."
