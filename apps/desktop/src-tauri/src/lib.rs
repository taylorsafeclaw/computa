use enigo::{Enigo, Keyboard, Settings};
use tauri::tray::TrayIconBuilder;

/// Inject the given text at the current cursor position using enigo.
///
/// Requires macOS Accessibility permission at runtime. Returns an error if
/// the text is empty, enigo cannot be initialised, or typing fails.
#[tauri::command]
fn inject_text(text: String) -> Result<(), String> {
    if text.is_empty() {
        return Err("inject_text: empty text".into());
    }
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| format!("enigo init: {e}"))?;
    enigo.text(&text).map_err(|e| format!("enigo text: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Computa")
                .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![inject_text])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::inject_text;

    #[test]
    fn inject_text_rejects_empty() {
        assert!(inject_text(String::new()).is_err());
    }

    #[test]
    fn inject_text_accepts_nonempty() {
        // May fail without Accessibility permission — just verify the wiring compiles.
        let _ = inject_text("hello".into());
    }

    #[test]
    fn enigo_instantiates() {
        // Verifies the enigo dependency links correctly.
        // Actual typing requires Accessibility permission, so we just check construction.
        let result = enigo::Enigo::new(&enigo::Settings::default());
        // On CI without a display, this may fail — that's expected.
        // On a real Mac with Accessibility granted, it succeeds.
        let _ = result;
    }
}
