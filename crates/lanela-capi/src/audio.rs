//! C ABI bindings for synthesizing audio to WAV files.

use lanela_audio::wav::write_wav;
use lanela_audio::{Sfx, Waveform};
use std::ffi::{c_char, c_int, CStr};
use std::path::Path;

/// Renders a synthesized tone to a mono 16-bit WAV file.
///
/// `waveform`: 0 sine, 1 square, 2 triangle, 3 saw, 4 noise.
/// Returns 1 on success, 0 on failure.
#[no_mangle]
pub extern "C" fn lanela_audio_tone_wav(
    waveform: u32,
    frequency: f32,
    duration: f32,
    volume: f32,
    sample_rate: u32,
    path: *const c_char,
) -> c_int {
    if path.is_null() {
        return 0;
    }
    let Ok(path_str) = unsafe { CStr::from_ptr(path) }.to_str() else { return 0 };
    let sfx = Sfx::new(Waveform::from_index(waveform), frequency, duration).with_volume(volume);
    let samples = sfx.render(sample_rate.max(1));
    match write_wav(&samples, sample_rate.max(1), Path::new(path_str)) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

/// Writes raw mono `f32` samples (in `[-1, 1]`) to a 16-bit WAV file.
/// Returns 1 on success, 0 on failure.
#[no_mangle]
pub extern "C" fn lanela_audio_write_wav(
    samples: *const f32,
    count: u32,
    sample_rate: u32,
    path: *const c_char,
) -> c_int {
    if path.is_null() || (count > 0 && samples.is_null()) {
        return 0;
    }
    let Ok(path_str) = unsafe { CStr::from_ptr(path) }.to_str() else { return 0 };
    let slice = if count == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(samples, count as usize) }
    };
    match write_wav(slice, sample_rate.max(1), Path::new(path_str)) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn tone_wav_and_raw_wav_write_files() {
        let dir = std::env::temp_dir().join("lanela_capi_audio_test");
        std::fs::create_dir_all(&dir).unwrap();

        let tone_path = dir.join("tone.wav");
        let cpath = CString::new(tone_path.to_str().unwrap()).unwrap();
        assert_eq!(lanela_audio_tone_wav(1, 440.0, 0.05, 0.5, 8000, cpath.as_ptr()), 1);
        let bytes = std::fs::read(&tone_path).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert!(bytes.len() > 44);

        let raw_path = dir.join("raw.wav");
        let craw = CString::new(raw_path.to_str().unwrap()).unwrap();
        let samples = [0.0f32, 0.5, -0.5, 1.0];
        assert_eq!(lanela_audio_write_wav(samples.as_ptr(), 4, 8000, craw.as_ptr()), 1);
        let bytes = std::fs::read(&raw_path).unwrap();
        assert_eq!(bytes.len(), 44 + 8);

        std::fs::remove_file(&tone_path).ok();
        std::fs::remove_file(&raw_path).ok();
    }
}