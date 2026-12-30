// No black console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use nivid_engine::Data;
use nivid_engine::storage::Storage;
use std::path::Path;
use tauri::Manager;

/// Reads the rules that came with the app, makes a storage in a new folder, saves a made-up project and reads it back.
fn try_all(data: &Path, folder: &Path) -> Result<String, String> {
    let rules = Data::load(data)?.rules.len();
    let folder = folder.join(format!("trial-{}", nivid_engine::storage::new_id()?));
    let example = serde_json::json!({ "title": "Example project" });
    #[cfg(windows)]
    let guard = nivid_engine::storage::WindowsAccount;
    #[cfg(not(windows))]
    let guard = nivid_engine::storage::CodeOnly;
    let (mut store, _code) = Storage::create(&folder, &guard)?;
    let id = store.save_project(None, &example)?;
    drop(store);
    // On Windows, the account opens it again without the code. Elsewhere the code is needed.
    #[cfg(windows)]
    let store = Storage::open(&folder, &guard)?;
    #[cfg(not(windows))]
    let store = Storage::open_once(&folder, &_code)?;
    let same = store.project(&id)? == example;
    drop(store);
    std::fs::remove_dir_all(&folder).map_err(|e| e.kind().to_string())?;
    if !same {
        return Err("The project came back changed.".into());
    }
    Ok(format!("It works. Rules read: {rules}. A project was saved in the encrypted storage and read again."))
}

fn try_here(app: &tauri::AppHandle) -> Result<String, String> {
    let places = app.path();
    let data = places.resource_dir().map_err(|e| format!("The folder of the rules: {e}"))?.join("data");
    let own = places.app_local_data_dir().map_err(|e| format!("The folder of the storage: {e}"))?;
    try_all(&data, &own)
}

#[tauri::command]
fn trial(app: tauri::AppHandle) -> Result<String, String> {
    let result = try_here(&app);
    #[cfg(feature = "trial")]
    if let Some(to) = std::env::var_os("NIVID_TRIAL") {
        let _ = std::fs::write(to, format!("{result:?}"));
        app.exit(if result.is_ok() { 0 } else { 1 });
    }
    result
}

fn main() {
    tauri::Builder::default().invoke_handler(tauri::generate_handler![trial]).run(tauri::generate_context!()).expect("The window could not be opened");
}
