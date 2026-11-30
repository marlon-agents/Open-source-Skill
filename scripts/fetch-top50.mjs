// Generates data/curated.json, data/catalog-seed.json, and docs/CATALOG_AUDIT.md
// using the 5-Gate curation policy defined in data/curation-policy.json:
//   1) Real Popularity & Maturity (stars, forks, repo age, owner age)
//   2) Active Maintenance & Community (non-fork, non-archived, recent push, contributors)
//   3) Security & License Hygiene (allowed SPDX license or allowlist, blocklist clean)
//   4) Verified AI Agent Skill Structure (SKILL.md, skills/, manifests, skill registry/CLI)
//   5) Weighted Composite Score (0-100: Stars 30%, Forks 20%, Contributions 30%, Trust 20%)
//
// Usage: node scripts/fetch-top50.mjs [--help]
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

if (process.argv.includes('--help') || process.argv.includes('-h')) {
  console.log([
    'OpenSkill Top 50 Curator (scripts/fetch-top50.mjs)',
    '',
    'Fetches live GitHub repository metrics, verifies SKILL.md / skill pack structures,',
    'applies the 5-gate curation policy (data/curation-policy.json), scores and ranks',
    'the Top 50 open-source AI agent skill repositories, and outputs:',
    '  - data/curated.json',
    '  - data/catalog-seed.json',
    '  - docs/CATALOG_AUDIT.md',
    '',
    'Options:',
    '  --help, -h    Show this help message and exit',
    '',
    'Environment:',
    '  GITHUB_TOKEN  Optional GitHub token (falls back to `gh auth token`)',
  ].join('\n'));
  process.exit(0);
}

const policy = JSON.parse(readFileSync(resolve(root, 'data/curation-policy.json'), 'utf8'));
const categories = JSON.parse(readFileSync(resolve(root, 'data/categories.json'), 'utf8'));
const T = policy.thresholds.curated;
const W = policy.scoring_weights;

function resolveGithubToken() {
  if (process.env.GITHUB_TOKEN?.trim()) return process.env.GITHUB_TOKEN.trim();
  try {
    const t = execFileSync('gh', ['auth', 'token'], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim();
    if (t) return t;
  } catch {
    // Fall back to unauthenticated requests with lower rate limit
  }
  return null;
}

const TOKEN = resolveGithubToken();
const HEADERS = {
  'User-Agent': 'openskill-curator/1.0',
  Accept: 'application/vnd.github+json',
  'X-GitHub-Api-Version': '2022-11-28',
  ...(TOKEN ? { Authorization: `Bearer ${TOKEN}` } : {}),
};

const NOW = Date.now();
const DAY_MS = 86_400_000;
const SINCE_PUSH = new Date(NOW - T.max_inactive_push_days * DAY_MS).toISOString().slice(0, 10);
const SINCE_COMMITS = new Date(NOW - T.recent_commits_window_days * DAY_MS).toISOString();
const sleep = ms => new Promise(r => setTimeout(r, ms));
const daysSince = iso => (iso ? (NOW - Date.parse(iso)) / DAY_MS : Number.POSITIVE_INFINITY);
const clamp = (min, max, val) => Math.max(min, Math.min(max, val));

// Flagship AI Agent Skill repositories across ecosystems
const FLAGSHIP_SEEDS = [
  'anthropics/skills',
  'anthropics/claude-plugins-official',
  'vercel-labs/skills',
  'vercel-labs/agent-skills',
  'openai/skills',
  'obra/superpowers',
  'affaan-m/ECC',
  'sickn33/agentic-awesome-skills',
  'ComposioHQ/awesome-claude-skills',
  'VoltAgent/awesome-agent-skills',
  'VoltAgent/awesome-openclaw-skills',
  'hesreallyhim/awesome-claude-code',
  'travisvn/awesome-claude-skills',
  'BehiSecc/awesome-claude-skills',
  'composio-community/awesome-codex-skills',
  'github/awesome-copilot',
  'agentskills/agentskills',
  'morluto/rea',
  'nextlevelbuilder/ui-ux-pro-max-skill',
  'Leonxlnx/taste-skill',
  'addyosmani/agent-skills',
  'addyosmani/web-quality-skills',
  'pbakaus/impeccable',
  'emilkowalski/skills',
  'Nutlope/hallmark',
  'heydamir/unslop',
  'thedotmack/claude-mem',
  'K-Dense-AI/scientific-agent-skills',
  'Orchestra-Research/AI-Research-SKILLs',
  'muratcankoylan/Agent-Skills-for-Context-Engineering',
  'alirezarezvani/claude-skills',
  'wshobson/agents',
  'davila7/claude-code-templates',
  'EveryInc/compound-engineering-plugin',
  'obsidianmd/obsidian-skills',
  'AgriciDaniel/claude-obsidian',
  'AgriciDaniel/claude-seo',
  'coreyhaines31/marketingskills',
  'phuryn/pm-skills',
  'RefoundAI/lenny-skills',
  'blader/humanizer',
  'op7418/Humanizer-zh',
  'op7418/guizang-ppt-skill',
  'JimLiu/baoyu-skills',
  'OthmanAdi/planning-with-files',
  'cloudflare/security-audit-skill',
  'cloudflare/skills',
  'supabase/agent-skills',
  'expo/skills',
  'remotion-dev/skills',
  'huggingface/skills',
  'google/skills',
  'google-labs-code/stitch-skills',
  'microsoft/skills',
  'microsoft/SkillOpt',
  'getsentry/skills',
  'trailofbits/skills',
  'stripe/ai',
  'NVIDIA/SkillSpector',
  'mukul975/Anthropic-Cybersecurity-Skills',
  'elementalsouls/Claude-BugHunter',
  'zhaoxuya520/reverse-skill',
  'alibaba/open-code-review',
  'Egonex-AI/Understand-Anything',
  'Graphify-Labs/graphify',
  'tt-a1i/archify',
  'nexu-io/open-design',
  'nexu-io/openmotion',
  'heygen-com/hyperframes',
  'cathrynlavery/diagram-design',
  'wheresryan22/anatomy',
  'mvanhorn/last30days-skill',
  'career-ops-hq/career-ops',
  'shanraisshan/claude-code-best-practice',
  'Imbad0202/academic-research-skills',
  'wanshuiyin/Auto-claude-code-research-in-sleep',
  'teng-lin/notebooklm-py',
  'iOfficeAI/OfficeCLI',
  'googleworkspace/cli',
  'larksuite/cli',
  'yusufkaraaslan/Skill_Seekers',
  'backnotprop/plannotator',
  'Donchitos/Claude-Code-Game-Studios',
  'alchaincyf/nuwa-skill',
  'alchaincyf/huashu-design',
  'virgiliojr94/book-to-skill',
  'titanwings/distilly',
  'nidhinjs/prompt-master',
  'ConardLi/garden-skills',
  'KKKKhazix/khazix-skills',
  'DietrichGebert/ponytail',
  'ayghri/i-have-adhd',
  'mksglu/context-mode',
  'latent-spaces/brag',
  'Vincentwei1021/video-shotcraft',
  'lemomo-ai/lemo-opuscar',
];

const SEARCH_QUERIES = [
  `SKILL.md stars:>=${T.min_stars} pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:agent-skills stars:>=${T.min_stars} pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:claude-skills stars:>=${T.min_stars} pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:claude-code-skills stars:>=${T.min_stars} pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:codex-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:gemini-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:cursor-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:antigravity-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:mcp-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:ai-skills stars:>=${T.min_stars} pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"agent skills" stars:>=500 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"claude skills" stars:>=500 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"awesome-claude-skills" stars:>=200 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"awesome-agent-skills" stars:>=200 pushed:>=${SINCE_PUSH} fork:false archived:false`,
];

async function ghFetchResponse(url, allowNotFound = false) {
  for (let attempt = 0; attempt < 3; attempt++) {
    const r = await fetch(url, { headers: HEADERS });
    if (r.status === 404 && allowNotFound) return null;
    if (r.status === 403 || r.status === 429) {
      const remaining = r.headers.get('x-ratelimit-remaining');
      const reset = r.headers.get('x-ratelimit-reset');
      if (remaining === '0' && reset) {
        const wait = Math.max(2000, Number(reset) * 1000 - Date.now() + 2000);
        console.log(`Rate limit hit, waiting ${Math.round(wait / 1000)}s...`);
        await sleep(wait);
        continue;
      }
      // 403 without rate limit exhaustion (e.g. contributor list too large)
      const body = await r.text();
      if (/too large/i.test(body)) return { status: 403, tooLarge: true };
      await sleep(5000);
      continue;
    }
    if (!r.ok) throw new Error(`HTTP ${r.status} at ${url}`);
    return r;
  }
  throw new Error(`Failed after retries at ${url}`);
}

async function ghFetchJson(url, allowNotFound = false) {
  const r = await ghFetchResponse(url, allowNotFound);
  if (!r || r.tooLarge) return null;
  if (r.status === 204) return [];
  return r.json();
}

function parseLastPageFromLink(linkHeader) {
  if (!linkHeader) return null;
  const match = linkHeader.match(/[?&]page=(\d+)>;\s*rel="last"/i);
  return match ? Number(match[1]) : null;
}

async function fetchPaginatedCount(baseUrl) {
  const sep = baseUrl.includes('?') ? '&' : '?';
  const r = await ghFetchResponse(`${baseUrl}${sep}per_page=1`, true);
  if (!r) return 0;
  if (r.tooLarge) {
    // Fallback for giant repos whose anonymous contributor list is capped
    const r100 = await ghFetchResponse(`${baseUrl.replace(/([?&])anon=true(&|$)/, '$1').replace(/[?&]$/, '')}${baseUrl.includes('?') ? '&' : '?'}per_page=100`, true);
    if (!r100 || r100.tooLarge || r100.status === 204) return 100;
    const link100 = parseLastPageFromLink(r100.headers.get('link'));
    if (link100) return link100 * 100;
    const arr = await r100.json();
    return Array.isArray(arr) ? arr.length : 1;
  }
  if (r.status === 204) return 0;
  const lastPage = parseLastPageFromLink(r.headers.get('link'));
  if (lastPage !== null) return lastPage;
  const arr = await r.json();
  return Array.isArray(arr) ? arr.length : 0;
}

async function searchRepos(q, perPage = 50, page = 1) {
  const url = `https://api.github.com/search/repositories?q=${encodeURIComponent(q)}&sort=stars&order=desc&per_page=${perPage}&page=${page}`;
  const data = await ghFetchJson(url);
  return data?.items || [];
}

function matchesBlocked(repo, override) {
  const fullName = repo.full_name.toLowerCase();
  const desc = (repo.description || '').toLowerCase();
  const topics = (repo.topics || []).map(t => t.toLowerCase());
  const nameAndTopics = `${fullName} ${topics.join(' ')}`;
  const allText = `${nameAndTopics} ${desc}`;

  if ((policy.blocked_repos || []).some(b => b.toLowerCase() === fullName)) {
    return 'explicit_blocklist';
  }
  if (override?.is_canonical_skill_repo) return null;

  for (const kw of policy.blocked_keywords || []) {
    if (allText.includes(kw.toLowerCase())) return `blocked_keyword:${kw}`;
  }
  for (const kw of policy.blocked_name_and_topic_keywords || []) {
    if (nameAndTopics.includes(kw.toLowerCase())) return `blocked_name_topic:${kw}`;
  }
  for (const kw of policy.non_skill_keywords || []) {
    if (nameAndTopics.includes(kw.toLowerCase())) return `non_skill_indicator:${kw}`;
  }
  return null;
}

const ownerCache = new Map();
async function getOwnerAgeDays(login) {
  const key = login.toLowerCase();
  if (ownerCache.has(key)) return ownerCache.get(key);
  try {
    const u = await ghFetchJson(`https://api.github.com/users/${encodeURIComponent(login)}`, true);
    const days = u?.created_at ? daysSince(u.created_at) : 0;
    ownerCache.set(key, days);
    return days;
  } catch {
    ownerCache.set(key, 0);
    return 0;
  }
}

async function inspectSkillTree(repo) {
  const branch = repo.default_branch || 'main';
  const tree = await ghFetchJson(
    `https://api.github.com/repos/${repo.full_name}/git/trees/${encodeURIComponent(branch)}?recursive=1`,
    true,
  );
  const paths = (tree?.tree || []).map(entry => entry.path);
  const skillMdPaths = paths.filter(p => /(^|\/)SKILL\.md$/i.test(p));
  const skillDirs = paths.filter(p =>
    /(^|\/)(skills|\.claude\/skills|\.agents\/skills|\.codex\/skills|\.gemini\/skills|\.cursor\/skills|\.opencode\/skills|\.windsurf\/skills|\.github\/skills)\//i.test(p),
  );
  const commandMdPaths = paths.filter(p =>
    /(^|\/)(\.claude\/commands|commands|agents|skills)\/[^/]+\.md$/i.test(p) && !/readme\.md$/i.test(p),
  );

  const manifestCandidates = [
    '.claude-plugin/marketplace.json',
    '.claude-plugin/plugin.json',
    'skills.json',
    'skills-lock.json',
    'skills.yaml',
    'skill.json',
    'SKILL.md',
    'AGENTS.md',
    'CLAUDE.md',
    'GEMINI.md',
    'README.md',
  ];
  let manifestPath = null;
  for (const cand of manifestCandidates) {
    const hit = paths.find(p => p.toLowerCase() === cand.toLowerCase() || p.toLowerCase().endsWith(`/${cand.toLowerCase()}`));
    if (hit) {
      manifestPath = hit;
      break;
    }
  }
  if (!manifestPath && skillMdPaths.length > 0) {
    manifestPath = skillMdPaths[0];
  }

  const hasSkillMd = skillMdPaths.length > 0;
  const skillCount = skillMdPaths.length > 0 ? skillMdPaths.length : commandMdPaths.length;
  const hasSecurityPolicy = paths.some(p => /(^|\/)SECURITY\.md$/i.test(p));
  const hasLicenseInTree = paths.some(p => /(^|\/)LICEN[SC]E(\.|$)/i.test(p));
  const hasReadme = paths.some(p => /^README(\.|$)/i.test(p));

  return {
    paths,
    hasSkillMd,
    hasSkillDirs: skillDirs.length > 0,
    hasPluginManifest: paths.some(p => /\.claude-plugin\/(marketplace|plugin)\.json$/i.test(p) || /(^|\/)skills?\.json$/i.test(p)),
    manifestPath,
    skillCount,
    hasSecurityPolicy,
    hasLicenseInTree,
    hasReadme,
    truncated: Boolean(tree?.truncated),
  };
}

function detectSupportedAgents(repo, treeInfo) {
  const joinedPaths = treeInfo.paths.join('\n').toLowerCase();
  const metaText = `${repo.full_name} ${repo.description || ''} ${(repo.topics || []).join(' ')}`.toLowerCase();
  const agents = new Set();

  if (/\.claude(-plugin)?\//.test(joinedPaths) || /\bclaude(-code|-skills|\b)/.test(metaText)) agents.add('Claude Code');
  if (/\.codex\//.test(joinedPaths) || /\bcodex\b/.test(metaText)) agents.add('Codex');
  if (/\.gemini\//.test(joinedPaths) || /\bgemini(-cli|-skills|\b)/.test(metaText)) agents.add('Gemini CLI');
  if (/\.cursor\//.test(joinedPaths) || /\bcursor\b/.test(metaText)) agents.add('Cursor');
  if (/\.agents?\//.test(joinedPaths) || /\bantigravity\b/.test(metaText)) agents.add('Antigravity');
  if (/\.opencode\//.test(joinedPaths) || /\bopencode\b/.test(metaText)) agents.add('OpenCode');
  if (/\.windsurf\//.test(joinedPaths) || /\bwindsurf\b/.test(metaText)) agents.add('Windsurf');
  if (/\.github\/(skills|copilot)/.test(joinedPaths) || /\bcopilot\b/.test(metaText)) agents.add('GitHub Copilot');
  if (/\bopenclaw\b/.test(metaText)) agents.add('OpenClaw');

  // SKILL.md follows the open Agent Skills cross-agent spec
  if (treeInfo.hasSkillMd && agents.size === 0) {
    agents.add('Claude Code');
    agents.add('Codex');
    agents.add('Cursor');
    agents.add('Gemini CLI');
    agents.add('Antigravity');
  } else if (treeInfo.hasSkillMd && agents.size === 1 && /\bagent[- ]skills?\b|\bskill\.md\b/.test(metaText)) {
    agents.add('Codex');
    agents.add('Cursor');
    agents.add('Antigravity');
  }

  return [...agents];
}

function inferCategory(repo, override) {
  if (override?.category) return override.category;

  const validNames = new Set(categories.map(c => c.name));
  const haystack = `${repo.full_name} ${(repo.topics || []).join(' ')} ${repo.description || ''}`.toLowerCase();

  const rules = {
    'Security & Audit': [
      ['security-audit', 10], ['cybersecurity', 10], ['skillspector', 10], ['bughunter', 10],
      ['trailofbits', 9], ['reverse-skill', 9], ['red-team', 8], ['bug bounty', 8],
      ['vulnerability', 7], ['appsec', 7], ['penetration testing', 7], ['malware', 6], ['security', 5],
    ],
    'Design & Frontend': [
      ['ui-ux', 10], ['taste-skill', 10], ['impeccable', 10], ['emilkowalski', 10],
      ['unslop', 10], ['hallmark', 10], ['open-design', 10], ['stitch-skills', 10],
      ['web-quality', 9], ['remotion', 9], ['hyperframes', 9], ['openmotion', 9],
      ['video-shotcraft', 9], ['diagram-design', 9], ['archify', 8], ['anatomy', 8],
      ['huashu-design', 9], ['expo/skills', 10], ['vercel-labs/agent-skills', 10],
      ['design', 5], ['animation', 6], ['frontend', 6], ['react', 5], ['anti-slop', 8],
      ['svg', 5], ['video', 4], ['css', 5],
    ],
    'Data & AI': [
      ['scientific-agent-skills', 10], ['ai-research-skills', 10], ['context-engineering', 10],
      ['academic-research', 10], ['nature-skills', 10], ['auto-claude-code-research', 10],
      ['huggingface/skills', 10], ['notebooklm', 9], ['bioinformatics', 8], ['chemoinformatics', 8],
      ['ai-scientist', 8], ['research', 5], ['dataset', 5], ['machine learning', 6], ['rag', 5],
    ],
    'Docs & Content': [
      ['obsidian-skills', 10], ['claude-obsidian', 10], ['humanizer', 10], ['guizang-ppt', 10],
      ['officecli', 10], ['book-to-skill', 10], ['baoyu-skills', 10], ['brag', 8],
      ['slide decks', 7], ['markdown', 5], ['note-taking', 6], ['second brain', 6],
      ['writing', 5], ['pdf', 5], ['office suite', 6], ['editorial', 5],
    ],
    'DevOps & Cloud': [
      ['cloudflare/skills', 10], ['supabase/agent-skills', 10], ['google/skills', 10],
      ['microsoft/skills', 10], ['getsentry/skills', 10], ['stripe/ai', 10],
      ['kubernetes', 7], ['docker', 6], ['cloud', 5], ['terraform', 7], ['ci/cd', 7], ['deploy', 5],
    ],
    'Productivity & Browser': [
      ['marketingskills', 10], ['claude-seo', 10], ['pm-skills', 10], ['lenny-skills', 10],
      ['career-ops', 10], ['last30days', 10], ['googleworkspace/cli', 10], ['larksuite/cli', 10],
      ['i-have-adhd', 10], ['seo', 7], ['marketing', 7], ['product management', 7],
      ['playwright', 7], ['browser', 6], ['automation', 4],
    ],
    'Coding & Dev': [
      ['superpowers', 9], ['affaan-m/ecc', 10], ['open-code-review', 10], ['understand-anything', 10],
      ['graphify', 9], ['plannotator', 10], ['skill_seekers', 9], ['ponytail', 9],
      ['awesome-copilot', 10], ['claude-code-best-practice', 9], ['claude-code-game-studios', 9],
      ['morluto/rea', 10], ['reverse engineer', 8], ['code-review', 7], ['debugging', 6],
      ['ast', 6], ['tdd', 6], ['software development', 6], ['coding', 4], ['engineering', 4],
    ],
    'Agents & Orchestration': [
      ['anthropics/skills', 10], ['vercel-labs/skills', 10], ['openai/skills', 10],
      ['agentskills/agentskills', 10], ['awesome-claude-skills', 10], ['awesome-agent-skills', 10],
      ['awesome-openclaw-skills', 10], ['awesome-claude-code', 10], ['awesome-codex-skills', 10],
      ['agentic-awesome-skills', 10], ['claude-plugins-official', 10], ['wshobson/agents', 10],
      ['claude-code-templates', 10], ['alirezarezvani/claude-skills', 10], ['compound-engineering', 10],
      ['claude-mem', 9], ['planning-with-files', 9], ['skillopt', 9], ['nuwa-skill', 9],
      ['distilly', 9], ['prompt-master', 9], ['context-mode', 9], ['marketplace', 6],
      ['orchestration', 6], ['skills library', 5], ['agent-skills', 3],
    ],
  };

  let bestCat = 'Agents & Orchestration';
  let bestScore = -1;
  for (const [cat, patterns] of Object.entries(rules)) {
    if (!validNames.has(cat)) continue;
    let score = 0;
    for (const [term, pts] of patterns) {
      if (haystack.includes(term)) score += pts;
    }
    if (score > bestScore) {
      bestScore = score;
      bestCat = cat;
    }
  }
  return bestCat;
}

function isVerifiedSkillRepo(repo, treeInfo, override) {
  if (override?.is_canonical_skill_repo) return true;
  if (treeInfo.hasSkillMd || treeInfo.hasPluginManifest) return true;
  const meta = `${repo.full_name} ${repo.description || ''} ${(repo.topics || []).join(' ')}`.toLowerCase();
  if (treeInfo.hasSkillDirs && /\b(skill|skills|claude|codex|cursor|antigravity|gemini|agent|mcp|plugin)\b/.test(meta)) {
    return true;
  }
  if (/\b(awesome-claude|awesome-agent|awesome-codex|awesome-copilot|agent-skills|claude-skills)\b/.test(meta)) {
    return true;
  }
  return false;
}

function computeScores(repo, metrics, treeInfo, repoAgeDays, pushAgeDays) {
  // 1. Stars sub-score (0-100, log10 scaled)
  const starsScore = clamp(
    0,
    100,
    Math.round(((Math.log10(Math.max(metrics.stars, 1)) - 2.0) / 3.5) * 100),
  );

  // 2. Forks sub-score (0-100, log10 scaled)
  const forksScore = clamp(
    0,
    100,
    Math.round(((Math.log10(Math.max(metrics.forks, 1)) - 1.0) / 3.6) * 100),
  );

  // 3. Contributions & Activity sub-score (0-100)
  const contribPts = clamp(0, 45, Math.round((Math.log10(Math.max(metrics.contributors, 1)) / 2.6) * 45));
  const commitsPts = clamp(0, 25, Math.round((Math.log10(Math.max(metrics.commits_recent + 1, 1)) / 2.2) * 25));
  const pushPts = pushAgeDays <= 7 ? 20 : pushAgeDays <= 30 ? 16 : pushAgeDays <= 90 ? 11 : pushAgeDays <= 180 ? 6 : 2;
  const watchersPts = Math.min(6, Math.round(Math.log10(Math.max(metrics.watchers, 1)) * 2));
  const issuesPts = metrics.open_issues >= 10 ? 4 : metrics.open_issues >= 3 ? 2 : metrics.open_issues >= 1 ? 1 : 0;
  const contributionsScore = clamp(0, 100, contribPts + commitsPts + pushPts + watchersPts + issuesPts);

  // 4. Trust & Skill Quality sub-score (0-100)
  const spdx = repo.license?.spdx_id || '';
  let licensePts = 0;
  if ((policy.osi_licenses || []).includes(spdx)) licensePts = 25;
  else if ((policy.allowed_licenses || []).includes(spdx)) licensePts = 18;
  else if (spdx === 'NOASSERTION' && treeInfo.hasLicenseInTree) licensePts = 14;
  else if (treeInfo.hasLicenseInTree) licensePts = 12;

  let skillStructPts = 0;
  if (treeInfo.hasSkillMd) skillStructPts += 15;
  else if (treeInfo.hasPluginManifest || treeInfo.hasSkillDirs) skillStructPts += 8;
  if (treeInfo.skillCount >= 10) skillStructPts += 10;
  else if (treeInfo.skillCount >= 3) skillStructPts += 7;
  else if (treeInfo.skillCount >= 1) skillStructPts += 4;
  if (treeInfo.hasPluginManifest) skillStructPts += 5;
  skillStructPts = Math.min(30, skillStructPts);

  const nonForkPts = !repo.fork && !repo.archived ? 8 : 0;
  const agePts = repoAgeDays >= 365 ? 12 : repoAgeDays >= 180 ? 9 : repoAgeDays >= 90 ? 6 : repoAgeDays >= 30 ? 3 : 0;
  const maturityPts = nonForkPts + agePts;

  const isOrg = repo.owner?.type === 'Organization';
  const secPts = treeInfo.hasSecurityPolicy ? 10 : 0;
  const orgPts = isOrg ? 7 : 0;
  const docsPts = (repo.description ? 3 : 0) + ((repo.topics || []).length >= 2 ? 3 : 0) + (repo.homepage || treeInfo.hasReadme ? 2 : 0);
  const governancePts = Math.min(25, secPts + orgPts + docsPts);

  const trustScore = clamp(0, 100, licensePts + skillStructPts + maturityPts + governancePts);

  const skillScore = Number(
    (
      W.stars * starsScore +
      W.forks * forksScore +
      W.contributions * contributionsScore +
      W.trust * trustScore
    ).toFixed(1),
  );

  return {
    skillScore,
    trustScore,
    scoreBreakdown: {
      stars: starsScore,
      forks: forksScore,
      contributions: contributionsScore,
      trust: trustScore,
    },
  };
}

export async function evaluateCandidate(fullName) {
  const override = (policy.manual_allowlist_overrides || []).find(
    o => o.id?.toLowerCase() === fullName.toLowerCase(),
  );

  // Always fetch full repo details so watchers (subscribers_count) and license are exact
  const repo = await ghFetchJson(`https://api.github.com/repos/${fullName}`, true);
  if (!repo) return { ok: false, id: fullName, reason: 'not_found' };

  if (repo.fork || repo.archived || repo.disabled) {
    return { ok: false, id: repo.full_name, reason: 'fork_archived_or_disabled' };
  }
  if ((repo.stargazers_count || 0) < T.min_stars) {
    return { ok: false, id: repo.full_name, reason: `low_stars:${repo.stargazers_count || 0}` };
  }
  if ((repo.forks_count || 0) < T.min_forks) {
    return { ok: false, id: repo.full_name, reason: `low_forks:${repo.forks_count || 0}` };
  }

  const repoAgeDays = daysSince(repo.created_at);
  if (repoAgeDays < T.min_repo_age_days) {
    return { ok: false, id: repo.full_name, reason: `too_young:${Math.round(repoAgeDays)}d` };
  }
  const pushAgeDays = daysSince(repo.pushed_at);
  if (pushAgeDays > T.max_inactive_push_days) {
    return { ok: false, id: repo.full_name, reason: `stale_push:${Math.round(pushAgeDays)}d` };
  }

  const blockReason = matchesBlocked(repo, override);
  if (blockReason) {
    return { ok: false, id: repo.full_name, reason: blockReason };
  }

  const spdx = repo.license?.spdx_id || '';
  const hasAllowedLicense = (policy.allowed_licenses || []).includes(spdx);
  if (!hasAllowedLicense && !override?.allow_missing_license) {
    return { ok: false, id: repo.full_name, reason: `untrusted_license:${spdx || 'NONE'}` };
  }

  const ownerAgeDays = await getOwnerAgeDays(repo.owner.login);
  if (ownerAgeDays < T.min_owner_age_days) {
    return { ok: false, id: repo.full_name, reason: `young_owner:${Math.round(ownerAgeDays)}d` };
  }

  const treeInfo = await inspectSkillTree(repo);
  if (!isVerifiedSkillRepo(repo, treeInfo, override)) {
    return { ok: false, id: repo.full_name, reason: 'no_verified_skill_structure' };
  }

  const [contributors, commitsRecent] = await Promise.all([
    fetchPaginatedCount(`https://api.github.com/repos/${repo.full_name}/contributors?anon=true`),
    fetchPaginatedCount(`https://api.github.com/repos/${repo.full_name}/commits?since=${encodeURIComponent(SINCE_COMMITS)}`),
  ]);

  if (contributors < T.min_contributors) {
    return { ok: false, id: repo.full_name, reason: `low_contributors:${contributors}` };
  }

  const metrics = {
    stars: repo.stargazers_count || 0,
    forks: repo.forks_count || 0,
    watchers: repo.subscribers_count || 0,
    open_issues: repo.open_issues_count || 0,
    contributors,
    commits_recent: commitsRecent,
  };

  const { skillScore, trustScore, scoreBreakdown } = computeScores(
    repo,
    metrics,
    treeInfo,
    repoAgeDays,
    pushAgeDays,
  );

  const securityFlags = [];
  if ((policy.osi_licenses || []).includes(spdx)) securityFlags.push('osi-license');
  else if (hasAllowedLicense) securityFlags.push('open-license');
  if (treeInfo.hasSkillMd) securityFlags.push('skill-md-verified');
  if (treeInfo.hasPluginManifest) securityFlags.push('manifest-verified');
  if (treeInfo.skillCount >= 3) securityFlags.push('multi-skill-pack');
  if (treeInfo.hasSecurityPolicy) securityFlags.push('security-policy');
  if (repo.owner?.type === 'Organization') securityFlags.push('verified-org');
  if (repoAgeDays >= 180) securityFlags.push('established-repo');

  const warnings = [];
  if (!hasAllowedLicense) {
    warnings.push(treeInfo.hasLicenseInTree ? 'sub-package-or-custom-license' : 'no-root-spdx-license');
  }
  if (!treeInfo.hasSecurityPolicy) warnings.push('no-security-policy');
  if (!treeInfo.hasSkillMd) warnings.push('registry-or-cli-without-root-skill-md');
  if (contributors <= 1) warnings.push('single-contributor');

  const category = inferCategory(repo, override);
  const supportedAgents = detectSupportedAgents(repo, treeInfo);
  const installCommand = repo.full_name.toLowerCase() === 'vercel-labs/skills'
    ? 'npm install -g skills'
    : `npx skills add ${repo.full_name}`;

  return {
    ok: true,
    id: repo.full_name,
    category,
    skillScore,
    trustScore,
    scoreBreakdown,
    repoAgeDays: Math.round(repoAgeDays),
    entry: {
      rank: 0,
      category,
      skill_score: skillScore,
      trust_score: trustScore,
      score_breakdown: scoreBreakdown,
      security_flags: securityFlags,
      warnings,
      repo: {
        full_name: repo.full_name,
        name: repo.name,
        description: repo.description || null,
        html_url: repo.html_url,
        homepage: repo.homepage || null,
        default_branch: repo.default_branch || 'main',
        stargazers_count: repo.stargazers_count || 0,
        forks_count: repo.forks_count || 0,
        subscribers_count: repo.subscribers_count || 0,
        open_issues_count: repo.open_issues_count || 0,
        pushed_at: repo.pushed_at || null,
        created_at: repo.created_at || null,
        fork: Boolean(repo.fork),
        archived: Boolean(repo.archived),
        disabled: Boolean(repo.disabled),
        topics: (repo.topics || []).slice(0, 12),
        license: repo.license ? { spdx_id: repo.license.spdx_id, name: repo.license.name } : null,
        owner: {
          login: repo.owner.login,
          type: repo.owner.type || 'User',
          avatar_url: repo.owner.avatar_url,
        },
      },
      metrics,
      skill: {
        has_skill_md: treeInfo.hasSkillMd,
        manifest_path: treeInfo.manifestPath,
        skill_count: treeInfo.skillCount,
        install_command: installCommand,
        supported_agents: supportedAgents,
      },
    },
  };
}

function selectTop50(approved) {
  const byScoreDesc = (a, b) =>
    b.skillScore - a.skillScore ||
    b.entry.metrics.stars - a.entry.metrics.stars ||
    b.entry.metrics.forks - a.entry.metrics.forks;

  const sorted = [...approved].sort(byScoreDesc);
  const selected = [];
  const selectedKeys = new Set();
  const catCounts = new Map();
  const overflow = [];

  for (const item of sorted) {
    const key = item.id.toLowerCase();
    if (selectedKeys.has(key)) continue;
    const count = catCounts.get(item.category) || 0;
    if (count < T.max_per_category && selected.length < T.target_count) {
      selected.push(item);
      selectedKeys.add(key);
      catCounts.set(item.category, count + 1);
    } else {
      overflow.push(item);
    }
  }

  while (selected.length < T.target_count && overflow.length > 0) {
    const next = overflow.shift();
    const key = next.id.toLowerCase();
    if (!selectedKeys.has(key)) {
      selected.push(next);
      selectedKeys.add(key);
    }
  }

  selected.sort(byScoreDesc);
  selected.forEach((item, idx) => {
    item.entry.rank = idx + 1;
  });
  return selected;
}

function buildAuditMarkdown(selected, rejected, totalEvaluated, approvedTotal) {
  const catSummary = new Map();
  for (const s of selected) {
    catSummary.set(s.category, (catSummary.get(s.category) || 0) + 1);
  }
  const rejectSummary = new Map();
  for (const r of rejected) {
    const bucket = r.reason.split(':')[0];
    rejectSummary.set(bucket, (rejectSummary.get(bucket) || 0) + 1);
  }

  const lines = [
    `# Catalog Audit Report — OpenSkill Top ${T.target_count} AI Agent Skill Repositories`,
    '',
    `- **Generated at:** ${new Date().toISOString()}`,
    `- **Policy:** \`data/curation-policy.json\` (v${policy.version})`,
    `- **Scoring Weights:** Stars ${Math.round(W.stars * 100)}% | Forks ${Math.round(W.forks * 100)}% | Contributions & Activity ${Math.round(W.contributions * 100)}% | Trust & Skill Quality ${Math.round(W.trust * 100)}%`,
    `- **Candidates evaluated:** ${totalEvaluated}`,
    `- **Passed all 5 gates:** ${approvedTotal} (selected Top **${selected.length}**)`,
    `- **Rejected by curation gates:** ${rejected.length}`,
    '',
    '## Category Distribution',
    '',
    '| Category | Count |',
    '| :--- | ---: |',
    ...[...catSummary.entries()].sort((a, b) => b[1] - a[1]).map(([c, n]) => `| ${c} | ${n} |`),
    '',
    '## Rejection Summary (Gate Barriers)',
    '',
    '| Gate / Reason | Rejected |',
    '| :--- | ---: |',
    ...[...rejectSummary.entries()].sort((a, b) => b[1] - a[1]).map(([m, n]) => `| \`${m}\` | ${n} |`),
    '',
    `## Top ${T.target_count} Selected Skill Repositories`,
    '',
    '| Rank | Repository | Category | Score | Stars | Forks | Contribs | Commits (90d) | Trust | Skills | License |',
    '| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |',
  ];

  for (const s of selected) {
    const e = s.entry;
    const r = e.repo;
    const m = e.metrics;
    const spdx = r.license?.spdx_id || 'NONE';
    lines.push(
      `| #${e.rank} | [${r.full_name}](${r.html_url}) | ${e.category} | **${e.skill_score.toFixed(1)}** | ${m.stars.toLocaleString('en-US')} | ${m.forks.toLocaleString('en-US')} | ${m.contributors.toLocaleString('en-US')} | ${m.commits_recent.toLocaleString('en-US')} | ${e.trust_score} | ${e.skill.skill_count} | \`${spdx}\` |`,
    );
  }

  return lines.join('\n') + '\n';
}

async function main() {
  console.log(`Starting OpenSkill Top ${T.target_count} curation (auth=${Boolean(TOKEN)})...`);

  const candidates = new Set([
    ...(policy.manual_allowlist_overrides || []).map(o => o.id).filter(Boolean),
    ...FLAGSHIP_SEEDS,
  ]);

  for (const q of SEARCH_QUERIES) {
    try {
      const items = await searchRepos(q, 50, 1);
      for (const it of items) candidates.add(it.full_name);
    } catch (e) {
      console.log(`Search warning (${q.slice(0, 40)}...): ${e.message}`);
    }
    await sleep(TOKEN ? 2100 : 6500);
  }

  const uniqueMap = new Map();
  for (const id of candidates) {
    const key = id.toLowerCase();
    if (!uniqueMap.has(key)) uniqueMap.set(key, id);
  }
  const candidateList = [...uniqueMap.values()];
  console.log(`Collected ${candidateList.length} unique candidates. Running 5-gate evaluation...`);

  const approved = [];
  const rejected = [];
  const seenCanonical = new Set();

  const BATCH = TOKEN ? 8 : 2;
  for (let i = 0; i < candidateList.length; i += BATCH) {
    const slice = candidateList.slice(i, i + BATCH);
    const results = await Promise.all(
      slice.map(async id => {
        try {
          return await evaluateCandidate(id);
        } catch (e) {
          return { ok: false, id, reason: `error:${e.message}` };
        }
      }),
    );
    for (const res of results) {
      const canon = res.id.toLowerCase();
      if (seenCanonical.has(canon)) continue;
      seenCanonical.add(canon);
      if (res.ok) approved.push(res);
      else rejected.push(res);
    }
    if ((i / BATCH) % 5 === 0 || i + BATCH >= candidateList.length) {
      console.log(`Progress: ${Math.min(i + BATCH, candidateList.length)}/${candidateList.length} | approved=${approved.length} rejected=${rejected.length}`);
    }
    await sleep(TOKEN ? 120 : 2000);
  }

  const selected = selectTop50(approved);
  if (selected.length !== T.target_count) {
    throw new Error(`Expected ${T.target_count} approved repositories, got ${selected.length}`);
  }

  const curatedList = selected.map(s => ({
    rank: s.entry.rank,
    full_name: s.entry.repo.full_name,
    category: s.entry.category,
    skill_score: s.entry.skill_score,
  }));

  const catalogSeed = {
    generated_at: new Date().toISOString(),
    policy_version: policy.version,
    total: selected.length,
    scoring_weights: policy.scoring_weights,
    criteria: policy.criteria,
    items: selected.map(s => s.entry),
  };

  mkdirSync(resolve(root, 'data'), { recursive: true });
  mkdirSync(resolve(root, 'docs'), { recursive: true });

  writeFileSync(resolve(root, 'data/curated.json'), JSON.stringify(curatedList, null, 2) + '\n');
  writeFileSync(resolve(root, 'data/catalog-seed.json'), JSON.stringify(catalogSeed, null, 2) + '\n');
  writeFileSync(
    resolve(root, 'docs/CATALOG_AUDIT.md'),
    buildAuditMarkdown(selected, rejected, seenCanonical.size, approved.length),
  );

  console.log(`\n=== DONE: Top ${selected.length} written (approved=${approved.length}, rejected=${rejected.length}) ===`);
  selected.slice(0, 10).forEach(s => {
    const e = s.entry;
    console.log(
      `#${String(e.rank).padStart(2, '0')} ${e.repo.full_name.padEnd(38)} Score ${e.skill_score.toFixed(1).padStart(5)} | ★${String(e.metrics.stars).padStart(7)} | ⑂${String(e.metrics.forks).padStart(6)} | C:${String(e.metrics.contributors).padStart(3)} | ${e.category}`,
    );
  });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(e => {
    console.error(e);
    process.exit(1);
  });
}
