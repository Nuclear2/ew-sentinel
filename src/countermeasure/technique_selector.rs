use crate::models::countermeasure::CmTechnique;
use crate::models::signal::ModulationType;
use crate::models::threat::{ThreatLevel, ThreatTrack};
use crate::threat_analysis::threat_library::ThreatLibrary;

/// Select appropriate countermeasure techniques for a given threat
pub fn select_techniques(
    threat: &ThreatTrack,
    library: &ThreatLibrary,
) -> Vec<CmTechnique> {
    // If known threat, use library recommendations
    if !threat.classification.is_novel {
        if let Some(entry) = library.get_by_id(&threat.classification.threat_id) {
            let mut techniques = entry.recommended_cm.clone();
            // Add fallback if high threat
            if threat.threat_level >= ThreatLevel::Critical && !techniques.contains(&CmTechnique::BarrageNoise) {
                techniques.push(CmTechnique::BarrageNoise);
            }
            return techniques;
        }
    }

    // Unknown threat: heuristic selection based on modulation type
    let mut techniques = match threat.classification.modulation {
        ModulationType::SimplePulse => {
            vec![CmTechnique::DrfmRepeat, CmTechnique::DeceptiveRGPO]
        }
        ModulationType::LinearChirp => {
            vec![CmTechnique::DrfmModulated, CmTechnique::SpotNoise]
        }
        ModulationType::BarkerCoded => {
            vec![CmTechnique::DrfmRepeat, CmTechnique::BarrageNoise]
        }
        ModulationType::FrequencyHopping => {
            vec![CmTechnique::BarrageNoise]
        }
        ModulationType::ContinuousWave => {
            vec![CmTechnique::SpotNoise, CmTechnique::DeceptiveVGPO]
        }
        ModulationType::StaggeredPri => {
            vec![CmTechnique::DrfmRepeat, CmTechnique::SpotNoise]
        }
        ModulationType::Unknown => {
            vec![CmTechnique::BarrageNoise, CmTechnique::SpotNoise]
        }
    };

    // Always include barrage noise as last resort for lethal threats
    if threat.threat_level >= ThreatLevel::Lethal && !techniques.contains(&CmTechnique::BarrageNoise) {
        techniques.push(CmTechnique::BarrageNoise);
    }

    techniques
}
