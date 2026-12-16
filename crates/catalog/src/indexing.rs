//! Accès transactionnel aux révisions observées par l’indexeur.
use crate::repository::{apply, read_file};
use crate::{CatalogChange, CatalogReader, CatalogWriter, FileLocation};
use rusqlite::{params, Connection, Result};

pub const INDEX_BATCH_SIZE: usize = 32;

pub struct IndexedFile {
    pub file: FileLocation,
    pub size: i64,
    pub modified_stamp: Option<String>,
    pub digest: Option<[u8; 32]>,
}

pub struct IndexedUpdate<'a> {
    pub previous: Option<&'a FileLocation>,
    pub path: String,
    pub key: String,
    pub digest: [u8; 32],
    pub size: i64,
    pub captured_at: Option<String>,
    pub position: Option<(f64, f64)>,
    pub extracted_json: String,
}

fn verify_source(connection: &Connection, id: &str, root: &str) -> Result<()> {
    connection.query_row(
        "SELECT 1 FROM sources WHERE source_id=?1 AND root_path=?2 AND kind='local'",
        params![id, root],
        |_| Ok(()),
    )
}

impl CatalogReader {
    /// Inclut les emplacements exclus pour préserver leur identité lors d'un déplacement.
    pub fn indexed_files(&mut self, source_id: &str, root: &str) -> Result<Vec<IndexedFile>> {
        self.snapshot(|tx| {
            verify_source(tx, source_id, root)?;
            let mut query = tx.prepare(
                "SELECT f.file_id,f.photo_id,f.source_id,f.content_id,f.relative_path,f.location_key,
                        f.file_revision,c.byte_size,c.blake3,
                        CASE WHEN json_type(m.extracted_json,'$.index_modified')='text'
                            THEN json_extract(m.extracted_json,'$.index_modified') END
                 FROM files f JOIN contents c USING(content_id)
                 LEFT JOIN file_metadata m USING(file_id,file_revision) WHERE f.source_id=?1")?;
            let rows = query.query_map([source_id], |r| Ok(IndexedFile {
                file: read_file(r)?, size:r.get(7)?, digest:r.get(8)?, modified_stamp:r.get(9)?,
            }))?.collect::<Result<Vec<_>>>()?;
            Ok(rows)
        })
    }
}

impl CatalogWriter {
    pub fn publish_index_batch(
        &mut self,
        source_id: &str,
        root: &str,
        updates: &[IndexedUpdate<'_>],
    ) -> Result<()> {
        if updates.len() > INDEX_BATCH_SIZE {
            return Err(rusqlite::Error::InvalidQuery);
        }
        self.write(|tx| {
            verify_source(tx, source_id, root)?;
            for item in updates {
                publish(tx, source_id, item)?;
            }
            Ok(())
        })
    }
}

fn publish(tx: &Connection, source_id: &str, row: &IndexedUpdate<'_>) -> Result<()> {
    tx.execute(
        "INSERT INTO contents(content_id,byte_size,blake3) VALUES(lower(hex(randomblob(16))),?1,?2)
                ON CONFLICT(blake3) DO NOTHING",
        params![row.size, row.digest],
    )?;
    let content_id: String = tx.query_row(
        "SELECT content_id FROM contents WHERE byte_size=?1 AND blake3=?2",
        params![row.size, row.digest],
        |r| r.get(0),
    )?;
    let (file_id, revision) = if let Some(old) = row.previous {
        if old.source_id != source_id {
            return Err(rusqlite::Error::InvalidQuery);
        }
        // Compare the entire previous location before replacing metadata or moving it.
        apply(
            tx,
            &CatalogChange::MoveFile {
                from: old,
                source_id,
                relative_path: &row.path,
                location_key: &row.key,
            },
        )?;
        let mut revision = old.revision;
        if old.content_id != content_id {
            revision = revision
                .checked_add(1)
                .ok_or(rusqlite::Error::InvalidQuery)?;
            apply(
                tx,
                &CatalogChange::ReviseFile {
                    file_id: &old.file_id,
                    expected_revision: old.revision,
                    new_revision: revision,
                    content_id: &content_id,
                },
            )?;
        }
        (old.file_id.clone(), revision)
    } else {
        let (file_id, photo_id): (String, String) = tx.query_row(
            "SELECT lower(hex(randomblob(16))),lower(hex(randomblob(16)))",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        apply(
            tx,
            &CatalogChange::AddPhoto {
                photo_id: &photo_id,
            },
        )?;
        apply(
            tx,
            &CatalogChange::AddFile(&FileLocation {
                file_id: file_id.clone(),
                photo_id,
                source_id: source_id.into(),
                content_id,
                relative_path: row.path.clone(),
                location_key: row.key.clone(),
                revision: 1,
            }),
        )?;
        (file_id, 1)
    };
    let (latitude, longitude) = row.position.unzip();
    tx.execute("INSERT INTO file_metadata(file_id,file_revision,captured_at,latitude,longitude,extracted_json)
        VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(file_id,file_revision) DO UPDATE SET
        captured_at=excluded.captured_at,latitude=excluded.latitude,longitude=excluded.longitude,
        extracted_json=excluded.extracted_json",
        params![file_id,revision,row.captured_at,latitude,longitude,row.extracted_json])?;
    Ok(())
}
