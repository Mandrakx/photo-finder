use super::*;
use crate::{migrate_snapshot, test_support::test_directory};
use crate::{Analysis, CatalogChange, Correction, FileLocation, FileMetadata, SourceKind};
use rusqlite::OpenFlags;
use source_access::{create_output, RootRegistry, WritableRoot};
use std::io::Write;
use std::num::NonZeroU16;
use std::path::Path;

#[test]
fn exports_annotations_and_never_touches_a_source_or_existing_export() {
    use crate::{AnnotationExportError, AnnotationFormat, RegionNote, TextEdit, TextEdits};
    let directory = test_directory();
    let source = test_directory();
    let external = test_directory();
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let fixture = setup.writable_root(&source).unwrap();
    let bytes = b"contenu synthetique";
    let mut original = create_output(&fixture, "photo-synthetique.jpg").unwrap();
    original.write_all(bytes).unwrap();
    original.sync_all().unwrap();
    drop(original);
    drop(fixture);
    let path = source.join("photo-synthetique.jpg");
    let before = path.metadata().unwrap();
    let registry = RootRegistry::new(&[&directory], &[&source]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    assert!(registry.writable_root(&source).is_err());
    let output = registry.writable_root(&external).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            add_photo(transaction, "p2")
        })
        .unwrap();
    let description = "Été, \"à la plage\"\ndeuxième ligne & <détail>";
    let revision = writer
        .edit_photo_text(
            "p1",
            1,
            TextEdits {
                title: TextEdit::Set("Titre"),
                description: TextEdit::Set(description),
            },
        )
        .unwrap();
    writer
        .edit_photo_regions(
            "p1",
            revision,
            "p1",
            1,
            &[RegionNote {
                x: 0.1,
                y: 0.1,
                width: 0.2,
                height: 0.2,
                note: "Écume".into(),
            }],
        )
        .unwrap();
    let json = reader
        .export_annotations("p1", AnnotationFormat::Json, &output)
        .unwrap();
    let json_path = external.join(json.filename);
    let first = std::fs::read(&json_path).unwrap();
    let document: serde_json::Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(document["photo_id"], "p1");
    let fields = document["annotations"].as_array().unwrap();
    assert!(fields
        .iter()
        .any(|field| field["field"] == "description" && field["value"] == description));
    assert!(fields
        .iter()
        .any(|field| field["field"] == "region" && field["value"]["note"] == "Écume"));
    assert!(matches!(
        reader.export_annotations("p1", AnnotationFormat::Json, &output),
        Err(AnnotationExportError::UnsafeDestination)
    ));
    assert_eq!(std::fs::read(json_path).unwrap(), first);
    let csv = reader
        .export_annotations("p1", AnnotationFormat::Csv, &output)
        .unwrap();
    let csv = std::fs::read_to_string(external.join(csv.filename)).unwrap();
    assert!(csv.contains("\"Été, \"\"à la plage\"\"\ndeuxième ligne & <détail>\""));
    let xmp = reader
        .export_annotations("p1", AnnotationFormat::Xmp, &output)
        .unwrap();
    assert_eq!(xmp.omitted_fields, ["manual.region"]);
    assert_ne!(
        xmp.filename,
        reader
            .export_annotations("p2", AnnotationFormat::Xmp, &output)
            .unwrap()
            .filename
    );
    let xmp = std::fs::read_to_string(external.join(xmp.filename)).unwrap();
    assert!(xmp.contains("Été, \"à la plage\"\ndeuxième ligne &amp; &lt;détail&gt;"));
    assert_eq!(std::fs::read_dir(source).unwrap().count(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let after = path.metadata().unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
}

#[test]
fn facial_proposal_in_analysis_is_excluded_from_search_and_annotation_exports() {
    use crate::AnnotationFormat;

    let profile = test_directory();
    let external = test_directory();
    let registry = RootRegistry::new(&[&profile], &[]).unwrap();
    let root = registry.writable_root(&profile).unwrap();
    let output = registry.writable_root(&external).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&profile, &root);
    writer
        .write(|tx| {
            add_photo(tx, "p1")?;
            tx.execute_batch(
                "INSERT INTO people VALUES ('person-a','Camille'), ('person-b','Lou');
                 INSERT INTO face_regions
                   (face_id, photo_id, file_id, file_revision, content_id, model_id,
                    model_version, detection_index, x, y, width, height, score) VALUES
                   ('left','p1','p1',1,'c1','yunet','v1',0,0.1,0.2,0.3,0.4,0.9),
                   ('right','p1','p1',1,'c1','yunet','v1',1,0.6,0.2,0.3,0.4,0.9);",
            )
        })
        .unwrap();
    writer
        .confirm_face_person("p1", "left", "person-a")
        .unwrap();
    let file = reader.photo_details("p1").unwrap().unwrap().files.remove(0);
    let proposed = Analysis {
        analysis_id: "proposal-1".into(),
        content_id: file.content_id.clone(),
        kind: "face-matching".into(),
        model_id: "synthetic".into(),
        model_version: "v1".into(),
        payload_json: r#"{"face_id":"right","person_id":"person-b","name":"Lou"}"#.into(),
    };
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &file,
            analysis: &proposed,
        }])
        .unwrap();
    let cached = reader
        .analysis_for_content("c1", "face-matching", "synthetic", "v1")
        .unwrap()
        .unwrap();
    assert_eq!(cached.payload_json, proposed.payload_json);

    let limit = NonZeroU16::new(10).unwrap();
    let hits = reader.search_text("Camille", limit).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].photo_id, "p1");
    assert!(reader.search_text("Lou", limit).unwrap().is_empty());

    for format in [
        AnnotationFormat::Json,
        AnnotationFormat::Csv,
        AnnotationFormat::Xmp,
    ] {
        let export = reader.export_annotations("p1", format, &output).unwrap();
        let data = std::fs::read_to_string(external.join(export.filename)).unwrap();
        assert!(!data.contains("Lou") && !data.contains("person-b"));
        match format {
            AnnotationFormat::Json => {
                let document: serde_json::Value = serde_json::from_str(&data).unwrap();
                let people: Vec<_> = document["annotations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|field| field["field"] == "person")
                    .collect();
                assert_eq!(people.len(), 1);
                assert_eq!(people[0]["provenance"], "confirmed");
                assert_eq!(
                    people[0]["value"],
                    serde_json::json!({"id":"person-a","name":"Camille"})
                );
            }
            AnnotationFormat::Csv => {
                let people: Vec<_> = data
                    .lines()
                    .filter(|row| row.contains(r#","person","#))
                    .collect();
                assert_eq!(people.len(), 1);
                assert!(people[0].contains(r#","confirmed","#));
                assert!(people[0].contains("person-a") && people[0].contains("Camille"));
            }
            AnnotationFormat::Xmp => {
                assert_eq!(export.omitted_fields, ["confirmed.person"]);
                assert!(data.contains(">Titre<"));
                assert!(!data.contains("Camille") && !data.contains("person-a"));
            }
        }
    }
}

#[test]
fn manual_decisions_survive_a_move_reimport_and_new_analysis() {
    use crate::{KeywordEdit, PreferenceEdits, RatingEdit, RegionNote, TextEdit, TextEdits};
    let directory = test_directory();
    let source = test_directory();
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let fixture = setup.writable_root(&source).unwrap();
    let bytes = b"contenu synthetique";
    let mut original = create_output(&fixture, "photo-synthetique.jpg").unwrap();
    original.write_all(bytes).unwrap();
    original.sync_all().unwrap();
    drop(original);
    drop(fixture);
    let path = source.join("photo-synthetique.jpg");
    let before = path.metadata().unwrap();
    let registry = RootRegistry::new(&[&directory], &[&source]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            transaction.execute(
                "UPDATE sources SET root_path=?1 WHERE source_id='s1'",
                [source.to_str().unwrap()],
            )?;
            Ok(())
        })
        .unwrap();
    let mut revision = writer
        .edit_photo_text(
            "p1",
            1,
            TextEdits {
                title: TextEdit::Set("Été"),
                description: TextEdit::Set("Deux lignes\nà conserver"),
            },
        )
        .unwrap();
    revision = writer
        .edit_photo_keyword("p1", revision, KeywordEdit::Add("Famille"))
        .unwrap();
    revision = writer
        .edit_photo_keyword("p1", revision, KeywordEdit::ExcludeImported(" ÉTÉ ANCIEN "))
        .unwrap();
    revision = writer
        .edit_photo_preferences(
            "p1",
            revision,
            PreferenceEdits {
                rating: RatingEdit::Set(5),
                favorite: Some(true),
            },
        )
        .unwrap();
    revision = writer
        .edit_capture_date("p1", revision, Some("2025-08-03"))
        .unwrap();
    let notes = [RegionNote {
        x: 0.25,
        y: 0.25,
        width: 0.25,
        height: 0.25,
        note: "Visage connu".into(),
    }];
    writer
        .edit_photo_regions("p1", revision, "p1", 1, &notes)
        .unwrap();
    writer.create_album("album", "Voyage").unwrap();
    writer.add_album_photo("album", "p1").unwrap();
    let previous = reader.photo_details("p1").unwrap().unwrap();

    writer
        .apply_changes(&[CatalogChange::MoveFile {
            from: &previous.files[0],
            source_id: "s1",
            relative_path: "photo-synthetique.jpg",
            location_key: "PHOTO-SYNTHETIQUE.JPG",
        }])
        .unwrap();
    writer
        .apply_changes(&[
            CatalogChange::ReviseFile {
                file_id: "p1",
                expected_revision: 1,
                new_revision: 2,
                content_id: "c1",
            },
            CatalogChange::AddMetadata(&FileMetadata {
                file_id: "p1".into(),
                file_revision: 2,
                captured_at: Some("2025-08-04".into()),
                latitude: None,
                longitude: None,
                extracted_json: r#"{"title":"Balade","keywords":["été   ancien","Montagne"]}"#
                    .into(),
            }),
        ])
        .unwrap();
    let observed = reader.photo_details("p1").unwrap().unwrap();
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &observed.files[0],
            analysis: &Analysis {
                analysis_id: "new".into(),
                content_id: "c1".into(),
                kind: "objects".into(),
                model_id: "synthetique".into(),
                model_version: "v2".into(),
                payload_json: r#"{"keywords":["Bateau"]}"#.into(),
            },
        }])
        .unwrap();

    let final_details = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(final_details.photo, previous.photo);
    assert_eq!(final_details.corrections, previous.corrections);
    assert_eq!(final_details.analyses.len(), 1);
    assert_eq!(reader.photo_regions("p1", "p1").unwrap(), notes);
    assert_eq!(
        reader.effective_capture_date("p1").unwrap().as_deref(),
        Some("2025-08-03")
    );
    let size = NonZeroU16::new(1).unwrap();
    assert_eq!(
        reader
            .album_photo_page("album", None, size)
            .unwrap()
            .entries,
        [final_details.photo]
    );
    assert_eq!(
        reader.search_text("famille montagne", size).unwrap().len(),
        1
    );
    assert!(reader.search_text("ancien", size).unwrap().is_empty());
    assert!(reader.search_text("balade", size).unwrap().is_empty());
    assert_eq!(
        reader.photo_keywords("p1").unwrap().unwrap().imported,
        ["été ancien", "Montagne"]
    );
    assert_eq!(std::fs::read_dir(source).unwrap().count(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let after = path.metadata().unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
}

#[test]
fn notes_survive_an_unchanged_reindex_and_manual_dates_are_reversible() {
    use crate::{AnnotationEditError, RegionNote};
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            transaction.execute_batch(
            "INSERT INTO file_metadata VALUES ('p1', 1, '2019-08-03T11:15:00', NULL, NULL, '{}');
             INSERT INTO contents VALUES ('c2', 42, NULL);",
        )
        })
        .unwrap();
    let regions = [RegionNote {
        x: 0.25,
        y: 0.125,
        width: 0.5,
        height: 0.25,
        note: "Été\nà la plage".into(),
    }];
    assert_eq!(
        writer
            .edit_photo_regions("p1", 1, "p1", 1, &regions)
            .unwrap(),
        2
    );
    assert_eq!(
        writer
            .edit_photo_regions("p1", 2, "p1", 1, &regions)
            .unwrap(),
        2
    );
    assert_eq!(reader.photo_regions("p1", "p1").unwrap(), regions);

    assert!(matches!(
        writer.edit_capture_date("p1", 2, Some("2023-02-29")),
        Err(AnnotationEditError::InvalidDate)
    ));
    assert_eq!(
        writer
            .edit_capture_date("p1", 2, Some("2024-02-29"))
            .unwrap(),
        3
    );
    assert_eq!(
        reader.effective_capture_date("p1").unwrap().as_deref(),
        Some("2024-02-29")
    );
    assert_eq!(writer.edit_capture_date("p1", 3, None).unwrap(), 4);
    assert_eq!(
        reader.effective_capture_date("p1").unwrap().as_deref(),
        Some("2019-08-03T11:15:00")
    );

    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 1,
            new_revision: 2,
            content_id: "c1",
        }])
        .unwrap();
    assert_eq!(reader.photo_regions("p1", "p1").unwrap(), regions);
    assert!(matches!(
        writer.edit_photo_regions("p1", 4, "p1", 1, &[]),
        Err(AnnotationEditError::FileRevisionConflict)
    ));
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 2,
            new_revision: 3,
            content_id: "c2",
        }])
        .unwrap();
    assert!(reader.photo_regions("p1", "p1").unwrap().is_empty());
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 3,
            new_revision: 4,
            content_id: "c1",
        }])
        .unwrap();
    assert_eq!(reader.photo_regions("p1", "p1").unwrap(), regions);
}

#[test]
fn searches_catalog_names_and_effective_text_without_reindexing_vectors() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer.write(|transaction| {
        add_photo(transaction, "p1")?;
        add_photo(transaction, "p2")?;
        transaction.execute_batch(
            "UPDATE files SET relative_path = 'DossierPrivé/Mon Été.jpg' WHERE file_id = 'p1';
             INSERT INTO file_metadata VALUES
                ('p1', 1, NULL, NULL, NULL, '{\"description\":\"Légende extraite\",\"keywords\":[\"Fôret\"]}');
             INSERT INTO people VALUES ('person1', 'Élodie');
             INSERT INTO photo_people VALUES ('p1', 'person1');
             INSERT INTO places (place_id, label) VALUES ('place1', 'Orléans'), ('place2', 'Nîmes');
             INSERT INTO file_places VALUES ('p1', 1, 'place1');",
        )
    }).unwrap();
    writer.create_album("album", "Randonnée").unwrap();
    writer.add_album_photo("album", "p1").unwrap();
    let limit = std::num::NonZeroU16::new(10).unwrap();

    for term in [
        "ete",
        "elodie",
        "orleans",
        "randonnee",
        "legende",
        "foret",
        "\"ete!\"",
    ] {
        let results = reader.search_text(term, limit).unwrap();
        assert_eq!(results.len(), 1, "{term}");
        assert_eq!(results[0].photo_id, "p1", "{term}");
    }
    assert!(reader
        .search_text("dossierprive", limit)
        .unwrap()
        .is_empty());
    assert!(reader
        .search_annotations("randonnee", limit)
        .unwrap()
        .is_empty());
    assert_eq!(reader.search_text("  ", limit).unwrap().len(), 2);

    writer.rename_album("album", "Séjour").unwrap();
    assert!(writer.rename_person("person1", " Éléonore ").unwrap());
    writer.write(|transaction| transaction.execute_batch(
        "INSERT INTO photo_place_overrides VALUES ('p1', 'place2');
         INSERT INTO corrections VALUES ('desc', 'p1', 'description', json_quote('Mémoire révisée'));",
    )).unwrap();
    for old in ["randonnee", "elodie", "orleans", "legende"] {
        assert!(reader.search_text(old, limit).unwrap().is_empty(), "{old}");
    }
    let results = reader
        .search_text("sejour eleonore nimes memoire", limit)
        .unwrap();
    assert_eq!(results[0].photo_id, "p1");
    writer
        .write(|transaction| {
            transaction.execute_batch(
                "DELETE FROM corrections WHERE correction_id = 'desc';
         DELETE FROM photo_place_overrides WHERE photo_id = 'p1';
         DELETE FROM albums WHERE album_id = 'album';",
            )
        })
        .unwrap();
    assert_eq!(
        reader.search_text("legende orleans", limit).unwrap()[0].photo_id,
        "p1"
    );
    assert!(reader.search_text("sejour", limit).unwrap().is_empty());
}

#[test]
fn repository_pages_and_keeps_each_provenance_distinct() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let first = FileLocation {
        file_id: "f1".into(),
        photo_id: "p1".into(),
        source_id: "s2".into(),
        content_id: "c2".into(),
        relative_path: "un.jpg".into(),
        location_key: "UN.JPG".into(),
        revision: 1,
    };
    let mut second = FileLocation {
        file_id: "f2".into(),
        photo_id: "p3".into(),
        source_id: "s2".into(),
        content_id: "c2".into(),
        relative_path: "deux.jpg".into(),
        location_key: "DEUX.JPG".into(),
        revision: 1,
    };
    let analysis = Analysis {
        analysis_id: "a1".into(),
        content_id: "c2".into(),
        kind: "scene".into(),
        model_id: "synthetique".into(),
        model_version: "v1".into(),
        payload_json: "{}".into(),
    };
    let correction = Correction {
        correction_id: "u1".into(),
        photo_id: "p1".into(),
        field: "title".into(),
        value_json: r#""Titre fictif""#.into(),
    };
    let metadata = FileMetadata {
        file_id: "f1".into(),
        file_revision: 1,
        captured_at: None,
        latitude: None,
        longitude: None,
        extracted_json: "{}".into(),
    };
    writer
        .apply_changes(&[
            CatalogChange::AddSource {
                source_id: "s2",
                root_path: "D:/Sources-synthetiques",
                kind: SourceKind::Local,
            },
            CatalogChange::AddContent {
                content_id: "c2",
                byte_size: 17,
                blake3: Some(&[7; 32]),
            },
            CatalogChange::AddPhoto { photo_id: "p3" },
            CatalogChange::AddPhoto { photo_id: "p1" },
            CatalogChange::AddPhoto { photo_id: "p2" },
            CatalogChange::AddFile(&first),
            CatalogChange::AddFile(&second),
            CatalogChange::AddAnalysis(&analysis),
            CatalogChange::AddCorrection(&correction),
            CatalogChange::AddMetadata(&metadata),
        ])
        .unwrap();
    second.file_id = "f3".into();
    second.relative_path = "trois.jpg".into();
    second.location_key = "TROIS.JPG".into();
    writer
        .apply_changes(&[CatalogChange::AddFile(&second)])
        .unwrap();

    let size = NonZeroU16::new(2).unwrap();
    let page = reader.photo_page(None, size).unwrap();
    let ids: Vec<_> = page
        .entries
        .iter()
        .map(|photo| photo.photo_id.as_str())
        .collect();
    assert_eq!(ids, ["p1", "p2"]);
    let page = reader.photo_page(page.next_after.as_deref(), size).unwrap();
    assert_eq!(page.entries[0].photo_id, "p3");
    assert_eq!(page.entries.len(), 1);
    assert!(page.next_after.is_none());
    assert!(reader
        .photo_page(Some("p3"), size)
        .unwrap()
        .entries
        .is_empty());

    let one = reader.photo_details("p1").unwrap().unwrap();
    let three = reader.photo_details("p3").unwrap().unwrap();
    assert_eq!(one.files, [first]);
    assert_eq!(one.metadata, [metadata]);
    assert_eq!(one.corrections, [correction]);
    assert_eq!(one.photo.annotation_revision, 1);
    assert_eq!(one.analyses, [analysis]);
    assert_eq!(three.analyses, one.analyses);
    assert_eq!(three.files.len(), 2);
    assert!(three.metadata.is_empty());
    assert!(three.corrections.is_empty());
    assert!(reader.photo_details("absente").unwrap().is_none());
}

#[test]
fn repository_rolls_back_a_failed_batch_and_preserves_a_file_revision() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| add_photo(transaction, "p1"))
        .unwrap();
    let metadata = FileMetadata {
        file_id: "p1".into(),
        file_revision: 1,
        captured_at: None,
        latitude: None,
        longitude: None,
        extracted_json: "{}".into(),
    };
    writer
        .apply_changes(&[CatalogChange::AddMetadata(&metadata)])
        .unwrap();
    let before = reader.photo_details("p1").unwrap().unwrap();
    let failure = writer.apply_changes(&[
        CatalogChange::AddPhoto {
            photo_id: "annulee",
        },
        CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 1,
            new_revision: 2,
            content_id: "contenu-absent",
        },
    ]);
    assert!(failure.is_err());
    assert!(reader.photo_details("annulee").unwrap().is_none());
    assert_eq!(reader.photo_details("p1").unwrap().unwrap(), before);

    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 1,
            new_revision: 2,
            content_id: "c1",
        }])
        .unwrap();
    let after = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(after.files[0].revision, 2);
    assert!(after.metadata.is_empty());
    assert!(writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 1,
            new_revision: 3,
            content_id: "c1",
        }])
        .is_err());
    assert_eq!(reader.photo_details("p1").unwrap().unwrap(), after);
}

#[test]
fn moved_file_keeps_its_photo_and_never_merges_copies() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            add_photo(transaction, "p2")
        })
        .unwrap();
    let candidates = reader.files_by_content("c1").unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].file_id, "p1");
    assert_eq!(candidates[1].file_id, "p2");
    let mut candidates = candidates.into_iter();
    let mut observed = candidates.next().unwrap();
    let untouched = candidates.next().unwrap();

    fn move_file<'a>(from: &'a FileLocation, path: &'a str, key: &'a str) -> CatalogChange<'a> {
        CatalogChange::MoveFile {
            from,
            source_id: "s1",
            relative_path: path,
            location_key: key,
        }
    }
    observed.revision = 2;
    assert!(writer
        .apply_changes(&[move_file(&observed, "nouveau.jpg", "NOUVEAU.JPG")])
        .is_err());
    observed.revision = 1;
    observed.content_id = "autre".into();
    assert!(writer
        .apply_changes(&[move_file(&observed, "nouveau.jpg", "NOUVEAU.JPG")])
        .is_err());
    observed.content_id = "c1".into();
    assert!(writer
        .apply_changes(&[move_file(&observed, "p2.jpg", "P2.JPG")])
        .is_err());
    writer
        .apply_changes(&[move_file(&observed, "nouveau.jpg", "NOUVEAU.JPG")])
        .unwrap();
    assert!(writer
        .apply_changes(&[move_file(&observed, "perime.jpg", "PERIME.JPG")])
        .is_err());

    let one = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(one.files[0].file_id, observed.file_id);
    assert_eq!(one.files[0].photo_id, observed.photo_id);
    assert_eq!(one.files[0].revision, observed.revision);
    assert_eq!(one.files[0].relative_path, "nouveau.jpg");
    assert_eq!(one.corrections.len(), 1);
    let two = reader.photo_details("p2").unwrap().unwrap();
    assert_eq!(two.files, [untouched]);
    assert_eq!(two.corrections.len(), 1);
    assert_ne!(
        one.corrections[0].correction_id,
        two.corrections[0].correction_id
    );
}

#[test]
fn keeps_an_exclusion_across_reopen_and_catalog_updates() {
    let directory = test_directory();
    let source = test_directory();
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let fixture = setup.writable_root(&source).unwrap();
    let bytes = b"contenu photo synthetique";
    for name in ["p1.jpg", "p2.jpg"] {
        let mut file = create_output(&fixture, name).unwrap();
        file.write_all(bytes).unwrap();
        file.sync_all().unwrap();
    }
    drop(fixture);
    let metadata = source.join("p1.jpg").metadata().unwrap();
    let registry = RootRegistry::new(&[&directory], &[&source]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let digest = [1_u8; 32];
    writer
        .write(|transaction| {
            transaction.execute(
                "UPDATE sources SET root_path = ?1 WHERE source_id = 's1'",
                [source.to_str().unwrap()],
            )?;
            transaction.execute(
                "UPDATE contents SET blake3 = ?1 WHERE content_id = 'c1'",
                [digest],
            )?;
            add_photo(transaction, "p1")?;
            add_photo(transaction, "p2")
        })
        .unwrap();
    writer.create_album("album", "Test").unwrap();
    writer.add_album_photo("album", "p1").unwrap();
    writer.add_album_photo("album", "p2").unwrap();
    let before = reader.photo_details("p1").unwrap().unwrap();
    let remaining = reader.photo_details("p2").unwrap().unwrap();
    assert!(writer.exclude_photo("p1").unwrap());
    assert!(!writer.exclude_photo("p1").unwrap());
    drop(reader);
    drop(writer);

    let path = directory.join("catalogue-synthetique.sqlite3");
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
    let mut writer = CatalogWriter::configure(connection).unwrap();
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let mut reader = CatalogReader::configure(connection).unwrap();
    assert!(reader.is_location_excluded("s1", "p1.jpg").unwrap());
    assert!(!reader.is_location_excluded("s1", "p2.jpg").unwrap());
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 1,
            new_revision: 2,
            content_id: "c1",
        }])
        .unwrap();
    let size = std::num::NonZeroU16::new(1).unwrap();
    let visible = std::slice::from_ref(&remaining.photo);
    let page = reader.photo_page(None, size).unwrap();
    assert_eq!(page.entries, visible);
    assert_eq!(page.next_after, None);
    assert_eq!(
        reader
            .photo_page_by_preference(Default::default(), None, size)
            .unwrap()
            .entries,
        visible,
    );
    assert_eq!(reader.search_annotations("titre", size).unwrap(), visible);
    assert_eq!(
        reader
            .album_photo_page("album", None, size)
            .unwrap()
            .entries,
        visible,
    );
    assert_eq!(
        reader.files_by_fingerprint(42, &digest).unwrap(),
        remaining.files
    );
    assert!(reader.photo_details("p1").unwrap().is_none());
    assert_eq!(reader.files_by_content("c1").unwrap().len(), 2);

    assert!(writer.restore_excluded_photo("p1").unwrap());
    assert!(!writer.restore_excluded_photo("p1").unwrap());
    assert!(!reader.is_location_excluded("s1", "p1.jpg").unwrap());
    let restored = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(restored.corrections, before.corrections);
    assert_eq!(restored.files[0].revision, 2);
    assert_eq!(
        reader
            .album_photo_page("album", None, size)
            .unwrap()
            .entries,
        [restored.photo]
    );
    assert_eq!(std::fs::read_dir(&source).unwrap().count(), 2);
    for name in ["p1.jpg", "p2.jpg"] {
        assert_eq!(std::fs::read(source.join(name)).unwrap(), bytes);
    }
    let after = source.join("p1.jpg").metadata().unwrap();
    assert_eq!(metadata.modified().unwrap(), after.modified().unwrap());
    assert_eq!(metadata.permissions(), after.permissions());
}

#[test]
fn finds_exact_copies_without_merging_catalog_entries() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let digest = [1_u8; 32];
    let different = [2_u8; 32];
    writer
        .write(|transaction| {
            for id in ["p1", "p2", "p3", "without-digest"] {
                add_photo(transaction, id)?;
            }
            transaction.execute(
                "INSERT INTO contents VALUES ('copies', 42, ?1), ('different', 42, ?2)",
                rusqlite::params![digest, different],
            )?;
            transaction.execute(
                "UPDATE files SET content_id = 'copies' WHERE photo_id IN ('p1','p2')",
                [],
            )?;
            transaction.execute(
                "UPDATE files SET content_id = 'different' WHERE photo_id = 'p3'",
                [],
            )?;
            Ok(())
        })
        .unwrap();

    let copies = reader.files_by_fingerprint(42, &digest).unwrap();
    assert_eq!(copies.len(), 2);
    assert_eq!(
        (&*copies[0].photo_id, &*copies[0].relative_path),
        ("p1", "p1.jpg")
    );
    assert_eq!(
        (&*copies[1].photo_id, &*copies[1].relative_path),
        ("p2", "p2.jpg")
    );
    let other = reader.files_by_fingerprint(42, &different).unwrap();
    assert_eq!(other.len(), 1);
    assert_eq!(other[0].photo_id, "p3");
    assert!(reader.files_by_fingerprint(43, &digest).unwrap().is_empty());
    assert!(reader
        .files_by_fingerprint(42, &[0; 32])
        .unwrap()
        .is_empty());
}

#[test]
fn virtual_albums_keep_photos_and_corrections_across_removal_and_moves() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            add_photo(transaction, "p2")
        })
        .unwrap();

    writer.create_album("a1", "Vacances").unwrap();
    writer.create_album("a2", "Voyages").unwrap();
    assert!(writer.create_album("a1", "Doublon").is_err());
    assert!(writer.rename_album("a1", "   ").is_err());
    assert!(writer.rename_album("a1", "  Alpes  ").unwrap());
    let albums = reader.list_albums().unwrap();
    assert_eq!(albums[0].name, "Alpes");
    assert_eq!(albums[1].album_id, "a2");

    assert!(writer.add_album_photo("a1", "p2").unwrap());
    assert!(writer.add_album_photo("a1", "p1").unwrap());
    assert!(!writer.add_album_photo("a1", "p1").unwrap());
    assert!(writer.add_album_photo("a2", "p1").unwrap());
    assert!(writer.add_album_photo("a2", "absente").is_err());
    assert!(writer.add_album_photo("absent", "p1").is_err());

    let size = std::num::NonZeroU16::new(1).unwrap();
    let page = reader.album_photo_page("a1", None, size).unwrap();
    assert_eq!(page.entries[0].photo_id, "p1");
    assert_eq!(page.next_after.as_deref(), Some("p1"));
    let page = reader
        .album_photo_page("a1", page.next_after.as_deref(), size)
        .unwrap();
    assert_eq!(page.entries[0].photo_id, "p2");
    assert_eq!(page.next_after, None);

    let original = reader.photo_details("p1").unwrap().unwrap();
    writer
        .apply_changes(&[CatalogChange::MoveFile {
            from: &original.files[0],
            source_id: "s1",
            relative_path: "nouveau.jpg",
            location_key: "NOUVEAU.JPG",
        }])
        .unwrap();
    assert_eq!(
        reader.album_photo_page("a1", None, size).unwrap().entries,
        [original.photo]
    );

    assert!(writer.remove_album_photo("a1", "p1").unwrap());
    assert!(!writer.remove_album_photo("a1", "p1").unwrap());
    let remaining = reader.album_photo_page("a1", None, size).unwrap();
    assert_eq!(remaining.entries[0].photo_id, "p2");
    assert!(writer.remove_album("a1").unwrap());
    assert!(!writer.remove_album("a1").unwrap());
    assert_eq!(reader.list_albums().unwrap().len(), 1);
    assert!(reader
        .album_photo_page("a1", None, size)
        .unwrap()
        .entries
        .is_empty());
    assert_eq!(
        reader.album_photo_page("a2", None, size).unwrap().entries[0].photo_id,
        "p1"
    );
    let photo = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(photo.files[0].relative_path, "nouveau.jpg");
    assert_eq!(photo.corrections, original.corrections);
    assert!(reader.photo_details("p2").unwrap().is_some());

    writer.create_album("a1", "Album recréé").unwrap();
    assert!(reader
        .album_photo_page("a1", None, size)
        .unwrap()
        .entries
        .is_empty());
}

fn open_test_catalog(directory: &Path, root: &WritableRoot<'_>) -> (CatalogWriter, CatalogReader) {
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut file = create_output(root, "catalogue-synthetique.sqlite3").unwrap();
    file.write_all(&migrate_snapshot(None, None).unwrap())
        .unwrap();
    file.sync_all().unwrap();
    drop(file);

    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
    let mut writer = CatalogWriter::configure(connection).unwrap();
    writer
        .write(|transaction| {
            transaction.execute_batch(
                "
            INSERT INTO sources VALUES ('s1', 'D:/Source-fictive', 'local');
            INSERT INTO contents VALUES ('c1', 42, NULL);
        ",
            )
        })
        .unwrap();
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let reader = CatalogReader::configure(connection).unwrap();
    (writer, reader)
}

fn counts(connection: &Connection) -> rusqlite::Result<(i64, i64, i64)> {
    connection.query_row(
        "SELECT (SELECT count(*) FROM photos), (SELECT count(*) FROM files), (SELECT count(*) FROM corrections)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
}

fn add_photo(transaction: &Transaction<'_>, id: &str) -> rusqlite::Result<()> {
    transaction.execute("INSERT INTO photos VALUES (?1, 1)", [id])?;
    transaction.execute(
        "INSERT INTO files VALUES (?1, ?1, 's1', 'c1', ?1 || '.jpg', ?1 || '.jpg', 1)",
        [id],
    )?;
    transaction.execute(
        "INSERT INTO corrections VALUES (?1, ?1, 'title', json_quote('Titre'))",
        [id],
    )?;
    Ok(())
}

#[test]
fn selection_preview_and_atomic_edit_cover_multiple_pages() {
    use crate::{BatchEdits, KeywordEdit, KeywordListEdit, SelectionEdit, TextEdit, TextEdits};

    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .apply_changes(&[
            CatalogChange::AddPhoto { photo_id: "a" },
            CatalogChange::AddPhoto { photo_id: "b" },
            CatalogChange::AddPhoto { photo_id: "c" },
        ])
        .unwrap();
    writer
        .edit_photo_keyword("a", 0, KeywordEdit::Add("Famille"))
        .unwrap();
    writer
        .edit_photo_text(
            "b",
            0,
            TextEdits {
                title: TextEdit::Set("Autre titre"),
                ..Default::default()
            },
        )
        .unwrap();

    let page_size = NonZeroU16::new(1).unwrap();
    let first = reader.photo_page(None, page_size).unwrap();
    let second = reader
        .photo_page(first.next_after.as_deref(), page_size)
        .unwrap();
    let targets: std::collections::BTreeMap<_, _> = first
        .entries
        .into_iter()
        .chain(second.entries)
        .map(|p| (p.photo_id, p.annotation_revision))
        .collect();
    let edits = || BatchEdits {
        text: TextEdits {
            description: TextEdit::Set("Description commune"),
            ..Default::default()
        },
        keywords: KeywordListEdit::Add(&[" Plage ", "PLAGE"]),
        ..Default::default()
    };
    let preview = SelectionEdit::prepare(targets.clone(), edits()).unwrap();
    assert_eq!(preview.photo_count(), 2);
    assert_eq!(preview.fields(), ["description", "keywords"]);
    drop(preview);
    assert!(reader
        .search_annotations("plage", page_size)
        .unwrap()
        .is_empty());

    let conflict = SelectionEdit::prepare(targets.clone(), edits()).unwrap();
    writer
        .edit_photo_keyword("b", 1, KeywordEdit::Add("Sable"))
        .unwrap();
    assert!(matches!(
        conflict.confirm(&mut writer),
        Err(crate::AnnotationEditError::RevisionConflict { current: 2 })
    ));
    assert_eq!(
        reader.photo_keywords("a").unwrap().unwrap().manual,
        ["Famille"]
    );
    assert_eq!(
        reader
            .photo_details("a")
            .unwrap()
            .unwrap()
            .photo
            .annotation_revision,
        1
    );
    assert!(reader
        .search_annotations("plage", page_size)
        .unwrap()
        .is_empty());

    let targets = |first, second| [("a".to_owned(), first), ("b".to_owned(), second)].into();
    assert_eq!(
        SelectionEdit::prepare(targets(1, 2), edits())
            .unwrap()
            .confirm(&mut writer)
            .unwrap(),
        2
    );
    assert_eq!(
        reader.photo_keywords("a").unwrap().unwrap().manual,
        ["Famille", "Plage"]
    );
    assert_eq!(
        reader.photo_keywords("b").unwrap().unwrap().manual,
        ["Sable", "Plage"]
    );
    let details = reader.photo_details("b").unwrap().unwrap();
    assert!(details
        .corrections
        .iter()
        .any(|c| c.field == "title" && c.value_json == r#""Autre titre""#));
    assert_eq!(details.photo.annotation_revision, 3);
    assert!(reader
        .photo_details("c")
        .unwrap()
        .unwrap()
        .corrections
        .is_empty());
    assert_eq!(
        reader
            .search_annotations("plage", NonZeroU16::new(10).unwrap())
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        SelectionEdit::prepare(targets(2, 3), edits())
            .unwrap()
            .confirm(&mut writer)
            .unwrap(),
        0
    );

    for (edit, revision, expected) in [
        (KeywordListEdit::Remove(&["PLAGE"]), 2, vec!["Famille"]),
        (
            KeywordListEdit::Replace(&["Mer", "MER", "Port"]),
            3,
            vec!["Mer", "Port"],
        ),
        (KeywordListEdit::Replace(&[]), 4, vec![]),
    ] {
        let change = BatchEdits {
            keywords: edit,
            ..Default::default()
        };
        let selection = SelectionEdit::prepare(targets(revision, revision + 1), change).unwrap();
        assert_eq!(selection.confirm(&mut writer).unwrap(), 2);
        assert_eq!(
            reader.photo_keywords("a").unwrap().unwrap().manual,
            expected
        );
    }
}

#[test]
fn keyword_changes_refresh_results_atomically() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .apply_changes(&[CatalogChange::AddPhoto { photo_id: "p1" }])
        .unwrap();
    let mut keyword = Correction {
        correction_id: "u1".into(),
        photo_id: "p1".into(),
        field: "keywords".into(),
        value_json: r#"["Été", "Lac"]"#.into(),
    };
    let mut search = |text| {
        reader
            .search_annotations(text, NonZeroU16::new(10).unwrap())
            .unwrap()
    };
    assert!(search("ete").is_empty());
    writer
        .apply_changes(&[CatalogChange::AddCorrection(&keyword)])
        .unwrap();
    assert_eq!(search("ete!")[0].photo_id, "p1");
    assert_eq!(search("LAC ETE")[0].annotation_revision, 1);
    assert!(search("\"*(??").is_empty());

    keyword.value_json = r#"["Hiver", "Lac"]"#.into();
    assert!(writer
        .apply_changes(&[
            CatalogChange::UpdateCorrection(&keyword),
            CatalogChange::AddPhoto { photo_id: "p1" },
        ])
        .is_err());
    assert!(search("hiver").is_empty());
    assert_eq!(search("ete").len(), 1);
    writer
        .apply_changes(&[CatalogChange::UpdateCorrection(&keyword)])
        .unwrap();
    assert!(search("ete").is_empty());
    assert_eq!(search("hiver lac")[0].annotation_revision, 2);

    writer
        .apply_changes(&[CatalogChange::RemoveCorrection {
            photo_id: "p1",
            field: "keywords",
        }])
        .unwrap();
    assert!(search("lac").is_empty());

    writer
        .apply_changes(&[CatalogChange::AddCorrection(&keyword)])
        .unwrap();
    writer
        .write(|transaction| transaction.execute("DELETE FROM photos WHERE photo_id = 'p1'", []))
        .unwrap();
    assert!(search("hiver").is_empty());
}

#[test]
fn personal_keywords_survive_reimport_and_keep_search_in_sync() {
    use crate::{AnnotationEditError, KeywordEdit};

    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|catalog| {
            add_photo(catalog, "p1")?;
            catalog.execute_batch(
                "INSERT INTO file_metadata (file_id, file_revision, extracted_json)
             VALUES ('p1', 1, '{\"keywords\":[\"Archives\",\"Montagne\",\" montagne \"]}');
             INSERT INTO analyses VALUES ('a1', 'c1', 'objects', 'synthetic', 'v1',
                '{\"keywords\":[\"Chien\",\" archives \"]}');",
            )
        })
        .unwrap();

    let size = NonZeroU16::new(1).unwrap();
    assert_eq!(
        writer
            .edit_photo_keyword("p1", 1, KeywordEdit::Add("  Été   breton "))
            .unwrap(),
        2
    );
    assert_eq!(
        writer
            .edit_photo_keyword("p1", 2, KeywordEdit::Add("ÉTÉ BRETON"))
            .unwrap(),
        2
    );
    assert!(matches!(
        writer.edit_photo_keyword("p1", 1, KeywordEdit::Remove("été breton")),
        Err(AnnotationEditError::RevisionConflict { current: 2 })
    ));
    assert_eq!(
        reader.search_annotations("ete breton", size).unwrap().len(),
        1
    );
    assert_eq!(
        writer
            .edit_photo_keyword("p1", 2, KeywordEdit::ExcludeImported(" ARCHIVES "))
            .unwrap(),
        3
    );

    writer.write(|catalog| {
        catalog.execute_batch(
            "UPDATE file_metadata SET extracted_json = '{\"keywords\":[\"Archives\",\"Montagne\",\"Rivière\"]}';
             INSERT INTO analyses VALUES ('a2', 'c1', 'objects', 'synthetic', 'v2',
                '{\"keywords\":[\"Bateau\"]}');",
        )
    }).unwrap();
    let keywords = reader.photo_keywords("p1").unwrap().unwrap();
    assert_eq!(keywords.manual, ["Été breton"]);
    assert_eq!(keywords.imported, ["Archives", "Montagne", "Rivière"]);
    assert_eq!(keywords.suggestions, ["Chien", "archives", "Bateau"]);
    assert_eq!(keywords.effective(), ["Été breton", "Montagne", "Rivière"]);
    assert!(reader.photo_keywords("absente").unwrap().is_none());
    assert_eq!(
        writer
            .edit_photo_keyword("p1", 3, KeywordEdit::Remove("été   breton"))
            .unwrap(),
        4
    );
    assert!(reader
        .search_annotations("ete breton", size)
        .unwrap()
        .is_empty());
    assert_eq!(
        writer
            .edit_photo_keyword("p1", 4, KeywordEdit::RestoreImported("archives"))
            .unwrap(),
        5
    );
    assert_eq!(
        reader.photo_keywords("p1").unwrap().unwrap().effective(),
        ["Archives", "Montagne", "Rivière"]
    );
}

#[test]
fn keeps_zero_distinct_and_combines_rating_and_favorite_filters() {
    use crate::{AnnotationEditError, PreferenceEdits, PreferenceFilter, RatingEdit};

    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .apply_changes(&[
            CatalogChange::AddPhoto { photo_id: "p1" },
            CatalogChange::AddPhoto { photo_id: "p2" },
            CatalogChange::AddPhoto { photo_id: "p3" },
        ])
        .unwrap();
    let edit = |rating, favorite| PreferenceEdits { rating, favorite };
    assert!(matches!(
        writer.edit_photo_preferences("p1", 0, edit(RatingEdit::Set(6), Some(true))),
        Err(AnnotationEditError::InvalidRating)
    ));
    let empty = reader.photo_preferences("p1").unwrap().unwrap();
    assert_eq!(empty.rating, None);
    assert!(!empty.favorite);
    assert_eq!(
        writer
            .edit_photo_preferences("p1", 0, edit(RatingEdit::Set(0), Some(true)))
            .unwrap(),
        1
    );
    assert_eq!(
        writer
            .edit_photo_preferences("p2", 0, edit(RatingEdit::Keep, Some(true)))
            .unwrap(),
        1
    );
    assert_eq!(
        writer
            .edit_photo_preferences("p3", 0, edit(RatingEdit::Set(5), None))
            .unwrap(),
        1
    );
    assert!(matches!(
        writer.edit_photo_preferences("p1", 0, edit(RatingEdit::Reset, Some(false))),
        Err(AnnotationEditError::RevisionConflict { current: 1 })
    ));
    let size = NonZeroU16::new(1).unwrap();
    let filter = || PreferenceFilter {
        minimum_rating: Some(0),
        favorites_only: true,
    };
    let first = reader
        .photo_page_by_preference(filter(), None, size)
        .unwrap();
    assert_eq!(first.entries[0].photo_id, "p1");
    assert!(first.next_after.is_none());
    assert!(reader
        .photo_page_by_preference(filter(), Some("p1"), size)
        .unwrap()
        .entries
        .is_empty());

    assert_eq!(
        writer
            .edit_photo_preferences("p1", 1, edit(RatingEdit::Keep, Some(false)))
            .unwrap(),
        2
    );
    let unfavorited = reader.photo_preferences("p1").unwrap().unwrap();
    assert_eq!(unfavorited.rating, Some(0));
    assert!(!unfavorited.favorite);
    assert!(reader
        .photo_page_by_preference(filter(), None, size)
        .unwrap()
        .entries
        .is_empty());
    assert_eq!(
        writer
            .edit_photo_preferences("p1", 2, edit(RatingEdit::Keep, Some(false)))
            .unwrap(),
        2
    );
    assert_eq!(
        writer
            .edit_photo_preferences("p1", 2, edit(RatingEdit::Reset, None))
            .unwrap(),
        3
    );
    assert_eq!(
        reader.photo_preferences("p1").unwrap().unwrap().rating,
        None
    );
}

#[test]
fn open_photo_prefers_its_current_queued_face_job_between_batches() {
    use crate::{JobCheckpoint, JobSpec, JobState};

    let profile = test_directory();
    let registry = RootRegistry::new(&[&profile], &[]).unwrap();
    let root = registry.writable_root(&profile).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&profile, &root);
    writer
        .write(|tx| {
            add_photo(tx, "album")?;
            add_photo(tx, "portrait")?;
            tx.execute(
                "UPDATE files SET file_id='capture', file_revision=2 WHERE photo_id='portrait'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let enqueue = |writer: &mut CatalogWriter, job: &str, file: &str, revision| {
        writer
            .enqueue_job(&JobSpec {
                job_id: job.into(),
                source_id: "s1".into(),
                operation: "faces".into(),
                target_id: file.into(),
                target_revision: revision,
                configuration: "yunet".into(),
            })
            .unwrap()
    };
    let album = enqueue(&mut writer, "a", "album", 1);
    enqueue(&mut writer, "b", "capture", 1);
    let portrait = enqueue(&mut writer, "c", "capture", 2);
    assert_eq!(reader.next_background_job("faces").unwrap().unwrap(), album);
    let next = |reader: &mut CatalogReader| {
        reader
            .next_face_job_for_open_photo("portrait")
            .unwrap()
            .unwrap()
    };
    assert_eq!(next(&mut reader), portrait);
    let granted = writer.run_face_job_now("a").unwrap().unwrap();
    assert!(granted.run_now);
    assert_eq!(next(&mut reader), granted);
    let running = writer
        .checkpoint_job(
            "a",
            album.sequence,
            JobCheckpoint {
                state: JobState::Running,
                ..album.checkpoint
            },
            &[],
        )
        .unwrap();
    assert!(!running.run_now);
    assert_eq!(next(&mut reader), running);
    writer
        .checkpoint_job(
            "a",
            running.sequence,
            JobCheckpoint {
                state: JobState::Completed,
                completed: 1,
                ..running.checkpoint
            },
            &[],
        )
        .unwrap();
    assert_eq!(next(&mut reader), portrait);
    assert!(writer.run_face_job_now("c").unwrap().unwrap().run_now);
    let (paused, _) = writer.pause_face_job("c").unwrap().unwrap();
    assert!(writer.run_face_job_now("c").unwrap().is_none());
    assert!(!paused.run_now);
    assert_eq!(next(&mut reader).spec.job_id, "b");
    assert_eq!(reader.job("c").unwrap().unwrap(), paused);
    assert!(!writer.resume_face_job("c").unwrap().unwrap().run_now);

    let first = JobSpec {
        job_id: "gpu-a".into(),
        operation: "gpu".into(),
        ..album.spec
    };
    let other = writer.enqueue_job(&first).unwrap();
    let selected = writer
        .enqueue_job(&JobSpec {
            job_id: "gpu-b".into(),
            target_id: "matrix-b".into(),
            ..first
        })
        .unwrap();
    let id = &selected.spec.job_id;
    assert!(writer.grant_scheduled_job(id, None).unwrap().is_none());
    assert!(writer
        .grant_scheduled_job(id, Some(selected.sequence - 1))
        .unwrap()
        .is_none());
    let granted = writer
        .grant_scheduled_job(id, Some(selected.sequence))
        .unwrap()
        .unwrap();
    assert_eq!(reader.next_background_job("gpu").unwrap(), Some(granted));
    assert_eq!(reader.job(&other.spec.job_id).unwrap(), Some(other));
}

#[test]
fn interrupted_jobs_resume_from_the_last_committed_results_without_duplicates() {
    use crate::{JobCheckpoint, JobSpec, JobStage, JobState};

    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let mut specification = JobSpec {
        job_id: "job1".into(),
        source_id: "s1".into(),
        operation: "indexation".into(),
        target_id: "source".into(),
        target_revision: 1,
        configuration: "configuration-1".into(),
    };
    let queued = writer.enqueue_job(&specification).unwrap();
    specification.job_id = "duplicate".into();
    assert_eq!(writer.enqueue_job(&specification).unwrap(), queued);
    specification.target_revision = 2;
    specification.job_id = "job2".into();
    let second = writer.enqueue_job(&specification).unwrap();
    let paused = writer
        .checkpoint_job(
            "job2",
            second.sequence,
            JobCheckpoint {
                state: JobState::Paused,
                ..second.checkpoint
            },
            &[],
        )
        .unwrap();
    specification.configuration = "configuration-2".into();
    specification.job_id = "job3".into();
    let third = writer.enqueue_job(&specification).unwrap();
    let waiting = writer
        .checkpoint_job(
            "job3",
            third.sequence,
            JobCheckpoint {
                state: JobState::WaitingSource,
                ..third.checkpoint
            },
            &[],
        )
        .unwrap();

    let started = writer
        .checkpoint_job(
            "job1",
            queued.sequence,
            JobCheckpoint {
                state: JobState::Running,
                ..queued.checkpoint
            },
            &[],
        )
        .unwrap();
    let reading = writer
        .checkpoint_job(
            "job1",
            started.sequence,
            JobCheckpoint {
                stage: JobStage::Reading,
                total: Some(2),
                ..started.checkpoint
            },
            &[],
        )
        .unwrap();
    let first = JobCheckpoint {
        completed: 1,
        ..reading.checkpoint
    };
    let progress = writer
        .checkpoint_job(
            "job1",
            reading.sequence,
            first,
            &[CatalogChange::AddPhoto { photo_id: "p1" }],
        )
        .unwrap();
    assert_eq!(progress.attempts, 1);
    assert_eq!(reader.job("job1").unwrap(), Some(progress));
    drop(reader);
    drop(writer);

    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut writer = CatalogWriter::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
    )
    .unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    assert_eq!(writer.recover_interrupted_jobs().unwrap(), 1);
    assert_eq!(writer.recover_interrupted_jobs().unwrap(), 0);
    assert_eq!(reader.job("job2").unwrap(), Some(paused));
    assert_eq!(reader.job("job3").unwrap(), Some(waiting));
    let ready = reader
        .jobs_by_state(JobState::Queued, None, NonZeroU16::new(10).unwrap())
        .unwrap();
    assert_eq!(ready.len(), 1);
    let resumed = &ready[0];
    assert_eq!(resumed.checkpoint.completed, 1);
    assert_eq!(resumed.checkpoint.stage, JobStage::Reading);
    assert_eq!(resumed.sequence, reading.sequence + 2);
    assert!(writer
        .checkpoint_job(
            "job1",
            reading.sequence + 1,
            first,
            &[CatalogChange::AddPhoto { photo_id: "stale" }],
        )
        .is_err());
    assert!(reader.photo_details("stale").unwrap().is_none());
    let resumed = writer
        .checkpoint_job(
            "job1",
            resumed.sequence,
            JobCheckpoint {
                state: JobState::Running,
                ..resumed.checkpoint
            },
            &[],
        )
        .unwrap();
    assert_eq!(resumed.attempts, 2);
    let follow_up = JobSpec {
        job_id: "job4".into(),
        operation: "synchronisation".into(),
        ..specification
    };
    let final_state = JobCheckpoint {
        state: JobState::Completed,
        completed: 2,
        ..resumed.checkpoint
    };
    assert!(writer
        .checkpoint_job(
            "job1",
            resumed.sequence,
            final_state,
            &[
                CatalogChange::AddPhoto {
                    photo_id: "rollback"
                },
                CatalogChange::EnqueueJob(&follow_up),
                CatalogChange::AddPhoto { photo_id: "p1" }
            ],
        )
        .is_err());
    assert_eq!(reader.job("job1").unwrap().as_ref(), Some(&resumed));
    assert!(reader.job("job4").unwrap().is_none());
    assert!(reader.photo_details("rollback").unwrap().is_none());
    let finished = writer
        .checkpoint_job(
            "job1",
            resumed.sequence,
            final_state,
            &[
                CatalogChange::AddPhoto { photo_id: "p2" },
                CatalogChange::EnqueueJob(&follow_up),
            ],
        )
        .unwrap();
    assert_eq!(reader.job("job1").unwrap(), Some(finished));
    assert_eq!(
        reader.job("job4").unwrap().unwrap().checkpoint.state,
        JobState::Queued
    );
    assert_eq!(
        reader
            .photo_page(None, NonZeroU16::new(10).unwrap())
            .unwrap()
            .entries
            .len(),
        2
    );
}

#[test]
fn publishes_a_new_model_version_without_overwriting_corrections_or_other_analyses() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            add_photo(transaction, "p2")
        })
        .unwrap();
    let old = Analysis {
        analysis_id: "a1".into(),
        content_id: "c1".into(),
        kind: "objects".into(),
        model_id: "synthetic-objects".into(),
        model_version: "v1".into(),
        payload_json: r#"["table"]"#.into(),
    };
    let faces = Analysis {
        analysis_id: "faces-1".into(),
        content_id: "c1".into(),
        kind: "faces".into(),
        model_id: "synthetic-faces".into(),
        model_version: "v1".into(),
        payload_json: "[]".into(),
    };
    writer
        .apply_changes(&[
            CatalogChange::AddAnalysis(&old),
            CatalogChange::AddAnalysis(&faces),
        ])
        .unwrap();
    let before = reader.photo_details("p1").unwrap().unwrap();
    let other_photo = reader.photo_details("p2").unwrap().unwrap();
    assert!(reader
        .analysis_for_content("c1", "objects", "synthetic-objects", "v2")
        .unwrap()
        .is_none());
    let mut result = Analysis {
        analysis_id: "a2".into(),
        model_version: "v2".into(),
        payload_json: r#"["vélo"]"#.into(),
        ..old
    };
    let publication = CatalogChange::PublishAnalysis {
        file: &before.files[0],
        analysis: &result,
    };
    writer
        .apply_changes(std::slice::from_ref(&publication))
        .unwrap();
    writer.apply_changes(&[publication]).unwrap();
    result.analysis_id = "a2-retry".into();
    result.payload_json = "[]".into();
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &other_photo.files[0],
            analysis: &result,
        }])
        .unwrap();
    let published = reader
        .analysis_for_content("c1", "objects", "synthetic-objects", "v2")
        .unwrap()
        .unwrap();
    assert_eq!(published.analysis_id, "a2");
    assert_eq!(published.payload_json, r#"["vélo"]"#);
    assert_eq!(
        reader
            .analysis_for_content("c1", "objects", "synthetic-objects", "v1")
            .unwrap()
            .unwrap()
            .analysis_id,
        "a1"
    );
    assert_eq!(
        reader
            .analysis_for_content("c1", "faces", "synthetic-faces", "v1")
            .unwrap(),
        Some(faces)
    );
    for original in [before, other_photo] {
        let current = reader
            .photo_details(&original.photo.photo_id)
            .unwrap()
            .unwrap();
        assert_eq!(current.photo, original.photo);
        assert_eq!(current.corrections, original.corrections);
        assert_eq!(current.analyses.len(), 3);
    }
}

#[test]
fn confirms_two_faces_for_distinct_people_with_the_same_name() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|tx| {
            add_photo(tx, "p1")?;
            tx.execute_batch(
                "INSERT INTO people VALUES ('one','Camille');
             INSERT INTO face_regions
               (face_id, photo_id, file_id, file_revision, content_id, model_id,
                model_version, detection_index, x, y, width, height, score) VALUES
               ('left','p1','p1',1,'c1','yunet','2023mar',0,0.1,0.2,0.3,0.4,0.9),
               ('right','p1','p1',1,'c1','yunet','2023mar',1,0.6,0.2,0.3,0.4,0.9);",
            )
        })
        .unwrap();
    let options = reader.person_options().unwrap();
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].person.person_id, "one");
    assert!(options[0].portrait.is_none());
    writer.confirm_face_person("p1", "left", "one").unwrap();
    assert!(writer.confirm_face_person("p1", "left", "two").is_err());
    assert!(writer.confirm_face_person("p1", "right", "absent").is_err());
    assert!(writer.create_person_for_face("p1", "left", "Léa").is_err());
    assert!(writer.create_person_for_face("p1", "right", "  ").is_err());
    let second = writer
        .create_person_for_face("p1", "right", " Camille ")
        .unwrap();
    assert_ne!(second, "one");
    let options = reader.person_options().unwrap();
    assert_eq!(options.len(), 2);
    for (id, x) in [("one", 0.1), (second.as_str(), 0.6)] {
        let entry = options.iter().find(|p| p.person.person_id == id).unwrap();
        assert_eq!(entry.person.display_name, "Camille");
        let portrait = entry.portrait.as_ref().unwrap();
        assert_eq!(portrait.photo_id, "p1");
        assert_eq!(
            (portrait.x, portrait.y, portrait.width, portrait.height),
            (x, 0.2, 0.3, 0.4)
        );
    }
    assert!(writer.confirm_face_person("p1", "left", &second).is_err());
    writer.confirm_face_person("p1", "left", "one").unwrap();
    drop(reader);
    drop(writer);
    let db = Connection::open_with_flags(
        directory.join("catalogue-synthetique.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut statement = db
        .prepare(
            "SELECT r.face_id, p.person_id FROM face_regions r
         JOIN confirmed_face_people c ON c.face_id = r.face_id
         JOIN photo_people p ON p.photo_id = r.photo_id AND p.person_id = c.person_id
         ORDER BY r.face_id",
        )
        .unwrap();
    let rows = statement
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<(String, String)>>>()
        .unwrap();
    assert_eq!(
        rows,
        [("left".into(), "one".into()), ("right".into(), second)]
    );
    let revision: i64 = db
        .query_row(
            "SELECT annotation_revision FROM photos WHERE photo_id='p1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(revision, 3);
    let counts: (i64, i64) = db
        .query_row(
            "SELECT count(*), sum(display_name = 'Camille') FROM people",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(counts, (2, 2));
}

#[test]
fn splits_only_selected_confirmed_faces_atomically() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|tx| {
            for photo_id in ["p1", "p2", "p3"] {
                add_photo(tx, photo_id)?;
            }
            for (face_id, photo_id, index) in [
                ("left", "p1", 0),
                ("right", "p1", 1),
                ("second", "p2", 0),
                ("third", "p3", 0),
            ] {
                tx.execute(
                    "INSERT INTO face_regions
                (face_id,photo_id,file_id,file_revision,content_id,model_id,model_version,
                 detection_index,x,y,width,height,score)
                VALUES (?1,?2,?2,1,'c1','yunet','v1',?3,0.1,0.1,0.2,0.2,0.9)",
                    (face_id, photo_id, index),
                )?;
            }
            Ok(())
        })
        .unwrap();
    let old = writer
        .create_person_for_faces(
            &[
                ("p1", "left"),
                ("p1", "right"),
                ("p2", "second"),
                ("p3", "third"),
            ],
            "Paul",
        )
        .unwrap();
    assert!(writer
        .split_person(&old, &[("p1", "left"), ("p3", "second")], "Nina")
        .is_err());
    assert_eq!(reader.person_options().unwrap().len(), 1);
    assert_eq!(reader.confirmed_group_portraits(&old).unwrap().len(), 4);
    let new = writer
        .split_person(&old, &[("p1", "left"), ("p2", "second")], "Nina")
        .unwrap();
    drop(writer);
    drop(reader);
    let conn = Connection::open_with_flags(
        directory.join("catalogue-synthetique.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut reader = CatalogReader::configure(conn).unwrap();
    for (name, id, photos, faces) in [
        ("Paul", old, ["p1", "p3"], ["right", "third"]),
        ("Nina", new, ["p1", "p2"], ["left", "second"]),
    ] {
        let page = reader
            .search_gallery(name, None, None, NonZeroU16::new(10).unwrap())
            .unwrap();
        assert_eq!(
            page.entries
                .iter()
                .map(|p| p.photo_id.as_str())
                .collect::<Vec<_>>(),
            photos
        );
        let members = reader.confirmed_group_portraits(&id).unwrap();
        assert_eq!(
            members
                .iter()
                .map(|m| m.face_id.as_str())
                .collect::<Vec<_>>(),
            faces
        );
    }
}

#[test]
fn corrects_only_the_selected_face_and_keeps_justified_search_links() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|tx| {
            add_photo(tx, "p1")?;
            tx.execute_batch(
                "INSERT INTO people VALUES ('a','Camille'), ('b','Paul'), ('c','Lou');
             INSERT INTO face_regions
               (face_id, photo_id, file_id, file_revision, content_id, model_id,
                model_version, detection_index, x, y, width, height, score) VALUES
               ('left','p1','p1',1,'c1','yunet','v1',0,0.1,0.2,0.3,0.4,0.9),
               ('right','p1','p1',1,'c1','yunet','v1',1,0.6,0.2,0.3,0.4,0.9);",
            )
        })
        .unwrap();
    writer.confirm_face_person("p1", "left", "a").unwrap();
    writer.confirm_face_person("p1", "right", "b").unwrap();
    let matching_jobs = reader.unfinished_jobs(Some("face-match")).unwrap();
    let right = matching_jobs
        .iter()
        .find(|j| j.spec.target_id == "right")
        .unwrap();
    let left = matching_jobs
        .iter()
        .find(|j| j.spec.target_id == "left")
        .unwrap();
    let running = writer
        .checkpoint_job(
            &right.spec.job_id,
            right.sequence,
            crate::JobCheckpoint {
                state: crate::JobState::Running,
                ..right.checkpoint
            },
            &[],
        )
        .unwrap();
    assert!(writer
        .reassign_face_person("p1", "right", "b", "missing")
        .is_err());
    assert_eq!(
        reader.job(&running.spec.job_id).unwrap().unwrap().sequence,
        running.sequence
    );
    writer
        .reassign_face_person("p1", "right", "b", "c")
        .unwrap();
    assert!(writer
        .checkpoint_job(
            &running.spec.job_id,
            running.sequence,
            crate::JobCheckpoint {
                state: crate::JobState::Completed,
                ..running.checkpoint
            },
            &[],
        )
        .is_err());
    let pending = reader.unfinished_jobs(Some("face-match")).unwrap();
    assert_eq!(pending.len(), 2);
    assert!(pending
        .iter()
        .any(|j| j.spec.job_id == left.spec.job_id && j.sequence == left.sequence));
    assert!(pending.iter().any(|j| j.spec.target_id == "right"
        && j.spec.target_revision == 4
        && j.checkpoint.state == crate::JobState::Queued));
    assert!(writer
        .reassign_face_person("p1", "right", "b", "a")
        .is_err());
    let limit = NonZeroU16::new(10).unwrap();
    for name in ["Camille", "Lou"] {
        let hits = reader.search_text(name, limit).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].photo_id, "p1");
        assert_eq!(hits[0].annotation_revision, 4);
    }
    assert!(reader.search_text("Paul", limit).unwrap().is_empty());
    // Deux cadres justifient maintenant Camille. Un lien historique justifie aussi Lou.
    writer
        .write(|tx| {
            tx.execute("INSERT INTO legacy_photo_people VALUES ('p1','c')", [])?;
            Ok(())
        })
        .unwrap();
    writer
        .reassign_face_person("p1", "right", "c", "a")
        .unwrap();
    writer
        .reassign_face_person("p1", "right", "a", "b")
        .unwrap();
    for name in ["Camille", "Paul", "Lou"] {
        assert_eq!(reader.search_text(name, limit).unwrap().len(), 1);
    }
    drop(writer);
    drop(reader);
    let db = Connection::open_with_flags(
        directory.join("catalogue-synthetique.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    for (table, expected) in [
        ("confirmed_face_people", vec![("left", "a"), ("right", "b")]),
        ("rejected_face_people", vec![("right", "a"), ("right", "c")]),
    ] {
        let mut stmt = db
            .prepare(&format!(
                "SELECT face_id, person_id FROM {table} ORDER BY face_id, person_id"
            ))
            .unwrap();
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<(String, String)>>>()
            .unwrap();
        let pairs: Vec<_> = rows
            .iter()
            .map(|(face, person)| (face.as_str(), person.as_str()))
            .collect();
        assert_eq!(pairs, expected);
    }
}

#[test]
fn persists_yunet_regions_from_the_kept_analysis_only_for_the_published_revision() {
    check_published_regions("yunet", "2023mar");
}

#[test]
fn persists_scrfd_regions_from_the_kept_analysis_only_for_the_published_revision() {
    check_published_regions("scrfd", &"ab".repeat(32));
}

fn check_published_regions(model: &str, version: &str) {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|tx| {
            add_photo(tx, "p1")?;
            add_photo(tx, "p2")
        })
        .unwrap();
    let first = reader.photo_details("p1").unwrap().unwrap().files.remove(0);
    let second = reader.photo_details("p2").unwrap().unwrap().files.remove(0);
    let analysis = Analysis {
        analysis_id: "faces-1".into(),
        content_id: "c1".into(),
        kind: "faces".into(),
        model_id: model.into(),
        model_version: version.into(),
        payload_json: r#"{"faces":[{"x":0.1,"y":0.2,"width":0.3,"height":0.4,"score":0.9},
                                  {"x":0.5,"y":0.2,"width":0.3,"height":0.4,"score":0.8}]}"#
            .into(),
    };
    let regions = |reader: &mut CatalogReader, file: &str, revision: i64| {
        reader
            .snapshot(|db| {
                let mut query = db.prepare(
                    "SELECT face_id, x FROM face_regions
                WHERE file_id = ?1 AND file_revision = ?2 ORDER BY detection_index",
                )?;
                let rows = query.query_map((file, revision), |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .unwrap()
    };
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &first,
            analysis: &analysis,
        }])
        .unwrap();
    let initial = regions(&mut reader, &first.file_id, 1);
    assert_eq!(initial.iter().map(|r| r.1).collect::<Vec<_>>(), [0.1, 0.5]);
    assert_ne!(initial[0].0, initial[1].0);
    if model == "scrfd" {
        writer
            .store_arcface_embedding(&initial[0].0, version, &[7; 32], "align-v1", &[1.; 512])
            .unwrap();
    }
    // La deuxième copie était déjà cataloguée avant cette première publication.
    let shared = regions(&mut reader, &second.file_id, 1);
    assert_eq!(shared.iter().map(|r| r.1).collect::<Vec<_>>(), [0.1, 0.5]);
    assert_ne!(shared[0].0, shared[1].0);
    assert!(shared
        .iter()
        .all(|r| initial.iter().all(|other| other.0 != r.0)));
    // Une copie importée après l'analyse réutilise le cache dès son ajout.
    let copy = FileLocation {
        photo_id: "copy".into(),
        file_id: "copy-file".into(),
        relative_path: "copy.jpg".into(),
        location_key: "copy.jpg".into(),
        source_id: first.source_id.clone(),
        content_id: first.content_id.clone(),
        revision: 1,
    };
    writer
        .apply_changes(&[
            CatalogChange::AddPhoto {
                photo_id: &copy.photo_id,
            },
            CatalogChange::AddFile(&copy),
        ])
        .unwrap();
    let copied = regions(&mut reader, &copy.file_id, 1);
    assert_eq!(copied.iter().map(|r| r.1).collect::<Vec<_>>(), [0.1, 0.5]);
    assert_ne!(copied[0].0, copied[1].0);
    assert!(copied
        .iter()
        .all(|r| initial.iter().all(|other| other.0 != r.0)));
    let retry = Analysis {
        analysis_id: "retry".into(),
        payload_json: r#"{"faces":[]}"#.into(),
        ..analysis
    };
    for file in [&first, &second] {
        writer
            .apply_changes(&[CatalogChange::PublishAnalysis {
                file,
                analysis: &retry,
            }])
            .unwrap();
    }
    assert_eq!(regions(&mut reader, &first.file_id, 1), initial);
    assert_eq!(regions(&mut reader, &second.file_id, 1), shared);
    // Un contenu inédit n'a pas encore de cadres pour cette révision.
    writer
        .apply_changes(&[
            CatalogChange::AddContent {
                content_id: "c2",
                byte_size: 100,
                blake3: None,
            },
            CatalogChange::ReviseFile {
                file_id: &first.file_id,
                expected_revision: 1,
                new_revision: 2,
                content_id: "c2",
            },
        ])
        .unwrap();
    assert!(matches!(
        writer.apply_changes(&[CatalogChange::PublishAnalysis {
            file: &first,
            analysis: &retry,
        }]),
        Err(rusqlite::Error::QueryReturnedNoRows)
    ));
    assert!(regions(&mut reader, &first.file_id, 2).is_empty());
    assert_eq!(regions(&mut reader, &first.file_id, 1), initial);
    // Le contenu initial revient : nouvelle révision, mêmes zones, nouveaux identifiants.
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: &first.file_id,
            expected_revision: 2,
            new_revision: 3,
            content_id: "c1",
        }])
        .unwrap();
    let revised = regions(&mut reader, &first.file_id, 3);
    assert_eq!(revised.iter().map(|r| r.1).collect::<Vec<_>>(), [0.1, 0.5]);
    assert_ne!(revised[0].0, revised[1].0);
    assert!(revised
        .iter()
        .all(|r| initial.iter().all(|other| other.0 != r.0)));

    drop(reader);
    drop(writer);
    let reopened = Connection::open_with_flags(
        directory.join("catalogue-synthetique.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut reader = CatalogReader::configure(reopened).unwrap();
    let stored = reader.gallery_primary_face_analysis("copy", model, version).unwrap().unwrap();
    assert_eq!(stored.faces[0].face_id, copied[0].0);
    if model == "scrfd" {
        let vector: Vec<u8> = reader.snapshot(|db| {
            db.query_row(
                "SELECT vector FROM arcface_embeddings WHERE face_id=?1 AND weights_sha256=?2
                 AND alignment_version='align-v1'",
                (&initial[0].0, &[7u8; 32]), |row| row.get(0),
            )
        }).unwrap();
        assert_eq!(vector, 1f32.to_le_bytes().repeat(512));
    }
    assert_eq!(regions(&mut reader, &copy.file_id, 1), copied);
    assert_eq!(regions(&mut reader, &second.file_id, 1), shared);
    assert_eq!(regions(&mut reader, &first.file_id, 1), initial);
    assert_eq!(regions(&mut reader, &first.file_id, 3), revised);
}

#[test]
fn rejects_late_analysis_for_a_revised_file_even_if_content_is_shared() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| {
            add_photo(transaction, "p1")?;
            add_photo(transaction, "p2")
        })
        .unwrap();
    let original = reader.photo_details("p1").unwrap().unwrap();
    let mut result = Analysis {
        analysis_id: "a1".into(),
        content_id: "c1".into(),
        kind: "objects".into(),
        model_id: "synthetic-objects".into(),
        model_version: "v1".into(),
        payload_json: "[]".into(),
    };
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "p1",
            expected_revision: 1,
            new_revision: 2,
            content_id: "c1",
        }])
        .unwrap();
    assert!(writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &original.files[0],
            analysis: &result,
        }])
        .is_err());
    assert!(reader
        .analysis_for_content("c1", "objects", "synthetic-objects", "v1")
        .unwrap()
        .is_none());
    let current = reader.photo_details("p1").unwrap().unwrap();
    result.content_id = "unexpected-content".into();
    assert!(writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &current.files[0],
            analysis: &result,
        }])
        .is_err());
    result.content_id = "c1".into();
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &current.files[0],
            analysis: &result,
        }])
        .unwrap();
    assert_eq!(
        reader
            .analysis_for_content("c1", "objects", "synthetic-objects", "v1")
            .unwrap(),
        Some(result)
    );
}

#[test]
fn concurrent_reads_see_only_committed_imports_and_keep_the_same_snapshot() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);

    writer
        .write(|transaction| {
            add_photo(transaction, "first")?;
            assert_eq!(reader.snapshot(|snapshot| counts(snapshot))?, (0, 0, 0));
            Ok(())
        })
        .unwrap();

    reader
        .snapshot(|snapshot| {
            assert_eq!(counts(snapshot)?, (1, 1, 1));
            writer.write(|transaction| add_photo(transaction, "second"))?;
            assert_eq!(counts(snapshot)?, (1, 1, 1));
            Ok(())
        })
        .unwrap();
    assert_eq!(
        reader.snapshot(|snapshot| counts(snapshot)).unwrap(),
        (2, 2, 2)
    );
}

#[test]
fn failed_import_rolls_back_and_reader_has_no_write_access() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);

    let error = writer.write(|transaction| {
        add_photo(transaction, "partial")?;
        transaction.execute("UPDATE files SET content_id = 'missing'", [])
    });
    assert!(error.is_err());
    assert_eq!(
        reader.snapshot(|snapshot| counts(snapshot)).unwrap(),
        (0, 0, 0)
    );
    assert!(reader
        .snapshot(|snapshot| snapshot.execute("INSERT INTO photos VALUES ('other', 0)", []))
        .is_err());

    let error = writer.write(|transaction| {
        add_photo(transaction, "another-partial")?;
        transaction.execute_batch("COMMIT;")
    });
    assert!(error.is_err());
    assert_eq!(
        reader.snapshot(|snapshot| counts(snapshot)).unwrap(),
        (0, 0, 0)
    );

    writer
        .write(|transaction| add_photo(transaction, "retry"))
        .unwrap();
    let plan = reader
        .snapshot(|snapshot| {
            snapshot.query_row(
            "EXPLAIN QUERY PLAN SELECT file_id FROM files WHERE content_id = 'c1' ORDER BY file_id",
            [],
            |row| row.get::<_, String>(3),
        )
        })
        .unwrap();
    assert!(plan.contains("files_by_content"), "{plan}");
}
#[test]
fn gallery_combines_literal_text_exact_labels_and_stable_pages_across_reopen() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer.write(|tx| {
        tx.execute_batch(r#"
            INSERT INTO photos(photo_id) VALUES('p1'),('p2'),('p3'),('p4');
            INSERT INTO files VALUES
                ('a','p1','s1','c1','personnel/Vacances.JPG','A',1),
                ('b','p1','s1','c1','second.jpg','B',1),
                ('c','p2','s1','c1','temoin.jpg','C',1),
                ('d','p3','s1','c1','autre.jpg','D',1),
                ('e','p4','s1','c1','retire.jpg','E',1);
            INSERT INTO file_metadata(file_id,file_revision,extracted_json) VALUES
                ('a',1,'{"model":"Éclair 5","make":"Optique","keywords":["Été","Mer"]}'),
                ('b',1,'{"model":"Second","keywords":["ÉTÉ","  Mer   du Nord "]}'),
                ('c',1,'{"description":"Soirée en été","keywords":["Été indien"],"make":"Optique"}'),
                ('d',1,'{"model":"Optique","keywords":"Été"}'),
                ('e',1,'{"model":"Optique","keywords":["Été"]}');
            INSERT INTO catalog_exclusions VALUES('p4');
        "#)
    }).unwrap();
    let cap = NonZeroU16::new(10).unwrap();
    let one = NonZeroU16::new(1).unwrap();
    let ids = |page: crate::GalleryPage| {
        page.entries
            .into_iter()
            .map(|p| p.photo_id)
            .collect::<Vec<_>>()
    };
    let card = reader.gallery_photo("p1").unwrap().unwrap();
    assert_eq!(card.name, "Vacances.JPG");
    assert_eq!(card.model.as_deref(), Some("Éclair 5"));
    assert_eq!(card.keywords, ["Été", "Mer", "Mer du Nord"]);
    assert_eq!(
        serde_json::to_value(&card).unwrap(),
        serde_json::json!({
            "name":"Vacances.JPG","photo_id":"p1","model":"Éclair 5","keywords":["Été","Mer","Mer du Nord"]
        })
    );
    assert!(reader.gallery_location("p1").unwrap().is_none());
    writer
        .write(|tx| {
            tx.execute(
                "INSERT INTO local_source_identities VALUES ('s1',?1)",
                [&[7u8, 8, 9][..]],
            )
        })
        .unwrap();
    assert_eq!(
        reader.gallery_location("p1").unwrap(),
        Some((
            "D:/Source-fictive".into(),
            vec![7, 8, 9],
            "personnel/Vacances.JPG".into()
        ))
    );
    assert!(reader.gallery_location("p4").unwrap().is_none());
    assert!(reader.gallery_photo("p4").unwrap().is_none());
    assert!(reader.gallery_photo("inconnu").unwrap().is_none());
    assert_eq!(
        ids(reader
            .search_gallery("vacances.jpg", None, None, cap)
            .unwrap()),
        ["p1"]
    );
    assert!(ids(reader.search_gallery("personnel", None, None, cap).unwrap()).is_empty());
    assert_eq!(
        ids(reader.search_gallery("eclair 5", None, None, cap).unwrap()),
        ["p1"]
    );
    assert_eq!(
        ids(reader.search_gallery("ete", None, None, cap).unwrap()),
        ["p1", "p2", "p3"]
    );
    assert_eq!(
        ids(reader
            .search_gallery("optique ete", Some("ÉTÉ"), None, cap)
            .unwrap()),
        ["p1", "p3"]
    );
    assert_eq!(
        ids(reader
            .search_gallery("", Some("été indien"), None, cap)
            .unwrap()),
        ["p2"]
    );
    assert!(ids(reader.search_gallery("", Some("ét"), None, cap).unwrap()).is_empty());
    assert_eq!(
        ids(reader.search_gallery("  ", None, None, cap).unwrap()),
        ["p1", "p2", "p3"]
    );
    for literal in ["!:(*)", r#""""#, "OR", "NEAR()", "\0"] {
        reader.search_gallery(literal, None, None, cap).unwrap();
    }
    let first = reader.search_gallery("", Some(" été "), None, one).unwrap();
    assert_eq!(first.next_after.as_deref(), Some("p1"));
    assert_eq!(first.entries, [card]);
    drop(reader);
    let reopened = Connection::open_with_flags(
        directory.join("catalogue-synthetique.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut reader = CatalogReader::configure(reopened).unwrap();
    let last = reader
        .search_gallery("", Some("Été"), first.next_after.as_deref(), one)
        .unwrap();
    assert!(last.next_after.is_none());
    assert_eq!(ids(last), ["p3"]);
    // Mutations de mots-clés, de métadonnées et de visibilité après redémarrage.
    writer
        .edit_photo_keyword("p1", 0, crate::KeywordEdit::ExcludeImported("Été"))
        .unwrap();
    assert_eq!(
        ids(reader.search_gallery("", Some("Été"), None, cap).unwrap()),
        ["p3"]
    );
    writer
        .edit_photo_keyword("p1", 1, crate::KeywordEdit::Add("ÉTÉ"))
        .unwrap();
    let effective = reader.photo_keywords("p1").unwrap().unwrap();
    let card = reader.gallery_photo("p1").unwrap().unwrap();
    assert_eq!(card.keywords, effective.effective());
    assert_eq!(card.keywords[0], "ÉTÉ");
    writer
        .write(|tx| {
            tx.execute(
                "UPDATE file_metadata SET extracted_json='{}' WHERE file_id='a'",
                [],
            )
        })
        .unwrap();
    assert!(reader
        .search_gallery("eclair", None, None, cap)
        .unwrap()
        .entries
        .is_empty());
    writer.exclude_photo("p1").unwrap();
    assert_eq!(
        ids(reader.search_gallery("", Some("Été"), None, cap).unwrap()),
        ["p3"]
    );
}

#[test]
fn resumes_sface_from_missing_regions_of_the_current_preview() {
    use crate::{JobCheckpoint, JobStage, JobState};
    use serde_json::json;
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer.write(|tx| add_photo(tx, "group")).unwrap();
    let file = reader
        .photo_details("group")
        .unwrap()
        .unwrap()
        .files
        .remove(0);
    let mut faces = Vec::new();
    for x in [0.0, 0.3, 0.6] {
        faces.push(
            json!({"x": x, "y": 0.1, "width": 0.2, "height": 0.3, "score": 0.96,
            "landmarks": {"right_eye":{"x":x-0.01,"y":0.2}, "left_eye":{"x":x+0.15,"y":0.2},
                "nose":{"x":x+0.10,"y":0.25}, "right_mouth":{"x":x+0.04,"y":0.3},
                "left_mouth":{"x":x+0.14,"y":0.3}}}),
        );
    }
    faces.push(json!({"x":0.8,"y":0.1,"width":0.1,"height":0.2,"score":0.9}));
    let analysis = Analysis {
        analysis_id: "group-analysis".into(),
        content_id: file.content_id.clone(),
        kind: "faces".into(),
        model_id: "yunet".into(),
        model_version: "2023mar".into(),
        payload_json: json!({"faces":faces}).to_string(),
    };
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &file,
            analysis: &analysis,
        }])
        .unwrap();
    let stored = reader
        .gallery_primary_face_analysis("group", "yunet", "2023mar")
        .unwrap()
        .unwrap();
    assert_eq!(stored.faces.len(), 4);
    let pending = reader.pending_sface_regions(&file).unwrap();
    assert_eq!(pending.len(), 3);
    for (region, face) in pending.iter().zip(&stored.faces) {
        assert_eq!(region.face_id, face.face_id);
    }
    assert_eq!(
        pending[0].landmarks,
        [
            [-0.01, 0.2],
            [0.15, 0.2],
            [0.1, 0.25],
            [0.04, 0.3],
            [0.14, 0.3]
        ]
    );
    assert_eq!(pending[2].landmarks[2], [0.7, 0.25]);
    let queued = reader.next_background_job("sface").unwrap().unwrap();
    assert_eq!(queued.spec.target_id, file.file_id);
    assert_eq!(queued.spec.target_revision, file.revision);
    assert_eq!(queued.checkpoint.stage, JobStage::Analysis);
    assert_eq!(queued.checkpoint.total, Some(3));
    let job_id = &queued.spec.job_id;
    let running = writer
        .checkpoint_job(
            job_id,
            queued.sequence,
            JobCheckpoint {
                state: JobState::Running,
                ..queued.checkpoint
            },
            &[],
        )
        .unwrap();
    let checkpoint = JobCheckpoint {
        completed: 1,
        ..running.checkpoint
    };
    fn embedding(region: &crate::PendingSfaceRegion) -> CatalogChange<'_> {
        CatalogChange::PublishSfaceEmbedding {
            face_id: &region.face_id,
            vector: &[1.0; 128],
        }
    }
    assert!(writer
        .checkpoint_job(
            job_id,
            running.sequence,
            checkpoint,
            &[CatalogChange::PublishSfaceEmbedding {
                face_id: &pending[1].face_id,
                vector: &[0.0; 128]
            }]
        )
        .is_err());
    assert_eq!(reader.job(job_id).unwrap().unwrap(), running);
    assert_eq!(reader.pending_sface_regions(&file).unwrap(), pending);
    let interrupted = writer
        .checkpoint_job(
            job_id,
            running.sequence,
            checkpoint,
            &[embedding(&pending[1])],
        )
        .unwrap();
    drop(reader);
    drop(writer);

    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    assert_eq!(writer.recover_interrupted_jobs().unwrap(), 1);
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &file,
            analysis: &analysis,
        }])
        .unwrap();
    let jobs = reader.unfinished_jobs(Some("sface")).unwrap();
    assert_eq!(jobs.len(), 1);
    let queued_again = reader.next_background_job("sface").unwrap().unwrap();
    assert_eq!(&queued_again.spec.job_id, job_id);
    assert_eq!(queued_again.checkpoint.completed, 1);
    assert_eq!(queued_again.checkpoint.total, Some(3));
    assert!(writer
        .checkpoint_job(
            job_id,
            interrupted.sequence,
            JobCheckpoint {
                completed: 2,
                ..interrupted.checkpoint
            },
            &[embedding(&pending[0])]
        )
        .is_err());
    let mut resumed = writer
        .checkpoint_job(
            job_id,
            queued_again.sequence,
            JobCheckpoint {
                state: JobState::Running,
                ..queued_again.checkpoint
            },
            &[],
        )
        .unwrap();
    let remaining = reader.pending_sface_regions(&file).unwrap();
    assert_eq!(
        remaining.iter().collect::<Vec<_>>(),
        [&pending[0], &pending[2]]
    );
    for region in remaining {
        let completed = resumed.checkpoint.completed + 1;
        resumed = writer
            .checkpoint_job(
                job_id,
                resumed.sequence,
                JobCheckpoint {
                    state: if completed == 3 {
                        JobState::Completed
                    } else {
                        JobState::Running
                    },
                    completed,
                    ..resumed.checkpoint
                },
                &[embedding(&region)],
            )
            .unwrap();
    }
    assert!(reader.next_background_job("sface").unwrap().is_none());
    assert_eq!(resumed.checkpoint.completed, 3);
    assert!(reader.pending_sface_regions(&file).unwrap().is_empty());
    writer
        .write(|tx| {
            tx.execute(
                "UPDATE face_embeddings SET generation='previous' WHERE face_id=?1",
                [&pending[1].face_id],
            )
        })
        .unwrap();
    assert_eq!(reader.pending_sface_regions(&file).unwrap(), pending[1..2]);
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: &file.file_id,
            expected_revision: file.revision,
            new_revision: file.revision + 1,
            content_id: &file.content_id,
        }])
        .unwrap();
    assert!(reader.pending_sface_regions(&file).unwrap().is_empty());
    let revised = reader.next_background_job("sface").unwrap().unwrap();
    assert_eq!(revised.spec.target_revision, file.revision + 1);
    assert_eq!(revised.checkpoint.total, Some(3));
    assert_ne!(&revised.spec.job_id, job_id);
}

fn check_sface_album(reference: &[f32; 128], same: &[f32; 128], unknown: &[f32; 128]) {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    writer
        .write(|tx| {
            for id in ["reference", "same", "unknown"] {
                add_photo(tx, id)?;
                tx.execute("INSERT INTO contents VALUES (?1,42,NULL)", [id])?;
                tx.execute("UPDATE files SET content_id=?1 WHERE file_id=?1", [id])?;
                tx.execute(
                    "INSERT INTO face_regions VALUES
                (?1,?1,?1,1,?1,'yunet','2023mar',0,0.1,0.2,0.3,0.4,0.95)",
                    [id],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let person = writer
        .create_person_for_face("reference", "reference", "Camille")
        .unwrap();
    writer
        .store_sface_embedding("reference", reference)
        .unwrap();
    writer.store_sface_embedding("same", same).unwrap();
    assert_eq!(reader.sface_candidate("unknown").unwrap(), None);
    drop(reader);
    drop(writer);

    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    writer.store_sface_embedding("unknown", unknown).unwrap();
    // Un rejeu avec une autre sortie ne remplace pas l’empreinte publiée.
    writer.store_sface_embedding("same", unknown).unwrap();
    assert_eq!(reader.sface_candidate("same").unwrap(), None);
    assert!(reader.face_review_items().unwrap().is_empty());
    let publish = |writer: &mut CatalogWriter, reader: &mut CatalogReader| {
        let job = reader.next_encoded_face_match().unwrap().unwrap();
        let running = writer
            .checkpoint_job(
                &job.spec.job_id,
                job.sequence,
                crate::JobCheckpoint {
                    state: crate::JobState::Running,
                    ..job.checkpoint
                },
                &[],
            )
            .unwrap();
        assert_eq!(
            writer
                .advance_face_match(&running)
                .unwrap()
                .unwrap()
                .checkpoint
                .state,
            crate::JobState::Completed
        );
    };
    publish(&mut writer, &mut reader);
    assert_eq!(
        reader.sface_candidate("same").unwrap().as_ref(),
        Some(&person)
    );
    assert_eq!(reader.sface_candidate("unknown").unwrap(), None);
    assert_eq!(reader.sface_candidate("reference").unwrap(), None);
    let review = reader.face_review_items().unwrap();
    assert_eq!(review.len(), 1);
    assert_eq!(review[0].photo_id, "same");
    assert_eq!(review[0].face_id, "same");
    assert_eq!(review[0].display_name, "Camille");

    // Dépasser la première vingtaine et inclure une génération incompatible.
    writer
        .write(|tx| {
            for n in 0..22 {
                let id = format!("copie-{n:02}");
                add_photo(tx, &id)?;
                tx.execute(
                    "INSERT INTO face_regions VALUES
                     (?1,?1,?1,1,'c1','yunet','2023mar',0,0.1,0.2,0.3,0.4,0.95)",
                    [&id],
                )?;
                if n == 21 {
                    tx.execute("INSERT INTO face_embeddings SELECT ?1,'ancienne',vector FROM face_embeddings WHERE face_id='same'", [&id])?;
                } else {
                    crate::face_embeddings::insert_embedding(tx, &id, same)?;
                }
            }
            Ok(())
        })
        .unwrap();
    publish(&mut writer, &mut reader);
    let review_faces = |reader: &mut CatalogReader| {
        reader
            .face_review_items()
            .unwrap()
            .into_iter()
            .map(|item| (item.face_id, item.display_name))
            .collect::<Vec<_>>()
    };
    let expected: Vec<_> = (0..21)
        .map(|n| format!("copie-{n:02}"))
        .chain(std::iter::once("same".to_owned()))
        .map(|id| (id, "Camille".to_owned()))
        .collect();
    assert_eq!(review_faces(&mut reader), expected);
    writer
        .write(|tx| tx.execute_batch("REINDEX face_embeddings_by_generation"))
        .unwrap();
    drop(reader);
    drop(writer);
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    assert_eq!(review_faces(&mut reader), expected);

    writer
        .write(|tx| {
            tx.execute(
                "INSERT INTO rejected_face_people VALUES ('same',?1)",
                [&person],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(review_faces(&mut reader), expected[..21]);
    assert_eq!(reader.sface_candidate("same").unwrap(), None);

    drop(reader);
    drop(writer);
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    assert_eq!(review_faces(&mut reader), expected[..21]);
    assert_eq!(reader.sface_candidate("same").unwrap(), None);

    writer
        .write(|tx| {
            tx.execute("DELETE FROM rejected_face_people WHERE face_id='same'", [])?;
            tx.execute(
                "UPDATE face_embeddings SET generation='ancienne' WHERE face_id='reference'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(reader.sface_candidate("same").unwrap(), None);
    writer
        .store_sface_embedding("reference", reference)
        .unwrap();
    assert_eq!(
        reader.sface_candidate("same").unwrap().as_ref(),
        Some(&person)
    );
    writer
        .write(|tx| {
            tx.execute("INSERT INTO people VALUES ('keep','Dominique')", [])?;
            tx.execute(
                "INSERT INTO rejected_face_people VALUES ('copie-00',?1),('copie-00','keep'),('reference','keep')",
                [&person],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(!writer.merge_people(&person, &person).unwrap());
    assert!(writer.merge_people("keep", &person).unwrap());
    assert!(!writer.merge_people("keep", &person).unwrap());
    drop(reader);
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    let merged: Vec<_> = expected[1..]
        .iter()
        .map(|(id, _)| (id.clone(), "Dominique".to_owned()))
        .collect();
    assert_eq!(review_faces(&mut reader), merged);
    let rejected: i64 = reader
        .snapshot(|tx| {
            tx.query_row(
                "SELECT count(*) FROM rejected_face_people WHERE person_id='keep'",
                [],
                |r| r.get(0),
            )
        })
        .unwrap();
    assert_eq!(rejected, 1);
    assert_eq!(reader.person_options().unwrap().len(), 1);
    writer
        .write(|tx| {
            tx.execute(
                "UPDATE files SET file_revision=2 WHERE file_id='reference'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(reader.sface_candidate("same").unwrap(), None);
    assert!(writer
        .store_sface_embedding("reference", reference)
        .is_err());
}

#[test]
fn sface_candidates_follow_current_confirmed_references() {
    let mut reference = [0.0; 128];
    reference[0] = 2.0;
    let mut unknown = [0.0; 128];
    unknown[1] = 1.0;
    check_sface_album(&reference, &reference, &unknown);
}

#[test]
#[ignore = "recette CPU U04-A sur les trois copies CL"]
fn sface_candidates_on_isolated_album() {
    let path = std::env::var_os("PHOTO_FINDER_U04_ALBUM_VECTORS").unwrap();
    let corpus: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let vector = |event| -> [f32; 128] {
        let row = corpus["test"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["event"].as_str() == Some(event))
            .unwrap();
        serde_json::from_value::<Vec<f32>>(row["embedding"].clone())
            .unwrap()
            .try_into()
            .unwrap()
    };
    check_sface_album(
        &vector("df-1-comic-panel"),
        &vector("df-1-black-collar"),
        &vector("df-13-studio-white"),
    );
}

fn group_album(
    faces: &[(&str, &str, Option<[f32; 128]>)],
    confirmed: Option<&str>,
) -> Vec<Vec<String>> {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    seed_group_faces(&mut writer, faces, confirmed);
    let ids = faces
        .iter()
        .rev()
        .map(|(id, _, _)| id.to_string())
        .collect::<Vec<_>>();
    let continuous = reader.unknown_face_groups(&ids).unwrap();
    if let Some(mut pass) = reader.start_unknown_face_grouping().unwrap() {
        let actual = loop {
            if pass.advance() {
                if let Some(groups) = writer.checkpoint_unknown_face_grouping(&pass).unwrap() {
                    break groups;
                }
            }
        };
        assert_eq!(actual, continuous);
    } else {
        assert!(continuous.is_empty());
    }
    continuous
}

fn seed_group_faces(
    writer: &mut CatalogWriter,
    faces: &[(&str, &str, Option<[f32; 128]>)],
    confirmed: Option<&str>,
) {
    let mut photos = std::collections::BTreeSet::new();
    writer
        .write(|tx| {
            for (index, (id, photo, _)) in faces.iter().enumerate() {
                if photos.insert(photo) {
                    add_photo(tx, photo)?;
                    tx.execute("INSERT INTO contents VALUES (?1,42,NULL)", [photo])?;
                    tx.execute("UPDATE files SET content_id=?1 WHERE file_id=?1", [photo])?;
                }
                tx.execute(
                    "INSERT INTO face_regions VALUES
                (?1,?2,?2,1,?2,'yunet','2023mar',?3,0.1,0.2,0.3,0.4,0.95)",
                    (id, photo, index),
                )?;
            }
            Ok(())
        })
        .unwrap();
    for (id, photo, vector) in faces {
        if let Some(vector) = vector {
            writer.store_sface_embedding(id, vector).unwrap();
        }
        if Some(*id) == confirmed {
            writer.create_person_for_face(photo, id, "Camille").unwrap();
        }
    }
}

#[test]
fn manual_face_uses_the_displayed_revision_and_keeps_automatic_regions() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    seed_group_faces(
        &mut writer,
        &[("neighbor", "photo", None)],
        Some("neighbor"),
    );
    let bounds = crate::FaceBounds {
        x: 0.6,
        y: 0.4,
        width: 0.1,
        height: 0.2,
    };
    assert!(writer
        .add_manual_face("photo", "photo", 2, &bounds)
        .is_err());
    let id = writer
        .add_manual_face("photo", "photo", 1, &bounds)
        .unwrap();
    let person = writer
        .create_person_for_face("photo", &id, "Ariane")
        .unwrap();
    let frames = reader.confirmed_group_portraits(&person).unwrap();
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].face_id, id);
    assert_eq!(frames[0].detection_index, 1);
    let regions: i64 = reader
        .snapshot(|db| {
            db.query_row(
        "SELECT count(*) FROM current_face_regions JOIN confirmed_face_people USING(face_id)
         WHERE photo_id='photo'", [], |row| row.get(0)
    )
        })
        .unwrap();
    assert_eq!(regions, 2);
}

#[test]
fn one_historical_mask_can_only_be_applied_once_per_generation() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    seed_group_faces(&mut writer, &[("left", "group", None), ("right", "group", None)], None);
    writer.write(|tx| tx.execute(
        "INSERT INTO face_regions VALUES
         ('old','group','group',1,'group','yunet','prior',0,0.1,0.2,0.8,0.4,0.9)", [],
    )).unwrap();
    assert!(writer.hide_unconfirmed_face("group", "old").unwrap());
    assert!(writer.hide_face_with_prior_mask("group", "right", Some("old")).unwrap());
    assert!(!writer.hide_face_with_prior_mask("group", "left", Some("old")).unwrap());
    let remaining: String = reader.snapshot(|db| db.query_row(
        "SELECT face_id FROM visible_face_regions WHERE photo_id='group'", [], |row| row.get(0),
    )).unwrap();
    assert_eq!(remaining, "left");
}

#[test]
fn returning_to_a_reviewed_detector_preserves_the_mask_and_confirmed_neighbor() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    seed_group_faces(
        &mut writer,
        &[("wrong", "group", None), ("neighbor", "group", None)],
        Some("neighbor"),
    );
    writer
        .write(|tx| {
            tx.execute_batch(
                "INSERT INTO analyses VALUES
         ('a','group','faces','yunet','2023mar','{}'),
         ('b','group','faces','scrfd','test-b','{}'),
         ('c','group','faces','scrfd','test-c','{}');
         INSERT INTO face_regions VALUES
         ('b1','group','group',1,'group','scrfd','test-b',0,0.1,0.2,0.3,0.4,0.9),
         ('c1','group','group',1,'group','scrfd','test-c',0,0.1,0.2,0.3,0.4,0.9);",
            )
        })
        .unwrap();
    assert!(writer.hide_unconfirmed_face("group", "wrong").unwrap());
    assert!(writer
        .hide_face_with_prior_mask("group", "b1", Some("wrong"))
        .unwrap());
    let third = reader
        .gallery_primary_face_analysis("group", "scrfd", "test-c")
        .unwrap()
        .unwrap();
    assert_eq!(third.prior_masks.len(), 1);
    assert_eq!(third.prior_masks[0].face_id, "wrong");
    // Simule une chaîne A → B → C déjà enregistrée par la version précédente.
    writer
        .write(|tx| {
            tx.execute(
                "INSERT INTO hidden_face_regions(face_id,prior_face_id) VALUES ('c1','b1')",
                [],
            )
        })
        .unwrap();
    drop(reader);
    drop(writer);
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    let first = reader
        .gallery_primary_face_analysis("group", "yunet", "2023mar")
        .unwrap()
        .unwrap();
    assert!(first.prior_masks.is_empty());
    assert!(first.prior_confirmations.is_empty());
    assert!(first.faces[0].hidden);
    assert!(!first.faces[1].hidden);
    assert_eq!(
        first.faces[1]
            .confirmed_person
            .as_ref()
            .unwrap()
            .display_name,
        "Camille"
    );
    for version in ["test-b", "test-c"] {
        let stored = reader
            .gallery_primary_face_analysis("group", "scrfd", version)
            .unwrap()
            .unwrap();
        let [prior] = stored.prior_confirmations.as_slice() else {
            panic!("expected only the historical confirmation");
        };
        assert_eq!(prior.face_id, "neighbor");
        assert_eq!(prior.person.display_name, "Camille");
        assert_eq!(prior.model_id, "yunet");
        assert_eq!(prior.model_version, "2023mar");
        assert!(stored.faces.iter().all(|face| face.confirmed_person.is_none()));
        assert!(stored.prior_masks.is_empty());
        assert!(stored.faces[0].hidden);
    }
    writer
        .write(|tx| {
            tx.execute(
                "INSERT INTO face_regions VALUES
        ('extra','group','group',1,'group','yunet','2023mar',2,0.6,0.2,0.2,0.3,0.9)",
                [],
            )
        })
        .unwrap();
    assert!(!writer
        .hide_face_with_prior_mask("group", "extra", Some("c1"))
        .unwrap());
}

#[test]
fn hiding_a_detection_excludes_it_from_matching_and_grouping() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let vector = [1.0; 128];
    seed_group_faces(
        &mut writer,
        &[
            ("reference", "other", Some(vector)),
            ("false", "group", Some(vector)),
            ("neighbor", "group", None),
        ],
        Some("reference"),
    );
    let neighbor = writer
        .create_person_for_face("group", "neighbor", "Paul")
        .unwrap();
    assert!(!writer.hide_unconfirmed_face("group", "neighbor").unwrap());
    assert!(!writer.hide_unconfirmed_face("other", "false").unwrap());
    let job = reader.next_encoded_face_match().unwrap().unwrap();
    let running = writer
        .checkpoint_job(
            &job.spec.job_id,
            job.sequence,
            crate::JobCheckpoint {
                state: crate::JobState::Running,
                ..job.checkpoint
            },
            &[],
        )
        .unwrap();
    writer.advance_face_match(&running).unwrap().unwrap();
    assert!(reader.sface_candidate("false").unwrap().is_some());
    assert!(writer.hide_unconfirmed_face("group", "false").unwrap());
    // Un encodage déjà admis peut finir après la correction.
    writer.store_sface_embedding("false", &vector).unwrap();
    assert!(writer
        .confirm_face_person("group", "false", &neighbor)
        .is_err());
    assert!(reader
        .unknown_face_groups(&["false".into()])
        .unwrap()
        .is_empty());
    assert!(reader.sface_candidate("false").unwrap().is_none());
    assert_eq!(
        reader.confirmed_group_portraits(&neighbor).unwrap()[0].face_id,
        "neighbor"
    );
}

#[test]
fn gallery_intersects_confirmed_people_after_reopen() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, reader) = open_test_catalog(&directory, &root);
    seed_group_faces(
        &mut writer,
        &[
            ("a", "p1", None),
            ("b", "p1", None),
            ("c", "p2", None),
            ("d", "p3", None),
            ("e", "p1", None),
            ("f", "p4", None),
        ],
        None,
    );
    let lea = writer
        .create_person_for_faces(&[("p1", "a"), ("p2", "c"), ("p1", "e")], "Léa")
        .unwrap();
    let paul = writer
        .create_person_for_faces(&[("p1", "b"), ("p3", "d")], "Paul")
        .unwrap();
    drop((writer, reader));
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    let mut photos = |people: &[String]| {
        reader
            .search_gallery_with_people(
                "",
                None,
                people,
                None,
                std::num::NonZeroU16::new(10).unwrap(),
            )
            .unwrap()
            .entries
            .into_iter()
            .map(|p| p.photo_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(photos(std::slice::from_ref(&lea)), ["p1", "p2"]);
    assert_eq!(photos(std::slice::from_ref(&paul)), ["p1", "p3"]);
    assert_eq!(photos(&[lea, paul]), ["p1"]);
}

#[test]
fn matching_resumes_at_the_next_unscored_portrait() {
    use crate::{JobCheckpoint, JobState};
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let ids: Vec<_> = (0..129).map(|i| format!("target-{i:03}")).collect();
    let mut faces = vec![("ref", "portrait", Some([1.0; 128]))];
    faces.extend([("late", "group", None), ("same-photo", "portrait", None)]);
    faces.extend(
        ids.iter()
            .map(|id| (id.as_str(), "group", Some([1.0; 128]))),
    );
    seed_group_faces(&mut writer, &faces, Some("ref"));
    let path = directory.join("catalogue-synthetique.sqlite3");
    for expected in [128, 129, 130] {
        if expected == 130 {
            writer
                .store_sface_embedding("same-photo", &[1.0; 128])
                .unwrap();
            writer.store_sface_embedding(&ids[0], &[1.0; 128]).unwrap();
            assert!(reader.next_encoded_face_match().unwrap().is_none());
            writer.store_sface_embedding("late", &[1.0; 128]).unwrap();
            drop(writer);
            writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
        }
        let job = reader.next_encoded_face_match().unwrap().unwrap();
        if expected == 130 {
            assert_eq!(job.checkpoint.completed, 129);
            assert_eq!(job.checkpoint.total, None);
        }
        let running = writer
            .checkpoint_job(
                &job.spec.job_id,
                job.sequence,
                JobCheckpoint {
                    state: JobState::Running,
                    ..job.checkpoint
                },
                &[],
            )
            .unwrap();
        let result = writer.advance_face_match(&running).unwrap().unwrap();
        assert_eq!(result.checkpoint.completed, expected);
        assert!(writer.advance_face_match(&running).unwrap().is_none());
        drop(writer);
        writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    }
    assert!(reader.next_encoded_face_match().unwrap().is_none());
    let scored: usize = reader
        .snapshot(|tx| {
            tx.query_row(
                "SELECT count(*) FROM face_match_scores WHERE abs(score-1)<0.000001",
                [],
                |row| row.get(0),
            )
        })
        .unwrap();
    assert_eq!(scored, 130);
}

#[test]
fn face_matching_modes_preserve_decisions_after_reopen() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let vector = [1.0; 128];
    seed_group_faces(
        &mut writer,
        &[
            ("reference", "portrait", Some(vector)),
            ("rejected", "group", Some(vector)),
            ("candidate", "group", Some(vector)),
        ],
        Some("reference"),
    );
    let person = reader.person_options().unwrap().remove(0).person.person_id;
    writer
        .write(|tx| {
            tx.execute(
                "INSERT INTO rejected_face_people VALUES ('rejected',?1)",
                [&person],
            )?;
            Ok(())
        })
        .unwrap();
    let manual = writer
        .add_manual_face(
            "portrait",
            "portrait",
            1,
            &crate::FaceBounds {
                x: 0.6,
                y: 0.4,
                width: 0.1,
                height: 0.2,
            },
        )
        .unwrap();
    writer
        .confirm_face_person("portrait", &manual, &person)
        .unwrap();

    let claim = |writer: &mut CatalogWriter, reader: &mut CatalogReader| {
        let job = reader.next_encoded_face_match().unwrap().unwrap();
        assert_eq!(job.spec.target_id, "reference");
        writer
            .checkpoint_job(
                &job.spec.job_id,
                job.sequence,
                crate::JobCheckpoint {
                    state: crate::JobState::Running,
                    ..job.checkpoint
                },
                &[],
            )
            .unwrap()
    };
    let stale = claim(&mut writer, &mut reader);
    assert_eq!(writer.rerun_face_matching().unwrap(), 1);
    assert!(writer.advance_face_match(&stale).unwrap().is_none());
    let matching = claim(&mut writer, &mut reader);
    assert_eq!(matching.spec.job_id, stale.spec.job_id);
    writer.advance_face_match(&matching).unwrap().unwrap();
    assert!(reader.sface_candidate("candidate").unwrap().is_some());
    assert!(reader.sface_candidate("rejected").unwrap().is_none());

    assert_eq!(writer.rebuild_face_references().unwrap(), 1);
    assert!(reader.sface_candidate("candidate").unwrap().is_none());
    drop(reader);
    drop(writer);
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    let rebuilt = claim(&mut writer, &mut reader);
    assert_ne!(rebuilt.spec.job_id, matching.spec.job_id);
    writer.advance_face_match(&rebuilt).unwrap().unwrap();
    assert!(reader.sface_candidate("candidate").unwrap().is_some());
    assert!(reader.sface_candidate("rejected").unwrap().is_none());
    assert!(reader.unfinished_jobs(Some("faces")).unwrap().is_empty());
    reader
        .snapshot(|tx| {
            assert_eq!(
                tx.query_row(
                    "SELECT count(*) FROM confirmed_face_people
             WHERE person_id=?1 AND (face_id='reference' OR face_id=?2)",
                    (&person, &manual),
                    |r| r.get::<_, usize>(0),
                )?,
                2
            );
            assert!(tx.query_row(
                "SELECT model_id='manual' AND x=0.6 AND y=0.4 AND width=0.1 AND height=0.2
             FROM face_regions WHERE face_id=?1",
                [&manual],
                |r| r.get::<_, bool>(0),
            )?);
            Ok(())
        })
        .unwrap();
}

#[test]
fn arcface_matching_modes_use_only_compatible_confirmed_references_after_reopen() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, reader) = open_test_catalog(&directory, &root);
    let detector = "aa".repeat(32);
    let other_detector = "bb".repeat(32);
    let weights = [0x11; 32];
    let digest = "11".repeat(32);
    seed_group_faces(
        &mut writer,
        &[
            ("reference", "portrait", None),
            ("candidate", "group", None),
            ("other-weights", "group", None),
            ("other-detector", "group", None),
        ],
        None,
    );
    writer.write(|tx| {
        tx.execute(
            "UPDATE face_regions SET model_id='scrfd',model_version=?1",
            [&detector],
        )?;
        tx.execute(
            "UPDATE face_regions SET model_version=?1 WHERE face_id='other-detector'",
            [&other_detector],
        )?;
        Ok(())
    }).unwrap();
    writer.create_person_for_face("portrait", "reference", "Camille").unwrap();
    for (face, version, weights) in [
        ("reference", &detector, weights),
        ("candidate", &detector, weights),
        ("other-weights", &detector, [0x22; 32]),
        ("other-detector", &other_detector, weights),
    ] {
        writer.store_arcface_embedding(face, version, &weights, crate::ARCFACE_ALIGNMENT, &[1.0; 512]).unwrap();
    }
    assert_eq!(writer.rebuild_arcface_references(&detector, &digest).unwrap(), 1);
    drop(reader);
    drop(writer);

    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    ).unwrap();
    let configuration = crate::arcface_match_configuration(&detector, &digest);
    for pass in 0..2 {
        if pass == 1 {
            assert_eq!(writer.rerun_face_matching_for(&configuration).unwrap(), 1);
        }
        let job = reader.next_encoded_face_match().unwrap().unwrap();
        assert_eq!(job.spec.target_id, "reference");
        assert_eq!(job.spec.configuration, configuration);
        let running = writer.checkpoint_job(
            &job.spec.job_id,
            job.sequence,
            crate::JobCheckpoint { state: crate::JobState::Running, ..job.checkpoint },
            &[],
        ).unwrap();
        let finished = writer.advance_face_match(&running).unwrap().unwrap();
        assert_eq!(finished.checkpoint.state, crate::JobState::Completed);
        assert_eq!(finished.checkpoint.completed, 1);
        reader.snapshot(|tx| {
            let (face, score): (String, f64) = tx.query_row(
                "SELECT face_id,score FROM face_match_scores WHERE job_id=?1",
                [&job.spec.job_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_eq!(face, "candidate");
            assert!((score - 1.0).abs() < 1e-6);
            Ok(())
        }).unwrap();
    }
    assert!(reader.unfinished_jobs(Some("faces")).unwrap().is_empty());
}

#[test]
fn confirmation_enqueues_matching_atomically_for_preencoded_faces() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    seed_group_faces(
        &mut writer,
        &[("a", "p1", Some([1.0; 128])), ("b", "p2", Some([1.0; 128]))],
        None,
    );
    assert!(writer
        .create_person_for_faces(&[("p1", "a"), ("p2", "absent")], "Camille")
        .is_err());
    assert!(reader
        .unfinished_jobs(Some("face-match"))
        .unwrap()
        .is_empty());
    assert!(reader.person_options().unwrap().is_empty());

    let person = writer.create_person_for_face("p1", "a", "Camille").unwrap();
    writer.confirm_face_person("p1", "a", &person).unwrap();
    drop(writer);
    drop(reader);
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    assert_eq!(reader.person_options().unwrap()[0].person.person_id, person);
    let jobs = reader.unfinished_jobs(Some("face-match")).unwrap();
    assert_eq!(jobs.len(), 1);
    let job = &jobs[0];
    assert_eq!(job.spec.target_id, "a");
    assert_eq!(job.spec.target_revision, 2);
    assert_eq!(job.spec.configuration, crate::SFACE_GENERATION);
    assert_eq!(job.checkpoint.state, crate::JobState::Queued);
    assert_eq!(job.attempts, 0);
}

#[test]
fn partial_group_assignment_commits_only_the_selection() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let vector = Some([1.0; 128]);
    seed_group_faces(
        &mut writer,
        &[
            ("a", "p1", vector),
            ("b", "p2", vector),
            ("c", "p3", vector),
            ("d", "p4", vector),
        ],
        None,
    );
    let ids = ["a", "b", "c", "d"].map(String::from);
    let stale = [("p1", "a"), ("p2", "missing")];
    assert!(writer.create_person_for_faces(&stale, "Annulé").is_err());
    assert!(reader.person_options().unwrap().is_empty());
    let person = writer
        .create_person_for_faces(&[("p2", "b"), ("p3", "c")], "Camille")
        .unwrap();
    assert!(writer.confirm_selected_faces(&stale, &person).is_err());
    assert_eq!(
        reader.unknown_face_groups(&ids).unwrap(),
        vec![vec!["a", "d"]]
    );
    writer
        .confirm_selected_faces(&[("p1", "a"), ("p2", "b")], &person)
        .unwrap();
    assert_eq!(reader.unknown_face_groups(&ids).unwrap(), vec![vec!["d"]]);
}

#[test]
fn explicit_separation_survives_regrouping_and_reopen() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let vector = Some([1.0; 128]);
    seed_group_faces(
        &mut writer,
        &[
            ("a", "p1", vector),
            ("b", "p2", vector),
            ("c", "p3", vector),
        ],
        None,
    );
    let ids = ["a", "b", "c"].map(String::from);
    assert_eq!(
        reader.unknown_face_groups(&ids).unwrap(),
        [vec!["a", "b", "c"]]
    );
    writer.separate_faces("c", "a").unwrap();
    writer.separate_faces("a", "c").unwrap();
    drop(writer);
    drop(reader);
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    assert_eq!(
        reader.unknown_face_groups(&ids).unwrap(),
        [vec!["a", "b"], vec!["c"]]
    );
    assert_eq!(
        reader
            .unknown_face_groups(&[ids[2].clone(), ids[0].clone()])
            .unwrap(),
        [vec!["a"], vec!["c"]]
    );
}

#[test]
fn unknown_group_checkpoint_resumes_and_discards_obsolete_neighbors() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let ids: Vec<_> = (0..130).map(|i| format!("id{i:03}")).collect();
    let faces: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let vector = matches!(i, 0 | 1 | 128).then_some([1.0; 128]);
            (id.as_str(), id.as_str(), vector)
        })
        .collect();
    seed_group_faces(&mut writer, &faces, None);
    let expected = reader.unknown_face_groups(&ids).unwrap();
    assert_eq!(expected[0], ["id000", "id001", "id128"]);
    let mut pass = reader.start_unknown_face_grouping().unwrap().unwrap();
    assert!(pass.advance());
    assert_eq!(
        writer.checkpoint_unknown_face_grouping(&pass).unwrap(),
        None
    );
    drop(pass);
    drop(reader);
    drop(writer);
    let path = directory.join("catalogue-synthetique.sqlite3");
    let mut writer = CatalogWriter::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
    )
    .unwrap();
    let mut reader = CatalogReader::configure(
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    let mut resumed = reader.start_unknown_face_grouping().unwrap().unwrap();
    resumed.advance();
    assert!(!resumed.is_complete());
    assert!(resumed.advance());
    assert!(resumed.is_complete());
    assert_eq!(
        writer.checkpoint_unknown_face_grouping(&resumed).unwrap(),
        Some(expected)
    );

    writer.separate_faces("id000", "id001").unwrap();
    let mut stale = reader.start_unknown_face_grouping().unwrap().unwrap();
    assert!(stale.advance());
    assert_eq!(
        writer.checkpoint_unknown_face_grouping(&stale).unwrap(),
        None
    );
    writer
        .create_person_for_face("id128", "id128", "Camille")
        .unwrap();
    while !stale.is_complete() {
        stale.advance();
    }
    assert_eq!(
        writer.checkpoint_unknown_face_grouping(&stale).unwrap(),
        None
    );
    assert_eq!(reader.completed_unknown_face_groups().unwrap(), None);

    let mut fresh = reader.start_unknown_face_grouping().unwrap().unwrap();
    assert!(fresh.advance());
    assert!(!fresh.is_complete());
    assert!(!fresh.advance());
    assert!(fresh.advance());
    let revised = reader.unknown_face_groups(&ids).unwrap();
    assert_eq!(revised.len(), 129);
    assert!(revised.iter().all(|g| g.len() == 1 && g[0] != "id128"));
    assert_eq!(
        writer.checkpoint_unknown_face_grouping(&fresh).unwrap(),
        Some(revised)
    );
}

#[test]
fn unknown_groups_rank_neighbors_across_page_boundaries() {
    let ids: Vec<_> = (0..138).map(|i| format!("id{i:03}")).collect();
    // Dix voisins à égalité, répartis sur deux pages. Seuls les neuf premiers
    // ont chacun les huit autres dans leur voisinage réciproque.
    let faces: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let vector = (i == 0 || (128..137).contains(&i)).then_some([1.0; 128]);
            (id.as_str(), id.as_str(), vector)
        })
        .collect();
    let groups = group_album(&faces, None);
    let mut expected = vec![ids[0].clone()];
    expected.extend_from_slice(&ids[128..136]);
    assert_eq!(groups[0], expected);
    assert_eq!(groups.len(), 130);
    assert!(groups.iter().skip(1).all(|group| group.len() == 1));
    let mut returned: Vec<_> = groups.into_iter().flatten().collect();
    returned.sort();
    assert_eq!(returned, ids);
}

#[test]
fn unknown_groups_require_pairwise_agreement_and_keep_isolates() {
    let vector = |angle: f32| {
        let mut v = [0.0; 128];
        (v[1], v[0]) = angle.to_radians().sin_cos();
        Some(v)
    };
    let chain = [
        ("a", "p1", vector(0.0)),
        ("b", "p2", vector(25.0)),
        ("c", "p3", vector(58.0)),
        ("d", "p4", None),
        ("e", "p5", vector(0.0)),
    ];
    assert_eq!(
        group_album(&chain, Some("e")),
        [vec!["a", "b"], vec!["c"], vec!["d"]]
    );
    let shared = [
        ("a", "p1", vector(0.0)),
        ("b", "p2", vector(2.0)),
        ("c", "p1", vector(5.0)),
    ];
    assert_eq!(group_album(&shared, None), [vec!["a", "b"], vec!["c"]]);
    let ids: Vec<_> = (0..10).map(|i| format!("f{i}")).collect();
    let ties: Vec<_> = ids
        .iter()
        .map(|id| (id.as_str(), id.as_str(), vector(0.0)))
        .collect();
    assert_eq!(
        group_album(&ties, None),
        [ids[..9].to_vec(), ids[9..].to_vec()]
    );
}

#[test]
#[ignore = "recette U05-A sur empreintes des copies CL"]
fn unknown_groups_on_isolated_album() {
    let path = std::env::var_os("PHOTO_FINDER_U04_ALBUM_VECTORS").unwrap();
    let corpus: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let faces: Vec<_> = corpus["test"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let event = row["event"].as_str().unwrap();
            let vector: Vec<f32> = serde_json::from_value(row["embedding"].clone()).unwrap();
            (event, event, Some(vector.try_into().unwrap()))
        })
        .collect();
    assert_eq!(
        group_album(&faces, None),
        [
            vec!["df-1-black-collar", "df-1-comic-panel"],
            vec!["df-13-studio-white"]
        ]
    );
}

#[test]
#[ignore = "mesure U05-A sur les 25 copies CL"]
fn unknown_groups_measure_annotated_album() {
    let path = std::env::var_os("PHOTO_FINDER_U05_CL_VECTORS").unwrap();
    let corpus: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let annotations: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../worker/faces/deepface_test_annotations.json"
    ))
    .unwrap();
    let rows = corpus["test"].as_array().unwrap();
    let photos = annotations.as_array().unwrap();
    assert_eq!((photos.len(), rows.len()), (25, 25));
    let mut labels = std::collections::BTreeMap::new();
    let mut faces = Vec::new();
    for (row, photo) in rows.iter().zip(photos) {
        assert_eq!(photo["faces"].as_array().unwrap().len(), 1);
        assert_eq!(row["event"], photo["event"]);
        assert_eq!(row["person"], photo["faces"][0]["person"]);
        let id = photo["file"].as_str().unwrap();
        labels.insert(id, row["person"].as_str().unwrap());
        let vector: Vec<f32> = serde_json::from_value(row["embedding"].clone()).unwrap();
        faces.push((id, id, Some(vector.try_into().unwrap())));
    }
    let groups = group_album(&faces, None);
    let mut membership = std::collections::BTreeMap::new();
    for (index, group) in groups.iter().enumerate() {
        for id in group {
            assert!(membership.insert(id.as_str(), index).is_none());
        }
    }
    assert_eq!(membership.len(), labels.len());
    let (mut correct, mut merged, mut split, mut separate) = (0, 0, 0, 0);
    for (i, (a, person)) in labels.iter().enumerate() {
        for (b, other) in labels.iter().skip(i + 1) {
            match (person == other, membership[a] == membership[b]) {
                (true, true) => correct += 1,
                (false, true) => merged += 1,
                (true, false) => split += 1,
                (false, false) => separate += 1,
            }
        }
    }
    println!("{} groupes dont {} isolés ; paires correctes réunies {correct}, fusions erronées {merged}, séparations abusives {split}, paires différentes séparées {separate}",groups.len(),groups.iter().filter(|g| g.len()==1).count());
    assert_eq!((correct, merged, split, separate), (30, 0, 8, 262));
}

/// Run alone with --ignored --nocapture --test-threads=1 for SQLite memory accounting.
#[test]
#[ignore = "FAC-005: qualification sur 60 000 photos synthétiques"]
fn measures_filtered_face_match_on_60000_photos() {
    use crate::{JobCheckpoint, JobState};
    use std::time::Instant;

    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let aligned: Vec<u8> = [1.0_f32; 128]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    let opposite: Vec<u8> = [-1.0_f32; 128]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    writer.write(|tx| {
        tx.execute_batch("
            WITH RECURSIVE seq(n) AS (VALUES(0) UNION ALL SELECT n+1 FROM seq WHERE n<59999)
            INSERT INTO photos SELECT printf('p%05d',n),1 FROM seq;
            INSERT INTO contents SELECT photo_id,42,NULL FROM photos;
            INSERT INTO files SELECT photo_id,photo_id,'s1',photo_id,photo_id||'.jpg',photo_id||'.jpg',1 FROM photos;
            INSERT INTO face_regions SELECT photo_id,photo_id,photo_id,1,photo_id,'yunet','2023mar',0,0.1,0.2,0.3,0.4,0.95 FROM photos;
            INSERT INTO face_regions VALUES ('same-photo','p00000','p00000',1,'p00000','yunet','2023mar',1,0.5,0.2,0.3,0.4,0.95);
        ")?;
        tx.execute("INSERT INTO face_embeddings SELECT face_id,
            CASE WHEN face_id LIKE '%9' THEN 'ancienne' ELSE ?1 END,
            CASE WHEN face_id IN ('p00000','p00001') THEN ?2 ELSE ?3 END FROM face_regions",
            (crate::SFACE_GENERATION, &aligned, &opposite))?;
        Ok(())
    }).unwrap();

    // Compteurs SQLite du processus, remis à zéro après la préparation du catalogue.
    unsafe { rusqlite::ffi::sqlite3_memory_highwater(1) };
    let baseline = unsafe { rusqlite::ffi::sqlite3_memory_used() };
    let start = Instant::now();
    let person = writer
        .create_person_for_face("p00000", "p00000", "Camille")
        .unwrap();
    let mut batches = 0;
    while let Some(job) = reader.next_encoded_face_match().unwrap() {
        let running = writer
            .checkpoint_job(
                &job.spec.job_id,
                job.sequence,
                JobCheckpoint {
                    state: JobState::Running,
                    ..job.checkpoint
                },
                &[],
            )
            .unwrap();
        let result = writer.advance_face_match(&running).unwrap().unwrap();
        batches += 1;
        if batches == 1 {
            assert_eq!(result.checkpoint.completed, 128);
            assert_eq!(
                reader.sface_candidate("p00001").unwrap().as_ref(),
                Some(&person)
            );
            println!(
                "première proposition lisible_ms={}",
                start.elapsed().as_millis()
            );
        }
    }
    let elapsed = start.elapsed();
    let peak = unsafe { rusqlite::ffi::sqlite3_memory_highwater(0) };
    let counts: (i64, i64, i64, i64) = reader
        .snapshot(|db| {
            db.query_row(
                "SELECT count(*),sum(face_id='p00001' AND abs(score-1)<0.000001),
          sum(abs(score+1)<0.000001),sum(face_id LIKE '%9' OR face_id IN ('same-photo','p00000'))
          FROM face_match_scores",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
        })
        .unwrap();
    assert_eq!(counts, (53999, 1, 53998, 0));
    assert_eq!(batches, 422);
    println!("blocs={batches} scores={} fin_ms={} sqlite_base_octets={baseline} sqlite_pic_octets={peak}",
        counts.0,elapsed.as_millis());
}

#[test]
#[ignore = "20 000 visages synthetiques et 200 millions de comparaisons"]
fn unknown_groups_measure_twenty_thousand_faces() {
    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, mut reader) = open_test_catalog(&directory, &root);
    let ids: Vec<_> = (0..20_000).map(|i| format!("id{i:05}")).collect();
    let mut state = 42u32;
    let vectors: Vec<[f32; 128]> = (0..4_000)
        .map(|_| {
            std::array::from_fn(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                ((state >> 24) as f32 - 127.5) / 128.0
            })
        })
        .collect();
    let faces: Vec<_> = ids
        .iter()
        .map(|id| (id.as_str(), id.as_str(), None))
        .collect();
    seed_group_faces(&mut writer, &faces, None);
    writer
        .write(|tx| {
            let mut insert = tx.prepare(
                "INSERT INTO face_embeddings(face_id,generation,vector) VALUES (?1,?2,?3)",
            )?;
            for (i, id) in ids.iter().enumerate() {
                let bytes: Vec<_> = vectors[i / 5]
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect();
                insert.execute((id, crate::SFACE_GENERATION, bytes))?;
            }
            Ok(())
        })
        .unwrap();
    // Isoler les octets WAL du regroupement et laisser les nouvelles trames s'ajouter.
    writer
        .0
        .pragma_update(None, "wal_autocheckpoint", 0)
        .unwrap();
    writer
        .0
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    let wal = directory.join("catalogue-synthetique.sqlite3-wal");
    assert_eq!(std::fs::metadata(&wal).unwrap().len(), 0);

    let start = std::time::Instant::now();
    let mut pass = reader.start_unknown_face_grouping().unwrap().unwrap();
    let (mut blocks, mut checkpoints, mut bytes) = (0, 0, 0usize);
    let groups = loop {
        blocks += 1;
        if pass.advance() {
            checkpoints += 1;
            let groups = writer.checkpoint_unknown_face_grouping(&pass).unwrap();
            bytes += reader
                .snapshot(|db| {
                    db.query_row(
                        "SELECT length(CAST(neighbors AS BLOB)) FROM unknown_group_progress",
                        [],
                        |r| r.get::<_, usize>(0),
                    )
                })
                .unwrap();
            if let Some(groups) = groups {
                bytes += reader.snapshot(|db| {
                    db.query_row("SELECT length(CAST(groups_json AS BLOB)) FROM unknown_face_group_result", [], |r| r.get::<_, usize>(0))
                }).unwrap();
                break groups;
            }
        }
    };
    let elapsed = start.elapsed().as_secs_f64();
    let wal_bytes = std::fs::metadata(wal).unwrap().len();
    println!("20 000 faces: {elapsed:.3}s, {blocks} blocks, {checkpoints} checkpoints, {bytes} JSON bytes persisted, {wal_bytes} WAL bytes");
    assert_eq!(blocks, 12_403);
    assert_eq!(checkpoints, 50);
    assert!(groups.iter().flatten().eq(&ids));
    assert_eq!(groups.len(), 4_000);
    assert!(groups.iter().all(|group| group.len() == 5));
}

#[test]
fn daily_archive_contains_committed_wal_data_and_validates_retries() {
    use crate::{BackupArchive, BackupDestination, BackupError, DailyBackup};
    const SETTINGS: &[u8] = br#"{"cache_mib":1024}"#;
    const DAY: u64 = 20_000 * 86_400;

    let directory = test_directory();
    let registry = RootRegistry::new(&[&directory], &[]).unwrap();
    let root = registry.writable_root(&directory).unwrap();
    let (mut writer, reader) = open_test_catalog(&directory, &root);
    writer
        .write(|transaction| add_photo(transaction, "p1"))
        .unwrap();
    let mut schedule = DailyBackup::default();
    let destination = |name| BackupDestination { root: &root, name };
    writer
        .write(|transaction| {
            transaction.execute(
                "UPDATE corrections SET value_json = json_quote('Provisoire') WHERE photo_id = 'p1'",
                [],
            )?;
            let result = schedule
                .save_if_due(DAY, &reader, SETTINGS, destination("day-one.pfb"))
                .unwrap()
                .unwrap();
            assert_eq!(result.catalog_schema, SCHEMA_VERSION);
            Ok(())
        })
        .unwrap();
    let path = directory.join("day-one.pfb");
    let saved = std::fs::read(&path).unwrap();
    let archive = BackupArchive::from_bytes(&saved).unwrap();
    assert_eq!(archive.settings, SETTINGS);
    let mut snapshot = Connection::open_in_memory().unwrap();
    snapshot
        .deserialize_read_exact(MAIN_DB, archive.catalog, archive.catalog.len(), true)
        .unwrap();
    let title: String = snapshot
        .query_row(
            "SELECT json_extract(value_json, '$') FROM corrections",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(title, "Titre");

    let mut restarted = DailyBackup::from_latest(&archive);
    assert!(restarted
        .save_if_due(DAY + 60, &reader, SETTINGS, destination("ignored.pfb"))
        .unwrap()
        .is_none());
    assert!(!directory.join("ignored.pfb").exists());
    assert!(matches!(
        restarted.save_if_due(DAY + 86_400, &reader, SETTINGS, destination("day-one.pfb")),
        Err(BackupError::UnsafeDestination)
    ));
    assert!(restarted
        .save_if_due(DAY + 86_400, &reader, SETTINGS, destination("day-two.pfb"))
        .unwrap()
        .is_some());
    assert_eq!(std::fs::read(path).unwrap(), saved);
    assert!(BackupArchive::from_bytes(&saved[..saved.len() - 1]).is_err());
    let mut corrupt = saved;
    *corrupt.last_mut().unwrap() ^= 1;
    assert!(BackupArchive::from_bytes(&corrupt).is_err());
    restarted
        .save_if_due(
            DAY + 172_800,
            &reader,
            SETTINGS,
            destination("day-three.pfb"),
        )
        .unwrap()
        .unwrap();
    let interrupted = directory.join("day-three.pfb");
    let bytes = std::fs::read(&interrupted).unwrap();
    std::fs::write(&interrupted, &bytes[..bytes.len() - 1]).unwrap();

    let mut discovered = DailyBackup::discover(&registry, &directory, 8 * 1024 * 1024).unwrap();
    assert!(discovered
        .save_if_due(DAY + 86_400, &reader, SETTINGS, destination("ignored.pfb"))
        .unwrap()
        .is_none());
    assert!(discovered
        .save_if_due(DAY + 172_800, &reader, SETTINGS, destination("retry.pfb"))
        .unwrap()
        .is_some());
    assert!(matches!(
        DailyBackup::discover(&registry, &directory, 0),
        Err(BackupError::Io(error)) if error.kind() == std::io::ErrorKind::FileTooLarge
    ));
    let unreserved = RootRegistry::new(&[], &[&directory]).unwrap();
    assert!(matches!(
        DailyBackup::discover(&unreserved, &directory, 8 * 1024 * 1024),
        Err(BackupError::Io(error)) if error.kind() == std::io::ErrorKind::PermissionDenied
    ));
}
