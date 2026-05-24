use ndarray::Array1;
use std::f64::consts::PI;

use crate::models::countermeasure::{CmTechnique, JammingWaveform};
use crate::models::signal::Pdw;

/// Range Gate Pull-Off: replay pulse with progressively increasing delay
pub fn generate_rgpo(
    threat_pdw: &Pdw,
    pull_rate_us_per_s: f64,
    duration_us: f64,
    sample_rate_mhz: f64,
) -> JammingWaveform {
    let n_samples = (duration_us * sample_rate_mhz) as usize;
    let dt = 1.0 / (sample_rate_mhz * 1e6);
    let freq_hz = threat_pdw.frequency_mhz * 1e6;

    let mut samples_i = Array1::zeros(n_samples);
    let mut samples_q = Array1::zeros(n_samples);

    for k in 0..n_samples {
        let t = k as f64 * dt;
        // Time-varying delay that increases linearly
        let delay_us = pull_rate_us_per_s * t;
        let delayed_t = t - delay_us * 1e-6;

        if delayed_t >= 0.0 {
            let phase = 2.0 * PI * freq_hz * delayed_t;
            // Amplitude starts high then decreases (to lure range gate then release)
            let amplitude = (1.0 - t / (duration_us * 1e-6)).max(0.0);
            samples_i[k] = (phase.cos() * amplitude) as f32;
            samples_q[k] = (phase.sin() * amplitude) as f32;
        }
    }

    JammingWaveform {
        technique: CmTechnique::DeceptiveRGPO,
        samples_i,
        samples_q,
        center_freq_mhz: threat_pdw.frequency_mhz,
        bandwidth_mhz: threat_pdw.bandwidth_mhz,
        duration_us,
        power_dbm: threat_pdw.amplitude_dbm + 10.0,
        j_to_s_ratio_db: 10.0,
    }
}

/// Velocity Gate Pull-Off: add progressive Doppler shift
pub fn generate_vgpo(
    threat_pdw: &Pdw,
    doppler_rate_hz_per_s: f64,
    duration_us: f64,
    sample_rate_mhz: f64,
) -> JammingWaveform {
    let n_samples = (duration_us * sample_rate_mhz) as usize;
    let dt = 1.0 / (sample_rate_mhz * 1e6);
    let base_freq_hz = threat_pdw.frequency_mhz * 1e6;

    let mut samples_i = Array1::zeros(n_samples);
    let mut samples_q = Array1::zeros(n_samples);

    for k in 0..n_samples {
        let t = k as f64 * dt;
        // Time-varying Doppler shift
        let doppler_hz = doppler_rate_hz_per_s * t;
        let freq_hz = base_freq_hz + doppler_hz;
        let phase = 2.0 * PI * freq_hz * t;
        let amplitude = (1.0 - 0.3 * t / (duration_us * 1e-6)).max(0.5);
        samples_i[k] = (phase.cos() * amplitude) as f32;
        samples_q[k] = (phase.sin() * amplitude) as f32;
    }

    JammingWaveform {
        technique: CmTechnique::DeceptiveVGPO,
        samples_i,
        samples_q,
        center_freq_mhz: threat_pdw.frequency_mhz,
        bandwidth_mhz: threat_pdw.bandwidth_mhz + 1.0,
        duration_us,
        power_dbm: threat_pdw.amplitude_dbm + 8.0,
        j_to_s_ratio_db: 8.0,
    }
}
