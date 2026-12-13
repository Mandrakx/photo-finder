//! Interprétation locale des critères de recherche.

mod dates;
mod people;

pub use dates::{parse_french_dates, DateFilter, DateSearch};
pub use people::{
    parse_french_people, PersonCandidate, PersonNames, PersonSearch, PersonSuggestion,
};
