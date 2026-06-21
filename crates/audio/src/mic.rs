use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc;

/// Converts f32 PCM samples to little-endian i16 bytes for binary streaming.
pub fn f32_to_i16_bytes(samples: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let i = (clamped * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&i.to_le_bytes());
    }
    bytes
}

/// Downmixes interleaved multi-channel audio to mono by averaging channels.
pub fn downmix_to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels == 0 {
        return Vec::new();
    }
    interleaved
        .chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

#[derive(Debug)]
pub enum MicError {
    NoDevice,
    StreamError(String),
}

impl std::fmt::Display for MicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MicError::NoDevice => write!(f, "no audio input device found"),
            MicError::StreamError(e) => write!(f, "audio stream error: {e}"),
        }
    }
}

pub struct MicSource {
    sample_rate: u32,
    receiver: mpsc::Receiver<Vec<f32>>,
    _stream: cpal::Stream,
}

impl MicSource {
    pub fn new() -> Result<Self, MicError> {
        let host = cpal::default_host();
        let device = host.default_input_device().ok_or(MicError::NoDevice)?;
        let config = device
            .default_input_config()
            .map_err(|e| MicError::StreamError(e.to_string()))?;
        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let (sender, receiver) = mpsc::sync_channel::<Vec<f32>>(64);

        let stream = device
            .build_input_stream(
                &config.into(),
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let mono = if channels == 1 {
                        data.to_vec()
                    } else {
                        downmix_to_mono(data, channels)
                    };
                    let _ = sender.try_send(mono);
                },
                |err| eprintln!("audio input error: {err}"),
                None,
            )
            .map_err(|e| MicError::StreamError(e.to_string()))?;

        stream
            .play()
            .map_err(|e| MicError::StreamError(e.to_string()))?;

        Ok(MicSource {
            sample_rate,
            receiver,
            _stream: stream,
        })
    }
}

impl super::AudioSource for MicSource {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn next_frame(&mut self) -> Option<Vec<f32>> {
        self.receiver.recv().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f32_to_i16_bytes_converts_extremes() {
        let bytes = f32_to_i16_bytes(&[1.0, 0.0, -1.0]);
        assert_eq!(bytes.len(), 6); // 3 samples * 2 bytes
        let s0 = i16::from_le_bytes([bytes[0], bytes[1]]);
        let s1 = i16::from_le_bytes([bytes[2], bytes[3]]);
        let s2 = i16::from_le_bytes([bytes[4], bytes[5]]);
        assert_eq!(s0, i16::MAX);
        assert_eq!(s1, 0);
        assert!(s2 < -32000); // near i16::MIN
    }

    #[test]
    fn downmix_stereo_to_mono_averages_channels() {
        let stereo = [0.5f32, -0.5, 1.0, 0.0];
        let mono = downmix_to_mono(&stereo, 2);
        assert_eq!(mono.len(), 2);
        assert!((mono[0] - 0.0).abs() < 1e-6);
        assert!((mono[1] - 0.5).abs() < 1e-6);
    }
}
