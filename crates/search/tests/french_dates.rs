use photo_finder_search::{parse_french_dates, DateFilter};

fn check(query: &str, start: &str, end: &str, visual_text: &str) {
    let result = parse_french_dates(query);
    assert_eq!(
        result.dates,
        Some(DateFilter {
            start: start.to_owned(),
            end: end.to_owned(),
        }),
        "{query}"
    );
    assert_eq!(result.visual_text, visual_text, "{query}");
}

#[test]
fn extracts_a_year_with_an_explicit_context_or_on_its_own() {
    check("2020", "2020-01-01", "2021-01-01", "");
    check(
        "Marie à Rome en 2019 avec un vélo",
        "2019-01-01",
        "2020-01-01",
        "Marie à Rome avec un vélo",
    );
}

#[test]
fn uses_meteorological_seasons() {
    check(
        "Marie et Paul avec un chien en Bretagne durant l’été 2022",
        "2022-06-01",
        "2022-09-01",
        "Marie et Paul avec un chien en Bretagne",
    );
    check("plage ETE 2022", "2022-06-01", "2022-09-01", "plage");
    check("hiver 2022", "2022-12-01", "2023-03-01", "");
    check("au printemps 2024", "2024-03-01", "2024-06-01", "");
}

#[test]
fn includes_last_day_year_or_month_of_a_closed_interval() {
    check("entre 2019 et 2021", "2019-01-01", "2022-01-01", "");
    check("de 2019 a 2021", "2019-01-01", "2022-01-01", "");
    check("années 2019–2021", "2019-01-01", "2022-01-01", "");
    check(
        "voyage du 29/02/2020 au 1er mars 2020 à Lyon",
        "2020-02-29",
        "2020-03-02",
        "voyage à Lyon",
    );
    check(
        "du 28 février au 2 MARS 2020",
        "2020-02-28",
        "2020-03-03",
        "",
    );
    check(
        "entre fevrier 2020 et avril 2020",
        "2020-02-01",
        "2020-05-01",
        "",
    );
}

#[test]
fn handles_calendar_boundaries_without_timezone_conversion() {
    check("en décembre 2020", "2020-12-01", "2021-01-01", "");
    check("le 2000-02-29", "2000-02-29", "2000-03-01", "");
    check("31/12/2024", "2024-12-31", "2025-01-01", "");
    check("0001", "0001-01-01", "0002-01-01", "");
}

#[test]
fn preserves_invalid_or_ambiguous_text_without_filtering() {
    for query in [
        "Fiat 500 et Peugeot 2008",
        "  Coucher de soleil  ",
        "en 2020.jpg",
        "en 2020-02-30",
        "en 19200",
        "le 29/02/1900",
        "du 29/02/2021 au 01/03/2021",
        "du 2020-03-01 au 2020-02-29",
        "entre 2024 et 2020",
        "en 2020 ou en 2022",
        "le 2020-03-01 et le 2023-02-15",
        "0000",
        "9999",
        "hiver 9999",
    ] {
        let result = parse_french_dates(query);
        assert_eq!(result.dates, None, "{query}");
        assert_eq!(result.visual_text, query, "{query}");
    }
}
