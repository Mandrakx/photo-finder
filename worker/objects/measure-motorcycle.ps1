# Renvoie le rapport LPAC et les pics du processus sur une copie de recette préparée.
param(
    [Parameter(Mandatory)][string]$QualificationRoot,
    [ValidateSet('motorcycle-samples', 'airplane-samples', 'formation-samples')]
    [string]$SampleDirectory = 'motorcycle-samples'
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $QualificationRoot).Path
$runtime = Join-Path $root 'worker-runtime'
$python = (Get-Item -LiteralPath (Join-Path $runtime 'python.exe')).FullName
$samples = Join-Path $runtime $SampleDirectory

function Get-SampleState {
    foreach ($file in (Get-ChildItem -LiteralPath $samples -Force | Sort-Object Name)) {
        [ordered]@{
            name = $file.Name
            sha256 = (Get-FileHash -LiteralPath $file.FullName).Hash
            modified = $file.LastWriteTimeUtc.Ticks
            attributes = [int]$file.Attributes
            acl = (Get-Acl -LiteralPath $file.FullName).Sddl
        } | ConvertTo-Json -Compress
    }
}

$before = @(Get-SampleState)
$start = [Diagnostics.ProcessStartInfo]::new((Join-Path $root 'qualify.exe'))
$start.Arguments = '--ignored --exact worker::windows::tests::confined_model_evaluation --nocapture'
$start.WorkingDirectory = $root
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardOutput = $true
$runner = [Diagnostics.Process]::Start($start)
try {
    $stdout = $runner.StandardOutput.ReadToEndAsync()
    $observations = 0
    $peakResident = 0L
    $peakPaged = 0L
    $workerId = $null
    while (-not $runner.WaitForExit(50)) {
        foreach ($process in @(Get-Process -Name python -ErrorAction SilentlyContinue)) {
            try {
                if ($process.Path -ne $python -or $process.HasExited) { continue }
                if ($process.StartTime -lt $runner.StartTime -or
                    ($null -ne $workerId -and $workerId -ne $process.Id)) {
                    throw 'Plusieurs processus utilisent le runtime de qualification.'
                }
                $workerId = $process.Id
                $observations++
                $peakResident = [Math]::Max($peakResident, $process.PeakWorkingSet64)
                $peakPaged = [Math]::Max($peakPaged, $process.PeakPagedMemorySize64)
            } finally { $process.Dispose() }
        }
    }
    $lines = $stdout.GetAwaiter().GetResult() -split '\r?\n'
    if ($runner.ExitCode -ne 0) { throw ($lines -join [Environment]::NewLine) }
    $report = ($lines | Where-Object { $_.StartsWith('{') }) | ConvertFrom-Json
    if (-not $report.ok -or $peakResident -le 0 -or $peakPaged -le 0) {
        throw 'Mesure du détecteur ou du processus incomplète.'
    }
} finally {
    $runner.Dispose()
    if (Compare-Object $before @(Get-SampleState)) { throw 'Les copies ont changé.' }
}
[ordered]@{
    inference = $report
    process_samples = $observations
    peak_working_set_bytes = $peakResident
    peak_paged_memory_bytes = $peakPaged
} | ConvertTo-Json -Depth 12
