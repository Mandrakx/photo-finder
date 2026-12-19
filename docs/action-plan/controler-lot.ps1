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
& $exe @Arguments *> $journal
$code = $LASTEXITCODE
$record = [ordered]@{
    revision=$revision; repertoire=(Get-Location).Path; commande=$exe; arguments=$Arguments
    contexte=$ContexteStable; phase=$Phase; code=$code; journal=$journal
}
[IO.File]::WriteAllText("$journal.json",($record | ConvertTo-Json))
if ($code) {
    Get-Content -LiteralPath $journal -Tail 16
    throw "Échec $code ($Phase, $revision) · $journal"
}
if ($key -and $key -eq (Get-ProofKey)) {
    $tmp = "$journal.tmp"
    [IO.File]::WriteAllText($tmp,($record | ConvertTo-Json))
    [IO.File]::Move($tmp,$proof,$true)
}
Write-Output "Succès ($Phase, $revision) · $journal"
