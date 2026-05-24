pub mod emitters;
pub mod modulation;
pub mod propagation;

use rand_chacha::ChaCha8Rng;

use crate::config::Scenario;
use crate::models::signal::IqCapture;
use emitters::Emitter;

pub struct SignalEnvironment {
    pub emitters: Vec<Emitter>,
    pub sample_rate_mhz: f64,
}

impl SignalEnvironment {
    pub fn from_scenario(scenario: &Scenario, threat_lib: &crate::threat_analysis::threat_library::ThreatLibrary, rng: &mut ChaCha8Rng) -> Self {
        let mut emitters = Vec::new();
        for cfg in &scenario.emitters {
            let new_emitters = Emitter::from_config(cfg, &scenario.area, threat_lib, rng);
            emitters.extend(new_emitters);
        }
        Self {
            emitters,
            sample_rate_mhz: 100.0,
        }
    }

    pub fn tick(&mut self, sim_time_us: f64, rng: &mut ChaCha8Rng) -> Vec<IqCapture> {
        let mut captures = Vec::new();
        for emitter in &mut self.emitters {
            if let Some(capture) = emitter.generate_pulse(sim_time_us, self.sample_rate_mhz, rng) {
                captures.push(capture);
            }
        }
        captures
    }

    pub fn active_count(&self) -> usize {
        self.emitters.len()
    }
}
