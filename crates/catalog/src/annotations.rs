use std::fmt;

use rusqlite::{params, Connection, OptionalExtension};

use crate::CatalogWriter;

#[derive(Clone, Copy, Default)]
pub enum TextEdit<'a> {
    #[default]
    Keep,
    /// Conserve une valeur manuelle, y compris une chaîne vide.
    Set(&'a str),
    /// Retire la correction afin que la vue puisse retrouver la valeur extraite.
    Reset,
}

#[derive(Default)]
pub struct TextEdits<'a> {
    pub title: TextEdit<'a>,
    pub description: TextEdit<'a>,
}

#[derive(Debug)]
pub enum AnnotationEditError {
    UnknownPhoto,
    InvalidKeyword,
    InvalidRating,
    InvalidDate,
    InvalidRegion,
    FileRevisionConflict,
    RevisionConflict { current: i64 },
    Sqlite(rusqlite::Error),
}

impl fmt::Display for AnnotationEditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::UnknownPhoto => "La fiche est introuvable.",
            Self::InvalidKeyword => "Le mot-clé est vide ou contient un caractère interdit.",
            Self::InvalidRating => "La note doit être comprise entre zéro et cinq.",
            Self::InvalidDate => "La date de prise de vue est invalide.",
            Self::InvalidRegion => "La note de zone ou ses dimensions sont invalides.",
            Self::FileRevisionConflict => "Rechargez l’aperçu avant de modifier ses zones.",
            Self::RevisionConflict { .. } => {
                "Rechargez la fiche avant de modifier ses annotations."
            }
            Self::Sqlite(_) => "La mise à jour des annotations a échoué.",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for AnnotationEditError {}

impl From<rusqlite::Error> for AnnotationEditError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl CatalogWriter {
    /// Applique les deux champs manuels au sein de la même transaction.
    /// Une édition sans changement conserve la révision actuelle.
    pub fn edit_photo_text(
        &mut self,
        photo_id: &str,
        expected_revision: i64,
        edits: TextEdits<'_>,
    ) -> Result<i64, AnnotationEditError> {
        self.write_checked(|catalog| {
            check_revision(catalog, photo_id, expected_revision)?;
            let changed = edit_field(catalog, photo_id, "title", edits.title)?
                + edit_field(catalog, photo_id, "description", edits.description)?;
            if changed == 0 {
                return Ok(expected_revision);
            }
            Ok(advance_revision(catalog, photo_id)?)
        })
    }
}

pub(crate) fn check_revision(
    catalog: &Connection,
    photo_id: &str,
    expected: i64,
) -> Result<(), AnnotationEditError> {
    let current = catalog
        .query_row(
            "SELECT annotation_revision FROM main.photos WHERE photo_id = ?1",
            [photo_id],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        .ok_or(AnnotationEditError::UnknownPhoto)?;
    if current != expected {
        return Err(AnnotationEditError::RevisionConflict { current });
    }
    Ok(())
}

pub(crate) fn advance_revision(catalog: &Connection, photo_id: &str) -> rusqlite::Result<i64> {
    catalog.query_row(
        "UPDATE main.photos SET annotation_revision = annotation_revision + 1
         WHERE photo_id = ?1 RETURNING annotation_revision",
        [photo_id],
        |row| row.get(0),
    )
}

pub(crate) fn edit_field(
    catalog: &Connection,
    photo_id: &str,
    field: &str,
    edit: TextEdit<'_>,
) -> rusqlite::Result<usize> {
    match edit {
        TextEdit::Keep => Ok(0),
        TextEdit::Set(value) => catalog.execute(
            "INSERT INTO main.corrections (correction_id, photo_id, field, value_json)
             VALUES (lower(hex(randomblob(16))), ?1, ?2, json_quote(?3))
             ON CONFLICT (photo_id, field) DO UPDATE SET value_json = excluded.value_json
             WHERE corrections.value_json <> excluded.value_json",
            params![photo_id, field, value],
        ),
        TextEdit::Reset => catalog.execute(
            "DELETE FROM main.corrections WHERE photo_id = ?1 AND field = ?2",
            params![photo_id, field],
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Write, num::NonZeroU16};

    use rusqlite::OpenFlags;
    use source_access::{create_output, RootRegistry};

    use super::*;
    use crate::{migrate_snapshot, test_support::test_directory, CatalogReader};

    #[test]
    fn text_edits_survive_reopen_and_preserve_imported_metadata() {
        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.writable_root(&directory).unwrap();
        let name = "annotations-synthetiques.sqlite3";
        let mut file = create_output(&root, name).unwrap();
        file.write_all(&migrate_snapshot(None, None).unwrap())
            .unwrap();
        file.sync_all().unwrap();
        drop(file);
        let path = directory.join(name);
        let mut writer = CatalogWriter::configure(
            Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
        )
        .unwrap();
        writer
            .write(|catalog| {
                catalog.execute_batch(
            "INSERT INTO main.sources VALUES ('s1', 'D:/Source-fictive-hors-ligne', 'local');
             INSERT INTO main.photos VALUES ('p1', 0);
             INSERT INTO main.contents VALUES ('c1', 42, NULL);
             INSERT INTO main.files VALUES ('f1', 'p1', 's1', 'c1', 'photo.jpg', 'PHOTO.JPG', 1);
             INSERT INTO main.file_metadata VALUES ('f1', 1, NULL, NULL, NULL,
                json_object('title', 'Titre importé', 'description', 'Description importée'));",
        )
            })
            .unwrap();

        let title = "Étang";
        let description = "Première ligne\nDeuxième ligne";
        let edit = || TextEdits {
            title: TextEdit::Set(title),
            description: TextEdit::Set(description),
        };
        assert_eq!(writer.edit_photo_text("p1", 0, edit()).unwrap(), 1);
        assert_eq!(writer.edit_photo_text("p1", 1, edit()).unwrap(), 1);
        assert!(matches!(
            writer.edit_photo_text(
                "p1",
                0,
                TextEdits {
                    title: TextEdit::Reset,
                    description: TextEdit::Reset,
                }
            ),
            Err(AnnotationEditError::RevisionConflict { current: 1 })
        ));
        drop(writer);

        let mut reader = CatalogReader::configure(
            Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
        )
        .unwrap();
        let details = reader.photo_details("p1").unwrap().unwrap();
        assert_eq!(details.photo.annotation_revision, 1);
        assert_eq!(
            details.corrections[0].value_json,
            r#""Première ligne\nDeuxième ligne""#
        );
        assert_eq!(details.corrections[1].value_json, r#""Étang""#);
        assert!(details.metadata[0].extracted_json.contains("Titre importé"));
        let size = NonZeroU16::new(1).unwrap();
        assert_eq!(reader.search_annotations("etang", size).unwrap().len(), 1);

        let mut writer = CatalogWriter::configure(
            Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
        )
        .unwrap();
        assert_eq!(
            writer
                .edit_photo_text(
                    "p1",
                    1,
                    TextEdits {
                        title: TextEdit::Reset,
                        description: TextEdit::Set(""),
                    }
                )
                .unwrap(),
            2
        );
        let reset = reader.photo_details("p1").unwrap().unwrap();
        assert_eq!(reset.corrections.len(), 1);
        assert_eq!(reset.corrections[0].value_json, r#""""#);
        assert_eq!(reset.metadata, details.metadata);
        assert!(reader.search_annotations("etang", size).unwrap().is_empty());
    }
}
