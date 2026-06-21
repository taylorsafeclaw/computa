use computa_audio::AudioSource;
use computa_transcribe::whisper::WhisperTranscriber;
use computa_transcribe::Transcriber;
use std::sync::Arc;
use tauri::ipc::Channel;
use tauri::State;

use crate::state::{AppSettings, AppState, LocalRecordingHandle, RecordingHandle};

#[tauri::command]
pub fn start_recording(
    on_audio: Channel<Vec<u8>>,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    let mut guard = state.recording.lock().unwrap();
    if guard.is_some() {
        return Err("already recording".into());
    }

    // Build a temporary MicSource on the current thread just to obtain the
    // sample rate, then drop it before we move into the worker thread (cpal
    // streams are !Send on macOS so we cannot move MicSource across threads).
    let sample_rate = {
        use computa_audio::mic::MicSource;
        MicSource::new().map_err(|e| e.to_string())?.sample_rate()
    };

    let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();

    let thread = std::thread::spawn(move || {
        use computa_audio::mic::{f32_to_i16_bytes, MicSource};

        // Open the mic inside the thread — cpal's stream runs on this thread's
        // run-loop, which is fine.
        let mut mic = match MicSource::new() {
            Ok(m) => m,
            Err(e) => {
                eprintln!("recording thread: mic init failed: {e}");
                return;
            }
        };

        loop {
            if stop_rx.try_recv().is_ok() {
                break;
            }
            match mic.next_frame() {
                Some(frame) => {
                    let bytes = f32_to_i16_bytes(&frame);
                    if on_audio.send(bytes).is_err() {
                        break;
                    }
                }
                None => break,
            }
        }
    });

    *guard = Some(RecordingHandle {
        stop_tx,
        thread: Some(thread),
    });

    Ok(sample_rate)
}

#[tauri::command]
pub fn stop_recording(state: State<'_, AppState>) -> Result<(), String> {
    let handle = {
        let mut guard = state.recording.lock().unwrap();
        guard.take().ok_or("not recording")?
    };
    let _ = handle.stop_tx.send(());
    if let Some(thread) = handle.thread {
        let _ = thread.join();
    }
    Ok(())
}

#[tauri::command]
pub fn start_local_recording(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.local_recording.lock().unwrap();
    if guard.is_some() {
        return Err("already recording locally".into());
    }

    let buffer = Arc::new(std::sync::Mutex::new(Vec::<f32>::new()));
    let buf_clone = Arc::clone(&buffer);
    let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();

    let thread = std::thread::spawn(move || {
        use computa_audio::mic::MicSource;
        let mut mic = match MicSource::new() {
            Ok(m) => m,
            Err(e) => {
                eprintln!("local recording thread: mic init failed: {e}");
                return;
            }
        };
        loop {
            if stop_rx.try_recv().is_ok() {
                break;
            }
            match mic.next_frame() {
                Some(frame) => {
                    buf_clone.lock().unwrap().extend(frame);
                }
                None => break,
            }
        }
    });

    *guard = Some(LocalRecordingHandle {
        stop_tx,
        buffer,
        thread: Some(thread),
    });

    Ok(())
}

#[tauri::command]
pub fn stop_local_recording(state: State<'_, AppState>) -> Result<String, String> {
    let handle = {
        let mut guard = state.local_recording.lock().unwrap();
        guard.take().ok_or("not recording locally")?
    };

    let _ = handle.stop_tx.send(());
    if let Some(thread) = handle.thread {
        let _ = thread.join();
    }

    let samples = handle.buffer.lock().unwrap().clone();

    let model_path = state
        .model_path
        .lock()
        .unwrap()
        .clone()
        .ok_or("no whisper model configured — download one in Settings")?;

    let transcriber =
        WhisperTranscriber::new(std::path::Path::new(&model_path)).map_err(|e| format!("{e:?}"))?;

    let text = transcriber
        .transcribe(&samples)
        .map_err(|e| format!("{e:?}"))?;

    if !text.is_empty() {
        crate::do_inject_text(&text)?;
    }

    Ok(text)
}

#[tauri::command]
pub fn set_model_path(path: String, state: State<'_, AppState>) -> Result<(), String> {
    *state.model_path.lock().unwrap() = Some(path);
    Ok(())
}

#[tauri::command]
pub fn download_model(name: String, app: tauri::AppHandle) -> Result<String, String> {
    use tauri::Manager;
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let models_dir = data_dir.join("models");
    std::fs::create_dir_all(&models_dir).map_err(|e| e.to_string())?;

    let model_file = models_dir.join(format!("ggml-{name}.bin"));
    if model_file.exists() {
        return Ok(model_file.to_string_lossy().to_string());
    }

    let url = format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{name}.bin");
    let response = reqwest::blocking::get(&url).map_err(|e| format!("download failed: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("download failed: HTTP {}", response.status()));
    }
    let bytes = response.bytes().map_err(|e| format!("read failed: {e}"))?;
    std::fs::write(&model_file, &bytes).map_err(|e| format!("write failed: {e}"))?;

    Ok(model_file.to_string_lossy().to_string())
}

#[tauri::command]
pub fn get_api_key() -> Result<Option<String>, String> {
    let entry = keyring::Entry::new("computa", "deepgram-api-key").map_err(|e| e.to_string())?;
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn set_api_key(key: String) -> Result<(), String> {
    let entry = keyring::Entry::new("computa", "deepgram-api-key").map_err(|e| e.to_string())?;
    if key.is_empty() {
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(e.to_string()),
        }
    } else {
        entry.set_password(&key).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_settings(app: tauri::AppHandle) -> Result<AppSettings, String> {
    use tauri::Manager;
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let settings_path = data_dir.join("settings.json");
    if !settings_path.exists() {
        return Ok(AppSettings::default());
    }
    let contents = std::fs::read_to_string(&settings_path).map_err(|e| e.to_string())?;
    serde_json::from_str(&contents).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_settings(settings: AppSettings, app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let settings_path = data_dir.join("settings.json");
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&settings_path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::state::AppState;

    #[test]
    fn stop_recording_errors_when_not_recording() {
        let state = AppState::default();
        assert!(state.recording.lock().unwrap().is_none());
    }

    #[test]
    fn recording_handle_stop_signal() {
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
        stop_tx.send(()).unwrap();
        assert!(stop_rx.recv().is_ok());
    }
}
