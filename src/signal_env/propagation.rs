use ndarray::Array1;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Normal};
use std::f64::consts::PI;

pub fn apply_path_loss(signal_i: &mut Array1<f64>, signal_q: &mut Array1<f64>, range_km: f64, freq_mhz: f64) {
    let freq_hz = freq_mhz * 1e6;
    let range_m = range_km * 1e3;
    // Free-space path loss in linear scale
    let fspl_linear = (4.0 * PI * range_m * freq_hz / 3e8).powi(2);
    let attenuation = 1.0 / fspl_linear.sqrt().max(1e-10);

    signal_i.mapv_inplace(|x| x * attenuation);
    signal_q.mapv_inplace(|x| x * attenuation);
}

pub fn add_awgn(signal_i: &mut Array1<f64>, signal_q: &mut Array1<f64>, snr_db: f64, rng: &mut ChaCha8Rng) {
    let signal_power: f64 = signal_i.iter().map(|x| x * x).sum::<f64>() / signal_i.len() as f64
        + signal_q.iter().map(|x| x * x).sum::<f64>() / signal_q.len() as f64;

    let noise_power = signal_power / (10.0_f64).powf(snr_db / 10.0);
    let noise_std = (noise_power / 2.0).sqrt();

    let normal = Normal::new(0.0, noise_std).unwrap_or(Normal::new(0.0, 1e-10).unwrap());

    for x in signal_i.iter_mut() {
        *x += normal.sample(rng);
    }
    for x in signal_q.iter_mut() {
        *x += normal.sample(rng);
    }
}

