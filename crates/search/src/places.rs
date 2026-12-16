use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::names::{find_mentions, residual, with_quotes, words, NameIndex};

static LOCATION_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:à|a\p{M}*|au|aux|en|dans|de|du|des)\s+$")
        .expect("valid French location prefix")
});

#[derive(Debug, PartialEq, Eq)]
pub struct PlaceNames {
    pub id: String,
    pub label: String,
    pub aliases: Vec<String>,
    pub region: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PlaceCandidate {
    pub id: String,
    pub label: String,
    pub region: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PlaceSuggestion {
    pub label: String,
    pub candidates: Vec<PlaceCandidate>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PlaceSearch {
    /// Identifiants des lieux résolus, dans l’ordre de leur première mention.
    pub place_ids: Vec<String>,
    pub suggestions: Vec<PlaceSuggestion>,
    pub visual_text: String,
}

/// Résout les lieux connus à partir du catalogue local.
/// Les mentions ambiguës restent disponibles dans le texte libre.
pub fn parse_french_places(query: &str, places: &[PlaceNames]) -> PlaceSearch {
    let mut names = NameIndex::new();
    for place in places {
        if place.id.is_empty() || place.label.trim().is_empty() {
            continue;
        }
        for label in std::iter::once(&place.label).chain(&place.aliases) {
            let key = words(label).0;
            if !key.is_empty() {
                names.entry(key).or_default().insert(&place.id, place);
            }
        }
    }

    let mut seen = HashSet::new();
    let mut place_ids = Vec::new();
    let mut suggestions = Vec::new();
    let mut removed = Vec::new();
    let mut previous_end = 0;
    for mention in find_mentions(query, &names) {
        let span = mention.span;
        let quoted = with_quotes(query, span.clone());
        if mention.candidates.len() == 1 {
            let id = *mention.candidates.keys().next().unwrap();
            if seen.insert(id) {
                place_ids.push(id.to_owned());
            }
            let start = quoted.start.max(previous_end);
            let prefix = LOCATION_PREFIX.find(&query[previous_end..start]);
            let start = prefix.map_or(start, |found| previous_end + found.start());
            removed.push(start..quoted.end);
        } else {
            suggestions.push(PlaceSuggestion {
                label: query[span].to_owned(),
                candidates: mention
                    .candidates
                    .iter()
                    .map(|(&id, &place)| PlaceCandidate {
                        id: id.into(),
                        label: place.label.clone(),
                        region: place.region.clone(),
                        country: place.country.clone(),
                    })
                    .collect(),
            });
        }
        previous_end = quoted.end;
    }

    PlaceSearch {
        place_ids,
        suggestions,
        visual_text: residual(query, removed),
    }
}
