use rand::Rng;
use rand_chacha::ChaCha8Rng;

use crate::config::{AreaConfig, EmitterConfig};
use crate::models::signal::{IqCapture, ModulationType};
use crate::threat_analysis::threat_library::ThreatLibrary;
use super::modulation;
use super::propagation;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Emitter {
    pub id: String,
    pub threat_type: String,
    pub name: String,
    pub position: (f64, f64),
    pub freq_mhz: f64,
    pub bandwidth_mhz: f64,
    pub pri_us: f64,
    pub pw_us: f64,
    pub modulation: ModulationType,
    pub power_dbm: f64,
    pub last_pulse_time_us: f64,
    pub mode: EmitterMode,
    pub is_novel: bool,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum EmitterMode {
    Search,
    Track,
    Engage,
    RotatingSearch,
    Agile,
}

impl Emitter {
    pub fn from_config(
        cfg: &EmitterConfig,
        area: &AreaConfig,
        threat_lib: &ThreatLibrary,
        rng: &mut ChaCha8Rng,
    ) -> Vec<Emitter> {
        let mut emitters = Vec::new();

        for i in 0..cfg.count {
            let lat = area.center.0 + rng.gen_range(-cfg.location_spread_km..cfg.location_spread_km) / 111.0;
            let lon = area.center.1 + rng.gen_range(-cfg.location_spread_km..cfg.location_spread_km) / 111.0;

            let mode = match cfg.mode.as_str() {
                "search" => EmitterMode::Search,
                "track" => EmitterMode::Track,
                "engage" => EmitterMode::Engage,
                "rotating_search" => EmitterMode::RotatingSearch,
                "agile" => EmitterMode::Agile,
                _ => EmitterMode::Search,
            };

            let emitter = if let Some(entry) = threat_lib.get_by_id(&cfg.emitter_type) {
                let freq = rng.gen_range(entry.freq_min_mhz..entry.freq_max_mhz);
                let pri = entry.typical_pri_us[rng.gen_range(0..entry.typical_pri_us.len())];
                let pw = entry.typical_pw_us[rng.gen_range(0..entry.typical_pw_us.len())];
                let bandwidth = (entry.freq_max_mhz - entry.freq_min_mhz).min(50.0);

                Emitter {
                    id: format!("{}-{}", cfg.emitter_type, i),
                    threat_type: cfg.emitter_type.clone(),
                    name: entry.name.clone(),
                    position: (lat, lon),
                    freq_mhz: freq,
                    bandwidth_mhz: bandwidth,
                    pri_us: pri,
                    pw_us: pw,
                    modulation: entry.modulation,
                    power_dbm: rng.gen_range(60.0..80.0),
                    last_pulse_time_us: 0.0,
                    mode,
                    is_novel: false,
                }
            } else {
                // Unknown/novel emitter not in threat library
                let freq = rng.gen_range(8000.0..16000.0);
                let modulations = [ModulationType::LinearChirp, ModulationType::FrequencyHopping, ModulationType::BarkerCoded];
                let modulation = modulations[rng.gen_range(0..modulations.len())];

                Emitter {
                    id: format!("{}-{}", cfg.emitter_type, i),
                    threat_type: cfg.emitter_type.clone(),
                    name: format!("UNKNOWN ({})", cfg.emitter_type),
                    position: (lat, lon),
                    freq_mhz: freq,
                    bandwidth_mhz: rng.gen_range(20.0..100.0),
                    pri_us: rng.gen_range(10.0..50.0),
                    pw_us: rng.gen_range(0.5..5.0),
                    modulation,
                    power_dbm: rng.gen_range(65.0..85.0),
                    last_pulse_time_us: 0.0,
                    mode,
                    is_novel: true,
                }
            };

            emitters.push(emitter);
        }

        emitters
    }

    pub fn generate_pulse(
        &mut self,
        sim_time_us: f64,
        sample_rate_mhz: f64,
        rng: &mut ChaCha8Rng,
    ) -> Option<IqCapture> {
        if sim_time_us - self.last_pulse_time_us < self.pri_us {
            return None;
        }
        self.last_pulse_time_us = sim_time_us;

        let (mut samples_i, mut samples_q) = match self.modulation {
            ModulationType::SimplePulse | ModulationType::ContinuousWave => {
                modulation::generate_simple_pulse(self.pw_us, self.freq_mhz, sample_rate_mhz)
            }
            ModulationType::LinearChirp => {
                let f_start = self.freq_mhz - self.bandwidth_mhz / 2.0;
                let f_end = self.freq_mhz + self.bandwidth_mhz / 2.0;
                modulation::generate_lfm_chirp(self.pw_us, f_start, f_end, sample_rate_mhz)
            }
            ModulationType::BarkerCoded => {
                modulation::generate_barker_coded(self.pw_us, self.freq_mhz, 13, sample_rate_mhz)
            }
            ModulationType::FrequencyHopping => {
                let n_hops = 5;
                let hop_bw = self.bandwidth_mhz / n_hops as f64;
                let freqs: Vec<f64> = (0..n_hops)
                    .map(|i| self.freq_mhz - self.bandwidth_mhz / 2.0 + hop_bw * (i as f64 + 0.5))
                    .collect();
                let dwell = self.pw_us / n_hops as f64;
                modulation::generate_freq_hopping(dwell, &freqs, sample_rate_mhz)
            }
            ModulationType::StaggeredPri | ModulationType::Unknown => {
                modulation::generate_simple_pulse(self.pw_us, self.freq_mhz, sample_rate_mhz)
            }
        };

        // Apply propagation: range from center, add noise
        let range_km = rng.gen_range(10.0..80.0);
        propagation::apply_path_loss(&mut samples_i, &mut samples_q, range_km, self.freq_mhz);
        propagation::add_awgn(&mut samples_i, &mut samples_q, rng.gen_range(5.0..25.0), rng);

        Some(IqCapture {
            samples_i,
            samples_q,
            sample_rate_mhz,
            center_freq_mhz: self.freq_mhz,
            duration_us: self.pw_us,
            emitter_id: self.id.clone(),
        })
    }
}
