#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod compression;
mod file_handler;
mod config;
mod models;

use tauri::Manager;
use file_handler::FileHandler;
use compression::CompressionEngine;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    file_handler: Arc<Mutex<FileHandler>>,
    compression_engine: Arc<Mutex<CompressionEngine>>,
}

#[tauri::command]
async fn select_folder() -> Result<String, String> {
    let path = tauri::api::dialog::blocking::folder_select(None)
        .map_err(|e| e.to_string())?;

    match path {
        Some(p) => Ok(p.to_string_lossy().to_string()),
        None => Err("No folder selected".to_string()),
    }
}

#[tauri::command]
async fn scan_files(folder: String, app_state: tauri::State<'_, AppState>) -> Result<Vec<models::MediaFile>, String> {
    let handler = app_state.file_handler.lock().unwrap();
    handler.scan_directory(&folder).map_err(|e| e.to_string())
}

#[tauri::command]
async fn compress_files(
    files: Vec<models::MediaFile>,
    settings: models::CompressionSettings,
    app_state: tauri::State<'_, AppState>,
) -> Result<Vec<models::CompressionResult>, String> {
    let engine = app_state.compression_engine.lock().unwrap();
    engine.compress_batch(files, settings).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_file_info(path: String) -> Result<models::FileInfo, String> {
    FileHandler::get_file_info(&path).map_err(|e| e.to_string())
}

fn main() {
    let app_state = AppState {
        file_handler: Arc::new(Mutex::new(FileHandler::new())),
        compression_engine: Arc::new(Mutex::new(CompressionEngine::new())),
    };

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            select_folder,
            scan_files,
            compress_files,
            get_file_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
