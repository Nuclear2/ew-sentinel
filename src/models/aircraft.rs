use serde::{Deserialize, Serialize};

use super::countermeasure::CmTechnique;
use super::deployment::PackageVersion;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aircraft {
    pub id: String,
    pub callsign: String,
    pub aircraft_type: AircraftType,
    pub position: (f64, f64, f64),
    pub heading_deg: f64,
    pub speed_knots: f64,
    pub ew_suite: EwSuiteState,
    pub mission_status: MissionStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AircraftType {
    F35,
    F15EX,
    F18G,
    B21,
    Uav,
}

impl std::fmt::Display for AircraftType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::F35 => write!(f, "F-35A"),
            Self::F15EX => write!(f, "F-15EX"),
            Self::F18G => write!(f, "EA-18G"),
            Self::B21 => write!(f, "B-21"),
            Self::Uav => write!(f, "UAV"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EwSuiteState {
    pub installed_packages: Vec<String>,
    pub active_package_version: Option<PackageVersion>,
    pub threat_library_version: String,
    pub receiver_status: SubsystemStatus,
    pub jammer_status: SubsystemStatus,
    pub available_techniques: Vec<CmTechnique>,
    pub pending_update: Option<String>,
    pub update_progress_pct: f64,
    pub rollback_available: Vec<PackageVersion>,
}

impl EwSuiteState {
    pub fn default_operational() -> Self {
        Self {
            installed_packages: vec![],
            active_package_version: None,
            threat_library_version: "1.0.0".to_string(),
            receiver_status: SubsystemStatus::Operational,
            jammer_status: SubsystemStatus::Operational,
            available_techniques: vec![CmTechnique::BarrageNoise, CmTechnique::SpotNoise],
            pending_update: None,
            update_progress_pct: 0.0,
            rollback_available: vec![],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsystemStatus {
    Operational,
    Degraded,
    Offline,
    Updating,
}

impl std::fmt::Display for SubsystemStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Operational => write!(f, "OPR"),
            Self::Degraded => write!(f, "DEG"),
            Self::Offline => write!(f, "OFF"),
            Self::Updating => write!(f, "UPD"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionStatus {
    OnStation,
    InTransit,
    Returning,
    Grounded,
}

impl std::fmt::Display for MissionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OnStation => write!(f, "ON-STA"),
            Self::InTransit => write!(f, "TRANSIT"),
            Self::Returning => write!(f, "RTB"),
            Self::Grounded => write!(f, "GND"),
        }
    }
}
