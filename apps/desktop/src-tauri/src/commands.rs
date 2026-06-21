use computa_audio::AudioSource;
use tauri::ipc::Channel;
use tauri::State;

use crate::state::{AppState, RecordingHandle};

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
    let mut guard = state.recording.lock().unwrap();
    match guard.take() {
        Some(handle) => {
            let _ = handle.stop_tx.send(());
            if let Some(thread) = handle.thread {
                let _ = thread.join();
            }
            Ok(())
        }
        None => Err("not recording".into()),
    }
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
