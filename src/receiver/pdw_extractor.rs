use crate::models::signal::{IqCapture, ModulationType, Pdw};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use std::f64::consts::PI;

pub struct PdwExtractor;

impl PdwExtractor {
    /// Extract PDW from an IQ capture
    pub fn extract(capture: &IqCapture, sim_time_us: f64, rng: &mut ChaCha8Rng) -> Pdw {
        let n = capture.samples_i.len();

        // Estimate signal power (amplitude)
        let power: f64 = capture.samples_i.iter().zip(capture.samples_q.iter())
            .map(|(i, q)| i * i + q * q)
            .sum::<f64>() / n as f64;
        let amplitude_dbm = 10.0 * power.max(1e-20).log10() + 30.0; // convert to dBm

        // Estimate frequency from phase progression
        let freq_estimate = Self::estimate_frequency(capture);

        // Estimate bandwidth from spectral spread
        let bandwidth = Self::estimate_bandwidth(capture);

        // Classify intra-pulse modulation
        let (modulation, features) = Self::classify_intrapulse(capture);

        // Estimate AOA (simulated with some noise)
        let aoa_deg = rng.gen_range(0.0..360.0);
        let elevation_deg = rng.gen_range(-5.0..45.0);

        Pdw {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp_us: sim_time_us,
            frequency_mhz: freq_estimate.max(capture.center_freq_mhz * 0.9),
            bandwidth_mhz: bandwidth,
            pulse_width_us: capture.duration_us,
            pri_us: 0.0, // Will be estimated from pulse train
            amplitude_dbm,
            angle_of_arrival_deg: aoa_deg,
            elevation_deg,
            modulation,
            intra_pulse_features: features,
        }
    }

    fn estimate_frequency(capture: &IqCapture) -> f64 {
        // Instantaneous frequency from phase derivative
        let n = capture.samples_i.len();
        if n < 2 {
            return capture.center_freq_mhz;
        }

        let mut phase_diffs = Vec::with_capacity(n - 1);
        for k in 1..n {
            let phase_prev = capture.samples_q[k - 1].atan2(capture.samples_i[k - 1]);
            let phase_curr = capture.samples_q[k].atan2(capture.samples_i[k]);
            let mut diff = phase_curr - phase_prev;
            // Unwrap
            while diff > PI { diff -= 2.0 * PI; }
            while diff < -PI { diff += 2.0 * PI; }
            phase_diffs.push(diff);
        }

        let avg_phase_diff: f64 = phase_diffs.iter().sum::<f64>() / phase_diffs.len() as f64;
        let dt = 1.0 / (capture.sample_rate_mhz * 1e6);
        let freq_hz = avg_phase_diff / (2.0 * PI * dt);

        capture.center_freq_mhz + freq_hz / 1e6
    }

    fn estimate_bandwidth(capture: &IqCapture) -> f64 {
        let n = capture.samples_i.len();
        if n < 4 {
            return 1.0;
        }

        // Bandwidth from instantaneous frequency spread
        let mut inst_freqs = Vec::new();
        let dt = 1.0 / (capture.sample_rate_mhz * 1e6);

        for k in 1..n {
            let phase_prev = capture.samples_q[k - 1].atan2(capture.samples_i[k - 1]);
            let phase_curr = capture.samples_q[k].atan2(capture.samples_i[k]);
            let mut diff = phase_curr - phase_prev;
            while diff > PI { diff -= 2.0 * PI; }
            while diff < -PI { diff += 2.0 * PI; }
            inst_freqs.push(diff / (2.0 * PI * dt));
        }

        let min_f = inst_freqs.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_f = inst_freqs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        ((max_f - min_f).abs() / 1e6).max(0.1)
    }

    fn classify_intrapulse(capture: &IqCapture) -> (ModulationType, Vec<f64>) {
        let n = capture.samples_i.len();
        if n < 4 {
            return (ModulationType::Unknown, vec![]);
        }

        // Compute phase and instantaneous frequency
        let mut phases = Vec::with_capacity(n);
        let mut inst_freq = Vec::with_capacity(n - 1);
        let dt = 1.0 / (capture.sample_rate_mhz * 1e6);

        for k in 0..n {
            phases.push(capture.samples_q[k].atan2(capture.samples_i[k]));
        }

        for k in 1..n {
            let mut diff = phases[k] - phases[k - 1];
            while diff > PI { diff -= 2.0 * PI; }
            while diff < -PI { diff += 2.0 * PI; }
            inst_freq.push(diff / (2.0 * PI * dt));
        }

        // Feature extraction
        let freq_mean: f64 = inst_freq.iter().sum::<f64>() / inst_freq.len() as f64;
        let freq_var: f64 = inst_freq.iter().map(|f| (f - freq_mean).powi(2)).sum::<f64>() / inst_freq.len() as f64;
        let freq_std = freq_var.sqrt();

        // Detect phase transitions (Barker code detection)
        let mut phase_transitions = 0;
        for k in 1..phases.len() {
            let mut diff = (phases[k] - phases[k - 1]).abs();
            while diff > PI { diff = (diff - 2.0 * PI).abs(); }
            if diff > PI * 0.7 {
                phase_transitions += 1;
            }
        }

        // Detect frequency slope (chirp detection)
        let freq_slope = if inst_freq.len() > 1 {
            let n_f = inst_freq.len() as f64;
            let x_mean = (n_f - 1.0) / 2.0;
            let mut num = 0.0;
            let mut den = 0.0;
            for (i, f) in inst_freq.iter().enumerate() {
                num += (i as f64 - x_mean) * (f - freq_mean);
                den += (i as f64 - x_mean).powi(2);
            }
            if den > 0.0 { num / den } else { 0.0 }
        } else {
            0.0
        };

        // Detect frequency hopping (large discrete frequency jumps)
        let mut freq_jumps = 0;
        let jump_threshold = freq_std * 2.0;
        for k in 1..inst_freq.len() {
            if (inst_freq[k] - inst_freq[k - 1]).abs() > jump_threshold.max(1e6) {
                freq_jumps += 1;
            }
        }

        let features = vec![freq_mean, freq_std, freq_slope, phase_transitions as f64, freq_jumps as f64];

        let transition_ratio = phase_transitions as f64 / n as f64;

        let modulation = if transition_ratio > 0.01 && freq_jumps < 3 {
            ModulationType::BarkerCoded
        } else if freq_slope.abs() > 1e9 {
            ModulationType::LinearChirp
        } else if freq_jumps > 2 {
            ModulationType::FrequencyHopping
        } else if freq_std < 1e4 {
            ModulationType::SimplePulse
        } else {
            ModulationType::Unknown
        };

        (modulation, features)
    }
}
