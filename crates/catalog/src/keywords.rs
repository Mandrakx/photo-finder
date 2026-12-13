use std::collections::BTreeSet;

use rusqlite::{params, Connection};

use crate::annotations::{advance_revision, check_revision};
use crate::{AnnotationEditError, CatalogReader, CatalogWriter};

#[derive(Clone, Copy)]
pub enum KeywordEdit<'a> {
    Add(&'a str),
    Remove(&'a str),
    ExcludeImported(&'a str),
    RestoreImported(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
pub struct PhotoKeywords {
    pub manual: Vec<String>,
    pub imported: Vec<String>,
    pub excluded_imported: Vec<String>,
    pub suggestions: Vec<String>,
}

impl PhotoKeywords {
    /// Valeurs confirmées pour la recherche, avec la graphie manuelle en priorité.
    pub fn effective(&self) -> Vec<&str> {
        let excluded: BTreeSet<_> = self
            .excluded_imported
            .iter()
            .map(|value| key(value))
            .collect();
        let mut seen = BTreeSet::new();
        self.manual
            .iter()
            .chain(
                self.imported
                    .iter()
                    .filter(|value| !excluded.contains(&key(value))),
            )
            .filter(|value| seen.insert(key(value)))
            .map(String::as_str)
            .collect()
    }
}

impl CatalogWriter {
    /// Modifie les libellés de la fiche et l’index FTS dans la même transaction.
    pub fn edit_photo_keyword(
        &mut self,
        photo_id: &str,
        expected_revision: i64,
        edit: KeywordEdit<'_>,
    ) -> Result<i64, AnnotationEditError> {
        let (field, input, insert) = match edit {
            KeywordEdit::Add(value) => ("keywords", value, true),
            KeywordEdit::Remove(value) => ("keywords", value, false),
            KeywordEdit::ExcludeImported(value) => ("keyword_exclusions", value, true),
            KeywordEdit::RestoreImported(value) => ("keyword_exclusions", value, false),
        };
        let label = normalize(input);
        if label.is_empty() || label.chars().any(char::is_control) {
            return Err(AnnotationEditError::InvalidKeyword);
        }
        let normalized = key(&label);
        self.write_checked(|catalog| {
            check_revision(catalog, photo_id, expected_revision)?;
            let mut labels = correction_labels(catalog, photo_id, field)?;
            let position = labels.iter().position(|label| key(label) == normalized);
            match (insert, position) {
                (true, None) => labels.push(label),
                (false, Some(index)) => {
                    labels.remove(index);
                }
                _ => return Ok(expected_revision),
            }
            if labels.is_empty() {
                catalog.execute(
                    "DELETE FROM main.corrections WHERE photo_id = ?1 AND field = ?2",
                    params![photo_id, field],
                )?;
            } else {
                let json = serde_json::to_string(&labels)
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
                catalog.execute(
                    "INSERT INTO main.corrections (correction_id, photo_id, field, value_json)
                     VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3)
                     ON CONFLICT (photo_id, field) DO UPDATE SET value_json = excluded.value_json",
                    params![photo_id, field, json],
                )?;
            }
            Ok(advance_revision(catalog, photo_id)?)
        })
    }
}

impl CatalogReader {
    /// Lit les trois provenances et les exclusions dans un même instantané.
    pub fn photo_keywords(&mut self, photo_id: &str) -> rusqlite::Result<Option<PhotoKeywords>> {
        self.snapshot(|catalog| {
            let exists: bool = catalog.query_row(
                "SELECT EXISTS(SELECT 1 FROM main.photos WHERE photo_id = ?1)",
                [photo_id],
                |row| row.get(0),
            )?;
            if !exists {
                return Ok(None);
            }
            let imported = read_labels(
                catalog,
                "SELECT item.value FROM main.files AS f JOIN main.file_metadata AS m
                    ON m.file_id = f.file_id AND m.file_revision = f.file_revision
                 JOIN json_each(m.extracted_json, '$.keywords') AS item
                 WHERE f.photo_id = ?1 AND item.type = 'text'
                   AND json_type(m.extracted_json, '$.keywords') IN ('text', 'array')
                 ORDER BY f.file_id, item.key",
                [photo_id],
            )?;
            let suggestions = read_labels(
                catalog,
                "SELECT item.value FROM main.analyses AS a
                 JOIN json_each(a.payload_json, '$.keywords') AS item
                 WHERE a.content_id IN (SELECT content_id FROM main.files WHERE photo_id = ?1)
                   AND item.type = 'text'
                   AND json_type(a.payload_json, '$.keywords') IN ('text', 'array')
                 ORDER BY a.analysis_id, item.key",
                [photo_id],
            )?;
            Ok(Some(PhotoKeywords {
                manual: correction_labels(catalog, photo_id, "keywords")?,
                imported,
                excluded_imported: correction_labels(catalog, photo_id, "keyword_exclusions")?,
                suggestions,
            }))
        })
    }
}

fn correction_labels(
    catalog: &Connection,
    photo_id: &str,
    field: &str,
) -> rusqlite::Result<Vec<String>> {
    read_labels(
        catalog,
        "SELECT item.value FROM main.corrections AS c JOIN json_each(c.value_json) AS item
         WHERE c.photo_id = ?1 AND c.field = ?2 AND item.type = 'text'
           AND json_type(c.value_json) IN ('text', 'array') ORDER BY item.key",
        params![photo_id, field],
    )
}

fn read_labels(
    catalog: &Connection,
    sql: &str,
    bindings: impl rusqlite::Params,
) -> rusqlite::Result<Vec<String>> {
    let mut statement = catalog.prepare(sql)?;
    let mut seen = BTreeSet::new();
    let rows = statement.query_map(bindings, |row| row.get::<_, String>(0))?;
    rows.filter_map(|value| match value.map(|value| normalize(&value)) {
        Ok(value) if !value.is_empty() && seen.insert(key(&value)) => Some(Ok(value)),
        Ok(_) => None,
        Err(error) => Some(Err(error)),
    })
    .collect()
}

fn normalize(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn key(value: &str) -> String {
    value.to_lowercase()
}
