use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoringWeights {
    pub stars: f64,
    pub forks: f64,
    pub contributions: f64,
    pub trust: f64,
    pub security: f64,
}

impl Default for ScoringWeights {
    fn default() -> Self {
        Self {
            stars: 0.25,
            forks: 0.15,
            contributions: 0.25,
            trust: 0.15,
            security: 0.20,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreBreakdown {
    pub stars: f64,
    pub forks: f64,
    pub contributions: f64,
    pub trust: f64,
    pub security: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityChecks {
    pub osi_license: bool,
    pub has_security_policy: bool,
    pub no_root_binaries: bool,
    pub inspectable_source: bool,
    pub active_maintenance: bool,
    pub has_releases_or_tags: bool,
    pub established_owner: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecuritySummary {
    pub verified_count: u32,
    pub audited_count: u32,
    pub standard_count: u32,
    pub avg_security_score: f64,
    pub osi_licensed_count: u32,
    pub security_policy_count: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillEntry {
    pub rank: u32,
    pub id: String,
    pub repo: String,
    pub name: String,
    pub owner: String,
    pub owner_type: String,
    pub avatar_url: String,
    pub description: String,
    pub url: String,
    pub homepage: String,
    pub category: String,
    pub category_label: String,
    pub language: String,
    pub license: String,
    pub topics: Vec<String>,
    pub default_branch: String,
    pub stars: u64,
    pub forks: u64,
    pub open_issues: u64,
    pub contributors_count: u64,
    pub pushed_at: String,
    pub created_at: String,
    pub days_since_push: u64,
    pub install_cli: String,
    pub clone_cmd: String,
    pub composite_score: f64,
    pub score_breakdown: ScoreBreakdown,
    pub security_score: f64,
    pub security_tier: String,
    pub security_checks: SecurityChecks,
    pub security_notes: Vec<String>,
    pub has_skill_md: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CatalogSeed {
    pub schema_version: String,
    pub generated_at: String,
    pub target_count: u32,
    pub total_candidates_evaluated: u32,
    pub total_passed_gates: u32,
    pub total_rejected: u32,
    #[serde(alias = "scoring_weights")]
    pub weights: ScoringWeights,
    pub security_summary: SecuritySummary,
    pub skills: Vec<SkillEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CurationPolicy {
    pub version: u32,
    pub description: String,
    #[serde(alias = "scoring_weights")]
    pub weights: ScoringWeights,
    pub gates: Vec<String>,
    pub thresholds: serde_json::Value,
    pub criteria: serde_json::Value,
}

// ===== Desktop IPC Contracts (shared between src-tauri and openskill-web) =====

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub arch: String,
    pub is_desktop: bool,
    pub catalog_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstallTarget {
    pub id: String,
    pub label: String,
    pub path: String,
    pub exists: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityFinding {
    pub severity: String,
    pub code: String,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityScanReport {
    pub passed: bool,
    pub risk_level: String,
    pub score: u32,
    pub file_count: usize,
    pub total_bytes: u64,
    pub sha256_manifest: String,
    pub findings: Vec<SecurityFinding>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstalledSkill {
    pub repo: String,
    pub name: String,
    pub target_id: String,
    pub install_path: String,
    pub branch: String,
    pub installed_at: String,
    pub sha256_manifest: String,
    pub security_report: Option<SecurityScanReport>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstallProgressEvent {
    pub repo: String,
    pub stage: String,
    pub progress: u8,
    pub message: String,
}
