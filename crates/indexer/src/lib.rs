//! Sélection et identification des fichiers candidats à l’indexation.

pub mod decode;
mod fingerprint;
mod formats;
pub mod metadata;
pub mod phash;
mod selection;

pub use fingerprint::{fingerprint_original, ExactFingerprint};
pub use formats::PhotoFormat;
pub use selection::{select_photos, PhotoSelection, SelectionEntry, SelectionIssue};
mod reconcile;
mod resume;
pub use reconcile::{reconcile_source, ScanReport};
pub use resume::{process_in_batches, ResumePoint};
