use std::ffi::c_void;
use std::path::{Path, PathBuf};

use serde::Serialize;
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

fn snapshot(settings: Settings) -> Vec<DisplayFolder> {
    settings.folders.iter().map(Folder::display).collect()
}

pub(crate) fn add(selection: &Preferences, path: &Path) -> Result<Settings, PublicError> {
    selection.update(|settings, registry| {
        let registration = registry
            .prepare_local_source(path)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let identity = registration.catalog_key();
        if settings
            .folders
            .iter()
            .any(|folder| folder.identity == identity)
        {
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
    Ok(snapshot(selection.read()?))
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
    let selection = window.state::<Preferences>();
    let settings = match choice {
        Some(path) => add(&selection, &path)?,
        None => selection.read()?,
    };
    Ok(snapshot(settings))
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
    Ok(snapshot(settings))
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
