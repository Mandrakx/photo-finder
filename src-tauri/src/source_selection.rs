use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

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

#[derive(Default)]
pub(crate) struct SourceSelection(Mutex<Vec<Folder>>);

struct Folder {
    id: Uuid,
    path: PathBuf,
    identity: Vec<u8>,
}

#[derive(Serialize)]
pub(crate) struct DisplayFolder {
    id: String,
    label: String,
}

impl SourceSelection {
    pub(crate) fn resolve(&self, id: &str) -> Result<(PathBuf, Vec<u8>), PublicError> {
        let id = Uuid::parse_str(id).map_err(|_| PublicError::from_code("INVALID_REQUEST"))?;
        let folders = self.0.lock().map_err(|_| internal_error())?;
        folders
            .iter()
            .find(|f| f.id == id)
            .map(|f| (f.path.clone(), f.identity.clone()))
            .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))
    }

    pub(crate) fn locations(&self) -> Result<Vec<(String, PathBuf, Vec<u8>)>, PublicError> {
        let folders = self.0.lock().map_err(|_| internal_error())?;
        Ok(folders
            .iter()
            .map(|folder| {
                (
                    folder.id.to_string(),
                    folder.path.clone(),
                    folder.identity.clone(),
                )
            })
            .collect())
    }

    fn snapshot(&self) -> Result<Vec<DisplayFolder>, PublicError> {
        let folders = self.0.lock().map_err(|_| internal_error())?;
        Ok(folders.iter().map(Folder::display).collect())
    }

    fn add(&self, path: PathBuf, reserved: &[&Path]) -> Result<(), PublicError> {
        let unsafe_destination = |_| PublicError::from_code("UNSAFE_DESTINATION");
        let mut registry = RootRegistry::new(reserved, &[]).map_err(unsafe_destination)?;
        let registration = registry
            .prepare_local_source(&path)
            .map_err(unsafe_destination)?;
        let identity = registration.catalog_key();
        let mut folders = self.0.lock().map_err(|_| internal_error())?;
        if !folders.iter().any(|folder| folder.identity == identity) {
            folders.push(Folder {
                id: Uuid::new_v4(),
                path,
                identity,
            });
        }
        Ok(())
    }
}

impl Folder {
    fn display(&self) -> DisplayFolder {
        let label = self.path.file_name().unwrap_or(self.path.as_os_str());
        DisplayFolder {
            id: self.id.to_string(),
            label: label.to_string_lossy().into_owned(),
        }
    }
}

fn internal_error() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

#[tauri::command]
pub(crate) fn selected_folders(
    selection: State<'_, SourceSelection>,
) -> Result<Vec<DisplayFolder>, PublicError> {
    selection.snapshot()
}

#[tauri::command]
pub(crate) async fn choose_folder(
    window: WebviewWindow,
) -> Result<Vec<DisplayFolder>, PublicError> {
    let handle = window.hwnd().map_err(|_| internal_error())?.0 as isize;
    let application_root = window
        .path()
        .app_local_data_dir()
        .map_err(|_| internal_error())?;
    let choice = tauri::async_runtime::spawn_blocking(move || pick_folder(handle))
        .await
        .map_err(|_| internal_error())?
        .map_err(|_| internal_error())?;
    let selection = window.state::<SourceSelection>();
    if let Some(path) = choice {
        let packages = photo_finder::library::worker_profile_parent()
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        selection.add(path, &[&application_root, &packages])?;
    }
    selection.snapshot()
}

#[tauri::command]
pub(crate) fn remove_folder(
    id: String,
    selection: State<'_, SourceSelection>,
) -> Result<Vec<DisplayFolder>, PublicError> {
    let id = Uuid::parse_str(&id).map_err(|_| PublicError::from_code("INVALID_REQUEST"))?;
    selection
        .0
        .lock()
        .map_err(|_| internal_error())?
        .retain(|folder| folder.id != id);
    selection.snapshot()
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
    fn keeps_only_distinct_local_candidates_outside_the_application_root() {
        let selection = SourceSelection::default();
        let worktree = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let application_root = worktree.join("src-tauri");
        let packages = worktree.join("contracts");
        let reserved = [application_root.as_path(), packages.as_path()];
        let source = worktree
            .join("qa")
            .join("corpus")
            .join("reference-v1")
            .join("sources")
            .join("local");
        assert!(selection
            .add(application_root.join("src"), &reserved)
            .is_err());
        assert!(selection
            .snapshot()
            .unwrap_or_else(|_| panic!("selection is readable"))
            .is_empty());
        assert!(selection.add(packages.clone(), &reserved).is_err());
        assert!(selection.add(worktree.to_owned(), &reserved).is_err());
        assert!(selection.add(source.clone(), &reserved).is_ok());
        assert!(selection.add(source.clone(), &reserved).is_ok());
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
