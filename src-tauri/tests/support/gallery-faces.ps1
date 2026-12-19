# The group is stored in portrait orientation with EXIF 6; its upright image is 2:1.
function Open-FaceFixture([string]$stem, [string]$extension = 'jpg', [string]$panelName = 'Visages') {
    $label = if ($stem -eq 'visage-illisible') { "Miniature indisponible $stem.jpg" } else { "$stem.$extension" }
    $tile = Named (Named $app 'Photos') $label
    [void][GalleryWindows]::SetForegroundWindow($app.Current.NativeWindowHandle)
    $selection = Get-Pattern $tile ([Windows.Automation.TogglePattern]::Pattern)
    if ($selection.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) {
        $selection.Toggle()
    }
    $null = Click-Control (Named $app 'Ouvrir la visionneuse')
    $viewer = Find-Control $app $elementType::ClassNameProperty 'photo-viewer'
    $null = Named $viewer "$stem.$extension"
    $button = Named $viewer $panelName
    $panel = Get-Pattern $button ([Windows.Automation.TogglePattern]::Pattern)
    if ($panel.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) { $panel.Toggle() }
    $viewer
}

function Wait-FaceAlbumAnalysis($viewer, [string]$expected = '1 visage détecté.') {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $analyze = $viewer.FindFirst($scope, [Windows.Automation.PropertyCondition]::new(
            $elementType::NameProperty, 'Analyser les visages'))
        if ($analyze -and $analyze.Current.IsEnabled) {
            Click-Control $analyze
            break
        }
        $ready = $viewer.FindFirst($scope, [Windows.Automation.PropertyCondition]::new(
            $elementType::NameProperty, $expected))
        if ($ready) { break }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt 15)
    $null = Named $viewer $expected 60
}

function New-FaceAlbumReference([string]$stem, [string]$name) {
    $viewer = Open-FaceFixture $stem 'png'
    Wait-FaceAlbumAnalysis $viewer
    (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    Set-Field (Named $viewer 'Nom de la nouvelle personne') $name
    Click-Control (Named $viewer 'Créer et associer')
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $status $name
    Click-Control (Named $viewer 'Fermer')
}

function Check-ScheduledReview([int]$pass) {
    $python = Join-Path (Split-Path $exe) 'worker-runtime/python.exe'
    if ($pass -eq 1) {
        Click-Control (Named $app 'Personnes')
        $null = Named $app 'Aucune proposition à vérifier.'
        $timer = [Diagnostics.Stopwatch]::StartNew()
        do {
            $count = (Read-JobRows $python 'SELECT count(*) AS n FROM face_embeddings').n
            if ($count -eq 3) { break }
            Start-Sleep -Milliseconds 500
        } while ($timer.Elapsed.TotalSeconds -lt 90)
        if ($count -ne 3) { throw "Trois empreintes attendues, trouvé $count." }
        Write-Output "PID $($process.Id) · trois portraits préencodés."
        return
    }
    if ($pass -eq 2) { New-FaceAlbumReference 'img1' 'Léa' }
    Click-Control (Named $app 'Personnes')
    if ($pass -eq 2) {
        $null = Named $app 'Aucune proposition à vérifier.'
        $job = Read-JobRows $python "SELECT state, attempts FROM background_jobs WHERE operation='face-match'"
        if ($job.state -ne 'queued' -or $job.attempts -ne 0 -or (Get-Date) -ge $opening) {
            throw 'Demande à zéro tentative attendue avant ouverture.'
        }
        Write-Output "PID $($process.Id) · liste vide à $(Get-Date -Format HH:mm:ss), ouverture à $($opening.ToString('HH:mm'))."
    }
    $label = 'Léa · img6.png · Visage 1'
    $null = Named $app $label 150
    $observed = Get-Date
    if ($observed -lt $opening) { throw 'Proposition prématurée.' }
    $buttons = [Windows.Automation.PropertyCondition]::new(
        $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
    $proposals = @($app.FindAll($scope,$buttons) | Where-Object { $_.Current.Name -like '* · * · Visage *' })
    if ($proposals.Count -ne 1 -or $proposals[0].Current.Name -ne $label) { throw 'Une seule proposition attendue.' }
    $job = Read-JobRows $python "SELECT state, attempts, completed FROM background_jobs WHERE operation='face-match'"
    if ($job.state -ne 'completed' -or $job.attempts -ne 1 -or $job.completed -ne 2) {
        throw 'Deux comparaisons terminées en une tentative attendues.'
    }
    Write-Output "PID $($process.Id) · $label à $($observed.ToString('HH:mm:ss.fff')), 2 scores en une tentative, témoin sans proposition."
}

function Check-ScheduledGroups([int]$pass) {
    if ($pass -eq 1) {
        Check-ScheduledReview 1
        Check-UnknownPortraits 'Groupe 1 · 2 visages · 2 photos' @('img1.png','img6.png')
        return
    }
    Click-Control (Named $app 'Indexation')
    $heading = 'Regroupement des visages inconnus'
    $condition = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $heading)
    if ($pass -eq 2) {
        $null = Named $app $heading
        $day = $opening.ToString('dddd', [cultureinfo]'fr-FR')
        $message = "Hors créneau. Prochaine ouverture $day à $($opening.ToString('HH:mm'))."
        $null = Named $app $message
        $python = Join-Path (Split-Path $exe) 'worker-runtime/python.exe'
        $queued = Read-JobRows $python "SELECT count(*) AS n FROM background_jobs WHERE state='queued'"
        if ($queued.n -ne 0 -or (Get-Date) -ge $opening) { throw 'Attente du regroupement seul attendue avant ouverture.' }
        Write-Output "PID $($process.Id) · $heading · $message · zéro tâche en file."
        while ($app.FindFirst($scope, $condition)) {
            if ((Get-Date) -gt $opening.AddSeconds(25)) { throw 'Attente encore affichée après ouverture.' }
            Start-Sleep -Milliseconds 250
        }
        if ((Get-Date) -lt $opening) { throw 'Disparition prématurée du motif.' }
        Write-Output "PID $($process.Id) · motif effacé à $(Get-Date -Format HH:mm:ss.fff)."
    }
    Click-Control (Named $app 'Personnes')
    Check-UnknownPortraits 'Visages isolés (3)' @('img1.png','img6.png','img13.png')
}

function Check-AmbiguousFace([int]$pass) {
    $viewer = Open-FaceFixture 'temoin' 'png'
    if ($pass -eq 3) { Wait-FaceAlbumAnalysis $viewer }
    (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    # This field is only available for an unassigned face.
    $null = Named $viewer 'Nom de la nouvelle personne'
    foreach ($name in 'Camille','Dominique') {
        $null = Named $viewer "Associer à $name"
        $confirm = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, "Confirmer $name")
        if ($viewer.FindFirst($scope, $confirm)) { throw "Proposition inattendue pour le témoin ambigu : $name." }
    }
    Click-Control (Named $viewer 'Fermer')
    Write-Output "PID $($process.Id) · temoin.png · visage 1 sans proposition et sans association."
}

function Check-UnknownPortraits([string]$heading, [string[]]$names) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $condition = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $heading)
    while (!$app.FindFirst($scope, $condition)) {
        if ($timer.Elapsed.TotalSeconds -ge 90) { throw "Groupes inconnus : $heading introuvable." }
        Click-Control (Named $app 'Actualiser les groupes')
        Start-Sleep -Milliseconds 1000
    }
    foreach ($name in $names) { $null = Named $app "Portrait de $name · Visage 1" }
    Write-Output "PID $($process.Id) · $heading · portraits affichés : $($names -join ', ')."
}

function Check-FaceAlbum([int]$pass) {
    if ($pass -eq 1) {
        New-FaceAlbumReference 'img1' 'Camille'
        New-FaceAlbumReference 'img13' 'Dominique'

        Click-Control (Named $app 'Personnes')
        $buttons = [Windows.Automation.PropertyCondition]::new(
            $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
        $timer = [Diagnostics.Stopwatch]::StartNew()
        do {
            $items = @($app.FindAll($scope, $buttons) | Where-Object { $_.Current.Name -like 'Camille · *' })
            if ($items.Count -ge 2) { break }
            Click-Control (Named $app 'Actualiser les propositions')
            Start-Sleep -Milliseconds 1000
        } while ($timer.Elapsed.TotalSeconds -lt 90)
        $witness = @($items | Where-Object { $_.Current.Name -eq 'Camille · temoin.png · Visage 1' })
        if ($items.Count -ne 2 -or $witness.Count -ne 1) { throw 'Les deux propositions initiales de Camille sont attendues.' }
        Write-Output "PID $($process.Id) · temoin.png et la seconde vue sont proposés pour Camille."
        Check-UnknownPortraits 'Groupe 1 · 2 visages · 2 photos' @('img6.png','temoin.png')
        if ($GroupSelection) {
            $toggle = [Windows.Automation.TogglePattern]::Pattern
            (Get-Pattern (Named $app 'Sélectionner temoin.png · Visage 1') $toggle).Toggle()
            Click-Control (Named $app 'Annuler la sélection')
            $witnessToggle = Get-Pattern (Named $app 'Sélectionner temoin.png · Visage 1') $toggle
            if ($witnessToggle.Current.ToggleState -ne [Windows.Automation.ToggleState]::Off) { throw 'Annulation incomplète.' }
            (Get-Pattern (Named $app 'Sélectionner img6.png · Visage 1') $toggle).Toggle()
            $null = Named $app '1 visage à associer'
            Click-Control (Named $app 'Associer à Camille')
            Check-UnknownPortraits 'Visages isolés (1)' @('temoin.png')
            Click-Control (Named $app 'Photothèque')
            $viewer = Open-FaceFixture 'img6' 'png'
            (Get-Pattern (Named $viewer 'Visage 1') $toggle).Toggle()
        } else {
            Click-Control ($items | Where-Object { $_.Current.Name -ne $witness[0].Current.Name })
            $viewer = Find-Control $app $elementType::ClassNameProperty 'photo-viewer'
            $null = Named $viewer 'img6.png'
            Click-Control (Named $viewer 'Confirmer Camille')
        }
        $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
        $null = Named $status 'Camille'
        (Get-Pattern (Named $viewer "Corriger l’association") ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        Click-Control (Named $viewer 'Associer à Dominique')
        $null = Named $status 'Dominique'
        Click-Control (Named $viewer 'Fermer')
        if ($GroupSelection) { Click-Control (Named $app 'Personnes') }
        $null = Named $app 'Aucune proposition à vérifier.'
        Check-UnknownPortraits 'Visages isolés (1)' @('temoin.png')
        Write-Output "PID $($process.Id) · img6.png découverte depuis Personnes, Camille confirmée puis corrigée en Dominique, liste vide."
        Click-Control (Named $app 'Photothèque')
        Check-AmbiguousFace $pass
        return
    }

    Click-Control (Named $app 'Personnes')
    if ($pass -eq 2) { Confirm-FaceProposal 'Dominique' 'nouvelle.png' }
    $null = Named $app 'Aucune proposition à vérifier.'
    Click-Control (Named $app 'Photothèque')
    Check-AmbiguousFace $pass
    $expected = [ordered]@{ img1 = 'Camille'; img6 = 'Dominique'; img13 = 'Dominique'; nouvelle = 'Dominique' }
    foreach ($stem in $expected.Keys) {
        $viewer = Open-FaceFixture $stem 'png'
        if ($pass -eq 3) { Wait-FaceAlbumAnalysis $viewer }
        (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
        $null = Named $status $expected[$stem]
        Click-Control (Named $viewer 'Fermer')
        Write-Output "PID $($process.Id) · $stem.png · visage 1 associé à $($expected[$stem])."
    }
}

function Confirm-FaceProposal([string]$name, [string]$file, [Diagnostics.Stopwatch]$latency) {
    $label = "$name · $file · Visage 1"
    $condition = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $label)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!$app.FindFirst($scope, $condition) -and $timer.Elapsed.TotalSeconds -lt 90) {
        Click-Control (Named $app 'Actualiser les propositions')
        Start-Sleep -Seconds 1
    }
    $proposal = Named $app $label
    if ($latency) { Write-Output "$name · proposition visible après $($latency.ElapsedMilliseconds) ms, navigation comprise." }
    Click-Control $proposal
    $viewer = Find-Control $app $elementType::ClassNameProperty 'photo-viewer'
    $null = Named $viewer $file
    Click-Control (Named $viewer "Confirmer $name")
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $status $name
    Click-Control (Named $viewer 'Fermer')
    Write-Output "PID $($process.Id) · proposition $name confirmée sur $file."
}

function Check-FacePairAlbum([int]$pass) {
    $toggle = [Windows.Automation.TogglePattern]::Pattern
    if ($pass -eq 1) {
        $total = [Diagnostics.Stopwatch]::StartNew()
        foreach ($index in 0..1) {
            $viewer = Open-FaceFixture 'P1' 'png'
            if ($index -eq 0) { Wait-FaceAlbumAnalysis $viewer '2 visages détectés.' }
            $frames = @(1..2 | ForEach-Object { Named $viewer "Visage $_" } | Sort-Object { $_.Current.BoundingRectangle.Left })
            $name = @('Léa','Paul')[$index]
            (Get-Pattern $frames[$index] $toggle).Toggle()
            Set-Field (Named $viewer 'Nom de la nouvelle personne') $name
            Click-Control (Named $viewer 'Créer et associer')
            $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
            $null = Named $status $name
            $latency = [Diagnostics.Stopwatch]::StartNew()
            Click-Control (Named $viewer 'Fermer')
            Click-Control (Named $app 'Personnes')
            $file = @('P2.png','P3.png')[$index]
            Confirm-FaceProposal $name $file $latency
            if ($index -eq 0) { Click-Control (Named $app 'Photothèque') }
        }
        Write-Output "PID $($process.Id) · parcours des deux confirmations en $($total.ElapsedMilliseconds) ms."
        $null = Named $app 'Aucune proposition à vérifier.'
        (Get-Pattern (Named $app 'Léa') $toggle).Toggle()
        Set-Field (Named $app 'Nouveau nom') 'Alice'
        Click-Control (Named $app 'Renommer')
        $null = Named $app 'Alice'
        (Get-Pattern (Named $app 'Paul') $toggle).Toggle()
        Click-Control (Named $app 'Aperçu de fusion')
        $null = Named $app 'Alice et Paul'
        $null = Named $app '4 visages · 3 photos distinctes'
        Click-Control (Named $app 'Annuler')
        $null = Named $app 'Aperçu de fusion'
        (Get-Pattern (Named $app 'Paul') $toggle).Toggle()
        Write-Output 'Aperçu Alice et Paul vérifié, 4 visages et 3 photos distinctes. Annulation effectuée.'
        Click-Control (Named $app 'Voir les photos')
        Check-FaceGalleryResults 'Alice avant fermeture' @('P1.png','P2.png')
        return
    }

    Click-Control (Named $app 'Photothèque')
    if ($pass -eq 4) {
        Check-FaceGallerySearch 'Nina' @('P1.png','P2.png')
        Check-FaceGallerySearch 'Paul' @('P1.png','P3.png')
        foreach ($file in 'P1','P2','P3') {
            # La recherche affichée contient la photo à ouvrir.
            if ($file -eq 'P2') { Check-FaceGallerySearch 'Nina' @('P1.png','P2.png') }
            if ($file -eq 'P3') { Check-FaceGallerySearch 'Paul' @('P1.png','P3.png') }
            $viewer = Open-FaceFixture $file 'png'
            $names = switch ($file) { P1 { 'Nina','Paul' } P2 { 'Nina' } P3 { 'Paul' } }
            for ($i = 0; $i -lt @($names).Count; $i++) {
                (Get-Pattern (Named $viewer "Visage $($i + 1)") $toggle).Toggle()
                $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
                $null = Named $status @($names)[$i]
            }
            Click-Control (Named $viewer 'Fermer')
        }
        Write-Output "PID $($process.Id) · scission relue sur les quatre cadres, P1 commune aux deux recherches."
        return
    }
    if ($pass -eq 3) {
        Check-FaceGallerySearch 'Alice' @()
        Check-FaceGallerySearch 'Paul' @('P1.png','P2.png','P3.png')
        foreach ($stem in 'P1','P2','P3') {
            $viewer = Open-FaceFixture $stem 'png'
            $count = if ($stem -eq 'P1') { 2 } else { 1 }
            foreach ($index in 1..$count) {
                (Get-Pattern (Named $viewer "Visage $index") $toggle).Toggle()
                $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
                $null = Named $status 'Paul'
            }
            Click-Control (Named $viewer 'Fermer')
        }
        Write-Output "PID $($process.Id) · trois photos distinctes et quatre zones associées à Paul après fusion."
        Click-Control (Named $app 'Personnes')
        (Get-Pattern (Named $app 'Paul') $toggle).Toggle()
        foreach ($action in 'Annuler la scission','Confirmer la scission') {
            Click-Control (Named $app 'Scinder la fiche')
            foreach ($file in 'P1.png','P2.png') {
                $box = Get-Pattern (Named $app "Sélectionner $file · Visage 1") $toggle
                if ($box.Current.ToggleState -ne 'Off') { throw 'Cadre déjà sélectionné.' }
                $box.Toggle()
            }
            Set-Field (Named $app 'Nom de la nouvelle fiche') 'Nina'
            $null = Named $app '2 visages vers Nina · 2 sur Paul'
            Click-Control (Named $app $action)
        }
        $null = Named $app 'Nina'
        return
    }
    Check-FaceGallerySearch 'Alice' @('P1.png','P2.png')
    Check-FaceGallerySearch 'Léa' @()
    $null = Named $app 'Aucune photo chargée ne correspond à ces critères.'
    foreach ($selection in 'Alice','Paul','ensemble') {
        Click-Control (Named $app 'Personnes')
        foreach ($name in 'Alice','Paul') {
            $box = Get-Pattern (Named $app $name) $toggle
            $wanted = $selection -in $name,'ensemble'
            if (($box.Current.ToggleState -eq 'On') -ne $wanted) { $box.Toggle() }
        }
        if ($selection -eq 'ensemble') {
            Click-Control (Named $app 'Voir les photos communes')
            Check-FaceGalleryResults 'Alice et Paul' @('P1.png')
        } else {
            Click-Control (Named $app 'Voir les photos')
            $single = if ($selection -eq 'Alice') { 'P2.png' } else { 'P3.png' }
            Check-FaceGalleryResults $selection @('P1.png',$single)
        }
    }
    Write-Output "PID $($process.Id) · listes individuelles et intersection relues."
    Click-Control (Named $app 'Personnes')
    foreach ($name in 'Alice','Paul') {
        $box = Get-Pattern (Named $app $name) $toggle
        if ($box.Current.ToggleState -ne 'On') { $box.Toggle() }
    }
    Click-Control (Named $app 'Aperçu de fusion')
    (Get-Pattern (Named $app 'Conserver Paul') ([Windows.Automation.SelectionItemPattern]::Pattern)).Select()
    Click-Control (Named $app 'Confirmer la fusion')
    Click-Control (Named $app 'Voir les photos')
    Check-FaceGalleryResults 'Paul après fusion' @('P1.png','P2.png','P3.png')
}

function Get-FaceBounds($viewer, [double]$aspect) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        try {
            $image = Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)
            $imageBounds = $image.Current.BoundingRectangle
            if ($imageBounds.IsEmpty -or [Math]::Abs($imageBounds.Width / $imageBounds.Height - $aspect) -gt 0.06) {
                throw "Orientation inattendue : $($imageBounds.Width) × $($imageBounds.Height)."
            }
            $bounds = @(1..2 | ForEach-Object { (Named $viewer "Visage $_").Current.BoundingRectangle } |
                Sort-Object Left)
            foreach ($index in 0..1) {
                $box = $bounds[$index]
                $x = ($box.Left - $imageBounds.Left) / $imageBounds.Width
                $y = ($box.Top - $imageBounds.Top) / $imageBounds.Height
                $expectedX = @(0.18, 0.73)[$index]
                if ($box.IsEmpty -or [Math]::Abs($x - $expectedX) -gt 0.08 -or $y -lt 0.08 -or $y -gt 0.25) {
                    throw "Cadre $index mal placé : ($x, $y)."
                }
            }
            return $bounds
        } catch {
            if ($timer.Elapsed.TotalSeconds -ge 5) { throw }
            Start-Sleep -Milliseconds 100
        }
    } while ($true)
}

function Check-FaceDiagnostic($viewer, [string]$code, [string]$message) {
    $null = Named $viewer 'Visages non analysés.'
    Click-Control (Named $viewer 'Analyser les visages')
    $null = Named $viewer $message 60
    $diagnostic = $viewer.FindAll($scope, [Windows.Automation.Condition]::TrueCondition) |
        ForEach-Object { $_.Current.Name } |
        Select-String -Pattern "Code $code · diagnostic ([0-9a-f-]{36})" |
        Select-Object -First 1
    if (!$diagnostic) { throw "Diagnostic $code absent de la visionneuse." }
    $correlation = $diagnostic.Matches[0].Groups[1].Value
    $line = "pid=$($process.Id) ANALYSIS_ERROR feature=faces.analyze code=$code correlation=$correlation"
    $journal = Join-Path $profile 'logs/photo-finder.log'
    if (!(Select-String -LiteralPath $journal -SimpleMatch $line -Quiet)) {
        throw "Diagnostic $code absent du journal pour cette analyse."
    }
    Click-Control (Named $viewer 'Fermer')
    Assert-Source
    "$message · $line"
}

function Check-FaceOmission([string]$omission) {
    $viewer = Open-FaceFixture 'visage-groupe'
    if ($omission -eq 'Runtime') {
        Check-FaceDiagnostic $viewer 'FACE_RUNTIME_MISSING' 'Le moteur facial est incomplet. Python embarqué est absent.'
    } else {
        Check-FaceDiagnostic $viewer 'YUNET_WEIGHTS_MISSING' 'Les poids du modèle facial YuNet sont absents.'
    }
}

function Check-FaceReferences([int]$pass) {
    $viewer = Open-FaceFixture 'visage-reference'
    if ($pass -eq 1) {
        Click-Control (Named $viewer 'Analyser les visages')
    }
    $null = Named $viewer '2 visages détectés.' 60
    foreach ($index in 1..2) {
        (Get-Pattern (Named $viewer "Visage $index") ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        if ($pass -eq 1) {
            Set-Field (Named $viewer 'Nom de la nouvelle personne') 'Paul U02'
            Click-Control (Named $viewer 'Créer et associer')
        }
        $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
        $null = Named $status 'Paul U02'
    }
    Click-Control (Named $viewer 'Fermer')
}

function Check-AmbiguousMask([int]$pass) {
    $viewer = Open-FaceFixture 'visage-groupe'
    $priorLabel = 'Zone masquée 1 · yunet fixture-v0'
    if ($pass -eq 1) {
        Click-Control (Named $viewer 'Analyser les visages')
        $null = Named $viewer '2 visages détectés.' 60
        $null = Get-FaceBounds $viewer 2
        $left = 1..2 | Sort-Object { (Named $viewer "Visage $_").Current.BoundingRectangle.Left } | Select-Object -First 1
        (Get-Pattern (Named $viewer "Visage $left") ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        Set-Field (Named $viewer 'Nom de la nouvelle personne') 'Camille'
        Click-Control (Named $viewer 'Créer et associer')
        $null = Named (Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection') 'Camille'
    } else {
        if ($pass -eq 2) {
            $null = Named $viewer 'Visages non analysés.'
            Click-Control (Named $viewer 'Analyser les visages')
            $null = Named $viewer '2 visages détectés.' 60
            $boxes = Get-FaceBounds $viewer 2
            (Get-Pattern (Named $viewer $priorLabel) ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
            $old = (Named $viewer 'Ancienne zone masquée').Current.BoundingRectangle
            foreach ($box in $boxes) {
                if (!$old.Contains(($box.Left + $box.Width / 2), ($box.Top + $box.Height / 2))) {
                    throw "Le centre du candidat est hors du masquage historique."
                }
            }
            $right = 1..2 | Sort-Object { (Named $viewer "Visage $_").Current.BoundingRectangle.Left } | Select-Object -Last 1
            (Get-Pattern (Named $viewer "Visage $right") ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
            Click-Control (Named $viewer "Appliquer l’ancien masquage au visage $right")
        }
        $null = Named $viewer '1 visage détecté.' 60
        $timer = [Diagnostics.Stopwatch]::StartNew()
        do {
            $remaining = (Named $viewer 'Visage 1').Current.BoundingRectangle
            $image = (Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)).Current.BoundingRectangle
            if (!$remaining.IsEmpty -and !$image.IsEmpty -and [Math]::Abs(($remaining.Left-$image.Left)/$image.Width-.18) -le .08) { break }
            if ($timer.Elapsed.TotalSeconds -gt 5) { throw "Visage gauche attendu ($remaining sur $image)." }
            Start-Sleep -Milliseconds 100
        } while ($true)
        if ($viewer.FindFirst($scope, [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $priorLabel))) {
            throw 'Le masquage résolu reste en attente.'
        }
        (Get-Pattern (Named $viewer 'Camille · scrfd fixture-v0') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        $confirmed = (Named $viewer 'Ancienne zone confirmée').Current.BoundingRectangle
        if ($confirmed.IsEmpty -or
            [Math]::Abs($confirmed.Left - $remaining.Left) -gt .02 * $image.Width -or
            [Math]::Abs($confirmed.Width - $remaining.Width) -gt .02 * $image.Width -or
            [Math]::Abs($confirmed.Top - $remaining.Top) -gt .02 * $image.Height -or
            [Math]::Abs($confirmed.Height - $remaining.Height) -gt .02 * $image.Height) {
            throw "Zone historique de Camille déplacée ($confirmed sur $image)."
        }
        (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        $null = Named $viewer 'Masquer ce faux visage'
        "Passage $pass · Camille sur sa zone historique, cadre gauche actuel sans attribution et cadre droit masqué."
    }
    Click-Control (Named $viewer 'Fermer')
}

function Check-ManualFace([int]$pass) {
    Check-AmbiguousMask $pass
    $viewer = Open-FaceFixture 'visage-vide'
    if ($pass -eq 1) {
        Click-Control (Named $viewer 'Analyser les visages')
        $null = Named $viewer 'Aucun visage détecté.' 60
        (Get-Pattern (Named $viewer 'Tracer un visage') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        $null = Named $viewer 'Annuler le tracé'
        $bounds = (Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)).Current.BoundingRectangle
        [GalleryWindows]::Drag(($bounds.Left + .46 * $bounds.Width), ($bounds.Top + .46 * $bounds.Height),
            ($bounds.Left + .54 * $bounds.Width), ($bounds.Top + .54 * $bounds.Height))
        Set-Field (Named $viewer 'Nom de la nouvelle personne') 'Ariane'
        Click-Control (Named $viewer 'Créer et associer')
    } else {
        if ($pass -eq 2) {
            $null = Named $viewer 'Visages non analysés.'
            Click-Control (Named $viewer 'Analyser les visages')
        }
        $null = Named $viewer 'Masquages du modèle précédent à vérifier' 60
        $photoImage = Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)
        (Get-Pattern (Named $viewer 'Zone masquée 1 · yunet fixture-v0') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        $mask = Named $viewer 'Ancienne zone masquée'
        $timer = [Diagnostics.Stopwatch]::StartNew()
        do {
            $image = $photoImage.Current.BoundingRectangle
            $old = $mask.Current.BoundingRectangle
            if (!$image.IsEmpty -and !$old.IsEmpty -and
                [Math]::Abs(($old.Left-$image.Left)/$image.Width-.1) -le .015 -and
                [Math]::Abs(($old.Top-$image.Top)/$image.Height-.2) -le .015 -and
                [Math]::Abs($old.Width/$image.Width-.25) -le .015 -and
                [Math]::Abs($old.Height/$image.Height-.15) -le .015) { break }
            if ($timer.Elapsed.TotalSeconds -gt 5) { throw "Ancien masquage mal placé ($old sur $image)." }
            Start-Sleep -Milliseconds 100
        } while ($true)
        (Get-Pattern (Named $viewer 'Zone masquée 1 · yunet fixture-v0') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    }
    $null = Named $viewer '1 cadre de visage.'
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $status 'Ariane'
    $bounds = (Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)).Current.BoundingRectangle
    $frame = (Named $viewer 'Visage 1').Current.BoundingRectangle
    if ([Math]::Abs(($frame.Left-$bounds.Left)/$bounds.Width-.46) -gt .015 -or
        [Math]::Abs(($frame.Top-$bounds.Top)/$bounds.Height-.46) -gt .015 -or
        [Math]::Abs($frame.Width/$bounds.Width-.08) -gt .015 -or
        [Math]::Abs($frame.Height/$bounds.Height-.08) -gt .015) { throw 'Cadre manuel mal placé.' }
    Click-Control (Named $viewer 'Fermer')
    Check-FaceGallerySearch 'Ariane' @('visage-vide.jpg')
    Assert-Source
    "Passage $pass, PID $($process.Id) · cadre manuel, recherche Ariane et manifeste vérifiés."
}

function Check-TrainedFaceEmbeddings([string]$faceId = '-') {
    $python = Join-Path (Split-Path $AppExecutable) 'worker-runtime/python.exe'
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $snapshot = Copy-FaceCatalogSnapshot
        $count = @'
import hashlib, json, math, pathlib, sqlite3, struct, sys

snapshot, annotations, image, detector, encoder, face_id = sys.argv[1:]
expected = json.loads(pathlib.Path(annotations).read_text(encoding="utf-8-sig"))
assert hashlib.sha256(pathlib.Path(image).read_bytes()).hexdigest() == expected["sha256"]
with sqlite3.connect(pathlib.Path(snapshot).as_uri() + "?mode=ro", uri=True) as db:
    rows = db.execute("""
        SELECT r.x+r.width/2, r.y+r.height/2, e.vector
        FROM face_regions r
        JOIN files f USING (file_id, file_revision)
        LEFT JOIN arcface_embeddings e ON e.face_id=r.face_id
            AND e.weights_sha256=? AND e.alignment_version='arcface-112-rgb-similarity-v1'
        WHERE f.relative_path='visage-groupe.jpg' AND r.model_id='scrfd'
            AND r.model_version=? AND (?='-' OR r.face_id=?)
        ORDER BY r.x
    """, (bytes.fromhex(encoder), detector, face_id, face_id)).fetchall()
assert len(rows) == (2 if face_id == "-" else 1), rows
if face_id == "-":
    assert len(expected["centers"]) == len(rows)
    for (x, y, _), (ex, ey) in zip(rows, expected["centers"], strict=True):
        assert abs(x-ex) < 0.02 and abs(y-ey) < 0.02, (x, y, ex, ey)
for _, _, vector in rows:
    if vector is not None:
        values = struct.unpack("<512f", vector)
        assert all(map(math.isfinite, values)) and any(values)
print(sum(vector is not None for _, _, vector in rows))
'@ | & $python - $snapshot $FaceEngineAnnotations (Join-Path $source 'visage-groupe.jpg') $script:scrfdVersion $script:arcfaceVersion $faceId
        if ($LASTEXITCODE) { throw 'Échec de la vérification des cadres annotés et des empreintes ArcFace.' }
        if ([int]$count -eq $(if ($faceId -eq '-') { 2 } else { 1 })) {
            Write-Output "ArcFace · $count vecteur(s) de 512 composantes, poids $script:arcfaceVersion."
            return
        }
        Start-Sleep -Milliseconds 500
    } while ($timer.Elapsed.TotalSeconds -lt 45)
    throw "Empreintes ArcFace manquantes ($count)."
}

function New-FaceEnginePerson($viewer, [string]$name) {
    foreach ($attempt in 1..5) {
        $field = Named $viewer 'Nom de la nouvelle personne'
        Set-Field $field $name
        Start-Sleep -Milliseconds 250
        $field = Named $viewer 'Nom de la nouvelle personne'
        $pattern = Get-Pattern $field ([Windows.Automation.ValuePattern]::Pattern)
        if ($pattern.Current.Value -ceq $name) {
            Click-Control (Named $viewer 'Créer et associer')
            return
        }
    }
    throw "Le champ d’identité ne contient pas le nom attendu ($name)."
}

function Check-FaceEngineSwitch([int]$pass) {
    $toggle = [Windows.Automation.TogglePattern]::Pattern
    if ($pass -eq 2) {
        $viewer = Open-FaceFixture 'visage-groupe'
        Click-Control (Named $viewer 'Analyser les visages')
        $null = Named $viewer 'Aucun visage détecté.' 60
        $version = $script:scrfdVersion
        (Get-Pattern (Named $viewer "Camille · scrfd $version") $toggle).Toggle()
        $null = Named $viewer 'Ancienne zone confirmée'
        (Get-Pattern (Named $viewer "Zone masquée 1 · scrfd $version") $toggle).Toggle()
        $null = Named $viewer 'Ancienne zone masquée'
        Click-Control (Named $viewer 'Fermer')
    } else {
        Check-HiddenFace $pass -SkipSearch
    }
    if ($FaceEngineAnnotations -and $pass -gt 1) { Check-TrainedFaceEmbeddings $script:keptFace }

    $viewer = Open-FaceFixture 'visage-vide'
    if ($pass -eq 2) {
        Click-Control (Named $viewer 'Analyser les visages')
        $null = Named $viewer '1 cadre de visage.' 60
    }
    if ($pass -eq 1) {
        Click-Control (Named $viewer 'Analyser les visages')
        $null = Named $viewer 'Aucun visage détecté.' 60
        (Get-Pattern (Named $viewer 'Tracer un visage') $toggle).Toggle()
        $null = Named $viewer 'Annuler le tracé'
        $bounds = (Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)).Current.BoundingRectangle
        [GalleryWindows]::Drag(($bounds.Left + .46 * $bounds.Width), ($bounds.Top + .46 * $bounds.Height),
            ($bounds.Left + .54 * $bounds.Width), ($bounds.Top + .54 * $bounds.Height))
        New-FaceEnginePerson $viewer 'Ariane'
    } else {
        (Get-Pattern (Named $viewer 'Visage 1') $toggle).Toggle()
    }
    $selection = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $selection 'Ariane'
    $bounds = (Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)).Current.BoundingRectangle
    $frame = (Named $viewer 'Visage 1').Current.BoundingRectangle
    if ($frame.IsEmpty -or $bounds.IsEmpty) { throw 'Image ou cadre manuel vide.' }
    $geometry = @(($frame.Left-$bounds.Left)/$bounds.Width; ($frame.Top-$bounds.Top)/$bounds.Height
        $frame.Width/$bounds.Width; $frame.Height/$bounds.Height)
    if ($pass -eq 1) {
        if ([Math]::Abs($geometry[0]-.46) -gt .015 -or [Math]::Abs($geometry[1]-.46) -gt .015 -or
            $geometry[2] -lt .025 -or $geometry[2] -gt .1 -or $geometry[3] -lt .025 -or $geometry[3] -gt .1) {
            throw "Cadre manuel hors de la zone tracée ($geometry)."
        }
        $script:manualGeometry = $geometry
    } else {
        foreach ($index in 0..3) {
            if ([Math]::Abs($geometry[$index]-$script:manualGeometry[$index]) -gt .015) {
                throw "Géométrie du cadre manuel modifiée ($geometry, initialement $script:manualGeometry)."
            }
        }
    }
    Click-Control (Named $viewer 'Fermer')
    Check-FaceGallerySearch 'Camille' @('visage-groupe.jpg')
    Assert-Source
    "Passage $pass, PID $($process.Id) · confirmation, exclusion, cadre manuel et manifeste vérifiés."
}

function Check-HiddenFace([int]$pass, [switch]$SkipSearch) {
    $viewer = Open-FaceFixture 'visage-groupe'
    if ($pass -le 2) {
        $null = Named $viewer 'Visages non analysés.'
        Click-Control (Named $viewer 'Analyser les visages')
    }
    if ($pass -eq 1) {
        $null = Named $viewer '2 visages détectés.' 60
        if ($FaceEngineAnnotations) { Check-TrainedFaceEmbeddings }
        (Get-Pattern (Named $viewer 'Visage 2') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        New-FaceEnginePerson $viewer 'Camille'
        $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
        $null = Named $status 'Camille'
        $script:keptFace = (Read-FaceAssignments 'visage-groupe.jpg').face_id
        $image = Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)
        $frame = (Named $viewer 'Visage 2').Current.BoundingRectangle
        $bounds = $image.Current.BoundingRectangle
        $script:keptX = ($frame.Left - $bounds.Left) / $bounds.Width
        (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        Click-Control (Named $viewer 'Masquer ce faux visage')
    }
    $null = Named $viewer '1 visage détecté.' 60
    (Get-Pattern (Named $viewer 'Visage 1') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $status 'Camille'
    $image = Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)
    $frame = (Named $viewer 'Visage 1').Current.BoundingRectangle
    $bounds = $image.Current.BoundingRectangle
    if ([Math]::Abs(($frame.Left - $bounds.Left) / $bounds.Width - $script:keptX) -gt 0.02) {
        throw 'Le cadre restant est mal placé.'
    }
    $rows = @(Read-FaceAssignments 'visage-groupe.jpg')
    if ($rows.Count -ne 1 -or $rows[0].face_id -ne $script:keptFace) {
        throw 'Le cadre confirmé a changé.'
    }
    Click-Control (Named $viewer 'Fermer')
    if (!$SkipSearch) { Check-FaceGallerySearch 'Camille' @('visage-groupe.jpg') }
    Assert-Source
    "Passage $pass, PID $($process.Id) · cadre conservé $script:keptFace et manifeste vérifiés."
}

function Check-Faces([int]$pass) {
    if ($FaceReference) { Check-FaceReferences $pass }
    $viewer = Open-FaceFixture 'visage-illisible'
    $null = Named $viewer 'Aperçu indisponible.'
    Check-FaceDiagnostic $viewer 'PREVIEW_UNREADABLE' "L’aperçu de cette photo est illisible."

    $viewer = Open-FaceFixture 'visage-groupe'
    if ($pass -eq 1) {
        $null = Named $viewer 'Visages non analysés.'
        Click-Control (Named $viewer 'Analyser les visages')
    }
    $null = Named $viewer '2 visages détectés.' 60
    $bounds = Get-FaceBounds $viewer 2
    # WebView2 requiert une activation utilisateur pour entrer en plein écran.
    foreach ($expected in [Windows.Automation.ToggleState]::On, [Windows.Automation.ToggleState]::Off) {
        $fullscreenButton = Named $viewer 'Plein écran'
        $fullscreen = Get-Pattern $fullscreenButton ([Windows.Automation.TogglePattern]::Pattern)
        if ($expected -eq [Windows.Automation.ToggleState]::On) {
            if ([GalleryWindows]::GetForegroundWindow() -ne $app.Current.NativeWindowHandle) {
                throw 'Souris hors de la fenêtre de recette.'
            }
            $buttonBounds = $fullscreenButton.Current.BoundingRectangle
            $x = [int]($buttonBounds.Left + $buttonBounds.Width / 2)
            $y = [int]($buttonBounds.Top + $buttonBounds.Height / 2)
            [GalleryWindows]::Drag($x, $y, $x, $y)
        } else {
            $fullscreen.Toggle()
        }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while ($fullscreen.Current.ToggleState -ne $expected) {
            if ($timer.Elapsed.TotalSeconds -ge 5) { throw "Plein écran : état $expected non atteint." }
            Start-Sleep -Milliseconds 100
        }
        do {
            $resized = Get-FaceBounds $viewer 2
            $ratios = @(0..1 | ForEach-Object { $resized[$_].Width / $bounds[$_].Width })
            $restored = @($ratios | Where-Object { [Math]::Abs($_ - 1) -gt 0.08 }).Count -eq 0
            if ($expected -eq [Windows.Automation.ToggleState]::On -or $restored) { break }
            if ($timer.Elapsed.TotalSeconds -ge 5) { throw 'Cadrage initial non restauré après le plein écran.' }
            Start-Sleep -Milliseconds 100
        } while ($true)
    }
    $first = Named $viewer 'Visage 1'
    $faceSelection = Get-Pattern $first ([Windows.Automation.TogglePattern]::Pattern)
    $faceSelection.Toggle()
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($faceSelection.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) {
        if ($timer.Elapsed.TotalSeconds -ge 5) { throw 'Le cadre Visage 1 reste désélectionné.' }
        Start-Sleep -Milliseconds 100
    }
    Click-Control (Named $viewer 'Agrandir le zoom')
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $larger = @(1..2 | ForEach-Object { (Named $viewer "Visage $_").Current.BoundingRectangle } |
            Sort-Object Left)
        $scale = @(0..1 | ForEach-Object { $larger[$_].Width / $bounds[$_].Width })
        if ([Math]::Abs($scale[0] - 1.5) -le 0.08 -and [Math]::Abs($scale[1] - 1.5) -le 0.08) { break }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt 5)
    if ([Math]::Abs($scale[0] - 1.5) -gt 0.08 -or [Math]::Abs($scale[1] - 1.5) -gt 0.08) {
        throw "Échelle des cadres après zoom : $($scale -join ', ')."
    }
    $distance = $bounds[1].Left - $bounds[0].Left
    if ([Math]::Abs(($larger[1].Left - $larger[0].Left) / $distance - 1.5) -gt 0.08) {
        throw 'Position relative des cadres incorrecte au zoom.'
    }
    if ($pass -eq 1) {
        Set-Field (Named $viewer 'Nom de la nouvelle personne') 'Camille U02'
        Click-Control (Named $viewer 'Créer et associer')
    }
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $status 'Camille U02'
    (Get-Pattern (Named $viewer 'Visage 2') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    if ($FaceReference -and $pass -eq 1) {
        $label = 'Associer à Paul U02'
        $null = Named $viewer $label
        $matchesByName = $viewer.FindAll($scope, [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $label))
        if ($matchesByName.Count -ne 2) { throw "Deux fiches Paul attendues, trouvé $($matchesByName.Count)." }
        foreach ($option in $matchesByName) { $null = Named $option 'Portrait' }
        $reference = @(Read-FaceAssignments 'visage-reference.jpg' | Sort-Object x)
        if ($reference.Count -ne 2 -or $reference[0].person_id -eq $reference[1].person_id -or
            $reference[0].x -ge 0.5 -or $reference[1].x -le 0.5) { throw 'Référence gauche/droite ambiguë.' }
        $script:rightPaul = $reference[1].person_id
        $option = Find-Control $viewer $elementType::AutomationIdProperty "face-person-option-$script:rightPaul"
        if ($option.Current.Name -ne $label) { throw 'Le portrait de droite ne correspond pas à Paul.' }
        Click-Control $option
    } elseif ($pass -eq 1) {
        $option = Named $viewer 'Associer à Camille U02'
        $null = Named $option 'Portrait'
        Click-Control $option
    }
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    if ($FaceReference) {
        $null = Named $status 'Paul U02'
        $target = @(Read-FaceAssignments 'visage-groupe.jpg')
        if ($target.Count -ne 2 -or $target[0].display_name -ne 'Camille U02' -or
            $target[1].person_id -ne $script:rightPaul) { throw 'Associations de la cible incorrectes.' }
        if ($pass -eq 1) { $script:firstCamille = $target[0].person_id }
        if ($target[0].person_id -ne $script:firstCamille) { throw 'Identité de Camille modifiée.' }
        "Passage $pass, PID $($process.Id) : Camille $script:firstCamille et Paul de droite $script:rightPaul."
    } else {
        $null = Named $status 'Camille U02'
    }
    $measurements = @(Read-FaceAssignments 'visage-groupe.jpg' |
        Select-Object face_id, min_side_px, laplacian_variance, score)
    if ($measurements.Count -ne 2) { throw 'Deux cadres nommés attendus.' }
    foreach ($row in $measurements) {
        if ($row.min_side_px -le 0 -or $row.laplacian_variance -le 0 -or $row.score -lt 0.9) {
            throw 'Indicateurs de qualité manquants sur le portrait de groupe.'
        }
    }
    $quality = ConvertTo-Json -Compress -InputObject $measurements
    if ($pass -eq 1) { $script:firstQuality = $quality }
    if ($quality -ne $script:firstQuality) { throw 'La qualité par cadre a changé au redémarrage.' }
    "Passage $pass, PID $($process.Id), qualité des cadres nommés · $quality"
    Click-Control (Named $viewer 'Fermer')

    $viewer = Open-FaceFixture 'visage-vide'
    if ($pass -eq 1) {
        $null = Named $viewer 'Visages non analysés.'
        Click-Control (Named $viewer 'Analyser les visages')
    }
    $null = Named $viewer 'Aucun visage détecté.' 60
    Click-Control (Named $viewer 'Fermer')

    if ($FaceReference -and $pass -eq 2) {
        Check-FaceNameIndex
        Click-Control (Named $app 'Personnes')
        foreach ($id in $script:firstCamille, $script:rightPaul) {
            $option = Find-Control $app $elementType::AutomationIdProperty "known-person-$id"
            (Get-Pattern $option ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
        }
        Click-Control (Named $app 'Voir les photos communes')
        $null = Named $app 'Retirer la personne Camille U02'
        $null = Named $app 'Retirer la personne Paul U02'
        Check-FaceGalleryResults 'Camille et Paul de droite' @('visage-groupe.jpg')
        Check-FaceGallerySearch 'Camille U02' @('visage-groupe.jpg')
        Check-FaceGallerySearch 'Paul U02' @('visage-groupe.jpg', 'visage-reference.jpg')
        Check-SecondFaceCorrection 'Lou U02' 'lou-u02'
        Check-FaceGallerySearch 'Paul U02' @('visage-reference.jpg')
        Check-FaceGallerySearch 'Camille U02' @('visage-groupe.jpg')
        Check-FaceGallerySearch 'Lou U02' @('visage-groupe.jpg')
        Check-SecondFaceCorrection 'Camille U02' $script:firstCamille
        Check-FaceGallerySearch 'Camille U02' @('visage-groupe.jpg')
        Check-FaceGallerySearch 'Paul U02' @('visage-reference.jpg')
    }

    Assert-Source
    "Passage $pass : orientation EXIF, deux cadres sélectionnables et alignés en plein écran et au zoom, absence et échec distincts, copies intactes."
}

function Check-SecondFaceCorrection([string]$name, [string]$personId) {
    $viewer = Open-FaceFixture 'visage-groupe'
    (Get-Pattern (Named $viewer 'Visage 2') ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    (Get-Pattern (Named $viewer "Corriger l’association") ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    Click-Control (Named $viewer "Associer à $name")
    $status = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    $null = Named $status $name
    $target = @(Read-FaceAssignments 'visage-groupe.jpg')
    if ($target.Count -ne 2 -or $target[0].person_id -ne $script:firstCamille -or
        $target[1].person_id -ne $personId) { throw "Correction du second cadre vers $name en échec." }
    Click-Control (Named $viewer 'Fermer')
}

function Check-FaceGallerySearch([string]$name, [string[]]$expected) {
    Set-Field (Named $app 'Rechercher des photos') $name
    Click-Control (Named $app 'Rechercher')
    Check-FaceGalleryResults $name $expected
}

function Check-FaceGalleryResults([string]$name, [string[]]$expected) {
    $buttons = [Windows.Automation.PropertyCondition]::new(
        $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $grid = $app.FindFirst($scope, [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, 'Photos'))
        $actual = @(
            if ($grid) { $grid.FindAll($scope, $buttons) | ForEach-Object { $_.Current.Name } | Sort-Object }
        )
        if (($actual -join '|') -ceq ($expected -join '|')) {
            "Galerie après redémarrage, $name : $($actual -join ', ')."
            return
        }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt 15)
    $controls = $app.FindAll($scope, [Windows.Automation.Condition]::TrueCondition) |
        ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique
    throw "Recherche $name : vignettes [$($actual -join ', ')], contrôles [$($controls -join ', ')]."
}

# The application VFS stores the WAL as catalog-*.wal. Inspect a stable pair
# in the test directory using the filenames expected by stock SQLite.
function Copy-FaceCatalogSnapshot {
    $catalog = @(Get-ChildItem -LiteralPath $profile -Filter 'catalog-*.sqlite3' -File)
    if ($catalog.Count -ne 1) { throw 'Catalogue de recette ambigu.' }
    $db = $catalog[0].FullName
    $wal = [IO.Path]::ChangeExtension($db, '.wal')
    $snapshot = Join-Path $base ([guid]::NewGuid().ToString('N') + '.sqlite3')
    function Read-SharedBytes([string]$path) {
        $stream = [IO.File]::Open($path, 'Open', 'Read', 'ReadWrite')
        try {
            $bytes = [byte[]]::new($stream.Length)
            $stream.ReadExactly($bytes, 0, $bytes.Length)
            return ,$bytes
        } finally { $stream.Dispose() }
    }
    foreach ($attempt in 1..5) {
        $database = Read-SharedBytes $db
        $log = Read-SharedBytes $wal
        if ([Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($database, (Read-SharedBytes $db)) -and
            [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($log, (Read-SharedBytes $wal))) {
            [IO.File]::WriteAllBytes($snapshot, $database)
            [IO.File]::WriteAllBytes("$snapshot-wal", $log)
            return $snapshot
        }
    }
    throw 'Catalogue de recette en cours de modification.'
}

function Read-FaceAssignments([string]$filename) {
    $snapshot = Copy-FaceCatalogSnapshot
    $python = Join-Path (Split-Path $AppExecutable) 'worker-runtime/python.exe'
    $rows = @'
import json, pathlib, sqlite3, sys
db = sqlite3.connect(pathlib.Path(sys.argv[1]).as_uri() + "?mode=ro", uri=True)
db.row_factory = sqlite3.Row
rows = db.execute("""
    SELECT r.x, r.face_id, p.person_id, p.display_name, box.value ->> '$.score' AS score,
           box.value ->> '$.quality.min_side_px' AS min_side_px,
           box.value ->> '$.quality.laplacian_variance' AS laplacian_variance
    FROM face_regions r
    JOIN analyses a ON a.content_id=r.content_id AND a.kind='faces'
        AND a.model_id=r.model_id AND a.model_version=r.model_version
    JOIN json_each(a.payload_json,'$.faces') box ON box.key=r.detection_index
    JOIN confirmed_face_people c USING (face_id)
    JOIN people p USING (person_id)
    JOIN files f USING (file_id, file_revision)
    WHERE f.relative_path = ? ORDER BY r.detection_index
""", (sys.argv[2],))
print(json.dumps([dict(row) for row in rows]))
'@ | & $python - $snapshot $filename
    if ($LASTEXITCODE) { throw 'Lecture des confirmations impossible.' }
    $rows | ConvertFrom-Json
}

function Check-FaceNameIndex {
    $snapshot = Copy-FaceCatalogSnapshot
    $python = Join-Path (Split-Path $AppExecutable) 'worker-runtime/python.exe'
    @'
import pathlib, sqlite3, sys
db = sqlite3.connect(pathlib.Path(sys.argv[1]).as_uri() + "?mode=ro", uri=True)
query = """
    SELECT f.relative_path FROM photo_annotation_fts
    JOIN photo_annotation_text d ON d.document_id = photo_annotation_fts.rowid
    JOIN gallery_primary_file p USING (photo_id)
    JOIN files f ON f.file_id = p.file_id
    WHERE photo_annotation_fts MATCH ? ORDER BY f.relative_path
"""
for name, expected in [
    ("Camille U02", ["visage-groupe.jpg"]),
    ("Paul U02", ["visage-groupe.jpg", "visage-reference.jpg"]),
]:
    terms = " AND ".join(f'"{term}"' for term in name.split())
    paths = [row[0] for row in db.execute(query, (terms,))]
    if paths != expected:
        sys.exit(f"{name}: {paths!r} != {expected!r}")
    print(f"FTS {name}: {', '.join(paths)}")
'@ | & $python - $snapshot
    if ($LASTEXITCODE) { throw "Recherche des identités confirmées en échec dans l’index plein texte." }
}
