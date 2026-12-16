use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

static WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\p{L}\p{M}\p{N}_]+(?:['’\-‐‑][\p{L}\p{M}\p{N}_]+)*")
        .expect("valid Unicode word pattern")
});

pub(crate) type NameIndex<'a, T> = HashMap<Vec<String>, BTreeMap<&'a str, &'a T>>;

pub(crate) struct Mention<'a, T> {
    pub span: Range<usize>,
    pub candidates: &'a BTreeMap<&'a str, &'a T>,
}

pub(crate) fn find_mentions<'a, T>(
    query: &str,
    names: &'a NameIndex<'a, T>,
) -> Vec<Mention<'a, T>> {
    let longest = names.keys().map(Vec::len).max().unwrap_or(0);
    let (mut tokens, spans) = words(query);
    let mut mentions = Vec::new();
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
        let mut matched = find_name(query, start, max_end, &tokens, &spans, names);
        // Une élision grammaticale peut précéder un nom qui conserve sa forme au catalogue.
        if matched.is_none() {
            if let Some((prefix, word)) = tokens[start].split_once('\'') {
                if matches!(prefix, "d" | "l") {
                    let suffix = word.to_owned();
                    let original = std::mem::replace(&mut tokens[start], suffix);
                    matched = find_name(query, start, max_end, &tokens, &spans, names);
                    tokens[start] = original;
                }
            }
        }
        let Some((end, candidates)) = matched else {
            start += 1;
            continue;
        };
        let span = spans[start].start..spans[end - 1].end;
        mentions.push(Mention { span, candidates });
        start = end;
    }
    mentions
}

fn find_name<'a, T>(
    query: &str,
    start: usize,
    max_end: usize,
    tokens: &[String],
    spans: &[Range<usize>],
    names: &'a NameIndex<'a, T>,
) -> Option<(usize, &'a BTreeMap<&'a str, &'a T>)> {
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

pub(crate) fn words(text: &str) -> (Vec<String>, Vec<Range<usize>>) {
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

pub(crate) fn with_quotes(query: &str, span: Range<usize>) -> Range<usize> {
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

pub(crate) fn residual(query: &str, removed: Vec<Range<usize>>) -> String {
    if removed.is_empty() {
        return query.to_owned();
    }
    let mut remaining = String::new();
    let mut cursor = 0;
    for span in removed {
        let mut kept = query[cursor..span.start.max(cursor)].trim();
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
