use std::collections::HashMap;

use openskill_core::{
    AppInfo, CatalogSeed, Category, CurationPolicy, FilterOptions, InstallProgressEvent,
    InstallTarget, InstalledSkill, SecurityFilter, SecurityScanReport, SkillEntry, SortBy,
};

use crate::dom::{storage_get, storage_set};

const STACK_STORAGE_KEY: &str = "openskill_my_stack_v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Catalog,
    Stack,
    Installed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Grid,
    List,
}

pub struct StoreState {
    pub is_desktop: bool,
    pub catalog: CatalogSeed,
    pub skills: Vec<SkillEntry>,
    pub categories: Vec<Category>,
    pub policy: Option<CurationPolicy>,
    pub active_tab: ActiveTab,
    pub category: String,
    pub security_filter: SecurityFilter,
    pub sort: SortBy,
    pub search: String,
    pub is_live_search: bool,
    pub view_mode: ViewMode,
    pub stack: Vec<String>,
    pub stack_cache: HashMap<String, SkillEntry>,
    pub pending_deep_link_skill: Option<String>,
    // Desktop state
    pub app_info: Option<AppInfo>,
    pub install_targets: Vec<InstallTarget>,
    pub selected_target: String,
    pub installed: Vec<InstalledSkill>,
    pub installing_repo: Option<String>,
    pub install_progress: Option<InstallProgressEvent>,
    pub active_detail_repo: Option<String>,
    pub active_scan_report: Option<SecurityScanReport>,
}

impl StoreState {
    pub fn new(is_desktop: bool) -> Self {
        let stack = load_saved_stack();
        Self {
            is_desktop,
            catalog: CatalogSeed::default(),
            skills: Vec::new(),
            categories: Vec::new(),
            policy: None,
            active_tab: ActiveTab::Catalog,
            category: "all".to_string(),
            security_filter: SecurityFilter::All,
            sort: SortBy::Rank,
            search: String::new(),
            is_live_search: false,
            view_mode: ViewMode::Grid,
            stack,
            stack_cache: HashMap::new(),
            pending_deep_link_skill: None,
            app_info: None,
            install_targets: Vec::new(),
            selected_target: "openskill".to_string(),
            installed: Vec::new(),
            installing_repo: None,
            install_progress: None,
            active_detail_repo: None,
            active_scan_report: None,
        }
    }

    pub fn sync_stack_cache(&mut self) {
        for s in &self.catalog.skills {
            if self.is_in_stack(&s.repo) {
                self.stack_cache.insert(s.repo.clone(), s.clone());
            }
        }
    }

    pub fn is_in_stack(&self, repo: &str) -> bool {
        self.stack.iter().any(|r| r.eq_ignore_ascii_case(repo))
    }

    pub fn toggle_stack(&mut self, skill: &SkillEntry) -> bool {
        if let Some(pos) = self
            .stack
            .iter()
            .position(|r| r.eq_ignore_ascii_case(&skill.repo))
        {
            self.stack.remove(pos);
            self.stack_cache.remove(&skill.repo);
            persist_stack(&self.stack);
            false
        } else {
            self.stack.push(skill.repo.clone());
            self.stack_cache.insert(skill.repo.clone(), skill.clone());
            persist_stack(&self.stack);
            true
        }
    }

    pub fn remove_from_stack(&mut self, repo: &str) {
        self.stack.retain(|r| !r.eq_ignore_ascii_case(repo));
        self.stack_cache.remove(repo);
        persist_stack(&self.stack);
    }

    pub fn clear_stack(&mut self) {
        self.stack.clear();
        self.stack_cache.clear();
        persist_stack(&self.stack);
    }

    pub fn find_skill(&self, repo: &str) -> Option<SkillEntry> {
        self.skills
            .iter()
            .find(|s| s.repo.eq_ignore_ascii_case(repo) || s.id.eq_ignore_ascii_case(repo))
            .or_else(|| {
                self.catalog.skills.iter().find(|s| {
                    s.repo.eq_ignore_ascii_case(repo) || s.id.eq_ignore_ascii_case(repo)
                })
            })
            .cloned()
            .or_else(|| self.stack_cache.get(repo).cloned())
    }

    pub fn find_installed(&self, repo: &str) -> Option<&InstalledSkill> {
        self.installed
            .iter()
            .find(|i| i.repo.eq_ignore_ascii_case(repo) && i.target_id == self.selected_target)
            .or_else(|| {
                self.installed
                    .iter()
                    .find(|i| i.repo.eq_ignore_ascii_case(repo))
            })
    }

    pub fn restore_catalog_view(&mut self) {
        self.skills = self.catalog.skills.clone();
        self.is_live_search = false;
    }

    pub fn source_skills_for_tab(&self) -> Vec<SkillEntry> {
        match self.active_tab {
            ActiveTab::Catalog => self.skills.clone(),
            ActiveTab::Stack => self
                .stack
                .iter()
                .filter_map(|repo| self.find_skill(repo))
                .collect(),
            ActiveTab::Installed => self
                .installed
                .iter()
                .map(|inst| {
                    self.find_skill(&inst.repo).unwrap_or_else(|| SkillEntry {
                        id: inst.repo.clone(),
                        repo: inst.repo.clone(),
                        name: inst.name.clone(),
                        owner: inst.repo.split('/').next().unwrap_or("").to_string(),
                        url: format!("https://github.com/{}", inst.repo),
                        category: "coding-dev".to_string(),
                        category_label: "Installed Skill".to_string(),
                        install_cli: format!("npx skills add {}", inst.repo),
                        clone_cmd: format!("git clone https://github.com/{}.git", inst.repo),
                        default_branch: inst.branch.clone(),
                        security_score: inst
                            .security_report
                            .as_ref()
                            .map(|r| r.score as f64)
                            .unwrap_or(80.0),
                        security_tier: "AUDITED".to_string(),
                        ..Default::default()
                    })
                })
                .collect(),
        }
    }

    pub fn filter_options(&self) -> FilterOptions {
        FilterOptions {
            query: self.search.clone(),
            category: self.category.clone(),
            security: self.security_filter,
            sort: self.sort,
        }
    }
}

fn load_saved_stack() -> Vec<String> {
    storage_get(STACK_STORAGE_KEY)
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
}

fn persist_stack(stack: &[String]) {
    if let Ok(json) = serde_json::to_string(stack) {
        storage_set(STACK_STORAGE_KEY, &json);
    }
}
