# Sample the composited Tauri window in memory. All coordinates come from its UIA tree.
Add-Type -AssemblyName System.Drawing.Common
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class GalleryPixels {
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

    // Probe recognizable regions inside the tile, above the title and availability label.
    // Order after EXIF 6: teal/red across the top and violet/yellow across the bottom.
    static readonly int[,] colors = {
        {78,123,177}, {72,133,87}, {20,119,135}, {206,45,63},
        {66,50,123}, {246,194,71}, {9,30,51}
    };
    public static string Check(byte[] pixels, int stride, int x, int y, int w, int h, string kind, bool checkLayout) {
        int[] counts = new int[7], sumX = new int[7], sumY = new int[7];
        int samples = 0;
        for (int dy = h / 20; dy < h * 4 / 5; dy += 3) {
            for (int dx = w / 20; dx < w * 19 / 20; dx += 3) {
                int i = (y + dy) * stride + (x + dx) * 4;
                if (i < 0 || i + 2 >= pixels.Length) return "tuile hors capture";
                samples++;
                for (int c = 0; c < counts.Length; c++) {
                    int tolerance = c == 6 ? 4 : 16;
                    if (Math.Abs(pixels[i + 2] - colors[c,0]) <= tolerance &&
                        Math.Abs(pixels[i + 1] - colors[c,1]) <= tolerance &&
                        Math.Abs(pixels[i] - colors[c,2]) <= tolerance) {
                        counts[c]++; sumX[c] += dx; sumY[c] += dy; break;
                    }
                }
            }
        }
        if (samples < 30) return "surface de contrôle insuffisante";
        bool ok;
        switch (kind) {
            case "landscape":
                ok = counts[0] > samples / 14 && counts[1] > samples / 28 &&
                    sumY[0] / counts[0] < sumY[1] / counts[1]; break;
            case "portrait":
                ok = true;
                for (int c = 2; c <= 5; c++) ok &= counts[c] > samples / 55;
                if (ok && checkLayout) {
                    int left = (sumX[2] / counts[2] + sumX[4] / counts[4]) / 2;
                    int right = (sumX[3] / counts[3] + sumX[5] / counts[5]) / 2;
                    int top = (sumY[2] / counts[2] + sumY[3] / counts[3]) / 2;
                    int bottom = (sumY[4] / counts[4] + sumY[5] / counts[5]) / 2;
                    ok = right > left + 4 && bottom - top > (right - left) * 1.4 &&
                        sumY[2] / counts[2] < sumY[4] / counts[4] &&
                        sumY[3] / counts[3] < sumY[5] / counts[5];
                }
                break;
            case "balise": ok = counts[6] > samples / 10; break;
            case "unavailable":
                ok = true;
                for (int c = 0; c < counts.Length; c++) ok &= counts[c] < Math.Max(4,samples / 80);
                break;
            default: throw new ArgumentException("Type de témoin inconnu.");
        }
        return ok ? null : "couleurs observées [" + String.Join(",", counts) + "] sur " + samples;
    }
}
"@

function Get-GalleryFrame {
    $bounds = $app.Current.BoundingRectangle
    $bitmap = [Drawing.Bitmap]::new([int]$bounds.Width, [int]$bounds.Height)
    try {
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        try {
            $dc = $graphics.GetHdc()
            try {
                if (![GalleryPixels]::PrintWindow($app.Current.NativeWindowHandle, $dc, 2)) {
                    throw 'Capture native de Photo Finder impossible.'
                }
            } finally { $graphics.ReleaseHdc($dc) }
        } finally { $graphics.Dispose() }
        $rectangle = [Drawing.Rectangle]::new(0, 0, $bitmap.Width, $bitmap.Height)
        $data = $bitmap.LockBits($rectangle, 'ReadOnly', 'Format32bppArgb')
        try {
            $pixels = [byte[]]::new($data.Stride * $data.Height)
            [Runtime.InteropServices.Marshal]::Copy($data.Scan0, $pixels, 0, $pixels.Length)
            return @{ Pixels=$pixels; Stride=$data.Stride; Bounds=$bounds }
        } finally { $bitmap.UnlockBits($data) }
    } finally { $bitmap.Dispose() }
}

function Read-GalleryTiles($viewport, $rows, $buttons, $expected, [bool]$offline, [bool]$checkLayout) {
    $frame = Get-GalleryFrame
    $clip = $viewport.Current.BoundingRectangle
    $names = @()
    foreach ($row in $viewport.FindAll($scope, $rows)) {
        $bounds = $row.Current.BoundingRectangle
        if ($bounds.Top -lt $clip.Top -or $bounds.Bottom -gt $clip.Bottom) { continue }
        foreach ($tile in $row.FindAll($scope, $buttons)) {
            $title = $tile.Current.Name
            if ($title -notmatch '([\w-]+\.(?:jpg|png))') { throw "Nom de tuile en attente ($title)." }
            $name = $Matches[1]
            if (!$expected.Contains($name)) { throw "Tuile inattendue ($name)." }
            $missing = $name -eq 'grille-illisible.jpg'
            $label = if ($missing) { "Miniature indisponible $name" } else { $name }
            if ($offline) { $label += ' Source indisponible' }
            if ($title -cne $label) { throw "État de $name en attente ($title)." }
            $kind = if ($missing) { 'unavailable' } elseif ($name -in @('grille-tournee.jpg','vision-portrait.jpg')) {
                'portrait'
            } elseif ($name -eq 'balise.jpg') { 'balise' } else { 'landscape' }
            $tileBounds = $tile.Current.BoundingRectangle
            if ($tileBounds.Top -lt $bounds.Top - 1 -or $tileBounds.Bottom -gt $bounds.Bottom + 1) {
                throw "$name dépasse sa rangée (tuile $($tileBounds.Height) px, rangée $($bounds.Height) px)."
            }
            $x = [int]($tileBounds.Left - $frame.Bounds.Left)
            $y = [int]($tileBounds.Top - $frame.Bounds.Top)
            $errorMessage = [GalleryPixels]::Check($frame.Pixels, $frame.Stride, $x, $y,
                [int]$tileBounds.Width, [int]$tileBounds.Height, $kind, $checkLayout)
            if ($errorMessage) { throw "$name ($kind) : $errorMessage." }
            $names += $name
        }
    }
    return $names
}

function Check-GridPixels([ValidateSet('gallery','filtered','offline','adjacent')][string]$mode) {
    $expected = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    if ($mode -eq 'adjacent') {
        foreach ($name in 'vision-horizon.jpg','vision-portrait.jpg') { [void]$expected.Add($name) }
    } else {
        foreach ($name in 'grille-ete-temoin.png','grille-tournee.jpg','grille-illisible.jpg') { [void]$expected.Add($name) }
    }
    if ($mode -eq 'gallery') {
        [void]$expected.Add('balise.jpg')
        foreach ($name in 'vision-horizon.jpg','vision-portrait.jpg') { [void]$expected.Add($name) }
        foreach ($i in 4..58) { [void]$expected.Add(('temoin-{0:d2}.png' -f $i)) }
    }
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $rows = [Windows.Automation.PropertyCondition]::new($elementType::ClassNameProperty, 'photo-grid-row')
    $buttons = [Windows.Automation.PropertyCondition]::new($elementType::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
    $anchor = $null
    $anchorPercent = 0.0
    $percent = 0.0
    $returning = $false
    do {
        $deadline = [Diagnostics.Stopwatch]::StartNew()
        do {
            try {
                # A published search page can replace the accessibility provider during a gesture.
                $viewport = Find-Control $app $elementType::ClassNameProperty 'library-viewport'
                $scroll = $null
                $canScroll = $viewport.TryGetCurrentPattern([Windows.Automation.ScrollPattern]::Pattern, [ref]$scroll) -and $scroll.Current.VerticallyScrollable
                if ($mode -eq 'gallery' -and !$canScroll) { throw 'La galerie de 61 fiches doit défiler.' }
                if ($canScroll) {
                    $scroll.SetScrollPercent(-1, $percent)
                    Start-Sleep -Milliseconds 120
                    $page = $scroll.Current.VerticalViewSize
                    if ($page -le 0 -or $page -ge 100) { throw 'Dimensions de défilement en attente.' }
                }
                $visible = @(Read-GalleryTiles $viewport $rows $buttons $expected ($mode -eq 'offline') ($mode -ne 'adjacent'))
                if (!$canScroll -and $visible.Count -ne $expected.Count) { throw 'Les résultats de recherche sont en cours de montage.' }
                if ($returning -and $anchor -notin $visible) {
                    throw "Tuile de départ $anchor absente au retour ($($visible -join ', '))."
                }
                break
            } catch {
                if ($deadline.Elapsed.TotalSeconds -ge 5) { throw }
                Start-Sleep -Milliseconds 100
            }
        } while ($true)
        if ($returning) { break }
        if (!$anchor -and $visible.Count) {
            $anchor = $visible[0]
            $anchorPercent = $percent
        }
        foreach ($name in $visible) { [void]$seen.Add($name) }
        if (!$canScroll) { break }
        if ($percent -eq 100) {
            $percent = $anchorPercent
            $returning = $true
        } else {
            # Inspect overlapping windows. A row is sampled only when its whole tile fits.
            $height = $viewport.Current.BoundingRectangle.Height
            $step = [Math]::Min(80.0, $height / 4)
            $percent = [Math]::Min(100.0, $percent + (100 * $step / $height) * $page / (100 - $page))
        }
    } while ($true)
    if (!$expected.SetEquals($seen)) {
        throw "Fiches non observées dans $mode : $(($expected | Where-Object { !$seen.Contains($_) }) -join ', ')."
    }
    Write-Output "Grille native $mode : $($seen.Count) fiches, états et pixels vérifiés."
}
