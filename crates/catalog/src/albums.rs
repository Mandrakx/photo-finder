use std::num::NonZeroU16;

use rusqlite::{params, Result};

use crate::{repository::read_photo, CatalogReader, CatalogWriter, PhotoPage};

#[derive(Debug, PartialEq, Eq)]
pub struct Album {
    pub album_id: String,
    pub name: String,
}

impl CatalogWriter {
    /// Crée un album sous un identifiant unique fourni par l’appelant.
    pub fn create_album(&mut self, album_id: &str, name: &str) -> Result<()> {
        self.write(|transaction| {
            transaction.execute(
                "INSERT INTO main.albums (album_id, name) VALUES (?1, ?2)",
                params![album_id, name.trim()],
            )?;
            Ok(())
        })
    }

    /// Renvoie `false` si l’album n’existe plus.
    pub fn rename_album(&mut self, album_id: &str, name: &str) -> Result<bool> {
        self.write(|transaction| {
            let count = transaction.execute(
                "UPDATE main.albums SET name = ?2 WHERE album_id = ?1",
                params![album_id, name.trim()],
            )?;
            Ok(count != 0)
        })
    }

    /// Supprime l’album et ses associations dans le catalogue.
    pub fn remove_album(&mut self, album_id: &str) -> Result<bool> {
        self.write(|transaction| {
            let count =
                transaction.execute("DELETE FROM main.albums WHERE album_id = ?1", [album_id])?;
            Ok(count != 0)
        })
    }

    /// Renvoie `false` si la photo figure déjà dans l’album.
    pub fn add_album_photo(&mut self, album_id: &str, photo_id: &str) -> Result<bool> {
        self.write(|transaction| {
            let count = transaction.execute(
                "INSERT INTO main.album_photos (album_id, photo_id) VALUES (?1, ?2)
                 ON CONFLICT (album_id, photo_id) DO NOTHING",
                params![album_id, photo_id],
            )?;
            Ok(count != 0)
        })
    }

    /// Retire uniquement l’association demandée. Renvoie `false` si elle est absente.
    pub fn remove_album_photo(&mut self, album_id: &str, photo_id: &str) -> Result<bool> {
        self.write(|transaction| {
            let count = transaction.execute(
                "DELETE FROM main.album_photos WHERE album_id = ?1 AND photo_id = ?2",
                params![album_id, photo_id],
            )?;
            Ok(count != 0)
        })
    }
}

impl CatalogReader {
    pub fn list_albums(&mut self) -> Result<Vec<Album>> {
        self.snapshot(|connection| {
            let mut query = connection
                .prepare("SELECT album_id, name FROM main.albums ORDER BY name, album_id")?;
            let rows = query.query_map([], |row| {
                Ok(Album {
                    album_id: row.get(0)?,
                    name: row.get(1)?,
                })
            })?;
            rows.collect()
        })
    }

    /// Page des fiches de l’album par identifiant de photo, après la borne exclusive.
    pub fn album_photo_page(
        &mut self,
        album_id: &str,
        after: Option<&str>,
        size: NonZeroU16,
    ) -> Result<PhotoPage> {
        let size = usize::from(size.get());
        self.snapshot(|connection| {
            let mut query = connection.prepare(
                "SELECT p.photo_id, p.annotation_revision
                 FROM main.album_photos AS ap JOIN main.visible_photos AS p USING (photo_id)
                 WHERE ap.album_id = ?1 AND ap.photo_id > ?2
                 ORDER BY ap.photo_id LIMIT ?3",
            )?;
            let entries = query
                .query_map(params![album_id, after.unwrap_or(""), size + 1], read_photo)?
                .collect::<Result<Vec<_>>>()?;
            Ok(PhotoPage::from_fetched(entries, size))
        })
    }
}
