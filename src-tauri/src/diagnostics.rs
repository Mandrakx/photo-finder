//! Small, local startup journal for correlating native WebView2 failures.
//! It deliberately records lifecycle markers only: no photo paths or page content.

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

fn configured_log_dir() -> Option<PathBuf> {
    // The configured Tauri identifier is the stable Windows app data directory.
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|root| root.join("io.github.mandrakx.photofinder").join("logs"))
}

fn log_path() -> Option<PathBuf> {
    configured_log_dir().map(|directory| directory.join("startup.log"))
}

pub fn start_session() {
    let Some(path) = log_path() else {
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

pub fn initialize(tauri_log_dir: Option<PathBuf>) {
    let Some(actual) = tauri_log_dir else {
        record("LOG_DIRECTORY_UNAVAILABLE");
        return;
    };
    let expected = configured_log_dir();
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
