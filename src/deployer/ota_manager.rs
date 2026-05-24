use rand::Rng;
use rand_chacha::ChaCha8Rng;

use crate::models::aircraft::{Aircraft, SubsystemStatus};
use crate::models::countermeasure::CmTechnique;
use crate::models::deployment::{DeploymentPackage, DeploymentRecord};

pub struct OtaManager;

impl OtaManager {
    /// Push deployment package to fleet, returns deployment records
    pub fn push_to_fleet(
        fleet: &mut Vec<Aircraft>,
        package: &DeploymentPackage,
        rng: &mut ChaCha8Rng,
    ) -> Vec<DeploymentRecord> {
        let mut records = Vec::new();

        for aircraft in fleet.iter_mut() {
            if !package.target_aircraft.contains(&aircraft.id)
                && !package.target_aircraft.is_empty()
            {
                continue;
            }

            let record = Self::push_to_aircraft(aircraft, package, rng);
            records.push(record);
        }

        records
    }

    fn push_to_aircraft(
        aircraft: &mut Aircraft,
        package: &DeploymentPackage,
        rng: &mut ChaCha8Rng,
    ) -> DeploymentRecord {
        // Check if aircraft is in a valid state for update
        if aircraft.ew_suite.jammer_status == SubsystemStatus::Offline {
            return DeploymentRecord {
                package_id: package.id.clone(),
                aircraft_id: aircraft.id.clone(),
                version: package.version.clone(),
                cycle: package.created_at_cycle,
                success: false,
                message: "Jammer subsystem offline".to_string(),
            };
        }

        // Simulate link quality (10% chance of degraded comms)
        if rng.gen_range(0.0..1.0) < 0.10 {
            return DeploymentRecord {
                package_id: package.id.clone(),
                aircraft_id: aircraft.id.clone(),
                version: package.version.clone(),
                cycle: package.created_at_cycle,
                success: false,
                message: "Data link degraded - retry next cycle".to_string(),
            };
        }

        // Simulate version incompatibility (5% chance)
        if rng.gen_range(0.0..1.0) < 0.05 {
            return DeploymentRecord {
                package_id: package.id.clone(),
                aircraft_id: aircraft.id.clone(),
                version: package.version.clone(),
                cycle: package.created_at_cycle,
                success: false,
                message: "Version incompatibility detected".to_string(),
            };
        }

        // Success: update aircraft EW suite
        // Save current version for rollback
        if let Some(ref current_ver) = aircraft.ew_suite.active_package_version {
            aircraft.ew_suite.rollback_available.push(current_ver.clone());
            // Keep only last 3 versions
            while aircraft.ew_suite.rollback_available.len() > 3 {
                aircraft.ew_suite.rollback_available.remove(0);
            }
        }

        aircraft.ew_suite.active_package_version = Some(package.version.clone());
        aircraft.ew_suite.installed_packages.push(package.id.clone());
        aircraft.ew_suite.update_progress_pct = 100.0;
        aircraft.ew_suite.pending_update = None;

        // Unlock new techniques based on package contents
        let new_techniques = vec![
            CmTechnique::DrfmRepeat,
            CmTechnique::DrfmModulated,
            CmTechnique::DeceptiveRGPO,
            CmTechnique::DeceptiveVGPO,
        ];
        for tech in new_techniques {
            if !aircraft.ew_suite.available_techniques.contains(&tech) {
                aircraft.ew_suite.available_techniques.push(tech);
            }
        }

        DeploymentRecord {
            package_id: package.id.clone(),
            aircraft_id: aircraft.id.clone(),
            version: package.version.clone(),
            cycle: package.created_at_cycle,
            success: true,
            message: format!("Successfully deployed {} ({} KB)", package.version, package.total_size_kb),
        }
    }
}
