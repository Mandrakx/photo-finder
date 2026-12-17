# balise.jpg has the IPTC keyword Été. A different fixture contains "ete" in its filename.
function Get-BaliseDetails {
    $grid = Named $app 'Photos'
    $tile = Named $grid 'balise.jpg'
    (Get-Pattern $tile ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    $details = Find-Control $app $elementType::AutomationIdProperty 'photo-details'
    $null = Named $details 'balise.jpg'
    $null = Named $details 'Mots-clés importés'
    $null = Named $details 'Filtrer par le mot-clé exact Été'
    $null = Named $details 'Nouveau tag personnel'
    return $details
}

function Assert-NoTagControl($details, [string]$name) {
    $condition = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $name)
    if ($details.FindFirst($scope, $condition)) { throw "Contrôle de tag inattendu ($name)." }
}

function Check-PersonalTags([int]$pass) {
    $none = 'Aucune photo ne correspond à la recherche.'
    $remove = 'Retirer le tag personnel Rivière'
    $personalFilter = 'Filtrer par le tag personnel exact Rivière'
    if ($pass -eq 1) {
        Submit-Search 'ete' '' '2 photos trouvées.'
        Submit-Search 'riviere' '' $none
        Submit-Search 'ete' '' '2 photos trouvées.'
        $details = Get-BaliseDetails
        Assert-NoTagControl $details $remove
        Set-Field (Named $details 'Nouveau tag personnel') 'Rivière'
        Click-Control (Named $details 'Ajouter')
        $null = Named $details $remove
        Assert-Source
    }

    # A prefix cannot satisfy the exact filter. Switching result counts also ensures each
    # wait observes the submitted search instead of matching the preceding page.
    Submit-Search '' 'Riviè' $none
    $null = Named $app 'Retirer le filtre Riviè'
    Submit-Search 'riviere' '' '1 photo trouvée.'
    $null = Named (Named $app 'Photos') 'balise.jpg'
    Submit-Search 'ete' '' '2 photos trouvées.'
    $details = Get-BaliseDetails
    $null = Named $details $remove
    Assert-NoTagControl $details 'Retirer le tag personnel Été'
    Assert-NoTagControl $details 'Filtrer par le mot-clé exact Rivière'
    Click-Control (Named $details $personalFilter)
    $null = Named $app '1 photo trouvée.'
    $null = Named $app 'Retirer le filtre Rivière'
    $null = Named (Named $app 'Photos') 'balise.jpg'

    if ($pass -eq 2) {
        Submit-Search '' 'Riviè' $none
        Submit-Search '' 'Rivière' '1 photo trouvée.'
        $details = Get-BaliseDetails
        # Remove from the active result. Its disappearance must follow the edit itself.
        Click-Control (Named $details $remove)
        $null = Named $app $none
        $null = Named $app 'Retirer le filtre Rivière'
        Submit-Search '' 'Été' '1 photo trouvée.'
        $details = Get-BaliseDetails
        Assert-NoTagControl $details $remove
        Assert-NoTagControl $details $personalFilter
        Submit-Search 'riviere' '' $none
        Submit-Search 'ete' '' '2 photos trouvées.'
        Submit-Search '' 'Rivière' $none
        Write-Output 'Après redémarrage, recherche et filtre du tag vérifiés. Après retrait, zéro résultat et mot-clé IPTC Été conservé.'
    } else {
        Write-Output 'Tag personnel Rivière ajouté sur balise.jpg et retrouvé en texte libre et par filtre exact.'
    }
    Assert-Source
}
