#Requires -Version 7.0
param(
    [Parameter(Mandatory)][string]$TestBinary,
    [Parameter(Mandatory)][string]$Copies
)

$ErrorActionPreference = 'Stop'
$binary = (Resolve-Path -LiteralPath $TestBinary).Path
$python = (Resolve-Path (Join-Path (Split-Path $binary) 'worker-runtime/python.exe')).Path
$test = 'library::tests::face_cpu_search_and_suspension_between_batches'
$info = [Diagnostics.ProcessStartInfo]::new($binary)
$info.UseShellExecute = $false
$info.CreateNoWindow = $true
$info.RedirectStandardInput = $true
$info.RedirectStandardError = $true
$info.Environment['PHOTO_FINDER_U03_COPIES'] = (Resolve-Path -LiteralPath $Copies).Path
$info.Environment['PHOTO_FINDER_OBSERVE_YUNET_RELEASE'] = '1'
foreach ($arg in '--ignored','--exact',$test,'--nocapture') { $info.ArgumentList.Add($arg) }

$run = [Diagnostics.Process]::Start($info)
$worker = $null
$peak = 0L
$clock = [Diagnostics.Stopwatch]::StartNew()
try {
    $line = $run.StandardError.ReadLineAsync()
    while ($clock.Elapsed.TotalSeconds -lt 60) {
        if ($line.IsCompleted) {
            $message = $line.GetAwaiter().GetResult()
            if ($null -eq $message) { throw 'Recette terminée avant la suspension.' }
            if ($message -eq 'yunet_second_batch_waiting') { break }
            Write-Output $message
            $line = $run.StandardError.ReadLineAsync()
        }
        if (!$worker) {
            $worker = Get-Process -Name python -ErrorAction SilentlyContinue |
                Where-Object { $_.Parent.Id -eq $run.Id -and $_.Path -eq $python } |
                Select-Object -First 1
            if ($worker) { $null = $worker.Handle }
        }
        if ($worker -and !$worker.HasExited) {
            $worker.Refresh()
            $peak = [Math]::Max($peak, $worker.PrivateMemorySize64)
        }
        Start-Sleep -Milliseconds 10
    }
    if ($message -ne 'yunet_second_batch_waiting') { throw 'Suspension non observée.' }
    if ($peak -le 0) { throw 'Aucune mesure de mémoire privée du premier processus YuNet.' }
    if (!$worker.HasExited) { throw "Processus YuNet $($worker.Id) encore actif pendant la suspension." }
    Write-Output "pid=$($worker.Id) sampled_max_private_bytes=$peak exited_while_second_waits=True"
    $run.StandardInput.WriteLine('resume')
    $diagnostics = $run.StandardError.ReadToEndAsync()
    if (!$run.WaitForExit(60000)) { throw 'Reprise non terminée.' }
    Write-Output $diagnostics.GetAwaiter().GetResult()
    if ($run.ExitCode -ne 0) { throw "Échec de la recette CPU (code $($run.ExitCode))." }
} finally {
    if (!$run.HasExited) { $run.Kill($true) }
    if ($worker) { $worker.Dispose() }
    $run.Dispose()
}
