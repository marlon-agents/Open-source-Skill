use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::models::{ScoreBreakdown, ScoringWeights, SkillEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortBy {
    #[default]
    Rank,
    Security,
    Stars,
    Forks,
    Contributions,
    Trust,
    Recent,
    Name,
}

impl SortBy {
    pub fn from_str_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "security" | "security_score" => Self::Security,
            "stars" => Self::Stars,
            "forks" => Self::Forks,
            "contributions" | "contributors" => Self::Contributions,
            "trust" => Self::Trust,
            "recent" | "pushed_at" => Self::Recent,
            "name" | "name_asc" => Self::Name,
            _ => Self::Rank,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rank => "rank",
            Self::Security => "security",
            Self::Stars => "stars",
            Self::Forks => "forks",
            Self::Contributions => "contributions",
            Self::Trust => "trust",
            Self::Recent => "recent",
            Self::Name => "name",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityFilter {
    #[default]
    All,
    Verified,
    AuditedPlus,
}

impl SecurityFilter {
    pub fn from_str_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "verified" | "verified_85" => Self::Verified,
            "audited_plus" | "audited" | "audited_70" => Self::AuditedPlus,
            _ => Self::All,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Verified => "verified",
            Self::AuditedPlus => "audited_plus",
        }
    }

    pub fn matches(&self, skill: &SkillEntry) -> bool {
        match self {
            Self::All => true,
            Self::Verified => {
                skill.security_score >= 85.0
                    || skill.security_tier.eq_ignore_ascii_case("VERIFIED")
            }
            Self::AuditedPlus => {
                skill.security_score >= 70.0
                    || skill.security_tier.eq_ignore_ascii_case("VERIFIED")
                    || skill.security_tier.eq_ignore_ascii_case("AUDITED")
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterOptions {
    pub query: String,
    pub category: String,
    pub security: SecurityFilter,
    pub sort: SortBy,
}

pub fn security_tier_for_score(score: f64) -> &'static str {
    if score >= 85.0 {
        "VERIFIED"
    } else if score >= 70.0 {
        "AUDITED"
    } else {
        "STANDARD"
    }
}

pub fn compute_composite_score(breakdown: &ScoreBreakdown, weights: &ScoringWeights) -> f64 {
    let raw = breakdown.stars * weights.stars
        + breakdown.forks * weights.forks
        + breakdown.contributions * weights.contributions
        + breakdown.trust * weights.trust
        + breakdown.security * weights.security;
    (raw * 10.0).round() / 10.0
}

pub fn filter_and_sort_skills<'a>(
    skills: &'a [SkillEntry],
    opts: &FilterOptions,
) -> Vec<&'a SkillEntry> {
    let q = opts.query.trim().to_ascii_lowercase();
    let cat = opts.category.trim().to_ascii_lowercase();

    let mut out: Vec<&'a SkillEntry> = skills
        .iter()
        .filter(|s| {
            if !cat.is_empty() && cat != "all" {
                let match_slug = s.category.eq_ignore_ascii_case(&cat);
                let match_label = s.category_label.eq_ignore_ascii_case(&cat);
                if !match_slug && !match_label {
                    return false;
                }
            }
            if !opts.security.matches(s) {
                return false;
            }
            if !q.is_empty() {
                let hay_match = s.repo.to_ascii_lowercase().contains(&q)
                    || s.name.to_ascii_lowercase().contains(&q)
                    || s.owner.to_ascii_lowercase().contains(&q)
                    || s.description.to_ascii_lowercase().contains(&q)
                    || s.category_label.to_ascii_lowercase().contains(&q)
                    || s.language.to_ascii_lowercase().contains(&q)
                    || s.topics.iter().any(|t| t.to_ascii_lowercase().contains(&q));
                if !hay_match {
                    return false;
                }
            }
            true
        })
        .collect();

    out.sort_by(|a, b| match opts.sort {
        SortBy::Rank => a
            .rank
            .cmp(&b.rank)
            .then_with(|| cmp_f64_desc(a.composite_score, b.composite_score)),
        SortBy::Security => cmp_f64_desc(a.security_score, b.security_score)
            .then_with(|| a.rank.cmp(&b.rank)),
        SortBy::Stars => b.stars.cmp(&a.stars).then_with(|| a.rank.cmp(&b.rank)),
        SortBy::Forks => b.forks.cmp(&a.forks).then_with(|| a.rank.cmp(&b.rank)),
        SortBy::Contributions => b
            .contributors_count
            .cmp(&a.contributors_count)
            .then_with(|| a.rank.cmp(&b.rank)),
        SortBy::Trust => cmp_f64_desc(a.score_breakdown.trust, b.score_breakdown.trust)
            .then_with(|| a.rank.cmp(&b.rank)),
        SortBy::Recent => b
            .pushed_at
            .cmp(&a.pushed_at)
            .then_with(|| a.days_since_push.cmp(&b.days_since_push))
            .then_with(|| a.rank.cmp(&b.rank)),
        SortBy::Name => a
            .name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.repo.to_ascii_lowercase().cmp(&b.repo.to_ascii_lowercase())),
    });

    out
}

pub fn category_counts(skills: &[SkillEntry]) -> Vec<(String, usize)> {
    let mut map: HashMap<String, usize> = HashMap::new();
    for s in skills {
        *map.entry(s.category.clone()).or_insert(0) += 1;
    }
    let mut pairs: Vec<(String, usize)> = map.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs
}

fn cmp_f64_desc(a: f64, b: f64) -> Ordering {
    b.partial_cmp(&a).unwrap_or(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_skill(
        rank: u32,
        repo: &str,
        category: &str,
        stars: u64,
        security: f64,
        pushed_at: &str,
    ) -> SkillEntry {
        let name = repo.split('/').nth(1).unwrap_or(repo).to_string();
        let owner = repo.split('/').next().unwrap_or("").to_string();
        SkillEntry {
            rank,
            id: repo.to_string(),
            repo: repo.to_string(),
            name,
            owner,
            category: category.to_string(),
            category_label: category.to_string(),
            stars,
            forks: stars / 10,
            contributors_count: 50,
            pushed_at: pushed_at.to_string(),
            composite_score: 100.0 - rank as f64,
            security_score: security,
            security_tier: security_tier_for_score(security).to_string(),
            score_breakdown: ScoreBreakdown {
                stars: 80.0,
                forks: 70.0,
                contributions: 75.0,
                trust: 85.0,
                security,
            },
            ..Default::default()
        }
    }

    #[test]
    fn test_composite_score_weights() {
        let w = ScoringWeights::default();
        let b = ScoreBreakdown {
            stars: 100.0,
            forks: 80.0,
            contributions: 90.0,
            trust: 80.0,
            security: 95.0,
        };
        // 25 + 12 + 22.5 + 12 + 19 = 90.5
        assert_eq!(compute_composite_score(&b, &w), 90.5);
    }

    #[test]
    fn test_security_tiers() {
        assert_eq!(security_tier_for_score(92.0), "VERIFIED");
        assert_eq!(security_tier_for_score(85.0), "VERIFIED");
        assert_eq!(security_tier_for_score(70.0), "AUDITED");
        assert_eq!(security_tier_for_score(62.5), "STANDARD");
    }

    #[test]
    fn test_filter_and_sort_security_and_category() {
        let list = vec![
            sample_skill(1, "org/alpha", "coding-dev", 10_000, 90.0, "2026-11-28T00:00:00Z"),
            sample_skill(2, "org/beta", "security-audit", 5_000, 75.0, "2026-11-29T00:00:00Z"),
            sample_skill(3, "org/gamma", "coding-dev", 20_000, 60.0, "2026-11-20T00:00:00Z"),
        ];

        let verified = filter_and_sort_skills(
            &list,
            &FilterOptions {
                security: SecurityFilter::Verified,
                ..Default::default()
            },
        );
        assert_eq!(verified.len(), 1);
        assert_eq!(verified[0].repo, "org/alpha");

        let by_stars = filter_and_sort_skills(
            &list,
            &FilterOptions {
                category: "coding-dev".to_string(),
                sort: SortBy::Stars,
                ..Default::default()
            },
        );
        assert_eq!(by_stars.len(), 2);
        assert_eq!(by_stars[0].repo, "org/gamma");
        assert_eq!(by_stars[1].repo, "org/alpha");
    }
}
