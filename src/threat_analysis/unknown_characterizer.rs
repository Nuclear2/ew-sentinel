use crate::models::signal::{ModulationType, Pdw};
use crate::models::threat::{ScanType, ThreatEntry, ThreatSystemType};
use crate::models::countermeasure::CmTechnique;

/// Characterize an unknown/novel threat emitter from PDW data
pub fn characterize(pdw: &Pdw) -> ThreatEntry {
    let id = format!("UNK-{}", &pdw.id[..6].to_uppercase());

    // Estimate system type from frequency and PRI
    let system_type = if pdw.frequency_mhz < 500.0 {
        ThreatSystemType::EarlyWarningRadar
    } else if pdw.pri_us > 500.0 {
        ThreatSystemType::SurfaceSearchRadar
    } else if pdw.pulse_width_us > 5.0 {
        ThreatSystemType::TrackingRadar
    } else if pdw.pri_us < 50.0 {
        ThreatSystemType::FireControlRadar
    } else {
        ThreatSystemType::SamSystem
    };

    // Estimate scan type from signal characteristics
    let scan_type = if pdw.pri_us < 30.0 {
        ScanType::Track
    } else if pdw.pri_us > 1000.0 {
        ScanType::Rotating
    } else {
        ScanType::TrackWhileScan
    };

    // Estimate lethal range from assumed ERP
    let lethal_range_km = match system_type {
        ThreatSystemType::EarlyWarningRadar => 0.0,
        ThreatSystemType::SurfaceSearchRadar => 0.0,
        ThreatSystemType::AaaRadar => 5.0,
        ThreatSystemType::SamSystem => 50.0,
        ThreatSystemType::FireControlRadar => 80.0,
        _ => 30.0,
    };

    // Default countermeasures for unknown threats
    let recommended_cm = match pdw.modulation {
        ModulationType::SimplePulse => vec![CmTechnique::DrfmRepeat, CmTechnique::DeceptiveRGPO],
        ModulationType::LinearChirp => vec![CmTechnique::DrfmModulated, CmTechnique::SpotNoise],
        ModulationType::BarkerCoded => vec![CmTechnique::DrfmRepeat, CmTechnique::BarrageNoise],
        ModulationType::FrequencyHopping => vec![CmTechnique::BarrageNoise],
        _ => vec![CmTechnique::BarrageNoise, CmTechnique::SpotNoise],
    };

    ThreatEntry {
        id,
        name: format!("UNKNOWN-{}", system_type),
        system_type,
        freq_min_mhz: pdw.frequency_mhz - pdw.bandwidth_mhz / 2.0,
        freq_max_mhz: pdw.frequency_mhz + pdw.bandwidth_mhz / 2.0,
        typical_pri_us: vec![pdw.pri_us],
        typical_pw_us: vec![pdw.pulse_width_us],
        modulation: pdw.modulation,
        scan_type,
        lethal_range_km,
        recommended_cm,
        class_label: 999,
    }
}
