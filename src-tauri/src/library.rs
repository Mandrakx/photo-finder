//! Accès au catalogue local, protégé par les identités des racines et fichiers.
mod background_jobs;
mod image_analysis;
pub(crate) mod profile_schedule;
pub use profile_schedule::{
    FaceScheduleWait, FaceWaitCondition, LowUsageSettings, ScheduleSettings, ScheduleWindow,
};
mod thumbnail_cache;
use catalog_storage::{CatalogStorage, LogicalFile};
use photo_finder_catalog::{
    migrate_profile_catalog, migrate_snapshot, AnnotationEditError, BackupDestination,
    CatalogReader, CatalogWriter, GalleryOriginal, GalleryPhotoDetails, KeywordEdit,
    SourceRegistrationError, TextEdit, TextEdits,
};
use photo_finder_indexer::{
    decode::{render_opened_original, DecodeError, DisplaySize},
    metadata::ExtractedMetadata,
    reconcile_scoped_source, ExactFingerprint, FolderScope, PhotoFormat, ScanReport,
};
use source_access::{
    open_catalog_original, verify_catalog_root, CatalogFile, CatalogFiles, RootRegistry, SourceRef,
};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
pub use thumbnail_cache::CacheStats;

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FacePersonChoice {
    Existing {
        person_id: String,
    },
    Create {
        display_name: String,
    },
    Split {
        previous_person_id: String,
        display_name: String,
    },
    Reassign {
        previous_person_id: String,
        person_id: String,
    },
}

struct Backing(CatalogFile);

impl Read for Backing {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}
impl Write for Backing {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
impl Seek for Backing {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}
impl LogicalFile for Backing {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        self.0.set_len(len)
    }
    fn sync_all(&mut self) -> io::Result<()> {
        self.0.sync_all()
    }
}

fn storage(files: CatalogFiles) -> io::Result<CatalogStorage> {
    CatalogStorage::new(catalog_storage::CatalogFiles {
        database: Box::new(Backing(files.database)),
        wal: Box::new(Backing(files.wal)),
        journal: Box::new(Backing(files.journal)),
    })
    .map_err(io::Error::other)
}

fn reader(storage: &CatalogStorage) -> io::Result<CatalogReader> {
    CatalogReader::configure(storage.open_reader().map_err(io::Error::other)?)
        .map_err(io::Error::other)
}

fn denied(_: source_access::UnsafeDestination) -> io::Error {
    io::ErrorKind::PermissionDenied.into()
}

fn source_error(error: SourceRegistrationError) -> io::Error {
    let kind = match error {
        SourceRegistrationError::UnsafeDestination => io::ErrorKind::PermissionDenied,
        SourceRegistrationError::InvalidSourceId => io::ErrorKind::InvalidInput,
        SourceRegistrationError::Sqlite(_) => io::ErrorKind::Other,
    };
    io::Error::new(kind, error)
}

pub fn local_app_data_dir() -> io::Result<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    // The shell allocates a terminated wide string which the caller must free.
    unsafe {
        let value = SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None)
            .map_err(io::Error::other)?;
        let path = PathBuf::from(OsString::from_wide(value.as_wide()));
        CoTaskMemFree(Some(value.0.cast()));
        Ok(path)
    }
}

/// Windows creates per-run LPAC worker profiles beneath this known folder.
pub fn worker_profile_parent() -> io::Result<PathBuf> {
    Ok(local_app_data_dir()?.join("Packages"))
}

fn prune_migration_backups(registry: &RootRegistry, profile: &Path) -> io::Result<()> {
    let root = registry.application_root(profile).map_err(denied)?;
    let mut backups = Vec::new();
    for entry in std::fs::read_dir(profile)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|name| {
            name.strip_prefix("catalog-before-migration-")?
                .strip_suffix(".sqlite3")
        }) else {
            continue;
        };
        if uuid::Uuid::parse_str(id).is_err() || !entry.file_type()?.is_file() {
            continue;
        }
        let metadata = entry.metadata()?;
        backups.push((metadata.modified()?, name));
    }
    backups.sort_unstable();
    for (_, name) in backups.iter().rev().skip(2) {
        // Un fichier occupé sera traité lors d’une prochaine ouverture.
        let _ = root.remove_file(name);
    }
    Ok(())
}

type JobPublisher = Box<dyn Fn(&photo_finder_catalog::StoredJob) + Send + Sync>;

pub struct Library {
    publish_job: JobPublisher,
    profile: PathBuf,
    worker_profiles: PathBuf,
    storage: CatalogStorage,
    registry: Mutex<RootRegistry>,
    import_scan: Mutex<()>,
    unknown_grouping: Mutex<Option<photo_finder_catalog::UnknownFaceGrouping>>,
    image_decoder: Mutex<()>,
    image_analysis: Mutex<crate::worker::scheduler::RestSampler>,
    face_policy: Mutex<Option<crate::background_policy::BackgroundPolicy>>,
    background_consumer: Mutex<()>,
    dispatched_wait: Mutex<Option<background_jobs::DispatchedWait>>,
    open_photo: Mutex<Option<String>>,
    face_import_wake: Option<crate::worker::scheduler::BackgroundWake>,
    cache: thumbnail_cache::Cache,
    cache_error: std::sync::atomic::AtomicBool,
    prefetch: Mutex<()>,
}

impl Library {
    pub fn open(profile: &Path) -> io::Result<Self> {
        Self::open_with_worker_profiles(profile, worker_profile_parent()?)
    }

    pub fn open_for_gallery(
        profile: &Path,
        wake: crate::worker::scheduler::BackgroundWake,
        publish: impl Fn(&photo_finder_catalog::StoredJob) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let mut library = Self::open(profile)?;
        library.face_import_wake = Some(wake);
        library.publish_job = Box::new(publish);
        Ok(library)
    }

    fn open_with_worker_profiles(profile: &Path, worker_profiles: PathBuf) -> io::Result<Self> {
        let empty = RootRegistry::new(&[], &[]).map_err(denied)?;
        empty
            .ensure_application_directory(profile)
            .map_err(denied)?;
        let reserved = [profile, worker_profiles.as_path()];
        let registry = RootRegistry::new(&reserved, &[]).map_err(denied)?;
        let mut initial = migrate_snapshot(None, None).map_err(io::Error::other)?;
        // SQLite format 3: bytes 18 and 19 select WAL for writes and reads.
        // Publish the clean, fully checkpointed image already in WAL mode so a
        // crash immediately after marker publication still permits read-only restore.
        initial[18..20].copy_from_slice(&[2, 2]);
        let (files, restored) = CatalogFiles::bootstrap(registry, profile, &initial, |files| {
            let storage = storage(files)?;
            CatalogReader::restore_profile_sources(
                storage.open_reader().map_err(io::Error::other)?,
                &reserved,
            )
        })?;
        let storage = storage(files)?;
        {
            let root = restored.writable_root(profile).map_err(denied)?;
            let name = format!("catalog-before-migration-{}.sqlite3", uuid::Uuid::new_v4());
            let mut connection = storage.open_writer().map_err(io::Error::other)?;
            migrate_profile_catalog(
                &mut connection,
                BackupDestination {
                    root: &root,
                    name: &name,
                },
            )
            .map_err(io::Error::other)?;
        }
        let _ = prune_migration_backups(&restored, profile);
        let library = Self {
            profile: profile.to_owned(),
            worker_profiles,
            storage,
            registry: Mutex::new(restored),
            import_scan: Mutex::new(()),
            unknown_grouping: Mutex::default(),
            image_decoder: Mutex::new(()),
            image_analysis: Mutex::default(),
            face_policy: Mutex::default(),
            background_consumer: Mutex::new(()),
            dispatched_wait: Mutex::default(),
            open_photo: Mutex::new(None),
            face_import_wake: None,
            publish_job: Box::new(|_| {}),
            cache: Default::default(),
            cache_error: Default::default(),
            prefetch: Mutex::new(()),
        };
        library.recover_background_jobs()?;
        Ok(library)
    }

    /// Taille des fichiers SQLite du catalogue, journal et WAL inclus.
    pub fn catalog_bytes(&self) -> io::Result<u64> {
        self.storage.disk_bytes()
    }

    pub fn reader(&self) -> io::Result<CatalogReader> {
        reader(&self.storage)
    }

    pub fn edit_personal_tag(
        &self,
        photo_id: &str,
        expected_revision: i64,
        tag: &str,
        add: bool,
    ) -> io::Result<GalleryPhotoDetails> {
        let edit = if add {
            KeywordEdit::Add(tag)
        } else {
            KeywordEdit::Remove(tag)
        };
        self.edit_annotation(photo_id, |writer| {
            writer.edit_photo_keyword(photo_id, expected_revision, edit)
        })
    }

    pub fn set_personal_text(
        &self,
        photo_id: &str,
        expected_revision: i64,
        text: &str,
    ) -> io::Result<GalleryPhotoDetails> {
        let description = if text.is_empty() {
            TextEdit::Reset
        } else {
            TextEdit::Set(text)
        };
        self.edit_annotation(photo_id, |writer| {
            writer.edit_photo_text(
                photo_id,
                expected_revision,
                TextEdits {
                    title: TextEdit::Keep,
                    description,
                },
            )
        })
    }

    fn edit_annotation(
        &self,
        photo_id: &str,
        edit: impl FnOnce(&mut CatalogWriter) -> Result<i64, AnnotationEditError>,
    ) -> io::Result<GalleryPhotoDetails> {
        // Pin the verified application destination and registered sources
        // through the final WAL checkpoint.
        let registry = self
            .registry
            .lock()
            .map_err(|_| io::Error::other("Catalogue indisponible."))?;
        let _destination = registry.application_root(&self.profile).map_err(denied)?;
        let mut reader = self.reader()?;
        if reader
            .gallery_photo(photo_id)
            .map_err(io::Error::other)?
            .is_none()
        {
            return Err(io::ErrorKind::NotFound.into());
        }
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(io::Error::other)?)
                .map_err(io::Error::other)?;
        edit(&mut writer).map_err(|error| {
            let kind = match error {
                AnnotationEditError::RevisionConflict { .. } => io::ErrorKind::WouldBlock,
                AnnotationEditError::UnknownPhoto => io::ErrorKind::NotFound,
                AnnotationEditError::InvalidKeyword => io::ErrorKind::InvalidInput,
                _ => io::ErrorKind::Other,
            };
            io::Error::new(kind, error)
        })?;
        reader
            .gallery_photo_details(photo_id)
            .map_err(io::Error::other)?
            .ok_or(io::ErrorKind::NotFound.into())
    }

    pub fn thumbnail(&self, photo_id: &str) -> io::Result<Vec<u8>> {
        self.render(photo_id, DisplaySize::Thumbnail)
    }

    pub fn preview(&self, photo_id: &str) -> io::Result<Vec<u8>> {
        self.render(photo_id, DisplaySize::Preview)
    }

    /// Décode un seul original à la fois, sans bloquer les imports ou les recherches.
    fn render(&self, photo_id: &str, size: DisplaySize) -> io::Result<Vec<u8>> {
        let location = self
            .reader()?
            .gallery_original(photo_id)
            .map_err(io::Error::other)?
            .ok_or(io::ErrorKind::NotFound)?;
        self.render_snapshot(&location, size)
    }

    fn render_snapshot(
        &self,
        location: &GalleryOriginal,
        size: DisplaySize,
    ) -> io::Result<Vec<u8>> {
        let fingerprint = ExactFingerprint {
            byte_size: location.byte_size,
            blake3: location.blake3,
        };
        let thumbnail = matches!(size, DisplaySize::Thumbnail);
        // Une miniature valide est indépendante de la disponibilité de l'original.
        if thumbnail {
            if let Some(data) = self.cached_thumbnail(&fingerprint) {
                return Ok(data);
            }
        }
        let _decoder = self
            .image_decoder
            .lock()
            .map_err(|_| io::Error::other("Image indisponible."))?;
        // Deux demandes concurrentes du même contenu ne le décodent qu'une fois.
        if thumbnail {
            if let Some(data) = self.cached_thumbnail(&fingerprint) {
                return Ok(data);
            }
        }
        let relative = Path::new(&location.file.relative_path);
        let reserved = [self.profile.as_path(), self.worker_profiles.as_path()];
        let root = Path::new(&location.root);
        let mut registry = RootRegistry::new(&reserved, &[]);
        let registry = registry
            .as_mut()
            .map_err(|_| io::ErrorKind::PermissionDenied);
        let format = PhotoFormat::from_path(relative).ok_or(io::ErrorKind::Unsupported);
        let (original, metadata) = open_catalog_original(
            root,
            relative,
            || {
                format?;
                verify_catalog_root(registry?, root, &location.root_identity)
            },
            |_| io::Error::other(DecodeError::Read),
        )?;
        let jpeg = render_opened_original(original, metadata.len(), format?, fingerprint, size)
            .map_err(io::Error::other)?;
        if thumbnail {
            // Le rendu en mémoire reste disponible si le cache ne peut pas écrire.
            let failed = self.store_thumbnail(&fingerprint, &jpeg).is_err();
            self.cache_error
                .store(failed, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(jpeg)
    }

    pub fn import(&self, id: &str, path: &Path, identity: &[u8]) -> io::Result<ScanReport> {
        self.import_observed(id, path, identity, None, |_| {})
    }

    pub fn import_observed(
        &self,
        id: &str,
        path: &Path,
        identity: &[u8],
        scope: Option<&FolderScope>,
        observe: impl FnMut(&ScanReport),
    ) -> io::Result<ScanReport> {
        self.import_with_scope(
            id,
            path,
            identity,
            scope,
            |source, size, modified| {
                crate::worker::extract_metadata(source, size, modified)
                    .map_err(|_| io::Error::other("Échec de l’extraction des métadonnées."))
            },
            observe,
        )
    }

    #[cfg(test)]
    fn import_with(
        &self,
        id: &str,
        path: &Path,
        identity: &[u8],
        extract: impl FnMut(&SourceRef, u64, SystemTime) -> io::Result<ExtractedMetadata>,
    ) -> io::Result<ScanReport> {
        self.import_with_scope(id, path, identity, None, extract, |_| {})
    }

    fn import_with_scope(
        &self,
        id: &str,
        path: &Path,
        identity: &[u8],
        scope: Option<&FolderScope>,
        extract: impl FnMut(&SourceRef, u64, SystemTime) -> io::Result<ExtractedMetadata>,
        observe: impl FnMut(&ScanReport),
    ) -> io::Result<ScanReport> {
        // Serialize import scans so their reconciliation snapshots cannot overlap.
        let scan = self
            .import_scan
            .lock()
            .map_err(|_| io::Error::other("Import indisponible."))?;
        let mut reader = self.reader()?;
        let reserved = [self.profile.as_path(), self.worker_profiles.as_path()];
        let existing = reader
            .load_source_registry(&reserved)
            .map_err(source_error)?;
        let _previous_pins = existing.application_root(&self.profile).map_err(denied)?;
        let mut selected = RootRegistry::new(&reserved, &[]).map_err(denied)?;
        let selection = selected.prepare_local_source(path).map_err(denied)?;
        if selection.catalog_key() != identity {
            return Err(io::ErrorKind::PermissionDenied.into());
        }

        // Both existing and selected roots stay pinned through writer shutdown,
        // including WAL checkpointing.
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(io::Error::other)?)
                .map_err(io::Error::other)?;
        let effective = {
            let mut registry = self
                .registry
                .lock()
                .map_err(|_| io::Error::other("Import indisponible."))?;
            writer
                .register_local_source(&mut registry, id, path)
                .map_err(source_error)?
        };
        let registry = reader
            .load_source_registry(&reserved)
            .map_err(source_error)?;
        let registered: String = reader
            .snapshot(|tx| {
                tx.query_row(
                    "SELECT root_path FROM sources WHERE source_id=?1",
                    [&effective],
                    |row| row.get(0),
                )
            })
            .map_err(io::Error::other)?;
        let report = reconcile_scoped_source(
            &registry,
            &effective,
            Path::new(&registered),
            &mut reader,
            &mut writer,
            scope,
            extract,
            |_| true,
            observe,
        );
        drop(writer);
        drop(scan);
        // Earlier batches can be durable even when the last batch failed.
        if let Some(wake) = &self.face_import_wake {
            // The import outcome wins: the backfill enqueues missed face jobs at the next opening.
            let _ = self.enqueue_source_face_jobs(&effective, wake);
        }
        report
    }
}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
