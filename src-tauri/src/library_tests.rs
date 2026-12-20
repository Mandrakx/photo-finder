use super::*;
use photo_finder_indexer::metadata::normalize_exiftool;
use source_access::create_output;
use std::fs;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub(super) struct Fixture {
    base: PathBuf,
    pub(super) profile: PathBuf,
    pub(super) source: PathBuf,
    pub(super) identity: Vec<u8>,
}

impl Fixture {
    pub(super) fn new() -> Self {
        Self::with_image(&[255, 216, 255, 224, 1])
    }

    pub(super) fn with_image(bytes: &[u8]) -> Self {
        let base =
            std::env::temp_dir().join(format!("photo-finder-int014-{}", uuid::Uuid::new_v4()));
        Self::with_image_at(base, bytes)
    }

    fn with_image_at(base: PathBuf, bytes: &[u8]) -> Self {
        let mut registry = RootRegistry::new(&[], &[]).unwrap();
        registry.ensure_application_directory(&base).unwrap();
        let profile = base.join("profile");
        let source = base.join("copies");
        registry.ensure_application_directory(&source).unwrap();
        {
            let root = registry.writable_root(&source).unwrap();
            let mut file = create_output(&root, "fixture.jpg").unwrap();
            file.write_all(bytes).unwrap();
            file.sync_all().unwrap();
        }
        let identity = registry
            .prepare_local_source(&source)
            .unwrap()
            .catalog_key();
        Self {
            base,
            profile,
            source,
            identity,
        }
    }
}

pub(super) fn extract(_: &SourceRef, _: u64, _: SystemTime) -> io::Result<ExtractedMetadata> {
    Ok(normalize_exiftool(br#"[{"IPTC:Keywords":["fixture"]}]"#, None).unwrap())
}

fn count(reader: &mut CatalogReader, table: &str) -> usize {
    reader
        .snapshot(|tx| tx.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)))
        .unwrap()
}

#[test]
fn keeps_two_latest_migration_backups_in_profile() {
    let f = Fixture::new();
    drop(Library::open(&f.profile).unwrap());
    let backups: Vec<_> = (0..3)
        .map(|index| {
            let path = f.profile.join(format!(
                "catalog-before-migration-{}.sqlite3",
                uuid::Uuid::new_v4()
            ));
            let file = fs::File::create(&path).unwrap();
            file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + index))
                .unwrap();
            path
        })
        .collect();
    let unrelated = f
        .profile
        .join("catalog-before-migration-not-a-backup.sqlite3");
    fs::write(&unrelated, b"preserve").unwrap();
    let before = source_manifest(&f.source);

    drop(Library::open(&f.profile).unwrap());

    assert!(!backups[0].exists());
    assert!(backups[1..].iter().all(|path| path.is_file()));
    assert_eq!(fs::read(unrelated).unwrap(), b"preserve");
    assert_eq!(source_manifest(&f.source), before);
}

#[test]
fn upgrades_v11_profile_once_and_preserves_person_links() {
    let f = Fixture::new();
    let original = f.source.join("fixture.jpg");
    let manifest = || {
        let metadata = fs::metadata(&original).unwrap();
        (
            fs::read_dir(&f.source).unwrap().count(),
            metadata.len(),
            metadata.modified().unwrap(),
            fs::read(&original).unwrap(),
        )
    };
    let before = manifest();
    {
        let library = Library::open(&f.profile).unwrap();
        library
            .import_with("one", &f.source, &f.identity, extract)
            .unwrap();
        let db = library.storage.open_writer().unwrap();
        // ALTER TABLE reparses the gallery views, which use catalog_keyword_key
        // registered on the configured catalogue connection.
        library
            .write_background_jobs(|writer| {
                writer.write(|tx| {
                    tx.execute_batch(
                        "DROP INDEX queued_scheduled_run_now;
                         ALTER TABLE background_jobs DROP COLUMN run_now_sequence;",
                    )
                })
            })
            .unwrap();
        // Restore the v11 schema in this isolated profile.
        let version: i32 = db
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, photo_finder_catalog::SCHEMA_VERSION);
        db.execute_batch(
            "BEGIN;
            DROP VIEW visible_face_regions;
            DROP TABLE hidden_face_regions;
            DROP TABLE face_match_scores;
            DROP TABLE unknown_face_group_result;
            DROP TABLE unknown_group_progress;
            DROP TABLE face_separations;
            DROP VIEW current_face_regions;
            DROP TABLE arcface_embeddings;
            DROP TABLE face_embeddings;
            DROP TABLE rejected_face_people;
            DROP TABLE confirmed_face_people;
            DROP TABLE face_regions;
            DROP TABLE legacy_photo_people;
            INSERT INTO people VALUES ('one','Camille'),('two','Camille');
            INSERT INTO photo_people SELECT photo_id,person_id FROM photos CROSS JOIN people;
            PRAGMA user_version=11;
            COMMIT;",
        )
        .unwrap();
    }
    let links = "SELECT group_concat(person_id, ',') FROM
        (SELECT person_id FROM photo_people ORDER BY person_id)";
    let mut first_backup = None;
    for _ in 0..2 {
        let library = Library::open(&f.profile).unwrap();
        let mut reader = library.reader().unwrap();
        assert_eq!(count(&mut reader, "sources"), 1);
        assert_eq!(count(&mut reader, "legacy_photo_people"), 2);
        let ids: String = reader
            .snapshot(|tx| tx.query_row(links, [], |r| r.get(0)))
            .unwrap();
        assert_eq!(ids, "one,two");
        let backups: Vec<_> = fs::read_dir(&f.profile)
            .unwrap()
            .map(Result::unwrap)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("catalog-before-migration-")
            })
            .map(|entry| entry.path())
            .collect();
        assert_eq!(backups.len(), 1);
        let bytes = fs::read(&backups[0]).unwrap();
        let backup = rusqlite::Connection::open_with_flags(
            &backups[0],
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let version: i32 = backup
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, 11);
        assert_eq!(
            backup
                .query_row(links, [], |r| r.get::<_, String>(0))
                .unwrap(),
            "one,two"
        );
        let state = (backups[0].clone(), bytes);
        if let Some(first) = &first_backup {
            assert_eq!(first, &state);
        }
        first_backup = Some(state);
    }
    assert_eq!(manifest(), before);
}

#[test]
fn restores_identity_reuses_alias_and_preserves_original() {
    let f = Fixture::new();
    let original = f.source.join("fixture.jpg");
    let bytes = fs::read(&original).unwrap();
    let before = fs::metadata(&original).unwrap();
    let library = Library::open(&f.profile).unwrap();
    assert!(Library::open(&f.profile).is_err());
    let mut reader = library.reader().unwrap();
    assert_eq!(
        library
            .import("rejected", &f.source, &[0])
            .unwrap_err()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(count(&mut reader, "sources"), 0);
    assert_eq!(
        library
            .import_with("one", &f.source, &f.identity, extract)
            .unwrap()
            .created,
        1
    );
    let photo = reader
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    drop(library);
    assert_eq!(count(&mut reader, "files"), 1);
    assert!(
        Library::open(&f.profile).is_err(),
        "a live reader keeps ownership"
    );
    drop(reader);

    let library = Library::open(&f.profile).unwrap();
    let alias = f.base.join("COPIES");
    let again = library
        .import_with("another-id", &alias, &f.identity, |_, _, _| {
            panic!("unnecessary extraction")
        })
        .unwrap();
    assert_eq!((again.unchanged, again.created, again.issues), (1, 0, 0));
    let mut reader = library.reader().unwrap();
    assert_eq!(count(&mut reader, "sources"), 1);
    assert_eq!(
        reader
            .indexed_files("one", f.source.to_str().unwrap())
            .unwrap()[0]
            .file
            .photo_id,
        photo
    );
    let after = fs::metadata(&original).unwrap();
    assert_eq!(fs::read(original).unwrap(), bytes);
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(fs::read_dir(f.source).unwrap().count(), 1);
}

#[test]
fn personal_tags_update_both_searches_and_preserve_imported_keywords() {
    let f = Fixture::new();
    let original = f.source.join("fixture.jpg");
    let bytes = fs::read(&original).unwrap();
    let before = fs::metadata(&original).unwrap();
    let library = Library::open(&f.profile).unwrap();
    library
        .import_with("one", &f.source, &f.identity, |_, _, _| {
            Ok(normalize_exiftool(r#"[{"IPTC:Keywords":["Été"]}]"#.as_bytes(), None).unwrap())
        })
        .unwrap();
    let mut reader = library.reader().unwrap();
    let size = std::num::NonZeroU16::new(10).unwrap();
    let id = reader
        .search_gallery("", Some("Été"), None, size)
        .unwrap()
        .entries
        .remove(0)
        .photo_id;
    let initial = reader.gallery_photo_details(&id).unwrap().unwrap();
    assert_eq!(initial.imported_keywords, ["Été"]);
    assert!(initial.personal_keywords.is_empty());
    let added = library
        .edit_personal_tag(&id, initial.annotation_revision, " Rivière ", true)
        .unwrap();
    assert_eq!(added.annotation_revision, initial.annotation_revision + 1);
    assert_eq!(added.personal_keywords, ["Rivière"]);
    assert_eq!(added.imported_keywords, ["Été"]);
    assert_eq!(
        library
            .edit_personal_tag(&id, initial.annotation_revision, "Autre", true)
            .unwrap_err()
            .kind(),
        io::ErrorKind::WouldBlock
    );
    assert_eq!(
        library
            .edit_personal_tag(&id, added.annotation_revision, "RIVIÈRE", true)
            .unwrap(),
        added
    );
    let matches = |reader: &mut CatalogReader, text, exact| {
        reader
            .search_gallery(text, exact, None, size)
            .unwrap()
            .entries
            .into_iter()
            .map(|card| card.photo_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(matches(&mut reader, "riviere", None), [id.as_str()]);
    assert_eq!(matches(&mut reader, "", Some("RIVIÈRE")), [id.as_str()]);
    drop(reader);
    drop(library);

    let library = Library::open(&f.profile).unwrap();
    let mut reader = library.reader().unwrap();
    assert_eq!(reader.gallery_photo_details(&id).unwrap().unwrap(), added);
    let removed = library
        .edit_personal_tag(&id, added.annotation_revision, "Rivière", false)
        .unwrap();
    assert!(removed.personal_keywords.is_empty());
    assert_eq!(removed.photo.keywords, ["Été"]);
    assert!(matches(&mut reader, "riviere", None).is_empty());
    assert!(matches(&mut reader, "", Some("Rivière")).is_empty());
    assert_eq!(matches(&mut reader, "", Some("Été")), [id.as_str()]);

    // Both origins survive a label collision; removal affects only the manual copy.
    let both = library
        .edit_personal_tag(&id, removed.annotation_revision, "ÉTÉ", true)
        .unwrap();
    assert_eq!(both.personal_keywords, ["ÉTÉ"]);
    assert_eq!(both.imported_keywords, ["Été"]);
    let imported_only = library
        .edit_personal_tag(&id, both.annotation_revision, "été", false)
        .unwrap();
    assert_eq!(imported_only.photo.keywords, ["Été"]);
    assert_eq!(imported_only.imported_keywords, ["Été"]);
    assert!(imported_only.personal_keywords.is_empty());
    let after = fs::metadata(&original).unwrap();
    assert_eq!(fs::read(original).unwrap(), bytes);
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(fs::read_dir(f.source).unwrap().count(), 1);
}

#[test]
fn personal_text_replaces_search_terms_and_preserves_imported_fields() {
    let f = Fixture::new();
    let original = f.source.join("fixture.jpg");
    let bytes = fs::read(&original).unwrap();
    let before = fs::metadata(&original).unwrap();
    let library = Library::open(&f.profile).unwrap();
    library
        .import_with("one", &f.source, &f.identity, |_, _, _| {
            Ok(normalize_exiftool(r#"[{"IPTC:Keywords":["Été"]}]"#.as_bytes(), None).unwrap())
        })
        .unwrap();
    let mut reader = library.reader().unwrap();
    let size = std::num::NonZeroU16::new(10).unwrap();
    let matches = |reader: &mut CatalogReader, text: &str| {
        reader
            .search_gallery(text, None, None, size)
            .unwrap()
            .entries
            .into_iter()
            .map(|card| card.photo_id)
            .collect::<Vec<_>>()
    };
    let id = matches(&mut reader, "ete").pop().unwrap();
    let metadata = reader.photo_details(&id).unwrap().unwrap().metadata;
    let initial = reader.gallery_photo_details(&id).unwrap().unwrap();
    assert_eq!(initial.personal_text, None);
    let tag = library
        .edit_personal_tag(&id, initial.annotation_revision, "Rivière", true)
        .unwrap();
    let phrase = "Promenade sur le sable";
    let saved = library
        .set_personal_text(&id, tag.annotation_revision, phrase)
        .unwrap();
    assert_eq!(saved.annotation_revision, tag.annotation_revision + 1);
    assert_eq!(saved.personal_text.as_deref(), Some(phrase));
    assert_eq!(saved.personal_keywords, tag.personal_keywords);
    assert_eq!(saved.imported_keywords, ["Été"]);
    assert_eq!(
        library
            .set_personal_text(&id, saved.annotation_revision, phrase)
            .unwrap(),
        saved
    );
    assert_eq!(matches(&mut reader, "ete sable"), [id.as_str()]);
    assert_eq!(
        library
            .set_personal_text(&id, tag.annotation_revision, "")
            .unwrap_err()
            .kind(),
        io::ErrorKind::WouldBlock
    );
    let revised = "Balade à vélo\nprès du lac";
    let changed = library
        .set_personal_text(&id, saved.annotation_revision, revised)
        .unwrap();
    assert_eq!(changed.annotation_revision, saved.annotation_revision + 1);
    assert!(matches(&mut reader, "ete sable").is_empty());
    assert_eq!(matches(&mut reader, "ete velo"), [id.as_str()]);
    drop(reader);
    drop(library);

    let library = Library::open(&f.profile).unwrap();
    let mut reader = library.reader().unwrap();
    let restored = reader.gallery_photo_details(&id).unwrap().unwrap();
    assert_eq!(restored.personal_text.as_deref(), Some(revised));
    assert_eq!(restored, changed);
    assert!(matches(&mut reader, "sable").is_empty());
    assert_eq!(matches(&mut reader, "ete velo"), [id.as_str()]);
    let cleared = library
        .set_personal_text(&id, restored.annotation_revision, "")
        .unwrap();
    assert_eq!(cleared.personal_text, None);
    assert_eq!(
        cleared.annotation_revision,
        restored.annotation_revision + 1
    );
    assert_eq!(cleared.personal_keywords, ["Rivière"]);
    assert_eq!(cleared.imported_keywords, ["Été"]);
    assert_eq!(
        library
            .set_personal_text(&id, cleared.annotation_revision, "")
            .unwrap(),
        cleared
    );
    assert!(matches(&mut reader, "velo").is_empty());
    assert_eq!(matches(&mut reader, "ete riviere"), [id.as_str()]);
    assert_eq!(
        reader.photo_details(&id).unwrap().unwrap().metadata,
        metadata
    );
    let after = fs::metadata(&original).unwrap();
    assert_eq!(fs::read(original).unwrap(), bytes);
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(fs::read_dir(f.source).unwrap().count(), 1);
}

#[test]
fn worker_profile_overlap_blocks_both_import_and_catalog_restore() {
    let f = Fixture::new();
    let library = Library::open_with_worker_profiles(&f.profile, f.source.clone()).unwrap();
    let error = library
        .import_with("one", &f.source, &f.identity, |_, _, _| {
            panic!("extractor reached a reserved directory")
        })
        .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(count(&mut library.reader().unwrap(), "sources"), 0);
    drop(library);

    // Simulate an existing catalog created before the worker root was reserved.
    let previous = Library::open(&f.profile).unwrap();
    previous
        .import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    drop(previous);
    assert!(Library::open_with_worker_profiles(&f.profile, f.source.clone()).is_err());
    assert_eq!(std::fs::read_dir(f.source).unwrap().count(), 1);
}

#[test]
fn reader_sees_committed_state_while_extractor_waits() {
    let f = Fixture::new();
    let library = Library::open(&f.profile).unwrap();
    let (started, extracting) = mpsc::channel();
    let (resume, permit) = mpsc::channel();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            library.import_with("one", &f.source, &f.identity, move |s, n, t| {
                started.send(()).unwrap();
                permit.recv_timeout(Duration::from_secs(10)).unwrap();
                extract(s, n, t)
            })
        });
        extracting.recv_timeout(Duration::from_secs(10)).unwrap();
        let mut reader = library.reader().unwrap();
        assert_eq!(count(&mut reader, "sources"), 1);
        assert_eq!(count(&mut reader, "files"), 0);
        resume.send(()).unwrap();
        assert_eq!(worker.join().unwrap().unwrap().created, 1);
        assert_eq!(count(&mut reader, "files"), 1);
    });
}

#[test]
fn replaced_registered_directory_blocks_restore_without_touching_the_profile() {
    let f = Fixture::new();
    let synthetic_empty = f.base.join("empty");
    let registry = RootRegistry::new(&[], &[]).unwrap();
    registry
        .ensure_application_directory(&synthetic_empty)
        .unwrap();
    let mut registry = registry;
    let key = registry
        .prepare_local_source(&synthetic_empty)
        .unwrap()
        .catalog_key();
    let library = Library::open(&f.profile).unwrap();
    library
        .import_with("empty", &synthetic_empty, &key, extract)
        .unwrap();
    drop(library);
    let snapshot = || {
        fs::read_dir(&f.profile)
            .unwrap()
            .map(|e| {
                let path = e.unwrap().path();
                (
                    path.file_name().unwrap().to_owned(),
                    fs::read(&path).unwrap(),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = snapshot();
    fs::rename(&synthetic_empty, f.base.join("displaced-empty")).unwrap();
    registry
        .ensure_application_directory(&synthetic_empty)
        .unwrap();
    assert!(Library::open(&f.profile).is_err());
    assert_eq!(snapshot(), before);
}

#[test]
fn thumbnails_and_previews_resolve_only_catalogued_photos_and_match_their_fingerprint() {
    let bytes = include_bytes!("../tests/fixtures/exiftool-qualification.jpg");
    let f = Fixture::with_image(bytes);
    let path = f.source.join("fixture.jpg");
    let before = fs::metadata(&path).unwrap();
    let library = Library::open(&f.profile).unwrap();
    library
        .import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let photo = library
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    for render in [Library::thumbnail, Library::preview] {
        assert!(render(&library, &photo).unwrap().starts_with(&[0xff, 0xd8]));
        assert_eq!(
            render(&library, path.to_str().unwrap()).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
    // Simuler une ancienne révision de catalogue sans toucher à la copie source.
    let mut writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
    writer
        .write(|tx| {
            tx.execute("UPDATE contents SET blake3=zeroblob(32)", [])?;
            Ok(())
        })
        .unwrap();
    assert!(library.thumbnail(&photo).is_err());
    assert!(library.preview(&photo).is_err());
    let after = fs::metadata(&path).unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(fs::read_dir(f.source).unwrap().count(), 1);
}

#[test]
fn persists_one_thumbnail_for_concurrent_requests_and_reuses_it_offline() {
    let bytes = include_bytes!("../tests/fixtures/exiftool-qualification.jpg");
    let f = Fixture::with_image(bytes);
    let lib = Library::open(&f.profile).unwrap();
    lib.import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let id = lib
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    let jpeg = thread::scope(|scope| {
        let first = scope.spawn(|| lib.thumbnail(&id).unwrap());
        let second = lib.thumbnail(&id).unwrap();
        assert_eq!(first.join().unwrap(), second);
        second
    });
    let stats = lib.thumbnail_cache(None).unwrap();
    assert_eq!(stats.entries, 1);
    assert_eq!(stats.used_bytes, jpeg.len() as i64);
    drop(lib);
    let lib = Library::open(&f.profile).unwrap();
    // Garde exclusive en lecture sur la copie synthétique. Le rendu pleine
    // taille doit échouer alors que la miniature déjà publiée reste lisible.
    use std::os::windows::fs::OpenOptionsExt;
    let file = f.source.join("fixture.jpg");
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&file)
        .unwrap();
    assert!(lib.preview(&id).is_err());
    assert_eq!(lib.thumbnail(&id).unwrap(), jpeg);
    drop(lock);
    assert_eq!(fs::read(file).unwrap(), bytes);
    assert_eq!(fs::read_dir(f.source).unwrap().count(), 1);
}

#[test]
fn unsafe_cache_location_keeps_memory_rendering_and_existing_file_intact() {
    let f = Fixture::with_image(include_bytes!(
        "../tests/fixtures/exiftool-qualification.jpg"
    ));
    let lib = Library::open(&f.profile).unwrap();
    lib.import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let id = lib
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    {
        let registry = lib.registry.lock().unwrap();
        let root = registry.writable_root(&f.profile).unwrap();
        create_output(&root, "thumbnails-v1")
            .unwrap()
            .write_all(b"existing file")
            .unwrap();
    }
    assert!(lib.thumbnail_cache(None).is_err());
    assert!(lib.thumbnail(&id).unwrap().starts_with(&[0xff, 0xd8]));
    assert_eq!(
        fs::read(f.profile.join("thumbnails-v1")).unwrap(),
        b"existing file"
    );
}

/// Chemin relatif, taille, date, lecture seule et empreinte de chaque entrée, dossiers compris.
pub(super) fn source_manifest(root: &Path) -> Vec<(PathBuf, u64, SystemTime, bool, blake3::Hash)> {
    let mut entries = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let metadata = fs::metadata(&path).unwrap();
            let hash = if metadata.is_dir() {
                pending.push(path.clone());
                blake3::hash(b"")
            } else {
                blake3::hash(&fs::read(&path).unwrap())
            };
            entries.push((
                path.strip_prefix(root).unwrap().to_path_buf(),
                metadata.len(),
                metadata.modified().unwrap(),
                metadata.permissions().readonly(),
                hash,
            ));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn webview_case_paths() -> (PathBuf, PathBuf) {
    let case = std::env::var("PHOTO_FINDER_WEBVIEW_CASE").unwrap();
    let suffix = case.strip_prefix("int014").unwrap();
    assert_eq!(suffix.len(), 32);
    assert!(suffix.bytes().all(|b| b.is_ascii_hexdigit()));
    let source = std::env::temp_dir().join(&case).join("photos-recette");
    let profile = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join(format!("io.github.mandrakx.{case}"));
    (source, profile)
}

#[test]
#[ignore = "appelé entre les deux lancements WebView de la recette pause/reprise"]
fn seed_indexing_webview_witness() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobSpec;

    let (source, profile) = webview_case_paths();
    let before = source_manifest(&source);
    let library = Library::open(&profile).unwrap();
    let faces = library.reader().unwrap().unfinished_face_jobs().unwrap();
    assert_eq!(faces.len(), 1);
    let witness = JobSpec {
        job_id: "discovery-witness".into(),
        operation: "qualification".into(),
        ..faces[0].spec.clone()
    };
    library
        .enqueue_background_job(&witness, &BackgroundDispatcher::default().waker())
        .unwrap();
    drop(library);
    assert_eq!(before, source_manifest(&source));
}

#[test]
#[ignore = "prépare un profil neuf pour la recette GPU WebView"]
fn seed_cuda_webview_catalog() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobSpec;

    let (source, profile) = webview_case_paths();
    assert!(!profile.exists());
    let library = Library::open(&profile).unwrap();
    let identity = library
        .registry
        .lock()
        .unwrap()
        .prepare_local_source(&source)
        .unwrap()
        .catalog_key();
    library
        .import_with("source", &source, &identity, extract)
        .unwrap();
    let wake = BackgroundDispatcher::default().waker();
    for (job_id, operation) in [
        ("matrix-batch", "synthetic-cuda"),
        ("matrix-next", "synthetic-cuda"),
        ("other-batch", "another-operation"),
    ] {
        let job = JobSpec {
            job_id: job_id.into(),
            operation: operation.into(),
            source_id: "source".into(),
            target_id: job_id.into(),
            target_revision: 1,
            configuration: "cuda:0".into(),
        };
        let stored = library.enqueue_background_job(&job, &wake).unwrap();
        assert_eq!(stored.attempts, 0);
    }
}

/// Prépare le catalogue isolé avant le lancement WebView de la recette Visages.
#[test]
#[ignore = "appelé par la recette WebView avec ses copies"]
fn seed_face_webview_catalog() {
    seed_face_catalog(true);
}

#[test]
#[ignore = "profil isolé et trois copies JPEG de FAC-001-B"]
fn seed_face_backfill_catalog() {
    seed_face_catalog(false);
}

fn seed_face_catalog(pause_viewer_jobs: bool) {
    let (source, profile) = webview_case_paths();
    assert!(!profile.exists());
    let before = source_manifest(&source);
    let names = before.iter().map(|entry| &entry.0).collect::<Vec<_>>();
    let mut expected = vec![
        Path::new("visage-groupe.jpg"),
        Path::new("visage-illisible.jpg"),
    ];
    if source.join("visage-reference.jpg").is_file() {
        expected.push(Path::new("visage-reference.jpg"));
    }
    expected.push(Path::new("visage-vide.jpg"));
    if source.join("img1.png").is_file() {
        expected = vec![
            Path::new("img1.png"),
            Path::new("img13.png"),
            Path::new("img6.png"),
        ];
        if source.join("temoin.png").is_file() {
            expected.push(Path::new("temoin.png"));
        }
    }
    if source.join("P1.png").is_file() {
        expected = vec![
            Path::new("P1.png"),
            Path::new("P2.png"),
            Path::new("P3.png"),
        ];
    }
    if source.join("formation.jpg").is_file() {
        expected = vec![Path::new("empty-sky.jpg"), Path::new("formation.jpg")];
    }
    assert_eq!(names, expected);
    let library = Library::open(&profile).unwrap();
    let identity = library
        .registry
        .lock()
        .unwrap()
        .prepare_local_source(&source)
        .unwrap()
        .catalog_key();
    let report = library
        .import_with("fixtures", &source, &identity, extract)
        .unwrap();
    assert_eq!(report.created, expected.len());
    if source.join("visage-reference.jpg").is_file() {
        library
            .storage
            .open_writer()
            .unwrap()
            .execute(
                "INSERT INTO people(person_id, display_name) VALUES ('lou-u02', 'Lou U02')",
                [],
            )
            .unwrap();
    }
    if pause_viewer_jobs
        && (source.join("visage-groupe.jpg").is_file() || source.join("formation.jpg").is_file())
    {
        // This fixture verifies first analysis by a viewer click. Keep the imported
        // jobs paused across both launches so the dispatcher cannot win the race.
        use crate::worker::scheduler::BackgroundDispatcher;
        use photo_finder_catalog::JobState;
        let wake = BackgroundDispatcher::default().waker();
        let switch_config = std::env::var("PHOTO_FINDER_WEBVIEW_FACE_ENGINE").ok();
        for config in std::iter::once(None).chain(switch_config.as_deref().map(Some)) {
            if let Some(config) = config {
                fs::write(profile.join("face-engine.json"), config).unwrap();
            }
            library.enqueue_imported_face_jobs(&wake).unwrap();
            let jobs = library
                .reader()
                .unwrap()
                .jobs_by_state(JobState::Queued, None, std::num::NonZeroU16::MAX)
                .unwrap();
            assert_eq!(jobs.len(), expected.len());
            for job in jobs {
                library.pause_face_job(&job.spec.job_id).unwrap().unwrap();
            }
        }
    }
    drop(library);

    let library = Library::open(&profile).unwrap();
    let files = library
        .reader()
        .unwrap()
        .indexed_files("fixtures", source.to_str().unwrap())
        .unwrap();
    assert_eq!(files.len(), expected.len());
    for entry in files {
        assert!(library
            .face_detections(&entry.file.photo_id)
            .ok()
            .unwrap()
            .is_none());
    }
    assert_eq!(before, source_manifest(&source));
}

#[test]
#[ignore = "préparation de la réanalyse WebView FAC-009 dans le profil de recette"]
fn expire_webview_face_analysis() {
    let (source, profile) = webview_case_paths();
    let before = source_manifest(&source);
    let library = Library::open(&profile).unwrap();
    let mut writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
    let removed = writer
        .write(|tx| {
            tx.execute(
        "DELETE FROM analyses WHERE kind='faces' AND model_id='yunet' AND model_version='2023mar'
         AND content_id=(SELECT content_id FROM files WHERE source_id='fixtures'
                         AND relative_path='visage-groupe.jpg')", [],
    )
        })
        .unwrap();
    assert_eq!(removed, 1);
    assert_eq!(source_manifest(&source), before);
}

#[test]
#[ignore = "génération faciale synthétique dans le profil WebView U06-AN"]
fn prepare_prior_webview_face_generation() {
    let (source, profile) = webview_case_paths();
    let before = source_manifest(&source);
    let library = Library::open(&profile).unwrap();
    let mut writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
    let (photo_id, face_id): (String, String) = writer.write(|tx| {
        // Simuler le cache du détecteur précédent pour la seule copie au petit portrait.
        let content: String = tx.query_row(
            "SELECT content_id FROM files WHERE source_id='fixtures' AND relative_path='visage-vide.jpg'",
            [], |r| r.get(0),
        )?;
        let payload = r#"{"faces":[{"x":0.1,"y":0.2,"width":0.25,"height":0.15,"score":0.8}]}"#;
        assert_eq!(tx.execute(
            "UPDATE analyses SET model_version='fixture-v0',payload_json=?2
             WHERE kind='faces' AND model_id='yunet' AND model_version='2023mar' AND content_id=?1",
            (&content, payload),
        )?, 1);
        tx.query_row(
            "INSERT INTO face_regions
             (photo_id,file_id,file_revision,content_id,model_id,model_version,detection_index,x,y,width,height,score)
             SELECT photo_id,file_id,file_revision,content_id,'yunet','fixture-v0',0,0.1,0.2,0.25,0.15,0.8
             FROM files WHERE content_id=?1 RETURNING photo_id,face_id", [&content],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
    }).unwrap();
    assert!(writer.hide_unconfirmed_face(&photo_id, &face_id).unwrap());
    // Une ancienne zone large recouvre les deux détections du groupe.
    let (group, mask): (String, String) = writer.write(|tx| tx.query_row(
        "INSERT INTO face_regions
         (photo_id,file_id,file_revision,content_id,model_id,model_version,detection_index,x,y,width,height,score)
         SELECT photo_id,file_id,file_revision,content_id,'yunet','fixture-v0',0,0.12,0.08,0.82,0.74,0.8
         FROM files WHERE source_id='fixtures' AND relative_path='visage-groupe.jpg'
         RETURNING photo_id,face_id", [], |row| Ok((row.get(0)?, row.get(1)?)),
    )).unwrap();
    assert!(writer.hide_unconfirmed_face(&group, &mask).unwrap());
    // La confirmation issue du premier passage reste ancrée au détecteur historique.
    let moved = writer.write(|tx| tx.execute(
        "UPDATE face_regions SET model_id='scrfd',model_version='fixture-v0'
         WHERE photo_id=?1 AND face_id IN (SELECT face_id FROM confirmed_face_people)",
        [&group],
    )).unwrap();
    assert_eq!(moved, 1);
    // Le prochain lancement doit refaire l’inférence sur le groupe.
    let expired = writer.write(|tx| tx.execute(
        "DELETE FROM analyses WHERE kind='faces' AND model_id='yunet' AND model_version='2023mar'
         AND content_id=(SELECT content_id FROM files WHERE photo_id=?1)", [&group],
    )).unwrap();
    assert_eq!(expired, 1);
    assert_eq!(source_manifest(&source), before);
}

#[test]
#[ignore = "préparation du regroupement entre les deux lancements WebView U06-Z"]
fn separate_webview_group() {
    let (source, profile) = webview_case_paths();
    let before = source_manifest(&source);
    let library = Library::open(&profile).unwrap();
    let groups = library
        .reader()
        .unwrap()
        .completed_unknown_face_groups()
        .unwrap()
        .unwrap();
    let pair = groups.iter().find(|group| group.len() == 2).unwrap();
    let mut writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
    writer.separate_faces(&pair[0], &pair[1]).unwrap();
    assert!(library.reader().unwrap().unknown_groups_pending().unwrap());
    assert_eq!(source_manifest(&source), before);
}

#[test]
#[ignore = "second import entre les deux lancements WebView U04"]
fn import_later_face_webview_album() {
    let (first, profile) = webview_case_paths();
    assert!(profile.is_dir());
    let source = first.with_file_name("nouvel-album");
    let before = source_manifest(&source);
    let library = Library::open(&profile).unwrap();
    let identity = library
        .registry
        .lock()
        .unwrap()
        .prepare_local_source(&source)
        .unwrap()
        .catalog_key();
    let imported = library
        .import_with("nouvel-album", &source, &identity, extract)
        .unwrap();
    assert_eq!(imported.created, 1);
    assert_eq!(source_manifest(&source), before);
}

#[test]
#[ignore = "invalidation du cache YuNet entre deux lancements WebView U04"]
fn expire_webview_album_detections() {
    let (_, profile) = webview_case_paths();
    let library = Library::open(&profile).unwrap();
    // Use the application's VFS so the latest decisions in its WAL are visible.
    let mut db = library.storage.open_writer().unwrap();
    let tx = db.transaction().unwrap();
    let removed = tx
        .execute(
            "DELETE FROM analyses WHERE kind='faces' AND model_id='yunet' AND model_version='2023mar'",
            [],
        )
        .unwrap();
    assert_eq!(removed, 5);
    tx.commit().unwrap();
}

#[test]
fn backfills_registered_albums_across_pages_and_preserves_a_pause() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::{JobCheckpoint, JobState};
    use std::num::NonZeroU16;

    let first = Fixture::new();
    let second = Fixture::new();
    for index in 0..64u8 {
        fs::write(
            first.source.join(format!("{index}.jpg")),
            [255, 216, 255, 224, index, 0],
        )
        .unwrap();
    }
    let manifests = || {
        (
            source_manifest(&first.source),
            source_manifest(&second.source),
        )
    };
    let before = manifests();
    let seed = Library::open(&first.profile).unwrap();
    for (id, fixture) in [("first", &first), ("second", &second)] {
        seed.import_with(id, &fixture.source, &fixture.identity, extract)
            .unwrap();
    }
    drop(seed);
    let wake = BackgroundDispatcher::default().waker();
    let library = Library::open(&first.profile).unwrap();
    let jobs = |library: &Library, state| {
        library
            .reader()
            .unwrap()
            .jobs_by_state(state, None, NonZeroU16::MAX)
            .unwrap()
    };
    let stopping = BackgroundDispatcher::default().waker();
    library
        .enqueue_missing_face_page("first", None, NonZeroU16::new(64).unwrap(), &stopping)
        .unwrap()
        .unwrap();
    let first_page = jobs(&library, JobState::Queued);
    assert_eq!(first_page.len(), 64);
    stopping.stop();
    library.enqueue_imported_face_jobs(&stopping).unwrap();
    assert_eq!(jobs(&library, JobState::Queued), first_page);
    drop(library);

    let library = Library::open(&first.profile).unwrap();
    library.enqueue_imported_face_jobs(&wake).unwrap();
    let mut queued = jobs(&library, JobState::Queued);
    assert_eq!(
        queued
            .iter()
            .filter(|j| j.spec.source_id == "first")
            .count(),
        65
    );
    assert_eq!(
        queued
            .iter()
            .filter(|j| j.spec.source_id == "second")
            .count(),
        1
    );
    let job = queued.pop().unwrap();
    let paused = library
        .checkpoint_background_job(
            &job,
            JobCheckpoint {
                state: JobState::Paused,
                ..job.checkpoint
            },
            &[],
        )
        .unwrap();
    drop(library);

    let reopened = Library::open(&first.profile).unwrap();
    reopened.enqueue_imported_face_jobs(&wake).unwrap();
    assert_eq!(jobs(&reopened, JobState::Queued), queued);
    assert_eq!(jobs(&reopened, JobState::Paused), vec![paused]);
    assert_eq!(manifests(), before);
}

fn face_copies_fixture() -> Fixture {
    let copies = PathBuf::from(std::env::var_os("PHOTO_FINDER_U03_COPIES").unwrap());
    let fixture = Fixture::with_image(&fs::read(copies.join("S69-31739.jpg")).unwrap());
    fs::copy(
        copies.join("iss045e019776.jpg"),
        fixture.source.join("movie.jpg"),
    )
    .unwrap();
    fixture
}

/// U03-AY : le consommateur utilise la politique du profil avec une charge CPU simulée.
#[test]
#[ignore = "copies Apollo et ISS dans PHOTO_FINDER_U03_COPIES, runtime YuNet adjacent"]
fn face_low_usage_defers_second_batch_after_activity() {
    use crate::background_policy::{BackgroundDecision, ComputeBackend, UsageSample};
    use crate::worker::scheduler::{BackgroundDispatcher, BatchWait};
    use photo_finder_catalog::JobState;
    use std::time::Instant;

    let fixture = face_copies_fixture();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let settings = serde_json::json!({"enabled": true, "idleSeconds": 5, "cpuResume": 20,
                                      "cpuSuspend": 40, "gpuResume": 10, "gpuSuspend": 30});
    library
        .save_background_settings(false, None, Some(serde_json::from_value(settings).unwrap()))
        .unwrap();
    drop(library);
    let library = Library::open(&fixture.profile).unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    library.enqueue_imported_face_jobs(&wake).unwrap();
    let jobs = |state| {
        library
            .reader()
            .unwrap()
            .jobs_by_state(state, None, std::num::NonZeroU16::MAX)
            .unwrap()
    };
    let start = Instant::now();
    let mut step = 0;
    let mut completed = Vec::new();
    library
        .dispatch_profile_face_jobs_with_sampler(
            dispatcher,
            || chrono::Local::now().naive_local(),
            |job| {
                assert_eq!(job.attempts, 1);
                if job.checkpoint.state == JobState::Completed {
                    completed.push(job.spec.job_id.clone());
                    if completed.len() == 2 {
                        wake.stop();
                    }
                }
            },
            |_, policy, local, backend| {
                assert_eq!(backend, ComputeBackend::Cpu);
                // Les observations 0..4 admettent le premier lot. Une interaction et
                // une forte charge à 5 s imposent une nouvelle période de repos.
                assert!(step <= 16);
                if step >= 5 {
                    let pending = jobs(JobState::Queued);
                    assert_eq!(pending.len(), 1);
                    assert_eq!(pending[0].attempts, 0);
                    assert_eq!(count(&mut library.reader().unwrap(), "analyses"), 1);
                }
                let now = start + Duration::from_secs(step);
                let idle = if step >= 5 { step - 5 } else { 60 + step };
                policy.observe(
                    now,
                    UsageSample {
                        idle_for: Some(Duration::from_secs(idle)),
                        cpu_percent: Some(if (5..=10).contains(&step) { 90 } else { 10 }),
                        gpu_percent: None,
                    },
                );
                let decision = policy.evaluate(now, local, ComputeBackend::Cpu);
                let allowed = matches!(decision, BackgroundDecision::Allowed);
                assert_eq!(allowed, matches!(step, 4 | 16));
                step += 1;
                wake.notify();
                (!allowed).then_some(BatchWait::Policy(decision))
            },
        )
        .unwrap();
    assert_eq!(step, 17);
    assert_eq!(completed.len(), 2);
    assert_ne!(completed[0], completed[1]);
    assert_eq!(jobs(JobState::Completed).len(), 2);
    assert_eq!(count(&mut library.reader().unwrap(), "analyses"), 2);
    assert_eq!(source_manifest(&fixture.source), before);
}

/// U06-M : un réveil après la fermeture puis une heure répétée sur la file persistante.
#[test]
#[ignore = "copies Apollo et ISS dans PHOTO_FINDER_U03_COPIES, runtime YuNet adjacent"]
fn face_queue_rechecks_local_time_after_sleep_and_clock_rollback() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use chrono::{NaiveDate, TimeDelta};
    use photo_finder_catalog::JobState;
    use std::cell::Cell;

    let fixture = face_copies_fixture();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let windows = serde_json::json!([{"day":"Sun","start":"02:00","end":"02:15"}]);
    library
        .save_background_schedule(true, Some(serde_json::from_value(windows).unwrap()))
        .unwrap();
    library
        .enqueue_imported_face_jobs(&BackgroundDispatcher::default().waker())
        .unwrap();
    let mut queued = library
        .reader()
        .unwrap()
        .jobs_by_state(JobState::Queued, None, std::num::NonZeroU16::MAX)
        .unwrap();
    assert_eq!(queued.len(), 2);
    let selected = queued.pop().unwrap();
    let paused = library
        .pause_face_job(&queued[0].spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(paused.attempts, 0);
    drop(library);

    let opening = NaiveDate::from_ymd_opt(2026, 10, 25)
        .unwrap()
        .and_hms_opt(2, 0, 0)
        .unwrap();
    let after_sleep = opening + TimeDelta::minutes(59);
    let mut times = [opening - TimeDelta::milliseconds(20), after_sleep, opening].into_iter();
    let library = Library::open(&fixture.profile).unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let observed = Cell::new(after_sleep);
    let mut publications = 0;
    library
        .dispatch_profile_face_jobs(
            dispatcher,
            || {
                let local = times.next().expect("réveil supplémentaire");
                let mut reader = library.reader().unwrap();
                assert_eq!(
                    reader.job(&selected.spec.job_id).unwrap().as_ref(),
                    Some(&selected)
                );
                assert_eq!(
                    reader.job(&paused.spec.job_id).unwrap().as_ref(),
                    Some(&paused)
                );
                assert_eq!(count(&mut reader, "analyses"), 0);
                if local == after_sleep {
                    // Le délai du premier créneau a expiré pendant la veille simulée.
                    // La notification suivante représente le recul de l'horloge locale.
                    wake.notify();
                }
                observed.set(local);
                local
            },
            |job| {
                assert_eq!(observed.get(), opening);
                assert_eq!(job.spec.job_id, selected.spec.job_id);
                assert_eq!(job.attempts, 1);
                match job.checkpoint.state {
                    JobState::Running => (),
                    JobState::Completed => {
                        publications += 1;
                        wake.stop();
                    }
                    state => panic!("État inattendu {state:?}"),
                }
            },
        )
        .unwrap();
    assert_eq!(times.len(), 0);
    assert_eq!(publications, 1);
    let finished = library
        .reader()
        .unwrap()
        .job(&selected.spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(finished.checkpoint.completed, 1);
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    library.enqueue_imported_face_jobs(&wake).unwrap();
    library
        .dispatch_profile_face_jobs(
            dispatcher,
            || {
                wake.stop();
                opening
            },
            |_| panic!("Lot republié après redémarrage"),
        )
        .unwrap();
    let mut reader = library.reader().unwrap();
    assert_eq!(reader.job(&selected.spec.job_id).unwrap(), Some(finished));
    assert_eq!(reader.job(&paused.spec.job_id).unwrap(), Some(paused));
    assert!(reader.next_background_job("faces").unwrap().is_none());
    assert_eq!(count(&mut reader, "analyses"), 1);
    assert_eq!(source_manifest(&fixture.source), before);
}

/// U03-AW : une fermeture horaire laisse finir le lot engagé et diffère le suivant.
#[test]
#[ignore = "copies Apollo et ISS dans PHOTO_FINDER_U03_COPIES, runtime YuNet adjacent"]
fn face_schedule_closes_during_first_batch() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use chrono::NaiveDate;
    use photo_finder_catalog::JobState;
    use std::cell::Cell;

    let fixture = face_copies_fixture();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let windows = serde_json::json!([
        {"day":"Mon","start":"09:00","end":"10:00"},
        {"day":"Mon","start":"11:00","end":"12:00"}
    ]);
    library
        .save_background_schedule(true, Some(serde_json::from_value(windows).unwrap()))
        .unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    library.enqueue_imported_face_jobs(&wake).unwrap();
    let monday = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    let closed = monday.and_hms_opt(10, 0, 0).unwrap();
    let reopening = monday.and_hms_opt(11, 0, 0).unwrap();
    let now = Cell::new(monday.and_hms_opt(9, 59, 59).unwrap());
    let mut checked_closed = false;
    let mut finished = Vec::new();
    let jobs = |state| {
        library
            .reader()
            .unwrap()
            .jobs_by_state(state, None, std::num::NonZeroU16::MAX)
            .unwrap()
            .into_iter()
            // Ignorer les demandes SFace produites par la détection.
            .filter(|job| job.spec.operation == crate::worker::FACES.kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(jobs(JobState::Queued).len(), 2);
    library
        .dispatch_profile_face_jobs(
            dispatcher,
            || {
                if now.get() == closed {
                    if checked_closed {
                        // Le consommateur vient de réévaluer le second lot hors créneau.
                        let queued = jobs(JobState::Queued);
                        assert_eq!(queued.len(), 1);
                        assert_eq!(queued[0].attempts, 0);
                        assert_eq!(jobs(JobState::Completed).len(), 1);
                        assert_eq!(count(&mut library.reader().unwrap(), "analyses"), 1);
                        now.set(reopening);
                    } else {
                        checked_closed = true;
                        wake.notify();
                    }
                }
                now.get()
            },
            |job| {
                assert_eq!(job.attempts, 1);
                match (finished.len(), job.checkpoint.state) {
                    (0, JobState::Running) => now.set(closed),
                    (0, JobState::Completed) => {
                        assert_eq!(now.get(), closed);
                        finished.push(job.spec.job_id.clone());
                    }
                    (1, JobState::Running) => assert_eq!(now.get(), reopening),
                    (1, JobState::Completed) => {
                        assert_ne!(finished[0], job.spec.job_id);
                        finished.push(job.spec.job_id.clone());
                        wake.stop();
                    }
                    other => panic!("Transition inattendue {other:?}"),
                }
            },
        )
        .unwrap();
    assert!(checked_closed);
    assert_eq!(finished.len(), 2);
    assert_eq!(jobs(JobState::Completed).len(), 2);
    assert_eq!(count(&mut library.reader().unwrap(), "analyses"), 2);
    assert_eq!(source_manifest(&fixture.source), before);
}

#[cfg(windows)]
#[test]
#[ignore = "copies Apollo et ISS dans PHOTO_FINDER_U03_COPIES, runtime YuNet adjacent"]
fn face_cpu_search_and_suspension_between_batches() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;
    use std::{sync::Arc, time::Instant};

    let fixture = face_copies_fixture();
    let before = source_manifest(&fixture.source);
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let library =
        Arc::new(Library::open_for_gallery(&fixture.profile, wake.clone(), |_| {}).unwrap());
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let queued = library.reader().unwrap().unfinished_face_jobs().unwrap();
    assert_eq!(queued.len(), 2);

    let defer = |enabled| {
        let usage = serde_json::json!({
            "enabled": enabled, "idleSeconds": u32::MAX, "cpuResume": 20,
            "cpuSuspend": 40, "gpuResume": 10, "gpuSuspend": 30
        });
        library
            .save_background_settings(false, None, Some(serde_json::from_value(usage).unwrap()))
            .unwrap();
    };
    let search = || {
        let start = Instant::now();
        let hits = library
            .reader()
            .unwrap()
            .search_gallery("", Some("fixture"), None, std::num::NonZeroU16::MAX)
            .unwrap();
        assert_eq!(hits.entries.len(), 2);
        start.elapsed()
    };
    defer(true);
    let consumer = Arc::clone(&library);
    let (events, received) = mpsc::channel();
    let started = Instant::now();
    let worker = thread::spawn(move || {
        consumer.dispatch_profile_face_jobs(
            dispatcher,
            || chrono::Local::now().naive_local(),
            |job| {
                events
                    .send((
                        job.spec.job_id.clone(),
                        job.checkpoint,
                        job.attempts,
                        Instant::now(),
                    ))
                    .unwrap();
            },
        )
    });
    let timeout = Duration::from_secs(60);
    let wait = || {
        let start = Instant::now();
        loop {
            if let Some(wait) = library.dispatched_job_wait().unwrap() {
                assert_eq!(wait.job_ids.len(), 1);
                return wait.job_ids.into_iter().next().unwrap();
            }
            assert!(start.elapsed() < timeout && !worker.is_finished());
            thread::sleep(Duration::from_millis(10));
        }
    };
    let first = wait();
    let second = queued.iter().find(|job| job.spec.job_id != first).unwrap();
    let waiting_search = search();
    let allow = Instant::now();
    defer(false);
    let event = |id: &str, state| {
        let (job_id, checkpoint, attempts, at) = received.recv_timeout(timeout).unwrap();
        assert_eq!(job_id, id);
        assert_eq!(checkpoint.state, state);
        assert_eq!(attempts, 1);
        if state == JobState::Completed {
            assert_eq!((checkpoint.completed, checkpoint.total), (1, Some(1)));
        }
        at
    };
    let first_start = event(&first, JobState::Running);
    let active_search = search();
    let suspend = Instant::now();
    defer(true);
    let saved = Instant::now();
    let first_end = event(&first, JobState::Completed);
    assert!(
        first_end >= saved,
        "La recherche et la suspension doivent précéder la fin du lot"
    );
    assert_eq!(wait(), second.spec.job_id);
    let suspended = Instant::now();
    assert_eq!(second.attempts, 0);
    if std::env::var_os("PHOTO_FINDER_OBSERVE_YUNET_RELEASE").is_some() {
        eprintln!("yunet_second_batch_waiting");
        let (resume, signal) = mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).unwrap();
            let _ = resume.send(line);
        });
        assert_eq!(signal.recv_timeout(timeout).unwrap().trim(), "resume");
    }
    assert_eq!(
        library
            .reader()
            .unwrap()
            .job(&second.spec.job_id)
            .unwrap()
            .as_ref(),
        Some(second)
    );
    defer(false);
    let second_start = event(&second.spec.job_id, JobState::Running);
    let second_end = event(&second.spec.job_id, JobState::Completed);
    wake.stop();
    worker.join().unwrap().unwrap();
    eprintln!(
        "planned_wait_ms={} admission_after_edit_ms={} first_batch_ms={} suspension_observed_ms={} second_batch_ms={} search_wait_ms={} search_running_ms={}",
        (allow - started).as_millis(), (first_start - allow).as_millis(), (first_end - first_start).as_millis(),
        (suspended - suspend).as_millis(), (second_end - second_start).as_millis(), waiting_search.as_millis(), active_search.as_millis()
    );
    drop(library);
    let reopened = Library::open(&fixture.profile).unwrap();
    let mut reader = reopened.reader().unwrap();
    for job in queued {
        let stored = reader.job(&job.spec.job_id).unwrap().unwrap();
        assert_eq!(
            (
                stored.checkpoint.state,
                stored.checkpoint.completed,
                stored.attempts
            ),
            (JobState::Completed, 1, 1)
        );
    }
    assert_eq!(count(&mut reader, "analyses"), 2);
    assert_eq!(source_manifest(&fixture.source), before);
}

#[test]
fn unknown_groups_resume_between_admitted_face_batches() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use serde_json::json;

    let fixture = Fixture::new();
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let root = setup.writable_root(&fixture.source).unwrap();
    create_output(&root, "second.jpg")
        .unwrap()
        .write_all(&[255, 216, 255, 224, 2])
        .unwrap();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let files = library
        .reader()
        .unwrap()
        .indexed_files("album", fixture.source.to_str().unwrap())
        .unwrap();
    assert_eq!(files.len(), 2);
    let ids: Vec<_> = (0..129).map(|i| format!("id{i:03}")).collect();
    let mut writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
    writer
        .write(|tx| {
            for (index, id) in ids.iter().enumerate() {
                let file = &files[usize::from(index == 128)].file;
                tx.execute(
                    "INSERT INTO face_regions VALUES
                (?1,?2,?3,?4,?5,'yunet','2023mar',?6,0.1,0.1,0.2,0.2,0.9)",
                    (
                        id,
                        &file.photo_id,
                        &file.file_id,
                        file.revision,
                        &file.content_id,
                        index,
                    ),
                )?;
            }
            Ok(())
        })
        .unwrap();
    for index in [0, 128] {
        writer
            .store_sface_embedding(&ids[index], &[1.0; 128])
            .unwrap();
    }
    drop(writer);
    let expected = library.reader().unwrap().unknown_face_groups(&ids).unwrap();
    assert_eq!(expected[0], ["id000", "id128"]);

    let windows = json!([{"day":"Mon","start":"22:00","end":"07:00"}]);
    library
        .save_background_schedule(true, Some(serde_json::from_value(windows).unwrap()))
        .unwrap();
    let opening = chrono::NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 0, 0)
        .unwrap();
    let closing = opening + chrono::TimeDelta::hours(9);
    let run = |lib: &Library, times: &[chrono::NaiveDateTime]| {
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        let mut ticks = times.iter().copied();
        let mut expected_wait = None;
        lib.dispatch_profile_face_jobs(
            dispatcher,
            || {
                assert_eq!(
                    lib.unknown_group_wait()
                        .map(|w| serde_json::to_value(w).unwrap()),
                    expected_wait
                );
                assert!(lib.dispatched_job_wait().unwrap().is_none());
                let now = ticks.next().expect("unexpected dispatch");
                expected_wait = (now >= closing && now < opening + chrono::TimeDelta::weeks(1))
                    .then(|| json!({"day":"Mon","time":"22:00"}));
                if ticks.len() == 0 {
                    wake.stop();
                } else {
                    wake.notify();
                }
                now
            },
            |_| panic!("unexpected inference"),
        )
        .unwrap();
        assert_eq!(ticks.len(), 0);
    };
    let cursor = |lib: &Library| {
        lib.reader()
            .unwrap()
            .snapshot(|tx| {
                tx.query_row(
                    "SELECT left_page,right_page FROM unknown_group_progress",
                    [],
                    |row| Ok((row.get::<_, usize>(0)?, row.get::<_, usize>(1)?)),
                )
            })
            .unwrap()
    };
    run(
        &library,
        &[closing - chrono::TimeDelta::seconds(1), closing, closing],
    );
    assert!(library
        .reader()
        .unwrap()
        .unknown_group_portraits()
        .unwrap()
        .is_none());
    assert_eq!(cursor(&library), (0, 1));
    assert_eq!(
        library
            .reader()
            .unwrap()
            .completed_unknown_face_groups()
            .unwrap(),
        None
    );
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    assert_eq!(cursor(&library), (0, 1));
    run(&library, &[closing + chrono::TimeDelta::minutes(1); 2]);
    assert_eq!(cursor(&library), (0, 1));
    let next_opening = opening + chrono::TimeDelta::weeks(1);
    run(&library, &[next_opening, next_opening, next_opening]);
    let groups = library
        .reader()
        .unwrap()
        .unknown_group_portraits()
        .unwrap()
        .unwrap();
    assert_eq!(groups.len(), 128);
    for (group, expected_ids) in groups.iter().zip(&expected) {
        assert_eq!(
            group.iter().map(|m| &m.face_id).collect::<Vec<_>>(),
            expected_ids.iter().collect::<Vec<_>>()
        );
        for member in group {
            let file = &files[usize::from(member.detection_index == 128)].file;
            assert_eq!(member.portrait.photo_id, file.photo_id);
            assert!(file.relative_path.ends_with(&member.name));
            assert_eq!(
                (
                    member.portrait.x,
                    member.portrait.y,
                    member.portrait.width,
                    member.portrait.height
                ),
                (0.1, 0.1, 0.2, 0.2)
            );
        }
    }
    assert_eq!(cursor(&library), (2, 2));
    assert!(!library.reader().unwrap().unknown_groups_pending().unwrap());
    assert_eq!(
        library
            .reader()
            .unwrap()
            .completed_unknown_face_groups()
            .unwrap(),
        Some(expected)
    );
    assert_eq!(source_manifest(&fixture.source), before);
}

/// U04.1 : un cadre par admission, point de reprise persistant entre deux ouvertures.
#[test]
#[ignore = "copie de groupe dans PHOTO_FINDER_U04_GROUP et runtime YuNet/SFace adjacent"]
fn dispatches_only_missing_sface_regions_after_reopen() {
    check_sface_recovery(None);
}

#[test]
#[ignore = "copie PHOTO_FINDER_U04_GROUP et runtime SFace adjacent"]
fn resumes_sface_group_exceeding_frame_limit() {
    check_sface_recovery(Some(48));
}

fn check_sface_recovery(test_regions: Option<usize>) {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;

    assert!(
        crate::worker::has_sface_runtime(),
        "runtime SFace adjacent requis"
    );
    let fixture = Fixture::with_image(
        &fs::read(std::env::var_os("PHOTO_FINDER_U04_GROUP").unwrap()).unwrap(),
    );
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let file = library
        .reader()
        .unwrap()
        .indexed_files("album", fixture.source.to_str().unwrap())
        .unwrap()
        .remove(0)
        .file;
    if let Some(count) = test_regions {
        use photo_finder_catalog::{Analysis, CatalogChange};
        use serde_json::json;
        // Réutiliser les mêmes repères sur la copie pour isoler le volume du transport.
        let point = |x, y| json!({"x": x, "y": y});
        let face = json!({"x":0.2,"y":0.2,"width":0.4,"height":0.5,"score":0.99,
            "landmarks":{"right_eye":point(0.30,0.35),"left_eye":point(0.50,0.35),
            "nose":point(0.40,0.45),"right_mouth":point(0.32,0.55),"left_mouth":point(0.48,0.55)}});
        let analysis = Analysis {
            analysis_id: "group-volume".into(),
            content_id: file.content_id.clone(),
            kind: "faces".into(),
            model_id: "yunet".into(),
            model_version: "2023mar".into(),
            payload_json: json!({"faces": vec![face; count]}).to_string(),
        };
        CatalogWriter::configure(library.storage.open_writer().unwrap())
            .unwrap()
            .apply_changes(&[CatalogChange::PublishAnalysis {
                file: &file,
                analysis: &analysis,
            }])
            .unwrap();
    } else {
        library
            .analyze_faces(&file.photo_id)
            .unwrap_or_else(|e| panic!("{}", e.code()));
    }
    let pending = |library: &Library| {
        library
            .reader()
            .unwrap()
            .pending_sface_regions(&file)
            .unwrap()
    };
    let initial = pending(&library);
    assert!(initial.len() >= 2);
    if let Some(count) = test_regions {
        assert_eq!(initial.len(), count);
        let mut frames = crate::worker::SFACE_TEST_FRAMES.lock().unwrap();
        for region in &initial {
            assert!(frames.insert(region.face_id.clone(), Vec::new()).is_none());
        }
    }
    let job = library
        .reader()
        .unwrap()
        .next_background_job("sface")
        .unwrap()
        .unwrap();
    let total = initial.len() as i64;
    let dispatch_until = |library: &Library, count: i64| {
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        library
            .dispatch_profile_face_jobs(
                dispatcher,
                || chrono::Local::now().naive_local(),
                |event| {
                    assert_eq!(event.spec.job_id, job.spec.job_id);
                    assert!(
                        matches!(
                            event.checkpoint.state,
                            JobState::Queued | JobState::Running | JobState::Completed
                        ),
                        "SFace {:?}",
                        event.checkpoint
                    );
                    if event.checkpoint.completed == count {
                        wake.stop();
                    }
                },
            )
            .unwrap();
    };
    dispatch_until(&library, 1);
    assert_eq!(pending(&library), initial[1..]);
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    let resumed = library
        .reader()
        .unwrap()
        .next_background_job("sface")
        .unwrap()
        .unwrap();
    assert_eq!(resumed.spec.job_id, job.spec.job_id);
    assert_eq!(resumed.checkpoint.state, JobState::Queued);
    assert_eq!(resumed.checkpoint.completed, 1);
    assert_eq!(pending(&library), initial[1..]);
    let paused = library.pause_face_job(&job.spec.job_id).unwrap().unwrap();
    assert_eq!(paused.checkpoint.state, JobState::Paused);
    assert!(library
        .reader()
        .unwrap()
        .next_background_job("sface")
        .unwrap()
        .is_none());
    let ready = library.resume_face_job(&job.spec.job_id).unwrap().unwrap();
    assert_eq!(ready.checkpoint.completed, 1);
    dispatch_until(&library, total);
    assert!(pending(&library).is_empty());
    let finished = library
        .reader()
        .unwrap()
        .job(&job.spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(finished.checkpoint.state, JobState::Completed);
    assert_eq!(finished.checkpoint.total, Some(total));
    assert_eq!(finished.checkpoint.completed, total);
    assert_eq!(finished.attempts, total);
    if test_regions.is_some() {
        drop(library);
        let library = Library::open(&fixture.profile).unwrap();
        let mut expected: Vec<_> = initial.iter().map(|r| r.face_id.clone()).collect();
        expected.sort();
        let stored: Vec<String> = library.reader().unwrap().snapshot(|tx| {
            let mut query = tx.prepare(
                "SELECT face_id FROM face_embeddings WHERE generation=?1 AND length(vector)=512 ORDER BY face_id"
            )?;
            let rows = query.query_map([photo_finder_catalog::SFACE_GENERATION], |row| row.get(0))?;
            rows.collect()
        }).unwrap();
        assert_eq!(stored, expected);
        let mut observed = crate::worker::SFACE_TEST_FRAMES.lock().unwrap();
        let mut sizes = Vec::new();
        for id in expected {
            let frames = observed.remove(&id).unwrap();
            assert_eq!(frames.len(), 1);
            sizes.push(frames[0]);
        }
        let bytes: usize = sizes.iter().sum();
        println!("Trames SFace (octets, LF inclus) : {sizes:?}, total {bytes}");
        assert!(bytes > 65_536 && sizes.iter().all(|n| *n <= 65_536));
    }
    assert_eq!(source_manifest(&fixture.source), before);
    println!("SFace CPU : 1/{total} avant fermeture, {total}/{total} après reprise");
}

/// U04.1 : galerie, worker et catalogue partagent les mêmes cadres et révisions.
#[test]
#[ignore = "album de trois copies U04-A et runtime YuNet/SFace adjacent"]
fn proposes_known_person_from_application_previews() {
    check_scheduled_face_proposal(false);
}

#[test]
#[ignore = "album de trois copies U04-A et runtime YuNet/SFace adjacent"]
fn publishes_proposal_after_preencoded_confirmation() {
    check_scheduled_face_proposal(true);
}

#[test]
#[ignore = "copies formation/ciel et runtime RT-DETR adjacent"]
fn scheduled_objects_publish_after_opening() {
    check_scheduled_image_analysis(
        crate::worker::OBJECTS,
        Library::request_object_detection,
        |library, file| {
            let id = &file.photo_id;
            assert_eq!(
                library.object_job_state(id).ok().unwrap(),
                Some("completed")
            );
            let analysis =
                serde_json::to_value(library.object_regions(id).ok().unwrap().unwrap()).unwrap();
            let regions = analysis["regions"].as_array().unwrap();
            let count = match file.relative_path.as_str() {
                "formation.jpg" => 2,
                "empty-sky.jpg" => 0,
                other => panic!("Copie inattendue {other}"),
            };
            assert_eq!(regions.len(), count);
            assert!(regions.iter().all(|region| region["label_fr"] == "avion"));
        },
    );
}

#[test]
#[ignore = "copies SRC-002 et runtime SigLIP adjacent"]
fn scheduled_vectors_publish_after_opening() {
    let spec = crate::worker::IMAGE_VECTOR;
    check_scheduled_image_analysis(spec, Library::request_image_encoding, |library, file| {
        let analysis = library
            .reader()
            .unwrap()
            .gallery_primary_analysis(&file.photo_id, spec.kind, spec.model, spec.model_version)
            .unwrap()
            .unwrap();
        assert_eq!(analysis.content_id, file.content_id);
        let payload: serde_json::Value = serde_json::from_str(&analysis.payload_json).unwrap();
        let vector = payload["vector"].as_array().unwrap();
        assert_eq!(Some(vector.len()), spec.vector_dimension);
        let norm = vector
            .iter()
            .map(|value| value.as_f64().unwrap().powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((norm - 1.0).abs() <= 1e-3);
    });
}

fn check_scheduled_image_analysis(
    spec: crate::worker::AnalysisSpec<'static>,
    request: fn(&Library, &str) -> Result<(), crate::PublicError>,
    verify: impl Fn(&Library, &photo_finder_catalog::FileLocation),
) {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;

    let source = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("source");
    let before = source_manifest(&source);
    let temp = tempfile::tempdir().unwrap();
    let profile = temp.path().join("profile");
    let (library, writer) = Library::image_analysis_test_catalog(&profile, &source);
    drop(writer);
    let files = library
        .reader()
        .unwrap()
        .indexed_files("fixtures", source.to_str().unwrap())
        .unwrap();
    assert_eq!(files.len(), 2);
    let windows = serde_json::json!([{"day":"Mon","start":"22:00","end":"07:00"}]);
    library
        .save_background_schedule(true, Some(serde_json::from_value(windows).unwrap()))
        .unwrap();
    drop(library);

    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let library = Library::open_for_gallery(&profile, wake.clone(), |_| {}).unwrap();
    for photo in &files {
        request(&library, &photo.file.photo_id).ok().unwrap();
    }
    drop(library);
    let library = Library::open_for_gallery(&profile, wake.clone(), |_| {}).unwrap();
    request(&library, &files[0].file.photo_id).ok().unwrap();
    let opening = chrono::NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 0, 0)
        .unwrap();
    let mut first = true;
    let at_opening = std::cell::Cell::new(false);
    let mut completed = 0;
    library
        .dispatch_profile_face_jobs(
            dispatcher,
            || {
                if std::mem::take(&mut first) {
                    return opening - chrono::TimeDelta::milliseconds(20);
                }
                if !at_opening.replace(true) {
                    let jobs = library
                        .reader()
                        .unwrap()
                        .unfinished_jobs(Some(spec.kind))
                        .unwrap();
                    assert_eq!(jobs.len(), 2);
                    assert!(jobs
                        .iter()
                        .all(|job| job.attempts == 0 && job.checkpoint.state == JobState::Queued));
                    for photo in &files {
                        if spec == crate::worker::OBJECTS {
                            assert_eq!(
                                library.object_job_state(&photo.file.photo_id).ok().unwrap(),
                                Some("queued")
                            );
                        }
                        assert!(library
                            .reader()
                            .unwrap()
                            .gallery_primary_analysis(
                                &photo.file.photo_id,
                                spec.kind,
                                spec.model,
                                spec.model_version
                            )
                            .unwrap()
                            .is_none());
                    }
                }
                opening
            },
            |job| {
                assert!(at_opening.get());
                assert_eq!(job.spec.operation, spec.kind);
                assert_eq!(job.attempts, 1);
                if job.checkpoint.state != JobState::Running {
                    assert_eq!(job.checkpoint.state, JobState::Completed);
                    completed += 1;
                    if completed == 2 {
                        wake.stop();
                    }
                }
            },
        )
        .unwrap();
    drop(library);
    let library = Library::open(&profile).unwrap();
    for photo in files {
        verify(&library, &photo.file);
    }
    assert_eq!(source_manifest(&source), before);
}

fn check_scheduled_face_proposal(preencoded: bool) {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;
    use serde_json::json;
    use std::collections::BTreeMap;

    let album = PathBuf::from(std::env::var_os("PHOTO_FINDER_U04_ALBUM").unwrap());
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("copies");
    fs::create_dir(&source).unwrap();
    for name in ["img1.png", "img6.png", "img13.png"] {
        fs::copy(album.join(name), source.join(name)).unwrap();
    }
    let before = source_manifest(&source);
    let identity = RootRegistry::new(&[], &[])
        .unwrap()
        .prepare_local_source(&source)
        .unwrap()
        .catalog_key();
    let profile = tmp.path().join("profile");
    let library = Library::open(&profile).unwrap();
    let imported = library
        .import_with("album", &source, &identity, extract)
        .unwrap();
    assert_eq!(imported.created, 3);

    let mut faces = BTreeMap::new();
    for entry in library
        .reader()
        .unwrap()
        .indexed_files("album", source.to_str().unwrap())
        .unwrap()
    {
        let file = entry.file;
        library
            .analyze_faces(&file.photo_id)
            .unwrap_or_else(|e| panic!("{}", e.code()));
        let pending = library
            .reader()
            .unwrap()
            .pending_sface_regions(&file)
            .unwrap();
        assert_eq!(pending.len(), 1, "{}", file.relative_path);
        faces.insert(
            file.relative_path,
            (file.photo_id, pending[0].face_id.clone()),
        );
    }
    let windows = json!([{"day":"Mon","start":"22:00","end":"07:00"}]);
    library
        .save_background_schedule(true, Some(serde_json::from_value(windows).unwrap()))
        .unwrap();
    let (photo, face) = &faces["img1.png"];
    let name_reference = |library: &Library| {
        library
            .assign_face_person(
                photo,
                face,
                FacePersonChoice::Create {
                    display_name: "Léa".into(),
                },
            )
            .unwrap_or_else(|e| panic!("{}", e.code()))
    };
    let person = (!preencoded).then(|| name_reference(&library));

    drop(library);
    let library = Library::open(&profile).unwrap();
    let opening = chrono::NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 0, 0)
        .unwrap();
    let mut before_opening = true;
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let admitted = std::cell::Cell::new(false);
    let mut completed = 0;
    library
        .dispatch_profile_face_jobs(
            dispatcher,
            || {
                if std::mem::take(&mut before_opening) {
                    return opening - chrono::TimeDelta::milliseconds(20);
                }
                if !admitted.replace(true) {
                    let mut reader = library.reader().unwrap();
                    let queued = reader.unfinished_jobs(Some("sface")).unwrap();
                    assert_eq!(queued.len(), 3);
                    assert!(queued
                        .iter()
                        .all(|job| job.attempts == 0 && job.checkpoint.state == JobState::Queued));
                    assert!(reader.face_review_items().unwrap().is_empty());
                    if let Some(person) = &person {
                        assert_eq!(
                            &reader.person_options().unwrap()[0].person.person_id,
                            person
                        );
                    }
                }
                opening
            },
            |job| {
                assert!(admitted.get());
                assert_eq!(job.spec.operation, "sface");
                if matches!(job.checkpoint.state, JobState::Queued | JobState::Running) {
                    return;
                }
                assert_eq!(job.checkpoint.state, JobState::Completed);
                completed += 1;
                if completed == 3 {
                    wake.stop();
                }
            },
        )
        .unwrap();
    drop(library);

    let library = Library::open(&profile).unwrap();
    let person = person.unwrap_or_else(|| name_reference(&library));
    let read_face = |lib: &Library, name: &str| {
        let (photo, face) = &faces[name];
        let result = lib.face_detections(photo).ok().unwrap().unwrap();
        let data = serde_json::to_value(result).unwrap();
        assert_eq!(data["faces"][0]["face_id"], *face);
        data["faces"][0].clone()
    };
    let score_count = |lib: &Library| {
        lib.reader()
            .unwrap()
            .snapshot(|tx| {
                tx.query_row("SELECT count(*) FROM face_match_scores", [], |row| {
                    row.get::<_, i64>(0)
                })
            })
            .unwrap()
    };
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let mut tick = 0;
    library
        .dispatch_profile_face_jobs(
            dispatcher,
            || {
                tick += 1;
                match tick {
                    1 => opening - chrono::TimeDelta::milliseconds(20),
                    2 => {
                        let pending = library
                            .reader()
                            .unwrap()
                            .next_encoded_face_match()
                            .unwrap()
                            .unwrap();
                        assert_eq!(pending.attempts, 0);
                        assert_eq!(score_count(&library), 0);
                        assert_eq!(
                            read_face(&library, "img6.png")["proposed_person"],
                            json!(null)
                        );
                        assert!(library
                            .reader()
                            .unwrap()
                            .face_review_items()
                            .unwrap()
                            .is_empty());
                        assert!(library.dispatched_job_wait().unwrap().is_some());
                        opening
                    }
                    _ => panic!("le rapprochement aurait dû terminer en un lot"),
                }
            },
            |job| {
                assert_eq!(job.spec.operation, "face-match");
                if job.checkpoint.state == JobState::Completed {
                    assert_eq!(job.checkpoint.completed, 2);
                    assert_eq!(job.checkpoint.total, Some(2));
                    wake.stop();
                }
            },
        )
        .unwrap();
    let check_review = |library: &Library| {
        let items = library.reader().unwrap().face_review_items().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].face_id, faces["img6.png"].1);
        assert_eq!(items[0].display_name, "Léa");
    };
    check_review(&library);
    drop(library);
    let library = Library::open(&profile).unwrap();
    check_review(&library);
    assert_eq!(score_count(&library), 2);
    let lea = json!({"person_id":person, "display_name":"Léa"});
    let second = read_face(&library, "img6.png");
    assert_eq!(second["proposed_person"], lea);
    assert_eq!(second["confirmed_person"], json!(null));
    assert_eq!(
        read_face(&library, "img13.png")["proposed_person"],
        json!(null)
    );
    let (photo, face) = &faces["img6.png"];
    library
        .assign_face_person(
            photo,
            face,
            FacePersonChoice::Existing { person_id: person },
        )
        .ok()
        .unwrap();
    drop(library);
    let reopened = Library::open(&profile).unwrap();
    for name in ["img1.png", "img6.png"] {
        let entry = read_face(&reopened, name);
        assert_eq!(entry["confirmed_person"], lea);
        assert_eq!(entry["proposed_person"], json!(null));
    }
    assert_eq!(
        read_face(&reopened, "img13.png")["confirmed_person"],
        json!(null)
    );
    assert_eq!(source_manifest(&source), before);
}

/// U03-S/T/U : pause persistante entre deux lots YuNet sur un album déjà importé.
#[test]
#[ignore = "copies Apollo et ISS dans PHOTO_FINDER_U03_COPIES, runtime YuNet adjacent"]
fn resumes_imported_face_copies_after_reopen() {
    let fixture = face_copies_fixture();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    let imported = library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    assert_eq!(imported.created, 2);
    let indexed = |library: &Library| {
        library
            .reader()
            .unwrap()
            .indexed_files("album", fixture.source.to_str().unwrap())
            .unwrap()
    };
    let files = indexed(&library);
    assert_eq!(files.len(), 2);
    let portrait = &files
        .iter()
        .find(|f| f.file.relative_path == "fixture.jpg")
        .unwrap()
        .file
        .photo_id;
    let pending = |library: &Library| {
        let current = indexed(library);
        assert_eq!(current.len(), 2);
        current
            .into_iter()
            .filter_map(|entry| {
                let id = entry.file.photo_id;
                library
                    .face_detections(&id)
                    .unwrap_or_else(|e| panic!("{}", e.code()))
                    .is_none()
                    .then_some(id)
            })
            .collect::<Vec<_>>()
    };
    use crate::background_policy::BackgroundPolicy;
    use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
    use crate::worker::scheduler::BackgroundDispatcher;
    use chrono::{NaiveDate, TimeDelta, Weekday};
    use photo_finder_catalog::{JobState, StoredJob};

    let dispatch_one = |library: &Library, expected: &StoredJob| {
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        let opening = NaiveDate::from_ymd_opt(2026, 12, 21)
            .unwrap()
            .and_hms_opt(22, 0, 0)
            .unwrap();
        let window = WeeklyWindow::new(
            Weekday::Mon,
            opening.time(),
            (opening + TimeDelta::hours(1)).time(),
        )
        .unwrap();
        let mut policy = BackgroundPolicy::Hours(WeeklySchedule::new(vec![window]).unwrap());
        let mut calls = 0;
        library
            .dispatch_face_jobs(
                dispatcher,
                &mut policy,
                || {
                    calls += 1;
                    match calls {
                        1 => opening - TimeDelta::milliseconds(20),
                        2 => {
                            assert_eq!(
                                library
                                    .reader()
                                    .unwrap()
                                    .job(&expected.spec.job_id)
                                    .unwrap()
                                    .as_ref(),
                                Some(expected)
                            );
                            opening
                        }
                        3 => {
                            wake.stop();
                            opening
                        }
                        _ => panic!("réveil inattendu"),
                    }
                },
                |_| {},
            )
            .unwrap();
        assert_eq!(calls, 3);
        let result = library
            .reader()
            .unwrap()
            .job(&expected.spec.job_id)
            .unwrap()
            .unwrap();
        assert_eq!(result.checkpoint.state, JobState::Completed);
        assert_eq!(result.checkpoint.completed, 1);
        assert_eq!(result.attempts, 1);
    };
    let wake = BackgroundDispatcher::default().waker();
    let enqueue_page = |library: &Library, after: Option<&str>| {
        library
            .enqueue_missing_face_page("album", after, std::num::NonZeroU16::MIN, &wake)
            .unwrap()
    };
    let queued_jobs = || {
        library
            .reader()
            .unwrap()
            .jobs_by_state(
                JobState::Queued,
                None,
                std::num::NonZeroU16::new(3).unwrap(),
            )
            .unwrap()
    };
    assert_eq!(pending(&library).len(), 2);
    let movie = &files
        .iter()
        .find(|f| f.file.relative_path == "movie.jpg")
        .unwrap()
        .file
        .photo_id;
    let mut expected = [portrait.clone(), movie.clone()];
    expected.sort();
    assert!(library
        .enqueue_missing_face_page("another-album", None, std::num::NonZeroU16::MIN, &wake)
        .unwrap()
        .is_none());
    let cursor = enqueue_page(&library, None).unwrap();
    assert_eq!(cursor, expected[0]);
    assert_eq!(queued_jobs().len(), 1);
    let last = enqueue_page(&library, Some(&cursor)).unwrap();
    assert_eq!(last, expected[1]);
    assert!(enqueue_page(&library, Some(&last)).is_none());
    let mut queued = queued_jobs();
    assert_eq!(queued.len(), 2);
    let portrait_file = &files
        .iter()
        .find(|f| &f.file.photo_id == portrait)
        .unwrap()
        .file
        .file_id;
    let first_job = queued.remove(
        queued
            .iter()
            .position(|j| &j.spec.target_id == portrait_file)
            .unwrap(),
    );
    let second = queued.pop().unwrap();
    let paused = library
        .pause_face_job(&second.spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(paused.checkpoint.state, JobState::Paused);
    assert_eq!(paused.checkpoint.completed, 0);
    assert_eq!(paused.checkpoint.total, Some(1));
    assert_eq!(paused.attempts, 0);
    dispatch_one(&library, &first_job);
    assert!(library
        .reader()
        .unwrap()
        .next_background_job("faces")
        .unwrap()
        .is_none());
    let first =
        serde_json::to_value(library.face_detections(portrait).ok().flatten().unwrap()).unwrap();
    assert_eq!(first["faces"].as_array().unwrap().len(), 3);
    assert_eq!(source_manifest(&fixture.source), before);
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    assert!(enqueue_page(&library, None).is_none());
    let remaining = pending(&library);
    assert_eq!(remaining.len(), 1);
    assert_ne!(&remaining[0], portrait);
    assert_eq!(&remaining[0], movie);
    assert_eq!(
        library
            .reader()
            .unwrap()
            .job(&paused.spec.job_id)
            .unwrap()
            .as_ref(),
        Some(&paused)
    );
    let resumed = library
        .resume_face_job(&paused.spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(resumed.sequence, paused.sequence + 1);
    assert_eq!(resumed.attempts, 0);
    dispatch_one(&library, &resumed);
    assert!(library
        .reader()
        .unwrap()
        .next_background_job("faces")
        .unwrap()
        .is_none());
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    assert!(pending(&library).is_empty());
    let stored = library
        .face_detections(portrait)
        .unwrap_or_else(|e| panic!("{}", e.code()))
        .unwrap();
    assert_eq!(serde_json::to_value(stored).unwrap(), first);
    assert_eq!(source_manifest(&fixture.source), before);
}

#[test]
#[ignore = "nécessite le worker-runtime YuNet adjacent au binaire de test Windows"]
fn probe_yunet_viewer_on_installed_runtime() {
    let f = Fixture::with_image(include_bytes!("../tests/fixtures/scrfd-two-cells.jpg"));
    let before = source_manifest(&f.source);
    let lib = Library::open(&f.profile).unwrap();
    lib.import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let file = lib
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .remove(0)
        .file;
    lib.analyze_faces(&file.photo_id)
        .map_err(|error| error.code().to_owned())
        .unwrap();
    assert!(matches!(lib.face_detections(&file.photo_id), Ok(Some(_))));
    assert_eq!(before, source_manifest(&f.source));
}

#[test]
fn viewer_reads_the_same_face_ids_after_analysis_and_reopen() {
    use photo_finder_catalog::{Analysis, CatalogChange};
    use serde_json::json;

    let fixture = Fixture::new();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("one", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let file = library
        .reader()
        .unwrap()
        .indexed_files("one", fixture.source.to_str().unwrap())
        .unwrap()
        .remove(0)
        .file;
    let photo = &file.photo_id;
    assert!(matches!(library.face_detections(photo), Ok(None)));

    let point = json!({"x":0.2,"y":0.3});
    let face = |x: f64| {
        json!({"x":x, "y":0.1, "width":0.25, "height":0.4, "score":0.9,
        "landmarks":{"right_eye":point,"left_eye":point,"nose":point,"right_mouth":point,"left_mouth":point}})
    };
    let analysis = Analysis {
        analysis_id: "fixture-faces".into(),
        content_id: file.content_id.clone(),
        kind: "faces".into(),
        model_id: "yunet".into(),
        model_version: "2023mar".into(),
        payload_json: {
            let mut first = face(0.1);
            first["quality"] = json!({"min_side_px":24.0,"laplacian_variance":0.0});
            let mut second = face(0.6);
            second["quality"] = json!({"min_side_px":60.0,"laplacian_variance":95.0});
            json!({"faces":[first,second]}).to_string()
        },
    };
    CatalogWriter::configure(library.storage.open_writer().unwrap())
        .unwrap()
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &file,
            analysis: &analysis,
        }])
        .unwrap();
    // Une publication hors file satisfait aussi le rattrapage de cette revision.
    let wake = crate::worker::scheduler::BackgroundDispatcher::default().waker();
    assert!(library
        .enqueue_missing_face_page("one", None, std::num::NonZeroU16::MIN, &wake)
        .unwrap()
        .is_none());
    let analyze =
        |lib: &Library| serde_json::to_value(lib.analyze_faces(photo).ok().unwrap()).unwrap();
    let read = |lib: &Library| {
        serde_json::to_value(lib.face_detections(photo).ok().unwrap().unwrap()).unwrap()
    };
    let result = analyze(&library);
    let faces = result["faces"].as_array().unwrap();
    assert_eq!(faces.len(), 2);
    for (detected, x) in faces.iter().zip([0.1, 0.6]) {
        assert_eq!(detected["x"], x);
        let stored_id: String = library.reader().unwrap().snapshot(|db| {
            db.query_row("SELECT face_id FROM face_regions WHERE file_id = ?1 AND file_revision = ?2 AND x = ?3",
                (&file.file_id, file.revision, x), |row| row.get(0))
        }).unwrap();
        assert_eq!(detected["face_id"], stored_id);
    }
    assert_ne!(faces[0]["face_id"], faces[1]["face_id"]);
    assert_eq!(
        faces[0]["quality"],
        json!({"min_side_px":24.0,"laplacian_variance":0.0})
    );
    assert_eq!(
        faces[1]["quality"],
        json!({"min_side_px":60.0,"laplacian_variance":95.0})
    );
    assert_eq!(read(&library), result);
    let mut writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
    writer
        .write(|tx| {
            tx.execute_batch(
                "INSERT INTO people (person_id, display_name) VALUES ('one','Camille')",
            )
        })
        .unwrap();
    drop(writer);
    let mut expected = result.clone();
    let options =
        |lib: &Library| serde_json::to_value(lib.face_person_options().ok().unwrap()).unwrap();
    assert_eq!(
        options(&library),
        json!([{"person_id":"one","display_name":"Camille","portrait":null}])
    );
    let choices = [
        json!({"kind":"existing","person_id":"one"}),
        json!({"kind":"create","display_name":" Camille "}),
    ];
    for (index, choice) in choices.into_iter().enumerate() {
        assert_eq!(faces[index].get("confirmed_person"), Some(&json!(null)));
        let person_id = library
            .assign_face_person(
                photo,
                faces[index]["face_id"].as_str().unwrap(),
                serde_json::from_value(choice).unwrap(),
            )
            .ok()
            .unwrap();
        assert_eq!(person_id == "one", index == 0);
        expected["faces"][index]["confirmed_person"] =
            json!({"person_id":person_id, "display_name":"Camille"});
        assert_eq!(read(&library), expected);
    }
    drop(library);
    let reopened = Library::open(&fixture.profile).unwrap();
    assert_eq!(read(&reopened), expected);
    assert_eq!(analyze(&reopened), expected);
    let people = options(&reopened);
    let people = people.as_array().unwrap();
    assert_eq!(people.len(), 2);
    for face in expected["faces"].as_array().unwrap() {
        let person = &face["confirmed_person"];
        let option = people
            .iter()
            .find(|p| p["person_id"] == person["person_id"])
            .unwrap();
        assert_eq!(option["display_name"], "Camille");
        assert_eq!(
            option["portrait"],
            json!({
                "photo_id": photo, "x": face["x"], "y": face["y"],
                "width": face["width"], "height": face["height"]
            })
        );
    }
    let second_face = faces[1]["face_id"].as_str().unwrap();
    let correction = json!({
        "kind": "reassign",
        "previous_person_id": expected["faces"][1]["confirmed_person"]["person_id"],
        "person_id": "one"
    });
    let correct = || {
        reopened.assign_face_person(
            photo,
            second_face,
            serde_json::from_value(correction.clone()).unwrap(),
        )
    };
    assert_eq!(correct().ok().unwrap(), "one");
    assert_eq!(correct().unwrap_err().code(), "REVISION_CONFLICT");
    expected["faces"][1]["confirmed_person"] = expected["faces"][0]["confirmed_person"].clone();
    drop(reopened);
    let corrected = Library::open(&fixture.profile).unwrap();
    assert_eq!(read(&corrected), expected);
    assert_eq!(before, source_manifest(&fixture.source));
}

#[test]
fn faces_report_unreadable_preview_before_starting_inference() {
    let image = include_bytes!("../tests/fixtures/exiftool-qualification.jpg");
    let f = Fixture::with_image(&image[..image.len() - 2]);
    let before = source_manifest(&f.source);
    let library = Library::open(&f.profile).unwrap();
    library
        .import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let photo = library
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    let error = library.analyze_faces(&photo).err().expect("truncated JPEG");
    assert_eq!(error.code(), "PREVIEW_UNREADABLE");
    assert!(library.face_detections(&photo).ok().unwrap().is_none());
    assert_eq!(before, source_manifest(&f.source));
}

/// SEC-011 : le manifeste des copies reste identique après import, rendu, analyse et corrections.
#[test]
fn sec011_source_manifest_is_unchanged_by_every_user_flow() {
    let image = include_bytes!("../tests/fixtures/exiftool-qualification.jpg");
    let f = Fixture::with_image(image);
    fs::create_dir(f.source.join("sous-dossier")).unwrap();
    fs::write(f.source.join("sous-dossier").join("copie.jpg"), image).unwrap();
    let before = source_manifest(&f.source);

    let library = Library::open(&f.profile).unwrap();
    library
        .import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let mut reader = library.reader().unwrap();
    let photo = reader
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    library.thumbnail(&photo).unwrap();
    library.preview(&photo).unwrap();
    // Sans worker-runtime à côté du binaire de test, l'analyse échoue après la lecture de l'original.
    // L'inférence réelle est couverte par les recettes ignorées de worker/windows.rs.
    let _ = library.analyze_objects(&photo);
    let _ = library.analyze_faces(&photo);
    let details = reader.gallery_photo_details(&photo).unwrap().unwrap();
    let tagged = library
        .edit_personal_tag(&photo, details.annotation_revision, "Rivière", true)
        .unwrap();
    library
        .set_personal_text(&photo, tagged.annotation_revision, "Note")
        .unwrap();
    library
        .import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    drop(reader);
    drop(library);

    assert_eq!(source_manifest(&f.source), before);
}

impl Library {
    /// Indexe les deux copies immuables de la recette dans un profil de test neuf.
    pub(crate) fn image_analysis_test_catalog(
        profile: &Path,
        source: &Path,
    ) -> (Self, CatalogWriter) {
        let library = Self::open(profile).unwrap();
        let identity = library
            .registry
            .lock()
            .unwrap()
            .prepare_local_source(source)
            .unwrap()
            .catalog_key();
        assert_eq!(
            library
                .import_with("fixtures", source, &identity, extract)
                .unwrap()
                .created,
            2
        );
        let writer = CatalogWriter::configure(library.storage.open_writer().unwrap()).unwrap();
        (library, writer)
    }
}

#[test]
fn import_allows_tag_and_job_pause_during_extraction() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;
    use std::{num::NonZeroU16, time::Instant};

    let recipe = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("target/recipe-u06.6")
        .join(uuid::Uuid::new_v4().to_string());
    fs::create_dir_all(&recipe).unwrap();
    let image = include_bytes!("../tests/fixtures/exiftool-qualification.jpg");
    let existing = Fixture::with_image_at(recipe.join("existing"), &[255, 216, 255, 224, 1]);
    let incoming = Fixture::with_image_at(recipe.join("incoming"), image);
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let root = setup.writable_root(&incoming.source).unwrap();
    for name in ["second.jpg", "third.jpg"] {
        create_output(&root, name)
            .unwrap()
            .write_all(image)
            .unwrap();
    }
    drop(root);
    let manifests = || {
        (
            source_manifest(&existing.source),
            source_manifest(&incoming.source),
        )
    };
    let before = manifests();

    let seed = |profile: &Path| {
        let library = Library::open(profile).unwrap();
        library
            .import_with("existing", &existing.source, &existing.identity, extract)
            .unwrap();
        library
            .enqueue_imported_face_jobs(&BackgroundDispatcher::default().waker())
            .unwrap();
        library
    };
    let baseline = seed(&recipe.join("baseline-profile"))
        .import_with("incoming", &incoming.source, &incoming.identity, extract)
        .unwrap();
    assert_eq!((baseline.created, baseline.issues), (3, 0));

    let library = seed(&existing.profile);
    let mut reader = library.reader().unwrap();
    let job = reader
        .jobs_by_state(JobState::Queued, None, NonZeroU16::MIN)
        .unwrap()
        .pop()
        .unwrap();
    let photo_id = reader
        .indexed_files("existing", existing.source.to_str().unwrap())
        .unwrap()
        .pop()
        .unwrap()
        .file
        .photo_id;
    let revision = reader
        .gallery_photo_details(&photo_id)
        .unwrap()
        .unwrap()
        .annotation_revision;

    let report = thread::scope(|scope| {
        let (entered, extracting) = mpsc::channel();
        let (resume, waiting) = mpsc::channel::<()>();
        let library = &library;
        let incoming = &incoming;
        let import = scope.spawn(move || {
            let mut entered = Some(entered);
            library.import_with(
                "incoming",
                &incoming.source,
                &incoming.identity,
                |src, size, date| {
                    if let Some(entered) = entered.take() {
                        entered.send(()).unwrap();
                        let _ = waiting.recv();
                    }
                    extract(src, size, date)
                },
            )
        });
        extracting.recv_timeout(Duration::from_secs(10)).unwrap();
        let (finished, edits) = mpsc::channel();
        let photo_id = &photo_id;
        let job_id = &job.spec.job_id;
        scope.spawn(move || {
            let start = Instant::now();
            let tag = library.edit_personal_tag(photo_id, revision, "U06.6", true);
            let tag_time = start.elapsed();
            let start = Instant::now();
            let pause = library.pause_face_job(job_id);
            let pause_time = start.elapsed();
            let _ = finished.send((tag, tag_time, pause, pause_time));
        });
        let edits = edits.recv_timeout(Duration::from_secs(2));
        drop(resume);
        let report = import.join().unwrap().unwrap();
        let (tag, tag_time, pause, pause_time) =
            edits.expect("tag and pause must finish while extraction is blocked");
        eprintln!("U06.6: tag {tag_time:?}, pause {pause_time:?}, report {report:?}");
        assert!(tag_time < Duration::from_secs(1), "tag: {tag_time:?}");
        assert!(pause_time < Duration::from_secs(1), "pause: {pause_time:?}");
        assert_eq!(tag.unwrap().personal_keywords, ["U06.6"]);
        assert_eq!(pause.unwrap().unwrap().checkpoint.state, JobState::Paused);
        report
    });

    assert_eq!(
        serde_json::to_value(report).unwrap(),
        serde_json::to_value(baseline).unwrap()
    );
    assert_eq!(
        reader
            .gallery_photo_details(&photo_id)
            .unwrap()
            .unwrap()
            .personal_keywords,
        ["U06.6"]
    );
    assert_eq!(
        reader
            .job(&job.spec.job_id)
            .unwrap()
            .unwrap()
            .checkpoint
            .state,
        JobState::Paused
    );
    assert_eq!(manifests(), before);
}

#[test]
fn scoped_import_excludes_siblings_and_preserves_existing_entries() {
    let image = include_bytes!("../tests/fixtures/exiftool-qualification.jpg");
    let f = Fixture::with_image(image);
    let a = f.source.join("A");
    let b = f.source.join("B");
    let skipped = a.join("Skip");
    let setup = RootRegistry::new(&[], &[]).unwrap();
    for dir in [&a, &b, &skipped] {
        setup.ensure_application_directory(dir).unwrap();
        let root = setup.writable_root(dir).unwrap();
        create_output(&root, "copy.jpg")
            .unwrap()
            .write_all(image)
            .unwrap();
    }
    let lib = Library::open(&f.profile).unwrap();
    let scope = FolderScope::new([("A".into(), true), ("A/Skip".into(), false)]).unwrap();
    let mut progress = Vec::new();
    let report = lib
        .import_with_scope(
            "one",
            &f.source,
            &f.identity,
            Some(&scope),
            extract,
            |report| {
                progress.push(report.clone());
            },
        )
        .unwrap();
    assert_eq!((report.created, report.issues), (1, 0));
    assert!(progress
        .iter()
        .any(|entry| !entry.indexing && entry.discovered == 1));
    let finished = progress.last().unwrap();
    assert!(finished.indexing);
    assert_eq!((finished.examined, finished.indexed_folders), (1, 1));
    assert!(lib.catalog_bytes().unwrap() > 0);
    let read = || {
        lib.reader()
            .unwrap()
            .indexed_files("one", f.source.to_str().unwrap())
            .unwrap()
    };
    let files = read();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file.relative_path, "A/copy.jpg");
    let photo_id = files[0].file.photo_id.clone();
    let scope = FolderScope::new([("B".into(), true)]).unwrap();
    let report = lib
        .import_with_scope("one", &f.source, &f.identity, Some(&scope), extract, |_| {})
        .unwrap();
    assert_eq!((report.created, report.missing), (1, Some(0)));
    let files = read();
    assert_eq!(files.len(), 2);
    assert!(files.iter().any(|file| file.file.photo_id == photo_id));
    let mut registry = RootRegistry::new(&[], &[]).unwrap();
    registry.add_source(&f.source).unwrap();
    assert_eq!(
        registry
            .child_directories(&f.source, Path::new(""))
            .unwrap(),
        vec!["A", "B"]
    );
    assert_eq!(
        registry
            .child_directories(&f.source, Path::new("A"))
            .unwrap(),
        vec!["Skip"]
    );
    for dir in [a, b, skipped] {
        assert_eq!(fs::read(dir.join("copy.jpg")).unwrap(), image);
        assert_eq!(
            fs::read_dir(dir)
                .unwrap()
                .filter(|entry| entry.as_ref().unwrap().file_type().unwrap().is_file())
                .count(),
            1
        );
    }
}

#[test]
#[ignore = "runtime de recette adjacent avec YuNet et le graphe scrfd_rgb_probe.onnx"]
fn configured_scrfd_detects_and_restores_corrected_regions() {
    use serde_json::json;
    let f = Fixture::with_image(include_bytes!("../tests/fixtures/scrfd-two-cells.jpg"));
    fs::write(
        f.source.join("witness.jpg"),
        include_bytes!("../tests/fixtures/grid-orientation-6.jpg"),
    )
    .unwrap();
    let before = source_manifest(&f.source);
    let lib = Library::open(&f.profile).unwrap();
    lib.import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let files = lib
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap();
    assert_eq!(files.len(), 2);
    let photo = &files
        .iter()
        .find(|entry| entry.file.relative_path == "fixture.jpg")
        .unwrap()
        .file
        .photo_id;
    let witness = &files
        .iter()
        .find(|entry| entry.file.relative_path == "witness.jpg")
        .unwrap()
        .file
        .photo_id;
    let analyze = |lib: &Library| {
        serde_json::to_value(lib.analyze_faces(photo).map_err(|e| e.code()).unwrap()).unwrap()
    };
    assert_eq!(analyze(&lib)["faces"], json!([]));
    let config = f.profile.join("face-engine.json");
    let configure = |digest: &str| {
        fs::write(
            &config,
            json!({"engine":"insightface","scrfd_sha256":digest}).to_string(),
        )
        .unwrap()
    };
    configure(&"0".repeat(64));
    assert_eq!(
        lib.analyze_faces(photo).err().unwrap().code(),
        "VERSION_MISMATCH"
    );
    assert!(lib.face_detections(photo).ok().unwrap().is_none());
    configure("289618d96683353c97bd9da427346ce128b0f0db7af2288bbfc3c1c237c13dd4");
    assert!(lib.face_detections(photo).ok().unwrap().is_none());
    lib.rescan_photo_faces(photo)
        .map_err(|error| error.code())
        .unwrap();
    let result = serde_json::to_value(
        lib.face_detections(photo)
            .map_err(|error| error.code())
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let faces = result["faces"].as_array().unwrap();
    assert_eq!(faces.len(), 2);
    let first = faces[0]["face_id"].as_str().unwrap();
    let second = faces[1]["face_id"].as_str().unwrap();
    lib.assign_face_person(
        photo,
        first,
        serde_json::from_value(json!({"kind":"create","display_name":"Camille"})).unwrap(),
    )
    .map_err(|e| e.code())
    .unwrap();
    lib.hide_unconfirmed_face(photo, second, None)
        .map_err(|e| e.code())
        .unwrap();
    drop(lib);
    let reopened = Library::open(&f.profile).unwrap();
    reopened
        .rescan_photo_faces(photo)
        .map_err(|error| error.code())
        .unwrap();
    assert!(reopened
        .face_detections(witness)
        .map_err(|error| error.code())
        .unwrap()
        .is_none());
    let corrected = analyze(&reopened);
    assert_eq!(corrected["faces"].as_array().unwrap().len(), 1);
    assert_eq!(corrected["faces"][0]["face_id"], first);
    assert_eq!(
        corrected["faces"][0]["confirmed_person"]["display_name"],
        "Camille"
    );
    fs::write(config, r#"{"engine":"opencv"}"#).unwrap();
    let previous = analyze(&reopened);
    assert_eq!(previous["faces"], json!([]));
    assert_eq!(previous["prior_confirmations"][0]["face_id"], first);
    assert_eq!(before, source_manifest(&f.source));
}

#[test]
#[ignore = "runtime de recette adjacent avec le graphe scrfd_rgb_probe.onnx"]
fn queued_face_detection_keeps_its_generation_after_profile_switch() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;

    const VERSION: &str = "289618d96683353c97bd9da427346ce128b0f0db7af2288bbfc3c1c237c13dd4";
    let f = Fixture::with_image(include_bytes!("../tests/fixtures/scrfd-two-cells.jpg"));
    let before = source_manifest(&f.source);
    let config = f.profile.join("face-engine.json");
    let lib = Library::open(&f.profile).unwrap();
    lib.import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let file = lib
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .remove(0)
        .file;
    let scrfd = serde_json::json!({"engine":"insightface","scrfd_sha256":VERSION}).to_string();
    fs::write(&config, &scrfd).unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    lib.enqueue_imported_face_jobs(&wake).unwrap();
    let queued = lib
        .reader()
        .unwrap()
        .next_background_job("faces")
        .unwrap()
        .unwrap();
    assert_eq!(queued.spec.configuration, format!("scrfd/{VERSION}/cpu"));
    let explicit = lib
        .enqueue_face_detection(&file.photo_id, &wake)
        .map_err(|e| e.code())
        .unwrap();
    assert_eq!(explicit.spec.job_id, queued.spec.job_id);
    fs::write(&config, r#"{"engine":"opencv"}"#).unwrap();
    drop(lib);

    let lib = Library::open(&f.profile).unwrap();
    lib.dispatch_profile_face_jobs_with_sampler(
        dispatcher,
        || chrono::Local::now().naive_local(),
        |job| {
            assert_eq!(job.spec.job_id, queued.spec.job_id);
            if job.checkpoint.state != JobState::Running {
                assert_eq!(job.checkpoint.state, JobState::Completed);
                wake.stop();
            }
        },
        |_, _, _, _| None,
    )
    .unwrap();
    assert!(lib
        .face_detections(&file.photo_id)
        .map_err(|e| e.code())
        .unwrap()
        .is_none());
    fs::write(config, scrfd).unwrap();
    let result = lib
        .face_detections(&file.photo_id)
        .map_err(|e| e.code())
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::to_value(result).unwrap()["faces"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(source_manifest(&f.source), before);
}

#[test]
#[ignore = "runtime CPU adjacent avec les graphes de recette SCRFD et ArcFace"]
fn configured_scrfd_regions_receive_versioned_arcface_embeddings() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::JobState;
    const SCRFD: &str = "289618d96683353c97bd9da427346ce128b0f0db7af2288bbfc3c1c237c13dd4";
    const ARCFACE: &str = "c84b93ab784f4956078d6e5a9d77979696408fc8572b8f422563c30902c6e60d";
    let f = Fixture::with_image(include_bytes!("../tests/fixtures/scrfd-two-cells.jpg"));
    let before = source_manifest(&f.source);
    let lib = Library::open(&f.profile).unwrap();
    lib.import_with("one", &f.source, &f.identity, extract)
        .unwrap();
    let file = lib
        .reader()
        .unwrap()
        .indexed_files("one", f.source.to_str().unwrap())
        .unwrap()
        .remove(0)
        .file;
    let config = f.profile.join("face-engine.json");
    fs::write(
        &config,
        serde_json::json!({"engine":"insightface","scrfd_sha256":SCRFD,"arcface_sha256":ARCFACE})
            .to_string(),
    )
    .unwrap();
    let frames = serde_json::to_value(
        lib.analyze_faces(&file.photo_id)
            .map_err(|e| e.code())
            .unwrap(),
    )
    .unwrap();
    let faces = frames["faces"].as_array().unwrap();
    assert_eq!(faces.len(), 2);
    lib.analyze_faces(&file.photo_id)
        .map_err(|e| e.code())
        .unwrap();
    assert_eq!(
        lib.reader()
            .unwrap()
            .unfinished_jobs(Some("arcface"))
            .unwrap()
            .len(),
        2
    );
    fs::write(&config, r#"{"engine":"opencv"}"#).unwrap();
    drop(lib);
    let run_one = |lib: &Library| {
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        lib.dispatch_profile_face_jobs_with_sampler(
            dispatcher,
            || chrono::Local::now().naive_local(),
            |job| {
                assert_eq!(job.spec.operation, "arcface");
                if job.checkpoint.state != JobState::Running {
                    assert_eq!(job.checkpoint.state, JobState::Completed);
                    wake.stop();
                }
            },
            |_, _, _, _| None,
        )
        .unwrap();
    };
    let lib = Library::open(&f.profile).unwrap();
    run_one(&lib);
    assert_eq!(count(&mut lib.reader().unwrap(), "arcface_embeddings"), 1);
    drop(lib);
    let lib = Library::open(&f.profile).unwrap();
    run_one(&lib);
    let mut reader = lib.reader().unwrap();
    assert_eq!(count(&mut reader, "arcface_embeddings"), 2);
    for face in faces {
        let vector: Vec<u8> = reader.snapshot(|tx| tx.query_row(
            "SELECT vector FROM arcface_embeddings WHERE face_id=?1 AND lower(hex(weights_sha256))=?2 AND alignment_version=?3",
            (face["face_id"].as_str().unwrap(),ARCFACE,photo_finder_catalog::ARCFACE_ALIGNMENT),|row| row.get(0)
        )).unwrap();
        assert_eq!(vector.len(), 512 * 4);
        let values: Vec<_> = vector
            .as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| f32::from_le_bytes(*bytes))
            .collect();
        assert!(values.iter().all(|v| v.is_finite()));
        assert!(values.iter().any(|v| *v != 0.0));
    }
    fs::write(&config, serde_json::json!({"engine":"insightface","scrfd_sha256":SCRFD,"arcface_sha256":"0".repeat(64)}).to_string()).unwrap();
    lib.analyze_faces(&file.photo_id)
        .map_err(|e| e.code())
        .unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    lib.dispatch_profile_face_jobs_with_sampler(
        dispatcher,
        || chrono::Local::now().naive_local(),
        |job| {
            if job.checkpoint.state != JobState::Running {
                assert_eq!(job.checkpoint.state, JobState::Failed);
                wake.stop();
            }
        },
        |_, _, _, _| None,
    )
    .unwrap();
    assert_eq!(count(&mut reader, "arcface_embeddings"), 2);
    assert_eq!(before, source_manifest(&f.source));
}

#[test]
#[ignore = "runtime CPU adjacent avec les graphes de recette SCRFD et ArcFace"]
fn configured_scrfd_import_and_cache_queue_arcface_once() {
    use crate::worker::scheduler::BackgroundDispatcher;
    use photo_finder_catalog::{JobState, ARCFACE_ALIGNMENT};

    const SCRFD: &str = "289618d96683353c97bd9da427346ce128b0f0db7af2288bbfc3c1c237c13dd4";
    const ARCFACE: &str = "c84b93ab784f4956078d6e5a9d77979696408fc8572b8f422563c30902c6e60d";
    let run_one = |library: &Library, operation: &str| {
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        library
            .dispatch_profile_face_jobs_with_sampler(
                dispatcher,
                || chrono::Local::now().naive_local(),
                |job| {
                    assert_eq!(job.spec.operation, operation);
                    if job.checkpoint.state != JobState::Running {
                        assert_eq!(job.checkpoint.state, JobState::Completed);
                        wake.stop();
                    }
                },
                |_, _, _, _| None,
            )
            .unwrap();
    };
    for cached in [false, true] {
        let f = Fixture::with_image(include_bytes!("../tests/fixtures/scrfd-two-cells.jpg"));
        let before = source_manifest(&f.source);
        let config = f.profile.join("face-engine.json");
        let configure = |weights: Option<&str>| {
            fs::write(
                &config,
                serde_json::json!({"engine":"insightface","scrfd_sha256":SCRFD,"arcface_sha256":weights})
                    .to_string(),
            )
            .unwrap();
        };
        let switch_to_opencv = || fs::write(&config, r#"{"engine":"opencv"}"#).unwrap();
        let wake = BackgroundDispatcher::default().waker();
        let lib = Library::open_for_gallery(&f.profile, wake.clone(), |_| {}).unwrap();
        configure((!cached).then_some(ARCFACE));
        lib.import_with("one", &f.source, &f.identity, extract)
            .unwrap();
        let jobs = |lib: &Library, operation| {
            lib.reader()
                .unwrap()
                .unfinished_jobs(Some(operation))
                .unwrap()
        };
        let detection = jobs(&lib, "faces");
        assert_eq!(detection.len(), 1);
        assert_eq!(
            detection[0].spec.configuration,
            if cached {
                format!("scrfd/{SCRFD}/cpu")
            } else {
                format!("scrfd/{SCRFD}/cpu/{ARCFACE}/{ARCFACE_ALIGNMENT}")
            }
        );
        lib.import_with("one", &f.source, &f.identity, extract)
            .unwrap();
        assert_eq!(jobs(&lib, "faces")[0].spec.job_id, detection[0].spec.job_id);
        assert_eq!(jobs(&lib, "faces").len(), 1);
        switch_to_opencv();
        drop(lib);

        let lib = Library::open_for_gallery(&f.profile, wake.clone(), |_| {}).unwrap();
        run_one(&lib, "faces");
        if cached {
            assert!(jobs(&lib, "arcface").is_empty());
            configure(Some(ARCFACE));
            lib.analyze_new_faces().unwrap();
        }
        let queued = jobs(&lib, "arcface");
        assert_eq!(queued.len(), 2);
        for job in &queued {
            assert!(job
                .spec
                .configuration
                .starts_with(&format!("{SCRFD}/{ARCFACE}/{ARCFACE_ALIGNMENT}/")));
        }
        configure(Some(ARCFACE));
        lib.enqueue_imported_face_jobs(&wake).unwrap();
        assert_eq!(jobs(&lib, "arcface"), queued);
        assert!(jobs(&lib, "faces").is_empty());
        switch_to_opencv();
        drop(lib);

        for expected in [1, 2] {
            let lib = Library::open(&f.profile).unwrap();
            assert_eq!(jobs(&lib, "arcface").len(), 3 - expected);
            run_one(&lib, "arcface");
            assert_eq!(
                count(&mut lib.reader().unwrap(), "arcface_embeddings"),
                expected
            );
        }
        let lib = Library::open_for_gallery(&f.profile, wake.clone(), |_| {}).unwrap();
        configure(Some(ARCFACE));
        lib.import_with("one", &f.source, &f.identity, extract)
            .unwrap();
        assert!(jobs(&lib, "arcface").is_empty());
        assert!(jobs(&lib, "faces").is_empty());
        let mut reader = lib.reader().unwrap();
        assert_eq!(count(&mut reader, "background_jobs"), 3);
        for job in queued {
            let face_id = job.spec.configuration.rsplit('/').next().unwrap();
            let vector: Vec<u8> = reader.snapshot(|tx| tx.query_row(
                "SELECT vector FROM arcface_embeddings WHERE face_id=?1 AND lower(hex(weights_sha256))=?2 AND alignment_version=?3",
                (face_id, ARCFACE, ARCFACE_ALIGNMENT), |row| row.get(0),
            )).unwrap();
            let (values, remainder) = vector.as_chunks::<4>();
            assert!(remainder.is_empty());
            assert_eq!(values.len(), 512);
            assert!(values
                .iter()
                .all(|bytes| f32::from_le_bytes(*bytes).is_finite()));
            assert!(values.iter().any(|bytes| f32::from_le_bytes(*bytes) != 0.0));
        }
        assert_eq!(source_manifest(&f.source), before);
    }
}

#[test]
#[ignore = "prépare le catalogue de référence de la recette Windows U00.1"]
fn seed_profile_update_catalog() {
    let base = PathBuf::from(std::env::var_os("PHOTO_FINDER_PROFILE_FIXTURE").unwrap());
    fs::create_dir(&base).unwrap();
    let profile = base.join("reference");
    let library = Library::open(&profile).unwrap();
    let mut folders = Vec::new();
    let mut photo_ids = Vec::new();
    for (name, image) in [
        ("Nord", &include_bytes!("../tests/fixtures/exiftool-qualification.jpg")[..]),
        ("Sud", &include_bytes!("../tests/fixtures/vision-horizon.jpg")[..]),
    ] {
        let source = base.join("sources").join(name);
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("temoin.jpg"), image).unwrap();
        let before = source_manifest(&source);
        let id = uuid::Uuid::new_v4().to_string();
        let identity = library
            .registry
            .lock()
            .unwrap()
            .prepare_local_source(&source)
            .unwrap()
            .catalog_key();
        assert_eq!(library.import_with(&id, &source, &identity, extract).unwrap().created, 1);
        let indexed = library.reader().unwrap().indexed_files(&id, source.to_str().unwrap()).unwrap();
        photo_ids.push(indexed[0].file.photo_id.clone());
        folders.push(serde_json::json!({"id": id, "path": source, "identity": identity}));
        assert_eq!(source_manifest(&source), before);
    }
    let photo_id = &photo_ids[0];
    let detail = library.reader().unwrap().gallery_photo_details(photo_id).unwrap().unwrap();
    let note = "Annotation témoin U00.1";
    let saved = library.set_personal_text(photo_id, detail.annotation_revision, note).unwrap();
    assert_eq!(saved.personal_text.as_deref(), Some(note));
    let mut snapshot = library.storage.open_writer().unwrap()
        .serialize(rusqlite::MAIN_DB).unwrap().to_vec();
    drop(library);
    snapshot[18..20].copy_from_slice(&[2, 2]);
    fs::write(base.join("catalogue-instantane.sqlite3"), &snapshot).unwrap();

    // Copy the logical catalog into fresh backing files. The physical marker
    // of the reference profile is bound to the reference directory and files.
    let copy = PathBuf::from(std::env::var_os("PHOTO_FINDER_PROFILE_COPY").unwrap());
    assert!(!copy.exists());
    fs::create_dir(&copy).unwrap();
    let registry = RootRegistry::new(&[copy.as_path()], &[]).unwrap();
    let (files, _) = CatalogFiles::bootstrap(registry, &copy, &snapshot, |_| {
        RootRegistry::new(&[copy.as_path()], &[]).map_err(denied)
    }).unwrap();
    drop(files);

    fs::write(profile.join("settings.json"), serde_json::json!({
        "version": 1,
        "preferences": {"formats": ["JPEG"], "cacheMib": 1024, "device": "cpu"},
        "folders": folders
    }).to_string()).unwrap();
    fs::copy(profile.join("settings.json"), copy.join("settings.json")).unwrap();
    fs::write(base.join("expected.json"), serde_json::json!({
        "photoIds": photo_ids, "note": note, "revision": saved.annotation_revision,
        "folderIds": folders.iter().map(|folder| &folder["id"]).collect::<Vec<_>>()
    }).to_string()).unwrap();
}
