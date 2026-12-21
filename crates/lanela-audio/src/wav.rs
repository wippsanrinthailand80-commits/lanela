//! Minimal mono 16-bit PCM WAV encoder.

/// Encodes `f32` samples (in `[-1, 1]`) as a mono 16-bit PCM WAV file.
pub fn wav_bytes(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let channels: u16 = 1;
    let bits: u16 = 16;
    let byte_rate = sample_rate * channels as u32 * (bits / 8) as u32;
    let block_align = channels * (bits / 8);
    let data_len = samples.len() as u32 * (bits / 8) as u32;

    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    // fmt chunk
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&bits.to_le_bytes());
    // data chunk
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        buf.extend_from_slice(&v.to_le_bytes());
    }
    buf
}

/// Writes `samples` to `path` as a mono 16-bit PCM WAV file.
pub fn write_wav(samples: &[f32], sample_rate: u32, path: &std::path::Path) -> std::io::Result<()> {
    std::fs::write(path, wav_bytes(samples, sample_rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_u32(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
    }

    #[test]
    fn header_fields_are_correct() {
        let samples = vec![0.0f32; 100];
        let wav = wav_bytes(&samples, 22_050);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(read_u32(&wav, 4), 36 + 200); // riff size
        assert_eq!(read_u32(&wav, 16), 16); // fmt chunk size
        assert_eq!(wav[20], 1); // PCM
        assert_eq!(wav[22], 1); // mono
        assert_eq!(read_u32(&wav, 24), 22_050);
        assert_eq!(read_u32(&wav, 28), 22_050 * 2); // byte rate
        assert_eq!(wav[32], 2); // block align
        assert_eq!(wav[34], 16); // bits
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(read_u32(&wav, 40), 200);
        assert_eq!(wav.len(), 44 + 200);
    }

    #[test]
    fn samples_encode_as_signed_16_bit() {
        let wav = wav_bytes(&[1.0, -1.0, 0.0], 8000);
        let s0 = i16::from_le_bytes([wav[44], wav[45]]);
        let s1 = i16::from_le_bytes([wav[46], wav[47]]);
        let s2 = i16::from_le_bytes([wav[48], wav[49]]);
        assert_eq!(s0, i16::MAX);
        assert_eq!(s1, -i16::MAX);
        assert_eq!(s2, 0);
    }

    #[test]
    fn write_wav_creates_file() {
        let dir = std::env::temp_dir().join("lanela_audio_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("tone.wav");
        write_wav(&[0.0, 0.5, -0.5], 8000, &path).unwrap();
        let meta = std::fs::metadata(&path).unwrap();
        assert_eq!(meta.len(), 44 + 6);
        std::fs::remove_file(&path).ok();
    }
}