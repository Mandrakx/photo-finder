use std::ffi::c_void;
use std::path::{Path, PathBuf};

use serde::Serialize;
use source_access::RootRegistry;
use tauri::{Manager, State, WebviewWindow};
use uuid::Uuid;
use windows::core::w;
use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
    FOS_NOTESTFILECREATE, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};

use crate::error::PublicError;

use crate::import_preferences::{Folder, Preferences, Settings};

#[derive(Serialize)]
pub(crate) struct DisplayFolder {
    id: String,
    label: String,
}

pub(crate) type SourceSelection = Preferences;

impl Preferences {
    pub(crate) fn resolve(&self, id: &str) -> Result<(PathBuf, Vec<u8>), PublicError> {
        let id = Uuid::parse_str(id).map_err(|_| PublicError::from_code("INVALID_REQUEST"))?;
        self.read()?.folders.into_iter()
            .find(|folder| Uuid::parse_str(&folder.id).is_ok_and(|stored| stored == id))
            .map(|folder| (folder.path, folder.identity))
            .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))
    }

    pub(crate) fn locations(&self) -> Result<Vec<(String, PathBuf, Vec<u8>)>, PublicError> {
        Ok(self.read()?.folders.into_iter()
            .map(|folder| (folder.id, folder.path, folder.identity))
            .collect())
    }

    fn snapshot(&self) -> Result<Vec<DisplayFolder>, PublicError> {
        Ok(snapshot(&self.read()?))
    }
}

fn snapshot(settings: &Settings) -> Vec<DisplayFolder> {
    settings.folders.iter().map(Folder::display).collect()
}

pub(crate) fn add(selection: &Preferences, path: &Path) -> Result<Settings, PublicError> {
    selection.update(|settings, registry| {
        let registration = registry
            .prepare_local_source(path)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let identity = registration.catalog_key();
        if settings.folders.iter().any(|folder| folder.identity == identity) {
            return Ok(false);
        }
        registration.activate();
        settings.folders.push(Folder {
            id: Uuid::new_v4().to_string(),
            path: path.into(),
            identity,
        });
        Ok(true)
    })
}

impl Folder {
    fn display(&self) -> DisplayFolder {
        let label = self.path.file_name().unwrap_or(self.path.as_os_str());
        DisplayFolder {
            id: self.id.clone(),
            label: label.to_string_lossy().into_owned(),
        }
    }
}

fn internal_error() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

#[tauri::command]
pub(crate) fn selected_folders(
    selection: State<'_, Preferences>,
) -> Result<Vec<DisplayFolder>, PublicError> {
    selection.snapshot()
}

fn add_checked(
    selection: &Preferences,
    path: &Path,
    reserved: &[&Path],
) -> Result<Settings, PublicError> {
    let unsafe_destination = |_| PublicError::from_code("UNSAFE_DESTINATION");
    let mut registry = RootRegistry::new(reserved, &[]).map_err(unsafe_destination)?;
    let _registration = registry.prepare_local_source(path).map_err(unsafe_destination)?;
    add(selection, path)
}

#[tauri::command]
pub(crate) async fn choose_folder(
    window: WebviewWindow,
) -> Result<Vec<DisplayFolder>, PublicError> {
    let handle = window.hwnd().map_err(|_| internal_error())?.0 as isize;
    let choice = tauri::async_runtime::spawn_blocking(move || pick_folder(handle))
        .await
        .map_err(|_| internal_error())?
        .map_err(|_| internal_error())?;
    let selection = window.state::<SourceSelection>();
    if let Some(path) = choice {
        let application_root = window.path().app_local_data_dir().map_err(|_| internal_error())?;
        let packages = photo_finder::library::worker_profile_parent()
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        return add_checked(&selection, &path, &[&application_root, &packages])
            .map(|settings| snapshot(&settings));
    }
    selection.snapshot()
}

#[tauri::command]
pub(crate) fn remove_folder(
    id: String,
    selection: State<'_, Preferences>,
) -> Result<Vec<DisplayFolder>, PublicError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| PublicError::from_code("INVALID_REQUEST"))?
        .to_string();
    let settings = selection.update(|settings, _| {
        let before = settings.folders.len();
        settings.folders.retain(|folder| folder.id != id);
        Ok(settings.folders.len() != before)
    })?;
    Ok(snapshot(&settings))
}

struct ComApartment;

impl Drop for ComApartment {
    fn drop(&mut self) {
        // Balances the successful COM initialisation on this same thread.
        unsafe { CoUninitialize() };
    }
}

fn pick_folder(parent: isize) -> windows::core::Result<Option<PathBuf>> {
    // The blocking command keeps the apartment and every COM interface on one thread.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _apartment = ComApartment;
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetTitle(w!("Choisir un dossier de photos"))?;
        dialog.SetOptions(
            dialog.GetOptions()?
                | FOS_PICKFOLDERS
                | FOS_FORCEFILESYSTEM
                | FOS_PATHMUSTEXIST
                | FOS_NOCHANGEDIR
                | FOS_DONTADDTORECENT
                | FOS_NOTESTFILECREATE,
        )?;
        match dialog.Show(Some(HWND(parent as *mut c_void))) {
            Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => return Ok(None),
            result => result?,
        }
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let result = path.to_string().map(PathBuf::from);
        CoTaskMemFree(Some(path.0.cast()));
        Ok(Some(result?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "registers the dedicated synthetic copies for the adjacent-runtime WebView recipe"]
    fn register_adjacent_index_fixture() {
        let case = std::env::var("PHOTO_FINDER_ADJACENT_INDEX_CASE").unwrap();
        let token = case.strip_prefix("int014").unwrap();
        assert_eq!(token.len(), 32);
        assert!(token.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let root = photo_finder::library::local_app_data_dir()
            .unwrap()
            .join(format!("io.github.mandrakx.recette.{case}"));
        let source = std::env::temp_dir().join(case).join("photos-recette");
        assert!(!root.exists() && source.is_dir());
        std::fs::create_dir(&root).unwrap();
        let selection = SourceSelection::new(root.clone());
        let registration = add_checked(&selection, &source, &[&root]);
        assert!(registration.is_ok());
        assert_eq!(selection.snapshot().ok().unwrap().len(), 1);
    }

    #[test]
    fn keeps_only_distinct_local_candidates_outside_the_application_root() {
        let worktree = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let profile = worktree.join("target").join(format!("source-selection-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&profile).unwrap();
        let selection = SourceSelection::new(profile);
        let application_root = worktree.join("src-tauri");
        let packages = worktree.join("contracts");
        let reserved = [application_root.as_path(), packages.as_path()];
        let source = worktree
            .join("qa")
            .join("corpus")
            .join("reference-v1")
            .join("sources")
            .join("local");
        assert!(add_checked(&selection, &application_root.join("src"), &reserved).is_err());
        assert!(selection
            .snapshot()
            .unwrap_or_else(|_| panic!("selection is readable"))
            .is_empty());
        assert!(add_checked(&selection, &packages, &reserved).is_err());
        assert!(add_checked(&selection, worktree, &reserved).is_err());
        assert!(add_checked(&selection, &source, &reserved).is_ok());
        assert!(add_checked(&selection, &source, &reserved).is_ok());
        let snapshot = selection
            .snapshot()
            .unwrap_or_else(|_| panic!("selection is readable"));
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].label, "local");
        let (resolved, identity) = selection
            .resolve(&snapshot[0].id)
            .unwrap_or_else(|_| panic!("known source"));
        assert_eq!(resolved, source);
        assert!(!identity.is_empty());
        for unknown in [source.to_str().unwrap(), &Uuid::new_v4().to_string()] {
            let error = selection.resolve(unknown).err().unwrap();
            assert_eq!(
                serde_json::to_value(error).unwrap()["code"],
                "INVALID_REQUEST"
            );
        }
    }
}
