use std::num::NonZeroU16;

use rusqlite::{params_from_iter, Connection, OptionalExtension, Result, Row, ToSql};
use serde::Serialize;

use crate::{
    keywords::{correction_labels, imported_labels, normalize},
    repository::literal_fts_query,
    CatalogReader, FileLocation,
};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct GalleryPhoto {
    pub photo_id: String,
    pub name: String,
    pub model: Option<String>,
    pub keywords: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct GalleryPhotoDetails {
    #[serde(flatten)]
    pub photo: GalleryPhoto,
    pub annotation_revision: i64,
    pub personal_text: Option<String>,
    pub personal_keywords: Vec<String>,
    pub imported_keywords: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct GalleryPage {
    pub entries: Vec<GalleryPhoto>,
    pub next_after: Option<String>,
}

/// Référence interne au moteur, jamais sérialisée dans les réponses de galerie.
pub struct GalleryOriginal {
    pub root: String,
    pub root_identity: Vec<u8>,
    pub file: FileLocation,
    pub byte_size: u64,
    pub blake3: [u8; 32],
}

// Représentant stable pour une fiche ayant plusieurs fichiers. Aucun chemin absolu
// n'est lu par la requête ; les répertoires relatifs sont retirés avant sérialisation.
const CARD_SELECT: &str = "
    SELECT p.photo_id, p.relative_path,
        CASE WHEN json_type(m.extracted_json,'$.model')='text'
             THEN json_extract(m.extracted_json,'$.model') END,
        (SELECT json_group_array(label) FROM (
             SELECT k.label FROM main.gallery_keywords k WHERE k.photo_id=p.photo_id
             ORDER BY k.priority,k.file_id,k.ordinal
        ))
    FROM main.gallery_primary_file p
    LEFT JOIN main.file_metadata m ON m.file_id=p.file_id AND m.file_revision=p.file_revision";

impl CatalogReader {
    /// Pagination par identifiant, borne exclusive, dans un instantané par appel.
    /// La recherche textuelle et le filtre de libellé complet sont cumulatifs.
    pub fn search_gallery(
        &mut self,
        text: &str,
        exact_keyword: Option<&str>,
        after: Option<&str>,
        size: NonZeroU16,
    ) -> Result<GalleryPage> {
        self.search_gallery_with_people(text, exact_keyword, &[], after, size)
    }

    pub fn search_gallery_with_people(
        &mut self,
        text: &str,
        exact_keyword: Option<&str>,
        people: &[String],
        after: Option<&str>,
        size: NonZeroU16,
    ) -> Result<GalleryPage> {
        let query = literal_fts_query(text);
        let keyword = exact_keyword.map(normalize).filter(|s| !s.is_empty());
        let after = after.unwrap_or("");
        let limit = i64::from(size.get()) + 1;
        let mut sql = format!("{CARD_SELECT} WHERE p.photo_id > ?");
        let mut args: Vec<&dyn ToSql> = vec![&after];
        if !query.is_empty() {
            sql.push_str(
                " AND p.photo_id IN (
                SELECT d.photo_id FROM main.photo_annotation_fts
                JOIN main.photo_annotation_text d ON d.document_id=photo_annotation_fts.rowid
                WHERE photo_annotation_fts MATCH ?
            )",
            );
            args.push(&query);
        }
        if let Some(ref label) = keyword {
            sql.push_str(" AND p.photo_id IN (
                SELECT k.photo_id FROM main.gallery_keywords k WHERE k.label_key=catalog_keyword_key(?)
            )");
            args.push(label);
        }
        let people_json;
        if !people.is_empty() {
            people_json = serde_json::Value::from(people.to_vec()).to_string();
            sql.push_str(
                " AND p.photo_id IN (
                WITH wanted AS (SELECT DISTINCT value FROM json_each(?))
                SELECT r.photo_id FROM main.confirmed_face_people c
                JOIN wanted w ON w.value=c.person_id
                JOIN main.face_regions r USING(face_id)
                JOIN main.gallery_primary_file g USING(photo_id,file_id,file_revision)
                JOIN main.files f USING(file_id,content_id)
                GROUP BY r.photo_id
                HAVING count(DISTINCT c.person_id)=(SELECT count(*) FROM wanted)
            )",
            );
            args.push(&people_json);
        }
        sql.push_str(" ORDER BY p.photo_id LIMIT ?");
        args.push(&limit);
        self.snapshot(|tx| {
            let mut statement = tx.prepare_cached(&sql)?;
            let mut entries = statement
                .query_map(params_from_iter(args), read_card)?
                .collect::<Result<Vec<_>>>()?;
            let next_after = if entries.len() > usize::from(size.get()) {
                entries.pop();
                entries.last().map(|card| card.photo_id.clone())
            } else {
                None
            };
            Ok(GalleryPage {
                entries,
                next_after,
            })
        })
    }

    pub fn gallery_original(&mut self, photo_id: &str) -> Result<Option<GalleryOriginal>> {
        self.local_gallery_original("p.photo_id", photo_id)
    }

    /// Retrouve la cible d’un travail de fond si elle représente toujours la photo.
    pub fn gallery_original_by_file(&mut self, file_id: &str) -> Result<Option<GalleryOriginal>> {
        self.local_gallery_original("p.file_id", file_id)
    }

    fn local_gallery_original(
        &mut self,
        key: &'static str,
        id: &str,
    ) -> Result<Option<GalleryOriginal>> {
        self.snapshot(|tx| {
            tx.prepare_cached(&format!(
                "SELECT s.root_path,i.root_identity,c.byte_size,c.blake3,
                        f.file_id,f.photo_id,f.source_id,f.content_id,
                        f.relative_path,f.location_key,f.file_revision
                 FROM main.gallery_primary_file p
                 JOIN main.sources s USING(source_id)
                 JOIN main.local_source_identities i USING(source_id)
                 JOIN main.files f USING(file_id)
                 JOIN main.contents c USING(content_id)
                 WHERE {key}=?1 AND s.kind='local' AND c.blake3 IS NOT NULL",
            ))?
            .query_row([id], |row| {
                Ok(GalleryOriginal {
                    root: row.get(0)?,
                    root_identity: row.get(1)?,
                    byte_size: row.get(2)?,
                    blake3: row.get(3)?,
                    file: FileLocation {
                        file_id: row.get(4)?,
                        photo_id: row.get(5)?,
                        source_id: row.get(6)?,
                        content_id: row.get(7)?,
                        relative_path: row.get(8)?,
                        location_key: row.get(9)?,
                        revision: row.get(10)?,
                    },
                })
            })
            .optional()
        })
    }

    /// Emplacement local à vérifier côté moteur. Un ancien catalogue peut ne pas
    /// disposer de la preuve nécessaire pour ouvrir un original.
    pub fn gallery_location(
        &mut self,
        photo_id: &str,
    ) -> Result<Option<(String, Vec<u8>, String)>> {
        self.snapshot(|tx| {
            let mut query = tx.prepare_cached(
                "SELECT s.root_path, i.root_identity, p.relative_path
                FROM main.gallery_primary_file p
                JOIN main.sources s USING(source_id)
                JOIN main.local_source_identities i USING(source_id)
                WHERE p.photo_id=?1 AND s.kind='local'",
            )?;
            query
                .query_row([photo_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()
        })
    }

    pub fn gallery_photo(&mut self, photo_id: &str) -> Result<Option<GalleryPhoto>> {
        self.snapshot(|tx| gallery_photo(tx, photo_id))
    }

    pub fn gallery_photo_details(&mut self, photo_id: &str) -> Result<Option<GalleryPhotoDetails>> {
        self.snapshot(|tx| {
            let Some(photo) = gallery_photo(tx, photo_id)? else {
                return Ok(None);
            };
            let (annotation_revision, personal_text) = tx.query_row(
                "SELECT p.annotation_revision, json_extract(c.value_json, '$')
                 FROM main.photos p LEFT JOIN main.corrections c
                   ON c.photo_id=p.photo_id AND c.field='description'
                  AND json_type(c.value_json)='text'
                 WHERE p.photo_id=?1",
                [photo_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            Ok(Some(GalleryPhotoDetails {
                photo,
                annotation_revision,
                personal_text,
                personal_keywords: correction_labels(tx, photo_id, "keywords")?,
                imported_keywords: imported_labels(tx, photo_id)?,
            }))
        })
    }
}

fn gallery_photo(catalog: &Connection, photo_id: &str) -> Result<Option<GalleryPhoto>> {
    let mut statement = catalog.prepare_cached(&format!("{CARD_SELECT} WHERE p.photo_id=?1"))?;
    statement.query_row([photo_id], read_card).optional()
}

fn read_card(row: &Row<'_>) -> Result<GalleryPhoto> {
    let photo_id: String = row.get(0)?;
    let path: Option<String> = row.get(1)?;
    let name = path
        .as_deref()
        .and_then(|path| path.rsplit('/').next())
        .unwrap_or(&photo_id)
        .to_owned();
    let json: String = row.get(3)?;
    let labels: Vec<String> = serde_json::from_str(&json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(3, rusqlite::types::Type::Text, Box::new(error))
    })?;
    Ok(GalleryPhoto {
        name,
        photo_id,
        model: row.get(2)?,
        keywords: labels.iter().map(|s| normalize(s)).collect(),
    })
}
