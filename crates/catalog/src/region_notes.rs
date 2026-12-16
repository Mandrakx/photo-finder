use rusqlite::{params, Connection, OptionalExtension};

use crate::annotations::{advance_revision, check_revision, edit_field};
use crate::{AnnotationEditError, CatalogReader, CatalogWriter, TextEdit};

#[derive(Debug, PartialEq)]
pub struct RegionNote {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub note: String,
}

impl RegionNote {
    fn is_valid(&self) -> bool {
        self.x >= 0.0
            && self.y >= 0.0
            && self.width > 0.0
            && self.height > 0.0
            && self.x + self.width <= 1.0
            && self.y + self.height <= 1.0
            && !self.note.trim().is_empty()
            && !self.note.contains('\0')
    }
}

impl CatalogWriter {
    /// Remplace les notes du fichier dans le repère normalisé de son contenu orienté.
    pub fn edit_photo_regions(
        &mut self,
        photo_id: &str,
        expected_annotation_revision: i64,
        file_id: &str,
        expected_file_revision: i64,
        notes: &[RegionNote],
    ) -> Result<i64, AnnotationEditError> {
        if !notes.iter().all(RegionNote::is_valid) {
            return Err(AnnotationEditError::InvalidRegion);
        }
        self.write_checked(|catalog| {
            check_revision(catalog, photo_id, expected_annotation_revision)?;
            let content: String = catalog.query_row(
                "SELECT content_id FROM main.files WHERE file_id=?1 AND photo_id=?2 AND file_revision=?3",
                params![file_id, photo_id, expected_file_revision],
                |row| row.get(0),
            ).optional()?.ok_or(AnnotationEditError::FileRevisionConflict)?;
            if read_notes(catalog, file_id, &content)? == notes {
                return Ok(expected_annotation_revision);
            }
            catalog.execute(
                "DELETE FROM main.photo_region_notes WHERE file_id=?1 AND content_id=?2",
                params![file_id, content],
            )?;
            let mut insert = catalog.prepare(
                "INSERT INTO main.photo_region_notes
                 (file_id,content_id,ordinal,x,y,width,height,note) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            )?;
            for (ordinal, note) in notes.iter().enumerate() {
                insert.execute(params![file_id, content, ordinal, note.x, note.y, note.width, note.height, note.note])?;
            }
            Ok(advance_revision(catalog, photo_id)?)
        })
    }

    /// La date manuelle est un jour calendaire ISO. `None` révèle la valeur extraite.
    pub fn edit_capture_date(
        &mut self,
        photo_id: &str,
        expected_revision: i64,
        date: Option<&str>,
    ) -> Result<i64, AnnotationEditError> {
        self.write_checked(|catalog| {
            check_revision(catalog, photo_id, expected_revision)?;
            if let Some(date) = date {
                let valid = date.len() == 10
                    && !date.starts_with("0000")
                    && catalog.query_row("SELECT date(?1, '+0 days') IS ?1", [date], |row| {
                        row.get::<_, bool>(0)
                    })?;
                if !valid {
                    return Err(AnnotationEditError::InvalidDate);
                }
            }
            let edit = date.map_or(TextEdit::Reset, TextEdit::Set);
            if edit_field(catalog, photo_id, "captured_at", edit)? == 0 {
                return Ok(expected_revision);
            }
            Ok(advance_revision(catalog, photo_id)?)
        })
    }
}

impl CatalogReader {
    pub fn photo_regions(
        &mut self,
        photo_id: &str,
        file_id: &str,
    ) -> rusqlite::Result<Vec<RegionNote>> {
        self.snapshot(|catalog| {
            let content: Option<String> = catalog.query_row(
                "SELECT f.content_id FROM main.files AS f JOIN main.visible_photos AS p USING (photo_id)
                 WHERE f.file_id=?1 AND f.photo_id=?2",
                params![file_id, photo_id],
                |row| row.get(0),
            ).optional()?;
            match content {
                Some(content) => read_notes(catalog, file_id, &content),
                None => Ok(Vec::new()),
            }
        })
    }

    pub fn effective_capture_date(&mut self, photo_id: &str) -> rusqlite::Result<Option<String>> {
        self.snapshot(|catalog| catalog.query_row(
            "SELECT coalesce(
                (SELECT json_extract(c.value_json, '$') FROM main.corrections AS c
                 WHERE c.photo_id=p.photo_id AND c.field='captured_at'),
                (SELECT m.captured_at FROM main.files AS f
                 JOIN main.file_metadata AS m USING (file_id, file_revision)
                 WHERE f.photo_id=p.photo_id AND m.captured_at IS NOT NULL ORDER BY f.file_id LIMIT 1)
             ) FROM main.visible_photos AS p WHERE p.photo_id=?1",
            [photo_id],
            |row| row.get::<_, Option<String>>(0),
        ).optional().map(Option::flatten))
    }
}

fn read_notes(
    catalog: &Connection,
    file_id: &str,
    content: &str,
) -> rusqlite::Result<Vec<RegionNote>> {
    let mut statement = catalog.prepare(
        "SELECT x,y,width,height,note FROM main.photo_region_notes
         WHERE file_id=?1 AND content_id=?2 ORDER BY ordinal",
    )?;
    let rows = statement.query_map(params![file_id, content], |row| {
        Ok(RegionNote {
            x: row.get(0)?,
            y: row.get(1)?,
            width: row.get(2)?,
            height: row.get(3)?,
            note: row.get(4)?,
        })
    })?;
    rows.collect()
}
