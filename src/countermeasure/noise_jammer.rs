use ndarray::Array1;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Normal};

use crate::models::countermeasure::{CmTechnique, JammingWaveform};

/// Generate barrage noise jamming waveform
pub fn generate_barrage_noise(
    bandwidth_mhz: f64,
    center_freq_mhz: f64,
    duration_us: f64,
    power_dbm: f64,
    sample_rate_mhz: f64,
    rng: &mut ChaCha8Rng,
) -> JammingWaveform {
    let n_samples = (duration_us * sample_rate_mhz) as usize;
    let normal = Normal::new(0.0, 1.0).unwrap();

    let samples_i = Array1::from_shape_fn(n_samples, |_| normal.sample(rng) as f32);
    let samples_q = Array1::from_shape_fn(n_samples, |_| normal.sample(rng) as f32);

    JammingWaveform {
        technique: CmTechnique::BarrageNoise,
        samples_i,
        samples_q,
        center_freq_mhz,
        bandwidth_mhz,
        duration_us,
        power_dbm,
        j_to_s_ratio_db: 6.0,
    }
}

/// Generate spot noise jamming waveform (narrowband)
pub fn generate_spot_noise(
    freq_mhz: f64,
    bandwidth_mhz: f64,
    duration_us: f64,
    power_dbm: f64,
    sample_rate_mhz: f64,
    rng: &mut ChaCha8Rng,
) -> JammingWaveform {
    let n_samples = (duration_us * sample_rate_mhz) as usize;
    let dt = 1.0 / (sample_rate_mhz * 1e6);
    let normal = Normal::new(0.0, 0.3).unwrap();

    // Carrier + narrow noise
    let samples_i = Array1::from_shape_fn(n_samples, |k| {
        let t = k as f64 * dt;
        let carrier = (2.0 * std::f64::consts::PI * freq_mhz * 1e6 * t).cos();
        (carrier + normal.sample(rng)) as f32
    });

    let samples_q = Array1::from_shape_fn(n_samples, |k| {
        let t = k as f64 * dt;
        let carrier = (2.0 * std::f64::consts::PI * freq_mhz * 1e6 * t).sin();
        (carrier + normal.sample(rng)) as f32
    });

    JammingWaveform {
        technique: CmTechnique::SpotNoise,
        samples_i,
        samples_q,
        center_freq_mhz: freq_mhz,
        bandwidth_mhz: bandwidth_mhz.min(5.0),
        duration_us,
        power_dbm,
        j_to_s_ratio_db: 10.0,
    }
}
