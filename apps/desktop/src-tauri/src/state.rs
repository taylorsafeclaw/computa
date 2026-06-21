use std::sync::Mutex;

pub enum Provider {
    Cloud,
    Local,
}

impl Default for Provider {
    fn default() -> Self {
        Provider::Cloud
    }
}

pub struct RecordingHandle {
    pub stop_tx: std::sync::mpsc::Sender<()>,
    pub thread: Option<std::thread::JoinHandle<()>>,
}

pub struct AppState {
    pub recording: Mutex<Option<RecordingHandle>>,
    pub provider: Mutex<Provider>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            recording: Mutex::new(None),
            provider: Mutex::new(Provider::default()),
        }
    }
}
