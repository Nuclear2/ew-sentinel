use sha2::{Sha256, Digest};

use crate::models::countermeasure::{CmPackage, CmTechniqueConfig, JammingWaveform, TimingParams};
use crate::models::deployment::{DeploymentManifest, DeploymentPackage, PackageVersion};
use crate::models::threat::ThreatTrack;

/// Build a deployment package from countermeasure packages and waveforms
pub fn build_deployment_package(
    threats: &[ThreatTrack],
    waveforms: &[JammingWaveform],
    prev_version: Option<&PackageVersion>,
    cycle: u32,
    target_aircraft: &[String],
) -> DeploymentPackage {
    let version = match prev_version {
        Some(prev) => {
            // If new threats detected, bump minor; otherwise patch
            let has_novel = threats.iter().any(|t| t.classification.is_novel);
            if has_novel {
                prev.bump_minor()
            } else {
                prev.bump_patch()
            }
        }
        None => PackageVersion::initial(),
    };

    let cm_packages: Vec<CmPackage> = threats.iter().map(|threat| {
        let technique_configs: Vec<CmTechniqueConfig> = waveforms.iter()
            .filter(|w| {
                // Match waveforms to threats by frequency proximity
                let pdw = threat.pdw_history.last().unwrap();
                (w.center_freq_mhz - pdw.frequency_mhz).abs() < pdw.bandwidth_mhz * 2.0
            })
            .map(|w| CmTechniqueConfig {
                technique: w.technique,
                center_freq_mhz: w.center_freq_mhz,
                bandwidth_mhz: w.bandwidth_mhz,
                timing_params: TimingParams {
                    delay_us: 0.0,
                    duration_us: w.duration_us,
                    repeat_interval_us: threat.pdw_history.last().map(|p| p.pri_us).unwrap_or(100.0),
                },
                waveform_data_len: w.samples_i.len(),
            })
            .collect();

        let waveform_checksums: Vec<String> = waveforms.iter()
            .take(3)
            .map(|w| {
                let mut hasher = Sha256::new();
                for &s in w.samples_i.iter().take(64) {
                    hasher.update(s.to_le_bytes());
                }
                hex::encode(hasher.finalize())[..16].to_string()
            })
            .collect();

        CmPackage {
            id: uuid::Uuid::new_v4().to_string(),
            version: version.clone(),
            target_threats: vec![threat.track_id.clone()],
            techniques: technique_configs,
            priority: match threat.threat_level {
                crate::models::threat::ThreatLevel::Lethal => 1,
                crate::models::threat::ThreatLevel::Critical => 2,
                crate::models::threat::ThreatLevel::High => 3,
                crate::models::threat::ThreatLevel::Medium => 4,
                crate::models::threat::ThreatLevel::Low => 5,
            },
            created_at_cycle: cycle,
            effectiveness_estimate: 0.7 + threat.classification.confidence * 0.2,
            waveform_checksums,
        }
    }).collect();

    let cm_package_ids: Vec<String> = cm_packages.iter().map(|p| p.id.clone()).collect();

    let manifest = DeploymentManifest {
        threat_count: threats.len(),
        technique_count: waveforms.len(),
        waveform_count: waveforms.len(),
        compatibility: "ALL".to_string(),
    };

    let total_size_kb = waveforms.iter()
        .map(|w| (w.samples_i.len() * 4 * 2) as u64)
        .sum::<u64>() / 1024 + 1;

    DeploymentPackage {
        id: uuid::Uuid::new_v4().to_string(),
        version,
        cm_package_ids,
        target_aircraft: target_aircraft.to_vec(),
        total_size_kb,
        created_at_cycle: cycle,
        manifest,
    }
}
