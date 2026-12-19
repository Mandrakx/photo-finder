//! Single local journal: lifecycle markers for WebView2 failures and analysis error codes.
//! No photo paths, photo identifiers or page content.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 1024 * 1024;
static JOURNAL: OnceLock<Mutex<Option<File>>> = OnceLock::new();

fn journal() -> &'static Mutex<Option<File>> {
    JOURNAL.get_or_init(|| Mutex::new(None))
}

fn configured_log_dir(identifier: &str) -> Option<PathBuf> {
    // The configured Tauri identifier is the stable Windows app data directory.
    photo_finder::library::local_app_data_dir()
        .ok()
        .map(|root| root.join(identifier).join("logs"))
}

fn log_path(identifier: &str) -> Option<PathBuf> {
    configured_log_dir(identifier).map(|directory| directory.join("photo-finder.log"))
}

pub fn start_session(identifier: &str) {
    let Some(path) = log_path(identifier) else {
        return;
    };
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return;
        }
    }

    let previous_unclean = fs::read_to_string(&path)
        .ok()
        .and_then(|contents| contents.lines().last().map(str::to_owned))
        .is_some_and(|last| !last.contains("APP_EXIT_CLEAN"));

    rotate_if_needed(&path);
    if let Ok(file) = OpenOptions::new().create(true).append(true).open(path) {
        if let Ok(mut slot) = journal().lock() {
            *slot = Some(file);
        }
    }

    record(&format!(
        "APP_START version={} arch={} os={} previous_session_unclean={previous_unclean}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        std::env::consts::OS
    ));
}

pub fn initialize(identifier: &str, tauri_log_dir: Option<PathBuf>) {
    let Some(actual) = tauri_log_dir else {
        record("LOG_DIRECTORY_UNAVAILABLE");
        return;
    };
    let expected = configured_log_dir(identifier);
    if expected.as_deref() != Some(actual.as_path()) {
        record("LOG_DIRECTORY_CONFIG_MISMATCH; lifecycle journal stays in configured LOCALAPPDATA location");
    }
    record("TAURI_SETUP");
}

fn rotate_if_needed(path: &PathBuf) {
    if fs::metadata(path).is_ok_and(|metadata| metadata.len() > MAX_LOG_BYTES) {
        let previous = path.with_extension("log.1");
        let _ = fs::remove_file(&previous);
        let _ = fs::rename(path, previous);
    }
}

pub fn record(message: &str) {
    let Ok(mut slot) = journal().lock() else {
        return;
    };
    let Some(file) = slot.as_mut() else {
        return;
    };
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let _ = writeln!(file, "{epoch} pid={} {message}", std::process::id());
    let _ = file.flush();
}

pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|location| {
                format!(
                    "{}:{}",
                    location.file().rsplit(['/', '\\']).next().unwrap_or("?"),
                    location.line()
                )
            })
            .unwrap_or_else(|| "unknown".to_owned());
        record(&format!("RUST_PANIC location={location}"));
        previous(info);
    }));
}

/// Register on the WebView STA. WebView2 owns the handler until the view closes.
pub fn watch_webview(window: &tauri::WebviewWindow) {
    use webview2_com::{Microsoft::Web::WebView2::Win32::*, ProcessFailedEventHandler};
    use windows::core::Interface;

    let scheduled = window.with_webview(|view| unsafe {
        let registration = view.controller().CoreWebView2().and_then(|core| {
            let mut pid = 0;
            let browser_pid = core.BrowserProcessId(&mut pid).ok().map(|_| pid);
            let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                let kind = args.as_ref().and_then(|a| a.ProcessFailedKind(&mut kind).ok()).map(|_| kind.0);
                let details = args.and_then(|a| a.cast::<ICoreWebView2ProcessFailedEventArgs2>().ok());
                let mut reason = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
                let reason = details.as_ref().and_then(|a| a.Reason(&mut reason).ok()).map(|_| reason.0);
                let mut code = 0;
                let exit = details.and_then(|a| a.ExitCode(&mut code).ok()).map(|_| format!("0x{:08X}", code as u32));
                record(&format!("WEBVIEW_PROCESS_FAILED browser_pid={browser_pid:?} kind={kind:?} reason={reason:?} exit={}", exit.as_deref().unwrap_or("unknown")));
                Ok(())
            }));
            core.add_ProcessFailed(&handler, &mut 0)?;
            record(&format!("WEBVIEW_MONITOR_READY browser_pid={browser_pid:?}"));
            Ok(())
        });
        if let Err(e) = registration {
            record(&format!("WEBVIEW_MONITOR_FAILED hresult={:#010X}", e.code().0));
        }
    });
    if scheduled.is_err() {
        record("WEBVIEW_MONITOR_UNAVAILABLE");
    }
}
