use ndarray::Array1;
use rand_chacha::ChaCha8Rng;

use crate::ml::layers::*;
use crate::ml::model::SequentialModel;
use crate::ml::tensor::Tensor2D;
use crate::models::countermeasure::{CmTechnique, JammingWaveform};
use crate::models::threat::ThreatTrack;

const FEATURE_DIM: usize = 32;
const WAVEFORM_LEN: usize = 512;

/// AI-driven waveform generator using a conditional generative network
pub struct WaveformGenerator {
    model: SequentialModel,
}

impl WaveformGenerator {
    pub fn new(rng: &mut ChaCha8Rng) -> Self {
        let model = SequentialModel::new("waveform_generator")
            .add(Box::new(Dense::new(FEATURE_DIM, 128, rng)))
            .add(Box::new(ReLU))
            .add(Box::new(Dense::new(128, 256, rng)))
            .add(Box::new(ReLU))
            .add(Box::new(Dense::new(256, WAVEFORM_LEN * 2, rng))) // I + Q interleaved
            .add(Box::new(Tanh));

        Self { model }
    }

    /// Generate a jamming waveform conditioned on threat features
    pub fn generate(
        &self,
        threat: &ThreatTrack,
        technique: CmTechnique,
    ) -> JammingWaveform {
        let features = self.encode_features(threat, technique);

        // Create batch of 1
        let mut input = Tensor2D::zeros((1, FEATURE_DIM));
        for (i, &v) in features.iter().enumerate() {
            input[[0, i]] = v;
        }

        let output = self.model.forward_2d(&input);
        let raw = output.row(0);

        // Split into I and Q
        let samples_i = Array1::from_shape_fn(WAVEFORM_LEN, |k| raw[k]);
        let samples_q = Array1::from_shape_fn(WAVEFORM_LEN, |k| raw[WAVEFORM_LEN + k]);

        let pdw = threat.pdw_history.last().unwrap();

        JammingWaveform {
            technique,
            samples_i,
            samples_q,
            center_freq_mhz: pdw.frequency_mhz,
            bandwidth_mhz: pdw.bandwidth_mhz,
            duration_us: WAVEFORM_LEN as f64 / 100.0, // Assuming 100 MHz sample rate
            power_dbm: pdw.amplitude_dbm + 6.0,
            j_to_s_ratio_db: 6.0,
        }
    }

    /// Encode threat parameters into feature vector for the generator
    fn encode_features(&self, threat: &ThreatTrack, technique: CmTechnique) -> Vec<f32> {
        let mut features = vec![0.0f32; FEATURE_DIM];
        let pdw = threat.pdw_history.last().unwrap();

        // Signal parameters (normalized)
        features[0] = (pdw.frequency_mhz / 20000.0) as f32;
        features[1] = (pdw.bandwidth_mhz / 100.0) as f32;
        features[2] = (pdw.pulse_width_us / 50.0) as f32;
        features[3] = (pdw.pri_us / 5000.0) as f32;
        features[4] = ((pdw.amplitude_dbm + 100.0) / 100.0) as f32;

        // Modulation one-hot (indices 5-11)
        let mod_idx = pdw.modulation.to_index();
        if 5 + mod_idx < FEATURE_DIM {
            features[5 + mod_idx] = 1.0;
        }

        // Technique one-hot (indices 12-20)
        let tech_idx = match technique {
            CmTechnique::BarrageNoise => 0,
            CmTechnique::SpotNoise => 1,
            CmTechnique::DeceptiveRGPO => 2,
            CmTechnique::DeceptiveVGPO => 3,
            CmTechnique::CrossEyeJamming => 4,
            CmTechnique::DrfmRepeat => 5,
            CmTechnique::DrfmModulated => 6,
            CmTechnique::ChaffDrop => 7,
            CmTechnique::FlareDrop => 8,
        };
        if 12 + tech_idx < FEATURE_DIM {
            features[12 + tech_idx] = 1.0;
        }

        // AOA and range (indices 21-22)
        features[21] = (threat.aoa_deg / 360.0) as f32;
        features[22] = (threat.estimated_range_km / 200.0) as f32;

        // Threat level (index 23)
        features[23] = match threat.threat_level {
            crate::models::threat::ThreatLevel::Low => 0.2,
            crate::models::threat::ThreatLevel::Medium => 0.4,
            crate::models::threat::ThreatLevel::High => 0.6,
            crate::models::threat::ThreatLevel::Critical => 0.8,
            crate::models::threat::ThreatLevel::Lethal => 1.0,
        };

        // Confidence (index 24)
        features[24] = threat.classification.confidence as f32;

        features
    }
}
