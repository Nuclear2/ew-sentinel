use crate::models::signal::{Pdw, Spectrogram};
use crate::models::threat::{ClassificationResult, ThreatLevel, ThreatTrack};
use super::cnn::SignalCnn;
use super::threat_library::ThreatLibrary;
use super::unknown_characterizer;

pub struct ThreatClassifier<'a> {
    pub cnn: &'a SignalCnn,
    pub library: &'a ThreatLibrary,
}

impl<'a> ThreatClassifier<'a> {
    pub fn new(cnn: &'a SignalCnn, library: &'a ThreatLibrary) -> Self {
        Self { cnn, library }
    }

    /// Analyze a signal: CNN classification + library lookup fusion
    pub fn analyze(
        &self,
        pdw: &Pdw,
        spectrogram: &Spectrogram,
        cycle: u32,
    ) -> ThreatTrack {
        // CNN classification
        let (cnn_class, cnn_confidence) = self.cnn.predict(spectrogram);

        // Library parametric matching
        let library_matches = self.library.lookup_by_params(
            pdw.frequency_mhz,
            pdw.pri_us,
            pdw.pulse_width_us,
            pdw.modulation,
        );

        // Fuse CNN and library results
        let (classification, _is_novel) = if let Some(entry) = self.library.get_by_class_label(cnn_class) {
            let lib_score = library_matches.first().map(|(_, s)| *s).unwrap_or(0.0);
            let fused_confidence = (cnn_confidence as f64 * 0.6 + lib_score * 0.4).min(1.0);

            if fused_confidence > 0.3 {
                (ClassificationResult {
                    threat_id: entry.id.clone(),
                    threat_name: entry.name.clone(),
                    confidence: fused_confidence,
                    modulation: entry.modulation,
                    is_novel: false,
                }, false)
            } else {
                self.make_novel_classification(pdw)
            }
        } else if let Some((entry, score)) = library_matches.first() {
            if *score > 0.5 {
                (ClassificationResult {
                    threat_id: entry.id.clone(),
                    threat_name: entry.name.clone(),
                    confidence: *score,
                    modulation: entry.modulation,
                    is_novel: false,
                }, false)
            } else {
                self.make_novel_classification(pdw)
            }
        } else {
            self.make_novel_classification(pdw)
        };

        // Estimate threat level
        let threat_level = self.assess_threat_level(&classification, pdw);

        ThreatTrack {
            track_id: format!("TRK-{}", &pdw.id[..8]),
            classification,
            pdw_history: vec![pdw.clone()],
            aoa_deg: pdw.angle_of_arrival_deg,
            estimated_range_km: Self::estimate_range(pdw.amplitude_dbm),
            threat_level,
            first_seen_cycle: cycle,
            last_seen_cycle: cycle,
            cm_assigned: None,
        }
    }

    fn make_novel_classification(&self, pdw: &Pdw) -> (ClassificationResult, bool) {
        let char_result = unknown_characterizer::characterize(pdw);
        (ClassificationResult {
            threat_id: char_result.id.clone(),
            threat_name: char_result.name.clone(),
            confidence: 0.0,
            modulation: pdw.modulation,
            is_novel: true,
        }, true)
    }

    fn assess_threat_level(&self, classification: &ClassificationResult, pdw: &Pdw) -> ThreatLevel {
        if let Some(entry) = self.library.get_by_id(&classification.threat_id) {
            let range = Self::estimate_range(pdw.amplitude_dbm);
            if range < entry.lethal_range_km * 0.5 {
                ThreatLevel::Lethal
            } else if range < entry.lethal_range_km {
                ThreatLevel::Critical
            } else if range < entry.lethal_range_km * 1.5 {
                ThreatLevel::High
            } else {
                ThreatLevel::Medium
            }
        } else if classification.is_novel {
            ThreatLevel::High // Unknown threats get high priority
        } else {
            ThreatLevel::Low
        }
    }

    fn estimate_range(amplitude_dbm: f64) -> f64 {
        // Rough range estimation from received power
        // Higher power = closer range
        let normalized = (amplitude_dbm + 100.0).max(0.0); // -100 dBm baseline
        (150.0 - normalized * 2.0).max(5.0).min(200.0)
    }
}
