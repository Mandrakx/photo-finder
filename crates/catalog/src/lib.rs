//! Catalogue SQLite local de Photo Finder.

mod albums;
mod annotations;
mod backup;
mod batch;
mod connections;
mod derived;
mod exclusions;
mod export;
mod face_embeddings;
mod gallery;
pub mod indexing;
mod jobs;
mod keywords;
mod migrations;
mod preferences;
mod region_notes;
mod repository;
mod sources;
mod statements;
#[cfg(test)]
mod test_support;

pub use albums::Album;
pub use annotations::{AnnotationEditError, TextEdit, TextEdits};
pub use backup::{BackupArchive, BackupError, BackupManifest, DailyBackup};
pub use batch::{BatchEdits, SelectionEdit};
pub use connections::{CatalogConnectionError, CatalogReader, CatalogWriter};
pub use derived::{DerivedDatabase, DerivedDatabaseError, DerivedRows, RebuildOutcome};
pub use export::{AnnotationExport, AnnotationExportError, AnnotationFormat};
pub use face_embeddings::{
    FaceGroupMember, FaceGroupMember as UnknownFacePortrait, FaceReviewItem, PendingFaceRegion,
    PendingFaceRegion as PendingSfaceRegion, UnknownFaceGrouping, ARCFACE_ALIGNMENT, GENERATION as SFACE_GENERATION,
};
pub use gallery::{GalleryOriginal, GalleryPage, GalleryPhoto, GalleryPhotoDetails};
pub use jobs::{
    arcface_match_configuration, JobCheckpoint, JobSpec, JobStage, JobState, StoredJob,
};
pub use keywords::{KeywordEdit, KeywordListEdit, PhotoKeywords};
pub use migrations::{
    migrate_profile_catalog, migrate_snapshot, BackupDestination, MigrationError, SCHEMA_VERSION,
};
pub use preferences::{PhotoPreferences, PreferenceEdits, PreferenceFilter, RatingEdit};
pub use region_notes::RegionNote;
pub use repository::{
    Analysis, CatalogChange, CatalogFace, ConfirmedPerson, Correction, FaceBounds, FacePortrait,
    FileLocation, FileMetadata, ManualFace, PersonMergePreview, PersonOption, PhotoDetails,
    PhotoEntry, PhotoPage, PrimaryFaceAnalysis, PriorConfirmedFace, PriorFaceMask, SourceKind,
};
pub use sources::SourceRegistrationError;
