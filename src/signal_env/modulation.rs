use ndarray::Array1;
use std::f64::consts::PI;

pub fn generate_simple_pulse(
    pw_us: f64,
    freq_mhz: f64,
    sample_rate_mhz: f64,
) -> (Array1<f64>, Array1<f64>) {
    let n_samples = (pw_us * sample_rate_mhz) as usize;
    let dt = 1.0 / (sample_rate_mhz * 1e6);
    let freq_hz = freq_mhz * 1e6;

    let mut i_samples = Array1::zeros(n_samples);
    let mut q_samples = Array1::zeros(n_samples);

    for k in 0..n_samples {
        let t = k as f64 * dt;
        let phase = 2.0 * PI * freq_hz * t;
        i_samples[k] = phase.cos();
        q_samples[k] = phase.sin();
    }

    (i_samples, q_samples)
}

pub fn generate_lfm_chirp(
    pw_us: f64,
    f_start_mhz: f64,
    f_end_mhz: f64,
    sample_rate_mhz: f64,
) -> (Array1<f64>, Array1<f64>) {
    let n_samples = (pw_us * sample_rate_mhz) as usize;
    let dt = 1.0 / (sample_rate_mhz * 1e6);
    let f0 = f_start_mhz * 1e6;
    let f1 = f_end_mhz * 1e6;
    let duration = pw_us * 1e-6;
    let chirp_rate = (f1 - f0) / duration;

    let mut i_samples = Array1::zeros(n_samples);
    let mut q_samples = Array1::zeros(n_samples);

    for k in 0..n_samples {
        let t = k as f64 * dt;
        let phase = 2.0 * PI * (f0 * t + 0.5 * chirp_rate * t * t);
        i_samples[k] = phase.cos();
        q_samples[k] = phase.sin();
    }

    (i_samples, q_samples)
}

pub fn generate_barker_coded(
    pw_us: f64,
    freq_mhz: f64,
    code_length: usize,
    sample_rate_mhz: f64,
) -> (Array1<f64>, Array1<f64>) {
    let barker_codes: &[i8] = match code_length {
        7 => &[1, 1, 1, -1, -1, 1, -1],
        11 => &[1, 1, 1, -1, -1, -1, 1, -1, -1, 1, -1],
        13 => &[1, 1, 1, 1, 1, -1, -1, 1, 1, -1, 1, -1, 1],
        _ => &[1, 1, 1, -1, -1, 1, -1],
    };

    let n_samples = (pw_us * sample_rate_mhz) as usize;
    let dt = 1.0 / (sample_rate_mhz * 1e6);
    let freq_hz = freq_mhz * 1e6;
    let chip_samples = n_samples / barker_codes.len();

    let mut i_samples = Array1::zeros(n_samples);
    let mut q_samples = Array1::zeros(n_samples);

    for k in 0..n_samples {
        let t = k as f64 * dt;
        let chip_idx = (k / chip_samples).min(barker_codes.len() - 1);
        let phase_shift = if barker_codes[chip_idx] < 0 { PI } else { 0.0 };
        let phase = 2.0 * PI * freq_hz * t + phase_shift;
        i_samples[k] = phase.cos();
        q_samples[k] = phase.sin();
    }

    (i_samples, q_samples)
}

pub fn generate_freq_hopping(
    dwell_us: f64,
    freqs_mhz: &[f64],
    sample_rate_mhz: f64,
) -> (Array1<f64>, Array1<f64>) {
    let hop_samples = (dwell_us * sample_rate_mhz) as usize;
    let total_samples = hop_samples * freqs_mhz.len();
    let dt = 1.0 / (sample_rate_mhz * 1e6);

    let mut i_samples = Array1::zeros(total_samples);
    let mut q_samples = Array1::zeros(total_samples);

    for (hop_idx, &freq_mhz) in freqs_mhz.iter().enumerate() {
        let freq_hz = freq_mhz * 1e6;
        let offset = hop_idx * hop_samples;
        for k in 0..hop_samples {
            let t = k as f64 * dt;
            let phase = 2.0 * PI * freq_hz * t;
            i_samples[offset + k] = phase.cos();
            q_samples[offset + k] = phase.sin();
        }
    }

    (i_samples, q_samples)
}
