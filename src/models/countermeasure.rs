use ndarray::Array1;
use serde::{Deserialize, Serialize};

use super::deployment::PackageVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CmTechnique {
    BarrageNoise,
    SpotNoise,
    DeceptiveRGPO,
    DeceptiveVGPO,
    CrossEyeJamming,
    DrfmRepeat,
    DrfmModulated,
    ChaffDrop,
    FlareDrop,
}

impl std::fmt::Display for CmTechnique {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BarrageNoise => write!(f, "Barrage"),
            Self::SpotNoise => write!(f, "Spot"),
            Self::DeceptiveRGPO => write!(f, "RGPO"),
            Self::DeceptiveVGPO => write!(f, "VGPO"),
            Self::CrossEyeJamming => write!(f, "X-Eye"),
            Self::DrfmRepeat => write!(f, "DRFM-R"),
            Self::DrfmModulated => write!(f, "DRFM-M"),
            Self::ChaffDrop => write!(f, "Chaff"),
            Self::FlareDrop => write!(f, "Flare"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct JammingWaveform {
    pub technique: CmTechnique,
    pub samples_i: Array1<f32>,
    #[allow(dead_code)]
    pub samples_q: Array1<f32>,
    pub center_freq_mhz: f64,
    pub bandwidth_mhz: f64,
    pub duration_us: f64,
    #[allow(dead_code)]
    pub power_dbm: f64,
    #[allow(dead_code)]
    pub j_to_s_ratio_db: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmPackage {
    pub id: String,
    pub version: PackageVersion,
    pub target_threats: Vec<String>,
    pub techniques: Vec<CmTechniqueConfig>,
    pub priority: u8,
    pub created_at_cycle: u32,
    pub effectiveness_estimate: f64,
    pub waveform_checksums: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmTechniqueConfig {
    pub technique: CmTechnique,
    pub center_freq_mhz: f64,
    pub bandwidth_mhz: f64,
    pub timing_params: TimingParams,
    pub waveform_data_len: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingParams {
    pub delay_us: f64,
    pub duration_us: f64,
    pub repeat_interval_us: f64,
}
