//! Minimal WAV handling: mono 16-bit PCM encoding, and decoding of
//! 8/16/24-bit PCM and 32-bit float WAV (mono or stereo, downmixed).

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

/// Errors produced while decoding a WAV file.
#[derive(Clone, Debug, PartialEq)]
pub enum WavError {
    NotRiff,
    NotWave,
    MissingFmt,
    MissingData,
    UnsupportedFormat(u16),
    UnsupportedBits(u16),
    Truncated,
}

impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WavError::NotRiff => write!(f, "not a RIFF file"),
            WavError::NotWave => write!(f, "not a WAVE file"),
            WavError::MissingFmt => write!(f, "missing fmt chunk"),
            WavError::MissingData => write!(f, "missing data chunk"),
            WavError::UnsupportedFormat(fmt) => write!(f, "unsupported WAV format {fmt} (need PCM or float)"),
            WavError::UnsupportedBits(bits) => write!(f, "unsupported WAV bit depth {bits}"),
            WavError::Truncated => write!(f, "truncated WAV file"),
        }
    }
}

impl std::error::Error for WavError {}

/// A decoded WAV file: mono `f32` samples plus its source sample rate.
#[derive(Clone, Debug, PartialEq)]
pub struct WavData {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Decodes WAV bytes into mono samples. Multi-channel files are downmixed
/// by averaging channels. Supports PCM at 8/16/24 bits and 32-bit float.
pub fn decode_wav(bytes: &[u8]) -> Result<WavData, WavError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" {
        return Err(WavError::NotRiff);
    }
    if &bytes[8..12] != b"WAVE" {
        return Err(WavError::NotWave);
    }
    let mut fmt: Option<(u16, u16, u32, u16)> = None; // (format, channels, rate, bits)
    let mut data: Option<&[u8]> = None;
    let mut offset = 12usize;
    while offset + 8 <= bytes.len() {
        let id = &bytes[offset..offset + 4];
        let size = u32::from_le_bytes([bytes[offset + 4], bytes[offset + 5], bytes[offset + 6], bytes[offset + 7]]) as usize;
        let start = offset + 8;
        let end = start.checked_add(size).ok_or(WavError::Truncated)?;
        if end > bytes.len() {
            return Err(WavError::Truncated);
        }
        match id {
            b"fmt " if size >= 16 => {
                let chunk = &bytes[start..end];
                fmt = Some((
                    u16::from_le_bytes([chunk[0], chunk[1]]),
                    u16::from_le_bytes([chunk[2], chunk[3]]),
                    u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]),
                    u16::from_le_bytes([chunk[14], chunk[15]]),
                ));
            }
            b"data" => data = Some(&bytes[start..end]),
            _ => {}
        }
        // Chunks are padded to even sizes.
        offset = end + (size % 2);
    }
    let (format, channels, sample_rate, bits) = fmt.ok_or(WavError::MissingFmt)?;
    let data = data.ok_or(WavError::MissingData)?;
    if channels == 0 {
        return Err(WavError::UnsupportedFormat(format));
    }
    let bytes_per_sample = match (format, bits) {
        (1, 8) => 1,
        (1, 16) => 2,
        (1, 24) => 3,
        (3, 32) => 4,
        (1, _) => return Err(WavError::UnsupportedBits(bits)),
        (3, _) => return Err(WavError::UnsupportedBits(bits)),
        (other, _) => return Err(WavError::UnsupportedFormat(other)),
    };
    let frame_bytes = bytes_per_sample * channels as usize;
    let frames = data.len() / frame_bytes;
    let mut samples = Vec::with_capacity(frames);
    for frame in 0..frames {
        let mut sum = 0.0f32;
        for ch in 0..channels as usize {
            let at = frame * frame_bytes + ch * bytes_per_sample;
            let b = &data[at..at + bytes_per_sample];
            let v = match (format, bits) {
                (1, 8) => (b[0] as f32 - 128.0) / 128.0,
                (1, 16) => i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
                (1, 24) => {
                    let raw = b[0] as i32 | ((b[1] as i32) << 8) | ((b[2] as i32) << 16);
                    let signed = if raw & 0x800000 != 0 { raw - 0x1000000 } else { raw };
                    signed as f32 / 8388608.0
                }
                _ => f32::from_le_bytes([b[0], b[1], b[2], b[3]]).clamp(-1.0, 1.0),
            };
            sum += v;
        }
        samples.push(sum / channels as f32);
    }
    Ok(WavData { samples, sample_rate, channels })
}

/// Loads and decodes a WAV file from disk.
pub fn load_wav(path: &std::path::Path) -> Result<WavData, std::io::Error> {
    let bytes = std::fs::read(path)?;
    decode_wav(&bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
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
    fn decode_roundtrips_encoder_output() {
        let original = vec![0.0f32, 0.5, -0.5, 1.0, -1.0];
        let decoded = decode_wav(&wav_bytes(&original, 8000)).unwrap();
        assert_eq!(decoded.sample_rate, 8000);
        assert_eq!(decoded.channels, 1);
        assert_eq!(decoded.samples.len(), original.len());
        for (a, b) in decoded.samples.iter().zip(&original) {
            // 16-bit quantization: within 2 LSB of the original.
            assert!((a - b).abs() < 2.0 / 32768.0, "{a} vs {b}");
        }
    }

    #[test]
    fn decode_downmixes_stereo() {
        // Hand-built stereo PCM16: frames (L=16384,R=0) and (L=-16384,R=16384).
        let mut buf = Vec::new();
        buf.extend_from_slice(b"RIFF");
        buf.extend_from_slice(&44u32.to_le_bytes());
        buf.extend_from_slice(b"WAVEfmt ");
        buf.extend_from_slice(&16u32.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes());
        buf.extend_from_slice(&2u16.to_le_bytes());
        buf.extend_from_slice(&8000u32.to_le_bytes());
        buf.extend_from_slice(&32000u32.to_le_bytes());
        buf.extend_from_slice(&4u16.to_le_bytes());
        buf.extend_from_slice(&16u16.to_le_bytes());
        buf.extend_from_slice(b"data");
        buf.extend_from_slice(&8u32.to_le_bytes());
        for v in [16384i16, 0, -16384, 16384] {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        let decoded = decode_wav(&buf).unwrap();
        assert_eq!(decoded.channels, 2);
        assert_eq!(decoded.samples.len(), 2);
        assert!((decoded.samples[0] - 0.25).abs() < 1e-6);
        assert!((decoded.samples[1] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn decode_rejects_garbage() {
        assert_eq!(decode_wav(b"nope"), Err(WavError::NotRiff));
        assert_eq!(decode_wav(b"RIFX....WAVE"), Err(WavError::NotRiff));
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