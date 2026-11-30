use std::collections::HashMap;

use openskill_core::{
    export_stack_sh, filter_and_sort_skills, security_tier_for_score, InstalledSkill,
    SecurityFilter, SkillEntry,
};

use crate::dom::{
    by_id, esc, format_compact, format_date_short, format_days_ago, format_int, format_rank,
    format_score, safe_url, set_hidden, set_html, set_text, toggle_class,
};
use crate::store::state::{ActiveTab, StoreState, ViewMode};

const DEFAULT_ICON: &str = "./assets/icons/skill_default.svg";

pub fn shell_html(is_desktop: bool) -> String {
    let back_link = if is_desktop {
        r#"<span class="desktop-mode-badge">DESKTOP APP</span>"#
    } else {
        r#"<a href="./index.html" class="back-landing-link" title="Back to OpenSkill Landing Page">&#8592; LANDING</a>"#
    };

    let installed_tab = if is_desktop {
        r#"<button class="tab-btn" id="tab-installed" data-action="tab-installed" role="tab" aria-selected="false">INSTALLED (<span id="installed-tab-count">0</span>)</button>"#
    } else {
        ""
    };

    let target_selector = if is_desktop {
        r#"<div class="sort-group" id="desktop-target-group">
            <label for="target-select" class="sort-label">TARGET</label>
            <select id="target-select" class="sort-select">
                <option value="openskill">~/.openskill/skills</option>
                <option value="antigravity">~/.gemini/config/skills</option>
                <option value="claude">~/.claude/skills</option>
                <option value="agents">~/.agents/skills</option>
            </select>
        </div>"#
    } else {
        ""
    };

    let sidebar_installed_link = if is_desktop {
        r##"<a href="#" class="sidebar-link" id="sidebar-installed-link" data-action="show-installed"><span>Installed (<span id="sidebar-installed-count">0</span>)</span></a>"##
    } else {
        ""
    };

    format!(
        r##"<div id="app">
        <!-- Row 1: Brand & System Header -->
        <header class="top-brand-bar">
            <div class="brand-left">
                {back_link}
                <img src="./assets/icons/openskill-mark.svg" alt="OpenSkill" class="brand-mark">
                <h1 class="brand-logo">OPENSKILL</h1>
                <span class="brand-divider" aria-hidden="true"></span>
                <span class="brand-sub">TOP 150 AGENT SKILLS STORE</span>
            </div>
            <div class="brand-right">
                <button class="header-pill-btn" id="methodology-btn" data-action="open-methodology" title="5-Factor Ranking &amp; 6-Gate Security Methodology" aria-label="Methodology and criteria">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="square" stroke-linejoin="miter"><path d="M12 20V10"/><path d="M18 20V4"/><path d="M6 20v-4"/></svg>
                    <span class="header-pill-label">CRITERIA</span>
                </button>
                <button class="icon-header-btn" id="settings-btn" data-action="open-settings" title="Settings &amp; Categories" aria-label="Settings and categories">
                    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="square" stroke-linejoin="miter"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
                </button>
                <button class="icon-header-btn" id="menu-btn" data-action="toggle-menu" title="Menu" aria-label="Menu">
                    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="square"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="21" y2="18"/></svg>
                </button>
            </div>
        </header>

        <!-- Row 2: Controls Toolbar -->
        <div class="top-controls-bar">
            <div class="controls-left">
                <div class="segmented-tabs" role="tablist">
                    <button class="tab-btn active" id="tab-catalog" data-action="tab-catalog" role="tab" aria-selected="true">TOP 150 SKILLS</button>
                    <button class="tab-btn" id="tab-stack" data-action="tab-stack" role="tab" aria-selected="false">MY STACK (<span id="stack-tab-count">0</span>)</button>
                    {installed_tab}
                </div>
                {target_selector}
                <button class="square-tool-btn" id="refresh-btn" data-action="refresh-catalog" title="Reload catalog / search GitHub" aria-label="Refresh catalog">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="square"><path d="M21.5 2v6h-6"/><path d="M2.5 22v-6h6"/><path d="M2 11.5a10 10 0 0 1 18.8-4.3L21.5 8"/><path d="M22 12.5a10 10 0 0 1-18.8 4.2L2.5 16"/></svg>
                </button>
            </div>

            <div class="controls-right">
                <button class="btn-contrast" id="export-stack-btn" data-action="export-stack">
                    <span>EXPORT STACK (<span id="export-stack-count">0</span>)</span>
                </button>

                <div class="sort-group">
                    <label for="sort-select" class="sort-label">SORT</label>
                    <select id="sort-select" class="sort-select">
                        <option value="rank">Top 150 Rank (Composite)</option>
                        <option value="security">Highest Security Score</option>
                        <option value="stars">Most Stars</option>
                        <option value="forks">Most Forks</option>
                        <option value="contributions">Most Contributions</option>
                        <option value="trust">Highest Trust</option>
                        <option value="recent">Most Recent</option>
                        <option value="name">Name (A-Z)</option>
                    </select>
                </div>

                <div class="search-box">
                    <input type="text" id="search-input" placeholder="Search 150 skills (Enter = GitHub)" aria-label="Search skills">
                    <button class="search-clear-btn hidden" id="search-clear-btn" data-action="clear-search" title="Clear search" aria-label="Clear search">&#10005;</button>
                </div>

                <div class="view-toggle" role="group" aria-label="View mode">
                    <button class="view-btn active" id="view-grid-btn" data-action="set-view" data-view="grid" title="Grid" aria-label="Grid view">
                        <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor"><rect x="1" y="1" width="6" height="6"/><rect x="9" y="1" width="6" height="6"/><rect x="1" y="9" width="6" height="6"/><rect x="9" y="9" width="6" height="6"/></svg>
                    </button>
                    <button class="view-btn" id="view-list-btn" data-action="set-view" data-view="list" title="List" aria-label="List view">
                        <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor"><rect x="1" y="2" width="14" height="2"/><rect x="1" y="7" width="14" height="2"/><rect x="1" y="12" width="14" height="2"/></svg>
                    </button>
                </div>
            </div>
        </div>

        <!-- Status & Desktop Install Progress Bars -->
        <div id="status-bar" class="status-bar hidden" role="status" aria-live="polite"></div>
        <div id="install-progress-bar" class="install-progress-bar hidden" role="status" aria-live="polite">
            <span id="install-progress-text">Installing...</span>
            <div class="install-progress-track"><div id="install-progress-fill" class="install-progress-fill" style="width:0%"></div></div>
        </div>

        <!-- Main Content -->
        <main class="main-content">
            <div class="category-bar" id="category-bar" role="navigation" aria-label="Skill categories and security tiers">
                <div class="category-pills" id="category-pills"></div>
                <div class="security-filter-group" id="security-filter-group" role="group" aria-label="Security tier filter">
                    <button class="sec-filter-btn active" id="sec-filter-all" data-action="filter-security" data-security="all">ALL TIERS</button>
                    <button class="sec-filter-btn" id="sec-filter-verified" data-action="filter-security" data-security="verified">VERIFIED 85+</button>
                    <button class="sec-filter-btn" id="sec-filter-audited" data-action="filter-security" data-security="audited_plus">AUDITED+ 70+</button>
                </div>
            </div>

            <section id="section-store" class="app-section">
                <div class="section-header-row">
                    <h2 class="section-title" id="store-title">TOP 150 AGENT SKILL REPOSITORIES</h2>
                    <div class="section-summary" id="section-summary"></div>
                </div>
                <div class="apps-grid" id="skills-grid">
                    <div class="loading">
                        <div class="spinner"></div>
                        <p>Loading Top 150 Open-Source Skill repositories...</p>
                    </div>
                </div>
            </section>
        </main>

        <!-- Skill Detail Modal -->
        <div id="skill-detail-modal" class="modal modal-large hidden" role="dialog" aria-modal="true" aria-labelledby="detail-modal-title">
            <div class="modal-content">
                <div class="modal-header">
                    <span class="modal-header-label" id="detail-modal-title">SKILL REPOSITORY &amp; SECURITY AUDIT</span>
                    <button class="btn-close" data-action="close-detail-modal" aria-label="Close">&#10005;</button>
                </div>
                <div class="modal-body" id="skill-detail-content"></div>
            </div>
        </div>

        <!-- Methodology / Criteria Modal -->
        <div id="methodology-modal" class="modal modal-large hidden" role="dialog" aria-modal="true" aria-labelledby="methodology-modal-title">
            <div class="modal-content">
                <div class="modal-header">
                    <span class="modal-header-label" id="methodology-modal-title">5-FACTOR RANKING &amp; 6-GATE SECURITY METHODOLOGY</span>
                    <button class="btn-close" data-action="close-methodology-modal" aria-label="Close">&#10005;</button>
                </div>
                <div class="modal-body" id="methodology-content"></div>
            </div>
        </div>

        <!-- Export Stack Modal -->
        <div id="export-modal" class="modal modal-medium hidden" role="dialog" aria-modal="true" aria-labelledby="export-modal-title">
            <div class="modal-content">
                <div class="modal-header">
                    <span class="modal-header-label" id="export-modal-title">INSTALL &amp; EXPORT SKILL STACK</span>
                    <button class="btn-close" data-action="close-export-modal" aria-label="Close">&#10005;</button>
                </div>
                <div class="modal-body" id="export-content"></div>
            </div>
        </div>

        <!-- Menu Sidebar -->
        <aside id="menu-sidebar" class="sidebar hidden" aria-label="Store navigation and settings">
            <div class="sidebar-header">
                <img src="./assets/icons/openskill-mark.svg" alt="" class="brand-mark-lg">
                <h2>OPENSKILL</h2>
                <button class="btn-close" data-action="toggle-menu" aria-label="Close menu">&#10005;</button>
            </div>
            <nav class="sidebar-nav">
                <a href="#" class="sidebar-link active" id="sidebar-all-link" data-action="show-all-skills"><span>Top 150 Skills</span></a>
                <a href="#" class="sidebar-link" id="sidebar-stack-link" data-action="show-stack"><span>My Stack (<span id="sidebar-stack-count">0</span>)</span></a>
                {sidebar_installed_link}
                <a href="#" class="sidebar-link" data-action="open-methodology"><span>5-Factor Methodology</span></a>
                <div class="sidebar-divider"></div>
                <h3 class="sidebar-title">Categories</h3>
                <div id="sidebar-categories"></div>
                <div class="sidebar-divider"></div>
                <h3 class="sidebar-title">GitHub API Settings</h3>
                <div class="sidebar-settings">
                    <label for="github-token-input" class="settings-label">GitHub token (optional, saved in localStorage for live GitHub search)</label>
                    <div class="settings-row">
                        <input type="password" id="github-token-input" placeholder="ghp_... or github_pat_..." class="settings-input" autocomplete="off">
                        <button class="btn-outline btn-small" data-action="save-token">SAVE</button>
                    </div>
                    <div class="settings-actions-row">
                        <button class="btn-text btn-small" id="clear-token-btn" data-action="clear-token">CLEAR TOKEN</button>
                    </div>
                    <p class="settings-hint" id="token-status-hint">Using anonymous rate limit (60 req/hr).</p>
                </div>
            </nav>
            <div class="sidebar-footer">
                <p>OPENSKILL &bull; 100% RUST WASM + TAURI</p>
            </div>
        </aside>

        <!-- Overlay -->
        <div id="modal-overlay" class="modal-overlay hidden" data-action="close-all-modals"></div>
    </div>"##
    )
}

pub fn show_status(msg: &str) {
    set_text("status-bar", msg);
    set_hidden("status-bar", false);
}

pub fn render_install_progress(st: &StoreState) {
    if let Some(ev) = &st.install_progress {
        set_hidden("install-progress-bar", false);
        set_text(
            "install-progress-text",
            &format!("[{}] {}: {} ({}%)", ev.stage.to_uppercase(), ev.repo, ev.message, ev.progress),
        );
        if let Some(el) = by_id("install-progress-fill") {
            let _ = el.set_attribute("style", &format!("width:{}%", ev.progress.min(100)));
        }
    } else {
        set_hidden("install-progress-bar", true);
    }
}

pub fn render_desktop_targets(st: &StoreState) {
    if !st.is_desktop || st.install_targets.is_empty() {
        return;
    }
    let options: String = st
        .install_targets
        .iter()
        .map(|t| {
            let sel = if t.id == st.selected_target { " selected" } else { "" };
            format!(
                r#"<option value="{}"{}>{}</option>"#,
                esc(&t.id),
                sel,
                esc(&t.label)
            )
        })
        .collect();
    set_html("target-select", &options);
}

pub fn render_all(st: &StoreState) {
    let source = st.source_skills_for_tab();
    let opts = st.filter_options();
    let filtered = filter_and_sort_skills(&source, &opts);

    // Counters
    let stack_n = st.stack.len().to_string();
    set_text("stack-tab-count", &stack_n);
    set_text("export-stack-count", &stack_n);
    set_text("sidebar-stack-count", &stack_n);
    if st.is_desktop {
        let inst_n = st.installed.len().to_string();
        set_text("installed-tab-count", &inst_n);
        set_text("sidebar-installed-count", &inst_n);
    }

    // Tabs
    toggle_class("tab-catalog", "active", st.active_tab == ActiveTab::Catalog);
    toggle_class("tab-stack", "active", st.active_tab == ActiveTab::Stack);
    if st.is_desktop {
        toggle_class("tab-installed", "active", st.active_tab == ActiveTab::Installed);
        toggle_class("sidebar-installed-link", "active", st.active_tab == ActiveTab::Installed);
    }
    toggle_class(
        "sidebar-all-link",
        "active",
        st.active_tab == ActiveTab::Catalog && st.category == "all",
    );
    toggle_class("sidebar-stack-link", "active", st.active_tab == ActiveTab::Stack);

    // Security tier filter buttons
    toggle_class("sec-filter-all", "active", st.security_filter == SecurityFilter::All);
    toggle_class(
        "sec-filter-verified",
        "active",
        st.security_filter == SecurityFilter::Verified,
    );
    toggle_class(
        "sec-filter-audited",
        "active",
        st.security_filter == SecurityFilter::AuditedPlus,
    );

    // View mode
    let is_list = st.view_mode == ViewMode::List;
    toggle_class("view-grid-btn", "active", !is_list);
    toggle_class("view-list-btn", "active", is_list);
    toggle_class("skills-grid", "apps-grid--list", is_list);

    // Search clear button
    set_hidden("search-clear-btn", st.search.trim().is_empty());

    // Category pills & sidebar categories
    render_categories(st, &source);

    // Section Title & Summary
    let title = match st.active_tab {
        ActiveTab::Stack => format!("MY SKILL STACK ({})", st.stack.len()),
        ActiveTab::Installed => format!("INSTALLED SKILLS ({})", st.installed.len()),
        ActiveTab::Catalog => {
            if st.is_live_search && !st.search.trim().is_empty() {
                format!("LIVE GITHUB RESULTS FOR \"{}\"", st.search.trim().to_uppercase())
            } else if st.category != "all" {
                st.categories
                    .iter()
                    .find(|c| {
                        c.id.eq_ignore_ascii_case(&st.category)
                            || c.name.eq_ignore_ascii_case(&st.category)
                    })
                    .map(|c| c.name.to_uppercase())
                    .unwrap_or_else(|| st.category.to_uppercase())
            } else {
                format!("TOP {} AGENT SKILL REPOSITORIES", st.catalog.skills.len().max(150))
            }
        }
    };
    set_text("store-title", &title);

    let snap = if st.catalog.generated_at.is_empty() {
        String::new()
    } else {
        format!(" • SNAPSHOT {}", format_date_short(&st.catalog.generated_at))
    };
    let sec_note = match st.security_filter {
        SecurityFilter::All => "",
        SecurityFilter::Verified => " • VERIFIED 85+",
        SecurityFilter::AuditedPlus => " • AUDITED+ 70+",
    };
    set_text(
        "section-summary",
        &format!("SHOWING {} REPOSITORIES{}{}", filtered.len(), sec_note, snap),
    );

    render_install_progress(st);

    if filtered.is_empty() {
        let empty_html = match st.active_tab {
            ActiveTab::Stack => r#"<div class="no-results">
                <p>Your stack is empty. Click <strong>+ STACK</strong> on any skill card to build your multi-repo setup.</p>
                <button class="btn btn-primary btn-small" data-action="tab-catalog">BROWSE TOP 150 SKILLS</button>
            </div>"#
                .to_string(),
            ActiveTab::Installed => r#"<div class="no-results">
                <p>No skills installed locally yet. Click <strong>1-CLICK INSTALL</strong> on any skill card.</p>
                <button class="btn btn-primary btn-small" data-action="tab-catalog">BROWSE TOP 150 SKILLS</button>
            </div>"#
                .to_string(),
            ActiveTab::Catalog => {
                if !st.search.trim().is_empty() {
                    let q_esc = esc(st.search.trim());
                    let q_upper = esc(&st.search.trim().to_uppercase());
                    format!(
                        r#"<div class="no-results">
                        <p>No local Top 150 match for "{q_esc}".</p>
                        <div class="export-actions-row">
                            <button class="btn btn-lime btn-small" data-action="search-github">SEARCH ALL GITHUB FOR "{q_upper}"</button>
                            <button class="btn btn-secondary btn-small" data-action="clear-search">RESET SEARCH</button>
                        </div>
                    </div>"#
                    )
                } else {
                    r#"<div class="no-results"><p>No skill repositories match the active category and security filters.</p></div>"#.to_string()
                }
            }
        };
        set_html("skills-grid", &empty_html);
        return;
    }

    let mut cards = String::with_capacity(filtered.len() * 1400);
    for skill in filtered {
        let in_stack = st.is_in_stack(&skill.repo);
        let installed = st.find_installed(&skill.repo);
        let is_installing = st
            .installing_repo
            .as_deref()
            .map(|r| r.eq_ignore_ascii_case(&skill.repo))
            .unwrap_or(false);
        cards.push_str(&skill_card_html(skill, in_stack, st.is_desktop, installed, is_installing));
    }
    set_html("skills-grid", &cards);
}

fn render_categories(st: &StoreState, source: &[SkillEntry]) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for s in source {
        *counts.entry(s.category.to_ascii_lowercase()).or_insert(0) += 1;
        *counts.entry(s.category_label.to_ascii_lowercase()).or_insert(0) += 1;
    }

    let mut pills = format!(
        r#"<button class="category-pill {}" data-action="filter-category" data-category="all">
            <span>ALL</span>
            <span class="category-pill-count">{}</span>
        </button>"#,
        if st.category == "all" { "active" } else { "" },
        source.len()
    );

    let mut sidebar = String::new();

    for c in &st.categories {
        let count = counts
            .get(&c.id.to_ascii_lowercase())
            .or_else(|| counts.get(&c.name.to_ascii_lowercase()))
            .copied()
            .unwrap_or(0);
        let active = st.category.eq_ignore_ascii_case(&c.id)
            || st.category.eq_ignore_ascii_case(&c.name);
        let act_cls = if active { "active" } else { "" };

        pills.push_str(&format!(
            r#"<button class="category-pill {act_cls}" data-action="filter-category" data-category="{}" title="{}">
                <span>{}</span>
                <span class="category-pill-count">{count}</span>
            </button>"#,
            esc(&c.id),
            esc(&c.description),
            esc(&c.name),
        ));

        sidebar.push_str(&format!(
            r##"<div class="sidebar-category">
                <a href="#" class="sidebar-link {act_cls}" data-action="filter-category" data-category="{}">
                    <span>{}</span>
                    <span class="sidebar-count">{count}</span>
                </a>
            </div>"##,
            esc(&c.id),
            esc(&c.name),
        ));
    }

    set_html("category-pills", &pills);
    set_html("sidebar-categories", &sidebar);
}

fn tier_badge_html(skill: &SkillEntry) -> String {
    let tier = if skill.security_tier.is_empty() {
        security_tier_for_score(skill.security_score)
    } else {
        skill.security_tier.as_str()
    };
    let cls = match tier.to_ascii_uppercase().as_str() {
        "VERIFIED" => "tier-badge tier-badge--verified",
        "AUDITED" => "tier-badge tier-badge--audited",
        _ => "tier-badge tier-badge--standard",
    };
    format!(
        r#"<span class="{cls}" title="Security Audit Score: {}/100 ({})">{} {}</span>"#,
        skill.security_score.round() as u32,
        esc(tier),
        esc(tier),
        skill.security_score.round() as u32
    )
}

fn skill_card_html(
    skill: &SkillEntry,
    in_stack: bool,
    is_desktop: bool,
    installed: Option<&InstalledSkill>,
    is_installing: bool,
) -> String {
    let repo_attr = esc(&skill.repo);
    let gh_href = esc(&safe_url(&skill.url));
    let avatar_raw = safe_url(&skill.avatar_url);
    let avatar_src = if avatar_raw.is_empty() {
        DEFAULT_ICON.to_string()
    } else {
        esc(&avatar_raw)
    };

    let rank_str = format_rank(skill.rank);
    let rank_cls = if skill.rank == 0 {
        "rank-badge rank-badge--live"
    } else if skill.rank <= 3 {
        "rank-badge rank-badge--top3"
    } else {
        "rank-badge"
    };

    let installed_badge = if installed.is_some() {
        r#"<span class="tier-badge tier-badge--installed">INSTALLED</span>"#
    } else {
        ""
    };

    let card_cls = format!(
        "app-card{}{}",
        if in_stack { " in-stack" } else { "" },
        if installed.is_some() { " is-installed" } else { "" }
    );

    let cat_label = if skill.category_label.is_empty() {
        &skill.category
    } else {
        &skill.category_label
    };

    let contrib_str = if skill.rank == 0 && skill.contributors_count == 0 {
        "N/A".to_string()
    } else {
        format_compact(skill.contributors_count)
    };

    let lang_chip = if !skill.language.is_empty() {
        format!(r#"<span class="agent-chip">{}</span>"#, esc(&skill.language))
    } else {
        String::new()
    };

    let skill_md_chip = if skill.has_skill_md {
        r#"<span class="meta-chip meta-chip--accent">SKILL.md</span>"#
    } else {
        r#"<span class="meta-chip">Skill Pack</span>"#
    };

    let primary_btn = if is_desktop {
        if is_installing {
            r#"<button class="btn btn-lime btn-small btn-install-cli" disabled>INSTALLING...</button>"#.to_string()
        } else if installed.is_some() {
            format!(
                r#"<button class="btn btn-lime btn-small btn-install-cli" data-action="desktop-open-folder" data-skill-id="{repo_attr}">OPEN FOLDER</button>"#
            )
        } else {
            format!(
                r#"<button class="btn btn-primary btn-small btn-install-cli" data-action="desktop-install" data-skill-id="{repo_attr}">1-CLICK INSTALL</button>"#
            )
        }
    } else {
        format!(
            r#"<button class="btn btn-secondary btn-small btn-install-cli" data-action="install-cli" data-skill-id="{repo_attr}" title="Copy: {}">INSTALL CLI</button>"#,
            esc(&skill.install_cli)
        )
    };

    let stack_btn_cls = if in_stack {
        "btn btn-outline btn-small btn-stack is-added"
    } else {
        "btn btn-outline btn-small btn-stack"
    };
    let stack_btn_label = if in_stack { "&#10003; STACK" } else { "+ STACK" };

    let desc = if skill.description.is_empty() {
        "Open-source AI agent skill repository."
    } else {
        &skill.description
    };

    format!(
        r#"<article class="{card_cls}" data-action="detail" data-skill-id="{repo_attr}">
            <div class="app-card-top">
                <div class="app-card-badges">
                    <span class="{rank_cls}">{}</span>
                    {}
                    {installed_badge}
                </div>
                <button class="github-link-btn" title="Open repository on GitHub" data-action="open-url" data-url="{gh_href}">GITHUB &#8599;</button>
            </div>

            <div class="app-card-header">
                <img src="{avatar_src}" alt="{}" class="app-icon" loading="lazy" data-fallback="{DEFAULT_ICON}" />
                <div class="app-card-titles">
                    <div class="app-name" title="{repo_attr}">{}</div>
                    <span class="author-badge">BY {}</span>
                </div>
            </div>

            <p class="app-desc">{}</p>

            <div class="metrics-grid" aria-label="Repository metrics">
                <div class="metric-cell" title="{} GitHub stars">
                    <span class="metric-label">&#9733; STARS</span>
                    <span class="metric-val">{}</span>
                </div>
                <div class="metric-cell" title="{} GitHub forks">
                    <span class="metric-label">&#9282; FORKS</span>
                    <span class="metric-val">{}</span>
                </div>
                <div class="metric-cell" title="{} contributors">
                    <span class="metric-label">&#128101; CONTRIB</span>
                    <span class="metric-val">{contrib_str}</span>
                </div>
                <div class="metric-cell metric-cell--score" title="Composite score {}/100">
                    <span class="metric-label">&#9889; SCORE</span>
                    <span class="metric-val">{}/100</span>
                </div>
            </div>

            <div class="skill-tags-row">
                <span class="category-chip" title="{}">{}</span>
                <span class="meta-chip">{}</span>
                {skill_md_chip}
                {lang_chip}
            </div>

            <div class="app-actions">
                {primary_btn}
                <button class="{stack_btn_cls}" data-action="toggle-stack" data-skill-id="{repo_attr}">{stack_btn_label}</button>
                <button class="btn btn-text btn-small" data-action="detail" data-skill-id="{repo_attr}">DETAILS</button>
            </div>
        </article>"#,
        esc(&rank_str),
        tier_badge_html(skill),
        esc(&skill.name),
        esc(&skill.name),
        esc(&skill.owner.to_uppercase()),
        esc(desc),
        format_int(skill.stars),
        format_compact(skill.stars),
        format_int(skill.forks),
        format_compact(skill.forks),
        format_int(skill.contributors_count),
        format_score(skill.composite_score),
        format_score(skill.composite_score),
        esc(cat_label),
        esc(cat_label),
        esc(if skill.license.is_empty() { "Custom" } else { &skill.license }),
    )
}

pub fn render_skill_detail(st: &StoreState, skill: &SkillEntry) {
    let repo_attr = esc(&skill.repo);
    let gh_href = esc(&safe_url(&skill.url));
    let home_href = safe_url(&skill.homepage);
    let avatar_raw = safe_url(&skill.avatar_url);
    let avatar_src = if avatar_raw.is_empty() {
        DEFAULT_ICON.to_string()
    } else {
        esc(&avatar_raw)
    };
    let in_stack = st.is_in_stack(&skill.repo);
    let installed = st.find_installed(&skill.repo);
    let is_installing = st
        .installing_repo
        .as_deref()
        .map(|r| r.eq_ignore_ascii_case(&skill.repo))
        .unwrap_or(false);

    let w = &st.catalog.weights;
    let sb = &skill.score_breakdown;
    let total_skills = st.catalog.skills.len().max(150);
    let rank_display = if skill.rank > 0 {
        format!("#{} of {}", skill.rank, total_skills)
    } else {
        "Live Search".to_string()
    };

    let install_cli = if skill.install_cli.is_empty() {
        format!("npx skills add {}", skill.repo)
    } else {
        skill.install_cli.clone()
    };
    let clone_cmd = if skill.clone_cmd.is_empty() {
        format!("git clone https://github.com/{}.git", skill.repo)
    } else {
        skill.clone_cmd.clone()
    };

    let checks = &skill.security_checks;
    let checklist = [
        ("OSI License", checks.osi_license),
        ("SECURITY.md Policy", checks.has_security_policy),
        ("No Root Binaries", checks.no_root_binaries),
        ("Inspectable Source", checks.inspectable_source),
        ("Active Maintenance", checks.active_maintenance),
        ("Tagged Releases", checks.has_releases_or_tags),
        ("Established Owner", checks.established_owner),
    ];

    let checklist_html: String = checklist
        .iter()
        .map(|(label, ok)| {
            let cls = if *ok {
                "audit-check-item audit-check-item--pass"
            } else {
                "audit-check-item audit-check-item--warn"
            };
            let icon = if *ok { "&#10003;" } else { "&#9888;" };
            format!(r#"<div class="{cls}"><span class="audit-icon">{icon}</span><span>{}</span></div>"#, esc(label))
        })
        .collect();

    let notes_html = if !skill.security_notes.is_empty() {
        format!(
            r#"<div class="security-warning" style="margin-top:10px;">&#9888; {}</div>"#,
            skill
                .security_notes
                .iter()
                .map(|n| esc(n))
                .collect::<Vec<_>>()
                .join(" • ")
        )
    } else {
        String::new()
    };

    let desktop_section = if st.is_desktop {
        let scan_report = st
            .active_scan_report
            .as_ref()
            .or_else(|| installed.and_then(|i| i.security_report.as_ref()));

        let scan_html = if let Some(rep) = scan_report {
            let findings_html = if rep.findings.is_empty() {
                r#"<div style="color:var(--accent-green);margin-top:6px;">&#10003; Zero suspicious scripts or binary findings detected locally.</div>"#.to_string()
            } else {
                let items: String = rep
                    .findings
                    .iter()
                    .map(|f| {
                        format!(
                            r#"<div>[{}] {} ({}) — {}</div>"#,
                            esc(&f.severity),
                            esc(&f.code),
                            esc(&f.path),
                            esc(&f.message)
                        )
                    })
                    .collect();
                format!(r#"<div class="scan-findings-list">{items}</div>"#)
            };
            format!(
                r#"<div class="desktop-scan-box">
                    <div class="desktop-scan-header">
                        <strong>LOCAL RUST SECURITY SCAN: {} (RISK: {} • {}/100)</strong>
                        <span>{} files • {} bytes</span>
                    </div>
                    <div class="scan-hash">SHA-256 Manifest: {}</div>
                    {findings_html}
                </div>"#,
                if rep.passed { "PASSED" } else { "WARNINGS" },
                esc(&rep.risk_level),
                rep.score,
                rep.file_count,
                format_int(rep.total_bytes),
                esc(&rep.sha256_manifest)
            )
        } else {
            String::new()
        };

        let desktop_btns = if let Some(inst) = installed {
            format!(
                r#"<div class="export-actions-row">
                    <button class="btn btn-lime btn-small" data-action="desktop-open-folder" data-skill-id="{repo_attr}">OPEN FOLDER</button>
                    <button class="btn btn-secondary btn-small" data-action="desktop-audit" data-skill-id="{repo_attr}">RUN LOCAL AUDIT</button>
                    <button class="btn btn-danger btn-small" data-action="desktop-uninstall" data-skill-id="{repo_attr}">UNINSTALL</button>
                </div>
                <p class="settings-hint">Installed at: {}</p>"#,
                esc(&inst.install_path)
            )
        } else if is_installing {
            r#"<button class="btn btn-lime btn-small" disabled>INSTALLING TO LOCAL TARGET...</button>"#.to_string()
        } else {
            format!(
                r#"<button class="btn btn-lime btn-small" data-action="desktop-install" data-skill-id="{repo_attr}">1-CLICK INSTALL TO {}</button>"#,
                esc(&st.selected_target.to_uppercase())
            )
        };

        format!(
            r#"<div class="detail-section">
                <h3 class="detail-section-title">Desktop Local Installer &amp; Rust Security Scanner</h3>
                {desktop_btns}
                {scan_html}
            </div>"#
        )
    } else {
        String::new()
    };

    let home_btn = if !home_href.is_empty() {
        format!(
            r#"<button class="btn btn-secondary" data-action="open-url" data-url="{}">WEBSITE &#8599;</button>"#,
            esc(&home_href)
        )
    } else {
        String::new()
    };

    let topics_html = if !skill.topics.is_empty() {
        let tags: String = skill
            .topics
            .iter()
            .map(|t| format!(r#"<span class="tag">#{}</span>"#, esc(t)))
            .collect();
        format!(r#"<div class="app-tags">{tags}</div>"#)
    } else {
        String::new()
    };

    let last_push = if skill.pushed_at.is_empty() {
        "-".to_string()
    } else {
        format!(
            "{} ({})",
            format_date_short(&skill.pushed_at),
            format_days_ago(skill.days_since_push)
        )
    };

    let html = format!(
        r#"<div class="app-detail-header">
            <img src="{avatar_src}" alt="{}" class="app-detail-icon" data-fallback="{DEFAULT_ICON}" />
            <div class="app-detail-info">
                <div class="detail-title-row">
                    <h1 class="app-detail-name">{}</h1>
                    <span class="rank-badge {}">{}</span>
                    {}
                    <span class="category-chip">{}</span>
                </div>
                <div class="app-detail-repo-path">{repo_attr} &bull; {}</div>
                <p class="app-detail-tagline">{}</p>

                <div class="detail-score-strip">
                    <div class="score-summary-card">
                        <span class="score-summary-label">Composite Score</span>
                        <span class="score-summary-value score-summary-value--accent">{}<span style="font-size:11px;color:var(--text-tertiary)"> / 100</span></span>
                    </div>
                    <div class="score-summary-card">
                        <span class="score-summary-label">Security Audit</span>
                        <span class="score-summary-value score-summary-value--cyan">{}<span style="font-size:11px;color:var(--text-tertiary)"> / 100</span></span>
                    </div>
                    <div class="score-summary-card">
                        <span class="score-summary-label">Trust &amp; Quality</span>
                        <span class="score-summary-value">{}<span style="font-size:11px;color:var(--text-tertiary)"> / 100</span></span>
                    </div>
                    <div class="score-summary-card">
                        <span class="score-summary-label">Catalog Rank</span>
                        <span class="score-summary-value">{}</span>
                    </div>
                </div>

                <div class="app-detail-meta">
                    <div class="meta-item"><span class="meta-label">&#9733; Stars</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">&#9282; Forks</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">&#128101; Contributors</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">Open Issues</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">License</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">Language</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">Branch</span><span class="meta-value">{}</span></div>
                    <div class="meta-item"><span class="meta-label">Last Push</span><span class="meta-value">{}</span></div>
                </div>

                <div class="app-actions">
                    <button class="btn {}" data-action="toggle-stack-detail" data-skill-id="{repo_attr}">{}</button>
                    <button class="btn btn-secondary" data-action="open-url" data-url="{gh_href}">OPEN ON GITHUB &#8599;</button>
                    {home_btn}
                </div>
            </div>
        </div>

        {desktop_section}

        <div class="detail-section">
            <h3 class="detail-section-title">5-Factor Weighted Score Breakdown</h3>
            <div class="breakdown-grid">
                <div class="breakdown-item">
                    <div class="breakdown-row">
                        <span class="breakdown-name">Stars Popularity <span class="breakdown-weight">({}%)</span></span>
                        <span class="breakdown-score">{} / 100</span>
                    </div>
                    <div class="breakdown-track"><div class="breakdown-fill" style="width:{}%"></div></div>
                </div>
                <div class="breakdown-item">
                    <div class="breakdown-row">
                        <span class="breakdown-name">Forks &amp; Reuse <span class="breakdown-weight">({}%)</span></span>
                        <span class="breakdown-score">{} / 100</span>
                    </div>
                    <div class="breakdown-track"><div class="breakdown-fill breakdown-fill--blue" style="width:{}%"></div></div>
                </div>
                <div class="breakdown-item">
                    <div class="breakdown-row">
                        <span class="breakdown-name">Contributions &amp; Activity <span class="breakdown-weight">({}%)</span></span>
                        <span class="breakdown-score">{} / 100</span>
                    </div>
                    <div class="breakdown-track"><div class="breakdown-fill breakdown-fill--cyan" style="width:{}%"></div></div>
                </div>
                <div class="breakdown-item">
                    <div class="breakdown-row">
                        <span class="breakdown-name">Trust &amp; Skill Quality <span class="breakdown-weight">({}%)</span></span>
                        <span class="breakdown-score">{} / 100</span>
                    </div>
                    <div class="breakdown-track"><div class="breakdown-fill breakdown-fill--purple" style="width:{}%"></div></div>
                </div>
                <div class="breakdown-item breakdown-item--wide">
                    <div class="breakdown-row">
                        <span class="breakdown-name">Security Audit Score <span class="breakdown-weight">({}%)</span></span>
                        <span class="breakdown-score">{} / 100</span>
                    </div>
                    <div class="breakdown-track"><div class="breakdown-fill breakdown-fill--green" style="width:{}%"></div></div>
                </div>
            </div>
        </div>

        <div class="detail-section">
            <h3 class="detail-section-title">Security Audit Checklist (Gate 6)</h3>
            <div class="audit-checklist-grid">{checklist_html}</div>
            {notes_html}
        </div>

        <div class="detail-section">
            <h3 class="detail-section-title">Install CLI &amp; Manual Setup</h3>
            <div class="install-commands-list">
                <div class="cmd-block">
                    <span class="cmd-label">Skills CLI (Recommended)</span>
                    <div class="cmd-row">
                        <code class="cmd-code">{}</code>
                        <button class="btn btn-lime btn-small" data-action="copy-text" data-copy="{}">COPY</button>
                    </div>
                </div>
                <div class="cmd-block">
                    <span class="cmd-label">Git Clone</span>
                    <div class="cmd-row">
                        <code class="cmd-code">{}</code>
                        <button class="btn btn-outline btn-small" data-action="copy-text" data-copy="{}">COPY</button>
                    </div>
                </div>
                <div class="manual-paths-grid">
                    <div class="manual-path-card">
                        <div class="manual-path-agent">Claude Code</div>
                        <div class="manual-path-dir">.claude/skills/{}/</div>
                    </div>
                    <div class="manual-path-card">
                        <div class="manual-path-agent">Gemini / Antigravity</div>
                        <div class="manual-path-dir">.gemini/config/skills/{}/</div>
                    </div>
                    <div class="manual-path-card">
                        <div class="manual-path-agent">Codex / Universal</div>
                        <div class="manual-path-dir">.agents/skills/{}/</div>
                    </div>
                </div>
            </div>
        </div>
        {topics_html}"#,
        esc(&skill.name),
        esc(&skill.name),
        if skill.rank > 0 && skill.rank <= 3 { "rank-badge--top3" } else { "" },
        esc(&format_rank(skill.rank)),
        tier_badge_html(skill),
        esc(if skill.category_label.is_empty() { &skill.category } else { &skill.category_label }),
        esc(&skill.owner_type),
        esc(if skill.description.is_empty() { "Open-source AI agent skill repository." } else { &skill.description }),
        format_score(skill.composite_score),
        skill.security_score.round() as u32,
        sb.trust.round() as u32,
        esc(&rank_display),
        format_int(skill.stars),
        format_int(skill.forks),
        format_int(skill.contributors_count),
        format_int(skill.open_issues),
        esc(if skill.license.is_empty() { "Custom" } else { &skill.license }),
        esc(if skill.language.is_empty() { "-" } else { &skill.language }),
        esc(if skill.default_branch.is_empty() { "main" } else { &skill.default_branch }),
        esc(&last_push),
        if in_stack { "btn-lime" } else { "btn-primary" },
        if in_stack { "&#10003; IN MY STACK" } else { "+ ADD TO STACK" },
        (w.stars * 100.0).round() as u32,
        sb.stars.round() as u32,
        sb.stars.clamp(0.0, 100.0).round() as u32,
        (w.forks * 100.0).round() as u32,
        sb.forks.round() as u32,
        sb.forks.clamp(0.0, 100.0).round() as u32,
        (w.contributions * 100.0).round() as u32,
        sb.contributions.round() as u32,
        sb.contributions.clamp(0.0, 100.0).round() as u32,
        (w.trust * 100.0).round() as u32,
        sb.trust.round() as u32,
        sb.trust.clamp(0.0, 100.0).round() as u32,
        (w.security * 100.0).round() as u32,
        sb.security.round() as u32,
        sb.security.clamp(0.0, 100.0).round() as u32,
        esc(&install_cli),
        esc(&install_cli),
        esc(&clone_cmd),
        esc(&clone_cmd),
        esc(&skill.name),
        esc(&skill.name),
        esc(&skill.name),
    );

    set_html("skill-detail-content", &html);
    set_hidden("skill-detail-modal", false);
    set_hidden("modal-overlay", false);
}

pub fn render_methodology_modal(st: &StoreState) {
    let w = &st.catalog.weights;
    let gates: Vec<String> = st
        .policy
        .as_ref()
        .filter(|p| !p.gates.is_empty())
        .map(|p| p.gates.clone())
        .unwrap_or_else(|| {
            vec![
                "Gate 1 — Popularity & Maturity: Real GitHub stars, forks, repository age, and owner maturity.".to_string(),
                "Gate 2 — Active Maintenance: Non-fork, non-archived, recent push activity, and real contributors.".to_string(),
                "Gate 3 — License & Spam Hygiene: Approved open-source license and zero malware/bypass indicators.".to_string(),
                "Gate 4 — Verified Skill Structure: Real SKILL.md, skills/ directories, or canonical agent skill manifests.".to_string(),
                "Gate 5 — 5-Factor Composite Ranking: Transparent 0-100 score across Stars, Forks, Contributions, Trust, and Security.".to_string(),
                "Gate 6 — Security Audit & Desktop Verification: OSI license, SECURITY.md, no root binaries, Zip-Slip protection, and SHA-256 local scan.".to_string(),
            ]
        });

    let gates_html: String = gates
        .iter()
        .enumerate()
        .map(|(idx, g)| {
            if let Some((head, body)) = g.split_once(':') {
                format!(
                    r#"<div class="gate-item"><strong>{}</strong>{}</div>"#,
                    esc(head.trim()),
                    esc(body.trim())
                )
            } else {
                format!(
                    r#"<div class="gate-item"><strong>Gate {}</strong>{}</div>"#,
                    idx + 1,
                    esc(g)
                )
            }
        })
        .collect();

    let html = format!(
        r#"<p class="methodology-intro">
            OpenSkill curates the <strong>Top {} open-source AI agent skill repositories</strong> on GitHub using a <strong>6-Gate Curation &amp; Security Pipeline</strong> and a transparent <strong>5-Factor Weighted Composite Score (0&ndash;100)</strong>.
        </p>
        <h3 class="detail-section-title">5-Factor Composite Formula</h3>
        <div class="methodology-weights-grid">
            <div class="weight-card">
                <div class="weight-pct">{}%</div>
                <div class="weight-title">Stars</div>
                <div class="weight-desc">Log-scaled popularity preventing mega-repo domination.</div>
            </div>
            <div class="weight-card">
                <div class="weight-pct">{}%</div>
                <div class="weight-title">Forks</div>
                <div class="weight-desc">Log-scaled reuse and community derivation.</div>
            </div>
            <div class="weight-card">
                <div class="weight-pct">{}%</div>
                <div class="weight-title">Contributions</div>
                <div class="weight-desc">Contributors count, recent push velocity, and activity.</div>
            </div>
            <div class="weight-card">
                <div class="weight-pct">{}%</div>
                <div class="weight-title">Trust</div>
                <div class="weight-desc">Verified SKILL.md structure, maturity, and governance.</div>
            </div>
            <div class="weight-card">
                <div class="weight-pct">{}%</div>
                <div class="weight-title">Security</div>
                <div class="weight-desc">OSI license, SECURITY.md, zero root binaries, inspectable source.</div>
            </div>
        </div>
        <h3 class="detail-section-title">6 Curation &amp; Security Gates</h3>
        <div class="gates-list">{gates_html}</div>"#,
        st.catalog.skills.len().max(150),
        (w.stars * 100.0).round() as u32,
        (w.forks * 100.0).round() as u32,
        (w.contributions * 100.0).round() as u32,
        (w.trust * 100.0).round() as u32,
        (w.security * 100.0).round() as u32,
    );

    set_html("methodology-content", &html);
    set_hidden("methodology-modal", false);
    set_hidden("modal-overlay", false);
}

pub fn render_export_modal(st: &StoreState) {
    if st.stack.is_empty() {
        set_html(
            "export-content",
            r#"<div class="no-results">
                <p>No skills selected in <strong>My Stack</strong> yet.</p>
                <p>Click <strong>+ STACK</strong> on any repository card to generate a combined CLI script.</p>
                <button class="btn btn-primary btn-small" data-action="close-export-modal">BACK TO CATALOG</button>
            </div>"#,
        );
    } else {
        let sh_script = export_stack_sh(&st.stack);
        let one_liner = st
            .stack
            .iter()
            .map(|r| format!("npx --yes skills add {r}"))
            .collect::<Vec<_>>()
            .join(" && ");

        let pills: String = st
            .stack
            .iter()
            .map(|repo| {
                let r_esc = esc(repo);
                format!(
                    r#"<span class="agent-badge">{r_esc}<button class="search-clear-btn" style="color:inherit;margin-left:4px;" data-action="remove-stack-item" data-skill-id="{r_esc}" title="Remove" aria-label="Remove {r_esc}">&#10005;</button></span>"#
                )
            })
            .collect();

        let html = format!(
            r#"<p class="methodology-intro">
                Selected <strong>{}</strong> skill repositories in your stack. All slugs are validated by <code>openskill-core</code> before script generation.
            </p>
            <div class="agents-list" style="margin-bottom:14px;">{pills}</div>
            <span class="cmd-label">Multi-Repo Shell Script</span>
            <pre class="export-pre">{}</pre>
            <span class="cmd-label">One-Liner Command</span>
            <div class="cmd-block" style="margin-bottom:14px;">
                <div class="cmd-row">
                    <code class="cmd-code">{}</code>
                    <button class="btn btn-outline btn-small" data-action="copy-text" data-copy="{}">COPY LINE</button>
                </div>
            </div>
            <div class="export-actions-row">
                <button class="btn btn-lime btn-small" data-action="copy-text" data-copy="{}">COPY BASH SCRIPT</button>
                <button class="btn btn-secondary btn-small" data-action="download-stack-sh">DOWNLOAD .SH</button>
                <button class="btn btn-secondary btn-small" data-action="download-stack-ps1">DOWNLOAD .PS1</button>
                <button class="btn btn-text btn-small" data-action="clear-stack">CLEAR STACK</button>
            </div>"#,
            st.stack.len(),
            esc(&sh_script),
            esc(&one_liner),
            esc(&one_liner),
            esc(&sh_script),
        );
        set_html("export-content", &html);
    }

    set_hidden("export-modal", false);
    set_hidden("modal-overlay", false);
}

pub fn close_all_modals() {
    set_hidden("skill-detail-modal", true);
    set_hidden("methodology-modal", true);
    set_hidden("export-modal", true);
    set_hidden("modal-overlay", true);
}

pub fn close_modal(id: &str) {
    set_hidden(id, true);
    let any_open = ["skill-detail-modal", "methodology-modal", "export-modal"]
        .iter()
        .any(|m| {
            by_id(m)
                .map(|el| !el.class_list().contains("hidden"))
                .unwrap_or(false)
        });
    if !any_open {
        set_hidden("modal-overlay", true);
    }
}

pub fn toggle_menu() {
    if let Some(el) = by_id("menu-sidebar") {
        let is_hidden = el.class_list().contains("hidden");
        set_hidden("menu-sidebar", !is_hidden);
    }
}

pub fn close_menu() {
    set_hidden("menu-sidebar", true);
}
