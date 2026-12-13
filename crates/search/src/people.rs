use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

static WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\p{L}\p{M}\p{N}_]+(?:['’\-‐‑][\p{L}\p{M}\p{N}_]+)*")
        .expect("valid Unicode word pattern")
});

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

type Candidates<'a> = BTreeMap<&'a str, &'a str>;

/// Résout localement les noms et alias fournis. Une ambiguïté reste dans le texte libre.
pub fn parse_french_people(query: &str, people: &[PersonNames]) -> PersonSearch {
    let mut names: HashMap<Vec<String>, Candidates<'_>> = HashMap::new();
    for person in people {
        if person.id.is_empty() || person.label.trim().is_empty() {
            continue;
        }
        for label in std::iter::once(&person.label).chain(&person.aliases) {
            let key = words(label).0;
            if !key.is_empty() {
                names
                    .entry(key)
                    .or_default()
                    .insert(&person.id, &person.label);
            }
        }
    }

    let longest = names.keys().map(Vec::len).max().unwrap_or(0);
    let (mut tokens, spans) = words(query);
    let mut seen = HashSet::new();
    let mut person_ids = Vec::new();
    let mut suggestions = Vec::new();
    let mut removed = Vec::new();
    let mut start = 0;
    while start < tokens.len() {
        let run = spans[start..]
            .windows(2)
            .take(longest.saturating_sub(1))
            .take_while(|pair| {
                query[pair[0].end..pair[1].start]
                    .chars()
                    .all(char::is_whitespace)
            })
            .count()
            + 1;
        let max_end = (start + run).min(tokens.len());
        let mut matched = find_name(query, start, max_end, &tokens, &spans, &names);
        // Une élision grammaticale peut précéder un nom qui conserve sa forme au catalogue.
        if matched.is_none() {
            if let Some((prefix, word)) = tokens[start].split_once('\'') {
                if matches!(prefix, "d" | "l") {
                    let suffix = word.to_owned();
                    let original = std::mem::replace(&mut tokens[start], suffix);
                    matched = find_name(query, start, max_end, &tokens, &spans, &names);
                    tokens[start] = original;
                }
            }
        }
        let Some((end, candidates)) = matched else {
            start += 1;
            continue;
        };
        let span = spans[start].start..spans[end - 1].end;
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
                    .map(|(&id, &label)| PersonCandidate {
                        id: id.into(),
                        label: label.into(),
                    })
                    .collect(),
            });
        }
        start = end;
    }

    PersonSearch {
        person_ids,
        suggestions,
        visual_text: residual(query, removed),
    }
}

fn find_name<'a>(
    query: &str,
    start: usize,
    max_end: usize,
    tokens: &[String],
    spans: &[Range<usize>],
    names: &'a HashMap<Vec<String>, Candidates<'a>>,
) -> Option<(usize, &'a Candidates<'a>)> {
    if attached_to_path(query[..spans[start].start].chars().rev()) {
        return None;
    }
    (start + 1..=max_end).rev().find_map(|end| {
        if attached_to_path(query[spans[end - 1].end..].chars()) {
            return None;
        }
        names.get(&tokens[start..end]).map(|group| (end, group))
    })
}

fn attached_to_path(mut adjacent: impl Iterator<Item = char>) -> bool {
    match adjacent.next() {
        Some('/' | '\\') => true,
        Some('.') => adjacent.next().is_some_and(char::is_alphanumeric),
        _ => false,
    }
}

fn words(text: &str) -> (Vec<String>, Vec<Range<usize>>) {
    WORD.find_iter(text)
        .filter_map(|word| {
            let key: String = word
                .as_str()
                .nfd()
                .filter(|&ch| !is_combining_mark(ch))
                .flat_map(char::to_lowercase)
                .map(|ch| match ch {
                    '’' => '\'',
                    '‐' | '‑' => '-',
                    _ => ch,
                })
                .collect();
            (!key.is_empty()).then_some((key, word.range()))
        })
        .unzip()
}

fn with_quotes(query: &str, span: Range<usize>) -> Range<usize> {
    match (
        query[..span.start].chars().next_back(),
        query[span.end..].chars().next(),
    ) {
        (Some(open @ ('"' | '«' | '“')), Some(close))
            if matches!((open, close), ('"', '"') | ('«', '»') | ('“', '”')) =>
        {
            span.start - open.len_utf8()..span.end + close.len_utf8()
        }
        _ => span,
    }
}

fn residual(query: &str, removed: Vec<Range<usize>>) -> String {
    if removed.is_empty() {
        return query.to_owned();
    }
    let mut remaining = String::new();
    let mut cursor = 0;
    for span in removed {
        let mut kept = query[cursor..span.start].trim();
        if cursor != 0 {
            kept = trim_connector_after(kept);
        }
        let last = kept.split_whitespace().next_back().unwrap_or_default();
        let kept = if last.eq_ignore_ascii_case("et") {
            kept[..kept.len() - last.len()].trim_end()
        } else {
            kept.trim_end_matches(',').trim_end()
        };
        append_piece(&mut remaining, kept);
        cursor = span.end;
    }
    append_piece(
        &mut remaining,
        trim_connector_after(query[cursor..].trim_start()),
    );
    remaining
}

fn trim_connector_after(text: &str) -> &str {
    let first = text.split_whitespace().next().unwrap_or_default();
    if first.eq_ignore_ascii_case("et") {
        text[first.len()..].trim_start()
    } else {
        text.trim_start_matches(',').trim_start()
    }
}

fn append_piece(output: &mut String, text: &str) {
    let text = text.trim();
    if !text.is_empty() {
        if !output.is_empty() && !text.starts_with([',', '.', ';', ':', '!', '?', ')']) {
            output.push(' ');
        }
        output.push_str(text);
    }
}
