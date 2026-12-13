use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate};
use regex::{Captures, Match, Regex};

const YEAR: &str = r"[0-9]{4}";
const DAY: &str = r"(?:1er|[0-9]{1,2})";
const MONTH: &str = r"(?:janvier|f[eé]vrier|mars|avril|mai|juin|juillet|ao[uû]t|septembre|octobre|novembre|d[eé]cembre)";

struct Grammar {
    explicit: Regex,
    standalone: Regex,
}

static GRAMMAR: LazyLock<Grammar> = LazyLock::new(|| {
    let written_day = format!(r"{DAY}\s+{MONTH}");
    let date = format!(
        r"(?:{YEAR}-[0-9]{{2}}-[0-9]{{2}}|[0-9]{{1,2}}/[0-9]{{1,2}}/{YEAR}|{written_day}\s+{YEAR}|{MONTH}\s+{YEAR}|{YEAR})"
    );
    let season = r"(?:[eé]t[eé]|hiver|printemps|automne)";
    Grammar {
        explicit: Regex::new(&format!(
            r"(?ix)\b(?:
                (?P<from>entre|du|de)\s+(?:le\s+)?(?P<first>{date}|{written_day})
                    \s+(?P<to>et|[àa]|au)\s+(?:le\s+)?(?P<last>{date})
                | (?:(?:en|ann[eé]es?)\s+)?(?P<year_start>{YEAR})\s*[-–—]\s*(?P<year_end>{YEAR})
                | (?:(?:durant|pendant|en|au)\s+)?(?:l['’]\s*)?
                    (?P<season>{season})\s+(?P<season_year>{YEAR})
                | (?:en|le|(?:l['’])?ann[eé]e)\s+(?P<point>{date})
            )\b"
        ))
        .expect("valid French date grammar"),
        standalone: Regex::new(&format!(r"(?i)^{date}$")).expect("valid standalone date grammar"),
    }
});

#[derive(Debug, PartialEq, Eq)]
pub struct DateFilter {
    /// Jour calendaire inclus, au format YYYY-MM-DD.
    pub start: String,
    /// Jour calendaire exclu, au format YYYY-MM-DD.
    pub end: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DateSearch {
    pub dates: Option<DateFilter>,
    pub visual_text: String,
}

/// Extrait une période déterminée du texte et préserve le reste de la recherche.
pub fn parse_french_dates(query: &str) -> DateSearch {
    let mut candidates = GRAMMAR
        .explicit
        .captures_iter(query)
        .filter(|capture| has_boundaries(query, capture.get(0).expect("entire match")));

    let parsed = match candidates.next() {
        Some(capture) if candidates.next().is_none() => {
            parse_match(&capture).map(|filter| (filter, capture.get(0)))
        }
        None if GRAMMAR.standalone.is_match(query.trim()) => {
            parse_date(query.trim()).map(|filter| (filter, None))
        }
        _ => None,
    };

    let Some(((start, end), span)) = parsed else {
        return DateSearch {
            dates: None,
            visual_text: query.to_owned(),
        };
    };
    DateSearch {
        dates: Some(DateFilter {
            start: start.to_string(),
            end: end.to_string(),
        }),
        visual_text: span.map_or_else(String::new, |span| residual(query, span)),
    }
}

fn has_boundaries(query: &str, span: Match<'_>) -> bool {
    let before = query[..span.start()].chars().next_back();
    let mut after = query[span.end()..].chars();
    !matches!(before, Some('-' | '/' | '\\' | '_' | '.'))
        && match after.next() {
            Some('-' | '/' | '\\' | '_') => false,
            Some('.') => !after.next().is_some_and(char::is_alphanumeric),
            _ => true,
        }
}

fn residual(query: &str, span: Match<'_>) -> String {
    let prefix = query[..span.start()].trim_end();
    let suffix = query[span.end()..].trim_start();
    if prefix.is_empty()
        || suffix.is_empty()
        || suffix.starts_with([',', '.', ';', ':', '!', '?', ')'])
    {
        format!("{prefix}{suffix}").trim().to_owned()
    } else {
        format!("{prefix} {suffix}").trim().to_owned()
    }
}

type Bounds = (NaiveDate, NaiveDate);

fn date(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    if (1..=9999).contains(&year) {
        NaiveDate::from_ymd_opt(year, month, day)
    } else {
        None
    }
}

fn year_bounds(year: i32) -> Option<Bounds> {
    Some((date(year, 1, 1)?, date(year + 1, 1, 1)?))
}

fn month_bounds(year: i32, month: u32) -> Option<Bounds> {
    let next = if month == 12 {
        date(year + 1, 1, 1)?
    } else {
        date(year, month + 1, 1)?
    };
    Some((date(year, month, 1)?, next))
}

fn day_bounds(start: NaiveDate) -> Option<Bounds> {
    let end = start.succ_opt()?;
    (start.year() >= 1 && end.year() <= 9999).then_some((start, end))
}

fn month(name: &str) -> Option<u32> {
    Some(match name {
        "janvier" => 1,
        "février" | "fevrier" => 2,
        "mars" => 3,
        "avril" => 4,
        "mai" => 5,
        "juin" => 6,
        "juillet" => 7,
        "août" | "aout" => 8,
        "septembre" => 9,
        "octobre" => 10,
        "novembre" => 11,
        "décembre" | "decembre" => 12,
        _ => return None,
    })
}

fn parse_date(value: &str) -> Option<Bounds> {
    if value.contains('-') || value.contains('/') {
        let format = if value.contains('/') {
            "%d/%m/%Y"
        } else {
            "%Y-%m-%d"
        };
        return day_bounds(NaiveDate::parse_from_str(value, format).ok()?);
    }

    let lowercase = value.to_lowercase();
    let parts: Vec<_> = lowercase.split_whitespace().collect();
    match parts.as_slice() {
        [year] => year_bounds(year.parse().ok()?),
        [name, year] => month_bounds(year.parse().ok()?, month(name)?),
        [day, name, year] => {
            let day = day.strip_suffix("er").unwrap_or(day).parse().ok()?;
            day_bounds(date(year.parse().ok()?, month(name)?, day)?)
        }
        _ => None,
    }
}

fn parse_match(capture: &Captures<'_>) -> Option<Bounds> {
    if let Some(first) = capture.name("first") {
        let from = capture["from"].to_lowercase();
        let to = capture["to"].to_lowercase();
        if !matches!(
            (from.as_str(), to.as_str()),
            ("entre", "et") | ("de" | "du", "à" | "a" | "au")
        ) {
            return None;
        }
        let (last_start, end) = parse_date(&capture["last"])?;
        let (start, _) = parse_date(first.as_str())
            .or_else(|| parse_date(&format!("{} {}", first.as_str(), last_start.year())))?;
        return (start < end).then_some((start, end));
    }

    if capture.name("year_start").is_some() {
        let start = date(capture["year_start"].parse().ok()?, 1, 1)?;
        let (_, end) = year_bounds(capture["year_end"].parse().ok()?)?;
        return (start < end).then_some((start, end));
    }

    if capture.name("season").is_some() {
        let year = capture["season_year"].parse::<i32>().ok()?;
        let (start, end, next_year) = match capture["season"].to_lowercase().as_str() {
            "printemps" => (3, 6, 0),
            "automne" => (9, 12, 0),
            "hiver" => (12, 3, 1),
            _ => (6, 9, 0),
        };
        return Some((date(year, start, 1)?, date(year + next_year, end, 1)?));
    }

    parse_date(&capture["point"])
}
