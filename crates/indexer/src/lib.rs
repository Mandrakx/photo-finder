//! Sélection des fichiers candidats à l’indexation.

mod formats;
mod selection;

pub use formats::PhotoFormat;
pub use selection::{select_photos, PhotoSelection, SelectionEntry, SelectionIssue};
