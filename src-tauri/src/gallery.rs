use crate::{error::PublicError, source_selection::SourceSelection};
use photo_finder::frontend_contract::{Filters, Request, SearchParams};
use photo_finder::library::Library;
use photo_finder::worker::scheduler::{BackgroundDispatcher, BackgroundWake};
use photo_finder_catalog::{GalleryPhotoDetails, StoredJob};
use photo_finder_indexer::ScanReport;
use serde_json::{json, Value};
use source_access::{open_original, RootRegistry, SourceRef};
use std::collections::HashMap;
use std::io;
use std::num::NonZeroU16;
use std::path::{Component, Path};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, WebviewWindow};

#[derive(Default)]
pub(crate) struct Gallery {
    current: Mutex<GalleryState>,
}

#[derive(Default)]
enum GalleryState {
    #[default]
    Unopened,
    Open(OpenGallery),
    Closed,
}

struct OpenGallery {
    library: Arc<Library>,
    wake: BackgroundWake,
    consumer: std::thread::JoinHandle<()>,
    producer: Option<std::thread::JoinHandle<()>>,
}

fn internal() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

pub(crate) fn io_error(error: io::Error) -> PublicError {
    let code = match error.kind() {
        io::ErrorKind::PermissionDenied => "UNSAFE_DESTINATION",
        io::ErrorKind::InvalidInput => "INVALID_REQUEST",
        io::ErrorKind::StorageFull => "DISK_FULL",
        _ => "INTERNAL_ERROR",
    };
    PublicError::from_code(code)
}

impl Gallery {
    fn library(
        &self,
        profile: &Path,
        publish: impl Fn(&StoredJob) + Clone + Send + Sync + 'static,
    ) -> Result<Arc<Library>, PublicError> {
        let mut current = self.current.lock().map_err(|_| internal())?;
        match &*current {
            GalleryState::Closed => return Err(internal()),
            GalleryState::Open(open) => return Ok(Arc::clone(&open.library)),
            GalleryState::Unopened => {}
        }
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        let library = Arc::new(
            Library::open_for_gallery(profile, wake.clone(), publish.clone()).map_err(io_error)?,
        );
        let producer_wake = wake.clone();
        let consumer_library = Arc::clone(&library);
        #[cfg(feature = "webview-face-job-qualification")]
        let qualification_gate = (profile.join("hold-face-jobs"), wake.clone());
        #[cfg(feature = "webview-face-job-qualification")]
        let batch_gate = profile.join("hold-running-face-job");
        let consumer = std::thread::Builder::new()
            .name("face-consumer".into())
            .spawn(move || {
                #[cfg(all(windows, feature = "webview-face-job-qualification"))]
                if let Some(python) = std::env::var_os("PHOTO_FINDER_WEBVIEW_CUDA_PYTHON") {
                    if let Err(error) = consumer_library
                        .dispatch_qualification_cuda_jobs(dispatcher, Path::new(&python))
                    {
                        crate::diagnostics::record(&analysis_error_line(
                            "qualification.cuda",
                            &io_error(error),
                        ));
                    }
                    return;
                }
                #[cfg(feature = "webview-face-job-qualification")]
                while qualification_gate.0.is_file() {
                    if qualification_gate.1.is_stopped() {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                #[cfg(feature = "webview-face-job-qualification")]
                let publish = |job: &StoredJob| {
                    publish(job);
                    if job.checkpoint.state == photo_finder_catalog::JobState::Running {
                        while batch_gate.is_file() && !qualification_gate.1.is_stopped() {
                            std::thread::sleep(std::time::Duration::from_millis(50));
                        }
                    }
                };
                // Batch failures already end as failed jobs; what reaches here is catalog
                // or I/O trouble. The running job is resumed after a pause.
                // shortcut: a lasting error logs one line per pause, add a backoff if logs grow.
                while let Err(error) = consumer_library.dispatch_profile_face_jobs(
                    dispatcher.clone(),
                    || chrono::Local::now().naive_local(),
                    &publish,
                ) {
                    crate::diagnostics::record(&analysis_error_line(
                        "faces.dispatch",
                        &io_error(error),
                    ));
                    if !dispatcher.rest(std::time::Duration::from_secs(30)) {
                        break;
                    }
                }
            })
            .map_err(io_error)?;
        let producer = Arc::clone(&library);
        let producer = std::thread::Builder::new()
            .name("face-backfill".into())
            .spawn(move || {
                if let Err(error) = producer.enqueue_imported_face_jobs(&producer_wake) {
                    crate::diagnostics::record(&analysis_error_line(
                        "faces.backfill",
                        &io_error(error),
                    ));
                }
            })
            .map_err(|error| {
                crate::diagnostics::record(&analysis_error_line(
                    "faces.backfill",
                    &io_error(error),
                ));
            })
            .ok();
        *current = GalleryState::Open(OpenGallery {
            wake,
            consumer,
            library: Arc::clone(&library),
            producer,
        });
        Ok(library)
    }

    pub(crate) fn shutdown(&self) {
        let mut current = self
            .current
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let GalleryState::Open(open) = std::mem::replace(&mut *current, GalleryState::Closed) {
            open.wake.stop();
            if open
                .producer
                .is_some_and(|producer| producer.join().is_err())
            {
                crate::diagnostics::record(&analysis_error_line("faces.backfill", &internal()));
            }
            if open.consumer.join().is_err() {
                crate::diagnostics::record(&analysis_error_line("faces.dispatch", &internal()));
            }
        }
    }
}

impl Drop for Gallery {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) async fn with_library<T: Send + 'static>(
    window: WebviewWindow,
    task: impl FnOnce(&Arc<Library>) -> Result<T, PublicError> + Send + 'static,
) -> Result<T, PublicError> {
    let profile = window.path().app_local_data_dir().map_err(|_| internal())?;
    tauri::async_runtime::spawn_blocking(move || {
        let app = window.app_handle().clone();
        let library = window.state::<Gallery>().library(&profile, move |job| {
            if job.spec.operation == "objects" && app.emit("object_job_changed", ()).is_err() {
                crate::diagnostics::record("OBJECT_JOB_EMIT_FAILED");
            }
            if job.spec.operation == "face-match"
                && matches!(
                    job.checkpoint.state,
                    photo_finder_catalog::JobState::Queued
                        | photo_finder_catalog::JobState::Completed
                )
                && app.emit("face_match_published", ()).is_err()
            {
                crate::diagnostics::record("FACE_MATCH_EMIT_FAILED");
            }
            if app
                .emit("indexing_progress", progress_payload(job))
                .is_err()
            {
                crate::diagnostics::record("INDEXING_PROGRESS_EMIT_FAILED");
            }
        })?;
        task(&library)
    })
    .await
    .map_err(|_| internal())?
}

async fn with_image_analysis<T: Send + 'static>(
    window: WebviewWindow,
    feature: &'static str,
    task: impl FnOnce(&Arc<Library>) -> Result<T, PublicError> + Send + 'static,
) -> Result<T, PublicError> {
    let result = with_library(window, task).await;
    if let Err(error) = &result {
        crate::diagnostics::record(&analysis_error_line(feature, error));
    }
    result
}

// Photo identifiers, paths and worker stderr may be private: log only code and correlation.
fn analysis_error_line(feature: &str, error: &PublicError) -> String {
    format!(
        "ANALYSIS_ERROR feature={feature} code={} correlation={}",
        error.code(),
        error.correlation_id()
    )
}

#[tauri::command]
pub(crate) async fn face_schedule_wait(
    window: WebviewWindow,
) -> Result<Option<photo_finder::library::FaceScheduleWait>, PublicError> {
    with_library(window, |library| {
        library
            .face_schedule_wait(chrono::Local::now().naive_local())
            .map_err(io_error)
    })
    .await
}

#[tauri::command]
pub(crate) async fn dispatched_job_wait(
    window: WebviewWindow,
) -> Result<Option<photo_finder::library::FaceScheduleWait>, PublicError> {
    with_library(window, |library| {
        library.dispatched_job_wait().map_err(io_error)
    })
    .await
}

#[tauri::command]
pub(crate) async fn unknown_group_wait(
    window: WebviewWindow,
) -> Result<Option<photo_finder::library::FaceWaitCondition>, PublicError> {
    with_library(window, |library| Ok(library.unknown_group_wait())).await
}

#[tauri::command]
pub(crate) async fn background_schedule(
    window: WebviewWindow,
) -> Result<photo_finder::library::ScheduleSettings, PublicError> {
    with_library(window, |library| {
        library.background_schedule().map_err(io_error)
    })
    .await
}

#[tauri::command]
pub(crate) async fn save_background_schedule(
    window: WebviewWindow,
    enabled: bool,
    windows: Option<Vec<photo_finder::library::ScheduleWindow>>,
    low_usage: Option<photo_finder::library::LowUsageSettings>,
    planning_enabled: Option<bool>,
) -> Result<photo_finder::library::ScheduleSettings, PublicError> {
    with_library(window, move |library| {
        library
            .save_planning_settings(enabled, windows, low_usage, planning_enabled)
            .map_err(io_error)
    })
    .await
}

#[tauri::command]
pub(crate) async fn set_open_photo(
    window: WebviewWindow,
    photo_id: Option<String>,
) -> Result<(), PublicError> {
    with_library(window, move |library| {
        library.set_open_photo(photo_id);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn import_source(
    window: WebviewWindow,
    source_id: String,
) -> Result<ScanReport, PublicError> {
    let (path, identity) = window.state::<SourceSelection>().resolve(&source_id)?;
    with_library(window, move |library| {
        import_selected(library, &source_id, &path, &identity)
    })
    .await
}

fn import_selected(
    library: &Arc<Library>,
    source_id: &str,
    path: &Path,
    identity: &[u8],
) -> Result<ScanReport, PublicError> {
    let report = library
        .import(source_id, path, identity)
        .map_err(io_error)?;
    if report.interrupted {
        return Err(internal());
    }
    library.warm_thumbnails(path.to_path_buf());
    Ok(report)
}

pub(crate) fn availability(location: Option<(String, Vec<u8>, String)>) -> &'static str {
    availability_with_root_check(location, |root, identity| root_matches(&root, &identity))
}

#[derive(Default)]
struct AvailabilityCheck {
    roots: HashMap<(String, Vec<u8>), bool>,
}

impl AvailabilityCheck {
    fn for_location(&mut self, location: Option<(String, Vec<u8>, String)>) -> &'static str {
        availability_with_root_check(location, |root, identity| {
            *self
                .roots
                .entry((root, identity))
                .or_insert_with_key(|(root, identity)| root_matches(root, identity))
        })
    }
}

fn root_matches(root: &str, identity: &[u8]) -> bool {
    let Ok(mut registry) = RootRegistry::new(&[], &[]) else {
        return false;
    };
    registry
        .prepare_local_source(Path::new(root))
        .is_ok_and(|pin| pin.catalog_key() == identity)
}

fn availability_with_root_check(
    location: Option<(String, Vec<u8>, String)>,
    check_root: impl FnOnce(String, Vec<u8>) -> bool,
) -> &'static str {
    let Some((root, identity, relative)) = location else {
        return "source_offline";
    };
    let relative = Path::new(&relative);
    if relative.as_os_str().is_empty()
        || !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    {
        return "source_offline";
    }
    let path = Path::new(&root).join(relative);
    if !check_root(root, identity) {
        return "source_offline";
    }
    match SourceRef::from_path(path).and_then(|s| open_original(&s)) {
        Ok(_) => "available",
        Err(e) if e.kind() == io::ErrorKind::NotFound => "missing",
        Err(_) => "source_offline",
    }
}

fn search_page(library: &Library, params: SearchParams) -> Result<Value, PublicError> {
    let (text, filters, limit, cursor) = match params {
        SearchParams::Text(p) => (p.query, Filters::default(), p.limit, p.cursor),
        SearchParams::Edited(p) => (p.visual_text, p.filters, p.limit, p.cursor),
    };
    if filters.place_id.is_some() || filters.dates.is_some() || filters.objects.len() > 1 {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    let size = NonZeroU16::new(u16::from(limit))
        .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))?;
    let mut reader = library.reader().map_err(|_| internal())?;
    let page = reader
        .search_gallery_with_people(
            &text,
            filters.objects.first().map(String::as_str),
            &filters.person_ids,
            cursor.as_deref(),
            size,
        )
        .map_err(|_| internal())?;
    let mut items = Vec::with_capacity(page.entries.len());
    let mut availability = AvailabilityCheck::default();
    for photo in page.entries {
        let location = reader
            .gallery_location(&photo.photo_id)
            .map_err(|_| internal())?;
        items.push(json!({
            "photo_id": photo.photo_id,
            "thumbnail_ref": photo.photo_id,
            "availability": availability.for_location(location),
            "score": 1.0,
        }));
    }
    Ok(json!({
        "visual_text": text,
        "filters": filters,
        "items": items,
        "next_cursor": page.next_after,
        "suggestions": [],
    }))
}

fn job_snapshot(library: &Library, job_id: &str) -> Result<Value, PublicError> {
    let job = library
        .reader()
        .map_err(io_error)?
        .job(job_id)
        .map_err(|_| internal())?
        .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))?;
    Ok(progress_payload(&job))
}

fn progress_payload(job: &StoredJob) -> Value {
    let checkpoint = job.checkpoint;
    json!({
        "version": 1,
        "job_id": job.spec.job_id,
        "source_id": job.spec.source_id,
        "sequence": job.sequence,
        "state": checkpoint.state.as_str(),
        "stage": checkpoint.stage.as_str(),
        "completed": checkpoint.completed,
        "failed": checkpoint.failed,
        "total": checkpoint.total,
    })
}

#[tauri::command]
pub(crate) async fn unfinished_face_jobs(window: WebviewWindow) -> Result<Vec<Value>, PublicError> {
    unfinished_job_snapshots(window, Some("faces")).await
}

#[tauri::command]
pub(crate) async fn unfinished_indexing_jobs(
    window: WebviewWindow,
) -> Result<Vec<Value>, PublicError> {
    unfinished_job_snapshots(window, None).await
}

async fn unfinished_job_snapshots(
    window: WebviewWindow,
    operation: Option<&'static str>,
) -> Result<Vec<Value>, PublicError> {
    with_library(window, move |library| {
        let jobs = library
            .reader()
            .map_err(io_error)?
            .unfinished_jobs(operation)
            .map_err(|_| internal())?;
        Ok(jobs.iter().map(progress_payload).collect())
    })
    .await
}

#[tauri::command]
pub(crate) async fn get_job(window: WebviewWindow, request: Request) -> Value {
    let id = request.id.clone();
    let result = match request.job_id() {
        Ok(job_id) => with_library(window, move |library| job_snapshot(library, &job_id)).await,
        Err(error) => Err(error),
    };
    command_response(id, result)
}

#[tauri::command]
pub(crate) async fn resume_job(window: WebviewWindow, request: Request) -> Value {
    control_face_job(window, request, Library::resume_face_job).await
}

#[tauri::command]
pub(crate) async fn run_face_job_now(window: WebviewWindow, request: Request) -> Value {
    control_face_job(window, request, Library::run_face_job_now).await
}

#[tauri::command]
pub(crate) async fn run_scheduled_job_now(window: WebviewWindow, request: Request) -> Value {
    control_face_job(window, request, Library::run_scheduled_job_now).await
}

#[tauri::command]
pub(crate) async fn pause_job(window: WebviewWindow, request: Request) -> Value {
    control_face_job(window, request, Library::pause_face_job).await
}

async fn control_face_job(
    window: WebviewWindow,
    request: Request,
    control: fn(&Library, &str) -> std::io::Result<Option<StoredJob>>,
) -> Value {
    let id = request.id.clone();
    let result = match request.job_id() {
        Ok(job_id) => {
            with_library(window, move |library| {
                let job = control(library, &job_id)
                    .map_err(io_error)?
                    .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))?;
                Ok(progress_payload(&job))
            })
            .await
        }
        Err(error) => Err(error),
    };
    command_response(id, result)
}

fn command_response(id: String, result: Result<Value, PublicError>) -> Value {
    match result {
        Ok(value) => json!({"version":1,"id":id,"result":value}),
        Err(error) => json!({"version":1,"id":id,"error":error}),
    }
}

#[tauri::command]
pub(crate) async fn search(window: WebviewWindow, request: Request) -> Value {
    let id = request.id.clone();
    let result = match request.search() {
        Ok(params) => with_library(window, move |library| search_page(library, params)).await,
        Err(error) => Err(error),
    };
    command_response(id, result)
}

#[tauri::command]
pub(crate) async fn thumbnail_cache(
    window: WebviewWindow,
    limit_mib: Option<u32>,
) -> Result<photo_finder::library::CacheStats, PublicError> {
    with_library(window, move |library| {
        library.thumbnail_cache(limit_mib).map_err(io_error)
    })
    .await
}

#[tauri::command]
pub(crate) async fn photo_thumbnail(
    window: WebviewWindow,
    photo_id: String,
) -> Result<tauri::ipc::Response, PublicError> {
    gallery_image(window, photo_id, Library::thumbnail).await
}

#[tauri::command]
pub(crate) async fn photo_preview(
    window: WebviewWindow,
    photo_id: String,
) -> Result<tauri::ipc::Response, PublicError> {
    gallery_image(window, photo_id, Library::preview).await
}

async fn gallery_image(
    window: WebviewWindow,
    photo_id: String,
    read: fn(&Library, &str) -> io::Result<Vec<u8>>,
) -> Result<tauri::ipc::Response, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_library(window, move |library| {
        read(library, &photo_id)
            .map(tauri::ipc::Response::new)
            .map_err(io_error)
    })
    .await
}

#[tauri::command]
pub(crate) async fn photo_object_regions(
    window: WebviewWindow,
    photo_id: String,
) -> Result<Option<photo_finder::worker::ObjectRegions>, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_image_analysis(window, "objects.read", move |library| {
        library.object_regions(&photo_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn photo_object_state(
    window: WebviewWindow,
    photo_id: String,
) -> Result<Value, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_image_analysis(window, "objects.read", move |library| {
        let state = library.object_job_state(&photo_id)?;
        Ok(json!({ "state": state, "analysis": library.object_regions(&photo_id)? }))
    })
    .await
}

#[tauri::command]
pub(crate) async fn analyze_photo_objects(
    window: WebviewWindow,
    photo_id: String,
) -> Result<(), PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_image_analysis(window, "objects.analyze", move |library| {
        library.request_object_detection(&photo_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn encode_photo_image(
    window: WebviewWindow,
    photo_id: String,
) -> Result<(), PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_library(window, move |library| {
        library.request_image_encoding(&photo_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn photo_face_detections(
    window: WebviewWindow,
    photo_id: String,
) -> Result<Option<photo_finder::worker::ViewerFaceDetections>, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_image_analysis(window, "faces.read", move |library| {
        library.face_detections(&photo_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn analyze_photo_faces(
    window: WebviewWindow,
    photo_id: String,
) -> Result<photo_finder::worker::ViewerFaceDetections, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_image_analysis(window, "faces.analyze", move |library| {
        library.analyze_faces(&photo_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn unknown_face_groups(
    window: WebviewWindow,
) -> Result<Option<Vec<Vec<photo_finder_catalog::FaceGroupMember>>>, PublicError> {
    with_library(window, |library| {
        library
            .reader()
            .map_err(io_error)?
            .unknown_group_portraits()
            .map_err(|_| internal())
    })
    .await
}

#[tauri::command]
pub(crate) async fn face_review_items(window: WebviewWindow) -> Result<Vec<Value>, PublicError> {
    with_library(window, |library| {
        let mut reader = library.reader().map_err(|_| internal())?;
        let items = reader.face_review_items().map_err(|_| internal())?;
        let mut availability = AvailabilityCheck::default();
        items
            .into_iter()
            .map(|item| {
                let location = reader
                    .gallery_location(&item.photo_id)
                    .map_err(|_| internal())?;
                Ok(json!({ "face": item, "availability": availability.for_location(location) }))
            })
            .collect()
    })
    .await
}

#[tauri::command]
pub(crate) async fn confirmed_group_portraits(
    window: WebviewWindow,
    person_id: String,
) -> Result<Vec<photo_finder_catalog::FaceGroupMember>, PublicError> {
    with_library(window, move |library| {
        library
            .reader()
            .map_err(io_error)?
            .confirmed_group_portraits(&person_id)
            .map_err(|_| internal())
    })
    .await
}

#[tauri::command]
pub(crate) async fn split_person(
    window: WebviewWindow,
    person_id: String,
    faces: Vec<(String, String)>,
    display_name: String,
) -> Result<String, PublicError> {
    with_library(window, move |library| {
        let selection: Vec<_> = faces
            .iter()
            .map(|(p, f)| (p.as_str(), f.as_str()))
            .collect();
        library.assign_face_selection(
            &selection,
            photo_finder::library::FacePersonChoice::Split {
                previous_person_id: person_id,
                display_name,
            },
        )
    })
    .await
}

#[tauri::command]
pub(crate) async fn person_merge_preview(
    window: WebviewWindow,
    first: String,
    second: String,
) -> Result<photo_finder_catalog::PersonMergePreview, PublicError> {
    with_library(window, move |library| {
        library
            .reader()
            .map_err(|_| internal())?
            .person_merge_preview(&first, &second)
            .map_err(|_| internal())
    })
    .await
}

#[tauri::command]
pub(crate) async fn merge_people(
    window: WebviewWindow,
    keep: String,
    remove: String,
) -> Result<(), PublicError> {
    with_library(window, move |library| library.merge_people(&keep, &remove)).await
}

#[tauri::command]
pub(crate) async fn rename_person(
    window: WebviewWindow,
    person_id: String,
    display_name: String,
) -> Result<(), PublicError> {
    with_library(window, move |library| {
        library.rename_person(&person_id, &display_name)
    })
    .await
}

#[tauri::command]
pub(crate) async fn face_person_options(
    window: WebviewWindow,
) -> Result<Vec<photo_finder_catalog::PersonOption>, PublicError> {
    with_library(window, |library| library.face_person_options()).await
}

#[tauri::command]
pub(crate) async fn assign_unknown_faces(
    window: WebviewWindow,
    faces: Vec<(String, String)>,
    choice: photo_finder::library::FacePersonChoice,
) -> Result<String, PublicError> {
    if matches!(
        choice,
        photo_finder::library::FacePersonChoice::Reassign { .. }
            | photo_finder::library::FacePersonChoice::Split { .. }
    ) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_library(window, move |library| {
        let selection: Vec<_> = faces
            .iter()
            .map(|(photo, face)| (photo.as_str(), face.as_str()))
            .collect();
        library.assign_face_selection(&selection, choice)
    })
    .await
}

#[tauri::command]
pub(crate) async fn add_manual_face(
    window: WebviewWindow,
    photo_id: String,
    file_id: String,
    revision: i64,
    bounds: photo_finder_catalog::FaceBounds,
) -> Result<String, PublicError> {
    with_library(window, move |library| {
        library.add_manual_face(&photo_id, &file_id, revision, &bounds)
    })
    .await
}

#[tauri::command]
pub(crate) async fn hide_unconfirmed_face(
    window: WebviewWindow,
    photo_id: String,
    face_id: String,
    prior_face_id: Option<String>,
) -> Result<(), PublicError> {
    with_library(window, move |library| {
        library.hide_unconfirmed_face(&photo_id, &face_id, prior_face_id.as_deref())
    })
    .await
}

#[tauri::command]
pub(crate) async fn assign_face_person(
    window: WebviewWindow,
    photo_id: String,
    face_id: String,
    choice: photo_finder::library::FacePersonChoice,
) -> Result<String, PublicError> {
    with_library(window, move |library| {
        library.assign_face_person(&photo_id, &face_id, choice)
    })
    .await
}

#[tauri::command]
pub(crate) async fn photo_details(
    window: WebviewWindow,
    photo_id: String,
) -> Result<GalleryPhotoDetails, PublicError> {
    with_library(window, move |library| lookup_photo(library, &photo_id)).await
}

fn lookup_photo(library: &Library, photo_id: &str) -> Result<GalleryPhotoDetails, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(photo_id) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    library
        .reader()
        .map_err(io_error)?
        .gallery_photo_details(photo_id)
        .map_err(|_| internal())?
        .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))
}

#[tauri::command]
pub(crate) async fn edit_personal_tag(
    window: WebviewWindow,
    photo_id: String,
    expected_revision: i64,
    tag: String,
    add: bool,
) -> Result<GalleryPhotoDetails, PublicError> {
    edit_annotation(window, photo_id, expected_revision, move |library, id| {
        library.edit_personal_tag(id, expected_revision, &tag, add)
    })
    .await
}

#[tauri::command]
pub(crate) async fn set_personal_text(
    window: WebviewWindow,
    photo_id: String,
    expected_revision: i64,
    text: String,
) -> Result<GalleryPhotoDetails, PublicError> {
    edit_annotation(window, photo_id, expected_revision, move |library, id| {
        library.set_personal_text(id, expected_revision, &text)
    })
    .await
}

async fn edit_annotation(
    window: WebviewWindow,
    photo_id: String,
    expected_revision: i64,
    edit: impl FnOnce(&Library, &str) -> io::Result<GalleryPhotoDetails> + Send + 'static,
) -> Result<GalleryPhotoDetails, PublicError> {
    if !photo_finder::frontend_contract::is_photo_id(&photo_id) || expected_revision < 0 {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    with_library(window, move |library| {
        edit(library, &photo_id).map_err(|error| match error.kind() {
            io::ErrorKind::WouldBlock => PublicError::from_code("REVISION_CONFLICT"),
            io::ErrorKind::NotFound => PublicError::from_code("INVALID_REQUEST"),
            _ => io_error(error),
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use photo_finder::frontend_contract::SearchResponse;
    use std::collections::BTreeSet;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    #[test]
    fn get_job_decodes_the_monitor_request_and_returns_correlated_errors() {
        let decode = |version, params| {
            let request: Request = serde_json::from_value(json!({
                "version": version, "id": "refresh-1", "params": params
            }))
            .unwrap();
            request.job_id()
        };
        assert_eq!(
            decode(1, json!({"job_id":"job_1"})).ok().as_deref(),
            Some("job_1")
        );
        for (version, params, code) in [
            (2, json!({"job_id":"job_1"}), "VERSION_MISMATCH"),
            (1, json!({}), "INVALID_REQUEST"),
            (1, json!({"job_id":"a/b"}), "INVALID_REQUEST"),
            (
                1,
                json!({"job_id":"job_1","source_id":"album"}),
                "INVALID_REQUEST",
            ),
        ] {
            let error = decode(version, params).err().unwrap();
            let reply = command_response("refresh-1".into(), Err(error));
            assert_eq!(reply["version"], 1);
            assert_eq!(reply["id"], "refresh-1");
            assert_eq!(reply["error"]["code"], code);
            assert!(reply.get("result").is_none());
        }
    }

    #[test]
    fn image_analysis_diagnostics_log_only_safe_correlated_fields() {
        for (feature, code) in [
            ("objects.analyze", "SOURCE_OFFLINE"),
            ("faces.analyze", "PREVIEW_UNREADABLE"),
            ("faces.analyze", "FACE_RUNTIME_MISSING"),
            ("faces.analyze", "YUNET_WEIGHTS_MISSING"),
        ] {
            let error = PublicError::from_code(code);
            let line = analysis_error_line(feature, &error);
            assert_eq!(
                line,
                format!(
                    "ANALYSIS_ERROR feature={feature} code={code} correlation={}",
                    error.correlation_id()
                )
            );
        }
    }

    #[test]
    fn closing_gallery_releases_profile_and_prevents_restart() {
        let profile = std::env::temp_dir().join(format!("gallery-exit-{}", uuid::Uuid::new_v4()));
        let gallery = Gallery::default();
        let library = gallery.library(&profile, |_| {}).ok().unwrap();
        let observed = Arc::downgrade(&library);
        let reopened = gallery.library(&profile, |_| {}).ok().unwrap();
        assert!(Arc::ptr_eq(&library, &reopened));
        drop((library, reopened));
        gallery.shutdown();
        assert!(observed.upgrade().is_none());
        assert!(gallery.library(&profile, |_| {}).is_err());
        gallery.shutdown();
        std::fs::remove_dir_all(profile).unwrap();
    }

    #[test]
    #[ignore = "profil isolé préparé par seed_face_webview_catalog"]
    fn opening_gallery_queues_the_seeded_face_album() {
        let case = std::env::var("PHOTO_FINDER_WEBVIEW_CASE").unwrap();
        let suffix = case.strip_prefix("int014").unwrap();
        assert_eq!(suffix.len(), 32);
        assert!(suffix.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let profile = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
            .join(format!("io.github.mandrakx.{case}"));
        let seed = Library::open(&profile).unwrap();
        use photo_finder_catalog::JobState;
        let jobs = |library: &Library, state| {
            library
                .reader()
                .unwrap()
                .jobs_by_state(state, None, NonZeroU16::MAX)
                .unwrap()
        };
        assert!(jobs(&seed, JobState::Queued).is_empty());
        drop(seed);

        let gallery = Gallery::default();
        let library = gallery.library(&profile, |_| {}).ok().unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let completed = jobs(&library, JobState::Completed);
            let failed = jobs(&library, JobState::Failed);
            if completed.len() + failed.len() == 3 {
                assert_eq!(
                    completed.len(),
                    2,
                    "le portrait et le témoin vide doivent aboutir"
                );
                assert!(completed
                    .iter()
                    .chain(&failed)
                    .all(|job| job.spec.source_id == "fixtures"
                        && job.spec.operation == "faces"
                        && job.attempts == 1));
                break;
            }
            assert!(Instant::now() < deadline, "rattrapage facial inachevé");
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(library);
        gallery.shutdown();
        let reopened = Library::open(&profile).unwrap();
        let source = std::env::temp_dir().join(case).join("photos-recette");
        let files = reopened
            .reader()
            .unwrap()
            .indexed_files("fixtures", source.to_str().unwrap())
            .unwrap();
        assert_eq!(files.len(), 3);
        for entry in files {
            let count = reopened
                .face_detections(&entry.file.photo_id)
                .ok()
                .unwrap()
                .map(|result| json!(result)["faces"].as_array().unwrap().len());
            match entry.file.relative_path.as_str() {
                "visage-groupe.jpg" => assert_eq!(count, Some(2)),
                "visage-vide.jpg" => assert_eq!(count, Some(0)),
                "visage-illisible.jpg" => assert_eq!(count, None),
                _ => panic!("copie inattendue"),
            }
        }
    }

    #[test]
    #[ignore = "copies Apollo et ISS dans PHOTO_FINDER_U03_COPIES, ExifTool et YuNet adjacents"]
    fn importing_album_wakes_open_gallery() {
        use photo_finder_catalog::JobState;
        let source = PathBuf::from(std::env::var_os("PHOTO_FINDER_U03_COPIES").unwrap());
        let profile = std::env::temp_dir().join(format!("gallery-import-{}", uuid::Uuid::new_v4()));
        let gallery = Gallery::default();
        let (send, receive) = std::sync::mpsc::channel();
        let library = gallery
            .library(&profile, move |job| {
                send.send(progress_payload(job)).unwrap();
            })
            .ok()
            .unwrap();
        let mut registry = RootRegistry::new(&[&profile], &[]).unwrap();
        let identity = registry
            .prepare_local_source(&source)
            .unwrap()
            .catalog_key();
        // Finish the startup scan on the empty catalogue before adding the album.
        if let GalleryState::Open(open) = &mut *gallery.current.lock().unwrap() {
            open.producer.take().unwrap().join().unwrap();
        }
        let import = |id| {
            import_selected(&library, id, &source, &identity)
                .unwrap_or_else(|e| panic!("{}", e.code()))
        };
        assert_eq!(import("album").created, 2);
        let mut reader = library.reader().unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        let completed = loop {
            let jobs = reader
                .jobs_by_state(JobState::Completed, None, NonZeroU16::MAX)
                .unwrap();
            if jobs.len() == 2 {
                break jobs;
            }
            assert!(
                reader
                    .jobs_by_state(JobState::Failed, None, NonZeroU16::MIN)
                    .unwrap()
                    .is_empty(),
                "échec de l’analyse"
            );
            assert!(
                Instant::now() < deadline,
                "le consommateur ne termine pas le nouvel album"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(completed
            .iter()
            .all(|job| job.attempts == 1 && job.spec.source_id == "album"));
        let events: Vec<_> = (0..6)
            .map(|_| receive.recv_timeout(Duration::from_secs(5)).unwrap())
            .collect();
        for job in &completed {
            let read = || job_snapshot(&library, &job.spec.job_id).ok().unwrap();
            let expected = json!({
                "version":1, "job_id":job.spec.job_id, "source_id":"album",
                "sequence":job.sequence, "state":"completed", "stage":job.checkpoint.stage.as_str(),
                "completed":1, "failed":0, "total":1
            });
            let observed: Vec<_> = events
                .iter()
                .filter(|e| e["job_id"] == job.spec.job_id)
                .collect();
            let mut running = expected.clone();
            running["state"] = json!("running");
            running["completed"] = json!(0);
            running["sequence"] = json!(job.sequence - 1);
            let mut queued = running.clone();
            queued["state"] = json!("queued");
            queued["sequence"] = json!(job.sequence - 2);
            assert_eq!(observed, vec![&queued, &running, &expected]);
            assert_eq!(read(), expected);
            assert_eq!(read(), expected);
        }
        assert_eq!(
            job_snapshot(&library, "absent").err().unwrap().code(),
            "INVALID_REQUEST"
        );
        assert_eq!(import("alias").unchanged, 2);
        assert!(receive.try_recv().is_err());
        assert_eq!(
            reader
                .jobs_by_state(JobState::Completed, None, NonZeroU16::MAX)
                .unwrap(),
            completed
        );
        assert!(reader.next_background_job("faces").unwrap().is_none());
        let files = reader
            .indexed_files("album", source.to_str().unwrap())
            .unwrap();
        assert_eq!(files.len(), 2);
        for entry in files {
            let result = library
                .face_detections(&entry.file.photo_id)
                .ok()
                .unwrap()
                .unwrap();
            if entry.file.relative_path == "S69-31739.jpg" {
                assert_eq!(json!(result)["faces"].as_array().unwrap().len(), 3);
            }
        }
        drop((reader, library));
        gallery.shutdown();
        std::fs::remove_dir_all(profile).unwrap();
    }

    fn root() -> PathBuf {
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_owned()
    }

    fn page(library: &Library, params: Value) -> Value {
        let request: Request =
            serde_json::from_value(json!({"version":1,"id":"recipe","params":params})).unwrap();
        let result = search_page(
            library,
            request
                .search()
                .unwrap_or_else(|_| panic!("invalid recipe request")),
        )
        .unwrap_or_else(|_| panic!("search failed"));
        assert!(SearchResponse::decode(
            json!({"version":1,"id":"recipe","result":result}),
            "recipe"
        )
        .is_ok());
        result
    }

    #[test]
    fn availability_requires_a_matching_local_root_and_a_safe_file() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let mut registry = RootRegistry::new(&[], &[]).unwrap();
        let identity = registry
            .prepare_local_source(&fixtures)
            .unwrap()
            .catalog_key();
        let locate = |key: Vec<u8>, name: &str| {
            Some((fixtures.to_str().unwrap().to_owned(), key, name.to_owned()))
        };
        let mut check = AvailabilityCheck::default();
        assert_eq!(check.for_location(None), "source_offline");
        assert_eq!(
            check.for_location(locate(vec![0], "exiftool-qualification.jpg")),
            "source_offline"
        );
        assert_eq!(
            check.for_location(locate(
                identity.clone(),
                "../fixtures/exiftool-qualification.jpg"
            )),
            "source_offline"
        );
        assert_eq!(
            check.for_location(locate(identity.clone(), "absent.jpg")),
            "missing"
        );
        assert_eq!(
            check.for_location(locate(identity, "exiftool-qualification.jpg")),
            "available"
        );
        assert_eq!(check.roots.len(), 2);
    }

    #[test]
    fn command_errors_redact_private_paths_and_keep_the_safety_code() {
        let unsafe_path = io::Error::new(io::ErrorKind::PermissionDenied, "chemin-prive");
        let error = json!(io_error(unsafe_path));
        assert_eq!(error["code"], "UNSAFE_DESTINATION");
        assert_eq!(error["retryable"], false);
        assert!(!error.to_string().contains("chemin-prive"));
    }

    #[test]
    #[cfg(windows)]
    #[ignore = "requires the local ExifTool worker runtime next to the test executable"]
    fn import_with_read_issue_reports_verified_move() {
        use std::{fs, process::Command};

        let base = tempfile::tempdir().unwrap();
        let source = base.path().join("source");
        let profile = base.path().join("profile");
        fs::create_dir(&source).unwrap();
        let original = source.join("avant.jpg");
        let renamed = source.join("apres.jpg");
        let mismatched = source.join("png.jpg");
        fs::write(
            &original,
            include_bytes!("../tests/fixtures/exiftool-qualification.jpg"),
        )
        .unwrap();
        let target = base.path().join("target");
        fs::create_dir(&target).unwrap();
        fs::copy(&original, target.join("hors-perimetre.jpg")).unwrap();
        let library = Arc::new(Library::open(&profile).unwrap());
        let mut registry = RootRegistry::new(&[&profile], &[]).unwrap();
        let identity = registry
            .prepare_local_source(&source)
            .unwrap()
            .catalog_key();
        let import = || {
            import_selected(&library, "synthetic", &source, &identity)
                .unwrap_or_else(|e| panic!("{}", json!(e)))
        };
        assert_eq!(
            library
                .import("synthetic", &source, &identity)
                .unwrap()
                .created,
            1
        );
        let photos = || {
            let mut reader = library.reader().unwrap();
            reader
                .indexed_files("synthetic", source.to_str().unwrap())
                .unwrap()
        };
        let photo_id = photos()[0].file.photo_id.clone();

        // Simulate an external rename and new entries, only in the synthetic fixture.
        fs::rename(&original, &renamed).unwrap();
        let png = hex::decode(concat!(
            "89504e470d0a1a0a0000000d4948445200000001000000010804000000b51c0c02",
            "0000000b4944415478da6364f80f00010501012718e3660000000049454e44ae426082"
        ))
        .unwrap();
        fs::write(&mismatched, png).unwrap();
        let output = Command::new("cmd.exe")
            .args(["/d", "/c", "mklink", "/j", "alias", "..\\target"])
            .current_dir(&source)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let snapshot = || {
            let mut entries: Vec<_> = fs::read_dir(&source)
                .unwrap()
                .map(|entry| {
                    let entry = entry.unwrap();
                    let metadata = fs::symlink_metadata(entry.path()).unwrap();
                    let bytes = metadata.is_file().then(|| fs::read(entry.path()).unwrap());
                    (
                        entry.file_name(),
                        metadata.modified().unwrap(),
                        metadata.permissions().readonly(),
                        bytes,
                    )
                })
                .collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            entries
        };
        let before = snapshot();
        let report = import();
        assert_eq!(
            (
                report.created,
                report.moved,
                report.issues,
                report.interrupted
            ),
            (0, 1, 1, false)
        );
        let files = photos();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file.photo_id, photo_id);
        assert_eq!(files[0].file.relative_path, "apres.jpg");
        let deadline = Instant::now() + Duration::from_secs(5);
        while library.thumbnail_cache(None).unwrap().entries == 0 {
            assert!(
                Instant::now() < deadline,
                "préchargement absent après l’import"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        let repeat = import();
        assert_eq!((repeat.unchanged, repeat.moved, repeat.issues), (1, 0, 1));
        assert_eq!(snapshot(), before);
        eprintln!("{}", json!(report));
    }

    #[test]
    #[ignore = "qualify-exiftool.ps1 -Gallery, fresh synthetic profile and isolated worker runtime"]
    fn qualify_local_import() {
        let source = root().join("source");
        let profile = root().join("profile");
        assert!(!profile.exists());
        let library = Arc::new(Library::open(&profile).unwrap());
        let mut registry = RootRegistry::new(&[&profile], &[]).unwrap();
        let identity = registry
            .prepare_local_source(&source)
            .unwrap()
            .catalog_key();
        let started = Instant::now();
        std::thread::scope(|scope| {
            let scan = scope.spawn(|| import_selected(&library, "synthetic", &source, &identity));
            let mut first = None;
            while !scan.is_finished() {
                let result = page(&library, json!({"query":"Appareil","limit":100}));
                let count = result["items"].as_array().unwrap().len();
                if count > 0 && count < 36 && first.is_none() {
                    first = Some(started.elapsed());
                    eprintln!(
                        "Premier lot consultable {count}/36 à {:.3} s",
                        started.elapsed().as_secs_f64()
                    );
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let report = scan
                .join()
                .unwrap()
                .unwrap_or_else(|error| panic!("{}", json!(error)));
            assert_eq!((report.created, report.issues), (36, 0));
            assert!(
                first.is_some(),
                "first batch must be searchable during import"
            );
        });
        eprintln!(
            "Import natif 36 copies consultables en {:.3} s",
            started.elapsed().as_secs_f64()
        );
        verify_catalog(&library);
    }

    #[test]
    #[ignore = "qualify-exiftool.ps1 -Gallery after the import process exits"]
    fn qualify_restarted_catalog() {
        assert!(root().join("profile").join("catalog-files-v1").is_file());
        let library = Library::open(&root().join("profile")).unwrap();
        verify_catalog(&library);
    }

    fn verify_catalog(library: &Library) {
        for (text, count) in [("", 36), ("Appareil", 36), ("ete", 36), ("fixture.jpg", 1)] {
            let result = page(library, json!({"query":text,"limit":100}));
            assert_eq!(result["items"].as_array().unwrap().len(), count);
        }
        let punctuation = page(library, json!({"query":"! ? *","limit":100}));
        assert!(punctuation["items"].as_array().unwrap().is_empty());
        let filtered = page(
            library,
            json!({"visual_text":"fixture","filters":{"person_ids":[],"place_id":null,"dates":null,"objects":["Été"]},"limit":10}),
        );
        assert_eq!(filtered["items"].as_array().unwrap().len(), 1);
        let prefix = page(
            library,
            json!({"visual_text":"","filters":{"person_ids":[],"objects":["Ét"]},"limit":10}),
        );
        assert!(prefix["items"].as_array().unwrap().is_empty());
        let item = &filtered["items"][0];
        assert_eq!(item["availability"], "available");
        let details = lookup_photo(library, item["photo_id"].as_str().unwrap())
            .unwrap_or_else(|_| panic!("missing recipe photo"));
        assert_eq!(details.photo.name, "fixture.jpg");
        assert_eq!(details.photo.model.as_deref(), Some("Appareil"));
        assert!(details.imported_keywords.contains(&"Été".to_string()));
        let mut ids = BTreeSet::new();
        let mut cursor = Value::Null;
        loop {
            let result = page(library, json!({"query":"","limit":7,"cursor":cursor}));
            for item in result["items"].as_array().unwrap() {
                assert!(ids.insert(item["photo_id"].as_str().unwrap().to_owned()));
            }
            cursor = result["next_cursor"].clone();
            if cursor.is_null() {
                break;
            }
        }
        assert_eq!(ids.len(), 36);
    }
}
