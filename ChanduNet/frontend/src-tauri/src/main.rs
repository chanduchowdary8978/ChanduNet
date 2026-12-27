//! Dashboard shell: forwards JSON requests to Core over the named pipe.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::Value;
use tauri::Manager;

#[tauri::command]
async fn core_request(request: Value) -> Result<Value, String> {
    let reply = tauri::async_runtime::spawn_blocking(move || chandunet::ipc::call(&request))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|_| "core_unavailable".to_string())?;
    if reply["ok"].as_bool() == Some(true) {
        Ok(reply["data"].clone())
    } else {
        Err(reply["error"].as_str().unwrap_or("request failed").to_string())
    }
}

/// Starts Core; its mutex prevents duplicates.
#[tauri::command]
fn start_core() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::process::Command::new(exe.with_file_name("chandunet-core.exe"))
        .arg("--supervise")
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}

fn main() {
    // Recovery path when the hotkey is unavailable: opening the dashboard also starts Core.
    if chandunet::ipc::call(&serde_json::json!({ "cmd": "status" })).is_err() {
        let _ = start_core();
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![core_request, start_core])
        .run(tauri::generate_context!())
        .expect("failed to start the dashboard");
}
