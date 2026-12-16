//! Sélection et identification des fichiers candidats à l’indexation.

mod fingerprint;
mod formats;
pub mod metadata;
mod selection;

pub use fingerprint::{fingerprint_original, ExactFingerprint};
pub use formats::PhotoFormat;
pub use selection::{select_photos, PhotoSelection, SelectionEntry, SelectionIssue};
