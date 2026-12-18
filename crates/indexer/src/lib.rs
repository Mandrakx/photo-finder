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
mod scope;
pub use reconcile::{reconcile_scoped_source, reconcile_source, ScanReport};
pub use resume::{process_in_batches, ResumePoint};
pub use scope::FolderScope;
