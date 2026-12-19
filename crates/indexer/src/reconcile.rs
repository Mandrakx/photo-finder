use crate::{fingerprint_original, metadata::ExtractedMetadata, SelectionEntry};
use photo_finder_catalog::indexing::{IndexedFile, IndexedUpdate, INDEX_BATCH_SIZE};
use photo_finder_catalog::{CatalogReader, CatalogWriter};
use source_access::{open_original, OriginalReader, RootRegistry, SourceRef};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

#[derive(Clone, Default, Debug, serde::Serialize)]
pub struct ScanReport {
    pub created: usize,
    pub modified: usize,
    pub moved: usize,
    pub unchanged: usize,
    pub issues: usize,
    pub discovered: usize,
    pub examined: usize,
    pub indexed_folders: usize,
    pub indexing: bool,
    pub interrupted: bool,
    /// Nombre des anciens emplacements absents après une passe complète et vérifiée.
    pub missing: Option<usize>,
}

struct Candidate {
    path: String,
    key: String,
    size: u64,
    modified: SystemTime,
    stamp: String,
    preliminary: Option<[u8; 32]>,
}

fn timestamp(modified: SystemTime) -> String {
    // All native FILETIME ticks, including pre-1970 dates, survive a round-trip.
    match modified.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(d) => d.as_nanos().to_string(),
        Err(e) => format!("-{}", e.duration().as_nanos()),
    }
}

fn db_error(_: impl std::error::Error) -> io::Error {
    io::Error::other("La réconciliation n’a pas pu être validée dans le catalogue.")
}

fn changed() -> io::Error {
    io::Error::other("La révision inventoriée a changé.")
}

/// Réconcilie une source locale inscrite. Chaque rappel de progression suit un commit
/// durable. Un retour false arrête la passe. Une extraction interrompue annule son lot.
/// Le prochain appel reprend en ignorant les révisions déjà publiées.
pub fn reconcile_source(
    registry: &RootRegistry,
    source_id: &str,
    root: &Path,
    reader: &mut CatalogReader,
    writer: &mut CatalogWriter,
    extract: impl FnMut(&SourceRef, u64, SystemTime) -> io::Result<ExtractedMetadata>,
    on_commit: impl FnMut(&ScanReport) -> bool,
) -> io::Result<ScanReport> {
    reconcile_scoped_source(
        registry,
        source_id,
        root,
        reader,
        writer,
        None,
        extract,
        on_commit,
        |_| {},
    )
}

#[allow(clippy::too_many_arguments)] // Même moteur de réconciliation pour une racine entière ou une sélection.
pub fn reconcile_scoped_source(
    registry: &RootRegistry,
    source_id: &str,
    root: &Path,
    reader: &mut CatalogReader,
    writer: &mut CatalogWriter,
    scope: Option<&crate::FolderScope>,
    mut extract: impl FnMut(&SourceRef, u64, SystemTime) -> io::Result<ExtractedMetadata>,
    mut on_commit: impl FnMut(&ScanReport) -> bool,
    mut observe: impl FnMut(&ScanReport),
) -> io::Result<ScanReport> {
    let root_text = root.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    // Pin the registered directory and its parents until the last batch commits.
    let _root_guard = registry.inventory(root)?;
    let previous = reader
        .indexed_files(source_id, root_text)
        .map_err(db_error)?;
    let previous: Vec<_> = previous
        .into_iter()
        .filter(|file| {
            scope.is_none_or(|scope| scope.includes_file(Path::new(&file.file.relative_path)))
        })
        .collect();
    let by_path: HashMap<_, _> = previous
        .iter()
        .map(|f| (f.file.location_key.as_str(), f))
        .collect();
    let mut report = ScanReport::default();
    let (mut inventory, collisions) = scan_paths(registry, root, scope, &mut report, &mut observe)?;
    report.indexing = true;
    observe(&report);
    let missing: Vec<_> = previous
        .iter()
        .filter(|old| !inventory.contains_key(&old.file.location_key))
        .collect();
    let missing_sizes: HashSet<_> = missing.iter().map(|old| old.size as u64).collect();
    let mut old_by_hash: HashMap<_, Vec<&IndexedFile>> = HashMap::new();
    for old in &previous {
        if let Some(hash) = old.digest {
            old_by_hash.entry(hash).or_default().push(old);
        }
    }
    let unknown_sizes: HashSet<_> = missing
        .iter()
        .filter(|old| old.digest.is_none())
        .map(|old| old.size as u64)
        .collect();
    let mut incoming = HashMap::new();
    let mut unreadable_sizes = HashSet::new();
    for item in inventory.values_mut() {
        let same_revision = by_path.get(item.key.as_str()).is_some_and(|old| {
            old.size == item.size as i64
                && old.modified_stamp.as_ref() == Some(&item.stamp)
                && old.digest.is_some()
        });
        if missing_sizes.contains(&item.size) && !same_revision {
            let source = SourceRef::from_path(root.join(&item.path))?;
            match fingerprint_original(&source, item.size, item.modified) {
                Ok(hash) => {
                    item.preliminary = Some(hash.blake3);
                    *incoming.entry(hash.blake3).or_insert(0usize) += 1;
                }
                Err(_) => {
                    report.issues += 1;
                    unreadable_sizes.insert(item.size);
                }
            }
        }
    }
    let mut missing_keys: HashSet<_> = missing
        .iter()
        .map(|f| f.file.location_key.as_str())
        .collect();
    let mut pending = Vec::new();
    let mut indexed_folders = HashSet::new();
    for item in inventory.into_values() {
        observe(&report);
        report.examined += 1;
        if collisions.contains(&item.key) {
            continue;
        }
        let existing = by_path.get(item.key.as_str()).copied();
        if existing.is_some_and(|old| {
            old.file.relative_path == item.path
                && old.size == item.size as i64
                && old.modified_stamp.as_ref() == Some(&item.stamp)
                && old.digest.is_some()
        }) {
            report.unchanged += 1;
            indexed_folders.insert(folder_key(&item.key).to_owned());
            report.indexed_folders = indexed_folders.len();
            continue;
        }
        let mut previous = existing;
        if existing.is_none() && missing_sizes.contains(&item.size) {
            let Some(hash) = item.preliminary else {
                continue;
            };
            let candidates = old_by_hash
                .get(&hash)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if let [only] = candidates {
                if missing_keys.contains(only.file.location_key.as_str())
                    && incoming[&hash] == 1
                    && !unknown_sizes.contains(&item.size)
                {
                    if unreadable_sizes.contains(&item.size) {
                        continue;
                    }
                    let old_ref = SourceRef::from_path(root.join(&only.file.relative_path))?;
                    if !matches!(open_original(&old_ref),Err(e) if e.kind()==io::ErrorKind::NotFound)
                    {
                        report.issues += 1;
                        continue;
                    }
                    previous = Some(*only);
                }
            }
        }
        match prepare(root, item, previous, &mut extract) {
            Ok(prepared) => {
                if let Some(old) = previous {
                    missing_keys.remove(old.file.location_key.as_str());
                }
                pending.push(prepared);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                report.interrupted = true;
                return Ok(report);
            }
            Err(_) => {
                report.issues += 1;
                continue;
            }
        }
        if pending.len() == INDEX_BATCH_SIZE {
            flush(
                writer,
                source_id,
                root_text,
                &mut pending,
                &mut report,
                &mut indexed_folders,
            )?;
            observe(&report);
            if !on_commit(&report) {
                report.interrupted = true;
                return Ok(report);
            }
        }
    }
    if !pending.is_empty() {
        flush(
            writer,
            source_id,
            root_text,
            &mut pending,
            &mut report,
            &mut indexed_folders,
        )?;
        if !on_commit(&report) {
            report.interrupted = true;
            return Ok(report);
        }
    }
    if report.issues == 0 {
        let mut count = 0;
        for key in missing_keys {
            let path = root.join(&by_path[key].file.relative_path);
            let check = SourceRef::from_path(path).and_then(|source| open_original(&source));
            match check {
                Err(e) if e.kind() == io::ErrorKind::NotFound => count += 1,
                Ok(_) => (),
                Err(_) => {
                    report.issues += 1;
                    break;
                }
            }
        }
        if report.issues == 0 {
            report.missing = Some(count);
        }
    }
    observe(&report);
    Ok(report)
}

fn folder_key(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(parent, _)| parent)
}

fn scan_paths(
    registry: &RootRegistry,
    root: &Path,
    scope: Option<&crate::FolderScope>,
    report: &mut ScanReport,
    observe: &mut impl FnMut(&ScanReport),
) -> io::Result<(BTreeMap<String, Candidate>, HashSet<String>)> {
    let mut inventory = BTreeMap::new();
    let mut collisions = HashSet::new();
    let selection = crate::selection::scoped_photos(
        registry,
        root,
        |path| scope.is_some_and(|s| !s.includes_file(path) && !s.visits(path)),
        |folder| scope.is_none_or(|s| s.visits(folder)),
    )?;
    for entry in selection {
        let SelectionEntry::Photo {
            relative_path,
            byte_size,
            modified,
            ..
        } = entry
        else {
            report.issues += 1;
            continue;
        };
        if scope.is_some_and(|s| !s.includes_file(&relative_path)) {
            continue;
        }
        let path = relative_path
            .to_str()
            .ok_or(io::ErrorKind::InvalidData)?
            .replace('\\', "/");
        let key = path.to_uppercase();
        let item = Candidate {
            path,
            key: key.clone(),
            size: byte_size,
            modified,
            stamp: timestamp(modified),
            preliminary: None,
        };
        if inventory.insert(key.clone(), item).is_some() {
            report.issues += 1;
            collisions.insert(key);
        }
        report.discovered = inventory.len();
        observe(report);
    }
    Ok((inventory, collisions))
}

struct Prepared<'a> {
    update: IndexedUpdate<'a>,
    // FILE_SHARE_READ on this handle excludes writes and renames until commit.
    _guard: OriginalReader,
}

fn prepare<'a>(
    root: &Path,
    item: Candidate,
    previous: Option<&'a IndexedFile>,
    extract: &mut impl FnMut(&SourceRef, u64, SystemTime) -> io::Result<ExtractedMetadata>,
) -> io::Result<Prepared<'a>> {
    let source = SourceRef::from_path(root.join(&item.path))?;
    let (mut original, meta) = open_original(&source)?;
    if meta.len() != item.size || meta.modified()? != item.modified {
        return Err(changed());
    }
    let mut hasher = blake3::Hasher::new();
    if io::copy(&mut (&mut original).take(item.size), &mut hasher)? != item.size {
        return Err(changed());
    }
    let digest = *hasher.finalize().as_bytes();
    if item.preliminary.is_some_and(|expected| expected != digest) {
        return Err(changed());
    }
    let metadata = extract(&source, item.size, item.modified)?;
    let captured_at = metadata
        .date
        .as_ref()
        .map(|d| format!("{}{}", d.local, d.offset.as_deref().unwrap_or("")));
    let position = metadata.gps.as_ref().and_then(|gps| gps.decimal_degrees);
    let mut json = serde_json::to_value(metadata)?;
    json["index_modified"] = item.stamp.into();
    Ok(Prepared {
        update: IndexedUpdate {
            previous: previous.map(|f| &f.file),
            path: item.path,
            key: item.key,
            digest,
            size: i64::try_from(item.size).map_err(|_| changed())?,
            captured_at,
            position,
            extracted_json: json.to_string(),
        },
        _guard: original,
    })
}

fn flush(
    writer: &mut CatalogWriter,
    source_id: &str,
    root: &str,
    pending: &mut Vec<Prepared<'_>>,
    report: &mut ScanReport,
    indexed_folders: &mut HashSet<String>,
) -> io::Result<()> {
    let (mut updates, _guards): (Vec<_>, Vec<_>) =
        pending.drain(..).map(|p| (p.update, p._guard)).unzip();
    updates.retain(|item| {
        if let Some(old) = item.previous.filter(|old| old.location_key != item.key) {
            let check = SourceRef::from_path(Path::new(root).join(&old.relative_path))
                .and_then(|from| open_original(&from));
            if !matches!(check, Err(e) if e.kind() == io::ErrorKind::NotFound) {
                report.issues += 1;
                return false;
            }
        }
        true
    });
    if updates.is_empty() {
        return Ok(());
    }
    writer
        .publish_index_batch(source_id, root, &updates)
        .map_err(db_error)?;
    for item in updates {
        indexed_folders.insert(folder_key(&item.key).to_owned());
        match item.previous {
            None => report.created += 1,
            Some(old) if old.relative_path != item.path => report.moved += 1,
            Some(_) => report.modified += 1,
        }
    }
    report.indexed_folders = indexed_folders.len();
    Ok(())
}
