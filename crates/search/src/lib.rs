//! Interprétation locale des critères de recherche.

mod dates;
mod names;
mod people;
mod places;

pub use dates::{parse_french_dates, DateFilter, DateSearch};
pub use people::{
    parse_french_people, PersonCandidate, PersonNames, PersonSearch, PersonSuggestion,
};
pub use places::{parse_french_places, PlaceCandidate, PlaceNames, PlaceSearch, PlaceSuggestion};
