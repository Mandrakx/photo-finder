use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use photo_finder::library::Library;
use photo_finder_indexer::{FolderScope, ScanReport};
use serde::{Deserialize, Serialize};
use source_access::{verify_catalog_root, RootRegistry};
use tauri::{Manager, WebviewWindow};

use crate::error::PublicError;
use crate::gallery::{availability, io_error, with_library};
use crate::source_selection::SourceSelection;

type Source = (String, PathBuf, Vec<u8>);

#[derive(Serialize)]
pub(crate) struct FolderRoot {
    id: String,
    label: String,
    indexed: usize,
}

#[derive(Serialize)]
struct ChildFolder {
    name: String,
    indexed: usize,
}

#[derive(Serialize)]
struct FolderPhoto {
    id: String,
    name: String,
    availability: &'static str,
}

#[derive(Serialize)]
pub(crate) struct FolderContents {
    folders: Vec<ChildFolder>,
    indexed: usize,
    accessible: bool,
    photos: Vec<FolderPhoto>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct FolderRule {
    path: Vec<String>,
    included: bool,
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_uppercase()
}

fn relative(parts: &[String]) -> io::Result<PathBuf> {
    let mut path = PathBuf::new();
    for part in parts {
        let mut components = Path::new(part).components();
        if !matches!(components.next(), Some(Component::Normal(name)) if name == std::ffi::OsStr::new(part))
            || components.next().is_some()
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        path.push(part);
    }
    Ok(path)
}

fn known_sources(library: &Library) -> io::Result<Vec<Source>> {
    library.reader()?.snapshot(|tx| {
        let mut stmt=tx.prepare("SELECT source_id,root_path,root_identity FROM main.sources JOIN main.local_source_identities USING(source_id) WHERE kind='local' ORDER BY root_path")?;
        let rows=stmt.query_map([], |row| Ok((row.get(0)?, PathBuf::from(row.get::<_,String>(1)?), row.get(2)?)))?;
        rows.collect()
    }).map_err(io::Error::other)
}

fn lookup(id: &str, known: &[Source], selected: &[Source]) -> io::Result<Source> {
    known
        .iter()
        .chain(selected)
        .find(|s| s.0 == id)
        .cloned()
        .ok_or_else(|| io::ErrorKind::NotFound.into())
}

#[derive(Serialize)]
pub(crate) struct FolderOverview {
    roots: Vec<FolderRoot>,
    files: usize,
    folders: usize,
    original_bytes: u64,
    catalog_bytes: Option<u64>,
}

#[tauri::command]
pub(crate) async fn folder_roots(window: WebviewWindow) -> Result<FolderOverview, PublicError> {
    let selected = window.state::<SourceSelection>().locations()?;
    with_library(window, move |library| {
        let known = known_sources(library).map_err(io_error)?;
        let mut roots = BTreeMap::new();
        for (id, path, _) in known.into_iter().chain(selected) {
            roots.entry(path_key(&path)).or_insert_with(|| FolderRoot {
                id,
                label: path.to_string_lossy().into_owned(),
                indexed: 0,
            });
        }
        let mut files = HashSet::new();
        let mut folders = HashSet::new();
        let mut original_bytes = 0u64;
        library
            .reader()
            .map_err(io_error)?
            .snapshot(|tx| {
                let mut statement = tx.prepare(
                    "SELECT s.root_path, f.relative_path, c.byte_size FROM main.files f
                 JOIN main.sources s USING(source_id) JOIN main.contents c USING(content_id)",
                )?;
                let mut rows = statement.query([])?;
                while let Some(row) = rows.next()? {
                    let root: String = row.get(0)?;
                    let relative: String = row.get(1)?;
                    let full = Path::new(&root).join(relative);
                    if !files.insert(path_key(&full)) {
                        continue;
                    }
                    original_bytes = original_bytes.saturating_add(row.get(2)?);
                    if let Some(parent) = full.parent() {
                        folders.insert(path_key(parent));
                        for ancestor in parent.ancestors() {
                            if let Some(root) = roots.get_mut(&path_key(ancestor)) {
                                root.indexed += 1;
                            }
                        }
                    }
                }
                Ok(())
            })
            .map_err(|error| io_error(io::Error::other(error)))?;
        let mut roots: Vec<_> = roots.into_values().collect();
        roots.sort_by_key(|root| root.indexed == 0);
        Ok(FolderOverview {
            roots,
            files: files.len(),
            folders: folders.len(),
            original_bytes,
            catalog_bytes: library.catalog_bytes().ok(),
        })
    })
    .await
}

fn folder_contents(
    library: &Library,
    source: Source,
    relative: &Path,
    after: &str,
) -> io::Result<FolderContents> {
    let (_, root, identity) = source;
    let absolute = root.join(relative);
    let list = || -> io::Result<Vec<String>> {
        let mut registry = RootRegistry::new(&[], &[]).map_err(io::Error::other)?;
        verify_catalog_root(&mut registry, &root, &identity)?.activate();
        registry.child_directories(&root, relative)
    };
    let live = list();
    let accessible = live.is_ok();
    let mut children: BTreeMap<_, _> = live
        .unwrap_or_default()
        .into_iter()
        .map(|name| (name.to_uppercase(), ChildFolder { name, indexed: 0 }))
        .collect();
    let prefix = format!("{}/", path_key(&absolute));
    let mut photo_ids = HashSet::new();
    let mut direct = Vec::new();
    let mut files = HashSet::new();
    library
        .reader()?
        .snapshot(|tx| {
            let mut stmt = tx.prepare(
                "SELECT f.photo_id,f.relative_path,s.root_path,i.root_identity
            FROM main.files f JOIN main.sources s USING(source_id)
            JOIN main.local_source_identities i USING(source_id)
            ORDER BY f.photo_id",
            )?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let id: String = row.get(0)?;
                let path: String = row.get(1)?;
                let root: String = row.get(2)?;
                let full = Path::new(&root).join(&path);
                let key = path_key(&full);
                if !key.starts_with(&prefix) || !files.insert(key) {
                    continue;
                }
                let name_parts: Vec<_> = full
                    .components()
                    .skip(absolute.components().count())
                    .collect();
                if name_parts.len() > 1 {
                    let name = name_parts[0].as_os_str().to_string_lossy();
                    children
                        .entry(name.to_uppercase())
                        .or_insert_with(|| ChildFolder {
                            name: name.into_owned(),
                            indexed: 0,
                        })
                        .indexed += 1;
                } else if let Some(name) = full.file_name().and_then(|name| name.to_str()) {
                    if id.as_str() > after && direct.len() < 61 && photo_ids.insert(id.clone()) {
                        direct.push((id, name.to_owned(), root, row.get(3)?, path));
                    }
                }
            }
            Ok(())
        })
        .map_err(io::Error::other)?;
    let next_cursor = if direct.len() > 60 {
        direct.pop();
        direct.last().map(|p| p.0.clone())
    } else {
        None
    };
    let photos = direct
        .into_iter()
        .map(|(id, name, root, identity, path)| FolderPhoto {
            id,
            name,
            availability: availability(Some((root, identity, path))),
        })
        .collect();
    Ok(FolderContents {
        folders: children.into_values().collect(),
        indexed: files.len(),
        accessible,
        photos,
        next_cursor,
    })
}

#[tauri::command]
pub(crate) async fn read_folder(
    window: WebviewWindow,
    id: String,
    path: Vec<String>,
    after: Option<String>,
) -> Result<FolderContents, PublicError> {
    let relative = relative(&path).map_err(io_error)?;
    let selected = window.state::<SourceSelection>().locations()?;
    with_library(window, move |library| {
        let known = known_sources(library).map_err(io_error)?;
        let source = lookup(&id, &known, &selected).map_err(io_error)?;
        folder_contents(library, source, &relative, after.as_deref().unwrap_or(""))
            .map_err(io_error)
    })
    .await
}

fn strip_dir(path: &Path, root: &Path) -> Option<PathBuf> {
    let mut path = path.components();
    for c in root.components() {
        if c.as_os_str().to_string_lossy().to_uppercase()
            != path.next()?.as_os_str().to_string_lossy().to_uppercase()
        {
            return None;
        }
    }
    Some(path.collect())
}

/// Les sources imbriquées existantes conservent leurs identifiants. Le parcours
/// de leur parent s'arrête à leur frontière, puis chacune traite sa part.
#[derive(Deserialize)]
pub(crate) struct FolderSelection {
    id: String,
    rules: Vec<FolderRule>,
}

#[derive(Clone, Serialize)]
pub(crate) struct IndexProgress {
    status: &'static str,
    source: Option<String>,
    sources_total: usize,
    sources_finished: usize,
    sources_failed: usize,
    last_error: Option<serde_json::Value>,
    elapsed_ms: u64,
    report: ScanReport,
}

struct IndexRun {
    start: Instant,
    progress: IndexProgress,
}

#[derive(Default, Clone)]
pub(crate) struct FolderIndexing(Arc<Mutex<Option<IndexRun>>>);

impl FolderIndexing {
    fn snapshot(&self) -> Option<IndexProgress> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|run| {
                let mut progress = run.progress.clone();
                if progress.status == "running" {
                    progress.elapsed_ms = run.start.elapsed().as_millis() as u64;
                }
                progress
            })
    }

    fn update(&self, change: impl FnOnce(&mut IndexProgress)) {
        if let Some(run) = self.0.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            run.progress.elapsed_ms = run.start.elapsed().as_millis() as u64;
            change(&mut run.progress);
        }
    }
}

#[tauri::command]
pub(crate) fn folder_index_progress(
    state: tauri::State<'_, FolderIndexing>,
) -> Option<IndexProgress> {
    state.snapshot()
}

fn merge_report(total: &mut ScanReport, report: &ScanReport) {
    total.created += report.created;
    total.modified += report.modified;
    total.moved += report.moved;
    total.unchanged += report.unchanged;
    total.issues += report.issues;
    total.discovered += report.discovered;
    total.examined += report.examined;
    total.indexed_folders += report.indexed_folders;
    total.interrupted |= report.interrupted;
    total.indexing = report.indexing;
}

#[tauri::command]
pub(crate) async fn index_folders(
    window: WebviewWindow,
    selections: Vec<FolderSelection>,
) -> Result<IndexProgress, PublicError> {
    if selections.is_empty() {
        return Err(io_error(io::ErrorKind::InvalidInput.into()));
    }
    let selected = window.state::<SourceSelection>().locations()?;
    let state = window.state::<FolderIndexing>().inner().clone();
    {
        let mut run = state.0.lock().unwrap_or_else(|e| e.into_inner());
        if run
            .as_ref()
            .is_some_and(|run| run.progress.status == "running")
        {
            return Err(PublicError::from_code("REVISION_CONFLICT"));
        }
        *run = Some(IndexRun {
            start: Instant::now(),
            progress: IndexProgress {
                status: "running",
                source: None,
                sources_total: selections.len(),
                sources_finished: 0,
                sources_failed: 0,
                last_error: None,
                elapsed_ms: 0,
                report: ScanReport::default(),
            },
        });
    }
    let live = state.clone();
    let result = with_library(window, move |library| {
        if let Err(cause) = photo_finder::worker::check_metadata_worker() {
            let error = PublicError::from_code("METADATA_WORKER_UNAVAILABLE");
            crate::diagnostics::record(&format!(
                "INDEX_PREFLIGHT_FAILED code={} correlation_id={} cause={cause} sources_total={} sources_finished=0 discovered=0 examined=0 issues=0",
                error.code(),
                error.correlation_id(),
                selections.len(),
            ));
            live.update(|p| p.last_error = serde_json::to_value(error).ok());
            return Ok(());
        }
        let mut total = ScanReport::default();
        for selection in selections {
            let mut observed = ScanReport::default();
            let result = (|| {
                let known = known_sources(library).map_err(io_error)?;
                let picked = lookup(&selection.id, &known, &selected).map_err(io_error)?;
                live.update(|p| {
                    p.source = Some(picked.1.to_string_lossy().into_owned());
                    p.report = total.clone();
                    p.report.indexing = false;
                });
                let rules = selection
                    .rules
                    .into_iter()
                    .map(|rule| Ok((relative(&rule.path)?, rule.included)))
                    .collect::<io::Result<Vec<_>>>()
                    .map_err(io_error)?;
                let completed = total.clone();
                let mut last_update = Instant::now();
                index_root(library, &known, &picked, &rules, |current| {
                    observed = current.clone();
                    if last_update.elapsed() >= Duration::from_millis(200) {
                        live.update(|p| {
                            p.report = completed.clone();
                            merge_report(&mut p.report, current);
                        });
                        last_update = Instant::now();
                    }
                })
            })();
            live.update(|p| {
                match result {
                    Ok(report) => merge_report(&mut total, &report),
                    Err(error) => {
                        merge_report(&mut total, &observed);
                        crate::diagnostics::record(&format!(
                            "INDEX_SOURCE_FAILED code={} correlation_id={}",
                            error.code(),
                            error.correlation_id(),
                        ));
                        p.sources_failed += 1;
                        p.last_error = serde_json::to_value(error).ok();
                    }
                }
                p.sources_finished += 1;
                p.report = total.clone();
            });
        }
        crate::diagnostics::record(&format!(
            "INDEX_SCAN_FINISHED discovered={} examined={} issues={} created={} modified={} moved={} unchanged={} interrupted={}",
            total.discovered, total.examined, total.issues, total.created, total.modified,
            total.moved, total.unchanged, total.interrupted,
        ));
        Ok(())
    })
    .await;
    state.update(|p| {
        p.status = if result.is_err()
            || p.last_error.is_some()
            || p.report.issues != 0
            || p.report.interrupted
        {
            "error"
        } else {
            "done"
        };
    });
    result?;
    state
        .snapshot()
        .ok_or_else(|| PublicError::from_code("INTERNAL_ERROR"))
}

fn source_scopes<'a>(
    known: &'a [Source],
    picked: &'a Source,
    rules: &[(PathBuf, bool)],
) -> io::Result<Vec<(&'a Source, FolderScope)>> {
    let base = &picked.1;
    let scopes = rules
        .iter()
        .map(|(path, yes)| (path.to_string_lossy().into_owned(), *yes));
    let requested = FolderScope::new(scopes)?;
    if !requested.visits(Path::new("")) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let owner = known
        .iter()
        .filter(|s| strip_dir(base, &s.1).is_some())
        .max_by_key(|s| s.1.components().count())
        .unwrap_or(picked);
    let mut parts = vec![owner];
    parts.extend(
        known
            .iter()
            .filter(|s| s.0 != owner.0 && strip_dir(&s.1, base).is_some()),
    );
    let mut scopes = Vec::new();
    for &source in &parts {
        let root = &source.1;
        let from_base = strip_dir(root, base);
        let mut effective = BTreeMap::new();
        if let Some(folder) = &from_base {
            effective.insert(String::new(), requested.includes_folder(folder));
        }
        for (relative, included) in rules {
            if let Some(local) = strip_dir(&base.join(relative), root) {
                effective.insert(local.to_string_lossy().into_owned(), *included);
            }
        }
        // Remove overrides beneath any source owned by a different registry entry.
        for child in parts
            .iter()
            .filter_map(|other| strip_dir(&other.1, root))
            .filter(|folder| !folder.as_os_str().is_empty())
        {
            effective.retain(|path, _| strip_dir(Path::new(path), &child).is_none());
            effective.insert(child.to_string_lossy().into_owned(), false);
        }
        let scope = FolderScope::new(effective)?;
        if scope.visits(Path::new("")) {
            scopes.push((source, scope));
        }
    }
    Ok(scopes)
}

fn index_root(
    library: &Library,
    known: &[Source],
    picked: &Source,
    rules: &[(PathBuf, bool)],
    mut progress: impl FnMut(&ScanReport),
) -> Result<ScanReport, PublicError> {
    let mut total = ScanReport::default();
    for ((root_id, root, identity), scope) in
        source_scopes(known, picked, rules).map_err(io_error)?
    {
        let report = library
            .import_observed(root_id, root, identity, Some(&scope), |current| {
                let mut snapshot = total.clone();
                merge_report(&mut snapshot, current);
                progress(&snapshot);
            })
            .map_err(|error| {
                if !root.is_dir() {
                    internal_folder(error)
                } else {
                    io_error(error)
                }
            })?;
        merge_report(&mut total, &report);
        progress(&total);
        if report.interrupted {
            break;
        }
    }
    Ok(total)
}

#[derive(Clone, Copy, Default, Serialize)]
pub(crate) struct Coverage {
    files: usize,
    matched: usize,
    incomplete: bool,
}

fn record_coverage(result: &mut BTreeMap<String, Coverage>, folder: &Path, matched: Option<bool>) {
    for parent in folder.ancestors() {
        let row = result.entry(path_key(parent)).or_default();
        match matched {
            Some(matched) => {
                row.files += 1;
                row.matched += usize::from(matched);
            }
            None => row.incomplete = true,
        }
    }
}

#[tauri::command]
pub(crate) async fn folder_coverage(
    window: WebviewWindow,
    id: String,
) -> Result<BTreeMap<String, Coverage>, PublicError> {
    let selected = window.state::<SourceSelection>().locations()?;
    with_library(window, move |library| {
        let known = known_sources(library).map_err(io_error)?;
        let (_, root, identity) = lookup(&id, &known, &selected).map_err(io_error)?;
        let mut registry = RootRegistry::new(&[], &[]).map_err(internal_folder)?;
        verify_catalog_root(&mut registry, &root, &identity)
            .map_err(internal_folder)?
            .activate();

        let prefix = format!("{}/", path_key(&root));
        let indexed = library
            .reader()
            .map_err(io_error)?
            .snapshot(|tx| {
                let mut query = tx.prepare(
                    "SELECT s.root_path, f.relative_path, c.byte_size FROM main.files f
                 JOIN main.sources s USING(source_id) JOIN main.contents c USING(content_id)",
                )?;
                let mut rows = query.query([])?;
                let mut found = HashSet::new();
                while let Some(row) = rows.next()? {
                    let base: String = row.get(0)?;
                    let relative: String = row.get(1)?;
                    let key = path_key(&Path::new(&base).join(relative));
                    if key.starts_with(&prefix) {
                        found.insert((key, row.get::<_, u64>(2)?));
                    }
                }
                Ok(found)
            })
            .map_err(internal_folder)?;
        let mut result = BTreeMap::new();
        for entry in registry.inventory(&root).map_err(io_error)? {
            match entry {
                source_access::InventoryEntry::File {
                    relative_path,
                    byte_size,
                    ..
                } if photo_finder_indexer::PhotoFormat::from_path(&relative_path).is_some() => {
                    let matched =
                        indexed.contains(&(path_key(&root.join(&relative_path)), byte_size));
                    record_coverage(
                        &mut result,
                        relative_path.parent().unwrap_or(Path::new("")),
                        Some(matched),
                    );
                }
                source_access::InventoryEntry::Incomplete { relative_path, .. } => {
                    record_coverage(&mut result, &relative_path, None);
                }
                _ => {}
            }
        }
        Ok(result)
    })
    .await
}

fn internal_folder(_: impl std::fmt::Display) -> PublicError {
    PublicError::from_code("SOURCE_OFFLINE")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_source_scopes_cover_selected_folders_once() {
        let parent = PathBuf::from("Photos");
        let child = parent.join("Vacances/2025");
        let sources = [
            ("parent".to_owned(), parent.clone(), vec![1]),
            ("child".to_owned(), child.clone(), vec![2]),
        ];
        let rules = [
            (PathBuf::new(), true),
            (PathBuf::from("Vacances/2025/Prive"), false),
            (PathBuf::from("Vacances/2025/Prive/Partage"), true),
        ];
        let scopes = source_scopes(&sources, &sources[0], &rules).unwrap();
        assert_eq!(scopes.len(), 2);
        assert!(!scopes[0].1.visits(Path::new("Vacances/2025")));
        assert!(scopes[1].1.visits(Path::new("Prive")));

        for (folder, expected) in [
            (parent.clone(), &["parent"][..]),
            (parent.join("Vacances/Archives"), &["parent"][..]),
            (child.clone(), &["child"][..]),
            (child.join("Plage"), &["child"][..]),
            (child.join("Prive"), &[][..]),
            (child.join("Prive/Autre"), &[][..]),
            (child.join("Prive/Partage"), &["child"][..]),
        ] {
            let owners: Vec<_> = scopes
                .iter()
                .filter_map(|((id, root, _), scope)| {
                    let local = strip_dir(&folder, root)?;
                    scope.includes_folder(&local).then_some(id.as_str())
                })
                .collect();
            assert_eq!(owners, expected, "{}", folder.display());
        }
    }

    #[test]
    fn coverage_rolls_up_missing_photos_without_penalizing_indexed_siblings() {
        let mut result = BTreeMap::new();
        record_coverage(&mut result, Path::new("Album/Complet"), Some(true));
        record_coverage(&mut result, Path::new("Album/Absent"), Some(false));
        record_coverage(&mut result, Path::new("Autre/Inaccessible"), None);
        assert_eq!((result["ALBUM"].matched, result["ALBUM"].files), (1, 2));
        assert_eq!(
            (
                result["ALBUM/COMPLET"].matched,
                result["ALBUM/COMPLET"].files
            ),
            (1, 1)
        );
        assert!(result[""].incomplete);
        assert!(!result["ALBUM"].incomplete);
    }

    #[test]
    fn compares_catalog_and_disk_paths_with_accented_case() {
        let catalog = Path::new(r"D:\Albums\ÉTÉ");
        let parent = Path::new(r"d:\albums\été");
        let child = Path::new(r"D:\Albums\ÉTÉ\Plage\photo.jpg");
        assert_eq!(path_key(catalog), path_key(parent));
        assert!(path_key(child).starts_with(&format!("{}/", path_key(parent))));
        assert_eq!(
            strip_dir(child, parent),
            Some(PathBuf::from(r"Plage\photo.jpg"))
        );
        assert!(!path_key(Path::new(r"D:\Albums\Étés\photo.jpg"))
            .starts_with(&format!("{}/", path_key(parent))));
    }
}
