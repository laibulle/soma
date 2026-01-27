use anyhow::{Context, Result};
use std::fs::File;
use std::path::Path;
use std::io::Cursor;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Loads an audio file from disk, decodes it, and resamples it to the target sample rate.
/// Returns interleaved stereo samples (L, R, L, R...).
pub fn load_audio_file<P: AsRef<Path>>(path: P, target_sample_rate: u32) -> Result<Vec<f32>> {
    let path = path.as_ref();
    let src = File::open(path).with_context(|| format!("Failed to open audio file: {:?}", path))?;
    let mss = MediaSourceStream::new(Box::new(src), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    decode_audio_source(mss, hint, target_sample_rate)
}

/// Loads an audio file from memory bytes, decodes it, and resamples it to the target sample rate.
/// Returns interleaved stereo samples (L, R, L, R...).
pub fn load_audio_from_bytes(data: &[u8], target_sample_rate: u32) -> Result<Vec<f32>> {
    let cursor = Cursor::new(data.to_vec());
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());

    let hint = Hint::new(); // No extension hint available from raw bytes usually, or we could pass it.
                            // Symphonia is usually good at guessing.

    decode_audio_source(mss, hint, target_sample_rate)
}

fn decode_audio_source(mss: MediaSourceStream, hint: Hint, target_sample_rate: u32) -> Result<Vec<f32>> {
    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &fmt_opts, &meta_opts)
        .context("Unsupported format")?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .context("No supported audio track found")?;

    let dec_opts: DecoderOptions = Default::default();
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &dec_opts)
        .context("Unsupported codec")?;

    let track_id = track.id;
    let mut samples: Vec<f32> = Vec::new();
    let mut sample_rate = 0;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(symphonia::core::errors::Error::IoError(_)) => break, // End of stream
            Err(e) => return Err(e.into()),
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                if sample_rate == 0 {
                    sample_rate = decoded.spec().rate;
                }

                let spec = *decoded.spec();
                let channels = spec.channels.count();
                let mut sample_buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
                sample_buf.copy_interleaved_ref(decoded);

                // Check channel count and convert to stereo if needed
                if channels == 1 {
                    // Mono to Stereo
                    for &s in sample_buf.samples() {
                        samples.push(s);
                        samples.push(s);
                    }
                } else if channels == 2 {
                    // Already Stereo
                    samples.extend_from_slice(sample_buf.samples());
                } else {
                    // Multichannel: Just take first two for now (or mixdown - simplified here)
                    for frame in sample_buf.samples().chunks(channels) {
                        samples.push(frame[0]);
                        samples.push(frame[1]);
                    }
                }
            }
            Err(symphonia::core::errors::Error::IoError(_)) => break,
            Err(e) => return Err(e.into()),
        }
    }

    if samples.is_empty() {
        return Ok(Vec::new());
    }

    // Resample if necessary
    if sample_rate != target_sample_rate && sample_rate > 0 {
        return resample_linear(&samples, sample_rate, target_sample_rate);
    }

    Ok(samples)
}

/// Simple linear resampling for stereo interleaved buffer
fn resample_linear(input: &[f32], from_rate: u32, to_rate: u32) -> Result<Vec<f32>> {
    let ratio = from_rate as f32 / to_rate as f32;
    let new_len = (input.len() as f32 / ratio / 2.0).ceil() as usize; // Stereo frames
    let mut output = Vec::with_capacity(new_len * 2);

    for i in 0..new_len {
        let old_idx_f = i as f32 * ratio;
        let old_idx_i = old_idx_f.floor() as usize;
        let frac = old_idx_f - old_idx_i as f32;

        let frame_idx = old_idx_i * 2;
        
        if frame_idx + 3 < input.len() {
            // Stereo interpolation
            let l0 = input[frame_idx];
            let r0 = input[frame_idx + 1];
            let l1 = input[frame_idx + 2];
            let r1 = input[frame_idx + 3];

            let new_l = l0 + (l1 - l0) * frac;
            let new_r = r0 + (r1 - r0) * frac;

            output.push(new_l);
            output.push(new_r);
        } else {
            // End of buffer, just copy last or zero
             if frame_idx < input.len() {
                output.push(input[frame_idx]);
                if frame_idx + 1 < input.len() {
                    output.push(input[frame_idx+1]);
                } else {
                     output.push(0.0);
                }
            }
        }
    }

    Ok(output)
}