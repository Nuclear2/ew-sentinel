use std::collections::HashMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::models::signal::ModulationType;
use crate::models::threat::ThreatEntry;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ThreatLibraryFile {
    version: String,
    entries: Vec<ThreatEntry>,
}

pub struct ThreatLibrary {
    pub entries: HashMap<String, ThreatEntry>,
    pub class_count: usize,
    pub version: String,
}

impl ThreatLibrary {
    pub fn load(path: &str) -> Result<Self> {
        let data = std::fs::read_to_string(path)?;
        let file: ThreatLibraryFile = serde_json::from_str(&data)?;

        let class_count = file.entries.iter().map(|e| e.class_label).max().unwrap_or(0) + 1;
        let mut entries = HashMap::new();
        for entry in file.entries {
            entries.insert(entry.id.clone(), entry);
        }

        Ok(Self {
            entries,
            class_count,
            version: file.version,
        })
    }

    pub fn get_by_id(&self, id: &str) -> Option<&ThreatEntry> {
        self.entries.get(id)
    }

    pub fn get_by_class_label(&self, label: usize) -> Option<&ThreatEntry> {
        self.entries.values().find(|e| e.class_label == label)
    }

    /// Parametric matching: find threats that match given signal parameters
    pub fn lookup_by_params(
        &self,
        freq_mhz: f64,
        pri_us: f64,
        pw_us: f64,
        modulation: ModulationType,
    ) -> Vec<(&ThreatEntry, f64)> {
        let mut matches: Vec<(&ThreatEntry, f64)> = self.entries.values()
            .filter_map(|entry| {
                let score = Self::compute_match_score(entry, freq_mhz, pri_us, pw_us, modulation);
                if score > 0.1 {
                    Some((entry, score))
                } else {
                    None
                }
            })
            .collect();

        matches.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        matches
    }

    fn compute_match_score(
        entry: &ThreatEntry,
        freq_mhz: f64,
        pri_us: f64,
        pw_us: f64,
        modulation: ModulationType,
    ) -> f64 {
        let mut score = 0.0;

        // Frequency match (0-0.3)
        if freq_mhz >= entry.freq_min_mhz && freq_mhz <= entry.freq_max_mhz {
            score += 0.3;
        } else {
            let dist = if freq_mhz < entry.freq_min_mhz {
                entry.freq_min_mhz - freq_mhz
            } else {
                freq_mhz - entry.freq_max_mhz
            };
            let range = entry.freq_max_mhz - entry.freq_min_mhz;
            score += 0.3 * (1.0 - (dist / range.max(1.0)).min(1.0));
        }

        // PRI match (0-0.25)
        if pri_us > 0.0 {
            let best_pri_match = entry.typical_pri_us.iter()
                .map(|&p| 1.0 - ((pri_us - p).abs() / p.max(1.0)).min(1.0))
                .fold(0.0_f64, f64::max);
            score += 0.25 * best_pri_match;
        }

        // PW match (0-0.2)
        if pw_us > 0.0 {
            let best_pw_match = entry.typical_pw_us.iter()
                .map(|&p| 1.0 - ((pw_us - p).abs() / p.max(0.01)).min(1.0))
                .fold(0.0_f64, f64::max);
            score += 0.2 * best_pw_match;
        }

        // Modulation match (0-0.25)
        if modulation == entry.modulation {
            score += 0.25;
        } else if modulation == ModulationType::Unknown {
            score += 0.05; // Small bonus for unknown
        }

        score
    }

}
