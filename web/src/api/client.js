const TOKEN_STORAGE_KEY = 'openskill_github_token';

const FALLBACK_CATEGORIES = [
    { id: 'coding-dev', name: 'Coding & Dev', description: 'Software engineering, debugging, testing, code review, and IDE skill packs' },
    { id: 'agents-orchestration', name: 'Agents & Orchestration', description: 'Multi-agent workflows, skill registries, CLI installers, and orchestration frameworks' },
    { id: 'data-ai', name: 'Data & AI', description: 'Data engineering, ML pipelines, scientific research, RAG, and context engineering skills' },
    { id: 'security-audit', name: 'Security & Audit', description: 'AppSec auditing, vulnerability analysis, compliance, and defensive security skills' },
    { id: 'design-frontend', name: 'Design & Frontend', description: 'UI/UX craft, React, CSS/Tailwind, motion graphics, and web quality skills' },
    { id: 'docs-content', name: 'Docs & Content', description: 'Technical writing, Office/PDF/DOCX automation, knowledge bases, and publishing skills' },
    { id: 'devops-cloud', name: 'DevOps & Cloud', description: 'Infrastructure, cloud platforms, Docker/Kubernetes, Git workflows, and CI/CD skills' },
    { id: 'productivity-browser', name: 'Productivity & Browser', description: 'Browser automation, Playwright, marketing, PM workflows, and personal productivity skills' },
];

const ALLOWED_LICENSES = new Set([
    'MIT', 'Apache-2.0', 'GPL-2.0', 'GPL-2.0-only', 'GPL-2.0-or-later',
    'GPL-3.0', 'GPL-3.0-only', 'GPL-3.0-or-later', 'LGPL-2.1', 'LGPL-3.0',
    'BSD-2-Clause', 'BSD-3-Clause', 'MPL-2.0', 'ISC', 'Unlicense', 'Zlib',
    'EUPL-1.2', 'AGPL-3.0', 'BSL-1.0', 'CC0-1.0', '0BSD', 'CC-BY-4.0', 'CC-BY-SA-4.0',
]);

const BLOCKED_TERMS = [
    'crack', 'keygen', 'warez', 'stealer', 'ransomware', 'rootkit', 'botnet',
    'free-claude', 'free-gpt', 'unlimited-api', 'v2ray', 'shadowsocks',
    'sing-box', 'bypass', 'paywall', 'keylogger', 'bruteforce', 'ddos', 'exploit',
];

export function getSavedToken() {
    try {
        return localStorage.getItem(TOKEN_STORAGE_KEY) || '';
    } catch {
        return '';
    }
}

export function saveToken(token) {
    const clean = String(token || '').trim();
    try {
        if (clean) {
            localStorage.setItem(TOKEN_STORAGE_KEY, clean);
        } else {
            localStorage.removeItem(TOKEN_STORAGE_KEY);
        }
    } catch {
        /* ignore storage quota errors */
    }
    return clean;
}

export function clearSavedToken() {
    try {
        localStorage.removeItem(TOKEN_STORAGE_KEY);
    } catch {
        /* ignore */
    }
}

function githubHeaders() {
    const headers = {
        Accept: 'application/vnd.github+json',
    };
    const token = getSavedToken();
    if (token) {
        headers.Authorization = `Bearer ${token}`;
    }
    return headers;
}

function rawGithubDataUrl(fileName) {
    const m = location.hostname.match(/^([^.]+)\.github\.io$/);
    const repo = m && location.pathname.split('/')[1];
    if (m && repo) {
        return `https://raw.githubusercontent.com/${m[1]}/${repo}/main/data/${fileName}`;
    }
    return `https://raw.githubusercontent.com/marlonferreira1800-hue/Open-source-Skill/main/data/${fileName}`;
}

async function fetchJsonWithFallback(localPath, fallbackFileName) {
    try {
        const res = await fetch(localPath, { cache: 'no-store' });
        if (res.ok) return await res.json();
    } catch {
        /* fall through to remote */
    }
    const remoteRes = await fetch(rawGithubDataUrl(fallbackFileName));
    if (!remoteRes.ok) {
        throw new Error(`Failed to load ${localPath} (HTTP ${remoteRes.status})`);
    }
    return await remoteRes.json();
}

export function normalizeSeedItem(item) {
    const repo = item.repo || {};
    const metrics = item.metrics || {};
    const skill = item.skill || {};
    const breakdown = item.score_breakdown || {};
    const fullName = repo.full_name || '';

    return {
        id: fullName,
        rank: Number(item.rank) || null,
        name: repo.name || fullName.split('/')[1] || fullName,
        full_name: fullName,
        author: repo.owner?.login || fullName.split('/')[0] || 'unknown',
        owner_type: repo.owner?.type || 'User',
        avatar_url: repo.owner?.avatar_url || '',
        description: repo.description || '',
        category: item.category || 'Coding & Dev',
        stars: Number(metrics.stars ?? repo.stargazers_count ?? 0),
        forks: Number(metrics.forks ?? repo.forks_count ?? 0),
        watchers: Number(metrics.watchers ?? repo.subscribers_count ?? 0),
        open_issues: Number(metrics.open_issues ?? repo.open_issues_count ?? 0),
        contributors: Number(metrics.contributors ?? 0),
        commits_recent: Number(metrics.commits_recent ?? 0),
        skill_score: Number(item.skill_score ?? 0),
        trust_score: Number(item.trust_score ?? 0),
        score_breakdown: {
            stars: Number(breakdown.stars ?? 0),
            forks: Number(breakdown.forks ?? 0),
            contributions: Number(breakdown.contributions ?? 0),
            trust: Number(breakdown.trust ?? 0),
        },
        security_flags: Array.isArray(item.security_flags) ? item.security_flags : [],
        warnings: Array.isArray(item.warnings) ? item.warnings : [],
        license: repo.license?.spdx_id || 'Custom / Unspecified',
        license_name: repo.license?.name || '',
        pushed_at: repo.pushed_at || '',
        created_at: repo.created_at || '',
        github_url: repo.html_url || (fullName ? `https://github.com/${fullName}` : ''),
        homepage: repo.homepage || '',
        default_branch: repo.default_branch || 'main',
        topics: Array.isArray(repo.topics) ? repo.topics : [],
        has_skill_md: Boolean(skill.has_skill_md),
        manifest_path: skill.manifest_path || null,
        skill_count: Number(skill.skill_count ?? 0),
        install_command: skill.install_command || (fullName ? `npx skills add ${fullName}` : ''),
        supported_agents: Array.isArray(skill.supported_agents) ? skill.supported_agents : [],
        is_live: false,
    };
}

export async function fetchCategories() {
    try {
        const data = await fetchJsonWithFallback('./data/categories.json', 'categories.json');
        if (Array.isArray(data) && data.length > 0) return data;
    } catch {
        /* use fallback categories */
    }
    return FALLBACK_CATEGORIES;
}

export async function fetchSeedCatalog() {
    const data = await fetchJsonWithFallback('./data/catalog-seed.json', 'catalog-seed.json');
    const rawItems = Array.isArray(data) ? data : (Array.isArray(data?.items) ? data.items : []);
    const skills = rawItems.map(normalizeSeedItem).filter(s => s.id);
    return {
        skills,
        total: skills.length,
        generated_at: data?.generated_at || '',
        scoring_weights: data?.scoring_weights || { stars: 0.3, forks: 0.2, contributions: 0.3, trust: 0.2 },
        criteria: data?.criteria || { gates: [], subscores: {} },
        from_seed: true,
    };
}

function isSafeLiveRepo(it) {
    if (!it || it.fork || it.archived || it.disabled) return false;
    const text = `${it.full_name || ''} ${it.description || ''} ${(it.topics || []).join(' ')}`.toLowerCase();
    if (BLOCKED_TERMS.some(term => text.includes(term))) return false;
    return true;
}

function scoreLiveRepo(it) {
    const stars = Number(it.stargazers_count || 0);
    const forks = Number(it.forks_count || 0);
    const starsSub = Math.min(100, Math.max(0, Math.round((Math.log10(Math.max(stars, 100)) - 2) / 3.48 * 100)));
    const forksSub = Math.min(100, Math.max(0, Math.round((Math.log10(Math.max(forks, 10)) - 1) / 3.6 * 100)));
    const ageDays = it.pushed_at ? (Date.now() - Date.parse(it.pushed_at)) / 86_400_000 : 365;
    const recency = ageDays <= 14 ? 85 : ageDays <= 60 ? 68 : ageDays <= 180 ? 48 : 25;
    const spdx = it.license?.spdx_id || '';
    const hasOsi = ALLOWED_LICENSES.has(spdx);
    const trustSub = Math.min(100, (hasOsi ? 40 : 15) + 30 + (it.description ? 10 : 0));
    const composite = Number((starsSub * 0.3 + forksSub * 0.2 + recency * 0.3 + trustSub * 0.2).toFixed(1));
    return {
        skill_score: composite,
        trust_score: trustSub,
        score_breakdown: { stars: starsSub, forks: forksSub, contributions: recency, trust: trustSub },
        hasOsi,
    };
}

function inferAgentsFromRepo(it) {
    const hay = `${it.full_name || ''} ${it.description || ''} ${(it.topics || []).join(' ')}`.toLowerCase();
    const agents = [];
    if (hay.includes('claude')) agents.push('Claude Code');
    if (hay.includes('codex') || hay.includes('openai')) agents.push('Codex');
    if (hay.includes('gemini')) agents.push('Gemini CLI');
    if (hay.includes('cursor')) agents.push('Cursor');
    if (hay.includes('antigravity')) agents.push('Antigravity');
    if (hay.includes('copilot')) agents.push('GitHub Copilot');
    if (agents.length === 0) agents.push('Claude Code', 'Codex', 'Gemini CLI');
    return agents;
}

function inferCategoryFromRepo(it) {
    const hay = `${it.full_name || ''} ${it.description || ''} ${(it.topics || []).join(' ')}`.toLowerCase();
    if (/(security|audit|vuln|appsec|pentest)/.test(hay)) return 'Security & Audit';
    if (/(design|ui|ux|frontend|react|css|tailwind|remotion)/.test(hay)) return 'Design & Frontend';
    if (/(doc|pdf|docx|markdown|writing|notebook)/.test(hay)) return 'Docs & Content';
    if (/(data|ml|ai|rag|science|research|sql|polars)/.test(hay)) return 'Data & AI';
    if (/(docker|k8s|kubernetes|cloud|devops|terraform|deploy|ci)/.test(hay)) return 'DevOps & Cloud';
    if (/(browser|playwright|automation|seo|marketing|product)/.test(hay)) return 'Productivity & Browser';
    if (/(orchestr|registry|awesome|agent-skills|marketplace)/.test(hay)) return 'Agents & Orchestration';
    return 'Coding & Dev';
}

function mapGitHubSearchItem(it) {
    const scored = scoreLiveRepo(it);
    const spdx = it.license?.spdx_id || 'Custom / Unspecified';
    const flags = ['live-github'];
    if (scored.hasOsi) flags.push('osi-license');
    return {
        id: it.full_name,
        rank: null,
        name: it.name,
        full_name: it.full_name,
        author: it.owner?.login || '',
        owner_type: it.owner?.type || 'User',
        avatar_url: it.owner?.avatar_url || '',
        description: it.description || '',
        category: inferCategoryFromRepo(it),
        stars: Number(it.stargazers_count || 0),
        forks: Number(it.forks_count || 0),
        watchers: Number(it.watchers_count || 0),
        open_issues: Number(it.open_issues_count || 0),
        contributors: 0,
        commits_recent: 0,
        skill_score: scored.skill_score,
        trust_score: scored.trust_score,
        score_breakdown: scored.score_breakdown,
        security_flags: flags,
        warnings: ['live-search-unverified-tree'],
        license: spdx,
        license_name: it.license?.name || '',
        pushed_at: it.pushed_at || '',
        created_at: it.created_at || '',
        github_url: it.html_url || '',
        homepage: it.homepage || '',
        default_branch: it.default_branch || 'main',
        topics: Array.isArray(it.topics) ? it.topics : [],
        has_skill_md: true,
        manifest_path: 'SKILL.md',
        skill_count: 1,
        install_command: `npx skills add ${it.full_name}`,
        supported_agents: inferAgentsFromRepo(it),
        is_live: true,
    };
}

export async function searchGitHubSkills(query, existingCatalog = []) {
    const clean = String(query || '').trim();
    const qLower = clean.toLowerCase();

    const localMatches = clean
        ? existingCatalog.filter(s =>
            s.name.toLowerCase().includes(qLower) ||
            s.full_name.toLowerCase().includes(qLower) ||
            s.author.toLowerCase().includes(qLower) ||
            s.description.toLowerCase().includes(qLower) ||
            s.category.toLowerCase().includes(qLower) ||
            s.topics.some(t => t.toLowerCase().includes(qLower)) ||
            s.supported_agents.some(a => a.toLowerCase().includes(qLower)),
        )
        : [];

    const ghQuery = clean
        ? `${clean} ("SKILL.md" OR "agent-skills" OR "claude-skills" OR "codex-skills" OR "gemini-skills") fork:false archived:false`
        : `("SKILL.md" OR "agent-skills" OR "claude-skills") stars:>=200 fork:false archived:false`;

    const url = `https://api.github.com/search/repositories?q=${encodeURIComponent(ghQuery)}&sort=stars&order=desc&per_page=30`;
    const res = await fetch(url, { headers: githubHeaders() });
    if (!res.ok) {
        if (res.status === 403 || res.status === 429) {
            throw new Error('GitHub API rate limit reached. Open Menu -> Settings and save a GitHub token to raise limits.');
        }
        throw new Error(`GitHub API HTTP ${res.status}`);
    }
    const json = await res.json();
    const byId = new Map();
    for (const s of localMatches) {
        byId.set(s.id.toLowerCase(), s);
    }
    for (const it of (json.items || [])) {
        if (!isSafeLiveRepo(it)) continue;
        const key = String(it.full_name || '').toLowerCase();
        if (!byId.has(key)) {
            byId.set(key, mapGitHubSearchItem(it));
        }
    }
    return {
        skills: [...byId.values()],
        total: byId.size,
        live_count: Math.max(0, byId.size - localMatches.length),
    };
}

export async function refreshCatalogMetrics(seedSkills) {
    const url = `https://api.github.com/search/repositories?q=${encodeURIComponent('("SKILL.md" OR "agent-skills" OR "claude-skills") stars:>=500 fork:false archived:false')}&sort=stars&order=desc&per_page=50`;
    const res = await fetch(url, { headers: githubHeaders() });
    if (!res.ok) {
        if (res.status === 403 || res.status === 429) {
            throw new Error('GitHub rate limit reached. Save a token in Settings to refresh live metrics.');
        }
        throw new Error(`GitHub API HTTP ${res.status}`);
    }
    const json = await res.json();
    const liveById = new Map();
    for (const it of (json.items || [])) {
        liveById.set(String(it.full_name || '').toLowerCase(), it);
    }

    let updatedCount = 0;
    const merged = seedSkills.map((skill) => {
        const live = liveById.get(skill.id.toLowerCase());
        if (!live) return skill;
        updatedCount += 1;
        return {
            ...skill,
            stars: Number(live.stargazers_count ?? skill.stars),
            forks: Number(live.forks_count ?? skill.forks),
            open_issues: Number(live.open_issues_count ?? skill.open_issues),
            pushed_at: live.pushed_at || skill.pushed_at,
            description: live.description || skill.description,
        };
    });

    return {
        skills: merged,
        updatedCount,
        checkedAt: new Date().toISOString(),
    };
}
