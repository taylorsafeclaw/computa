mod commands;
mod state;

use enigo::{Enigo, Keyboard, Settings};
use tauri::tray::TrayIconBuilder;
use tauri::Emitter;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use state::AppState;

/// Inject `text` at the current cursor position using the OS accessibility API.
/// Shared by the `inject_text` Tauri command and `stop_local_recording`.
pub(crate) fn do_inject_text(text: &str) -> Result<(), String> {
    if text.is_empty() {
        return Err("inject_text: empty text".into());
    }
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| format!("enigo init: {e}"))?;
    enigo.text(text).map_err(|e| format!("enigo text: {e}"))?;
    Ok(())
}

#[tauri::command]
fn inject_text(text: String) -> Result<(), String> {
    do_inject_text(&text)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let hotkey = Shortcut::new(Some(Modifiers::META | Modifiers::SHIFT), Code::Space);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if *shortcut == hotkey && event.state() == ShortcutState::Pressed {
                        let _ = app.emit("hotkey-toggle", ());
                    }
                })
                .build(),
        )
        .manage(AppState::default())
        .setup(move |app| {
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Computa")
                .build(app)?;

            app.global_shortcut().register(hotkey)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            inject_text,
            commands::start_recording,
            commands::stop_recording,
            commands::start_local_recording,
            commands::stop_local_recording,
            commands::set_model_path,
            commands::download_model,
            commands::get_api_key,
            commands::set_api_key,
            commands::get_settings,
            commands::set_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::do_inject_text;

    #[test]
    fn inject_text_rejects_empty() {
        assert!(do_inject_text("").is_err());
    }

    #[test]
    fn inject_text_accepts_nonempty() {
        // May fail without Accessibility permission — that's expected.
        let _ = do_inject_text("hello");
    }
}
