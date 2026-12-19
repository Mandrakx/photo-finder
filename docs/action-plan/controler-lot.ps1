#Requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Commande,
    [string[]]$Arguments = @(),
    [Parameter(Mandatory)][ValidateSet('Cible','Integration','Recette')][string]$Phase,
    [string]$ContexteStable,
    [switch]$Rejouer
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repo = (& git rev-parse --show-toplevel)
if ($LASTEXITCODE) { throw 'Lancer le contrôle dans le checkout à vérifier.' }
$dossier = Join-Path $repo 'target/plan-unique/controles'
[void][IO.Directory]::CreateDirectory($dossier)
$revision = & git rev-parse HEAD
if ($LASTEXITCODE) { throw 'Révision Git indisponible.' }
$exe = (Get-Command $Commande -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
$journal = Join-Path $dossier ("{0}-{1}.log" -f $Phase,[guid]::NewGuid())
function Get-ProofKey {
    if (!$ContexteStable) { return }
    $status = & git status --porcelain --untracked-files=all
    if ($LASTEXITCODE -or $status) { return }
    $tree = & git rev-parse 'HEAD^{tree}'
    if ($LASTEXITCODE) { return }
    $signature = [ordered]@{
        arbre=$tree; repertoire=(Get-Location).Path; phase=$Phase; exe=$exe
        outil=(Get-Item -LiteralPath $exe).LastWriteTimeUtc.Ticks
        arguments=$Arguments; contexte=$ContexteStable
        environnement=@(Get-ChildItem Env: | Sort-Object Name | ForEach-Object { @($_.Name,$_.Value) })
    } | ConvertTo-Json -Compress
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($signature)))
}
$key = Get-ProofKey
if ($key) {
    $proof = Join-Path $dossier "$key.json"
    if (!$Rejouer -and (Test-Path -LiteralPath $proof)) {
        $prior = Get-Content -LiteralPath $proof -Raw | ConvertFrom-Json
        if (Test-Path -LiteralPath $prior.journal -PathType Leaf) {
            Write-Output "Succès réutilisé ($Phase, $revision) · $($prior.journal)"
            return
        }
    }
    # Un rejeu qui échoue invalide le succès précédent.
    if (Test-Path -LiteralPath $proof) { Remove-Item -LiteralPath $proof }
}
$tracking = $env:PHOTO_FINDER_PLAN_CONTROLES
if ($tracking) {
    . (Join-Path $PSScriptRoot 'pilotage-plan-unique.ps1')
    $trackingFile = Join-Path $tracking "$([guid]::NewGuid().ToString('N')).json"
    $control = @{ phase=$Phase; etat='en_cours'; journal=$journal; worktree=$repo; revision=$revision
        debut=[DateTimeOffset]::UtcNow.ToString('o') }
}
try {
    if (!$tracking -or [IO.Path]::GetExtension($exe) -in @('.cmd','.bat')) {
        if ($tracking) { Write-PlanJson $trackingFile $control }
        & $exe @Arguments *> $journal
        $code = $LASTEXITCODE
    } else {
        $info = [Diagnostics.ProcessStartInfo]::new($exe)
        $info.WorkingDirectory = (Get-Location).Path
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.RedirectStandardOutput = $true
        $info.RedirectStandardError = $true
        foreach ($arg in $Arguments) { $info.ArgumentList.Add($arg) }
        $output = [IO.File]::Create($journal)
        try {
            $errStream = [IO.File]::Create("$journal.stderr")
            try {
                $native = [Diagnostics.Process]::Start($info)
                $control.pid = $native.Id
                $control.demarragePid = $native.StartTime.ToUniversalTime().Ticks
                $control.stderr = "$journal.stderr"
                Write-PlanJson $trackingFile $control
                $stdoutCopy = $native.StandardOutput.BaseStream.CopyToAsync($output)
                $stderrCopy = $native.StandardError.BaseStream.CopyToAsync($errStream)
                while (!$native.WaitForExit(250)) {
                    if (Test-Path -LiteralPath $env:PHOTO_FINDER_PLAN_ARRET) {
                        $native.Kill($true)
                        $native.WaitForExit()
                        throw 'Contrôle interrompu sur demande.'
                    }
                }
                [Threading.Tasks.Task]::WhenAll($stdoutCopy,$stderrCopy).GetAwaiter().GetResult()
                $code = $native.ExitCode
            } finally { $errStream.Dispose() }
        } finally { $output.Dispose() }
    }
} finally {
    if ($tracking) {
        $control.code = $code
        $control.etat = if ($null -eq $code -or (Test-Path -LiteralPath $env:PHOTO_FINDER_PLAN_ARRET)) {
            'interrompu'
        } elseif ($code) { 'erreur' } else { 'termine' }
        Write-PlanJson $trackingFile $control
    }
}
$record = [ordered]@{
    revision=$revision; repertoire=(Get-Location).Path; commande=$exe; arguments=$Arguments
    contexte=$ContexteStable; phase=$Phase; code=$code; journal=$journal
}
[IO.File]::WriteAllText("$journal.json",($record | ConvertTo-Json))
if ($code) {
    Get-Content -LiteralPath $journal -Tail 16
    if ($tracking) { Get-Content -LiteralPath "$journal.stderr" -Tail 16 }
    throw "Échec $code ($Phase, $revision) · $journal"
}
if ($key -and $key -eq (Get-ProofKey)) {
    $tmp = "$journal.tmp"
    [IO.File]::WriteAllText($tmp,($record | ConvertTo-Json))
    [IO.File]::Move($tmp,$proof,$true)
}
Write-Output "Succès ($Phase, $revision) · $journal"
