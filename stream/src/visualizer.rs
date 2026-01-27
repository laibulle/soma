/// Audio visualizer that renders stereo samples into RGB video frames.
///
/// Produces a waveform + spectrum bar display with a dark lofi aesthetic.
use std::collections::VecDeque;

pub struct Visualizer {
    width: u32,
    height: u32,
    /// Rolling buffer of recent mono samples (mixed from stereo) for waveform display
    waveform_buf: VecDeque<f32>,
    /// Peak levels for spectrum-style bars (simple band energy)
    band_peaks: Vec<f32>,
}

// Color palette (lofi aesthetic)
const BG_R: u8 = 18;
const BG_G: u8 = 18;
const BG_B: u8 = 30;

/// Gradient colors for the bars (bottom to top)
const GRADIENT: [(u8, u8, u8); 5] = [
    (108, 92, 231),  // purple
    (99, 110, 250),  // indigo
    (72, 149, 239),  // blue
    (86, 207, 225),  // cyan
    (130, 233, 222), // teal
];

impl Visualizer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            waveform_buf: VecDeque::with_capacity(width as usize),
            band_peaks: vec![0.0; 32],
        }
    }

    /// Feed a batch of stereo interleaved f32 samples (left, right, left, right, ...).
    pub fn push_samples(&mut self, samples: &[f32]) {
        let max_len = self.width as usize;

        // Down-mix to mono and push into waveform buffer
        for pair in samples.chunks_exact(2) {
            let mono = (pair[0] + pair[1]) * 0.5;
            if self.waveform_buf.len() >= max_len {
                self.waveform_buf.pop_front();
            }
            self.waveform_buf.push_back(mono);
        }

        // Simple band energy: divide mono samples into bands, compute RMS per band
        let mono_samples: Vec<f32> = samples.chunks_exact(2).map(|p| (p[0] + p[1]) * 0.5).collect();
        let num_bands = self.band_peaks.len();
        let band_size = (mono_samples.len() / num_bands).max(1);

        for (i, peak) in self.band_peaks.iter_mut().enumerate() {
            let start = i * band_size;
            let end = ((i + 1) * band_size).min(mono_samples.len());
            if start < mono_samples.len() {
                let rms: f32 = mono_samples[start..end]
                    .iter()
                    .map(|s| s * s)
                    .sum::<f32>()
                    / (end - start) as f32;
                let rms = rms.sqrt();
                // Smooth decay
                *peak = peak.max(rms) * 0.92 + rms * 0.08;
            }
        }
    }

    /// Render the current state into an RGB pixel buffer (row-major, top-to-bottom).
    /// Returns a Vec<u8> of length width * height * 3.
    pub fn render_frame(&self) -> Vec<u8> {
        let w = self.width as usize;
        let h = self.height as usize;
        let mut buf = vec![0u8; w * h * 3];

        // Fill background
        for pixel in buf.chunks_exact_mut(3) {
            pixel[0] = BG_R;
            pixel[1] = BG_G;
            pixel[2] = BG_B;
        }

        // --- Draw spectrum bars in the bottom half ---
        let bar_region_h = h / 2;
        let bar_region_y = h / 2; // starts at vertical midpoint
        let num_bands = self.band_peaks.len();
        let bar_width = (w / num_bands).max(1);
        let gap = 2usize;

        for (i, &peak) in self.band_peaks.iter().enumerate() {
            let bar_h = ((peak * 4.0).clamp(0.0, 1.0) * bar_region_h as f32) as usize;
            let x_start = i * bar_width + gap;
            let x_end = ((i + 1) * bar_width).saturating_sub(gap).min(w);

            for dy in 0..bar_h {
                let y = bar_region_y + bar_region_h - 1 - dy;
                if y >= h {
                    continue;
                }

                // Gradient based on height ratio
                let t = dy as f32 / bar_region_h as f32;
                let (r, g, b) = gradient_color(t);

                for x in x_start..x_end {
                    let idx = (y * w + x) * 3;
                    buf[idx] = r;
                    buf[idx + 1] = g;
                    buf[idx + 2] = b;
                }
            }
        }

        // --- Draw waveform in the top half ---
        let wave_region_h = h / 2;
        let wave_center_y = wave_region_h / 2;

        if self.waveform_buf.len() >= 2 {
            let step = self.waveform_buf.len() as f32 / w as f32;
            let mut prev_y: Option<usize> = None;

            for x in 0..w {
                let idx = (x as f32 * step) as usize;
                let sample = self.waveform_buf.get(idx).copied().unwrap_or(0.0);
                let amplitude = (sample * wave_center_y as f32).clamp(
                    -(wave_center_y as f32),
                    wave_center_y as f32,
                );
                let y = (wave_center_y as f32 - amplitude) as usize;
                let y = y.min(wave_region_h - 1);

                // Draw line from prev_y to current y for smooth waveform
                if let Some(py) = prev_y {
                    let (y_min, y_max) = if py < y { (py, y) } else { (y, py) };
                    for yy in y_min..=y_max {
                        let t = yy as f32 / wave_region_h as f32;
                        let (r, g, b) = gradient_color(t);
                        let idx = (yy * w + x) * 3;
                        buf[idx] = r;
                        buf[idx + 1] = g;
                        buf[idx + 2] = b;
                    }
                }
                prev_y = Some(y);
            }
        }

        buf
    }
}

/// Interpolate through the GRADIENT palette at position t in [0, 1].
fn gradient_color(t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    let n = GRADIENT.len() - 1;
    let scaled = t * n as f32;
    let lo = (scaled as usize).min(n - 1);
    let hi = lo + 1;
    let frac = scaled - lo as f32;

    let (r1, g1, b1) = GRADIENT[lo];
    let (r2, g2, b2) = GRADIENT[hi];

    let lerp = |a: u8, b: u8| -> u8 { (a as f32 + (b as f32 - a as f32) * frac) as u8 };

    (lerp(r1, r2), lerp(g1, g2), lerp(b1, b2))
}
