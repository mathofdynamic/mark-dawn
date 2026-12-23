#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use mark_dawn_core::{self as core, Entry, FileData, Session, Written};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_window_state::StateFlags;

type Reply<T> = Result<T, String>;

fn text<T>(result: std::io::Result<T>) -> Reply<T> {
    result.map_err(|error| error.to_string())
}

/// Lets the reader show images stored next to a document, and nothing else on the disk.
fn allow_images(app: &AppHandle, document: &Path) {
    if let Some(folder) = document.parent() {
        let _ = app.asset_protocol_scope().allow_directory(folder, true);
    }
}

fn open(app: &AppHandle, path: &Path) -> Reply<FileData> {
    let file = text(core::read(path))?;
    allow_images(app, path);
    Ok(file)
}

#[tauri::command]
async fn read_file(app: AppHandle, path: PathBuf) -> Reply<FileData> {
    open(&app, &path)
}

#[tauri::command]
async fn write_file(app: AppHandle, path: PathBuf, text: String, encoding: String, eol: String, stamp: Option<String>) -> Reply<Written> {
    let written = core::write(&path, &text, &encoding, &eol, stamp.as_deref()).map_err(|error| error.to_string())?;
    allow_images(&app, &path);
    Ok(written)
}

#[tauri::command]
async fn file_stamp(path: PathBuf) -> Option<String> {
    core::file_stamp(&path).ok()
}

#[tauri::command]
async fn file_changed(path: PathBuf) -> Option<String> {
    core::change_mark(&path).ok()
}

#[tauri::command]
async fn import_image(document: PathBuf, source: PathBuf) -> Reply<String> {
    text(core::import_image(&document, &source))
}

/// The picture arrives as raw bytes; its names travel percent-encoded, since headers are ASCII.
#[tauri::command]
async fn save_image(request: tauri::ipc::Request<'_>) -> Reply<String> {
    let header = |name: &str| {
        let value = request.headers().get(name).and_then(|value| value.to_str().ok()).ok_or("Missing picture details")?;
        percent_encoding::percent_decode_str(value).decode_utf8().map(|value| value.into_owned()).map_err(|error| error.to_string())
    };
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("Expected picture data".into());
    };
    text(core::save_image(Path::new(&header("document")?), &header("name")?, bytes))
}

#[tauri::command]
async fn list_folder(path: PathBuf) -> Reply<Vec<Entry>> {
    text(core::list(&path))
}

fn session_path(app: &AppHandle) -> Reply<PathBuf> {
    app.path().app_data_dir().map(|dir| dir.join("session.json")).map_err(|error| error.to_string())
}

#[tauri::command]
async fn save_session(app: AppHandle, session: Session) -> Reply<()> {
    text(core::save_session(&session_path(&app)?, &session))
}

fn files_from(app: &AppHandle, args: impl IntoIterator<Item = String>, folder: &Path) -> Vec<FileData> {
    args.into_iter()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .filter_map(|arg| open(app, &folder.join(arg)).ok())
        .collect()
}

fn main() {
    tauri::Builder::default()
        // A second launch hands its file to the window that is already open.
        .plugin(tauri_plugin_single_instance::init(|app, args, folder| {
            let files = files_from(app, args, Path::new(&folder));
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
                let _ = window.emit("open-files", files);
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            read_file, write_file, file_stamp, file_changed, import_image, save_image, list_folder, save_session
        ])
        .setup(|app| {
            let handle = app.handle();
            let folder = std::env::current_dir().unwrap_or_default();
            // The first document travels with the page, so it is on screen without waiting for messages.
            let boot = serde_json::json!({
                "session": session_path(handle).ok().and_then(|path| core::load_session(&path)),
                "files": files_from(handle, std::env::args(), &folder),
            });
            // On small screens the first window must still fit; later sizes are remembered.
            let (width, height) = app.primary_monitor()?.map_or((1180.0, 800.0), |monitor| {
                let screen = monitor.size().to_logical::<f64>(monitor.scale_factor());
                ((screen.width - 60.0).min(1180.0), (screen.height - 120.0).min(800.0))
            });
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("mark-dawn")
                .inner_size(width, height)
                .center()
                .min_inner_size(420.0, 360.0)
                .initialization_script(format!("window.__BOOT__ = {boot}"))
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("mark-dawn could not start");
}
