#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use serde_json::{json, Map, Value};

#[derive(Deserialize)]
struct HealthRequest {
    version: u32,
    id: String,
    params: Map<String, Value>,
}

#[tauri::command]
async fn health_check(request: HealthRequest) -> Value {
    let (code, message) = if request.version != 1 {
        (
            "VERSION_MISMATCH",
            "Version de commande non prise en charge.",
        )
    } else if request.id.is_empty() || !request.params.is_empty() {
        (
            "INVALID_REQUEST",
            "La commande attend un identifiant et des paramètres vides.",
        )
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
        "error": {
            "code": code,
            "message": message,
            "retryable": false,
            "correlation_id": request.id
        }
    })
}

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![health_check])
        .run(tauri::generate_context!())
}
