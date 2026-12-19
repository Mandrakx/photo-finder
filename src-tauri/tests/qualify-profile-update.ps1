#Requires -Version 7.2
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Reference,
    [Parameter(Mandatory)][string]$Candidate,
    [Parameter(Mandatory)][string]$Fixture,
    [Parameter(Mandatory)][ValidatePattern('^[a-z0-9][a-z0-9-]{0,40}$')][string]$Case,
    [string]$Distribution
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class ProfileRecipeWindows {
    private delegate bool Visitor(IntPtr window, IntPtr param);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Visitor visitor, IntPtr param);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out int pid);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr wparam, IntPtr lparam);
    public static List<IntPtr> OwnedBy(int pid) {
        var result = new List<IntPtr>();
        EnumWindows((window, param) => {
            GetWindowThreadProcessId(window, out int owner);
            if (owner == pid) result.Add(window);
            return true;
        }, IntPtr.Zero);
        return result;
    }
}
"@
$element = [Windows.Automation.AutomationElement]
$scope = [Windows.Automation.TreeScope]::Descendants
$local = [Environment]::GetFolderPath('LocalApplicationData')
$prefix = 'io.github.mandrakx.recette.'
$profile = Join-Path $local "$prefix$Case"
$emptyCase = "vide-$([guid]::NewGuid().ToString('N'))"
$empty = Join-Path $local "$prefix$emptyCase"
$fixtureRoot = (Resolve-Path -LiteralPath $Fixture).Path
$sources = Join-Path $fixtureRoot 'sources'
$expected = Get-Content -LiteralPath (Join-Path $fixtureRoot 'expected.json') -Raw | ConvertFrom-Json
if (!(Test-Path -LiteralPath (Join-Path $profile 'catalog-files-v1'))) {
    throw 'La copie logique du catalogue manque.'
}

function Get-Manifest {
    Get-ChildItem -LiteralPath $sources -Recurse -Force | Sort-Object FullName | ForEach-Object {
        if ($_.PSIsContainer) {
            [ordered]@{ dossier = [IO.Path]::GetRelativePath($sources, $_.FullName) }
        } else {
            [ordered]@{
                fichier = [IO.Path]::GetRelativePath($sources, $_.FullName)
                taille = $_.Length
                modificationUtc = $_.LastWriteTimeUtc.Ticks
                sha256 = (Get-FileHash -LiteralPath $_.FullName).Hash
            }
        }
    } | ConvertTo-Json -Compress
}
$before = Get-Manifest

function Wait-Control($parent, $property, $value, $pattern = $null) {
    $condition = [Windows.Automation.PropertyCondition]::new($property, $value)
    for ($i = 0; $i -lt 150; $i++) {
        foreach ($item in $parent.FindAll($scope, $condition)) {
            if (!$pattern) { return $item }
            $supported = $null
            if ($item.TryGetCurrentPattern($pattern, [ref]$supported)) { return $supported }
        }
        Start-Sleep -Milliseconds 100
    }
    throw "Contrôle introuvable : $value"
}

function Assert-Name($parent, [string]$name) {
    $null = Wait-Control $parent $element::NameProperty $name
}

function Invoke-Click($parent, [string]$name) {
    $button = Wait-Control $parent $element::NameProperty $name ([Windows.Automation.InvokePattern]::Pattern)
    $button.Invoke()
}

function Get-InspectedProfile([string]$exe, [string]$name) {
    $start = [Diagnostics.ProcessStartInfo]::new((Resolve-Path -LiteralPath $exe).Path)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.ArgumentList.Add('--afficher-profil')
    if ($name) {
        $start.ArgumentList.Add('--profil-recette')
        $start.ArgumentList.Add($name)
    }
    $process = [Diagnostics.Process]::Start($start)
    try {
        $output = $process.StandardOutput.ReadToEndAsync()
        if (!$process.WaitForExit(10000) -or $process.ExitCode) { throw 'Inspection du profil impossible.' }
        $output.GetAwaiter().GetResult() | ConvertFrom-Json
    } finally { $process.Dispose() }
}

function Assert-InspectedProfile([string]$exe, [string]$name, [string]$identifier) {
    $selected = Get-InspectedProfile $exe $name
    if ($selected.identifiant -cne $identifier -or $selected.racine -ne (Join-Path $local $identifier)) {
        throw "Résolution de profil inattendue : $($selected | ConvertTo-Json -Compress)"
    }
    "Inspection $exe · $($selected | ConvertTo-Json -Compress)"
}

function Test-ProfileWindow([string]$stage, [string]$exe, [string]$name, [switch]$Original, [switch]$Empty) {
    $options = @{ FilePath = (Resolve-Path -LiteralPath $exe).Path; PassThru = $true; WindowStyle = 'Hidden' }
    if ($Original) {
        # The reference journals to its legacy LOCALAPPDATA path. Only that journal is redirected.
        $options.Environment = @{ LOCALAPPDATA = $fixtureRoot }
    } else {
        $options.ArgumentList = @('--profil-recette', $name)
    }
    $process = Start-Process @options
    try {
        $window = $null
        $handle = [IntPtr]::Zero
        $title = if ($Original) { 'Photo Finder' } else { "Photo Finder — $prefix$name" }
        for ($i = 0; $i -lt 150; $i++) {
            if ($process.HasExited) { throw "Arrêt inattendu : $($process.ExitCode)" }
            foreach ($owned in [ProfileRecipeWindows]::OwnedBy($process.Id)) {
                $found = $element::FromHandle($owned)
                if ($found.Current.ClassName -eq 'Tauri Window' -and $found.Current.Name -ceq $title) {
                    $window = $found
                    $handle = $owned
                    break
                }
            }
            if ($window) { break }
            Start-Sleep -Milliseconds 100
        }
        if (!$window) { throw "Fenêtre introuvable : $title" }
        Invoke-Click $window 'Dossiers'
        $count = if ($Empty) { '0' } else { '2' }
        Assert-Name $window 'Dossiers indexés'
        Assert-Name $window 'Fichiers indexés'
        $metric = [Windows.Automation.PropertyCondition]::new($element::NameProperty, $count)
        if ($window.FindAll($scope, $metric).Count -lt 2) { throw 'Compteurs de dossiers et photos inattendus.' }
        if ($Empty) {
            Assert-Name $window 'Aucune racine. Ajoutez un dossier pour parcourir ses sous-dossiers.'
        } else {
            foreach ($folder in 'Nord','Sud') {
                Invoke-Click $window (Join-Path $sources $folder)
                Assert-Name (Wait-Control $window $element::NameProperty 'Photos') 'temoin.jpg'
            }
            Invoke-Click $window 'Photothèque'
            $query = Wait-Control $window $element::NameProperty 'Rechercher des photos' ([Windows.Automation.ValuePattern]::Pattern)
            $query.SetValue($expected.note)
            Invoke-Click $window 'Rechercher'
            $grid = Wait-Control $window $element::NameProperty 'Photos'
            $tile = Wait-Control $grid $element::NameProperty 'temoin.jpg' ([Windows.Automation.TogglePattern]::Pattern)
            $tile.Toggle()
            $details = Wait-Control $window $element::AutomationIdProperty 'photo-details'
            $text = Wait-Control $details $element::AutomationIdProperty 'personal-text-input' ([Windows.Automation.ValuePattern]::Pattern)
            if ($text.Current.Value -cne $expected.note) { throw 'Annotation témoin différente.' }
        }
        "$stage · $count dossiers, $count photos. Texte témoin : $(!$Empty)."
    } catch {
        if ($window) {
            $names = $window.FindAll($scope, [Windows.Automation.Condition]::TrueCondition) |
                ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique
            Write-Output "Contrôles observés ($stage) : $($names -join ' | ')"
        }
        throw
    } finally {
        if (!$process.HasExited) {
            if ($handle -eq [IntPtr]::Zero -or
                ![ProfileRecipeWindows]::PostMessage($handle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) -or
                !$process.WaitForExit(20000) -or $process.ExitCode) {
                if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
                if ($window) { throw 'Fermeture propre de Photo Finder impossible.' }
            }
        }
        $process.Dispose()
        if ((Get-Manifest) -cne $before) { throw 'Manifeste des sources modifié.' }
    }
}

$stable = 'io.github.mandrakx.photofinder'
Assert-InspectedProfile $Candidate '' $stable
Assert-InspectedProfile $Candidate '' $stable
Assert-InspectedProfile $Candidate $Case "$prefix$Case"
if ($Distribution) { Assert-InspectedProfile $Distribution '' $stable }
Test-ProfileWindow 'Référence' $Reference $Case -Original
Test-ProfileWindow 'Mise à jour' $Candidate $Case
Test-ProfileWindow 'Redémarrage' $Candidate $Case
Test-ProfileWindow 'Profil neuf' $Candidate $emptyCase -Empty
foreach ($item in @(@{root=$profile; name=$Case; count=2}, @{root=$empty; name=$emptyCase; count=1})) {
    $log = Get-Content -LiteralPath (Join-Path $item.root 'logs/photo-finder.log')
    $signature = "APP_PROFILE identifier=$prefix$($item.name) root=$($item.root)"
    $profiles = @($log | Select-String -SimpleMatch $signature | Select-Object -Last $item.count)
    if ($profiles.Count -ne $item.count -or @($log | Select-String -SimpleMatch 'APP_EXIT_CLEAN').Count -lt $item.count) {
        throw 'Démarrage et fermeture absents du journal du profil.'
    }
    $profiles.Line
}
"Manifeste stable : $before"
