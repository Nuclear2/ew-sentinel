use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub build: String,
}

impl PackageVersion {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        let build = uuid::Uuid::new_v4().to_string()[..8].to_string();
        Self { major, minor, patch, build }
    }

    pub fn initial() -> Self {
        Self::new(1, 0, 0)
    }

    pub fn bump_minor(&self) -> Self {
        Self::new(self.major, self.minor + 1, 0)
    }

    pub fn bump_patch(&self) -> Self {
        Self::new(self.major, self.minor, self.patch + 1)
    }
}

impl std::fmt::Display for PackageVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "v{}.{}.{}-{}", self.major, self.minor, self.patch, self.build)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentPackage {
    pub id: String,
    pub version: PackageVersion,
    pub cm_package_ids: Vec<String>,
    pub target_aircraft: Vec<String>,
    pub total_size_kb: u64,
    pub created_at_cycle: u32,
    pub manifest: DeploymentManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentManifest {
    pub threat_count: usize,
    pub technique_count: usize,
    pub waveform_count: usize,
    pub compatibility: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentRecord {
    pub package_id: String,
    pub aircraft_id: String,
    pub version: PackageVersion,
    pub cycle: u32,
    pub success: bool,
    pub message: String,
}
