#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod native;
#[cfg(windows)]
mod previous;

use mark_dawn_core::{self as core, Entry, FileData, Session, Written};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{
    window::{Color, Effect, EffectsBuilder},
    AppHandle, Emitter, Manager, State, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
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

/// Milliseconds since 1970 at each step of starting; written out when MARK_DAWN_TIMING names a file.
#[derive(Clone, Copy, Default, serde::Serialize)]
struct Steps {
    main: u128,
    setup: u128,
    window: u128,
}

fn now() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis()
}

struct Start {
    warm: bool,
    steps: Mutex<Steps>,
}

#[tauri::command]
fn ready(app: AppHandle, start: State<'_, Start>, opened: f64, drawn: f64) {
    if start.warm {
        app.exit(0);
    } else if let Some(file) = std::env::var_os("MARK_DAWN_TIMING") {
        let steps = start.steps.lock().map(|steps| *steps).unwrap_or_default();
        let _ = std::fs::write(file, serde_json::json!({ "steps": steps, "opened": opened, "drawn": drawn }).to_string());
    }
}

/// Reopened tabs travel with the page. Beyond this size the page asks for the rest itself.
const TABS_WITH_PAGE: usize = 5 * 1024 * 1024;

fn tabs_on_disk(app: &AppHandle, session: &Session) -> HashMap<String, FileData> {
    let mut size = 0;
    let mut files = HashMap::new();
    for path in session.tabs.iter().filter_map(|tab| tab.path.as_ref()) {
        let length = std::fs::metadata(path).map_or(0, |info| info.len() as usize);
        if size + length > TABS_WITH_PAGE {
            continue;
        }
        if let Ok(file) = open(app, Path::new(path)) {
            size += length;
            files.insert(path.clone(), file);
        }
    }
    files
}

/// Black without opacity is what Windows treats as see-through. Left unset, the window stays white under the page.
const CLEAR: Color = Color(0, 0, 0, 0);

fn effect(material: &str) -> Option<Effect> {
    match material {
        "mica" => Some(Effect::Mica),
        "tabbed" => Some(Effect::Tabbed),
        "acrylic" => Some(Effect::Acrylic),
        _ => None,
    }
}

#[tauri::command]
fn backdrop(window: WebviewWindow, material: &str, scheme: Option<&str>) -> Reply<()> {
    let theme = scheme.map(|scheme| if scheme == "dark" { Theme::Dark } else { Theme::Light });
    window.set_theme(theme).map_err(|error| error.to_string())?;
    window.set_background_color(Some(CLEAR)).map_err(|error| error.to_string())?;
    let effects = effect(material).filter(|_| native::has_backdrop()).map(|effect| EffectsBuilder::new().effect(effect).build());
    window.set_effects(effects).map_err(|error| error.to_string())
}

#[tauri::command]
async fn fonts() -> Vec<String> {
    native::fonts()
}

#[tauri::command]
fn snap_layouts() {
    native::snap_layouts();
}

fn background(theme: &str) -> Color {
    match theme {
        "dark" => Color(0x20, 0x20, 0x20, 0xff),
        "sepia" => Color(0xe8, 0xdc, 0xc8, 0xff),
        _ => Color(0xf3, 0xf3, 0xf3, 0xff),
    }
}

fn main() {
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == "--remove-old") {
        std::process::exit(i32::from(previous::remove().is_err()));
    }
    let steps = Mutex::new(Steps { main: now(), ..Steps::default() });
    // The installer runs the app once like this, unseen, so Windows prepares its browser engine
    // during installation instead of on the first real start.
    let warm = std::env::args().any(|arg| arg == "--warm-up");
    let mut builder = tauri::Builder::default();
    if !warm {
        // A second launch hands its file to the window that is already open.
        builder = builder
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
            );
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Start { warm, steps })
        .invoke_handler(tauri::generate_handler![
            read_file, write_file, file_stamp, file_changed, import_image, save_image, list_folder, save_session, ready,
            backdrop, fonts, snap_layouts
        ])
        .setup(move |app| {
            if warm {
                WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                    .visible(false)
                    .skip_taskbar(true)
                    .focused(false)
                    .initialization_script("window.__BOOT__ = { warm: true }")
                    .build()?;
                // Never hold up the installer if the engine cannot start.
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(25));
                    handle.exit(0);
                });
                return Ok(());
            }
            if let Ok(mut steps) = app.state::<Start>().steps.lock() {
                steps.setup = now();
            }
            let handle = app.handle();
            let folder = std::env::current_dir().unwrap_or_default();
            let session = session_path(handle).ok().and_then(|path| core::load_session(&path));
            let theme = session.as_ref().map(|session| session.theme.clone()).unwrap_or_default();
            // A first start has no session yet and gets the Windows look with Mica.
            let material = session.as_ref().map_or("mica".to_owned(), |session| session.material.clone());
            let see_through = effect(&material).filter(|_| native::has_backdrop());
            // Documents travel with the page, so they are on screen without waiting for messages.
            let boot = serde_json::json!({
                "accent": native::accent(),
                "material": native::has_backdrop(),
                "disk": session.as_ref().map(|session| tabs_on_disk(handle, session)),
                "previous": if session.is_none() { app.path().data_dir().ok().and_then(|data| core::old_settings(&data)) } else { None },
                "session": session,
                "files": files_from(handle, std::env::args(), &folder),
                "timing": std::env::var_os("MARK_DAWN_TIMING").is_some(),
            });
            // On small screens the first window must still fit; later sizes are remembered.
            let (width, height) = app.primary_monitor()?.map_or((1180.0, 800.0), |monitor| {
                let screen = monitor.size().to_logical::<f64>(monitor.scale_factor());
                ((screen.width - 60.0).min(1180.0), (screen.height - 120.0).min(800.0))
            });
            let mut window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("mark-dawn")
                // The page draws the title bar; the shadow also gives the window its rounded corners.
                .decorations(false)
                .shadow(true)
                .transparent(true);
            window = match see_through {
                Some(effect) => window.background_color(CLEAR).effects(EffectsBuilder::new().effect(effect).build()),
                None => window.background_color(background(&theme)),
            };
            window
                .inner_size(width, height)
                .center()
                .min_inner_size(420.0, 360.0)
                .initialization_script(format!("window.__BOOT__ = {boot}"))
                .build()?;
            if let Ok(mut steps) = app.state::<Start>().steps.lock() {
                steps.window = now();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("mark-dawn could not start");
}
