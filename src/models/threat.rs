use serde::{Deserialize, Serialize};

use super::countermeasure::CmTechnique;
use super::signal::{ModulationType, Pdw};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatEntry {
    pub id: String,
    pub name: String,
    pub system_type: ThreatSystemType,
    pub freq_min_mhz: f64,
    pub freq_max_mhz: f64,
    pub typical_pri_us: Vec<f64>,
    pub typical_pw_us: Vec<f64>,
    pub modulation: ModulationType,
    pub scan_type: ScanType,
    pub lethal_range_km: f64,
    pub recommended_cm: Vec<CmTechnique>,
    pub class_label: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreatSystemType {
    EarlyWarningRadar,
    TrackingRadar,
    FireControlRadar,
    SamSystem,
    AaaRadar,
    AirborneInterceptor,
    SurfaceSearchRadar,
}

impl std::fmt::Display for ThreatSystemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EarlyWarningRadar => write!(f, "EWR"),
            Self::TrackingRadar => write!(f, "TRK"),
            Self::FireControlRadar => write!(f, "FCR"),
            Self::SamSystem => write!(f, "SAM"),
            Self::AaaRadar => write!(f, "AAA"),
            Self::AirborneInterceptor => write!(f, "AI"),
            Self::SurfaceSearchRadar => write!(f, "SSR"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScanType {
    Rotating,
    Phased,
    Track,
    TrackWhileScan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationResult {
    pub threat_id: String,
    pub threat_name: String,
    pub confidence: f64,
    pub modulation: ModulationType,
    pub is_novel: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatTrack {
    pub track_id: String,
    pub classification: ClassificationResult,
    pub pdw_history: Vec<Pdw>,
    pub aoa_deg: f64,
    pub estimated_range_km: f64,
    pub threat_level: ThreatLevel,
    pub first_seen_cycle: u32,
    pub last_seen_cycle: u32,
    pub cm_assigned: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
    Critical,
    Lethal,
}

impl std::fmt::Display for ThreatLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Low => write!(f, "LOW"),
            Self::Medium => write!(f, "MED"),
            Self::High => write!(f, "HIGH"),
            Self::Critical => write!(f, "CRIT"),
            Self::Lethal => write!(f, "LETHAL"),
        }
    }
}
