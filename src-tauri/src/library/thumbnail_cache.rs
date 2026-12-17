//! Cache autonome et régénérable. Aucune donnée binaire dans le catalogue principal.
use super::{denied, source_error, storage, Library};
use photo_finder_indexer::{decode::THUMBNAIL_EDGE, ExactFingerprint};
use rusqlite::{params, Connection, OptionalExtension, MAIN_DB};
use source_access::CatalogFiles;
use std::io;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};

const MIB: i64 = 1024 * 1024;
const CACHE_ID: i32 = 0x50465431;
const RENDER: &[u8] = b"oriented-jpeg-82/v1";

#[derive(serde::Serialize, Debug)]
pub struct CacheStats {
    pub write_failed: bool,
    pub entries: i64,
    pub used_bytes: i64,
    pub limit_mib: i64,
}

pub(super) type Cache = OnceLock<io::Result<Mutex<Connection>>>;

fn key(fp: &ExactFingerprint) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(RENDER);
    hash.update(&THUMBNAIL_EDGE.to_le_bytes());
    hash.update(&fp.byte_size.to_le_bytes());
    hash.update(&fp.blake3);
    *hash.finalize().as_bytes()
}

fn initial() -> rusqlite::Result<Vec<u8>> {
    let db = Connection::open_in_memory()?;
    db.pragma_update(None, "application_id", CACHE_ID)?;
    db.execute_batch(
        "
        PRAGMA auto_vacuum=FULL;
        CREATE TABLE settings(singleton INTEGER PRIMARY KEY CHECK(singleton=1),
          quota INTEGER NOT NULL CHECK(quota BETWEEN 1 AND 16384),
          used INTEGER NOT NULL CHECK(used>=0));
        INSERT INTO settings VALUES(1,1024,0);
        CREATE TABLE images(id INTEGER PRIMARY KEY, cache_key BLOB NOT NULL UNIQUE,
          jpeg BLOB NOT NULL, digest BLOB NOT NULL, touched INTEGER NOT NULL);
        CREATE INDEX by_age ON images(touched);
        CREATE TRIGGER inserted AFTER INSERT ON images BEGIN
          UPDATE settings SET used=used+length(NEW.jpeg);
        END;
        CREATE TRIGGER removed AFTER DELETE ON images BEGIN
          UPDATE settings SET used=used-length(OLD.jpeg);
        END;
    ",
    )?;
    let mut data = db.serialize(MAIN_DB)?.to_vec();
    data[18..20].copy_from_slice(&[2, 2]);
    Ok(data)
}

fn verify(db: &Connection) -> io::Result<()> {
    let id: i32 = db
        .pragma_query_value(None, "application_id", |r| r.get(0))
        .map_err(io::Error::other)?;
    if id != CACHE_ID {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

impl Library {
    /// Un seul remplissage spéculatif à la fois, uniquement sur le dossier importé.
    /// Les rendus demandés par la galerie passent en premier entre deux images.
    pub fn warm_thumbnails(self: &std::sync::Arc<Self>, root: std::path::PathBuf) {
        let library = std::sync::Arc::downgrade(self);
        let _ = std::thread::Builder::new()
            .name("thumbnails".into())
            .spawn(move || {
                let Some(lib) = library.upgrade() else {
                    return;
                };
                let Ok(_guard) = lib.prefetch.try_lock() else {
                    return;
                };
                let Some(root) = root.to_str() else {
                    return;
                };
                let _ = lib.warm_folder(root);
            });
    }

    fn warm_folder(&self, root: &str) -> io::Result<()> {
        let mut reader = self.reader()?;
        let mut after = String::new();
        loop {
            let ids = reader
                .snapshot(|tx| {
                    let mut stmt = tx.prepare_cached(
                        "SELECT p.photo_id FROM main.gallery_primary_file p
                    JOIN main.sources s USING(source_id) WHERE s.root_path=?1 AND p.photo_id>?2
                    ORDER BY p.photo_id LIMIT 32",
                    )?;
                    let rows = stmt.query_map([root, &after], |row| row.get::<_, String>(0))?;
                    rows.collect::<rusqlite::Result<Vec<_>>>()
                })
                .map_err(io::Error::other)?;
            if ids.is_empty() {
                return Ok(());
            }
            for id in ids {
                if self.cache_error.load(Ordering::Relaxed) {
                    return Ok(());
                }
                let db = self.cache_db()?;
                let room: bool = db
                    .query_row(
                        "SELECT used+1048576 <= quota*1048576 FROM settings",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(io::Error::other)?;
                drop(db);
                if !room {
                    return Ok(());
                }
                // Ne jamais réordonner les entrées LRU pour une lecture spéculative.
                let Some(location) = reader.gallery_original(&id).map_err(io::Error::other)? else {
                    after = id;
                    continue;
                };
                let fp = ExactFingerprint {
                    byte_size: location.byte_size,
                    blake3: location.blake3,
                };
                let exists: bool = self
                    .cache_db()?
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM images WHERE cache_key=?1)",
                        [key(&fp)],
                        |r| r.get(0),
                    )
                    .map_err(io::Error::other)?;
                if !exists {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                    let _ = self.thumbnail(&id);
                }
                after = id;
            }
        }
    }

    fn open_cache(&self) -> io::Result<Mutex<Connection>> {
        let directory = self.profile.join("thumbnails-v1");
        // Le profil est déjà épinglé par le catalogue. Le sous-dossier est
        // vérifié une seconde fois lors de la prise des handles exclusifs.
        let reserved = [self.profile.as_path(), self.worker_profiles.as_path()];
        let registry = self
            .reader()?
            .load_source_registry(&reserved)
            .map_err(source_error)?;
        registry
            .ensure_application_directory(&directory)
            .map_err(denied)?;
        let roots = [reserved[0], reserved[1], directory.as_path()];
        let restore = || {
            self.reader()?
                .load_source_registry(&roots)
                .map_err(source_error)
        };
        let (files, _) = CatalogFiles::bootstrap(
            restore()?,
            &directory,
            &initial().map_err(io::Error::other)?,
            |files| {
                let db = storage(files)?.open_reader().map_err(io::Error::other)?;
                verify(&db)?;
                restore()
            },
        )?;
        let db = storage(files)?.open_writer().map_err(io::Error::other)?;
        verify(&db)?;
        db.execute_batch("PRAGMA synchronous=NORMAL; PRAGMA wal_autocheckpoint=256; PRAGMA journal_size_limit=1048576;")
            .map_err(io::Error::other)?;
        Ok(Mutex::new(db))
    }

    fn cache_db(&self) -> io::Result<std::sync::MutexGuard<'_, Connection>> {
        self.cache
            .get_or_init(|| self.open_cache())
            .as_ref()
            .map_err(|e| io::Error::from(e.kind()))?
            .lock()
            .map_err(|_| io::Error::other("Cache indisponible"))
    }

    pub fn thumbnail_cache(&self, limit_mib: Option<u32>) -> io::Result<CacheStats> {
        if limit_mib.is_some_and(|v| !(1..=16384).contains(&v)) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut db = self.cache_db()?;
        if let Some(limit) = limit_mib {
            let tx = db.transaction().map_err(io::Error::other)?;
            tx.execute("UPDATE settings SET quota=?1", [limit])
                .map_err(io::Error::other)?;
            trim(&tx).map_err(io::Error::other)?;
            tx.commit().map_err(io::Error::other)?;
        }
        let mut current = stats(&db).map_err(io::Error::other)?;
        current.write_failed = self.cache_error.load(Ordering::Relaxed);
        Ok(current)
    }

    pub(super) fn cached_thumbnail(&self, fp: &ExactFingerprint) -> Option<Vec<u8>> {
        let db = self.cache_db().ok()?;
        let key = key(fp);
        let (jpeg, digest): (Vec<u8>, [u8; 32]) = db
            .query_row(
                "SELECT jpeg,digest FROM images WHERE cache_key=?1 AND length(jpeg)<=1048576",
                [key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .ok()??;
        if blake3::keyed_hash(&key, &jpeg).as_bytes() != &digest {
            return None;
        }
        // Un échec de mise à jour de la date ne rend pas les pixels illisibles.
        let _ = db.execute(
            "UPDATE images SET touched=(SELECT max(touched)+1 FROM images) WHERE cache_key=?1",
            [key],
        );
        Some(jpeg)
    }

    pub(super) fn store_thumbnail(&self, fp: &ExactFingerprint, jpeg: &[u8]) -> io::Result<()> {
        let mut db = self.cache_db()?;
        insert(&mut db, key(fp), jpeg).map_err(io::Error::other)
    }
}

fn stats(db: &Connection) -> rusqlite::Result<CacheStats> {
    db.query_row(
        "SELECT (SELECT count(*) FROM images),used,quota FROM settings",
        [],
        |row| {
            Ok(CacheStats {
                write_failed: false,
                entries: row.get(0)?,
                used_bytes: row.get(1)?,
                limit_mib: row.get(2)?,
            })
        },
    )
}

fn trim(db: &Connection) -> rusqlite::Result<()> {
    let (mut used, max): (i64, i64) = db.query_row("SELECT used,quota FROM settings", [], |r| {
        Ok((r.get(0)?, r.get::<_, i64>(1)? * MIB))
    })?;
    while used > max {
        let removed:i64=db.query_row("DELETE FROM images WHERE id=(SELECT id FROM images ORDER BY touched LIMIT 1) RETURNING length(jpeg)",[],|r|r.get(0))?;
        used -= removed;
    }
    Ok(())
}

fn insert(db: &mut Connection, key: [u8; 32], jpeg: &[u8]) -> rusqlite::Result<()> {
    if jpeg.is_empty() || jpeg.len() > MIB as usize {
        return Ok(());
    }
    let tx = db.transaction()?;
    tx.execute("DELETE FROM images WHERE cache_key=?1", [key])?;
    tx.execute(
        "INSERT INTO images(cache_key,jpeg,digest,touched) VALUES(?1,?2,?3,
        (SELECT coalesce(max(touched),0)+1 FROM images))",
        params![key, jpeg, blake3::keyed_hash(&key, jpeg).as_bytes()],
    )?;
    trim(&tx)?;
    tx.commit()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tests::Fixture;
    #[test]
    fn preloads_imported_images_and_skips_another_folder() {
        let f = Fixture::with_image(include_bytes!(
            "../../tests/fixtures/exiftool-qualification.jpg"
        ));
        let lib = Library::open(&f.profile).unwrap();
        lib.import_with(
            "one",
            &f.source,
            &f.identity,
            crate::library::tests::extract,
        )
        .unwrap();
        lib.warm_folder("another").unwrap();
        assert_eq!(lib.thumbnail_cache(None).unwrap().entries, 0);
        lib.warm_folder(f.source.to_str().unwrap()).unwrap();
        assert_eq!(lib.thumbnail_cache(None).unwrap().entries, 1);
    }
    fn fingerprint(i: u8) -> ExactFingerprint {
        ExactFingerprint {
            byte_size: 33,
            blake3: [i; 32],
        }
    }
    #[test]
    fn quota_persists_evicts_lru_and_repairs_corrupt_entries() {
        let f = Fixture::new();
        let lib = Library::open(&f.profile).unwrap();
        assert!(lib.thumbnail_cache(Some(0)).is_err());
        assert_eq!(lib.thumbnail_cache(Some(1)).unwrap().used_bytes, 0);
        let data = vec![42; 410_000];
        for i in [1, 2] {
            lib.store_thumbnail(&fingerprint(i), &data).unwrap();
        }
        assert_eq!(lib.cached_thumbnail(&fingerprint(1)).unwrap(), data);
        lib.store_thumbnail(&fingerprint(3), &data).unwrap();
        assert!(lib.cached_thumbnail(&fingerprint(2)).is_none());
        let stats = lib.thumbnail_cache(None).unwrap();
        assert_eq!((stats.entries, stats.used_bytes), (2, 820_000));
        drop(lib);
        let lib = Library::open(&f.profile).unwrap();
        assert_eq!(lib.thumbnail_cache(None).unwrap().limit_mib, 1);
        assert_eq!(lib.cached_thumbnail(&fingerprint(1)).unwrap(), data);
        let fp = fingerprint(3);
        lib.cache_db()
            .unwrap()
            .execute(
                "UPDATE images SET jpeg=zeroblob(length(jpeg)) WHERE cache_key=?1",
                [key(&fp)],
            )
            .unwrap();
        assert!(lib.cached_thumbnail(&fp).is_none());
        lib.store_thumbnail(&fp, &data).unwrap();
        assert_eq!(lib.cached_thumbnail(&fp).unwrap(), data);
        assert_eq!(lib.thumbnail_cache(None).unwrap().entries, 2);
        lib.thumbnail_cache(Some(2)).unwrap();
        lib.store_thumbnail(&fingerprint(4), &data).unwrap();
        assert_eq!(lib.thumbnail_cache(None).unwrap().entries, 3);
        assert_eq!(lib.thumbnail_cache(Some(1)).unwrap().entries, 2);
        assert!(lib.cached_thumbnail(&fingerprint(1)).is_none());
        assert_eq!(lib.cached_thumbnail(&fingerprint(4)).unwrap(), data);
    }
}
