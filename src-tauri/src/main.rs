#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use serde_json::{json, Map, Value};
use tauri::Manager;

mod diagnostics;
mod error;
mod folder_tree;
mod gallery;
mod import_preferences;
mod launch_profile;
mod source_selection;

use error::PublicError;

#[tauri::command]
async fn heic_available() -> bool {
    tauri::async_runtime::spawn_blocking(photo_finder_indexer::decode::heic_available)
        .await
        .unwrap_or(false)
}

#[derive(Deserialize)]
struct HealthRequest {
    version: u32,
    id: String,
    params: Map<String, Value>,
}

#[tauri::command]
async fn health_check(request: HealthRequest) -> Value {
    let code = if request.version != 1 {
        "VERSION_MISMATCH"
    } else if request.id.is_empty() || !request.params.is_empty() {
        "INVALID_REQUEST"
    } else {
        return json!({
            "version": 1,
            "id": request.id,
            "result": { "status": "ready" }
        });
    };

    json!({
        "version": 1,
        "id": request.id,
        "error": PublicError::from_code(code)
    })
}

fn main() -> tauri::Result<()> {
    let mut context = tauri::generate_context!();
    let mut args = std::env::args_os().skip(1).peekable();
    let inspect = args.next_if(|arg| arg == "--afficher-profil").is_some();
    if let Some(identifier) = launch_profile::recipe_identifier(args)? {
        context.config_mut().identifier = identifier;
    }
    let identifier = context.config().identifier.clone();
    if inspect {
        return launch_profile::print_profile(context.config()).map_err(Into::into);
    }
    diagnostics::install_panic_hook();
    diagnostics::start_session(&identifier);
    let result = tauri::Builder::default()
        .manage(gallery::Gallery::default())
        .manage(folder_tree::FolderIndexing::default())
        .invoke_handler(tauri::generate_handler![
            health_check,
            import_preferences::import_preferences,
            import_preferences::change_import_preferences,
            gallery::search,
            gallery::unfinished_face_jobs,
            gallery::unfinished_indexing_jobs,
            gallery::get_job,
            gallery::pause_job,
            gallery::run_scheduled_job_now,
            gallery::resume_job,
            gallery::photo_details,
            gallery::photo_object_state,
            gallery::analyze_photo_objects,
            gallery::photo_face_detections,
            gallery::set_open_photo,
            gallery::analyze_photo_faces,
            gallery::rescan_photo_faces,
            gallery::analyze_new_faces,
            gallery::rerun_face_matching,
            gallery::rebuild_face_references,
            gallery::assign_face_person,
            gallery::add_manual_face,
            gallery::hide_unconfirmed_face,
            gallery::assign_unknown_faces,
            gallery::person_merge_preview,
            gallery::merge_people,
            gallery::confirmed_group_portraits,
            gallery::split_person,
            gallery::rename_person,
            gallery::face_person_options,
            gallery::face_review_items,
            gallery::unknown_face_groups,
            gallery::edit_personal_tag,
            gallery::set_personal_text,
            gallery::photo_thumbnail,
            gallery::thumbnail_cache,
            gallery::face_schedule_wait,
            gallery::dispatched_job_wait,
            gallery::unknown_group_wait,
            gallery::background_schedule,
            gallery::save_background_schedule,
            gallery::photo_preview,
            heic_available,
            gallery::import_source,
            folder_tree::folder_roots,
            folder_tree::read_folder,
            folder_tree::folder_coverage,
            folder_tree::index_folders,
            folder_tree::folder_index_progress,
            source_selection::selected_folders,
            source_selection::choose_folder,
            source_selection::remove_folder,
        ])
        .setup(move |app| {
            let profile = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&profile)?;
            app.manage(import_preferences::Preferences::new(profile.clone()));
            diagnostics::initialize(&identifier, app.path().app_log_dir().ok());
            diagnostics::record(&format!(
                "APP_PROFILE identifier={identifier} root={}",
                profile.display()
            ));
            if let Some(window) = app.get_webview_window("main") {
                window.set_title(&format!("Photo Finder — {identifier}"))?;
                diagnostics::watch_webview(&window);
            }
            diagnostics::record("TAURI_SETUP_READY");
            Ok(())
        })
        .on_page_load(|webview, payload| {
            let event = match payload.event() {
                tauri::webview::PageLoadEvent::Started => "PAGE_LOAD_STARTED",
                tauri::webview::PageLoadEvent::Finished => "PAGE_LOAD_FINISHED",
            };
            let scheme = payload.url().scheme();
            let host = payload.url().host_str().unwrap_or("-");
            diagnostics::record(&format!(
                "{event} window={} scheme={scheme} host={host}",
                webview.label()
            ));
        })
        .build(context)?;
    result.run(|app, event| match event {
        tauri::RunEvent::Ready => diagnostics::record("EVENT_LOOP_READY"),
        tauri::RunEvent::Exit => {
            app.state::<gallery::Gallery>().shutdown();
            diagnostics::record("APP_EXIT_CLEAN");
        }
        _ => {}
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_check_preserves_the_request_id_and_uses_the_error_registry() {
        let response = tauri::async_runtime::block_on(health_check(HealthRequest {
            version: 2,
            id: "health-test".into(),
            params: Map::new(),
        }));
        assert_eq!(response["version"], 1);
        assert_eq!(response["id"], "health-test");
        assert!(response.get("result").is_none());
        assert_eq!(response["error"]["code"], "VERSION_MISMATCH");
        assert_eq!(response["error"]["retryable"], false);
        let id = response["error"]["correlation_id"].as_str().unwrap();
        assert!(uuid::Uuid::parse_str(id).is_ok());
    }
}
