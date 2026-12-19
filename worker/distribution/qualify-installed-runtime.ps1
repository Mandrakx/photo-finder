#requires -Version 7.4
# Recette CPU du paquet NSIS dans un profil de test dédié.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$RecipeRoot,
    [string]$FaceProbe = (Join-Path $PSScriptRoot '../../src-tauri/tests/qualify-image-runtime.ps1'),
    [ValidatePattern('\A[0-9a-fA-F]{64}\z')][string]$ExpectedInstallerSha256,
    [ValidateNotNullOrWhiteSpace()][string]$CleanWindowsSnapshot
)

$ErrorActionPreference = 'Stop'
if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'La recette du paquet exige Windows x64.'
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
if ($CleanWindowsSnapshot) {
    if (!$ExpectedInstallerSha256) {
        throw 'Fournir le SHA-256 relevé à la construction pour la recette sur poste vierge.'
    }
    # Contrôler le PATH de la session avant de lancer les sondes au PATH isolé.
    $names = 'python.exe', 'python3.exe', 'py.exe'
    $pythonCommands = Get-Command -Name $names -CommandType Application -All -ErrorAction SilentlyContinue
    if ($pythonCommands) {
        $paths = ($pythonCommands | Select-Object -ExpandProperty Source -Unique) -join ', '
        throw "Python ou alias détecté dans le PATH de la session de recette : $paths"
    }
    Write-Host "Instantané Windows déclaré par l'opérateur : $CleanWindowsSnapshot."
    Write-Host 'Aucune commande python.exe, python3.exe ou py.exe visible dans le PATH de la session.'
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
& (Join-Path $PSScriptRoot 'verify-runtime.ps1') -Runtime $runtime -InPlace | Write-Host
& $probe.FullName -AppExecutable $app -FacesOnly | Write-Host
Write-Host "Installation et démarrage qualifiés dans $installed."
Get-Item -LiteralPath $installed
