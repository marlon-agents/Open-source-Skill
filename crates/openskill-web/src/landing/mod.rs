use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openskill_core::{category_counts, security_tier_for_score, CatalogSeed, Category, SkillEntry};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::Event;

use crate::api::{fetch_catalog, fetch_categories};
use crate::dom::{
    by_id, copy_to_clipboard, esc, format_compact, format_int, format_rank, format_score, safe_url,
    set_html, set_text, window,
};

const GITHUB_REPO_URL: &str = "https://github.com/marlonferreira1800-hue/Open-source-Skill";
const RELEASES_URL: &str = "https://github.com/marlonferreira1800-hue/Open-source-Skill/releases";
const DEFAULT_CLI_CMD: &str = "npx skills add affaan-m/ECC";

pub fn boot() {
    let cli_cmd = Rc::new(RefCell::new(DEFAULT_CLI_CMD.to_string()));

    // Render complete landing shell immediately with skeleton placeholders so page never flashes blank
    set_html("landing-root", &render_initial_shell());
    wire_cli_copy(Rc::clone(&cli_cmd));

    // Hydrate live Top 150 telemetry, Top 6 showcase, Desktop preview, Categories & CLI asynchronously
    spawn_local(async move {
        let catalog_res = fetch_catalog().await;
        let categories_res = fetch_categories().await;

        let categories = categories_res.unwrap_or_else(|_| fallback_categories());

        match catalog_res {
            Ok(seed) if !seed.skills.is_empty() => {
                hydrate_telemetry(&seed);
                hydrate_showcase(&seed.skills);
                hydrate_desktop_preview(&seed.skills);
                hydrate_categories(&categories, &seed.skills);
                hydrate_cli(&seed.skills, &cli_cmd);
            }
            _ => {
                // Keep graceful fallback UI if seed is temporarily unreachable
                hydrate_categories(&categories, &[]);
                set_html(
                    "lp-showcase-grid",
                    &render_showcase_fallback(),
                );
            }
        }
    });
}

fn wire_cli_copy(cli_cmd: Rc<RefCell<String>>) {
    let Some(btn) = by_id("lp-cli-copy-btn") else {
        return;
    };
    let cb = Closure::<dyn FnMut(Event)>::new(move |_ev: Event| {
        let cmd = cli_cmd.borrow().clone();
        spawn_local(async move {
            let copied = copy_to_clipboard(&cmd).await;
            if let Some(el) = by_id("lp-cli-copy-btn") {
                if copied {
                    el.set_text_content(Some("COPIED ✓"));
                    let _ = el.class_list().add_1("is-copied");
                    reset_copy_button_later();
                } else {
                    el.set_text_content(Some("COPY FAILED"));
                }
            }
        });
    });
    let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
}

fn reset_copy_button_later() {
    let Some(win) = window() else {
        return;
    };
    let cb = Closure::<dyn FnMut()>::new(move || {
        if let Some(el) = by_id("lp-cli-copy-btn") {
            el.set_text_content(Some("COPY CLI"));
            let _ = el.class_list().remove_1("is-copied");
        }
    });
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
        cb.as_ref().unchecked_ref(),
        1800,
    );
    cb.forget();
}

fn hydrate_telemetry(seed: &CatalogSeed) {
    let count = seed.skills.len() as u64;
    let total_stars: u64 = seed.skills.iter().map(|s| s.stars).sum();
    let total_forks: u64 = seed.skills.iter().map(|s| s.forks).sum();

    let verified_count: u64 = if seed.security_summary.verified_count > 0 {
        seed.security_summary.verified_count as u64
    } else {
        seed.skills
            .iter()
            .filter(|s| {
                s.security_score >= 85.0 || s.security_tier.eq_ignore_ascii_case("VERIFIED")
            })
            .count() as u64
    };

    set_text("lp-stat-skills", &format_int(count));
    set_text("lp-stat-stars", &format_compact(total_stars));
    set_text("lp-stat-forks", &format_compact(total_forks));
    set_text("lp-stat-verified", &format_int(verified_count));
}

fn hydrate_showcase(skills: &[SkillEntry]) {
    let top_six: Vec<&SkillEntry> = skills.iter().take(6).collect();
    if top_six.is_empty() {
        set_html("lp-showcase-grid", &render_showcase_fallback());
        return;
    }

    let mut html = String::with_capacity(4096);
    for (idx, skill) in top_six.iter().enumerate() {
        let rank = if skill.rank > 0 {
            skill.rank
        } else {
            (idx + 1) as u32
        };
        let tier_raw = if !skill.security_tier.trim().is_empty() {
            skill.security_tier.to_ascii_uppercase()
        } else {
            security_tier_for_score(skill.security_score).to_string()
        };
        let tier_class = match tier_raw.as_str() {
            "VERIFIED" => "tier-verified",
            "AUDITED" => "tier-audited",
            _ => "tier-standard",
        };
        let sec_int = skill.security_score.round() as u32;
        let avatar = safe_url(&skill.avatar_url);
        let avatar_src = if avatar.is_empty() {
            "./assets/icons/skill_default.svg".to_string()
        } else {
            avatar
        };
        let href = format!("./store.html?skill={}", encode_query_component(&skill.repo));
        let desc = if skill.description.trim().is_empty() {
            "Open-source AI agent skill repository verified by OpenSkill 6-gate security audit."
        } else {
            skill.description.as_str()
        };

        html.push_str(&format!(
            r#"<a class="lp-skill-card" href="{href}">
                <div class="lp-skill-top">
                    <span class="lp-rank-badge">{rank_str}</span>
                    <span class="lp-sec-pill {tier_class}">{tier} · SEC {sec_int}</span>
                </div>
                <div class="lp-skill-identity">
                    <img class="lp-skill-avatar" src="{avatar_src}" alt="{name}" loading="lazy" onerror="this.onerror=null;this.src='./assets/icons/skill_default.svg';">
                    <div class="lp-skill-names">
                        <div class="lp-skill-name">{name}</div>
                        <div class="lp-skill-repo">{repo}</div>
                    </div>
                </div>
                <p class="lp-skill-desc">{desc}</p>
                <div class="lp-skill-meta-row">
                    <div class="lp-skill-stats">
                        <span>★ {stars}</span>
                        <span>⑂ {forks}</span>
                    </div>
                    <span class="lp-skill-score">{score}/100</span>
                </div>
            </a>"#,
            href = esc(&href),
            rank_str = esc(&format_rank(rank)),
            tier_class = tier_class,
            tier = esc(&tier_raw),
            sec_int = sec_int,
            avatar_src = esc(&avatar_src),
            name = esc(&skill.name),
            repo = esc(&skill.repo),
            desc = esc(desc),
            stars = esc(&format_compact(skill.stars)),
            forks = esc(&format_compact(skill.forks)),
            score = esc(&format_score(skill.composite_score)),
        ));
    }

    set_html("lp-showcase-grid", &html);
}

fn hydrate_desktop_preview(skills: &[SkillEntry]) {
    let top_three: Vec<&SkillEntry> = skills.iter().take(3).collect();
    if top_three.is_empty() {
        return;
    }

    let mut rows = String::new();
    for (idx, skill) in top_three.iter().enumerate() {
        let status = match idx {
            0 => "INSTALLED · VERIFIED",
            1 => "SHA-256 VERIFIED",
            _ => "READY TO INSTALL",
        };
        let sec = skill.security_score.round() as u32;
        rows.push_str(&format!(
            r#"<div class="lp-mock-row">
                <div class="lp-mock-row-left">
                    <span class="lp-mock-repo">{repo}</span>
                    <span class="lp-mock-hash">SEC {sec} · ★ {stars} · Zero Root Binaries</span>
                </div>
                <span class="lp-mock-status">{status}</span>
            </div>"#,
            repo = esc(&skill.repo),
            sec = sec,
            stars = esc(&format_compact(skill.stars)),
            status = status,
        ));
    }

    set_html("lp-desktop-mock-rows", &rows);
}

fn hydrate_categories(categories: &[Category], skills: &[SkillEntry]) {
    let slug_counts: HashMap<String, usize> = category_counts(skills)
        .into_iter()
        .map(|(k, v)| (k.to_ascii_lowercase(), v))
        .collect();

    let mut label_counts: HashMap<String, usize> = HashMap::new();
    for s in skills {
        *label_counts
            .entry(s.category_label.to_ascii_lowercase())
            .or_insert(0) += 1;
    }

    let mut html = String::with_capacity(2560);
    for cat in categories {
        let count = slug_counts
            .get(&cat.id.to_ascii_lowercase())
            .copied()
            .or_else(|| label_counts.get(&cat.name.to_ascii_lowercase()).copied())
            .unwrap_or(0);
        let href = format!(
            "./store.html?category={}",
            encode_query_component(&cat.id)
        );
        let count_label = if count == 1 {
            "1 skill".to_string()
        } else {
            format!("{count} skills")
        };

        html.push_str(&format!(
            r#"<a class="lp-cat-card" href="{href}">
                <div class="lp-cat-top">
                    <span class="lp-cat-name">{name}</span>
                    <span class="lp-cat-count">{count_label}</span>
                </div>
                <p class="lp-cat-desc">{desc}</p>
                <span class="lp-cat-cta">Browse category →</span>
            </a>"#,
            href = esc(&href),
            name = esc(&cat.name),
            count_label = esc(&count_label),
            desc = esc(&cat.description),
        ));
    }

    set_html("lp-categories-grid", &html);
}

fn hydrate_cli(skills: &[SkillEntry], cli_cmd: &Rc<RefCell<String>>) {
    let Some(top) = skills.first() else {
        return;
    };
    let cmd = if !top.install_cli.trim().is_empty() {
        top.install_cli.trim().to_string()
    } else if !top.repo.trim().is_empty() {
        format!("npx skills add {}", top.repo.trim())
    } else {
        DEFAULT_CLI_CMD.to_string()
    };
    *cli_cmd.borrow_mut() = cmd.clone();
    set_text("lp-cli-cmd-text", &cmd);
}

fn encode_query_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    out
}

fn render_showcase_fallback() -> String {
    r#"<a class="lp-skill-card" href="./store.html">
        <div class="lp-skill-top">
            <span class="lp-rank-badge">#01</span>
            <span class="lp-sec-pill tier-verified">VERIFIED · TOP 150</span>
        </div>
        <div class="lp-skill-names">
            <div class="lp-skill-name">OpenSkill Storefront</div>
            <div class="lp-skill-repo">Explore full catalog</div>
        </div>
        <p class="lp-skill-desc">Open the interactive Top 150 Rust/WASM storefront to inspect live GitHub scores, security audits, and install commands.</p>
        <div class="lp-skill-meta-row">
            <div class="lp-skill-stats"><span>150 Vetted Repos</span></div>
            <span class="lp-skill-score">OPEN →</span>
        </div>
    </a>"#
        .to_string()
}

fn fallback_categories() -> Vec<Category> {
    vec![
        Category {
            id: "coding-dev".to_string(),
            name: "Coding & Dev".to_string(),
            description: "Software engineering, debugging, testing, code review, and IDE skill packs".to_string(),
        },
        Category {
            id: "agents-orchestration".to_string(),
            name: "Agents & Orchestration".to_string(),
            description: "Multi-agent workflows, skill registries, CLI installers, and orchestration frameworks".to_string(),
        },
        Category {
            id: "data-ai".to_string(),
            name: "Data & AI".to_string(),
            description: "Data engineering, ML pipelines, scientific research, RAG, and context engineering skills".to_string(),
        },
        Category {
            id: "security-audit".to_string(),
            name: "Security & Audit".to_string(),
            description: "AppSec auditing, vulnerability analysis, compliance, and defensive security skills".to_string(),
        },
        Category {
            id: "design-frontend".to_string(),
            name: "Design & Frontend".to_string(),
            description: "UI/UX craft, React, CSS/Tailwind, motion graphics, and web quality skills".to_string(),
        },
        Category {
            id: "docs-content".to_string(),
            name: "Docs & Content".to_string(),
            description: "Technical writing, Office/PDF/DOCX automation, knowledge bases, and publishing skills".to_string(),
        },
        Category {
            id: "devops-cloud".to_string(),
            name: "DevOps & Cloud".to_string(),
            description: "Infrastructure, cloud platforms, Docker/Kubernetes, Git workflows, and CI/CD skills".to_string(),
        },
        Category {
            id: "productivity-browser".to_string(),
            name: "Productivity & Browser".to_string(),
            description: "Browser automation, Playwright, marketing, PM workflows, and personal productivity skills".to_string(),
        },
    ]
}

fn render_initial_shell() -> String {
    format!(
        r##"<div class="lp-shell">
    <!-- 1. Sticky Navbar -->
    <header class="lp-nav">
        <div class="lp-container lp-nav-inner">
            <a class="lp-brand" href="./index.html" aria-label="OpenSkill Store Home">
                <img class="lp-brand-mark" src="./assets/icons/openskill-mark.svg" alt="OpenSkill">
                <span class="lp-brand-name">OPENSKILL</span>
                <span class="lp-brand-tag">100% RUST</span>
            </a>

            <nav class="lp-nav-links" aria-label="Primary navigation">
                <a class="lp-nav-link" href="#features">Features</a>
                <a class="lp-nav-link" href="#security">Security</a>
                <a class="lp-nav-link" href="#desktop">Desktop</a>
                <a class="lp-nav-link" href="#categories">Categories</a>
            </nav>

            <div class="lp-nav-actions">
                <a class="lp-nav-github" href="{repo_url}" target="_blank" rel="noopener noreferrer" aria-label="OpenSkill on GitHub">
                    <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.1.78-.25.78-.55 0-.27-.01-1.17-.02-2.12-3.2.69-3.87-1.36-3.87-1.36-.52-1.33-1.28-1.68-1.28-1.68-1.05-.71.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11.05 11.05 0 0 1 5.8 0c2.2-1.49 3.18-1.18 3.18-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.84 1.19 3.1 0 4.42-2.69 5.39-5.26 5.68.41.36.78 1.06.78 2.14 0 1.55-.01 2.8-.01 3.18 0 .31.21.66.79.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z"/></svg>
                    <span>GitHub</span>
                </a>
                <a class="lp-btn lp-btn-sm lp-btn-white" href="./store.html">Open Store →</a>
            </div>
        </div>
    </header>

    <main>
        <!-- 2. Hero Section -->
        <section class="lp-hero">
            <div class="lp-container">
                <div class="lp-eyebrow">
                    <span class="lp-eyebrow-dot" aria-hidden="true"></span>
                    <span>100% RUST · WEB WASM + TAURI DESKTOP · TOP 150</span>
                </div>

                <h1 class="lp-hero-title">
                    The Open-Source <span class="lp-hero-title-accent">AI Skills</span> Store.
                </h1>

                <p class="lp-hero-sub">
                    Discover, audit, and install the Top 150 open-source GitHub AI Agent Skill repositories —
                    ranked transparently by real stars, forks, contributions, trust, and a 6-gate security audit.
                </p>

                <div class="lp-hero-ctas">
                    <a class="lp-btn lp-btn-lg lp-btn-white" href="./store.html">EXPLORE TOP 150 STORE →</a>
                    <a class="lp-btn lp-btn-lg lp-btn-lime-outline" href="#desktop">DOWNLOAD DESKTOP APP</a>
                </div>

                <div class="lp-telemetry" aria-label="Live catalog telemetry">
                    <div class="lp-stat-cell">
                        <span class="lp-stat-value is-lime" id="lp-stat-skills">150</span>
                        <span class="lp-stat-label">Vetted Skills</span>
                        <span class="lp-stat-sub">Passed all 6 curation gates</span>
                    </div>
                    <div class="lp-stat-cell">
                        <span class="lp-stat-value" id="lp-stat-stars">—</span>
                        <span class="lp-stat-label">Total GitHub Stars</span>
                        <span class="lp-stat-sub">Live catalog aggregate</span>
                    </div>
                    <div class="lp-stat-cell">
                        <span class="lp-stat-value" id="lp-stat-forks">—</span>
                        <span class="lp-stat-label">Total Forks</span>
                        <span class="lp-stat-sub">Community reuse &amp; derivatives</span>
                    </div>
                    <div class="lp-stat-cell">
                        <span class="lp-stat-value is-lime" id="lp-stat-verified">—</span>
                        <span class="lp-stat-label">VERIFIED Security</span>
                        <span class="lp-stat-sub">Security audit score ≥ 85</span>
                    </div>
                </div>
            </div>
        </section>

        <!-- 3. Featured Top 6 Showcase -->
        <section class="lp-section" id="features">
            <div class="lp-container">
                <div class="lp-section-head">
                    <div>
                        <div class="lp-section-kicker">LIVE TOP 150 LEADERBOARD</div>
                        <h2 class="lp-section-title">Featured Top 6 AI Agent Skills</h2>
                        <p class="lp-section-desc">
                            Highest composite-ranked open-source skill repositories right now. Click any skill to inspect its full 5-factor breakdown and security checklist.
                        </p>
                    </div>
                    <a class="lp-section-link" href="./store.html">View all 150 skills →</a>
                </div>

                <div class="lp-showcase-grid" id="lp-showcase-grid">
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                </div>
            </div>
        </section>

        <!-- 4. 5-Factor Ranking & 6-Gate Security Architecture -->
        <section class="lp-section" id="security">
            <div class="lp-container">
                <div class="lp-section-head">
                    <div>
                        <div class="lp-section-kicker">TRANSPARENT METHODOLOGY</div>
                        <h2 class="lp-section-title">5-Factor Ranking &amp; 6-Gate Security Audit</h2>
                        <p class="lp-section-desc">
                            Zero paid placements. Every repository is scored deterministically from live GitHub telemetry and audited before entering the Top 150.
                        </p>
                    </div>
                    <a class="lp-section-link" href="{repo_url}/blob/main/docs/CATALOG_AUDIT.md" target="_blank" rel="noopener noreferrer">Read Audit Report →</a>
                </div>

                <div class="lp-arch-grid">
                    <div class="lp-panel">
                        <h3 class="lp-panel-title">5 Weighted Ranking Signals</h3>
                        <p class="lp-panel-sub">Log-scaled composite score (0–100) balancing adoption, activity, trust, and security posture.</p>

                        <div class="lp-weights-list">
                            <div class="lp-weight-item">
                                <div class="lp-weight-head">
                                    <span class="lp-weight-name">Stars (Popularity)</span>
                                    <span class="lp-weight-pct">25%</span>
                                </div>
                                <div class="lp-weight-track"><div class="lp-weight-fill w-stars"></div></div>
                                <span class="lp-weight-note">Log-scaled stargazer adoption across developer communities.</span>
                            </div>

                            <div class="lp-weight-item">
                                <div class="lp-weight-head">
                                    <span class="lp-weight-name">Forks (Reuse &amp; Derivation)</span>
                                    <span class="lp-weight-pct">15%</span>
                                </div>
                                <div class="lp-weight-track"><div class="lp-weight-fill w-forks"></div></div>
                                <span class="lp-weight-note">Real-world customization and production reuse by agent teams.</span>
                            </div>

                            <div class="lp-weight-item">
                                <div class="lp-weight-head">
                                    <span class="lp-weight-name">Contributions &amp; Velocity</span>
                                    <span class="lp-weight-pct">25%</span>
                                </div>
                                <div class="lp-weight-track"><div class="lp-weight-fill w-contrib"></div></div>
                                <span class="lp-weight-note">Contributor breadth, push recency, and active maintenance cadence.</span>
                            </div>

                            <div class="lp-weight-item">
                                <div class="lp-weight-head">
                                    <span class="lp-weight-name">Trust &amp; Governance</span>
                                    <span class="lp-weight-pct">15%</span>
                                </div>
                                <div class="lp-weight-track"><div class="lp-weight-fill w-trust"></div></div>
                                <span class="lp-weight-note">Verified SKILL.md manifests, repo maturity, and established owners.</span>
                            </div>

                            <div class="lp-weight-item">
                                <div class="lp-weight-head">
                                    <span class="lp-weight-name">Security Audit Score</span>
                                    <span class="lp-weight-pct">20%</span>
                                </div>
                                <div class="lp-weight-track"><div class="lp-weight-fill w-security"></div></div>
                                <span class="lp-weight-note">OSI license, SECURITY.md, zero root binaries, and inspectable source.</span>
                            </div>
                        </div>

                        <div class="lp-formula-box">
                            score = 0.25·stars + 0.15·forks + 0.25·contrib + 0.15·trust + 0.20·security
                        </div>
                    </div>

                    <div class="lp-panel">
                        <h3 class="lp-panel-title">6 Hard Curation &amp; Security Gates</h3>
                        <p class="lp-panel-sub">Any repository failing a single mandatory gate is automatically rejected from the catalog.</p>

                        <div class="lp-gates-grid">
                            <div class="lp-gate-card">
                                <span class="lp-gate-num">GATE 01</span>
                                <span class="lp-gate-title">OSI License Verified</span>
                                <p class="lp-gate-desc">Requires an OSI-approved open-source license or canonical org governance with clear redistribution rights.</p>
                            </div>
                            <div class="lp-gate-card">
                                <span class="lp-gate-num">GATE 02</span>
                                <span class="lp-gate-title">SECURITY.md &amp; Hygiene</span>
                                <p class="lp-gate-desc">Audits security disclosure policies, active non-archived status, and blocks spam or malware patterns.</p>
                            </div>
                            <div class="lp-gate-card">
                                <span class="lp-gate-num">GATE 03</span>
                                <span class="lp-gate-title">No Root Binaries</span>
                                <p class="lp-gate-desc">Rejects opaque compiled executables in repository roots; enforces human-inspectable skill definitions.</p>
                            </div>
                            <div class="lp-gate-card">
                                <span class="lp-gate-num">GATE 04</span>
                                <span class="lp-gate-title">Verified SKILL.md Tree</span>
                                <p class="lp-gate-desc">Confirms authentic agent skill manifests (SKILL.md, skills/, .claude-plugin, or verified skill CLI).</p>
                            </div>
                            <div class="lp-gate-card">
                                <span class="lp-gate-num">GATE 05</span>
                                <span class="lp-gate-title">Zip-Slip Protection</span>
                                <p class="lp-gate-desc">Desktop extractor canonicalizes every archive entry path and blocks traversal or symlink escapes.</p>
                            </div>
                            <div class="lp-gate-card">
                                <span class="lp-gate-num">GATE 06</span>
                                <span class="lp-gate-title">SHA-256 Manifest Audit</span>
                                <p class="lp-gate-desc">Native Rust scanner hashes every installed file into a deterministic SHA-256 integrity manifest.</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- 5. 100% Rust Desktop App Showcase -->
        <section class="lp-section" id="desktop">
            <div class="lp-container">
                <div class="lp-section-head">
                    <div>
                        <div class="lp-section-kicker">NATIVE TAURI 2.0 + RUST</div>
                        <h2 class="lp-section-title">100% Rust Desktop App</h2>
                        <p class="lp-section-desc">
                            Install, scan, and synchronize AI skills directly into your local agent directories with zero Node.js runtime overhead.
                        </p>
                    </div>
                    <a class="lp-section-link" href="{releases_url}" target="_blank" rel="noopener noreferrer">All Releases →</a>
                </div>

                <div class="lp-desktop-layout">
                    <!-- Stylized Desktop App Window Mockup -->
                    <div class="lp-window-mock" aria-label="OpenSkill Desktop application preview">
                        <div class="lp-window-bar">
                            <div class="lp-window-dots" aria-hidden="true">
                                <span class="lp-window-dot is-active"></span>
                                <span class="lp-window-dot"></span>
                                <span class="lp-window-dot"></span>
                            </div>
                            <span class="lp-window-title">OpenSkill Desktop — v2.0.0 (Rust + Tauri 2.0)</span>
                            <span class="lp-window-badge">SHA-256 VERIFIED</span>
                        </div>
                        <div class="lp-window-body">
                            <div class="lp-mock-toolbar">
                                <div class="lp-mock-tabs">
                                    <span class="lp-mock-tab active">TOP 150</span>
                                    <span class="lp-mock-tab">INSTALLED (3)</span>
                                    <span class="lp-mock-tab">MY STACK</span>
                                </div>
                                <div class="lp-mock-targets">
                                    <span class="lp-mock-chip">Antigravity</span>
                                    <span class="lp-mock-chip">Claude</span>
                                    <span class="lp-mock-chip">OpenSkill</span>
                                    <span class="lp-mock-chip">Agents</span>
                                </div>
                            </div>

                            <div class="lp-mock-rows" id="lp-desktop-mock-rows">
                                <div class="lp-mock-row">
                                    <div class="lp-mock-row-left">
                                        <span class="lp-mock-repo">affaan-m/ECC</span>
                                        <span class="lp-mock-hash">sha256:9f4c…e81a · Zero Root Binaries</span>
                                    </div>
                                    <span class="lp-mock-status">INSTALLED · VERIFIED</span>
                                </div>
                                <div class="lp-mock-row">
                                    <div class="lp-mock-row-left">
                                        <span class="lp-mock-repo">anthropics/skills</span>
                                        <span class="lp-mock-hash">sha256:3b7a…1c4f · Zip-Slip Safe</span>
                                    </div>
                                    <span class="lp-mock-status">SHA-256 VERIFIED</span>
                                </div>
                                <div class="lp-mock-row">
                                    <div class="lp-mock-row-left">
                                        <span class="lp-mock-repo">obra/superpowers</span>
                                        <span class="lp-mock-hash">sha256:7d12…a902 · SKILL.md Audited</span>
                                    </div>
                                    <span class="lp-mock-status">READY TO INSTALL</span>
                                </div>
                            </div>

                            <div class="lp-mock-footer">
                                <span>RUST SECURITY SCANNER: 0 THREATS · 100% INSPECTABLE</span>
                                <span>OFFLINE READY</span>
                            </div>
                        </div>
                    </div>

                    <!-- 4 Feature Cards + OS Download Buttons -->
                    <div class="lp-desktop-right">
                        <div class="lp-features-grid">
                            <div class="lp-feature-card">
                                <span class="lp-feature-tag">FAST</span>
                                <h3 class="lp-feature-title">1-Click Local Install</h3>
                                <p class="lp-feature-desc">Streams repository archives over HTTPS and extracts safely with real-time progress events.</p>
                            </div>
                            <div class="lp-feature-card">
                                <span class="lp-feature-tag">SECURE</span>
                                <h3 class="lp-feature-title">Built-in Rust Security Scanner</h3>
                                <p class="lp-feature-desc">Flags suspicious scripts, hidden binaries, and generates a local SHA-256 manifest per install.</p>
                            </div>
                            <div class="lp-feature-card">
                                <span class="lp-feature-tag">MULTI-AGENT</span>
                                <h3 class="lp-feature-title">Multi-Agent Target Sync</h3>
                                <p class="lp-feature-desc">Auto-detects and installs directly to Antigravity, Claude, OpenSkill, and Agents directories.</p>
                            </div>
                            <div class="lp-feature-card">
                                <span class="lp-feature-tag">LOCAL-FIRST</span>
                                <h3 class="lp-feature-title">Offline-First Catalog</h3>
                                <p class="lp-feature-desc">Ships with the embedded Top 150 catalog and local install registry — instant startup anywhere.</p>
                            </div>
                        </div>

                        <div class="lp-downloads-bar">
                            <span class="lp-downloads-label">Download OpenSkill Desktop (GitHub Releases)</span>
                            <div class="lp-downloads-btns">
                                <a class="lp-dl-btn" href="{releases_url}" target="_blank" rel="noopener noreferrer">
                                    <span class="lp-dl-os">Windows</span>
                                    <span class="lp-dl-ext">.msi / .exe</span>
                                </a>
                                <a class="lp-dl-btn" href="{releases_url}" target="_blank" rel="noopener noreferrer">
                                    <span class="lp-dl-os">macOS</span>
                                    <span class="lp-dl-ext">.dmg (Universal)</span>
                                </a>
                                <a class="lp-dl-btn" href="{releases_url}" target="_blank" rel="noopener noreferrer">
                                    <span class="lp-dl-os">Linux</span>
                                    <span class="lp-dl-ext">.AppImage / .deb</span>
                                </a>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- 6. 8 Skill Categories Grid -->
        <section class="lp-section" id="categories">
            <div class="lp-container">
                <div class="lp-section-head">
                    <div>
                        <div class="lp-section-kicker">CURATED TAXONOMY</div>
                        <h2 class="lp-section-title">8 Skill Categories</h2>
                        <p class="lp-section-desc">
                            Explore vetted repositories across every engineering discipline — live counts hydrated directly from the Top 150 catalog.
                        </p>
                    </div>
                    <a class="lp-section-link" href="./store.html">Browse all categories →</a>
                </div>

                <div class="lp-categories-grid" id="lp-categories-grid">
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                    <div class="lp-skeleton-card" aria-hidden="true"></div>
                </div>
            </div>
        </section>

        <!-- 7. Quick CLI Strip -->
        <section class="lp-cli-strip" aria-label="Quick CLI installation">
            <div class="lp-container">
                <div class="lp-cli-box">
                    <div class="lp-cli-copy">
                        <h2 class="lp-cli-title">Install the #1 Ranked Skill in One Command</h2>
                        <p class="lp-cli-sub">Works directly from your terminal or export a multi-skill stack script from the Web Storefront.</p>
                    </div>
                    <div class="lp-cli-terminal">
                        <span class="lp-cli-prompt" aria-hidden="true">$</span>
                        <code class="lp-cli-cmd" id="lp-cli-cmd-text">{default_cli}</code>
                        <button class="lp-copy-btn" id="lp-cli-copy-btn" type="button">COPY CLI</button>
                    </div>
                </div>
            </div>
        </section>
    </main>

    <!-- Footer -->
    <footer class="lp-footer">
        <div class="lp-container lp-footer-inner">
            <div class="lp-footer-brand">
                <div class="lp-brand">
                    <img class="lp-brand-mark" src="./assets/icons/openskill-mark.svg" alt="OpenSkill">
                    <span class="lp-brand-name">OPENSKILL STORE</span>
                </div>
                <span class="lp-footer-meta">100% Rust WebAssembly + Tauri 2.0 · Open-Source MIT License</span>
            </div>

            <nav class="lp-footer-links" aria-label="Footer links">
                <a class="lp-footer-link" href="./store.html">Storefront</a>
                <a class="lp-footer-link" href="{repo_url}" target="_blank" rel="noopener noreferrer">GitHub Repo</a>
                <a class="lp-footer-link" href="{repo_url}/blob/main/docs/CATALOG_AUDIT.md" target="_blank" rel="noopener noreferrer">Catalog Audit</a>
                <a class="lp-footer-link" href="{repo_url}/blob/main/docs/ARCHITECTURE.md" target="_blank" rel="noopener noreferrer">Architecture</a>
                <a class="lp-footer-link" href="{repo_url}/blob/main/SECURITY.md" target="_blank" rel="noopener noreferrer">Security Policy</a>
                <a class="lp-footer-link" href="{repo_url}/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">MIT License</a>
            </nav>
        </div>
    </footer>
</div>"##,
        repo_url = GITHUB_REPO_URL,
        releases_url = RELEASES_URL,
        default_cli = DEFAULT_CLI_CMD,
    )
}
