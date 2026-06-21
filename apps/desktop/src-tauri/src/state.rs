use std::sync::{Arc, Mutex};

#[derive(Default)]
#[allow(dead_code)]
pub enum Provider {
    #[default]
    Cloud,
    Local,
}

pub struct RecordingHandle {
    pub stop_tx: std::sync::mpsc::Sender<()>,
    pub thread: Option<std::thread::JoinHandle<()>>,
}

pub struct LocalRecordingHandle {
    pub stop_tx: std::sync::mpsc::Sender<()>,
    pub buffer: Arc<Mutex<Vec<f32>>>,
    pub thread: Option<std::thread::JoinHandle<()>>,
}

pub struct AppState {
    pub recording: Mutex<Option<RecordingHandle>>,
    pub local_recording: Mutex<Option<LocalRecordingHandle>>,
    #[allow(dead_code)]
    pub provider: Mutex<Provider>,
    pub model_path: Mutex<Option<String>>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            recording: Mutex::new(None),
            local_recording: Mutex::new(None),
            provider: Mutex::new(Provider::default()),
            model_path: Mutex::new(None),
        }
    }
}
