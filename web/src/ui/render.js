import {
    getCategoryCounts,
    getFilteredSkills,
    getStackSkills,
    isInStack,
    state,
} from '../state/store.js';
import {
    esc,
    formatCompact,
    formatDate,
    formatInt,
    formatRank,
    formatRelativeAge,
    formatScore,
    safeUrl,
} from '../utils/format.js';

const DEFAULT_ICON = 'assets/icons/skill_default.svg';

const FLAG_LABELS = {
    'osi-license': 'OSI License',
    'skill-md-verified': 'SKILL.md Verified',
    'manifest-verified': 'Manifest Verified',
    'multi-skill-pack': 'Multi-Skill Pack',
    'security-policy': 'SECURITY.md',
    'established-repo': 'Established Repo',
    'verified-org': 'Verified Org',
    'live-github': 'Live GitHub Result',
};

const WARNING_LABELS = {
    'no-security-policy': 'No dedicated SECURITY.md found in repository root; review skill instructions before applying.',
    'sub-package-or-custom-license': 'Uses a custom or sub-package license rather than a standard root OSI SPDX license.',
    'registry-or-cli-without-root-skill-md': 'Canonical skill CLI or registry without a single root SKILL.md file.',
    'live-search-unverified-tree': 'Fetched live from GitHub Search; inspect SKILL.md and repository tree before installing.',
};

export const dom = {
    skillsGrid: document.getElementById('skills-grid'),
    storeTitle: document.getElementById('store-title'),
    sectionSummary: document.getElementById('section-summary'),
    searchInput: document.getElementById('search-input'),
    searchClearBtn: document.getElementById('search-clear-btn'),
    sortSelect: document.getElementById('sort-select'),
    tabCatalog: document.getElementById('tab-catalog'),
    tabStack: document.getElementById('tab-stack'),
    stackTabCount: document.getElementById('stack-tab-count'),
    exportStackBtn: document.getElementById('export-stack-btn'),
    exportStackCount: document.getElementById('export-stack-count'),
    refreshBtn: document.getElementById('refresh-btn'),
    viewGridBtn: document.getElementById('view-grid-btn'),
    viewListBtn: document.getElementById('view-list-btn'),
    statusBar: document.getElementById('status-bar'),
    categoryPills: document.getElementById('category-pills'),
    sidebarCategories: document.getElementById('sidebar-categories'),
    sidebarAllLink: document.getElementById('sidebar-all-link'),
    sidebarStackLink: document.getElementById('sidebar-stack-link'),
    sidebarStackCount: document.getElementById('sidebar-stack-count'),
    skillDetailModal: document.getElementById('skill-detail-modal'),
    skillDetailContent: document.getElementById('skill-detail-content'),
    methodologyModal: document.getElementById('methodology-modal'),
    methodologyContent: document.getElementById('methodology-content'),
    exportModal: document.getElementById('export-modal'),
    exportContent: document.getElementById('export-content'),
    menuSidebar: document.getElementById('menu-sidebar'),
    modalOverlay: document.getElementById('modal-overlay'),
    githubTokenInput: document.getElementById('github-token-input'),
    tokenStatusHint: document.getElementById('token-status-hint'),
};

export function showStatus(msg, ms = 4500) {
    dom.statusBar.textContent = msg;
    dom.statusBar.classList.remove('hidden');
    clearTimeout(showStatus._timer);
    showStatus._timer = setTimeout(() => dom.statusBar.classList.add('hidden'), ms);
}

export function renderCategories() {
    const { total, counts } = getCategoryCounts();
    const activeCat = state.currentCategory || 'all';

    const pillHtml = [
        `<button class="category-pill ${activeCat === 'all' ? 'active' : ''}" data-action="filter-category" data-category="all">
            <span>ALL</span>
            <span class="category-pill-count">${total}</span>
        </button>`,
        ...(state.categories || []).map((c) => {
            const count = counts.get(c.name) || 0;
            const isActive = activeCat.toLowerCase() === c.name.toLowerCase();
            return `<button class="category-pill ${isActive ? 'active' : ''}" data-action="filter-category" data-category="${esc(c.name)}" title="${esc(c.description || c.name)}">
                <span>${esc(c.name)}</span>
                <span class="category-pill-count">${count}</span>
            </button>`;
        }),
    ].join('');

    dom.categoryPills.innerHTML = pillHtml;

    dom.sidebarCategories.innerHTML = (state.categories || []).map((c) => {
        const count = counts.get(c.name) || 0;
        const isActive = activeCat.toLowerCase() === c.name.toLowerCase();
        return `<div class="sidebar-category">
            <a href="#" class="sidebar-link ${isActive ? 'active' : ''}" data-action="filter-category" data-category="${esc(c.name)}">
                <span>${esc(c.name)}</span>
                <span class="sidebar-count">${count}</span>
            </a>
        </div>`;
    }).join('');
}

function skillCardHtml(skill) {
    const idAttr = esc(skill.id);
    const ghHref = esc(safeUrl(skill.github_url));
    const avatarSrc = esc(safeUrl(skill.avatar_url) || DEFAULT_ICON);
    const inStack = isInStack(skill.id);
    const rankStr = formatRank(skill.rank);
    const rankClass = skill.rank === null
        ? 'rank-badge rank-badge--live'
        : (skill.rank <= 3 ? 'rank-badge rank-badge--top3' : 'rank-badge');

    const skillCountLabel = skill.skill_count > 1
        ? `${formatInt(skill.skill_count)} skills`
        : (skill.has_skill_md ? 'SKILL.md' : 'Skill Pack');

    const agents = skill.supported_agents || [];
    const shownAgents = agents.slice(0, 2);
    const extraAgents = Math.max(0, agents.length - shownAgents.length);
    const agentChipsHtml = shownAgents.map(a => `<span class="agent-chip">${esc(a)}</span>`).join('')
        + (extraAgents > 0 ? `<span class="agent-chip">+${extraAgents}</span>` : '');

    const contribDisplay = skill.is_live && !skill.contributors
        ? 'N/A'
        : formatCompact(skill.contributors);

    return `
        <article class="app-card ${inStack ? 'in-stack' : ''}" data-action="detail" data-skill-id="${idAttr}">
            <div class="app-card-top">
                <div class="app-card-badges">
                    <span class="${rankClass}">${esc(rankStr)}</span>
                    <span class="category-chip" title="${esc(skill.category)}">${esc(skill.category)}</span>
                </div>
                <button class="github-link-btn" title="Open repository on GitHub" data-action="open-url" data-url="${ghHref}">GITHUB &#8599;</button>
            </div>

            <div class="app-card-header">
                <img src="${avatarSrc}" alt="${esc(skill.name)}" class="app-icon" loading="lazy" data-fallback="${DEFAULT_ICON}" />
                <div class="app-card-titles">
                    <div class="app-name" title="${esc(skill.full_name)}">${esc(skill.name)}</div>
                    <span class="author-badge">BY ${esc(skill.author.toUpperCase())}</span>
                </div>
            </div>

            <p class="app-desc">${esc(skill.description || 'Open-source AI agent skill repository.')}</p>

            <div class="metrics-grid" aria-label="Repository metrics">
                <div class="metric-cell" title="${formatInt(skill.stars)} GitHub stars">
                    <span class="metric-label">&#9733; STARS</span>
                    <span class="metric-val">${esc(formatCompact(skill.stars))}</span>
                </div>
                <div class="metric-cell" title="${formatInt(skill.forks)} GitHub forks">
                    <span class="metric-label">&#9282; FORKS</span>
                    <span class="metric-val">${esc(formatCompact(skill.forks))}</span>
                </div>
                <div class="metric-cell" title="${formatInt(skill.contributors)} contributors">
                    <span class="metric-label">&#128101; CONTRIB</span>
                    <span class="metric-val">${esc(contribDisplay)}</span>
                </div>
                <div class="metric-cell metric-cell--score" title="Composite skill score ${formatScore(skill.skill_score)}/100">
                    <span class="metric-label">&#9889; SCORE</span>
                    <span class="metric-val">${esc(formatScore(skill.skill_score))}/100</span>
                </div>
            </div>

            <div class="skill-tags-row">
                <span class="meta-chip">${esc(skill.license)}</span>
                <span class="meta-chip meta-chip--accent">${esc(skillCountLabel)}</span>
                ${agentChipsHtml}
            </div>

            <div class="app-actions">
                <button class="btn btn-secondary btn-small btn-install-cli" data-action="install-cli" data-skill-id="${idAttr}" title="Copy: ${esc(skill.install_command)}">INSTALL CLI</button>
                <button class="btn btn-outline btn-small btn-stack ${inStack ? 'is-added' : ''}" data-action="toggle-stack" data-skill-id="${idAttr}">${inStack ? '&#10003; STACK' : '+ STACK'}</button>
                <button class="btn btn-text btn-small" data-action="detail" data-skill-id="${idAttr}">DETAILS</button>
            </div>
        </article>
    `;
}

export function updateStackCounters() {
    const count = state.stackIds.size;
    dom.stackTabCount.textContent = String(count);
    dom.exportStackCount.textContent = String(count);
    dom.sidebarStackCount.textContent = String(count);
}

export function renderAll() {
    const list = getFilteredSkills();
    const isList = state.viewMode === 'list';
    const isStackTab = state.activeTab === 'stack';

    updateStackCounters();
    renderCategories();

    dom.tabCatalog.classList.toggle('active', !isStackTab);
    dom.tabCatalog.setAttribute('aria-selected', String(!isStackTab));
    dom.tabStack.classList.toggle('active', isStackTab);
    dom.tabStack.setAttribute('aria-selected', String(isStackTab));

    dom.sidebarAllLink.classList.toggle('active', !isStackTab && state.currentCategory === 'all');
    dom.sidebarStackLink.classList.toggle('active', isStackTab);

    dom.viewGridBtn.classList.toggle('active', !isList);
    dom.viewListBtn.classList.toggle('active', isList);
    dom.skillsGrid.classList.toggle('apps-grid--list', isList);

    dom.searchClearBtn.classList.toggle('hidden', !state.currentSearch);

    if (isStackTab) {
        dom.storeTitle.textContent = `MY SKILL STACK (${getStackSkills().length})`;
    } else if (state.isLiveSearch && state.currentSearch) {
        dom.storeTitle.textContent = `LIVE GITHUB RESULTS FOR "${state.currentSearch.toUpperCase()}"`;
    } else if (state.currentCategory !== 'all') {
        dom.storeTitle.textContent = state.currentCategory.toUpperCase();
    } else {
        dom.storeTitle.textContent = 'TOP 50 AGENT SKILL REPOSITORIES';
    }

    const updatedPart = state.generatedAt ? ` • SNAPSHOT ${formatDate(state.generatedAt).toUpperCase()}` : '';
    dom.sectionSummary.textContent = `SHOWING ${list.length} REPOSITORIES${updatedPart}`;

    if (list.length === 0) {
        if (isStackTab) {
            dom.skillsGrid.innerHTML = `
                <div class="no-results">
                    <p>Your stack is empty. Click <strong>+ STACK</strong> on any skill card to build your multi-repo setup.</p>
                    <button class="btn btn-primary btn-small" data-action="tab-catalog">BROWSE TOP 50 SKILLS</button>
                </div>
            `;
        } else if (state.currentSearch) {
            dom.skillsGrid.innerHTML = `
                <div class="no-results">
                    <p>No local Top 50 match for "${esc(state.currentSearch)}".</p>
                    <div class="export-actions-row">
                        <button class="btn btn-lime btn-small" data-action="search-github">SEARCH ALL GITHUB FOR "${esc(state.currentSearch.toUpperCase())}"</button>
                        <button class="btn btn-secondary btn-small" data-action="clear-search">RESET SEARCH</button>
                    </div>
                </div>
            `;
        } else {
            dom.skillsGrid.innerHTML = '<div class="no-results"><p>No skill repositories found in this category.</p></div>';
        }
        return;
    }

    dom.skillsGrid.innerHTML = list.map(skillCardHtml).join('');
}

export function renderSkillDetail(skill) {
    const idAttr = esc(skill.id);
    const ghHref = esc(safeUrl(skill.github_url));
    const homeHref = esc(safeUrl(skill.homepage));
    const avatarSrc = esc(safeUrl(skill.avatar_url) || DEFAULT_ICON);
    const inStack = isInStack(skill.id);
    const w = state.scoringWeights || { stars: 0.3, forks: 0.2, contributions: 0.3, trust: 0.2 };
    const sb = skill.score_breakdown || { stars: 0, forks: 0, contributions: 0, trust: 0 };

    const cloneCmd = ghHref ? `git clone ${ghHref}.git` : `git clone https://github.com/${skill.full_name}.git`;
    const installCmd = skill.install_command || `npx skills add ${skill.full_name}`;
    const rankDisplay = skill.rank ? `#${skill.rank} of ${state.catalogSkills.length || 50}` : 'Live Search';

    const breakdownBars = [
        { key: 'stars', label: 'Stars Popularity', weight: Math.round((w.stars || 0.3) * 100), val: sb.stars || 0, cls: '' },
        { key: 'forks', label: 'Forks & Reuse', weight: Math.round((w.forks || 0.2) * 100), val: sb.forks || 0, cls: 'breakdown-fill--blue' },
        { key: 'contributions', label: 'Contributions & Activity', weight: Math.round((w.contributions || 0.3) * 100), val: sb.contributions || 0, cls: 'breakdown-fill--cyan' },
        { key: 'trust', label: 'Trust & Skill Quality', weight: Math.round((w.trust || 0.2) * 100), val: sb.trust || 0, cls: 'breakdown-fill--green' },
    ];

    const flagsHtml = (skill.security_flags || []).length
        ? `<div class="security-flags">${skill.security_flags.map(f => `<span class="security-flag">&#10003; ${esc(FLAG_LABELS[f] || f)}</span>`).join('')}</div>`
        : '';

    const warningsHtml = (skill.warnings || []).length
        ? `<div class="security-warning">&#9888; ${skill.warnings.map(warn => esc(WARNING_LABELS[warn] || warn)).join(' ')}</div>`
        : '';

    const agentsHtml = (skill.supported_agents || []).length
        ? `<div class="agents-list">${skill.supported_agents.map(a => `<span class="agent-badge">${esc(a)}</span>`).join('')}</div>`
        : '<p class="settings-hint">Compatible with standard SKILL.md agent runners.</p>';

    const lastPushText = skill.pushed_at
        ? `${formatDate(skill.pushed_at)} (${formatRelativeAge(skill.pushed_at)})`
        : '-';

    dom.skillDetailContent.innerHTML = `
        <div class="app-detail-header">
            <img src="${avatarSrc}" alt="${esc(skill.name)}" class="app-detail-icon" data-fallback="${DEFAULT_ICON}" />
            <div class="app-detail-info">
                <div class="detail-title-row">
                    <h1 class="app-detail-name">${esc(skill.name)}</h1>
                    <span class="rank-badge ${skill.rank && skill.rank <= 3 ? 'rank-badge--top3' : ''}">${esc(formatRank(skill.rank))}</span>
                    <span class="category-chip">${esc(skill.category)}</span>
                </div>
                <div class="app-detail-repo-path">${esc(skill.full_name)} &bull; ${esc(skill.owner_type)}</div>
                <p class="app-detail-tagline">${esc(skill.description || 'Open-source AI agent skill repository.')}</p>

                <div class="detail-score-strip">
                    <div class="score-summary-card">
                        <span class="score-summary-label">Composite Score</span>
                        <span class="score-summary-value score-summary-value--accent">${esc(formatScore(skill.skill_score))}<span style="font-size:11px;color:var(--text-tertiary)"> / 100</span></span>
                    </div>
                    <div class="score-summary-card">
                        <span class="score-summary-label">Trust &amp; Quality</span>
                        <span class="score-summary-value">${esc(String(Math.round(skill.trust_score || 0)))}<span style="font-size:11px;color:var(--text-tertiary)"> / 100</span></span>
                    </div>
                    <div class="score-summary-card">
                        <span class="score-summary-label">Catalog Rank</span>
                        <span class="score-summary-value">${esc(rankDisplay)}</span>
                    </div>
                </div>

                <div class="app-detail-meta">
                    <div class="meta-item"><span class="meta-label">&#9733; Stars</span><span class="meta-value">${esc(formatInt(skill.stars))}</span></div>
                    <div class="meta-item"><span class="meta-label">&#9282; Forks</span><span class="meta-value">${esc(formatInt(skill.forks))}</span></div>
                    <div class="meta-item"><span class="meta-label">&#128101; Contributors</span><span class="meta-value">${skill.is_live && !skill.contributors ? 'Live N/A' : esc(formatInt(skill.contributors))}</span></div>
                    <div class="meta-item"><span class="meta-label">90d Commits</span><span class="meta-value">${skill.is_live && !skill.commits_recent ? 'Live N/A' : esc(formatInt(skill.commits_recent))}</span></div>
                    <div class="meta-item"><span class="meta-label">Watchers</span><span class="meta-value">${esc(formatInt(skill.watchers))}</span></div>
                    <div class="meta-item"><span class="meta-label">Open Issues</span><span class="meta-value">${esc(formatInt(skill.open_issues))}</span></div>
                    <div class="meta-item"><span class="meta-label">Detected Skills</span><span class="meta-value">${esc(formatInt(skill.skill_count || 1))}</span></div>
                    <div class="meta-item"><span class="meta-label">License</span><span class="meta-value">${esc(skill.license)}</span></div>
                    <div class="meta-item"><span class="meta-label">Manifest</span><span class="meta-value">${esc(skill.manifest_path || (skill.has_skill_md ? 'SKILL.md' : 'CLI / Pack'))}</span></div>
                    <div class="meta-item"><span class="meta-label">Last Activity</span><span class="meta-value">${esc(lastPushText)}</span></div>
                </div>

                ${flagsHtml}
                ${warningsHtml}

                <div class="app-actions">
                    <button class="btn ${inStack ? 'btn-lime' : 'btn-primary'}" data-action="toggle-stack-detail" data-skill-id="${idAttr}">
                        ${inStack ? '&#10003; IN MY STACK' : '+ ADD TO STACK'}
                    </button>
                    <button class="btn btn-secondary" data-action="open-url" data-url="${ghHref}">OPEN ON GITHUB &#8599;</button>
                    ${homeHref ? `<button class="btn btn-secondary" data-action="open-url" data-url="${homeHref}">WEBSITE &#8599;</button>` : ''}
                </div>
            </div>
        </div>

        <div class="detail-section">
            <h3 class="detail-section-title">Weighted Score Breakdown</h3>
            <div class="breakdown-grid">
                ${breakdownBars.map(bar => `
                    <div class="breakdown-item">
                        <div class="breakdown-row">
                            <span class="breakdown-name">${esc(bar.label)} <span class="breakdown-weight">(${bar.weight}%)</span></span>
                            <span class="breakdown-score">${Math.round(bar.val)} / 100</span>
                        </div>
                        <div class="breakdown-track">
                            <div class="breakdown-fill ${bar.cls}" style="width: ${Math.max(0, Math.min(100, bar.val))}%"></div>
                        </div>
                    </div>
                `).join('')}
            </div>
        </div>

        <div class="detail-section">
            <h3 class="detail-section-title">Supported AI Agents &amp; Tools</h3>
            ${agentsHtml}
        </div>

        <div class="detail-section">
            <h3 class="detail-section-title">Install &amp; Manual Setup Commands</h3>
            <div class="install-commands-list">
                <div class="cmd-block">
                    <span class="cmd-label">Skills CLI (Recommended)</span>
                    <div class="cmd-row">
                        <code class="cmd-code">${esc(installCmd)}</code>
                        <button class="btn btn-lime btn-small" data-action="copy-text" data-copy="${esc(installCmd)}">COPY</button>
                    </div>
                </div>
                <div class="cmd-block">
                    <span class="cmd-label">Git Clone</span>
                    <div class="cmd-row">
                        <code class="cmd-code">${esc(cloneCmd)}</code>
                        <button class="btn btn-outline btn-small" data-action="copy-text" data-copy="${esc(cloneCmd)}">COPY</button>
                    </div>
                </div>
                <div class="manual-paths-grid">
                    <div class="manual-path-card">
                        <div class="manual-path-agent">Claude Code</div>
                        <div class="manual-path-dir">.claude/skills/${esc(skill.name)}/</div>
                    </div>
                    <div class="manual-path-card">
                        <div class="manual-path-agent">Gemini / Antigravity</div>
                        <div class="manual-path-dir">.gemini/skills/${esc(skill.name)}/</div>
                    </div>
                    <div class="manual-path-card">
                        <div class="manual-path-agent">Codex / Universal</div>
                        <div class="manual-path-dir">.agents/skills/${esc(skill.name)}/</div>
                    </div>
                </div>
            </div>
        </div>

        ${(skill.topics || []).length ? `<div class="app-tags">${skill.topics.map(t => `<span class="tag">#${esc(t)}</span>`).join('')}</div>` : ''}
    `;

    dom.skillDetailModal.classList.remove('hidden');
    dom.modalOverlay.classList.remove('hidden');
}

export function renderMethodologyModal() {
    const w = state.scoringWeights || { stars: 0.3, forks: 0.2, contributions: 0.3, trust: 0.2 };
    const subscores = state.criteria?.subscores || {};
    const gates = state.criteria?.gates || [
        'Gate 1 — Popularity & Maturity: minimum stars, forks, repository age, and owner age.',
        'Gate 2 — Active Maintenance: non-fork, non-archived, recent push activity, >= 1 contributor.',
        'Gate 3 — Security & License Hygiene: OSI/approved license and zero spam/malware flags.',
        'Gate 4 — Verified Skill Structure: verified SKILL.md, skills/ directories, or agent skill manifests.',
        'Gate 5 — Weighted Composite Ranking: 0-100 composite score selecting the Top 50.',
    ];

    const weightsData = [
        {
            pct: `${Math.round((w.stars || 0.3) * 100)}%`,
            title: 'Stars Popularity',
            desc: subscores.stars || 'Log-scaled stargazers_count preventing mega-repo domination.',
        },
        {
            pct: `${Math.round((w.forks || 0.2) * 100)}%`,
            title: 'Forks & Reuse',
            desc: subscores.forks || 'Log-scaled forks_count measuring real adaptation by developers.',
        },
        {
            pct: `${Math.round((w.contributions || 0.3) * 100)}%`,
            title: 'Contributions & Activity',
            desc: subscores.contributions || 'Contributors count, 90-day commit velocity, push recency, and engagement.',
        },
        {
            pct: `${Math.round((w.trust || 0.2) * 100)}%`,
            title: 'Trust & Skill Quality',
            desc: subscores.trust || 'OSI license, verified SKILL.md & manifest tree, maturity, and security policy.',
        },
    ];

    dom.methodologyContent.innerHTML = `
        <p class="methodology-intro">
            OpenSkill curates the <strong>Top 50 open-source AI agent skill repositories</strong> on GitHub using a 5-gate verification pipeline and a transparent weighted composite score (0&ndash;100). Every metric is sourced directly from the GitHub REST API.
        </p>
        <h3 class="detail-section-title">Composite Scoring Formula</h3>
        <div class="methodology-weights-grid">
            ${weightsData.map(item => `
                <div class="weight-card">
                    <div class="weight-pct">${esc(item.pct)}</div>
                    <div class="weight-title">${esc(item.title)}</div>
                    <div class="weight-desc">${esc(item.desc)}</div>
                </div>
            `).join('')}
        </div>
        <h3 class="detail-section-title">5 Curation &amp; Safety Gates</h3>
        <div class="gates-list">
            ${gates.map((g, i) => {
                const parts = String(g).split(':');
                const title = parts[0] || `Gate ${i + 1}`;
                const body = parts.slice(1).join(':').trim();
                return `<div class="gate-item"><strong>${esc(title)}</strong>${esc(body)}</div>`;
            }).join('')}
        </div>
    `;

    dom.methodologyModal.classList.remove('hidden');
    dom.modalOverlay.classList.remove('hidden');
}

export function renderExportModal() {
    const stack = getStackSkills();
    if (stack.length === 0) {
        dom.exportContent.innerHTML = `
            <div class="no-results">
                <p>No skills selected in <strong>My Stack</strong> yet.</p>
                <p>Click <strong>+ STACK</strong> on any repository card to generate a combined install script.</p>
                <button class="btn btn-primary btn-small" data-action="close-export-modal">BACK TO CATALOG</button>
            </div>
        `;
    } else {
        const commands = stack.map(s => s.install_command || `npx skills add ${s.full_name}`);
        const bashScript = [
            '#!/usr/bin/env bash',
            'set -euo pipefail',
            `# OpenSkill Stack (${stack.length} repositories)`,
            '',
            ...commands,
            '',
        ].join('\n');
        const oneLiner = commands.join(' && ');

        dom.exportContent.innerHTML = `
            <p class="methodology-intro">
                Selected <strong>${stack.length}</strong> skill ${stack.length === 1 ? 'repository' : 'repositories'} in your stack. Run the combined CLI script below to install them sequentially.
            </p>
            <div class="agents-list" style="margin-bottom: 14px;">
                ${stack.map(s => `
                    <span class="agent-badge">
                        ${esc(s.full_name)}
                        <button class="search-clear-btn" style="color:inherit;margin-left:4px;" data-action="remove-stack-item" data-skill-id="${esc(s.id)}" title="Remove from stack" aria-label="Remove ${esc(s.full_name)}">&#10005;</button>
                    </span>
                `).join('')}
            </div>

            <span class="cmd-label">Multi-Repo Shell Script</span>
            <pre class="export-pre" id="export-bash-pre">${esc(bashScript)}</pre>

            <span class="cmd-label">One-Liner Command</span>
            <div class="cmd-block" style="margin-bottom: 14px;">
                <div class="cmd-row">
                    <code class="cmd-code">${esc(oneLiner)}</code>
                    <button class="btn btn-outline btn-small" data-action="copy-text" data-copy="${esc(oneLiner)}">COPY LINE</button>
                </div>
            </div>

            <div class="export-actions-row">
                <button class="btn btn-lime btn-small" data-action="copy-text" data-copy="${esc(bashScript)}">COPY BASH SCRIPT</button>
                <button class="btn btn-secondary btn-small" data-action="download-stack-sh">DOWNLOAD .SH</button>
                <button class="btn btn-secondary btn-small" data-action="download-stack-ps1">DOWNLOAD .PS1</button>
                <button class="btn btn-text btn-small" data-action="clear-stack">CLEAR STACK</button>
            </div>
        `;
    }

    dom.exportModal.classList.remove('hidden');
    dom.modalOverlay.classList.remove('hidden');
}

export function closeDetailModal() {
    dom.skillDetailModal.classList.add('hidden');
    syncOverlayVisibility();
}

export function closeMethodologyModal() {
    dom.methodologyModal.classList.add('hidden');
    syncOverlayVisibility();
}

export function closeExportModal() {
    dom.exportModal.classList.add('hidden');
    syncOverlayVisibility();
}

function syncOverlayVisibility() {
    const anyModalOpen = !dom.skillDetailModal.classList.contains('hidden')
        || !dom.methodologyModal.classList.contains('hidden')
        || !dom.exportModal.classList.contains('hidden');
    if (!anyModalOpen) {
        dom.modalOverlay.classList.add('hidden');
    }
}

export function closeAllModals() {
    dom.skillDetailModal.classList.add('hidden');
    dom.methodologyModal.classList.add('hidden');
    dom.exportModal.classList.add('hidden');
    dom.modalOverlay.classList.add('hidden');
}

export function toggleMenu() {
    dom.menuSidebar.classList.toggle('hidden');
}

export function closeMenuIfOpen() {
    if (!dom.menuSidebar.classList.contains('hidden')) {
        dom.menuSidebar.classList.add('hidden');
    }
}
