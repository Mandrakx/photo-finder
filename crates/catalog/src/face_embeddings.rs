use rusqlite::{functions::FunctionFlags, Connection, OptionalExtension, Result};

use crate::{CatalogReader, CatalogWriter};

// Une nouvelle génération est nécessaire si le détecteur, les poids ou l’alignement changent.
const GENERATION: &str = "yunet-2023mar/sface-2021dec/0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79/opencv-alignCrop-bgr-v1";
const THRESHOLD: f64 = 0.6926433019820208;
const MARGIN: f64 = 0.509485483506866;

pub(crate) fn register_cosine(db: &Connection) -> Result<()> {
    db.create_scalar_function(
        "sface_cosine",
        2,
        FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let left = ctx.get_raw(0).as_blob()?;
            let right = ctx.get_raw(1).as_blob()?;
            let values = |bytes: [u8; 4]| f64::from(f32::from_le_bytes(bytes));
            let (mut dot, mut left_norm, mut right_norm) = (0.0, 0.0, 0.0);
            for (a, b) in left.as_chunks::<4>().0.iter().zip(right.as_chunks::<4>().0) {
                let (a, b) = (values(*a), values(*b));
                dot += a * b;
                left_norm += a * a;
                right_norm += b * b;
            }
            Ok(dot / (left_norm * right_norm).sqrt())
        },
    )
}

impl CatalogWriter {
    /// Publie le résultat SFace d’une zone YuNet encore courante. Un rejeu garde le premier vecteur.
    pub fn store_sface_embedding(&mut self, face_id: &str, vector: &[f32; 128]) -> Result<()> {
        if vector.iter().any(|v| !v.is_finite()) || vector.iter().all(|v| *v == 0.0) {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let bytes: Vec<u8> = vector.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.write(|tx| {
            let current: String = tx.query_row(
                "SELECT face_id FROM current_face_regions WHERE face_id=?1
                 AND model_id='yunet' AND model_version='2023mar'",
                [face_id],
                |row| row.get(0),
            )?;
            tx.execute(
                "INSERT INTO face_embeddings VALUES (?1,?2,?3)
                 ON CONFLICT (face_id,generation) DO NOTHING",
                (&current, GENERATION, &bytes),
            )?;
            Ok(())
        })
    }
}

impl CatalogReader {
    /// Proposition expérimentale CK pour un cadre. Le catalogue ne confirme jamais ce résultat.
    pub fn sface_candidate(&mut self, face_id: &str) -> Result<Option<String>> {
        self.snapshot(|tx| {
            tx.query_row(
                include_str!("statements/sface_candidate.sql"),
                (face_id, GENERATION, THRESHOLD, MARGIN),
                |row| row.get(0),
            )
            .optional()
        })
    }
}
