/// FFmpeg subprocess encoder: pipes raw RGB video + PCM audio into RTMP.
///
/// Video frames are sent via stdin (rawvideo RGB24).
/// Audio samples are sent via a named FIFO (f32le stereo).
use anyhow::{Context, Result};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

pub struct StreamEncoder {
    ffmpeg: Option<Child>,
    video_pipe: Option<std::process::ChildStdin>,
    audio_pipe: Option<File>,
    audio_fifo_path: PathBuf,
    frame_size: usize,
}

impl StreamEncoder {
    pub fn new(
        rtmp_url: &str,
        width: u32,
        height: u32,
        fps: u32,
        sample_rate: u32,
    ) -> Result<Self> {
        let frame_size = (width * height * 3) as usize;

        // Named FIFO for audio input
        let audio_fifo_path =
            std::env::temp_dir().join(format!("soma_stream_audio_{}", std::process::id()));
        let fifo_str = audio_fifo_path
            .to_str()
            .context("Invalid temp path for FIFO")?;

        let _ = std::fs::remove_file(&audio_fifo_path);
        let status = Command::new("mkfifo")
            .arg(fifo_str)
            .status()
            .context("Failed to create audio FIFO (mkfifo)")?;
        if !status.success() {
            anyhow::bail!("mkfifo failed for {}", fifo_str);
        }

        // Spawn ffmpeg with two inputs:
        //   input 0: raw RGB24 video from stdin
        //   input 1: raw f32le stereo audio from the FIFO
        let mut ffmpeg = Command::new("ffmpeg")
            .arg("-y")
            .arg("-loglevel")
            .arg("warning")
            // -- video input --
            .args(["-f", "rawvideo"])
            .args(["-pixel_format", "rgb24"])
            .args(["-video_size", &format!("{}x{}", width, height)])
            .args(["-framerate", &fps.to_string()])
            .args(["-i", "pipe:0"])
            // -- audio input --
            .args(["-f", "f32le"])
            .args(["-ar", &sample_rate.to_string()])
            .args(["-ac", "2"])
            .args(["-i", fifo_str])
            // -- video encoding --
            .args(["-c:v", "libx264"])
            .args(["-preset", "ultrafast"])
            .args(["-tune", "zerolatency"])
            .args(["-b:v", "2500k"])
            .args(["-maxrate", "2500k"])
            .args(["-bufsize", "5000k"])
            .args(["-pix_fmt", "yuv420p"])
            .args(["-g", &(fps * 2).to_string()])
            // -- audio encoding --
            .args(["-c:a", "aac"])
            .args(["-b:a", "128k"])
            // -- output --
            .args(["-f", "flv"])
            .arg(rtmp_url)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .context("Failed to spawn ffmpeg — is it installed and in PATH?")?;

        let video_pipe = ffmpeg.stdin.take().context("Failed to get ffmpeg stdin")?;

        // Open the write end of the FIFO. This blocks until ffmpeg opens
        // the read end, which happens once ffmpeg starts processing inputs.
        let audio_pipe =
            File::create(&audio_fifo_path).context("Failed to open audio FIFO for writing")?;

        Ok(Self {
            ffmpeg: Some(ffmpeg),
            video_pipe: Some(video_pipe),
            audio_pipe: Some(audio_pipe),
            audio_fifo_path,
            frame_size,
        })
    }

    /// Write one RGB video frame (row-major, 3 bytes per pixel).
    pub fn encode_video_frame(&mut self, rgb_data: &[u8]) -> Result<()> {
        assert_eq!(rgb_data.len(), self.frame_size, "RGB frame size mismatch");
        self.video_pipe
            .as_mut()
            .context("Video pipe closed")?
            .write_all(rgb_data)
            .context("Failed to write video frame to ffmpeg")?;
        Ok(())
    }

    /// Write interleaved stereo f32 audio samples to the audio pipe.
    pub fn encode_audio_samples(&mut self, samples: &[f32]) -> Result<()> {
        let bytes: &[u8] =
            unsafe { std::slice::from_raw_parts(samples.as_ptr() as *const u8, samples.len() * 4) };
        self.audio_pipe
            .as_mut()
            .context("Audio pipe closed")?
            .write_all(bytes)
            .context("Failed to write audio samples to ffmpeg")?;
        Ok(())
    }

    /// Signal end-of-stream and wait for ffmpeg to finish.
    pub fn finish(&mut self) -> Result<()> {
        // Close pipes to send EOF
        self.video_pipe.take();
        self.audio_pipe.take();

        if let Some(mut child) = self.ffmpeg.take() {
            let status = child.wait().context("Failed to wait for ffmpeg")?;
            if !status.success() {
                anyhow::bail!("ffmpeg exited with status {}", status);
            }
        }

        let _ = std::fs::remove_file(&self.audio_fifo_path);
        Ok(())
    }
}

impl Drop for StreamEncoder {
    fn drop(&mut self) {
        self.video_pipe.take();
        self.audio_pipe.take();
        if let Some(mut child) = self.ffmpeg.take() {
            let _ = child.wait();
        }
        let _ = std::fs::remove_file(&self.audio_fifo_path);
    }
}
