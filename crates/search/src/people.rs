use std::collections::HashSet;

use crate::names::{find_mentions, residual, with_quotes, words, NameIndex};

#[derive(Debug, PartialEq, Eq)]
pub struct PersonNames {
    pub id: String,
    pub label: String,
    pub aliases: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PersonCandidate {
    pub id: String,
    pub label: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PersonSuggestion {
    /// Terme cité à présenter à l’utilisateur.
    pub label: String,
    pub candidates: Vec<PersonCandidate>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PersonSearch {
    /// Toutes ces personnes sont requises. Chaque identifiant apparaît une seule fois.
    pub person_ids: Vec<String>,
    pub suggestions: Vec<PersonSuggestion>,
    pub visual_text: String,
}

/// Résout localement les noms et alias fournis. Une ambiguïté reste dans le texte libre.
pub fn parse_french_people(query: &str, people: &[PersonNames]) -> PersonSearch {
    let mut names = NameIndex::new();
    for person in people {
        if person.id.is_empty() || person.label.trim().is_empty() {
            continue;
        }
        for label in std::iter::once(&person.label).chain(&person.aliases) {
            let key = words(label).0;
            if !key.is_empty() {
                names.entry(key).or_default().insert(&person.id, person);
            }
        }
    }

    let mut seen = HashSet::new();
    let mut person_ids = Vec::new();
    let mut suggestions = Vec::new();
    let mut removed = Vec::new();
    for mention in find_mentions(query, &names) {
        let span = mention.span;
        let candidates = mention.candidates;
        if candidates.len() == 1 {
            let id = *candidates.keys().next().unwrap();
            if seen.insert(id) {
                person_ids.push(id.to_owned());
            }
            removed.push(with_quotes(query, span));
        } else {
            suggestions.push(PersonSuggestion {
                label: query[span].to_owned(),
                candidates: candidates
                    .iter()
                    .map(|(&id, &person)| PersonCandidate {
                        id: id.into(),
                        label: person.label.clone(),
                    })
                    .collect(),
            });
        }
    }

    PersonSearch {
        person_ids,
        suggestions,
        visual_text: residual(query, removed),
    }
}
