use clap::Parser;
use serde::{Deserialize, Serialize};

use crate::models::aircraft::{Aircraft, AircraftType, EwSuiteState, MissionStatus};

#[derive(Parser, Debug)]
#[command(name = "ew-sentinel", about = "EW Sentinel - Intelligent Electronic Warfare Simulation")]
pub struct Args {
    #[arg(long, default_value = "scenarios/contested_airspace.json")]
    pub scenario: String,

    #[arg(long, default_value_t = 10)]
    pub max_cycles: u32,

    #[arg(long, default_value_t = 42)]
    pub seed: u64,

    #[arg(long, default_value_t = 60.0)]
    pub time_compression: f64,

    #[arg(long)]
    pub no_dashboard: bool,

    #[arg(long)]
    pub debug: bool,

    #[arg(long, default_value = "data/threat_library.json")]
    pub threat_library: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub area: AreaConfig,
    pub emitters: Vec<EmitterConfig>,
    pub friendly_aircraft: Vec<AircraftConfig>,
    pub max_cycles: u32,
    pub cycle_duration_sim_minutes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AreaConfig {
    pub center: (f64, f64),
    pub radius_km: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmitterConfig {
    #[serde(rename = "type")]
    pub emitter_type: String,
    pub count: usize,
    pub mode: String,
    pub location_spread_km: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AircraftConfig {
    pub callsign: String,
    #[serde(rename = "type")]
    pub aircraft_type: AircraftType,
    pub position: (f64, f64, f64),
}

impl AircraftConfig {
    pub fn to_aircraft(&self) -> Aircraft {
        Aircraft {
            id: uuid::Uuid::new_v4().to_string(),
            callsign: self.callsign.clone(),
            aircraft_type: self.aircraft_type,
            position: self.position,
            heading_deg: 0.0,
            speed_knots: 450.0,
            ew_suite: EwSuiteState::default_operational(),
            mission_status: MissionStatus::OnStation,
        }
    }
}
