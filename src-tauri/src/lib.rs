mod edit;
mod editor;
mod error;
mod export;
mod protocol;
mod render;
mod search;
mod seen;
mod session;
mod settings;
mod watch;
mod workspace;

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

/// Paths given on the first launch. The front end takes them once it is listening,
/// because an event sent before then would be lost.
pub struct StartupPaths(pub Mutex<Vec<String>>);

#[derive(Serialize, Clone)]
struct FilesOpened {
    paths: Vec<String>,
}

#[tauri::command]
fn take_startup_paths(state: State<'_, StartupPaths>) -> Vec<String> {
    std::mem::take(&mut *state.0.lock().unwrap())
}

fn focus_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// The window may only show Readout's own pages. Links in documents open through the opener plugin,
/// so this only stops the app itself from being navigated away, losing unsaved edits.
fn allowed_navigation(url: &tauri::Url) -> bool {
    match url.scheme() {
        "tauri" => true,
        "http" | "https" => {
            url.host_str() == Some("tauri.localhost")
                // The dev server from build.devUrl, in `tauri dev` only.
                || (cfg!(debug_assertions) && url.host_str() == Some("localhost") && url.port() == Some(5173))
        }
        _ => url.as_str() == "about:blank",
    }
}

pub fn run() {
    let cwd = std::env::current_dir().unwrap_or_default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let startup = workspace::resolve_args(&args, &cwd);

    tauri::Builder::default()
        // Must be the first plugin. A second launch hands its paths to this process and exits.
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            let paths = workspace::resolve_args(
                args.get(1..).unwrap_or_default(),
                std::path::Path::new(&cwd),
            );
            let _ = app.emit("files-opened", FilesOpened { paths });
            focus_main(app);
        }))
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("nav-guard")
                .on_navigation(|_, url| allowed_navigation(url))
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .manage(StartupPaths(Mutex::new(startup)))
        .manage(settings::SettingsState(Mutex::new(None)))
        .manage(seen::SeenState(Mutex::new(None)))
        .manage(search::SearchState(Mutex::new(search::Index::default())))
        .manage(watch::WatchState(Mutex::new(None)))
        .manage(edit::OwnWrites(Mutex::new(Default::default())))
        .manage(edit::ExportGrant(Mutex::new(None)))
        .register_asynchronous_uri_scheme_protocol("readout-file", protocol::handle)
        .setup(|app| {
            seen::cleanup(app.handle());
            // The updater only acts when the front end calls check(); nothing runs at startup on its own.
            // It refuses to start without its config (endpoint and public key), so builds without one still run.
            if app.config().plugins.0.contains_key("updater") {
                app.handle()
                    .plugin(tauri_plugin_updater::Builder::new().build())?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            take_startup_paths,
            render::render_file,
            seen::mark_seen,
            workspace::list_dir,
            search::palette_query,
            settings::get_settings,
            settings::save_settings,
            session::load_session,
            session::save_session,
            editor::detect_editors,
            editor::open_in_editor,
            watch::update_watch,
            render::render_markdown,
            edit::read_source,
            edit::save_file,
            edit::toggle_task,
            edit::pick_export,
            edit::write_export,
            edit::write_export_bytes,
            export::print_pdf,
            search::search_text,
            search::list_tasks,
            seen::diff_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Readout");
}
