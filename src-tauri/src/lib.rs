#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rcompress_core::{
    CompressionEngine, CompressionPreset, CompressionResult, CompressionSettings, FileHandler,
    MediaFile, VideoCompressionEngine,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    file_handler: Arc<FileHandler>,
    compression_engine: Arc<CompressionEngine>,
    #[allow(dead_code)]
    video_engine: Arc<VideoCompressionEngine>,
}

#[tauri::command]
async fn scan_files(
    folder: String,
    app_state: tauri::State<'_, AppState>,
) -> Result<Vec<MediaFile>, String> {
    FileHandler::validate_path(&folder).map_err(|e| e.to_string())?;

    let handler = Arc::clone(&app_state.file_handler);
    tokio::task::spawn_blocking(move || handler.scan_directory(&folder))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn compress_files(
    files: Vec<MediaFile>,
    settings: CompressionSettings,
    app_state: tauri::State<'_, AppState>,
) -> Result<Vec<CompressionResult>, String> {
    if let Some(ref output_folder) = settings.output_folder {
        FileHandler::validate_output_path(output_folder).map_err(|e| e.to_string())?;
    }

    let engine = Arc::clone(&app_state.compression_engine);
    tokio::task::spawn_blocking(move || engine.compress_batch(files, &settings))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn select_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;

    let folder = app.dialog().file().blocking_pick_folder();
    Ok(folder.map(|p| p.to_string()))
}

#[tauri::command]
async fn get_presets() -> Result<Vec<CompressionPreset>, String> {
    Ok(CompressionPreset::all_presets())
}

#[tauri::command]
async fn cancel_compression(app_state: tauri::State<'_, AppState>) -> Result<(), String> {
    app_state.compression_engine.cancel();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState {
        file_handler: Arc::new(FileHandler::new()),
        compression_engine: Arc::new(CompressionEngine::new()),
        video_engine: Arc::new(VideoCompressionEngine::new()),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            scan_files,
            compress_files,
            get_presets,
            cancel_compression,
            select_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
