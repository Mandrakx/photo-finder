use photo_finder_search::{
    parse_french_dates, parse_french_people, parse_french_places, PersonNames, PlaceNames,
};

fn place(
    id: &str,
    label: &str,
    aliases: &[&str],
    region: Option<&str>,
    country: Option<&str>,
) -> PlaceNames {
    PlaceNames {
        id: id.into(),
        label: label.into(),
        aliases: aliases.iter().map(|alias| (*alias).into()).collect(),
        region: region.map(str::to_owned),
        country: country.map(str::to_owned),
    }
}

#[test]
fn extracts_brittany_after_dates_and_people_and_keeps_visual_terms() {
    let people = ["Marie", "Paul"].map(|name| PersonNames {
        id: name.to_lowercase(),
        label: name.into(),
        aliases: vec![],
    });
    let dates = parse_french_dates("Marie et Paul avec un chien en Bretagne durant l’été 2022");
    let people = parse_french_people(&dates.visual_text, &people);
    let places = [place("bretagne", "Bretagne", &[], None, Some("France"))];
    let result = parse_french_places(&people.visual_text, &places);
    assert_eq!(people.person_ids, ["marie", "paul"]);
    assert_eq!(dates.dates.unwrap().start, "2022-06-01");
    assert_eq!(result.place_ids, ["bretagne"]);
    assert!(result.suggestions.is_empty());
    assert_eq!(result.visual_text, "avec un chien");
}

#[test]
fn keeps_homonyms_and_unknown_words_in_visual_text_without_applying_a_filter() {
    let places = [
        place("qc", "Saint-Martin", &[], Some("Québec"), Some("Canada")),
        place("oc", "Saint-Martin", &[], Some("Occitanie"), Some("France")),
    ];
    let text = "à Saint‑Martin avec un chien près d’Inconnu";
    let result = parse_french_places(text, &places);
    assert!(result.place_ids.is_empty());
    assert_eq!(result.visual_text, text);
    assert_eq!(result.suggestions.len(), 1);
    assert_eq!(result.suggestions[0].label, "Saint‑Martin");
    let candidates: Vec<_> = result.suggestions[0]
        .candidates
        .iter()
        .map(|place| {
            (
                place.id.as_str(),
                place.region.as_deref(),
                place.country.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        candidates,
        [
            ("oc", Some("Occitanie"), Some("France")),
            ("qc", Some("Québec"), Some("Canada")),
        ]
    );
}

#[test]
fn resolves_aliases_and_text_only_places_without_matching_partial_names_or_paths() {
    let places = [
        place("ile", "Île-de-France", &["IDF"], None, Some("France")),
        place("clos", "Clos d’Or", &[], None, None),
        place("id-short", "Clos", &[], None, None),
    ];
    let result = parse_french_places(
        "portrait en «I\u{302}LE‑DE‑FRANCE», à IDF, puis au Clos d'Or avec Clos.jpg et clos-voisin",
        &places,
    );
    assert_eq!(result.place_ids, ["ile", "clos"]);
    assert!(result.suggestions.is_empty());
    assert_eq!(
        result.visual_text,
        "portrait puis avec Clos.jpg et clos-voisin"
    );
}
