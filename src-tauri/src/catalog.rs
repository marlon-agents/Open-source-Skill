use chrono::{DateTime, Utc};
use openskill_core::{
    security_tier_for_score, CatalogSeed, Category, CurationPolicy, ScoreBreakdown, SecurityChecks,
    SkillEntry,
};
use serde::Deserialize;

/// Offline-first embedded JSON assets bundled directly into the desktop binary.
const EMBEDDED_CATALOG_JSON: &str = include_str!("../../data/catalog-seed.json");
const EMBEDDED_CATEGORIES_JSON: &str = include_str!("../../data/categories.json");
const EMBEDDED_POLICY_JSON: &str = include_str!("../../data/curation-policy.json");

const USER_AGENT: &str = "OpenSkill-Store/0.2.0";

pub fn load_catalog() -> Result<CatalogSeed, String> {
    serde_json::from_str::<CatalogSeed>(EMBEDDED_CATALOG_JSON)
        .map_err(|e| format!("Failed to parse embedded catalog-seed.json: {e}"))
}

pub fn load_categories() -> Result<Vec<Category>, String> {
    serde_json::from_str::<Vec<Category>>(EMBEDDED_CATEGORIES_JSON)
        .map_err(|e| format!("Failed to parse embedded categories.json: {e}"))
}

pub fn load_curation_policy() -> Result<CurationPolicy, String> {
    serde_json::from_str::<CurationPolicy>(EMBEDDED_POLICY_JSON)
        .map_err(|e| format!("Failed to parse embedded curation-policy.json: {e}"))
}

#[derive(Debug, Deserialize)]
struct GhSearchResponse {
    items: Vec<GhRepoItem>,
}

#[derive(Debug, Deserialize)]
struct GhRepoItem {
    full_name: String,
    name: String,
    description: Option<String>,
    html_url: String,
    homepage: Option<String>,
    language: Option<String>,
    default_branch: Option<String>,
    stargazers_count: Option<u64>,
    forks_count: Option<u64>,
    open_issues_count: Option<u64>,
    pushed_at: Option<String>,
    created_at: Option<String>,
    fork: Option<bool>,
    archived: Option<bool>,
    disabled: Option<bool>,
    topics: Option<Vec<String>>,
    license: Option<GhLicense>,
    owner: Option<GhOwner>,
}

#[derive(Debug, Deserialize)]
struct GhLicense {
    spdx_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhOwner {
    login: String,
    #[serde(rename = "type")]
    owner_type: Option<String>,
    avatar_url: Option<String>,
}

/// Live GitHub search for AI agent skill repositories.
pub async fn search_github_skills(
    query: &str,
    token: Option<&str>,
) -> Result<Vec<SkillEntry>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let q = if trimmed.to_ascii_lowercase().contains("skill")
        || trimmed.to_ascii_lowercase().contains("mcp")
        || trimmed.to_ascii_lowercase().contains("agent")
    {
        format!("{trimmed} fork:false archived:false")
    } else {
        format!("{trimmed} (skill OR skills OR agent-skills) fork:false archived:false")
    };

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let mut req = client
        .get("https://api.github.com/search/repositories")
        .header("Accept", "application/vnd.github+json")
        .query(&[
            ("q", q.as_str()),
            ("sort", "stars"),
            ("order", "desc"),
            ("per_page", "20"),
        ]);

    if let Some(tok) = token.map(str::trim).filter(|t| !t.is_empty()) {
        req = req.header("Authorization", format!("Bearer {tok}"));
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("GitHub search request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "GitHub API returned HTTP {status}: {}",
            body.chars().take(240).collect::<String>()
        ));
    }

    let parsed: GhSearchResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to decode GitHub search response: {e}"))?;

    let now = Utc::now();
    let mut results = Vec::new();

    for (idx, item) in parsed.items.into_iter().enumerate() {
        if item.fork.unwrap_or(false)
            || item.archived.unwrap_or(false)
            || item.disabled.unwrap_or(false)
        {
            continue;
        }

        let owner = item
            .owner
            .as_ref()
            .map(|o| o.login.clone())
            .unwrap_or_else(|| {
                item.full_name
                    .split('/')
                    .next()
                    .unwrap_or("unknown")
                    .to_string()
            });
        let owner_type = item
            .owner
            .as_ref()
            .and_then(|o| o.owner_type.clone())
            .unwrap_or_else(|| "User".to_string());
        let avatar_url = item
            .owner
            .as_ref()
            .and_then(|o| o.avatar_url.clone())
            .unwrap_or_default();

        let license = item
            .license
            .as_ref()
            .and_then(|l| l.spdx_id.clone())
            .filter(|s| !s.is_empty() && s != "NOASSERTION")
            .unwrap_or_else(|| "UNKNOWN".to_string());

        let stars = item.stargazers_count.unwrap_or(0);
        let forks = item.forks_count.unwrap_or(0);
        let open_issues = item.open_issues_count.unwrap_or(0);
        let pushed_at = item.pushed_at.unwrap_or_default();
        let created_at = item.created_at.unwrap_or_default();
        let default_branch = item.default_branch.unwrap_or_else(|| "main".to_string());

        let days_since_push = DateTime::parse_from_rfc3339(&pushed_at)
            .ok()
            .map(|dt| (now - dt.with_timezone(&Utc)).num_days().max(0) as u64)
            .unwrap_or(999);

        let osi_license = license != "UNKNOWN";
        let active_maintenance = days_since_push <= 180;
        let established_owner = owner_type == "Organization" || stars >= 200;

        let mut sec_score: f64 = 10.0; // inspectable source
        if osi_license {
            sec_score += 25.0;
        }
        if active_maintenance {
            sec_score += 10.0;
        }
        if established_owner {
            sec_score += 10.0;
        }
        sec_score += 15.0; // live search baseline before local scan
        let security_tier = security_tier_for_score(sec_score).to_string();

        let stars_score = if stars > 0 {
            (((stars as f64).log10() / 5.5) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let forks_score = if forks > 0 {
            (((forks as f64).log10() / 4.6) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        let breakdown = ScoreBreakdown {
            stars: (stars_score * 10.0).round() / 10.0,
            forks: (forks_score * 10.0).round() / 10.0,
            contributions: if active_maintenance { 60.0 } else { 30.0 },
            trust: if osi_license { 70.0 } else { 40.0 },
            security: sec_score,
        };

        let composite = (breakdown.stars * 0.25
            + breakdown.forks * 0.15
            + breakdown.contributions * 0.25
            + breakdown.trust * 0.15
            + breakdown.security * 0.20)
            .clamp(0.0, 100.0);

        let full_name = item.full_name;
        results.push(SkillEntry {
            rank: (idx + 1) as u32,
            id: full_name.clone(),
            repo: full_name.clone(),
            name: item.name,
            owner,
            owner_type,
            avatar_url,
            description: item.description.unwrap_or_default(),
            url: item.html_url,
            homepage: item.homepage.unwrap_or_default(),
            category: "agents-orchestration".to_string(),
            category_label: "Live GitHub Search".to_string(),
            language: item.language.unwrap_or_else(|| "Markdown".to_string()),
            license,
            topics: item.topics.unwrap_or_default(),
            default_branch,
            stars,
            forks,
            open_issues,
            contributors_count: 1,
            pushed_at,
            created_at,
            days_since_push,
            install_cli: format!("npx skills add {full_name}"),
            clone_cmd: format!("git clone https://github.com/{full_name}.git"),
            composite_score: (composite * 10.0).round() / 10.0,
            score_breakdown: breakdown,
            security_score: sec_score,
            security_tier,
            security_checks: SecurityChecks {
                osi_license,
                has_security_policy: false,
                no_root_binaries: true,
                inspectable_source: true,
                active_maintenance,
                has_releases_or_tags: false,
                established_owner,
            },
            security_notes: vec![
                "Live GitHub search result — run local security scan on install".to_string(),
            ],
            has_skill_md: false,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_embedded_catalog_seed() {
        let catalog = load_catalog().expect("embedded catalog-seed.json should deserialize");
        assert_eq!(catalog.schema_version, "2.0.0");
        assert_eq!(
            catalog.skills.len(),
            150,
            "catalog-seed.json should contain all 150 curated skills"
        );
        let first = &catalog.skills[0];
        assert!(!first.repo.is_empty());
        assert_eq!(first.rank, 1);
    }

    #[test]
    fn deserializes_embedded_categories() {
        let categories = load_categories().expect("embedded categories.json should deserialize");
        assert_eq!(categories.len(), 8);
        assert!(categories.iter().all(|c| !c.id.is_empty() && !c.name.is_empty()));
    }

    #[test]
    fn deserializes_embedded_curation_policy() {
        let policy =
            load_curation_policy().expect("embedded curation-policy.json should deserialize");
        assert!(policy.version >= 2);
        assert!(!policy.description.is_empty());
    }
}
