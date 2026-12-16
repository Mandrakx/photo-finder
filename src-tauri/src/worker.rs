use crate::PublicError;

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::WorkerSession;

#[cfg(not(windows))]
pub enum WorkerSession {}

/// Only the runtime installed next to this executable is eligible.
pub fn start_worker() -> Result<WorkerSession, PublicError> {
    #[cfg(windows)]
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|p| p.join("worker-runtime")))
    {
        return windows::start(&dir).map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"));
    }
    Err(PublicError::from_code("UNSAFE_DESTINATION"))
}
