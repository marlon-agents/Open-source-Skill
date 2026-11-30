import {
    clearSavedToken,
    fetchCategories,
    fetchSeedCatalog,
    getSavedToken,
    refreshCatalogMetrics,
    saveToken,
    searchGitHubSkills,
} from './api/client.js';
import {
    clearStack,
    findSkill,
    getStackSkills,
    removeFromStack,
    restoreCatalogView,
    state,
    syncStackWithCatalog,
    toggleStack,
} from './state/store.js';
import {
    closeAllModals,
    closeDetailModal,
    closeExportModal,
    closeMenuIfOpen,
    closeMethodologyModal,
    dom,
    renderAll,
    renderExportModal,
    renderMethodologyModal,
    renderSkillDetail,
    showStatus,
    toggleMenu,
} from './ui/render.js';
import { copyToClipboard, esc, safeUrl } from './utils/format.js';

let searchTimer = null;

async function init() {
    bindEvents();
    syncTokenUi();
    try {
        const [categories, seed] = await Promise.all([
            fetchCategories(),
            fetchSeedCatalog(),
        ]);

        state.categories = categories;
        state.catalogSkills = seed.skills;
        state.skills = [...seed.skills];
        state.scoringWeights = seed.scoring_weights;
        state.criteria = seed.criteria;
        state.generatedAt = seed.generated_at;

        syncStackWithCatalog(state.catalogSkills);
        renderAll();
        showStatus(`Loaded Top ${seed.total} curated AI agent skill repositories`);
    } catch (error) {
        console.error('OpenSkill initialization failed:', error);
        dom.skillsGrid.innerHTML = `<div class="no-results"><p>Failed to load catalog: ${esc(error?.message || error)}</p></div>`;
    }
}

function syncTokenUi() {
    const token = getSavedToken();
    if (token) {
        dom.githubTokenInput.value = token;
        dom.tokenStatusHint.textContent = 'GitHub token saved in localStorage (5,000 req/hr limit active).';
    } else {
        dom.githubTokenInput.value = '';
        dom.tokenStatusHint.textContent = 'Using anonymous GitHub API limit (60 req/hr).';
    }
}

async function handleRefreshCatalog() {
    dom.refreshBtn.classList.add('is-spinning');
    dom.refreshBtn.disabled = true;
    showStatus('Refreshing live GitHub metrics...');
    try {
        if (state.isLiveSearch && state.currentSearch) {
            await runLiveGitHubSearch(state.currentSearch);
            return;
        }
        const res = await refreshCatalogMetrics(state.catalogSkills);
        state.catalogSkills = res.skills;
        if (!state.isLiveSearch) {
            state.skills = [...res.skills];
        }
        syncStackWithCatalog(state.catalogSkills);
        renderAll();
        showStatus(`Synced live GitHub metrics for ${res.updatedCount} matching repositories`);
    } catch (err) {
        showStatus(err?.message || 'GitHub refresh failed (showing local Top 50 seed)', 6000);
    } finally {
        dom.refreshBtn.classList.remove('is-spinning');
        dom.refreshBtn.disabled = false;
    }
}

async function runLiveGitHubSearch(query) {
    const q = String(query ?? dom.searchInput.value).trim();
    if (!q) {
        restoreCatalogView();
        state.currentSearch = '';
        renderAll();
        return;
    }
    showStatus(`Searching GitHub for "${q}" skills...`);
    try {
        const res = await searchGitHubSkills(q, state.catalogSkills);
        state.skills = res.skills;
        state.isLiveSearch = true;
        state.activeTab = 'catalog';
        state.currentCategory = 'all';
        renderAll();
        showStatus(`Found ${res.total} matching skill repositories (${res.live_count} live from GitHub)`);
    } catch (err) {
        showStatus(err?.message || 'GitHub search failed', 6000);
    }
}

function onSearchInput() {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => {
        const q = dom.searchInput.value.trim();
        state.currentSearch = q;
        if (!q) {
            restoreCatalogView();
        }
        renderAll();
    }, 150);
}

function onSearchKeyDown(e) {
    if (e.key === 'Enter') {
        e.preventDefault();
        clearTimeout(searchTimer);
        state.currentSearch = dom.searchInput.value.trim();
        if (state.currentSearch) {
            runLiveGitHubSearch(state.currentSearch);
        } else {
            restoreCatalogView();
            renderAll();
        }
    }
}

function clearSearch() {
    clearTimeout(searchTimer);
    dom.searchInput.value = '';
    state.currentSearch = '';
    restoreCatalogView();
    renderAll();
}

function switchTab(tab) {
    state.activeTab = tab === 'stack' ? 'stack' : 'catalog';
    if (state.activeTab === 'catalog' && !state.currentSearch) {
        restoreCatalogView();
    }
    renderAll();
}

function filterByCategory(category) {
    state.currentCategory = category || 'all';
    if (state.activeTab === 'stack' && state.stackIds.size === 0) {
        state.activeTab = 'catalog';
    }
    renderAll();
    closeMenuIfOpen();
}

function setViewMode(mode) {
    state.viewMode = mode === 'list' ? 'list' : 'grid';
    renderAll();
}

async function handleInstallCli(skillId, buttonEl) {
    const skill = findSkill(skillId);
    if (!skill) return;
    const cmd = skill.install_command || `npx skills add ${skill.full_name}`;
    const ok = await copyToClipboard(cmd);
    if (ok) {
        showStatus(`Copied install command: ${cmd}`);
        if (buttonEl) {
            const orig = buttonEl.textContent;
            buttonEl.textContent = 'COPIED!';
            buttonEl.classList.add('btn-lime');
            setTimeout(() => {
                if (document.body.contains(buttonEl)) {
                    buttonEl.textContent = orig;
                    buttonEl.classList.remove('btn-lime');
                }
            }, 1400);
        }
    } else {
        renderSkillDetail(skill);
    }
}

function handleToggleStack(skillId, reopenDetail = false) {
    const skill = findSkill(skillId);
    if (!skill) return;
    const added = toggleStack(skill);
    renderAll();
    if (reopenDetail) {
        renderSkillDetail(skill);
    }
    showStatus(added ? `Added ${skill.full_name} to My Stack` : `Removed ${skill.full_name} from My Stack`);
}

function downloadStackScript(kind) {
    const stack = getStackSkills();
    if (!stack.length) return;
    const cmds = stack.map(s => s.install_command || `npx skills add ${s.full_name}`);
    let content;
    let fileName;
    if (kind === 'ps1') {
        content = [
            `# OpenSkill Stack Installer (${stack.length} repositories)`,
            '$ErrorActionPreference = "Stop"',
            '',
            ...cmds,
            '',
        ].join('\r\n');
        fileName = 'install-openskill-stack.ps1';
    } else {
        content = [
            '#!/usr/bin/env bash',
            'set -euo pipefail',
            `# OpenSkill Stack Installer (${stack.length} repositories)`,
            '',
            ...cmds,
            '',
        ].join('\n');
        fileName = 'install-openskill-stack.sh';
    }
    const blob = new Blob([content], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = fileName;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    showStatus(`Downloaded ${fileName}`);
}

function handleSaveToken() {
    const saved = saveToken(dom.githubTokenInput.value);
    syncTokenUi();
    showStatus(saved ? 'GitHub token saved in localStorage' : 'Token cleared');
}

function handleClearToken() {
    clearSavedToken();
    syncTokenUi();
    showStatus('GitHub token removed from localStorage');
}

function openExternalUrl(url) {
    const safe = safeUrl(url);
    if (!safe) return;
    window.open(safe, '_blank', 'noopener,noreferrer');
}

function bindEvents() {
    dom.sortSelect.addEventListener('change', () => {
        state.currentSort = dom.sortSelect.value;
        renderAll();
    });

    dom.searchInput.addEventListener('input', onSearchInput);
    dom.searchInput.addEventListener('keydown', onSearchKeyDown);

    document.addEventListener('error', (e) => {
        const img = e.target;
        if (img instanceof HTMLImageElement && img.dataset.fallback && !img.dataset.fallbackApplied) {
            img.dataset.fallbackApplied = '1';
            img.src = img.dataset.fallback;
        }
    }, true);

    document.addEventListener('click', async (e) => {
        const el = e.target.closest('[data-action]');
        if (!el) return;

        const action = el.dataset.action;
        if (el.tagName === 'A' || action === 'filter-category') {
            e.preventDefault();
        }
        e.stopPropagation();

        const skillId = el.dataset.skillId;

        switch (action) {
            case 'tab-catalog':
                switchTab('catalog');
                break;
            case 'tab-stack':
                switchTab('stack');
                break;
            case 'show-all-skills':
                state.currentCategory = 'all';
                state.currentSearch = '';
                dom.searchInput.value = '';
                restoreCatalogView();
                switchTab('catalog');
                closeMenuIfOpen();
                break;
            case 'show-stack':
                switchTab('stack');
                closeMenuIfOpen();
                break;
            case 'filter-category':
                filterByCategory(el.dataset.category);
                break;
            case 'set-view':
                setViewMode(el.dataset.view);
                break;
            case 'refresh-catalog':
                await handleRefreshCatalog();
                break;
            case 'search-github':
                await runLiveGitHubSearch(state.currentSearch);
                break;
            case 'clear-search':
                clearSearch();
                break;
            case 'install-cli':
                await handleInstallCli(skillId, el);
                break;
            case 'toggle-stack':
                handleToggleStack(skillId, false);
                break;
            case 'toggle-stack-detail':
                handleToggleStack(skillId, true);
                break;
            case 'remove-stack-item':
                removeFromStack(skillId);
                renderAll();
                renderExportModal();
                break;
            case 'clear-stack':
                clearStack();
                renderAll();
                renderExportModal();
                showStatus('Cleared My Stack');
                break;
            case 'export-stack':
                renderExportModal();
                break;
            case 'download-stack-sh':
                downloadStackScript('sh');
                break;
            case 'download-stack-ps1':
                downloadStackScript('ps1');
                break;
            case 'copy-text': {
                const ok = await copyToClipboard(el.dataset.copy || '');
                if (ok) {
                    const prev = el.textContent;
                    el.textContent = 'COPIED!';
                    setTimeout(() => {
                        if (document.body.contains(el)) el.textContent = prev;
                    }, 1300);
                    showStatus('Copied to clipboard');
                }
                break;
            }
            case 'detail': {
                const skill = findSkill(skillId);
                if (skill) renderSkillDetail(skill);
                break;
            }
            case 'open-url':
                openExternalUrl(el.dataset.url);
                break;
            case 'open-methodology':
                closeMenuIfOpen();
                renderMethodologyModal();
                break;
            case 'open-settings':
                if (dom.menuSidebar.classList.contains('hidden')) toggleMenu();
                setTimeout(() => dom.githubTokenInput.focus(), 50);
                break;
            case 'toggle-menu':
                toggleMenu();
                break;
            case 'save-token':
                handleSaveToken();
                break;
            case 'clear-token':
                handleClearToken();
                break;
            case 'close-detail-modal':
                closeDetailModal();
                break;
            case 'close-methodology-modal':
                closeMethodologyModal();
                break;
            case 'close-export-modal':
                closeExportModal();
                break;
            case 'close-all-modals':
                closeAllModals();
                break;
        }
    });

    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') {
            closeAllModals();
            closeMenuIfOpen();
        }
    });
}

document.addEventListener('DOMContentLoaded', init);
