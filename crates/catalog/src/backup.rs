use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use rusqlite::MAIN_DB;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use source_access::{create_output, RootRegistry};

use crate::migrations::APPLICATION_ID;
use crate::{BackupDestination, CatalogReader, MigrationError, SCHEMA_VERSION};

const MAGIC: &[u8] = b"PhotoFinderBackup\0";
const VERSION: u32 = 1;
const DAY_SECONDS: u64 = 86_400;

#[derive(Debug)]
pub enum BackupError {
    InvalidArchive,
    InvalidSettings,
    UnsafeDestination,
    Database(MigrationError),
    Io(io::Error),
}

impl fmt::Display for BackupError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::InvalidArchive => "L’archive de sauvegarde est invalide.",
            Self::InvalidSettings => "Les réglages à sauvegarder sont invalides.",
            Self::UnsafeDestination => "La destination de sauvegarde n’est pas sûre.",
            Self::Database(_) => "La copie cohérente du catalogue a échoué.",
            Self::Io(_) => "La sauvegarde n’a pas pu être enregistrée.",
        })
    }
}

impl std::error::Error for BackupError {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    size: usize,
    sha256: String,
}

impl Entry {
    fn new(bytes: &[u8]) -> Self {
        Self {
            size: bytes.len(),
            sha256: format!("{:x}", Sha256::digest(bytes)),
        }
    }

    fn matches(&self, bytes: &[u8]) -> bool {
        self.size == bytes.len() && self.sha256 == format!("{:x}", Sha256::digest(bytes))
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BackupManifest {
    version: u32,
    pub created_at_unix_seconds: u64,
    pub catalog_schema: i32,
    catalog: Entry,
    settings: Entry,
}

/// Archive à deux membres fixes vérifiés avant de restituer les données.
pub struct BackupArchive<'a> {
    pub manifest: BackupManifest,
    pub catalog: &'a [u8],
    pub settings: &'a [u8],
}

impl<'a> BackupArchive<'a> {
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self, BackupError> {
        let body = bytes
            .strip_prefix(MAGIC)
            .ok_or(BackupError::InvalidArchive)?;
        let (size, body) = body
            .split_first_chunk::<4>()
            .ok_or(BackupError::InvalidArchive)?;
        let (manifest, body) = body
            .split_at_checked(u32::from_be_bytes(*size) as usize)
            .ok_or(BackupError::InvalidArchive)?;
        let manifest: BackupManifest =
            serde_json::from_slice(manifest).map_err(|_| BackupError::InvalidArchive)?;
        let (catalog, settings) = body
            .split_at_checked(manifest.catalog.size)
            .ok_or(BackupError::InvalidArchive)?;
        if manifest.version != VERSION
            || !manifest.catalog.matches(catalog)
            || !manifest.settings.matches(settings)
            || !catalog.starts_with(b"SQLite format 3\0")
            || catalog.get(18..20) != Some(&[1, 1])
            || catalog.get(60..64) != Some(&manifest.catalog_schema.to_be_bytes())
            || catalog.get(68..72) != Some(&APPLICATION_ID.to_be_bytes())
            || !valid_settings(settings)
        {
            return Err(BackupError::InvalidArchive);
        }
        Ok(Self {
            manifest,
            catalog,
            settings,
        })
    }
}

/// Décision de sauvegarde quotidienne, à appeler à l’ouverture puis périodiquement.
#[derive(Default)]
pub struct DailyBackup {
    last_success: Option<u64>,
}

impl DailyBackup {
    /// Retrouve l’archive valide la plus récente sous la racine applicative réservée.
    /// Les archives incomplètes ou corrompues sont ignorées. Une erreur de lecture
    /// ou un fichier dépassant le budget empêche de conclure sur l’état sauvegardé.
    pub fn discover(
        registry: &RootRegistry,
        directory: &Path,
        max_archive_bytes: usize,
    ) -> Result<Self, BackupError> {
        let mut last_success = None;
        registry
            .visit_application_files(directory, "pfb", |reader, size| {
                let size = usize::try_from(size)
                    .ok()
                    .filter(|&size| size <= max_archive_bytes)
                    .ok_or(io::ErrorKind::FileTooLarge)?;
                let mut bytes = Vec::new();
                bytes.try_reserve_exact(size).map_err(io::Error::other)?;
                bytes.resize(size, 0);
                reader.read_exact(&mut bytes)?;
                if let Ok(archive) = BackupArchive::from_bytes(&bytes) {
                    last_success = last_success.max(Some(archive.manifest.created_at_unix_seconds));
                }
                Ok(())
            })
            .map_err(BackupError::Io)?;
        Ok(Self { last_success })
    }

    /// Reconstruit l’état à partir d’une archive préalablement vérifiée.
    pub fn from_latest(archive: &BackupArchive<'_>) -> Self {
        Self {
            last_success: Some(archive.manifest.created_at_unix_seconds),
        }
    }

    /// Utilise le jour UTC. Une tentative échouée peut être relancée sous un autre nom.
    pub fn save_if_due(
        &mut self,
        now_unix_seconds: u64,
        reader: &CatalogReader,
        settings: &[u8],
        destination: BackupDestination<'_, '_>,
    ) -> Result<Option<BackupManifest>, BackupError> {
        if self
            .last_success
            .is_some_and(|last| last / DAY_SECONDS >= now_unix_seconds / DAY_SECONDS)
        {
            return Ok(None);
        }
        if !valid_settings(settings) {
            return Err(BackupError::InvalidSettings);
        }
        let snapshot = reader.backup_connection().map_err(BackupError::Database)?;
        let mut catalog = snapshot
            .serialize(MAIN_DB)
            .map_err(|error| BackupError::Database(error.into()))?
            .to_vec();
        // SQLite's deserializer requires rollback-mode header flags. The backup
        // API has already copied the committed WAL pages into this standalone image.
        catalog
            .get_mut(18..20)
            .ok_or(BackupError::InvalidArchive)?
            .copy_from_slice(&[1, 1]);
        let manifest = BackupManifest {
            version: VERSION,
            created_at_unix_seconds: now_unix_seconds,
            catalog_schema: SCHEMA_VERSION,
            catalog: Entry::new(&catalog),
            settings: Entry::new(settings),
        };
        let encoded = serde_json::to_vec(&manifest).map_err(|_| BackupError::InvalidArchive)?;
        let encoded_size = u32::try_from(encoded.len()).map_err(|_| BackupError::InvalidArchive)?;
        let mut output = create_output(destination.root, destination.name)
            .map_err(|_| BackupError::UnsafeDestination)?;
        output
            .write_all(MAGIC)
            .and_then(|_| output.write_all(&encoded_size.to_be_bytes()))
            .and_then(|_| output.write_all(&encoded))
            .and_then(|_| output.write_all(&catalog))
            .and_then(|_| output.write_all(settings))
            .and_then(|_| output.sync_all())
            .map_err(BackupError::Io)?;
        self.last_success = Some(now_unix_seconds);
        Ok(Some(manifest))
    }
}

fn valid_settings(bytes: &[u8]) -> bool {
    matches!(
        serde_json::from_slice(bytes),
        Ok(serde_json::Value::Object(_))
    )
}
