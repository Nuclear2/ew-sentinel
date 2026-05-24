use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::models::aircraft::Aircraft;
use crate::models::countermeasure::CmPackage;
use crate::models::deployment::{DeploymentRecord, PackageVersion};
use crate::models::threat::{ClassificationResult, ThreatTrack};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EwState {
    pub cycle: u32,
    pub sim_time_seconds: f64,
    pub mission_complete: bool,
    pub max_cycles: u32,
    pub time_compression: f64,

    pub active_emitter_count: usize,
    pub total_pulses_generated: u64,

    pub pdw_count_this_cycle: usize,
    pub current_snr_db: f64,

    pub threat_tracks: Vec<ThreatTrack>,
    pub novel_threat_count: usize,
    pub classification_log: Vec<ClassificationResult>,

    pub active_cm_packages: Vec<CmPackage>,
    pub cm_effectiveness: HashMap<String, f64>,

    pub fleet: Vec<Aircraft>,
    pub deployment_history: Vec<DeploymentRecord>,
    pub current_package_version: Option<PackageVersion>,

    pub event_log: Vec<PipelineEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineEvent {
    pub cycle: u32,
    pub stage: String,
    pub message: String,
    pub timestamp: String,
}

impl EwState {
    pub fn new(max_cycles: u32, time_compression: f64, fleet: Vec<Aircraft>) -> Self {
        Self {
            cycle: 0,
            sim_time_seconds: 0.0,
            mission_complete: false,
            max_cycles,
            time_compression,
            active_emitter_count: 0,
            total_pulses_generated: 0,
            pdw_count_this_cycle: 0,
            current_snr_db: 0.0,
            threat_tracks: vec![],
            novel_threat_count: 0,
            classification_log: vec![],
            active_cm_packages: vec![],
            cm_effectiveness: HashMap::new(),
            fleet,
            deployment_history: vec![],
            current_package_version: None,
            event_log: vec![],
        }
    }

    pub fn add_event(&mut self, stage: &str, message: &str) {
        self.event_log.push(PipelineEvent {
            cycle: self.cycle,
            stage: stage.to_string(),
            message: message.to_string(),
            timestamp: chrono::Utc::now().format("%H:%M:%S").to_string(),
        });
    }
}
