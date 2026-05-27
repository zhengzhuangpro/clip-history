use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn hide_app(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    #[cfg(target_os = "macos")]
    crate::dock::hide_dock_icon();
    Ok(())
}
