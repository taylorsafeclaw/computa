//! Transcription boundary for Computa.
//!
//! `WhisperTranscriber` provides local inference via whisper-rs with optional
//! Metal acceleration. `NullTranscriber` is a no-op placeholder for testing.

pub mod whisper;

/// Error returned by a [`Transcriber`].
#[derive(Debug, PartialEq, Eq)]
pub enum TranscribeError {
    /// The model or backend was not available.
    Unavailable,
}

/// Turns mono f32 PCM samples into text.
pub trait Transcriber {
    /// Transcribe the given samples (assumed 16 kHz mono) into text.
    fn transcribe(&self, samples: &[f32]) -> Result<String, TranscribeError>;
}

/// Placeholder transcriber that always returns an empty transcript.
pub struct NullTranscriber;

impl Transcriber for NullTranscriber {
    fn transcribe(&self, _samples: &[f32]) -> Result<String, TranscribeError> {
        Ok(String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_transcriber_returns_empty_string() {
        let t = NullTranscriber;
        assert_eq!(t.transcribe(&[0.0, 0.1, -0.1]), Ok(String::new()));
    }
}
