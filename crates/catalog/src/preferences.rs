use std::num::NonZeroU16;

use rusqlite::{params, Connection, OptionalExtension};

use crate::annotations::{advance_revision, check_revision};
use crate::repository::read_photo;
use crate::{AnnotationEditError, CatalogReader, CatalogWriter, PhotoPage};

#[derive(Clone, Copy, Default)]
pub enum RatingEdit {
    #[default]
    Keep,
    Set(u8),
    Reset,
}

#[derive(Default)]
pub struct PreferenceEdits {
    pub rating: RatingEdit,
    pub favorite: Option<bool>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PhotoPreferences {
    pub rating: Option<u8>,
    pub favorite: bool,
}

#[derive(Default)]
pub struct PreferenceFilter {
    pub minimum_rating: Option<u8>,
    pub favorites_only: bool,
}

impl PreferenceEdits {
    pub(crate) fn validate(&self) -> Result<(), AnnotationEditError> {
        if let RatingEdit::Set(value) = self.rating {
            validate_rating(Some(value))?;
        }
        Ok(())
    }
}

impl CatalogWriter {
    /// Édite les valeurs demandées et conserve les autres annotations.
    pub fn edit_photo_preferences(
        &mut self,
        photo_id: &str,
        expected_revision: i64,
        edits: PreferenceEdits,
    ) -> Result<i64, AnnotationEditError> {
        edits.validate()?;
        self.write_checked(|catalog| {
            check_revision(catalog, photo_id, expected_revision)?;
            let changed = apply_preferences(catalog, photo_id, &edits)?;
            if changed == 0 {
                return Ok(expected_revision);
            }
            Ok(advance_revision(catalog, photo_id)?)
        })
    }
}

pub(crate) fn apply_preferences(
    catalog: &Connection,
    photo_id: &str,
    edits: &PreferenceEdits,
) -> Result<usize, AnnotationEditError> {
    let rating = match edits.rating {
        RatingEdit::Keep => None,
        RatingEdit::Set(value) => Some(Some(value.to_string())),
        RatingEdit::Reset => Some(None),
    };
    let favorite = edits.favorite.map(|value| value.then_some("true"));
    let changed = edit_preference(
        catalog,
        photo_id,
        "rating",
        rating.as_ref().map(Option::as_deref),
    )? + edit_preference(catalog, photo_id, "favorite", favorite)?;
    Ok(changed)
}

impl CatalogReader {
    pub fn photo_preferences(
        &mut self,
        photo_id: &str,
    ) -> rusqlite::Result<Option<PhotoPreferences>> {
        self.snapshot(|catalog| {
            catalog
                .query_row(
                    "SELECT CASE WHEN json_type(r.value_json) = 'integer'
                              AND json_extract(r.value_json, '$') BETWEEN 0 AND 5
                         THEN json_extract(r.value_json, '$') END,
                         coalesce(json_type(f.value_json) = 'true', false)
                 FROM main.photos AS p
                 LEFT JOIN main.corrections AS r ON r.photo_id = p.photo_id AND r.field = 'rating'
                 LEFT JOIN main.corrections AS f ON f.photo_id = p.photo_id AND f.field = 'favorite'
                 WHERE p.photo_id = ?1",
                    [photo_id],
                    |row| {
                        Ok(PhotoPreferences {
                            rating: row.get(0)?,
                            favorite: row.get(1)?,
                        })
                    },
                )
                .optional()
        })
    }

    /// Combine les filtres demandés et exclut les notes absentes d’un seuil numérique.
    pub fn photo_page_by_preference(
        &mut self,
        filter: PreferenceFilter,
        after: Option<&str>,
        size: NonZeroU16,
    ) -> Result<PhotoPage, AnnotationEditError> {
        validate_rating(filter.minimum_rating)?;
        let size = usize::from(size.get());
        Ok(self.snapshot(|catalog| {
            let mut statement = catalog.prepare(
                "SELECT p.photo_id, p.annotation_revision FROM main.visible_photos AS p
                 WHERE p.photo_id > ?1
                   AND (?2 IS NULL OR EXISTS(
                     SELECT 1 FROM main.corrections AS r
                     WHERE r.photo_id = p.photo_id AND r.field = 'rating'
                       AND json_type(r.value_json) = 'integer'
                       AND json_extract(r.value_json, '$') BETWEEN ?2 AND 5
                   ))
                   AND (NOT ?3 OR EXISTS(
                     SELECT 1 FROM main.corrections AS f
                     WHERE f.photo_id = p.photo_id AND f.field = 'favorite'
                       AND json_type(f.value_json) = 'true'
                   ))
                 ORDER BY p.photo_id LIMIT ?4",
            )?;
            let entries = statement
                .query_map(
                    params![
                        after.unwrap_or(""),
                        filter.minimum_rating,
                        filter.favorites_only,
                        size + 1
                    ],
                    read_photo,
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(PhotoPage::from_fetched(entries, size))
        })?)
    }
}

fn validate_rating(value: Option<u8>) -> Result<(), AnnotationEditError> {
    if value.is_some_and(|rating| rating > 5) {
        return Err(AnnotationEditError::InvalidRating);
    }
    Ok(())
}

fn edit_preference(
    catalog: &Connection,
    photo_id: &str,
    field: &str,
    edit: Option<Option<&str>>,
) -> rusqlite::Result<usize> {
    match edit {
        None => Ok(0),
        Some(None) => catalog.execute(
            "DELETE FROM main.corrections WHERE photo_id = ?1 AND field = ?2",
            params![photo_id, field],
        ),
        Some(Some(value)) => catalog.execute(
            "INSERT INTO main.corrections (correction_id, photo_id, field, value_json)
             VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3)
             ON CONFLICT (photo_id, field) DO UPDATE SET value_json = excluded.value_json
             WHERE corrections.value_json <> excluded.value_json",
            params![photo_id, field, value],
        ),
    }
}
