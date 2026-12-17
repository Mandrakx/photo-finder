//! SRC-002-C : un vecteur d'image (sortie de worker/semantic/encode_images.py) se publie
//! comme analyse « image_vector » par contenu et se relit à l'identique. Données synthétiques.

use std::fs;
use std::path::PathBuf;

use photo_finder_catalog::{
    migrate_snapshot, Analysis, CatalogChange, CatalogReader, CatalogWriter, FileLocation,
    SourceKind,
};
use rusqlite::{Connection, OpenFlags};

const KIND: &str = "image_vector";
const MODEL: &str = "synthetic-siglip2";

/// Vecteur synthétique de dimension 768, L2-normalisé en f32 comme le worker.
fn unit_vector(seed: f32) -> Vec<f32> {
    let raw: Vec<f32> = (0..768).map(|i| (i as f32 + seed).sin() + 1.5).collect();
    let norm = raw.iter().map(|x| x * x).sum::<f32>().sqrt();
    raw.iter().map(|x| x / norm).collect()
}

fn analysis(id: &str, content: &str, revision: &str, vector: &[f32], key: &str) -> Analysis {
    Analysis {
        analysis_id: id.into(),
        content_id: content.into(),
        kind: KIND.into(),
        model_id: MODEL.into(),
        model_version: revision.into(),
        payload_json: serde_json::json!({ "vector": vector, "key": key }).to_string(),
    }
}

fn decode(analysis: &Analysis) -> (Vec<f32>, String) {
    let payload: serde_json::Value = serde_json::from_str(&analysis.payload_json).unwrap();
    (
        serde_json::from_value(payload["vector"].clone()).unwrap(),
        payload["key"].as_str().unwrap().to_owned(),
    )
}

fn open(name: &str) -> (CatalogWriter, CatalogReader) {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("catalogue-synthetique.sqlite3");
    fs::write(&path, migrate_snapshot(None, None).unwrap()).unwrap();
    let writer = CatalogWriter::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
    )
    .unwrap();
    let reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    (writer, reader)
}

fn file(content: &str, revision: i64) -> FileLocation {
    FileLocation {
        file_id: "f1".into(),
        photo_id: "p1".into(),
        source_id: "s1".into(),
        content_id: content.into(),
        relative_path: "a.jpg".into(),
        location_key: "a.jpg".into(),
        revision,
    }
}

fn seed(writer: &mut CatalogWriter, original: &FileLocation) {
    writer
        .apply_changes(&[
            CatalogChange::AddSource {
                source_id: "s1",
                root_path: "D:/Source-fictive",
                kind: SourceKind::Local,
            },
            CatalogChange::AddContent {
                content_id: "c1",
                byte_size: 42,
                blake3: None,
            },
            CatalogChange::AddContent {
                content_id: "c2",
                byte_size: 43,
                blake3: None,
            },
            CatalogChange::AddPhoto { photo_id: "p1" },
            CatalogChange::AddFile(original),
        ])
        .unwrap();
}

fn publish(writer: &mut CatalogWriter, file: &FileLocation, analysis: &Analysis) -> bool {
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis { file, analysis }])
        .is_ok()
}

#[test]
fn image_vector_is_published_per_content_revision_and_read_back() {
    let (mut writer, mut reader) = open("image-vectors");
    let first_file = file("c1", 1);
    seed(&mut writer, &first_file);

    let vector = unit_vector(0.0);
    assert_eq!(vector.len(), 768);
    assert!((vector.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 1e-5);
    let first = analysis("v1", "c1", "rev-a", &vector, "key-1");
    assert!(publish(&mut writer, &first_file, &first));

    // Relecture à l'identique : mêmes flottants, clé d'invalidation, modèle et version.
    let read = reader
        .analysis_for_content("c1", KIND, MODEL, "rev-a")
        .unwrap()
        .unwrap();
    assert_eq!(read, first);
    let (read_vector, key) = decode(&read);
    assert_eq!(read_vector, vector);
    assert_eq!(key, "key-1");

    // Republication identique ou tardive d'un autre résultat : le premier est conservé.
    assert!(publish(&mut writer, &first_file, &first));
    let other = analysis("v1-retry", "c1", "rev-a", &unit_vector(1.0), "key-other");
    assert!(publish(&mut writer, &first_file, &other));
    assert_eq!(
        reader
            .analysis_for_content("c1", KIND, MODEL, "rev-a")
            .unwrap()
            .unwrap(),
        first
    );

    // Contenu changé : le fichier passe à c2, nouvelle entrée, l'ancienne reste intacte.
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: "f1",
            expected_revision: 1,
            new_revision: 2,
            content_id: "c2",
        }])
        .unwrap();
    let second_file = file("c2", 2);
    let new_vector = unit_vector(2.0);
    let second = analysis("v2", "c2", "rev-a", &new_vector, "key-2");
    assert!(publish(&mut writer, &second_file, &second));
    let read_new = reader
        .analysis_for_content("c2", KIND, MODEL, "rev-a")
        .unwrap()
        .unwrap();
    assert_eq!(decode(&read_new), (new_vector, "key-2".to_owned()));
    assert_eq!(
        reader
            .analysis_for_content("c1", KIND, MODEL, "rev-a")
            .unwrap()
            .unwrap(),
        first
    );

    // Résultat tardif calculé sur l'ancienne révision du fichier : refusé, rien n'est écrit.
    let late = analysis("v-late", "c1", "rev-b", &vector, "key-late");
    assert!(!publish(&mut writer, &first_file, &late));
    assert!(reader
        .analysis_for_content("c1", KIND, MODEL, "rev-b")
        .unwrap()
        .is_none());
}
