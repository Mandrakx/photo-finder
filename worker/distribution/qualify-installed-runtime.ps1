#requires -Version 7.4
# Recette CPU du paquet NSIS dans un profil de test dédié.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$RecipeRoot,
    [string]$FaceProbe = (Join-Path $PSScriptRoot '../../src-tauri/tests/qualify-image-runtime.ps1'),
    [ValidatePattern('\A[0-9a-fA-F]{64}\z')][string]$ExpectedInstallerSha256,
    [ValidateNotNullOrWhiteSpace()][string]$CleanWindowsSnapshot,
    [ValidateNotNullOrWhiteSpace()][string]$PackageManifest,
    [switch]$RequireSFace
)

$ErrorActionPreference = 'Stop'
if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'La recette du paquet exige Windows x64.'
}
if ($CleanWindowsSnapshot -and (!$ExpectedInstallerSha256 -or !$PackageManifest)) {
    throw 'Fournir le SHA-256 et le manifeste relevés à la construction pour la recette sur poste vierge.'
}
$setup = Get-Item -LiteralPath $Installer
$profile = Get-Item -LiteralPath $RecipeRoot
$probe = Get-Item -LiteralPath $FaceProbe
if ($setup.PSIsContainer -or $setup.Extension -ne '.exe' -or !$profile.PSIsContainer -or $probe.PSIsContainer) {
    throw 'Indiquer un installateur EXE, un dossier de profil de recette existant et un fichier de sonde.'
}
$installerHash = (Get-FileHash -LiteralPath $setup.FullName -Algorithm SHA256).Hash
if ($ExpectedInstallerSha256 -and $installerHash -ne $ExpectedInstallerSha256) {
    throw "Empreinte SHA-256 du paquet incorrecte. Attendue $ExpectedInstallerSha256, mesurée $installerHash."
}
if ($PackageManifest) {
    $manifest = Get-Content -LiteralPath $PackageManifest -Raw | ConvertFrom-Json
    if ($manifest.InstallerSha256 -ne $installerHash -or !$manifest.Files) {
        throw 'Manifeste absent, vide ou associé à un autre paquet NSIS.'
    }
}
if ($CleanWindowsSnapshot) {
    # Contrôler la session avant de lancer les sondes au PATH isolé.
    $names = 'python.exe', 'python3.exe', 'py.exe'
    $pythonCommands = Get-Command -Name $names -CommandType Application -All -ErrorAction SilentlyContinue
    $paths = @($pythonCommands | Select-Object -ExpandProperty Source -Unique)
    if ($paths.Count) {
        throw "Python ou alias détecté dans le PATH de la session de recette : $($paths -join ', ')"
    }

    # Les distributions enregistrées selon PEP 514 peuvent être absentes du PATH.
    $registrations = foreach ($hive in 'CurrentUser', 'LocalMachine') {
        $views = if ($hive -eq 'LocalMachine') { 'Registry64', 'Registry32' } else { 'Registry64' }
        foreach ($view in $views) {
            $baseKey = [Microsoft.Win32.RegistryKey]::OpenBaseKey($hive, $view)
            try {
                $pythonKey = $baseKey.OpenSubKey('Software\Python')
                if (!$pythonKey) { continue }
                try {
                    foreach ($company in $pythonKey.GetSubKeyNames() | Where-Object { $_ -ne 'PyLauncher' }) {
                        $companyKey = $pythonKey.OpenSubKey($company)
                        if (!$companyKey) { continue }
                        try {
                            foreach ($tag in $companyKey.GetSubKeyNames()) {
                                $installKey = $companyKey.OpenSubKey("$tag\InstallPath")
                                if ($installKey) {
                                    $installKey.Dispose()
                                    "$hive/$view/Software/Python/$company/$tag"
                                }
                            }
                        } finally {
                            $companyKey.Dispose()
                        }
                    }
                } finally {
                    $pythonKey.Dispose()
                }
            } finally {
                $baseKey.Dispose()
            }
        }
    }
    if ($registrations) {
        throw "Installation Python enregistrée dans Windows : $($registrations -join ', ')"
    }
    Write-Host "Instantané Windows déclaré par l'opérateur : $CleanWindowsSnapshot."
    Write-Host 'Aucune commande python.exe, python3.exe ou py.exe dans le PATH et aucune installation Python enregistrée (PEP 514).'
} else {
    Write-Host 'Recette locale avec environnement du worker isolé.'
}
Write-Host "Windows $([Environment]::OSVersion.Version) x64, PowerShell $($PSVersionTable.PSVersion)."
Write-Host "SHA-256 du paquet testé $installerHash."

$case = [IO.Directory]::CreateDirectory((Join-Path $profile.FullName ('dist004-' + [IO.Path]::GetRandomFileName())))
$temp = [IO.Directory]::CreateDirectory((Join-Path $case.FullName 'temp')).FullName
$installed = Join-Path $case.FullName 'App test'
$start = [Diagnostics.ProcessStartInfo]::new($setup.FullName)
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.WorkingDirectory = $case.FullName
$start.Environment['TEMP'] = $temp
$start.Environment['TMP'] = $temp
# NSIS exige /D en dernier et sans guillemets, même pour un chemin avec des espaces.
$start.Arguments = "/S /D=$installed"
$process = [Diagnostics.Process]::Start($start)
try {
    if (!$process.WaitForExit(120000)) {
        $process.Kill($true)
        $process.WaitForExit()
        throw "Délai dépassé pendant l'installation dans $installed."
    }
    if ($process.ExitCode -ne 0) {
        throw "Échec de l'installation dans $installed (code $($process.ExitCode))."
    }
} finally {
    $process.Dispose()
}

$app = Join-Path $installed 'photo-finder.exe'
if (!(Test-Path -LiteralPath $app -PathType Leaf)) {
    throw "Binaire Photo Finder absent de $installed."
}
$runtime = Join-Path $installed 'worker-runtime'
if ($PackageManifest) {
    $actual = @(& "$PSScriptRoot/get-package-files.ps1" -Root $installed)
    $difference = @(Compare-Object -ReferenceObject $manifest.Files -DifferenceObject $actual `
        -Property Path, Length, Sha256 -CaseSensitive)
    if ($difference.Count) {
        $paths = ($difference | Select-Object -First 5 -ExpandProperty Path -Unique) -join ', '
        throw "Le contenu installé diffère du manifeste ($($difference.Count) écarts). Chemins $paths."
    }
    Write-Host "Manifeste vérifié pour $($actual.Count) fichiers installés."
}
& (Join-Path $PSScriptRoot 'verify-runtime.ps1') -Runtime $runtime -InPlace -FacePreview -RequireSFace:$RequireSFace | Write-Host
& $probe.FullName -AppExecutable $app -FacesOnly | Write-Host
if ($PackageManifest) {
    $after = @(& "$PSScriptRoot/get-package-files.ps1" -Root $installed)
    $difference = @(Compare-Object -ReferenceObject $actual -DifferenceObject $after `
        -Property Path, Length, Sha256, LastWriteTimeUtc -CaseSensitive)
    if ($difference.Count) {
        $paths = ($difference | Select-Object -First 5 -ExpandProperty Path -Unique) -join ', '
        throw "Les fichiers installés ont changé pendant les sondes ($($difference.Count) écarts). Chemins $paths."
    }
    Write-Host "Les $($after.Count) fichiers installés sont restés identiques pendant les sondes."
}
Write-Host "Installation et démarrage CPU du worker vérifiés dans $installed."
Get-Item -LiteralPath $installed
