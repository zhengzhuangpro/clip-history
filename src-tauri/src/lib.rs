mod clipboard;
mod commands;
mod config;
#[cfg(target_os = "macos")]
mod dock;
mod db;
mod shortcut;
mod tray;

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::Manager;
use tauri_plugin_autostart::ManagerExt;

use db::DbState;

pub(crate) static QUITTING: AtomicBool = AtomicBool::new(false);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None::<Vec<&str>>,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .register_uri_scheme_protocol("clipimg", |ctx, request| {
            let pool = {
                let state = ctx.app_handle().state::<DbState>();
                let x = state.0.lock().unwrap().clone(); x
            };
            let path = request.uri().path().trim_start_matches('/').to_string();
            let id: i64 = path.parse().unwrap_or(-1);
            match db::get_image_blob(&pool, id) {
                Ok(Some((blob, fmt))) => {
                    let mime = match fmt.as_deref() {
                        Some("jpeg") | Some("jpg") => "image/jpeg",
                        Some("gif") => "image/gif",
                        Some("webp") => "image/webp",
                        _ => "image/png",
                    };
                    tauri::http::Response::builder()
                        .header("Content-Type", mime)
                        .header("Access-Control-Allow-Origin", "*")
                        .body(blob)
                        .unwrap()
                }
                _ => tauri::http::Response::builder()
                    .status(404)
                    .body(vec![])
                    .unwrap(),
            }
        })
        .setup(|app| {
            let pool = db::init_pool(app.handle())?;
            app.manage(DbState(std::sync::Mutex::new(pool.clone())));

            // macOS native menu bar
            tray::build_app_menu(app)?;

            // System tray icon and menu
            let tray = tray::create_tray(app)?;
            app.manage(tray::TrayState(tray));

            // Populate tray menu with existing history
            tray::rebuild_tray_menu(app.handle())?;

            // Register global shortcut from DB config
            {
                let state = app.state::<DbState>();
                let pool = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
                shortcut::register_shortcut(app.handle(), &pool)?;
            }

            // Auto-start based on DB config
            {
                let state = app.state::<DbState>();
                let pool = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
                let auto_start = config::get_config_value(&pool, "auto_start")?
                    .map(|v| v == "true")
                    .unwrap_or(true);
                if auto_start {
                    app.autolaunch().enable().ok();
                }
            }

            // Start clipboard listener
            clipboard::listener::start_clipboard_listener(app.handle().clone(), pool);

            // Hide dock icon at startup since window starts hidden
            #[cfg(target_os = "macos")]
            dock::hide_dock_icon();

            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                if QUITTING.load(Ordering::SeqCst) {
                    return;
                }
                if window.label() != "main" {
                    return;
                }
                api.prevent_close();
                let _ = window.hide();
                #[cfg(target_os = "macos")]
                dock::hide_dock_icon();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::history::get_history,
            commands::history::search_history,
            commands::history::copy_to_clipboard,
            commands::history::delete_history_item,
            commands::history::clear_history,
            commands::history::toggle_pin,
            commands::history::get_clip_item,
            commands::history::get_image_base64,
            commands::config::get_config,
            commands::config::set_config,
            commands::config::update_shortcut,
            commands::config::clear_shortcuts,
            commands::app::hide_app,
            commands::app::open_image_preview,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
