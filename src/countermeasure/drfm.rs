use ndarray::Array1;
use std::f64::consts::PI;

use crate::models::countermeasure::{CmTechnique, JammingWaveform};
use crate::models::signal::IqCapture;

/// DRFM Repeat: store and replay captured waveform
pub fn generate_drfm_repeat(
    captured: &IqCapture,
    replay_count: u32,
    delay_us: f64,
    sample_rate_mhz: f64,
) -> JammingWaveform {
    let cap_len = captured.samples_i.len();
    let delay_samples = (delay_us * sample_rate_mhz) as usize;
    let total_len = (cap_len + delay_samples) * replay_count as usize;

    let mut samples_i = Array1::<f32>::zeros(total_len);
    let mut samples_q = Array1::<f32>::zeros(total_len);

    for rep in 0..replay_count as usize {
        let offset = rep * (cap_len + delay_samples) + delay_samples;
        for k in 0..cap_len {
            if offset + k < total_len {
                samples_i[offset + k] = captured.samples_i[k] as f32;
                samples_q[offset + k] = captured.samples_q[k] as f32;
            }
        }
    }

    let duration_us = total_len as f64 / sample_rate_mhz;

    JammingWaveform {
        technique: CmTechnique::DrfmRepeat,
        samples_i,
        samples_q,
        center_freq_mhz: captured.center_freq_mhz,
        bandwidth_mhz: captured.sample_rate_mhz / 2.0,
        duration_us,
        power_dbm: 0.0, // Will be set by caller
        j_to_s_ratio_db: 12.0,
    }
}

/// DRFM Modulated: replay with time-varying phase/amplitude modulation
pub fn generate_drfm_modulated(
    captured: &IqCapture,
    mod_freq_hz: f64,
    mod_depth: f64,
    sample_rate_mhz: f64,
) -> JammingWaveform {
    let n = captured.samples_i.len();
    let dt = 1.0 / (sample_rate_mhz * 1e6);

    let mut samples_i = Array1::<f32>::zeros(n);
    let mut samples_q = Array1::<f32>::zeros(n);

    for k in 0..n {
        let t = k as f64 * dt;
        // Amplitude modulation
        let am = 1.0 + mod_depth * (2.0 * PI * mod_freq_hz * t).sin();
        // Phase modulation
        let pm = mod_depth * 0.5 * (2.0 * PI * mod_freq_hz * t).cos();

        let orig_phase = (captured.samples_q[k]).atan2(captured.samples_i[k]);
        let orig_mag = (captured.samples_i[k].powi(2) + captured.samples_q[k].powi(2)).sqrt();

        let new_mag = orig_mag * am;
        let new_phase = orig_phase + pm;

        samples_i[k] = (new_mag * new_phase.cos()) as f32;
        samples_q[k] = (new_mag * new_phase.sin()) as f32;
    }

    let duration_us = n as f64 / sample_rate_mhz;

    JammingWaveform {
        technique: CmTechnique::DrfmModulated,
        samples_i,
        samples_q,
        center_freq_mhz: captured.center_freq_mhz,
        bandwidth_mhz: captured.sample_rate_mhz / 2.0 + mod_freq_hz / 1e6,
        duration_us,
        power_dbm: 0.0,
        j_to_s_ratio_db: 10.0,
    }
}
