use ndarray::{Array1, Array2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModulationType {
    SimplePulse,
    LinearChirp,
    BarkerCoded,
    FrequencyHopping,
    StaggeredPri,
    ContinuousWave,
    Unknown,
}

impl ModulationType {
    pub fn to_index(&self) -> usize {
        match self {
            Self::SimplePulse => 0,
            Self::LinearChirp => 1,
            Self::BarkerCoded => 2,
            Self::FrequencyHopping => 3,
            Self::StaggeredPri => 4,
            Self::ContinuousWave => 5,
            Self::Unknown => 6,
        }
    }
}

impl std::fmt::Display for ModulationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SimplePulse => write!(f, "Pulse"),
            Self::LinearChirp => write!(f, "LFM"),
            Self::BarkerCoded => write!(f, "Barker"),
            Self::FrequencyHopping => write!(f, "FH"),
            Self::StaggeredPri => write!(f, "Stagger"),
            Self::ContinuousWave => write!(f, "CW"),
            Self::Unknown => write!(f, "UNK"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pdw {
    pub id: String,
    pub timestamp_us: f64,
    pub frequency_mhz: f64,
    pub bandwidth_mhz: f64,
    pub pulse_width_us: f64,
    pub pri_us: f64,
    pub amplitude_dbm: f64,
    pub angle_of_arrival_deg: f64,
    pub elevation_deg: f64,
    pub modulation: ModulationType,
    pub intra_pulse_features: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct Spectrogram {
    pub data: Array2<f32>,
    #[allow(dead_code)]
    pub time_resolution_us: f64,
    #[allow(dead_code)]
    pub freq_resolution_mhz: f64,
    #[allow(dead_code)]
    pub center_freq_mhz: f64,
}

#[derive(Debug, Clone)]
pub struct IqCapture {
    pub samples_i: Array1<f64>,
    pub samples_q: Array1<f64>,
    pub sample_rate_mhz: f64,
    pub center_freq_mhz: f64,
    pub duration_us: f64,
    pub emitter_id: String,
}
