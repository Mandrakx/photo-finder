use serde::{de::DeserializeOwned, Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::error::PublicError;

const VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u32,
    pub id: String,
    params: Map<String, Value>,
}

impl Request {
    pub fn decode<T: DeserializeOwned>(self) -> Result<T, PublicError> {
        require_version(self.version)?;
        if !is_token(&self.id, 64) {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        serde_json::from_value(Value::Object(self.params))
            .map_err(|_| PublicError::from_code("INVALID_REQUEST"))
    }

    pub fn job_id(self) -> Result<String, PublicError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Params {
            job_id: String,
        }
        let params: Params = self.decode()?;
        if !is_token(&params.job_id, 64) {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        Ok(params.job_id)
    }

    pub fn search(self) -> Result<SearchParams, PublicError> {
        let query = self.decode::<SearchParams>()?;
        if !query.valid() {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        Ok(query)
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum SearchParams {
    Text(TextSearch),
    Edited(EditedSearch),
}

impl SearchParams {
    fn valid(&self) -> bool {
        let (limit, cursor) = match self {
            Self::Text(search) => (search.limit, &search.cursor),
            Self::Edited(search) => {
                if !search.filters.valid() {
                    return false;
                }
                (search.limit, &search.cursor)
            }
        };
        (1..=100).contains(&limit) && cursor.as_ref().is_none_or(|value| is_token(value, 2048))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextSearch {
    pub query: String,
    pub limit: u8,
    pub cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditedSearch {
    pub filters: Filters,
    pub visual_text: String,
    pub limit: u8,
    pub cursor: Option<String>,
}

#[derive(Debug, Default, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Filters {
    pub person_ids: Vec<String>,
    pub place_id: Option<String>,
    pub dates: Option<Dates>,
    pub objects: Vec<String>,
}

impl Filters {
    fn valid(&self) -> bool {
        self.person_ids.iter().all(|id| is_token(id, 64))
            && self.place_id.as_ref().is_none_or(|id| is_token(id, 64))
            && self.dates.as_ref().is_none_or(|dates| {
                is_date(&dates.start) && is_date(&dates.end) && dates.start < dates.end
            })
    }
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dates {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchResponse {
    pub version: u32,
    pub id: String,
    pub result: SearchPage,
}

impl SearchResponse {
    pub fn decode(value: Value, expected_id: &str) -> Result<SearchPage, PublicError> {
        let response = serde_json::from_value::<Self>(value)
            .map_err(|_| PublicError::from_code("INVALID_REQUEST"))?;
        require_version(response.version)?;
        let page = response.result;
        if response.id != expected_id
            || !is_token(&response.id, 64)
            || !page.filters.valid()
            || !page
                .items
                .iter()
                .all(|item| is_photo_id(&item.photo_id) && is_token(&item.thumbnail_ref, 64))
            || !page.suggestions.iter().all(|suggestion| {
                suggestion
                    .candidates
                    .iter()
                    .all(|candidate| is_token(&candidate.id, 64))
            })
            || !page
                .next_cursor
                .as_ref()
                .is_none_or(|cursor| is_token(cursor, 2048))
        {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        Ok(page)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchPage {
    pub visual_text: String,
    pub filters: Filters,
    pub suggestions: Vec<Suggestion>,
    pub items: Vec<SearchItem>,
    #[serde(deserialize_with = "required_nullable_cursor")]
    pub next_cursor: Option<String>,
}

fn required_nullable_cursor<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchItem {
    pub photo_id: String,
    pub thumbnail_ref: String,
    pub availability: Availability,
    pub score: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    SourceOffline,
    Missing,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    pub kind: SuggestionKind,
    pub label: String,
    pub candidates: Vec<Candidate>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionKind {
    Person,
    Place,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub id: String,
    pub label: String,
}

fn require_version(version: u32) -> Result<(), PublicError> {
    if version != VERSION {
        return Err(PublicError::from_code("VERSION_MISMATCH"));
    }
    Ok(())
}

pub fn is_photo_id(value: &str) -> bool {
    is_token(value, 64)
}

fn is_token(value: &str, max_length: usize) -> bool {
    !value.is_empty()
        && value.len() <= max_length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn is_date(value: &str) -> bool {
    value.len() == 10
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 4 | 7) {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
}
