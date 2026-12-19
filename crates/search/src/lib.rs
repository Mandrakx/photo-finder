//! Interprétation locale des critères et classement sémantique.

mod dates;
mod names;
mod people;
mod places;
mod semantic;

pub use dates::{parse_french_dates, DateFilter, DateSearch};
pub use people::{
    parse_french_people, PersonCandidate, PersonNames, PersonSearch, PersonSuggestion,
};
pub use places::{parse_french_places, PlaceCandidate, PlaceNames, PlaceSearch, PlaceSuggestion};
pub use semantic::{ExactImageMatrix, SemanticHit, VectorError, VectorGeneration};
