#Requires -Version 7.0
<#
.SYNOPSIS
Exécute successivement les plans Photo Finder via les lanceurs Codex existants.
.DESCRIPTION
La série attend la fin d’une exécution Look & Feel déjà en cours.
Un échec ou un dépassement de durée est enregistré et la série se poursuit.
Les plans ordinaires précèdent la recherche d’un créneau GPU pour les recettes.
Code final 1 si un lancement a échoué, 2 si seul le travail GPU est reporté,
0 si tous les lanceurs ont renvoyé 0.
Un code 0 peut aussi signaler une fin de budget avec du travail restant.
.PARAMETER Reprendre
Nom du dossier dans target/plans indiqué au démarrage. Rejoue les plans en
échec, interrompus ou en attente avec les budgets de la série initiale.
.PARAMETER Plans
Plans à lancer dans l’ordre indiqué. Avec pwsh -File, séparer les noms par des virgules.
.EXAMPLE
pwsh -NoProfile -File docs/action-plan/lancer-tous-les-plans.ps1 -Simulation
.EXAMPLE
pwsh -NoProfile -File docs/action-plan/lancer-tous-les-plans.ps1
#>
[CmdletBinding(DefaultParameterSetName = 'NouvelleSerie')]
param(
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidatePattern('^(?:Priorites|V1|LookAndFeel)(?:,(?:Priorites|V1|LookAndFeel))*$')]
    [string[]]$Plans = @('Priorites', 'V1', 'LookAndFeel'),
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidateRange(20, 480)][int]$MinutesPriorites = 60,
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidateRange(20, 480)][int]$MinutesV1 = 90,
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidateRange(1, 1440)][int]$LimiteLookAndFeel = 390,
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidateRange(20, 480)][int]$MinutesGpu = 45,
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidateRange(0, 1440)][int]$AttenteGpuMinutes = 10,
    [Parameter(ParameterSetName = 'NouvelleSerie')]
    [ValidateRange(1024, 196608)][int]$MemoireGpuMio = 8192,
    [Parameter(Mandatory, ParameterSetName = 'Reprise')]
    [ValidatePattern('^\d{8}-\d{6}-\d{3}-\d+$')][string]$Reprendre,
    [switch]$Simulation
)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$root = Join-Path $repo 'target/plans'
$id = if ($Reprendre) { $Reprendre } else { '{0}-{1}' -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), $PID }
$run = Join-Path $root $id
$manifest = Join-Path $run 'serie.json'
if ($Reprendre) {
    $saved = Get-Content -Raw -LiteralPath $manifest | ConvertFrom-Json
    $Plans = @($saved.Plans)
    $MinutesPriorites = $saved.MinutesPriorites
    $MinutesV1 = $saved.MinutesV1
    $LimiteLookAndFeel = $saved.LimiteLookAndFeel
    $MinutesGpu = $saved.MinutesGpu
    $AttenteGpuMinutes = $saved.AttenteGpuMinutes
    $MemoireGpuMio = $saved.MemoireGpuMio
}
$catalog = @{
    Priorites = @{
        Script = 'lancer-implementation.ps1'
        Arguments = @('-Modele', 'gpt-6.2-sol', '-Objectif', 'Visible', '-Minutes', "$MinutesPriorites", '-PolitiqueGpu', 'SansGpu')
        Limite = $MinutesPriorites + 30
        Cuda = '-1'
    }
    V1 = @{
        Script = 'lancer-implementation.ps1'
        Arguments = @('-Modele', 'gpt-6.2-sol', '-Objectif', 'V1', '-Minutes', "$MinutesV1", '-PolitiqueGpu', 'SansGpu')
        Limite = $MinutesV1 + 30
        Cuda = '-1'
    }
    LookAndFeel = @{
        Script = 'lancer-look-and-feel.ps1'
        Arguments = @()
        Limite = $LimiteLookAndFeel
    }
}
$queue = @(($Plans -split ',') | Select-Object -Unique)
$gpuGoal = if ($queue -contains 'V1') { 'V1' } elseif ($queue -contains 'Priorites') { 'Visible' }
if ($gpuGoal) {
    $catalog.RecettesGpu = @{
        Script = 'lancer-implementation.ps1'
        Arguments = @('-Modele', 'gpt-6.2-sol', '-Objectif', $gpuGoal, '-Minutes', "$MinutesGpu", '-PolitiqueGpu', 'RecettesGpu')
        Limite = $MinutesGpu + 30
    }
}
$steps = if ($gpuGoal) { $queue + 'RecettesGpu' } else { $queue }
if ($Simulation) {
    foreach ($name in $steps) {
        $plan = $catalog[$name]
        Write-Output "$name · limite $($plan.Limite) min · pwsh -NoProfile -File $($plan.Script) $($plan.Arguments -join ' ')"
    }
    if ($gpuGoal) { Write-Output "Recettes GPU après les autres plans · recherche de créneau $AttenteGpuMinutes min · minimum $MemoireGpuMio Mio libres." }
    return
}

function Get-IdleGpu([string]$NvidiaSmi) {
    $gpus = @(& $NvidiaSmi --query-gpu=uuid,driver_model.current,utilization.gpu,memory.free --format=csv,noheader,nounits 2>$null)
    if ($LASTEXITCODE -ne 0) { return }
    $contexts = @(& $NvidiaSmi --query-compute-apps=gpu_uuid,pid,used_gpu_memory --format=csv,noheader,nounits 2>$null)
    if ($LASTEXITCODE -ne 0) { return }
    $busy = @{}
    $unknown = @{}
    foreach ($line in $contexts) {
        $fields = $line -split '\s*,\s*'
        if ($fields.Count -ne 3 -or $fields[0] -notmatch '^GPU-[\da-f-]+$') { continue }
        if ($fields[2] -match '^\d+$') {
            if ([int]$fields[2] -gt 0) { $busy[$fields[0]] = $true }
        } else {
            $unknown[$fields[0]] = $true
        }
    }

    $windowsComputeBusy = $null
    foreach ($line in $gpus) {
        $fields = $line -split '\s*,\s*'
        if ($fields.Count -ne 4 -or $fields[0] -notmatch '^GPU-[\da-f-]+$' -or
            $fields[2] -notmatch '^\d+$' -or $fields[3] -notmatch '^\d+$') { continue }
        $gpu = $fields[0]
        if ($busy[$gpu] -or [int]$fields[2] -gt 10 -or [int]$fields[3] -lt $MemoireGpuMio) { continue }
        if ($unknown[$gpu]) {
            if ($fields[1] -ne 'WDDM') { continue }
            if ($null -eq $windowsComputeBusy) {
                # Sous WDDM, nvidia-smi expose souvent [N/A] pour la mémoire de chaque PID.
                try {
                    $samples = (Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop).CounterSamples
                    $windowsComputeBusy = !$samples -or [bool]($samples | Where-Object {
                        $_.InstanceName -match 'engtype_(Compute|Cuda)' -and $_.CookedValue -gt 3
                    } | Select-Object -First 1)
                } catch { $windowsComputeBusy = $true }
            }
            if ($windowsComputeBusy) { continue }
        }
        $gpu
    }
}

function Wait-GpuSlot {
    $command = Get-Command nvidia-smi.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$command) { return }
    $coordination = Join-Path $PSScriptRoot 'agent-coordination.md'
    $reservationPattern = '^\|(?=.*\bIN_PROGRESS\b)(?!.*(?:sans GPU|jeton GPU\s*:\s*aucun)).*(?:GPU exclusif|jeton GPU)'
    $deadline = [DateTimeOffset]::UtcNow.AddMinutes($AttenteGpuMinutes)
    do {
        $reservation = Select-String -Quiet -LiteralPath $coordination -Pattern $reservationPattern
        if (!$reservation) {
            $candidates = @(Get-IdleGpu $command.Source)
            for ($sample = 2; $sample -le 3 -and $candidates.Count; $sample++) {
                Start-Sleep -Seconds 5
                $idle = @(Get-IdleGpu $command.Source)
                $candidates = @($candidates | Where-Object { $_ -in $idle })
            }
            $reservation = Select-String -Quiet -LiteralPath $coordination -Pattern $reservationPattern
            if ($candidates.Count -and !$reservation) { return $candidates[0] }
        }
        $remaining = ($deadline - [DateTimeOffset]::UtcNow).TotalSeconds
        if ($remaining -le 0) { return }
        Write-Host 'RecettesGpu · aucun créneau stable, nouvelle mesure dans 30 secondes au maximum.'
        Start-Sleep -Seconds ([Math]::Min(30, $remaining))
    } while ([DateTimeOffset]::UtcNow -lt $deadline)
}

function Wait-PreviousLookAndFeel {
    $previousLock = Join-Path $repo 'target/look-and-feel/session.lock'
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $nextUpdate = [TimeSpan]::Zero
    while ($true) {
        try {
            $handle = [IO.File]::Open($previousLock, 'Open', 'Read', 'None')
            $handle.Dispose()
        } catch [IO.FileNotFoundException], [IO.DirectoryNotFoundException] {
            return
        } catch [IO.IOException] {
            # Windows signale un verrou détenu par une violation de partage ou de verrouillage.
            if (($_.Exception.HResult -band 0xffff) -notin 32, 33) { throw }
            if ($clock.Elapsed -ge $nextUpdate) {
                Write-Host "Exécution Look & Feel en cours · série en attente depuis $($clock.Elapsed.ToString('hh\:mm\:ss'))."
                $nextUpdate = $clock.Elapsed.Add([TimeSpan]::FromMinutes(1))
            }
            Start-Sleep -Seconds 5
            continue
        }
        if ($nextUpdate -gt [TimeSpan]::Zero) { Write-Host 'Le verrou Look & Feel est libre. Démarrage de la série.' }
        return
    }
}

function Invoke-Plan([string]$Name, [hashtable]$Plan, [string]$AttemptPath) {
    $scriptPath = Join-Path $PSScriptRoot $Plan.Script
    if (!(Test-Path -LiteralPath $scriptPath -PathType Leaf)) { throw "Lanceur introuvable : $scriptPath" }
    $startInfo = [Diagnostics.ProcessStartInfo]::new((Join-Path $PSHOME 'pwsh.exe'))
    $startInfo.WorkingDirectory = $repo
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardInput = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    if ($Plan.Cuda) { $startInfo.Environment['CUDA_VISIBLE_DEVICES'] = $Plan.Cuda }
    if ($Name -eq 'RecettesGpu') { $startInfo.Environment['PHOTO_FINDER_GPU_MIN_MIO'] = "$MemoireGpuMio" }
    foreach ($arg in @('-NoProfile', '-NonInteractive', '-File', $scriptPath) + $Plan.Arguments) {
        $startInfo.ArgumentList.Add($arg)
    }

    $process = $stdout = $stderr = $null
    $outPath = Join-Path $AttemptPath 'sortie.log'
    $errPath = Join-Path $AttemptPath 'erreurs.log'
    try {
        $stdout = [IO.FileStream]::new($outPath, 'CreateNew', 'Write', 'Read', 1, $true)
        $stderr = [IO.FileStream]::new($errPath, 'CreateNew', 'Write', 'Read', 1, $true)
        $process = [Diagnostics.Process]::Start($startInfo)
        $process.StandardInput.Close()
        $output = @($process.StandardOutput.BaseStream.CopyToAsync($stdout), $process.StandardError.BaseStream.CopyToAsync($stderr))
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $nextUpdate = [TimeSpan]::FromMinutes(1)
        $timedOut = $false
        while (!$process.WaitForExit(1000)) {
            if ($clock.Elapsed.TotalMinutes -ge $Plan.Limite) {
                $timedOut = $true
                Write-Host "$Name · limite atteinte, arrêt du lanceur (PID $($process.Id))."
                if (!$process.HasExited) { $process.Kill($true) }
                if (!$process.WaitForExit(10000)) { throw "Le lanceur $Name ne s'est pas arrêté." }
                break
            }
            if ($clock.Elapsed -ge $nextUpdate) {
                $nextUpdate = $clock.Elapsed.Add([TimeSpan]::FromMinutes(1))
                Write-Host "$Name · en cours depuis $($clock.Elapsed.ToString('hh\:mm\:ss')) · PID $($process.Id) · $outPath"
            }
        }
        if (![Threading.Tasks.Task]::WaitAll([Threading.Tasks.Task[]]$output, 10000)) {
            throw "Les journaux de $Name restent ouverts après la fin du lanceur."
        }
        if ($timedOut) { return @{ Statut = 'DELAI_DEPASSE'; Code = $null } }
        $code = $process.ExitCode
        if ($Name -eq 'RecettesGpu' -and $code -eq 0 -and
            (Select-String -Quiet -LiteralPath $outPath -Pattern 'Session \d+.{1,8} A_REPRENDRE\b')) {
            return @{ Statut = 'GPU_REPORTE'; Code = 0; Motif = 'Le lanceur a signalé une reprise nécessaire.' }
        }
        $status = if ($code -eq 0) { 'LANCEUR_TERMINE' } else { 'ECHEC' }
        return @{ Statut = $status; Code = $code }
    } finally {
        try {
            if ($process -and !$process.HasExited) {
                $process.Kill($true)
                if (!$process.WaitForExit(10000)) { throw "Processus $Name encore actif (PID $($process.Id))." }
            }
        } finally {
            if ($process) { $process.Dispose() }
            if ($stdout) { $stdout.Dispose() }
            if ($stderr) { $stderr.Dispose() }
        }
    }
}

[void][IO.Directory]::CreateDirectory($root)
$lock = [IO.File]::Open((Join-Path $root 'session.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
try {
    if (!$Reprendre) {
        [void][IO.Directory]::CreateDirectory($run)
        @{
            Plans = $queue
            MinutesPriorites = $MinutesPriorites
            MinutesV1 = $MinutesV1
            LimiteLookAndFeel = $LimiteLookAndFeel
            MinutesGpu = $MinutesGpu
            AttenteGpuMinutes = $AttenteGpuMinutes
            MemoireGpuMio = $MemoireGpuMio
        } | ConvertTo-Json | Set-Content -LiteralPath $manifest -Encoding utf8
    }
    Write-Host "Série $id · journaux dans $run"
    Wait-PreviousLookAndFeel
    $failed = $false
    $gpuDeferred = $false
    foreach ($name in $steps) {
        $plan = $catalog[$name]
        $planPath = Join-Path $run $name
        $lastResult = Get-ChildItem -LiteralPath $planPath -Filter 'resultat.json' -Recurse -File -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -First 1
        if ($lastResult -and (Get-Content -LiteralPath $lastResult.FullName -Raw | ConvertFrom-Json).Statut -eq 'LANCEUR_TERMINE') {
            Write-Host "$name · lanceur déjà terminé avec le code 0 lors de cette série."
            continue
        }

        $attempt = Join-Path $planPath (Get-Date -Format 'yyyyMMdd-HHmmss-fff')
        [void][IO.Directory]::CreateDirectory($attempt)
        Write-Host "$name · début · limite $($plan.Limite) min · $attempt"
        try {
            if ($name -eq 'RecettesGpu') { $plan.Cuda = Wait-GpuSlot }
            $result = if ($name -eq 'RecettesGpu' -and !$plan.Cuda) {
                @{ Statut = 'GPU_REPORTE'; Code = $null; Motif = 'Aucun créneau GPU stable, disponible et mesurable.' }
            } else {
                if ($name -eq 'RecettesGpu') { Write-Host "Créneau GPU détecté sur $($plan.Cuda)." }
                Invoke-Plan $name $plan $attempt
            }
        } catch {
            $result = @{ Statut = 'ECHEC'; Code = $null; Motif = $_.Exception.Message }
        }
        $result.FinUtc = [DateTimeOffset]::UtcNow.ToString('o')
        $tempResult = Join-Path $attempt 'resultat.tmp'
        $result | ConvertTo-Json | Set-Content -LiteralPath $tempResult -Encoding utf8
        [IO.File]::Move($tempResult, (Join-Path $attempt 'resultat.json'))
        if ($result.Statut -eq 'GPU_REPORTE') { $gpuDeferred = $true }
        elseif ($result.Statut -ne 'LANCEUR_TERMINE') { $failed = $true }
        Write-Host "$name · $($result.Statut) · code $($result.Code) · $($result.Motif) · $attempt"
    }
    Write-Host "Fin de la série $id. Journaux dans $run."
    if ($failed) { exit 1 }
    if ($gpuDeferred) { exit 2 }
    exit 0
} finally {
    $lock.Dispose()
}
