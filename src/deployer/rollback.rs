#![allow(dead_code)]
use anyhow::{bail, Result};

use crate::models::aircraft::Aircraft;
use crate::models::deployment::PackageVersion;

/// Rollback an aircraft's EW suite to a previous version
pub fn rollback_aircraft(aircraft: &mut Aircraft, to_version: &PackageVersion) -> Result<()> {
    let version_str = to_version.to_string();
    let idx = aircraft.ew_suite.rollback_available.iter()
        .position(|v| v.to_string() == version_str);

    match idx {
        Some(i) => {
            let prev_version = aircraft.ew_suite.rollback_available.remove(i);
            aircraft.ew_suite.active_package_version = Some(prev_version);
            aircraft.ew_suite.update_progress_pct = 100.0;
            Ok(())
        }
        None => {
            bail!("Version {} not available for rollback on {}", version_str, aircraft.callsign)
        }
    }
}

/// Rollback entire fleet to a specific version
pub fn rollback_fleet(fleet: &mut Vec<Aircraft>, to_version: &PackageVersion) -> Vec<Result<()>> {
    fleet.iter_mut()
        .map(|ac| rollback_aircraft(ac, to_version))
        .collect()
}
