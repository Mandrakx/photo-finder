use rusqlite::{params, Result};

use crate::{CatalogReader, CatalogWriter};

impl CatalogWriter {
    /// Retire la fiche des résultats en conservant ses références et ses annotations.
    pub fn exclude_photo(&mut self, photo_id: &str) -> Result<bool> {
        self.write(|transaction| {
            let inserted = transaction.execute(
                "INSERT INTO main.catalog_exclusions (photo_id) VALUES (?1)
                 ON CONFLICT (photo_id) DO NOTHING",
                [photo_id],
            )?;
            Ok(inserted == 1)
        })
    }

    /// Réintègre volontairement la fiche et ses associations existantes.
    pub fn restore_excluded_photo(&mut self, photo_id: &str) -> Result<bool> {
        self.write(|transaction| {
            let removed = transaction.execute(
                "DELETE FROM main.catalog_exclusions WHERE photo_id = ?1",
                [photo_id],
            )?;
            Ok(removed == 1)
        })
    }
}

impl CatalogReader {
    /// Permet à l’import de reconnaître une exclusion à partir de la clé de chemin normalisée.
    pub fn is_location_excluded(&mut self, source_id: &str, location_key: &str) -> Result<bool> {
        self.snapshot(|connection| {
            connection.query_row(
                "SELECT EXISTS (
                    SELECT 1 FROM main.files AS f JOIN main.catalog_exclusions AS e USING (photo_id)
                    WHERE f.source_id = ?1 AND f.location_key = ?2
                )",
                params![source_id, location_key],
                |row| row.get(0),
            )
        })
    }
}
