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

#[tauri::command]
pub fn open_image_preview(app: AppHandle, id: i64, title: String) -> Result<(), String> {
    let label = format!("preview-{id}");

    if let Some(window) = app.get_webview_window(&label) {
        window.set_focus().ok();
        return Ok(());
    }

    tauri::WebviewWindowBuilder::new(
        &app,
        &label,
        tauri::WebviewUrl::App(std::path::PathBuf::from("/")),
    )
    .title(title)
    .inner_size(800.0, 600.0)
    .center()
    .resizable(true)
    .decorations(true)
    .build()
    .map_err(|e| format!("Failed to open preview window: {e}"))?;

    Ok(())
}
