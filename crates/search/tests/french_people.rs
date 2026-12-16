use photo_finder_search::{parse_french_dates, parse_french_people, PersonCandidate, PersonNames};

fn person(id: &str, label: &str, aliases: &[&str]) -> PersonNames {
    PersonNames {
        id: id.into(),
        label: label.into(),
        aliases: aliases.iter().map(|alias| (*alias).into()).collect(),
    }
}

#[test]
fn extracts_two_distinct_people_with_dates_and_keeps_visual_terms() {
    let people = [person("paul", "Paul", &[]), person("marie", "Marie", &[])];
    let dated = parse_french_dates("Marie et PAUL avec un chien en Bretagne durant l’été 2022");
    let result = parse_french_people(&dated.visual_text, &people);
    assert_eq!(result.person_ids, ["marie", "paul"]);
    assert!(result.suggestions.is_empty());
    assert_eq!(result.visual_text, "avec un chien en Bretagne");
    assert_eq!(dated.dates.unwrap().start, "2022-06-01");
}

#[test]
fn keeps_homonyms_visible_and_filters_another_person_without_auto_selection() {
    let people = [
        person("marie-2", "Marie Martin", &["Marie"]),
        person("paul", "Paul", &[]),
        person("marie-1", "Marie Dupont", &["Marie", "MARIE"]),
    ];
    let result = parse_french_people("Marie à Rome avec PAUL et un vélo", &people);
    assert_eq!(result.person_ids, ["paul"]);
    assert_eq!(result.visual_text, "Marie à Rome avec un vélo");
    assert_eq!(result.suggestions.len(), 1);
    assert_eq!(result.suggestions[0].label, "Marie");
    assert_eq!(
        result.suggestions[0].candidates,
        [
            PersonCandidate {
                id: "marie-1".into(),
                label: "Marie Dupont".into()
            },
            PersonCandidate {
                id: "marie-2".into(),
                label: "Marie Martin".into()
            },
        ]
    );
}

#[test]
fn prefers_full_names_and_matches_unicode_and_explicit_aliases() {
    let people = [
        person("emilie", "Émilie", &[]),
        person("emilie-luc", "Émilie Luc", &["Mimi"]),
        person("anne", "Anne-Marie O’Connor", &[]),
    ];
    let result = parse_french_people(
        "«E\u{301}MILIE   LUC» et Anne‑Marie O'Connor et Mimi",
        &people,
    );
    assert_eq!(result.person_ids, ["emilie-luc", "anne"]);
    assert!(result.visual_text.is_empty());
    assert!(result.suggestions.is_empty());

    let result = parse_french_people("portrait d’EMILIE", &people);
    assert_eq!(result.person_ids, ["emilie"]);
    assert_eq!(result.visual_text, "portrait");
}

#[test]
fn does_not_match_substrings_compound_names_or_filename_components() {
    let people = [
        person("marie", "Marie", &[]),
        person("paul", "Paul", &[]),
        person("marie-paul", "Marie Paul", &[]),
    ];
    let text = "Mariette Marie-Claire Paul_2 Paul.jpg c:/paul/album";
    let result = parse_french_people(text, &people);
    assert!(result.person_ids.is_empty());
    assert!(result.suggestions.is_empty());
    assert_eq!(result.visual_text, text);

    let result = parse_french_people("Marie, Paul", &people);
    assert_eq!(result.person_ids, ["marie", "paul"]);
    assert!(result.visual_text.is_empty());
}
