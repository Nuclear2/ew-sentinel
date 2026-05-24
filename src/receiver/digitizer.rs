use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Normal};

use crate::models::signal::IqCapture;

pub struct Digitizer {
    pub noise_figure_db: f64,
    pub adc_bits: u32,
}

impl Digitizer {
    pub fn new() -> Self {
        Self {
            noise_figure_db: 3.0,
            adc_bits: 14,
        }
    }

    /// Simulate ADC capture: add receiver noise, quantize
    pub fn process(&self, captures: &[IqCapture], rng: &mut ChaCha8Rng) -> Vec<IqCapture> {
        captures
            .iter()
            .map(|cap| {
                let mut i_out = cap.samples_i.clone();
                let mut q_out = cap.samples_q.clone();

                // Add receiver thermal noise
                let noise_power = 10.0_f64.powf(self.noise_figure_db / 10.0) * 1e-12;
                let noise_std = noise_power.sqrt();
                let normal = Normal::new(0.0, noise_std).unwrap();

                for x in i_out.iter_mut() {
                    *x += normal.sample(rng);
                }
                for x in q_out.iter_mut() {
                    *x += normal.sample(rng);
                }

                // ADC quantization
                let max_val = i_out.iter().chain(q_out.iter())
                    .map(|x| x.abs())
                    .fold(0.0_f64, f64::max)
                    .max(1e-15);

                let levels = (1 << self.adc_bits) as f64;
                let step = 2.0 * max_val / levels;

                for x in i_out.iter_mut() {
                    *x = (*x / step).round() * step;
                }
                for x in q_out.iter_mut() {
                    *x = (*x / step).round() * step;
                }

                IqCapture {
                    samples_i: i_out,
                    samples_q: q_out,
                    sample_rate_mhz: cap.sample_rate_mhz,
                    center_freq_mhz: cap.center_freq_mhz,
                    duration_us: cap.duration_us,
                    emitter_id: cap.emitter_id.clone(),
                }
            })
            .collect()
    }
}
