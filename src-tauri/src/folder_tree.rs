use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::{Component, Path, PathBuf};

use photo_finder::library::Library;
use photo_finder_indexer::{FolderScope, ScanReport};
use serde::{Deserialize, Serialize};
use source_access::RootRegistry;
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

fn catalog_prefix(path: &Path) -> String {
    format!(
        "{}/",
        path.to_string_lossy()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_ascii_uppercase()
    )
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

#[tauri::command]
pub(crate) async fn folder_roots(window: WebviewWindow) -> Result<Vec<FolderRoot>, PublicError> {
    let selected = window.state::<SourceSelection>().locations()?;
    with_library(window, move |library| {
        let known=known_sources(library).map_err(io_error)?;
        let mut seen=HashSet::new();
        let roots:Vec<_>=known.into_iter().chain(selected).filter(|(_,path,_)|seen.insert(path_key(path))).collect();
        let mut reader=library.reader().map_err(io_error)?;
        reader.snapshot(|tx|{
            let mut statement=tx.prepare("SELECT count(DISTINCT upper(rtrim(replace(s.root_path,char(92),'/'),'/') || '/' || f.relative_path))
                FROM main.files f JOIN main.sources s USING(source_id)
                WHERE substr(upper(rtrim(replace(s.root_path,char(92),'/'),'/') || '/' || f.relative_path),1,length(?1))=?1")?;
            roots.into_iter().map(|(id,path,_)| {
                let indexed=statement.query_row([catalog_prefix(&path)],|row|row.get(0))?;
                Ok(FolderRoot{id,label:path.to_string_lossy().into_owned(),indexed})
            }).collect()
        }).map_err(|error|io_error(io::Error::other(error)))
    }).await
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
        let pin = registry
            .prepare_local_source(&root)
            .map_err(io::Error::other)?;
        if pin.catalog_key() != identity {
            return Err(io::ErrorKind::NotFound.into());
        }
        pin.activate();
        registry.child_directories(&root, relative)
    };
    let live = list();
    let accessible = live.is_ok();
    let mut children: BTreeMap<_, _> = live
        .unwrap_or_default()
        .into_iter()
        .map(|name| (name.to_uppercase(), ChildFolder { name, indexed: 0 }))
        .collect();
    let prefix = catalog_prefix(&absolute);
    let mut photo_ids = HashSet::new();
    let mut direct = Vec::new();
    let mut files = HashSet::new();
    library.reader()?.snapshot(|tx|{
        let mut stmt=tx.prepare("SELECT f.photo_id,f.relative_path,s.root_path,i.root_identity
            FROM main.files f JOIN main.sources s USING(source_id)
            JOIN main.local_source_identities i USING(source_id)
            WHERE substr(upper(rtrim(replace(s.root_path,char(92),'/'),'/') || '/' || f.relative_path),1,length(?1))=?1
            ORDER BY f.photo_id")?;
        let mut rows=stmt.query([&prefix])?;
        while let Some(row)=rows.next()? {
            let id:String=row.get(0)?;
            let path:String=row.get(1)?;
            let root:String=row.get(2)?;
            let full=Path::new(&root).join(&path);
            if !files.insert(path_key(&full)) {continue;}
            let name_parts:Vec<_>=full.components().skip(absolute.components().count()).collect();
            if name_parts.len()>1 {
                let name=name_parts[0].as_os_str().to_string_lossy();
                children.entry(name.to_uppercase()).or_insert_with(||ChildFolder{name:name.into_owned(),indexed:0}).indexed+=1;
            } else if let Some(name)=full.file_name().and_then(|name|name.to_str()) {
                if id.as_str()>after && direct.len()<61 && photo_ids.insert(id.clone()) {
                    direct.push((id,name.to_owned(),root,row.get(3)?,path));
                }
            }
        }
        Ok(())
    }).map_err(io::Error::other)?;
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
#[tauri::command]
pub(crate) async fn index_folders(
    window: WebviewWindow,
    id: String,
    rules: Vec<FolderRule>,
) -> Result<ScanReport, PublicError> {
    let rules = rules
        .into_iter()
        .map(|rule| Ok((relative(&rule.path)?, rule.included)))
        .collect::<io::Result<Vec<_>>>()
        .map_err(io_error)?;
    let selected = window.state::<SourceSelection>().locations()?;
    with_library(window, move |library| {
        let known = known_sources(library).map_err(io_error)?;
        let picked = lookup(&id, &known, &selected).map_err(io_error)?;
        let base = &picked.1;
        let scopes = rules
            .iter()
            .map(|(path, yes)| (path.to_string_lossy().into_owned(), *yes));
        let requested = FolderScope::new(scopes).map_err(io_error)?;
        if !requested.visits(Path::new("")) {
            return Err(io_error(io::ErrorKind::InvalidInput.into()));
        }
        let owner = known
            .iter()
            .filter(|s| strip_dir(base, &s.1).is_some())
            .max_by_key(|s| s.1.components().count())
            .unwrap_or(&picked);
        let mut parts = vec![owner];
        parts.extend(
            known
                .iter()
                .filter(|s| s.0 != owner.0 && strip_dir(&s.1, base).is_some()),
        );
        let mut total = ScanReport::default();
        for (root_id, root, identity) in &parts {
            let from_base = strip_dir(root, base);
            let mut effective = BTreeMap::new();
            if let Some(folder) = &from_base {
                effective.insert(String::new(), requested.includes_folder(folder));
            }
            for (relative, included) in &rules {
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
            let scope = FolderScope::new(effective).map_err(io_error)?;
            if !scope.visits(Path::new("")) {
                continue;
            }
            let report = library
                .import_scoped(root_id, root, identity, Some(&scope))
                .map_err(io_error)?;
            total.created += report.created;
            total.modified += report.modified;
            total.moved += report.moved;
            total.unchanged += report.unchanged;
            total.issues += report.issues;
            total.interrupted |= report.interrupted;
        }
        Ok(total)
    })
    .await
}
