function Get-LotBrief([string]$Id, $Selected, $Task) {
    if ($Task) {
        $objectif = "**$Id** $($Task.Objective)"
        $preuves = $Task.Body
        $preconditions = $Task.Dependencies -join ', '
    } else {
        $section = [Collections.Generic.List[string]]::new()
        $inside = $false
        foreach ($line in [IO.File]::ReadAllLines($plan)) {
            if ($line -match '^- \[[ x]\] \*\*(U\d{2}) —') {
                if ($inside) { break }
                $inside = $Matches[1] -eq $Id
            }
            if ($inside -and $line -match '^## ') { break }
            if ($inside -and $line.Trim()) { $section.Add($line) }
        }
        if (!$PSBoundParameters.ContainsKey('Selected')) { $Selected = Get-PlanOrder $Id | Select-Object -First 1 }
        $critere = if ($selected) { "- [ ] **$($selected.Id)** $($selected.Objective)" }
        $objectif = if ($critere) { $critere } else { $section[0] }
        $preuves = @($section | Where-Object { $_ -match '^  - \*\*' } | Select-Object -Last 2)
        $fiches = @([regex]::Matches(($section[0] + ' ' + $objectif),'\b[A-Z]{2,5}-\d{3}\b').Value | Select-Object -Unique)
        $preconditions = foreach ($match in Select-String -LiteralPath (Join-Path $PSScriptRoot 'implementation-plan.md') -Pattern '^### ([A-Z]+-\d{3})$' -Context 0,12) {
            $fiche = $match.Matches[0].Groups[1].Value
            if ($fiche -in $fiches) {
                foreach ($detail in $match.Context.PostContext) {
                    if ($detail -match '^### ') { break }
                    if ($detail -match 'Prérequis —') { "$fiche $($detail.Trim())"; break }
                }
            }
        }
    }
    $registry = Join-Path $PSScriptRoot 'agent-coordination.md'
    $actives = @(Get-Content -LiteralPath $registry | Where-Object { $_ -match '^\|.*\|\s*IN_PROGRESS\b' })
    $head = & git -C $repo rev-parse --short HEAD
    if ($LASTEXITCODE) { throw 'Révision Git indisponible.' }
    $precedent = if (Test-Path $logs) {
        Get-ChildItem -LiteralPath $logs -Filter "*-$Id.md" -File | Where-Object Length -gt 0 | Sort-Object Name -Descending | Select-Object -First 1
    }
    $passation = if ($precedent) { (Get-Content -LiteralPath $precedent.FullName -Tail 10) -join "`n" }
    if ($passation -and $passation.Length -gt 3000) {
        $passation = "Extrait final de $($precedent.Name) : " + $passation.Substring($passation.Length - 3000)
    }
    [pscustomobject]@{
        id=$(if ($selected) { $selected.Id } else { $Id })
        objectif=$objectif; prerequis=($preconditions -join "`n"); revision=$head; preuves=($preuves -join "`n")
        reservations=($actives -join "`n"); passation=$passation
    }
}

function Get-ReportState([string]$Path) {
    if (![IO.File]::Exists($Path)) { 'absent' }
    elseif ([string]::IsNullOrWhiteSpace([IO.File]::ReadAllText($Path))) { 'vide' }
    else { 'présent' }
}

# Codex : turn.completed, turn.failed, error. Claude : un événement result final.
function Get-SessionEvents([string]$Path) {
    $usage = $null
    $failure = $null
    $result = $null
    foreach ($line in [IO.File]::ReadLines($Path)) {
        if ($line -notmatch '"type"\s*:\s*"(turn\.completed|turn\.failed|error|result)"') { continue }
        try { $event = $line | ConvertFrom-Json -ErrorAction Stop } catch { continue }
        if ($event.type -in @('turn.completed','result') -and $event.usage) {
            if (!$usage) { $usage = @{input=0L; cache=0L; sortie=0L} }
            if ($event.type -eq 'result') {
                # Même convention que Codex : input inclut les lectures et écritures de cache.
                $usage.input += $event.usage.input_tokens + $event.usage.cache_read_input_tokens + $event.usage.cache_creation_input_tokens
                $usage.cache += $event.usage.cache_read_input_tokens
            } else {
                $usage.input += $event.usage.input_tokens
                $usage.cache += $event.usage.cached_input_tokens
            }
            $usage.sortie += $event.usage.output_tokens
        }
        if ($event.type -eq 'turn.failed') { $failure = $event.error.message }
        elseif ($event.type -eq 'error') { $failure = $event.message }
        elseif ($event.type -eq 'result') {
            if ($event.is_error) { $failure = if ($event.result) { $event.result } else { $event.subtype } }
            else { $result = $event.result }
        }
    }
    [pscustomobject]@{usage=$usage; erreur=$failure; rapport=$result}
}

function Write-AgentReport([string]$OutPath, [string]$Report) {
    # Claude n'a pas d'équivalent à --output-last-message : le rapport est le texte du result final.
    if ($Moteur -ne 'claude' -or ![IO.File]::Exists($OutPath)) { return }
    $text = (Get-SessionEvents $OutPath).rapport
    if ($text) { [IO.File]::WriteAllText($Report, $text) }
}
