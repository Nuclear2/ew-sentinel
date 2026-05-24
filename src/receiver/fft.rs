use ndarray::Array2;
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::PI;

use crate::models::signal::{IqCapture, Spectrogram};

fn hanning_window(size: usize) -> Vec<f64> {
    (0..size)
        .map(|n| 0.5 * (1.0 - (2.0 * PI * n as f64 / (size - 1) as f64).cos()))
        .collect()
}

/// Compute STFT spectrogram from IQ capture
pub fn compute_spectrogram(capture: &IqCapture, fft_size: usize, hop_size: usize) -> Spectrogram {
    let n_samples = capture.samples_i.len();
    let window = hanning_window(fft_size);

    let n_frames = if n_samples > fft_size {
        (n_samples - fft_size) / hop_size + 1
    } else {
        1
    };

    let mut data = Array2::<f32>::zeros((n_frames, fft_size));
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(fft_size);

    for frame in 0..n_frames {
        let start = frame * hop_size;

        let mut buffer: Vec<Complex<f64>> = (0..fft_size)
            .map(|k| {
                let idx = start + k;
                if idx < n_samples {
                    Complex::new(
                        capture.samples_i[idx] * window[k],
                        capture.samples_q[idx] * window[k],
                    )
                } else {
                    Complex::new(0.0, 0.0)
                }
            })
            .collect();

        fft.process(&mut buffer);

        for k in 0..fft_size {
            let mag_sq = buffer[k].norm_sqr();
            data[[frame, k]] = (10.0 * (mag_sq / fft_size as f64).max(1e-20).log10()) as f32;
        }
    }

    let freq_res = capture.sample_rate_mhz / fft_size as f64;
    let time_res = hop_size as f64 / capture.sample_rate_mhz;

    Spectrogram {
        data,
        time_resolution_us: time_res,
        freq_resolution_mhz: freq_res,
        center_freq_mhz: capture.center_freq_mhz,
    }
}
