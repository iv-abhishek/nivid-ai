//! The window of Nivid. The page can call only the functions below. Everything they do is in the engine.

// No black console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use nivid_engine::desk::{BACKUP, Desk, Zeroizing};
use nivid_engine::storage::account;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, Url, WebviewWindow, WindowEvent};
use tauri_plugin_dialog::{DialogExt, FilePath};

/// The engine, or why it could not start.
type Shared = Arc<Mutex<Result<Desk, String>>>;

/// When the officer last asked to close the window, while the page has not answered.
#[derive(Default)]
struct Closing(Mutex<Option<Instant>>);

/// A page that does not answer for so long cannot save anything more.
const PATIENCE: Duration = Duration::from_secs(5);

/// Beside the folder of the app, not in it. The uninstaller of Windows can delete that one, and
/// with it every project.
const STORAGE: &str = "Nivid storage";

/// Only the page that came with the app. Nothing from the internet opens in this window.
fn ours(url: &Url) -> bool {
    let dev = cfg!(debug_assertions) && url.host_str() == Some("localhost");
    dev || url.scheme() == "tauri" || (url.scheme().starts_with("http") && url.host_str() == Some("tauri.localhost"))
}

fn start(app: &AppHandle) -> Result<Desk, String> {
    let places = app.path();
    let ours = places.resource_dir().map_err(|e| format!("The files of Nivid are not there: {e}"))?;
    let folder = places.local_data_dir().map_err(|e| format!("The folder for the storage is not there: {e}"))?;
    Desk::new(&ours.join("data"), &ours.join("licences"), &folder.join(STORAGE), Box::new(account()))
}

/// Runs work of the engine beside the window, so that the window never stands still.
async fn beside<T: Send + 'static>(desk: &Shared, work: impl FnOnce(&mut Desk) -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let desk = Arc::clone(desk);
    let done = tauri::async_runtime::spawn_blocking(move || {
        let mut desk = desk.lock().map_err(|_| "Nivid has stopped after an error. Close it and start it again. Your saved answers are still there.")?;
        desk.as_mut().map_err(|e| e.clone()).and_then(work)
    });
    done.await.unwrap_or_else(|_| Err("Something went wrong in Nivid. Close it and start it again. Your saved answers are still there.".into()))
}

/// The functions of the engine that a page may use, by name. The engine knows the list.
#[tauri::command]
async fn ask(desk: State<'_, Shared>, name: String, with: Value) -> Result<Value, String> {
    beside(&desk, move |d| d.call(json!({"name": name, "with": with}))).await
}

fn on_disk(chosen: FilePath) -> Result<PathBuf, String> {
    chosen.into_path().map_err(|_| "Choose a place on this computer.".into())
}

/// A kind of file that the officer can choose: its name and its endings.
type Kind<'a> = (&'a str, &'a [&'a str]);
const WORD: Kind = ("Word", &["docx"]);
const BACKUP_LABEL: &str = "Nivid";
const NO_WINDOW: &str = "The window for the file could not be opened.";

/// Asks where a new file goes. The second value: Windows has asked about replacing it.
async fn save_as(app: &AppHandle, window: &WebviewWindow, (label, endings): Kind<'_>, name: String, folder: Option<PathBuf>) -> Result<Option<(PathBuf, bool)>, String> {
    let mut ask = app.dialog().file().set_parent(window).add_filter(label, endings).set_file_name(name);
    if let Some(folder) = folder {
        ask = ask.set_directory(folder);
    }
    let chosen = tauri::async_runtime::spawn_blocking(move || ask.blocking_save_file()).await.map_err(|_| NO_WINDOW)?;
    let Some(chosen) = chosen else { return Ok(None) };
    let mut to = on_disk(chosen)?;
    // Windows has asked about the file that was chosen, but not about one with another name.
    let as_chosen = to.extension().is_some_and(|e| endings.iter().any(|x| e.eq_ignore_ascii_case(x)));
    if !as_chosen {
        to.as_mut_os_string().push(format!(".{}", endings[0]));
    }
    Ok(Some((to, as_chosen)))
}

/// Asks for a file that is there.
async fn choose(app: &AppHandle, window: &WebviewWindow, (label, endings): Kind<'_>) -> Result<Option<PathBuf>, String> {
    let ask = app.dialog().file().set_parent(window).add_filter(label, endings);
    let chosen = tauri::async_runtime::spawn_blocking(move || ask.blocking_pick_file()).await.map_err(|_| NO_WINDOW)?;
    chosen.map(on_disk).transpose()
}

/// Asks where the Word draft goes, and writes it there. Null: the officer chose nothing.
#[tauri::command]
async fn save_word(app: AppHandle, window: WebviewWindow, desk: State<'_, Shared>) -> Result<Value, String> {
    let name = beside(&desk, |d| Ok(d.file_name())).await?;
    let Some((to, replace)) = save_as(&app, &window, WORD, name, None).await? else { return Ok(Value::Null) };
    beside(&desk, move |d| d.save_word(&to, replace)).await
}

/// Asks for a Word file, and reads it. Null: the officer chose nothing.
#[tauri::command]
async fn choose_paper(app: AppHandle, window: WebviewWindow, desk: State<'_, Shared>) -> Result<Value, String> {
    let Some(from) = choose(&app, &window, WORD).await? else { return Ok(Value::Null) };
    beside(&desk, move |d| d.open_paper(&from)).await
}

/// Makes the next file from the open Word file, asks where it goes, and writes it there. It gives
/// what must be settled first, if something stops the public copy. Null: the officer chose nothing.
#[tauri::command]
async fn save_paper(app: AppHandle, window: WebviewWindow, desk: State<'_, Shared>, what: String, agreed: Vec<String>) -> Result<Value, String> {
    let (made, folder) = beside(&desk, move |d| Ok((d.make_paper(&what, &agreed)?, d.paper_folder()))).await?;
    let Some(name) = made["name"].as_str() else { return Ok(made) };
    let Some((to, replace)) = save_as(&app, &window, WORD, name.into(), folder).await? else { return Ok(Value::Null) };
    beside(&desk, move |d| d.write_paper(&to, replace)).await
}

/// Asks where the backup goes, and writes it there. Null: the officer chose nothing.
#[tauri::command]
async fn save_backup(app: AppHandle, window: WebviewWindow, desk: State<'_, Shared>, password: String, again: String, project: Option<String>) -> Result<Value, String> {
    let (password, again) = (Zeroizing::new(password), Zeroizing::new(again));
    let typed = (password.clone(), again.clone());
    let name = beside(&desk, move |d| d.backup_password(&typed.0, &typed.1).and_then(|()| d.backup_name())).await?;
    let Some((to, _)) = save_as(&app, &window, (BACKUP_LABEL, &[BACKUP]), name, None).await? else { return Ok(Value::Null) };
    beside(&desk, move |d| d.backup(&to, &password, &again, project.as_deref())).await
}

/// Asks for a backup. It is restored only when the page sends its password.
#[tauri::command]
async fn choose_backup(app: AppHandle, window: WebviewWindow, desk: State<'_, Shared>) -> Result<Value, String> {
    let Some(from) = choose(&app, &window, (BACKUP_LABEL, &[BACKUP])).await? else { return Ok(Value::Null) };
    beside(&desk, move |d| d.choose_backup(&from)).await
}

/// Asks for the picture of the logo, and keeps a copy of it. Null: the officer chose nothing.
#[tauri::command]
async fn choose_logo(app: AppHandle, window: WebviewWindow, desk: State<'_, Shared>) -> Result<Value, String> {
    let Some(from) = choose(&app, &window, ("PNG, JPEG", &["png", "jpg", "jpeg"])).await? else { return Ok(Value::Null) };
    beside(&desk, move |d| {
        // A picture of many gigabytes is not read into memory first.
        let size = std::fs::metadata(&from).map_err(|e| format!("The picture cannot be read: {}.", e.kind()))?.len();
        if size > 50 * 1024 * 1024 {
            return Err("The picture is too large.".into());
        }
        d.set_logo(&std::fs::read(&from).map_err(|e| format!("The picture cannot be read: {}.", e.kind()))?)
    })
    .await
}

/// The page has saved what was typed, or the officer wants to stay.
#[tauri::command]
fn close(window: WebviewWindow, closing: State<Closing>, stay: bool) -> Result<(), String> {
    *closing.0.lock().map_err(|e| e.to_string())? = None;
    if stay { Ok(()) } else { window.destroy().map_err(|e| e.to_string()) }
}

fn main() {
    let made = tauri::Builder::default()
        // The first one: a second start only brings the window to the front.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri::plugin::Builder::<tauri::Wry>::new("only-ours").on_navigation(|_, url| ours(url)).build())
        .manage(Closing::default())
        .setup(|app| {
            let desk: Shared = Arc::new(Mutex::new(start(app.handle())));
            app.manage(desk);
            Ok(())
        })
        .on_window_event(|window, event| {
            let WindowEvent::CloseRequested { api, .. } = event else { return };
            let closing = window.state::<Closing>();
            let Ok(mut since) = closing.0.lock() else { return };
            // The page first saves the field that the officer is typing in.
            if since.is_some_and(|t| t.elapsed() > PATIENCE) {
                return;
            }
            if window.emit("closing", ()).is_ok() {
                since.get_or_insert_with(Instant::now);
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![ask, save_word, choose_paper, save_paper, save_backup, choose_backup, choose_logo, close])
        .run(tauri::generate_context!());
    if made.is_err() {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_page_of_the_app_opens() {
        let opens = |u: &str| ours(&Url::parse(u).unwrap());
        assert!(opens("tauri://localhost/") && opens("http://tauri.localhost/index.html"));
        for other in ["https://example.com/", "http://tauri.localhost.example.com/", "file:///C:/x.html", "data:text/html,x"] {
            assert!(!opens(other), "{other}");
        }
    }
}
