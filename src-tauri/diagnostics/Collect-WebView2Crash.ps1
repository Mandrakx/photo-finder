param(
    [int]$LookbackHours = 72
)

$ErrorActionPreference = 'Stop'
$logRoot = Join-Path $env:LOCALAPPDATA 'io.github.mandrakx.photofinder/logs'
New-Item -ItemType Directory -Force -Path $logRoot | Out-Null
$stamp = [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmssZ')
$capture = Join-Path $logRoot "webview2-crash-$stamp.txt"
$since = (Get-Date).AddHours(-$LookbackHours)

@(
    "Photo Finder WebView2 capture (local only)"
    "Captured UTC: $([DateTime]::UtcNow.ToString('o'))"
    "Lookback hours: $LookbackHours"
    ""
    "=== Photo Finder lifecycle journal ==="
) | Set-Content -LiteralPath $capture -Encoding UTF8

$os = Get-CimInstance Win32_OperatingSystem
"Windows: $($os.Caption) version=$($os.Version) build=$($os.BuildNumber)" | Add-Content -LiteralPath $capture -Encoding UTF8

$startupLog = Join-Path $logRoot 'photo-finder.log'
if (Test-Path -LiteralPath $startupLog) {
    Get-Content -LiteralPath $startupLog -Tail 250 | Add-Content -LiteralPath $capture -Encoding UTF8
} else {
    '[photo-finder.log not found]' | Add-Content -LiteralPath $capture -Encoding UTF8
}

@('', '=== Windows Application Error / WER events ===') | Add-Content -LiteralPath $capture -Encoding UTF8
$events = Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = $since } -ErrorAction SilentlyContinue |
    Where-Object {
        $_.ProviderName -match 'Application Error|Windows Error Reporting' -and
        $_.Message -match 'msedgewebview2\.exe|photo-finder\.exe|0x80000003'
    } |
    Sort-Object TimeCreated

if ($events) {
    foreach ($event in $events) {
        @('', "--- $($event.TimeCreated.ToString('o')) provider=$($event.ProviderName) id=$($event.Id) ---", $event.Message) |
            Add-Content -LiteralPath $capture -Encoding UTF8
    }
} else {
    '[No matching Application Error / WER event in selected time window]' | Add-Content -LiteralPath $capture -Encoding UTF8
}

@('', '=== WebView2 runtime registry (version values only) ===') | Add-Content -LiteralPath $capture -Encoding UTF8
$registryPaths = @(
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
)
foreach ($key in $registryPaths) {
    if (Test-Path -LiteralPath $key) {
        $item = Get-ItemProperty -LiteralPath $key
        "RegistryKey=$key pv=$($item.pv) name=$($item.name)" | Add-Content -LiteralPath $capture -Encoding UTF8
    }
}

"`nCapture saved locally: $capture" | Write-Output
Write-Output 'Le fichier peut contenir des chemins locaux dans les événements Windows. Vérifiez et masquez les informations privées avant tout partage.'
