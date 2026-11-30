// Generates data/curated.json, data/catalog-seed.json (schema v2.0.0), and docs/CATALOG_AUDIT.md
// using the 6-Gate curation & security policy in data/curation-policy.json:
//   Gate 1 — Popularity & Adoption (stars >= 100, forks >= 10)
//   Gate 2 — Open-Source License & Integrity (non-fork, non-archived, non-disabled, verified license)
//   Gate 3 — Active Maintenance & Contribution Health (pushed <= 365d, contributors >= 2)
//   Gate 4 — Skill Ecosystem Relevance (SKILL.md, skills/, plugin manifests, MCP/agent skills)
//   Gate 5 — Trust & Provenance (repo age >= 30d, owner age >= 90d, blocklist clean)
//   Gate 6 — Security & Supply-Chain Hygiene (security_score >= 55 across 7 checks)
//
// Usage: node scripts/fetch-top150.mjs [--help]
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

if (process.argv.includes('--help') || process.argv.includes('-h')) {
  console.log([
    'OpenSkill Top 150 Curator (scripts/fetch-top150.mjs)',
    '',
    'Discovers open-source AI agent skill repositories via GitHub Search + GraphQL API,',
    'runs the 6-gate curation & security audit (data/curation-policy.json), computes the',
    '5-factor composite score (Stars 25%, Forks 15%, Contributions 25%, Trust 15%, Security 20%),',
    'and outputs:',
    '  - data/curated.json',
    '  - data/catalog-seed.json (schema v2.0.0)',
    '  - docs/CATALOG_AUDIT.md',
    '',
    'Options:',
    '  --help, -h    Show this help message and exit',
    '',
    'Environment:',
    '  GITHUB_TOKEN  GitHub token (falls back to `gh auth token`)',
  ].join('\n'));
  process.exit(0);
}

const policy = JSON.parse(readFileSync(resolve(root, 'data/curation-policy.json'), 'utf8'));
const categories = JSON.parse(readFileSync(resolve(root, 'data/categories.json'), 'utf8'));
const catById = new Map(categories.map(c => [c.id, c]));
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
    // ignore
  }
  return null;
}

const TOKEN = resolveGithubToken();
if (!TOKEN) {
  console.error('Error: GITHUB_TOKEN or authenticated `gh auth token` is required for GitHub GraphQL API.');
  process.exit(1);
}

const HEADERS = {
  'User-Agent': 'openskill-curator/2.0',
  Accept: 'application/vnd.github+json',
  'X-GitHub-Api-Version': '2022-11-28',
  Authorization: `Bearer ${TOKEN}`,
};

const NOW = Date.now();
const DAY_MS = 86_400_000;
const SINCE_PUSH = new Date(NOW - T.max_inactive_push_days * DAY_MS).toISOString().slice(0, 10);
const SINCE_COMMITS = new Date(NOW - T.recent_commits_window_days * DAY_MS).toISOString();
const sleep = ms => new Promise(r => setTimeout(r, ms));
const daysSince = iso => (iso ? (NOW - Date.parse(iso)) / DAY_MS : Number.POSITIVE_INFINITY);
const clamp = (min, max, val) => Math.max(min, Math.min(max, val));

// Flagship & cross-category curated seeds (including strong Security & Audit and DevOps & Cloud coverage)
const FLAGSHIP_SEEDS = [
  // Top 50 core + official orgs
  'affaan-m/ECC', 'morluto/rea', 'Graphify-Labs/graphify', 'nextlevelbuilder/ui-ux-pro-max-skill',
  'thedotmack/claude-mem', 'nexu-io/open-design', 'heygen-com/hyperframes', 'sickn33/agentic-awesome-skills',
  'DietrichGebert/ponytail', 'addyosmani/agent-skills', 'Egonex-AI/Understand-Anything', 'github/awesome-copilot',
  'obra/superpowers', 'mvanhorn/last30days-skill', 'alibaba/open-code-review', 'tt-a1i/archify',
  'pbakaus/impeccable', 'davila7/claude-code-templates', 'anthropics/claude-plugins-official',
  'coreyhaines31/marketingskills', 'cathrynlavery/diagram-design', 'K-Dense-AI/scientific-agent-skills',
  'Leonxlnx/taste-skill', 'EveryInc/compound-engineering-plugin', 'vercel-labs/skills',
  'NVIDIA/SkillSpector', 'wshobson/agents', 'alirezarezvani/claude-skills', 'anthropics/skills',
  'AgriciDaniel/claude-seo', 'zhaoxuya520/reverse-skill', 'VoltAgent/awesome-agent-skills',
  'OthmanAdi/planning-with-files', 'virgiliojr94/book-to-skill', 'ayghri/i-have-adhd',
  'backnotprop/plannotator', 'microsoft/SkillOpt', 'blader/humanizer', 'obsidianmd/obsidian-skills',
  'VoltAgent/awesome-openclaw-skills', 'Yuan1z0825/nature-skills', 'elementalsouls/Claude-BugHunter',
  'iOfficeAI/OfficeCLI', 'shanraisshan/claude-code-best-practice', 'Nutlope/hallmark',
  'genspark-ai/genoffice', 'wanshuiyin/Auto-claude-code-research-in-sleep', 'teng-lin/notebooklm-py',
  'larksuite/cli', 'google/elephant-goldfish-model',
  // Official vendor & DevOps / Cloud skill repos
  'vercel-labs/agent-skills', 'openai/skills', 'agentskills/agentskills', 'google/skills',
  'google-labs-code/stitch-skills', 'microsoft/skills', 'cloudflare/skills', 'cloudflare/security-audit-skill',
  'supabase/agent-skills', 'expo/skills', 'remotion-dev/skills', 'huggingface/skills',
  'getsentry/skills', 'stripe/ai', 'trailofbits/skills', 'googleworkspace/cli',
  'ComposioHQ/awesome-claude-skills', 'hesreallyhim/awesome-claude-code', 'travisvn/awesome-claude-skills',
  'BehiSecc/awesome-claude-skills', 'composio-community/awesome-codex-skills',
  'addyosmani/web-quality-skills', 'emilkowalski/skills', 'heydamir/unslop', 'op7418/Humanizer-zh',
  'op7418/guizang-ppt-skill', 'JimLiu/baoyu-skills', 'phuryn/pm-skills', 'RefoundAI/lenny-skills',
  'Orchestra-Research/AI-Research-SKILLs', 'muratcankoylan/Agent-Skills-for-Context-Engineering',
  'mukul975/Anthropic-Cybersecurity-Skills', 'AgriciDaniel/claude-obsidian', 'yusufkaraaslan/Skill_Seekers',
  'Donchitos/Claude-Code-Game-Studios', 'alchaincyf/nuwa-skill', 'alchaincyf/huashu-design',
  'titanwings/distilly', 'nidhinjs/prompt-master', 'ConardLi/garden-skills', 'KKKKhazix/khazix-skills',
  'mksglu/context-mode', 'latent-spaces/brag', 'Vincentwei1021/video-shotcraft', 'lemomo-ai/lemo-opuscar',
  'nexu-io/openmotion', 'wheresryan22/anatomy', 'career-ops-hq/career-ops', 'Imbad0202/academic-research-skills',
  'OrchestratorInc/agent-orchestrator', 'JuneYaooo/rea-video',
];

const SEARCH_QUERIES = [
  `SKILL.md stars:>=200 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `SKILL.md stars:100..199 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:agent-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:claude-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:claude-code-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:codex-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:gemini-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:cursor-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:antigravity-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:mcp-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:ai-skills stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `topic:claude-code-plugin stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  // Targeted DevOps & Cloud + Security & Audit skill discovery
  `"SKILL.md" security OR audit OR cybersecurity stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"agent skills" security OR vulnerability OR appsec stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"SKILL.md" devops OR docker OR kubernetes OR terraform OR cloud stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"agent skills" cloud OR aws OR kubernetes OR devops OR deploy stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"claude skills" OR "agent skills" stars:>=300 pushed:>=${SINCE_PUSH} fork:false archived:false`,
  `"awesome-claude-skills" OR "awesome-agent-skills" stars:>=100 pushed:>=${SINCE_PUSH} fork:false archived:false`,
];

async function ghFetchResponse(url, options = {}, allowNotFound = false) {
  for (let attempt = 0; attempt < 3; attempt++) {
    let r;
    try {
      r = await fetch(url, {
        ...options,
        signal: AbortSignal.timeout(20_000),
        headers: { ...HEADERS, ...(options.headers || {}) },
      });
    } catch (e) {
      if (attempt < 2) {
        await sleep(2000);
        continue;
      }
      throw new Error(`Timeout/network error at ${url}: ${e.message}`);
    }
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
      const body = await r.text();
      if (/too large/i.test(body)) return { status: 403, tooLarge: true };
      await sleep(4000);
      continue;
    }
    if (!r.ok) throw new Error(`HTTP ${r.status} at ${url}`);
    return r;
  }
  throw new Error(`Failed after retries at ${url}`);
}

async function searchRepos(q, perPage = 50, page = 1) {
  const url = `https://api.github.com/search/repositories?q=${encodeURIComponent(q)}&sort=stars&order=desc&per_page=${perPage}&page=${page}`;
  const r = await ghFetchResponse(url);
  const data = await r.json();
  return data?.items || [];
}

function parseLastPageFromLink(linkHeader) {
  if (!linkHeader) return null;
  const match = linkHeader.match(/[?&]page=(\d+)>;\s*rel="last"/i);
  return match ? Number(match[1]) : null;
}

async function fetchContributorsCount(fullName) {
  const baseUrl = `https://api.github.com/repos/${fullName}/contributors?anon=true&per_page=1`;
  const r = await ghFetchResponse(baseUrl, {}, true);
  if (!r) return 0;
  if (r.tooLarge) {
    const r100 = await ghFetchResponse(`https://api.github.com/repos/${fullName}/contributors?per_page=100`, {}, true);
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

const REPO_FRAGMENT = `
fragment RepoFields on Repository {
  nameWithOwner
  name
  description
  url
  homepageUrl
  isFork
  isArchived
  isDisabled
  stargazerCount
  forkCount
  pushedAt
  createdAt
  isSecurityPolicyEnabled
  securityPolicyUrl
  primaryLanguage { name }
  licenseInfo { spdxId name }
  defaultBranchRef { name }
  issues(states: OPEN) { totalCount }
  releases(first: 1) { totalCount }
  tags: refs(refPrefix: "refs/tags/", first: 1) { totalCount }
  repositoryTopics(first: 12) { nodes { topic { name } } }
  owner {
    __typename
    login
    avatarUrl
    ... on User { createdAt }
    ... on Organization { createdAt }
  }
  rootTree: object(expression: "HEAD:") {
    ... on Tree { entries { name type } }
  }
}
`;

async function fetchRepoBatchGraphQL(fullNames) {
  const validPairs = fullNames
    .map(fn => fn.split('/'))
    .filter(parts => parts.length === 2 && /^[A-Za-z0-9_.-]+$/.test(parts[0]) && /^[A-Za-z0-9_.-]+$/.test(parts[1]));

  const aliases = validPairs
    .map(([owner, name], idx) => `r${idx}: repository(owner: ${JSON.stringify(owner)}, name: ${JSON.stringify(name)}) { ...RepoFields }`)
    .join('\n');

  const query = `query {\n${aliases}\n}\n${REPO_FRAGMENT}`;
  const r = await ghFetchResponse('https://api.github.com/graphql', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ query }),
  });
  const json = await r.json();
  const data = json.data || {};
  return validPairs.map(([owner, name], idx) => ({
    requested: `${owner}/${name}`,
    repo: data[`r${idx}`] || null,
  }));
}

function matchesBlocked(repo, override) {
  const fullName = repo.nameWithOwner.toLowerCase();
  const desc = (repo.description || '').toLowerCase();
  const topics = (repo.repositoryTopics?.nodes || []).map(n => n.topic.name.toLowerCase());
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

function analyzeStructure(repo) {
  const rootEntries = repo.rootTree?.entries || [];
  const rootNames = rootEntries.map(e => e.name);
  const rootLower = new Set(rootNames.map(n => n.toLowerCase()));

  const hasSkillMdRoot = rootLower.has('skill.md');
  const hasSkillsDir =
    rootLower.has('skills') ||
    rootLower.has('.claude') ||
    rootLower.has('.agents') ||
    rootLower.has('plugins');
  const hasPluginManifest =
    rootLower.has('.claude-plugin') ||
    rootLower.has('skills.json') ||
    rootLower.has('skills-lock.json') ||
    rootLower.has('skill.json');

  const hasSkillMd = hasSkillMdRoot || rootLower.has('skills') || hasPluginManifest;
  const hasSecurityPolicy =
    Boolean(repo.isSecurityPolicyEnabled) ||
    Boolean(repo.securityPolicyUrl) ||
    rootLower.has('security.md');

  const dangerousExts = policy.dangerous_root_extensions || [];
  const rootBinaries = rootEntries.filter(
    e => e.type === 'blob' && dangerousExts.some(ext => e.name.toLowerCase().endsWith(ext)),
  );
  const noRootBinaries = rootBinaries.length === 0;

  const inspectableMarkers = [
    'readme.md', 'readme', 'skill.md', 'skills', 'src', 'package.json',
    'cargo.toml', 'pyproject.toml', 'claude.md', 'agents.md', '.claude-plugin', 'plugins',
  ];
  const inspectableSource =
    rootEntries.length > 0 &&
    (inspectableMarkers.some(m => rootLower.has(m)) || rootNames.some(n => /\.(md|ts|js|mjs|py|rs|go|json|ya?ml)$/i.test(n)));

  const hasReadme = rootNames.some(n => /^readme(\.|$)/i.test(n));
  const hasLicenseFile = rootNames.some(n => /^licen[sc]e(\.|$)/i.test(n));

  return {
    hasSkillMd,
    hasSkillMdRoot,
    hasSkillsDir,
    hasPluginManifest,
    hasSecurityPolicy,
    noRootBinaries,
    rootBinaries: rootBinaries.map(b => b.name),
    inspectableSource,
    hasReadme,
    hasLicenseFile,
    detectedSubdirs: hasSkillsDir ? 3 : 0,
  };
}

function isSkillRelevant(repo, struct, override) {
  if (override?.is_canonical_skill_repo) return true;
  if (struct.hasSkillMdRoot || struct.hasPluginManifest) return true;

  const topics = (repo.repositoryTopics?.nodes || []).map(n => n.topic.name.toLowerCase());
  const meta = `${repo.nameWithOwner} ${repo.description || ''} ${topics.join(' ')}`.toLowerCase();
  const hasSkillSignal =
    /\b(skill|skills|skill\.md|claude-code|claude-skills|agent-skills|codex-skills|gemini-skills|cursor-skills|antigravity|mcp|prompt|subagent|sub-agent|workflow|rules)\b/.test(meta);

  if (struct.hasSkillsDir && hasSkillSignal) return true;
  if (/\b(awesome-claude|awesome-agent|awesome-codex|awesome-copilot|agent-skills|claude-skills|codex-skills|cursor-rules|claude-code-plugin)\b/.test(meta)) {
    return true;
  }
  return false;
}

function inferCategoryId(repo, override) {
  if (override?.category && catById.has(override.category)) return override.category;

  const topics = (repo.repositoryTopics?.nodes || []).map(n => n.topic.name.toLowerCase());
  const haystack = `${repo.nameWithOwner} ${topics.join(' ')} ${repo.description || ''}`.toLowerCase();

  const rules = {
    'security-audit': [
      ['security-audit', 12], ['cybersecurity', 12], ['skillspector', 12], ['bughunter', 12],
      ['trailofbits', 12], ['reverse-skill', 11], ['red-team', 10], ['bug bounty', 10],
      ['vulnerability', 9], ['appsec', 9], ['penetration testing', 9], ['pentest', 9],
      ['devsecops', 9], ['owasp', 9], ['threat-model', 9], ['security', 6], ['audit', 5],
    ],
    'devops-cloud': [
      ['cloudflare/skills', 14], ['supabase/agent-skills', 14], ['google/skills', 14],
      ['microsoft/skills', 14], ['getsentry/skills', 14], ['stripe/ai', 14],
      ['kubernetes', 9], ['k8s', 9], ['terraform', 9], ['devops', 9], ['docker', 8],
      ['aws', 8], ['gcp', 8], ['azure', 8], ['cloudflare', 8], ['supabase', 8],
      ['ci/cd', 8], ['github-actions', 8], ['helm', 8], ['infrastructure', 7], ['deploy', 6], ['cloud', 5],
    ],
    'design-frontend': [
      ['ui-ux', 12], ['taste-skill', 12], ['impeccable', 12], ['emilkowalski', 12],
      ['unslop', 12], ['hallmark', 12], ['open-design', 12], ['stitch-skills', 12],
      ['web-quality', 10], ['remotion', 10], ['hyperframes', 10], ['openmotion', 10],
      ['video-shotcraft', 10], ['diagram-design', 10], ['archify', 9], ['anatomy', 9],
      ['huashu-design', 10], ['expo/skills', 12], ['vercel-labs/agent-skills', 12],
      ['design', 5], ['animation', 6], ['frontend', 6], ['react', 5], ['anti-slop', 9], ['css', 5],
    ],
    'data-ai': [
      ['scientific-agent-skills', 12], ['ai-research-skills', 12], ['context-engineering', 12],
      ['academic-research', 12], ['nature-skills', 12], ['auto-claude-code-research', 12],
      ['huggingface/skills', 12], ['notebooklm', 10], ['bioinformatics', 9], ['chemoinformatics', 9],
      ['ai-scientist', 9], ['data-science', 8], ['machine learning', 7], ['research', 5], ['rag', 5],
    ],
    'docs-content': [
      ['obsidian-skills', 12], ['claude-obsidian', 12], ['humanizer', 12], ['guizang-ppt', 12],
      ['officecli', 12], ['book-to-skill', 12], ['baoyu-skills', 12], ['brag', 9],
      ['genoffice', 10], ['slide decks', 8], ['markdown', 5], ['note-taking', 6], ['second brain', 6],
      ['writing', 5], ['pdf', 5], ['documentation', 5], ['docx', 6], ['pptx', 6],
    ],
    'productivity-browser': [
      ['marketingskills', 12], ['claude-seo', 12], ['pm-skills', 12], ['lenny-skills', 12],
      ['career-ops', 12], ['last30days', 12], ['googleworkspace/cli', 12], ['larksuite/cli', 12],
      ['i-have-adhd', 12], ['seo', 8], ['marketing', 8], ['product management', 8],
      ['playwright', 8], ['browser', 7], ['scraping', 6], ['productivity', 5],
    ],
    'coding-dev': [
      ['superpowers', 10], ['affaan-m/ecc', 12], ['open-code-review', 12], ['understand-anything', 12],
      ['graphify', 10], ['plannotator', 12], ['skill_seekers', 10], ['ponytail', 10],
      ['awesome-copilot', 12], ['claude-code-best-practice', 10], ['claude-code-game-studios', 10],
      ['morluto/rea', 12], ['reverse engineer', 8], ['code-review', 7], ['debugging', 6],
      ['tdd', 6], ['software development', 6], ['coding', 4], ['testing', 5],
    ],
    'agents-orchestration': [
      ['anthropics/skills', 12], ['vercel-labs/skills', 12], ['openai/skills', 12],
      ['agentskills/agentskills', 12], ['awesome-claude-skills', 12], ['awesome-agent-skills', 12],
      ['awesome-openclaw-skills', 12], ['awesome-claude-code', 12], ['awesome-codex-skills', 12],
      ['agentic-awesome-skills', 12], ['claude-plugins-official', 12], ['wshobson/agents', 12],
      ['claude-code-templates', 12], ['alirezarezvani/claude-skills', 12], ['compound-engineering', 12],
      ['claude-mem', 10], ['planning-with-files', 10], ['skillopt', 10], ['nuwa-skill', 10],
      ['distilly', 10], ['prompt-master', 10], ['context-mode', 10], ['agent-orchestrator', 10],
      ['orchestration', 6], ['marketplace', 6], ['multi-agent', 6], ['agent-skills', 3],
    ],
  };

  let bestId = 'agents-orchestration';
  let bestScore = -1;
  for (const [catId, patterns] of Object.entries(rules)) {
    let score = 0;
    for (const [term, pts] of patterns) {
      if (haystack.includes(term)) score += pts;
    }
    if (score > bestScore) {
      bestScore = score;
      bestId = catId;
    }
  }
  return bestId;
}

function evaluateSecurity(repo, struct, pushAgeDays, ownerAgeDays) {
  const spdx = repo.licenseInfo?.spdxId || '';
  const osiLicense = (policy.osi_licenses || []).includes(spdx);
  const openLicense = (policy.allowed_licenses || []).includes(spdx);
  const hasSecurityPolicy = struct.hasSecurityPolicy;
  const noRootBinaries = struct.noRootBinaries;
  const inspectableSource = struct.inspectableSource;
  const activeMaintenance = pushAgeDays <= T.active_maintenance_days;
  const hasReleasesOrTags =
    (repo.releases?.totalCount || 0) > 0 || (repo.tags?.totalCount || 0) > 0;
  const establishedOwner =
    repo.owner?.__typename === 'Organization' || ownerAgeDays >= 180;

  let score = 0;
  score += osiLicense ? 25 : openLicense ? 15 : struct.hasLicenseFile ? 10 : 0;
  score += hasSecurityPolicy ? 20 : 0;
  score += noRootBinaries ? 15 : 0;
  score += inspectableSource ? 10 : 0;
  score += activeMaintenance ? 10 : pushAgeDays <= T.max_inactive_push_days ? 5 : 0;
  score += hasReleasesOrTags ? 10 : 0;
  score += establishedOwner ? 10 : 0;
  score = clamp(0, 100, score);

  const tier =
    score >= policy.security_tiers.VERIFIED
      ? 'VERIFIED'
      : score >= policy.security_tiers.AUDITED
        ? 'AUDITED'
        : 'STANDARD';

  const notes = [];
  if (osiLicense) notes.push(`OSI-approved ${spdx} license verified`);
  else if (openLicense) notes.push(`Open ${spdx} license verified`);
  else notes.push('Non-standard or sub-package license (review per-skill LICENSE)');

  if (hasSecurityPolicy) notes.push('SECURITY.md vulnerability disclosure policy enabled');
  else notes.push('No SECURITY.md policy detected');

  if (noRootBinaries) notes.push('No compiled executables detected in repository root');
  else notes.push(`Root binary files detected: ${struct.rootBinaries.join(', ')}`);

  if (inspectableSource) notes.push('Human-inspectable source and Markdown instructions');
  if (activeMaintenance) notes.push(`Actively maintained (pushed ${Math.max(0, Math.round(pushAgeDays))}d ago)`);
  if (hasReleasesOrTags) notes.push('Tagged releases or versioned Git tags published');
  if (establishedOwner) {
    notes.push(
      repo.owner?.__typename === 'Organization'
        ? `Verified GitHub Organization (${repo.owner.login})`
        : 'Established maintainer account (>= 180 days)',
    );
  }

  return {
    security_score: score,
    security_tier: tier,
    security_checks: {
      osi_license: osiLicense,
      has_security_policy: hasSecurityPolicy,
      no_root_binaries: noRootBinaries,
      inspectable_source: inspectableSource,
      active_maintenance: activeMaintenance,
      has_releases_or_tags: hasReleasesOrTags,
      established_owner: establishedOwner,
    },
    security_notes: notes,
  };
}

function computeScores(repo, struct, securityScore, contributorsCount, repoAgeDays, pushAgeDays) {
  const stars = repo.stargazerCount || 0;
  const forks = repo.forkCount || 0;
  const openIssues = repo.issues?.totalCount || 0;
  const releaseTagCount = (repo.releases?.totalCount || 0) + (repo.tags?.totalCount || 0);

  const starsScore = clamp(0, 100, Math.round(((Math.log10(Math.max(stars, 1)) - 2.0) / 3.5) * 100));
  const forksScore = clamp(0, 100, Math.round(((Math.log10(Math.max(forks, 1)) - 1.0) / 3.6) * 100));

  const contribPts = clamp(0, 55, Math.round((Math.log10(Math.max(contributorsCount, 1)) / 2.6) * 55));
  const pushPts = pushAgeDays <= 7 ? 25 : pushAgeDays <= 30 ? 20 : pushAgeDays <= 90 ? 14 : pushAgeDays <= 180 ? 8 : 3;
  const cadencePts = releaseTagCount >= 10 ? 10 : releaseTagCount >= 3 ? 7 : releaseTagCount >= 1 ? 4 : 0;
  const issuesPts = openIssues >= 25 ? 10 : openIssues >= 10 ? 7 : openIssues >= 3 ? 4 : openIssues >= 1 ? 2 : 0;
  const contributionsScore = clamp(0, 100, contribPts + pushPts + cadencePts + issuesPts);

  const spdx = repo.licenseInfo?.spdxId || '';
  const licensePts = (policy.osi_licenses || []).includes(spdx)
    ? 15
    : (policy.allowed_licenses || []).includes(spdx)
      ? 10
      : struct.hasLicenseFile
        ? 6
        : 0;
  let structPts = 0;
  if (struct.hasSkillMdRoot) structPts += 20;
  else if (struct.hasSkillsDir) structPts += 16;
  if (struct.hasPluginManifest) structPts += 10;
  if (struct.detectedSubdirs >= 3) structPts += 5;
  structPts = Math.min(35, structPts);

  const maturityPts = (!repo.isFork && !repo.isArchived ? 10 : 0) +
    (repoAgeDays >= 365 ? 15 : repoAgeDays >= 180 ? 11 : repoAgeDays >= 90 ? 7 : 4);

  const topicsCount = (repo.repositoryTopics?.nodes || []).length;
  const govPts =
    (repo.owner?.__typename === 'Organization' ? 10 : 0) +
    (repo.description ? 5 : 0) +
    (topicsCount >= 2 ? 5 : 0) +
    (repo.homepageUrl || struct.hasReadme ? 5 : 0);

  const trustScore = clamp(0, 100, licensePts + structPts + maturityPts + govPts);

  const compositeScore = Number(
    (
      W.stars * starsScore +
      W.forks * forksScore +
      W.contributions * contributionsScore +
      W.trust * trustScore +
      W.security * securityScore
    ).toFixed(1),
  );

  return {
    composite_score: compositeScore,
    score_breakdown: {
      stars: starsScore,
      forks: forksScore,
      contributions: contributionsScore,
      trust: trustScore,
      security: securityScore,
    },
  };
}

function selectTop150(approved) {
  const byScoreDesc = (a, b) =>
    b.composite_score - a.composite_score ||
    b.stars - a.stars ||
    b.forks - a.forks;

  const sorted = [...approved].sort(byScoreDesc);
  const selected = [];
  const selectedIds = new Set();
  const catCounts = new Map();

  // Pass 1: ensure strong representation across all 8 categories (up to min_per_category each)
  for (const cat of categories) {
    const inCat = sorted.filter(s => s.category === cat.id).slice(0, T.min_per_category || 8);
    for (const item of inCat) {
      const key = item.id.toLowerCase();
      if (selectedIds.has(key) || selected.length >= T.target_count) continue;
      selected.push(item);
      selectedIds.add(key);
      catCounts.set(item.category, (catCounts.get(item.category) || 0) + 1);
    }
  }

  // Pass 2: fill remaining slots by highest composite score respecting max_per_category
  const overflow = [];
  for (const item of sorted) {
    const key = item.id.toLowerCase();
    if (selectedIds.has(key)) continue;
    const count = catCounts.get(item.category) || 0;
    if (count < T.max_per_category && selected.length < T.target_count) {
      selected.push(item);
      selectedIds.add(key);
      catCounts.set(item.category, count + 1);
    } else {
      overflow.push(item);
    }
  }

  // Pass 3: overflow fallback if needed
  while (selected.length < T.target_count && overflow.length > 0) {
    const next = overflow.shift();
    const key = next.id.toLowerCase();
    if (!selectedIds.has(key)) {
      selected.push(next);
      selectedIds.add(key);
    }
  }

  selected.sort(byScoreDesc);
  selected.forEach((item, idx) => {
    item.rank = idx + 1;
  });
  return selected;
}

function buildAuditMarkdown(skills, rejected, totalEvaluated, approvedTotal, securitySummary) {
  const catSummary = new Map();
  for (const s of skills) {
    catSummary.set(s.category_label, (catSummary.get(s.category_label) || 0) + 1);
  }
  const rejectSummary = new Map();
  for (const r of rejected) {
    const bucket = r.reason.split(':')[0];
    rejectSummary.set(bucket, (rejectSummary.get(bucket) || 0) + 1);
  }

  const lines = [
    `# Catalog Audit Report — OpenSkill Top ${T.target_count} AI Agent Skill Repositories`,
    '',
    `- **Schema Version:** \`${policy.schema_version}\``,
    `- **Generated at:** ${new Date().toISOString()}`,
    `- **Policy:** \`data/curation-policy.json\` (v${policy.version}, 6 Curation & Security Gates)`,
    `- **5-Factor Weights:** Stars ${Math.round(W.stars * 100)}% | Forks ${Math.round(W.forks * 100)}% | Contributions ${Math.round(W.contributions * 100)}% | Trust ${Math.round(W.trust * 100)}% | Security ${Math.round(W.security * 100)}%`,
    `- **Candidates evaluated:** ${totalEvaluated}`,
    `- **Passed all 6 gates:** ${approvedTotal} (selected Top **${skills.length}**)`,
    `- **Rejected by gates:** ${rejected.length}`,
    '',
    '## Security & Supply-Chain Summary (Gate 6)',
    '',
    `| Metric | Value |`,
    `| :--- | ---: |`,
    `| VERIFIED Tier (\`>= 85\`) | ${securitySummary.verified_count} |`,
    `| AUDITED Tier (\`70 - 84\`) | ${securitySummary.audited_count} |`,
    `| STANDARD Tier (\`55 - 69\`) | ${securitySummary.standard_count} |`,
    `| Average Security Score | **${securitySummary.avg_security_score}** / 100 |`,
    `| OSI-Licensed Repositories | ${securitySummary.osi_licensed_count} / ${skills.length} |`,
    `| With \`SECURITY.md\` Policy | ${securitySummary.security_policy_count} / ${skills.length} |`,
    '',
    '## Category Distribution',
    '',
    '| Category | Count |',
    '| :--- | ---: |',
    ...[...catSummary.entries()].sort((a, b) => b[1] - a[1]).map(([c, n]) => `| ${c} | ${n} |`),
    '',
    '## Rejection Summary (6-Gate Barriers)',
    '',
    '| Gate / Reason | Rejected |',
    '| :--- | ---: |',
    ...[...rejectSummary.entries()].sort((a, b) => b[1] - a[1]).map(([m, n]) => `| \`${m}\` | ${n} |`),
    '',
    `## Top ${T.target_count} Selected Skill Repositories`,
    '',
    '| Rank | Repository | Category | Score | Security | Tier | Stars | Forks | Contribs | License |',
    '| ---: | :--- | :--- | ---: | ---: | :---: | ---: | ---: | ---: | :--- |',
  ];

  for (const s of skills) {
    lines.push(
      `| #${s.rank} | [${s.repo}](${s.url}) | ${s.category_label} | **${s.composite_score.toFixed(1)}** | ${s.security_score} | \`${s.security_tier}\` | ${s.stars.toLocaleString('en-US')} | ${s.forks.toLocaleString('en-US')} | ${s.contributors_count.toLocaleString('en-US')} | \`${s.license}\` |`,
    );
  }

  return lines.join('\n') + '\n';
}

async function main() {
  console.log(`Starting OpenSkill Top ${T.target_count} curation (GraphQL + 6-Gate Security Audit)...`);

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
    await sleep(2100);
  }

  const uniqueMap = new Map();
  for (const id of candidates) {
    const key = id.toLowerCase();
    if (!uniqueMap.has(key)) uniqueMap.set(key, id);
  }
  const candidateList = [...uniqueMap.values()];
  console.log(`Collected ${candidateList.length} unique candidates. Fetching GraphQL metadata in parallel batches of 12...`);

  const batches = [];
  for (let i = 0; i < candidateList.length; i += 12) {
    batches.push(candidateList.slice(i, i + 12));
  }

  const graphqlResults = [];
  const GQL_CONCURRENCY = 4;
  for (let i = 0; i < batches.length; i += GQL_CONCURRENCY) {
    const chunk = batches.slice(i, i + GQL_CONCURRENCY);
    const chunkRes = await Promise.all(
      chunk.map(async batch => {
        try {
          return await fetchRepoBatchGraphQL(batch);
        } catch (e) {
          console.log(`GraphQL batch warning: ${e.message}`);
          const fallback = [];
          for (let j = 0; j < batch.length; j += 4) {
            try {
              fallback.push(...(await fetchRepoBatchGraphQL(batch.slice(j, j + 4))));
            } catch {
              // skip failed sub-batch
            }
          }
          return fallback;
        }
      }),
    );
    for (const r of chunkRes) graphqlResults.push(...r);
    console.log(`GraphQL progress: ${Math.min((i + GQL_CONCURRENCY) * 12, candidateList.length)}/${candidateList.length}`);
    await sleep(100);
  }

  const seenCanonical = new Set();
  const rejected = [];
  const preApproved = [];

  for (const { requested, repo } of graphqlResults) {
    if (!repo) {
      if (!seenCanonical.has(requested.toLowerCase())) {
        seenCanonical.add(requested.toLowerCase());
        rejected.push({ id: requested, reason: 'not_found' });
      }
      continue;
    }

    const canon = repo.nameWithOwner.toLowerCase();
    if (seenCanonical.has(canon)) continue;
    seenCanonical.add(canon);

    const override = (policy.manual_allowlist_overrides || []).find(
      o => o.id?.toLowerCase() === canon,
    );

    // Gate 2 (basic flags)
    if (repo.isFork || repo.isArchived || repo.isDisabled) {
      rejected.push({ id: repo.nameWithOwner, reason: 'fork_archived_or_disabled' });
      continue;
    }
    // Gate 1 (popularity)
    if ((repo.stargazerCount || 0) < T.min_stars) {
      rejected.push({ id: repo.nameWithOwner, reason: `low_stars:${repo.stargazerCount || 0}` });
      continue;
    }
    if ((repo.forkCount || 0) < T.min_forks) {
      rejected.push({ id: repo.nameWithOwner, reason: `low_forks:${repo.forkCount || 0}` });
      continue;
    }
    // Gate 3 (push recency)
    const pushAgeDays = daysSince(repo.pushedAt);
    if (pushAgeDays > T.max_inactive_push_days) {
      rejected.push({ id: repo.nameWithOwner, reason: `stale_push:${Math.round(pushAgeDays)}d` });
      continue;
    }
    // Gate 5 (blocklist & repo/owner maturity)
    const blockReason = matchesBlocked(repo, override);
    if (blockReason) {
      rejected.push({ id: repo.nameWithOwner, reason: blockReason });
      continue;
    }
    const repoAgeDays = daysSince(repo.createdAt);
    if (repoAgeDays < T.min_repo_age_days) {
      rejected.push({ id: repo.nameWithOwner, reason: `too_young:${Math.round(repoAgeDays)}d` });
      continue;
    }
    const ownerAgeDays = repo.owner?.createdAt ? daysSince(repo.owner.createdAt) : 365;
    if (ownerAgeDays < T.min_owner_age_days) {
      rejected.push({ id: repo.nameWithOwner, reason: `young_owner:${Math.round(ownerAgeDays)}d` });
      continue;
    }
    // Gate 2 (license)
    const spdx = repo.licenseInfo?.spdxId || '';
    const hasAllowedLicense = (policy.allowed_licenses || []).includes(spdx);
    if (!hasAllowedLicense && !override?.allow_missing_license) {
      rejected.push({ id: repo.nameWithOwner, reason: `untrusted_license:${spdx || 'NONE'}` });
      continue;
    }
    // Gate 4 (skill relevance)
    const struct = analyzeStructure(repo);
    if (!isSkillRelevant(repo, struct, override)) {
      rejected.push({ id: repo.nameWithOwner, reason: 'not_skill_ecosystem' });
      continue;
    }
    // Gate 6 (security & supply-chain hygiene)
    const security = evaluateSecurity(repo, struct, pushAgeDays, ownerAgeDays);
    if (security.security_score < T.min_security_score) {
      rejected.push({ id: repo.nameWithOwner, reason: `low_security_score:${security.security_score}` });
      continue;
    }

    preApproved.push({ repo, override, struct, security, repoAgeDays, pushAgeDays });
  }

  console.log(`Pre-approved ${preApproved.length} candidates after GraphQL Gates 1,2,4,5,6. Fetching contributors count...`);

  const approved = [];
  const BATCH = 12;
  for (let i = 0; i < preApproved.length; i += BATCH) {
    const slice = preApproved.slice(i, i + BATCH);
    const results = await Promise.all(
      slice.map(async item => {
        try {
          const contributorsCount = await fetchContributorsCount(item.repo.nameWithOwner);
          return { ...item, contributorsCount };
        } catch {
          return { ...item, contributorsCount: 0 };
        }
      }),
    );

    for (const item of results) {
      const { repo, override, struct, security, repoAgeDays, pushAgeDays, contributorsCount } = item;
      if (contributorsCount < T.min_contributors) {
        rejected.push({ id: repo.nameWithOwner, reason: `low_contributors:${contributorsCount}` });
        continue;
      }

      const { composite_score, score_breakdown } = computeScores(
        repo,
        struct,
        security.security_score,
        contributorsCount,
        repoAgeDays,
        pushAgeDays,
      );

      const categoryId = inferCategoryId(repo, override);
      const categoryLabel = catById.get(categoryId)?.name || 'Agents & Orchestration';
      const defaultBranch = repo.defaultBranchRef?.name || 'main';
      const spdx = repo.licenseInfo?.spdxId || 'NONE';
      const installCli =
        repo.nameWithOwner.toLowerCase() === 'vercel-labs/skills'
          ? 'npm install -g skills'
          : `npx skills add ${repo.nameWithOwner}`;

      approved.push({
        rank: 0,
        id: repo.nameWithOwner,
        repo: repo.nameWithOwner,
        name: repo.name || '',
        owner: repo.owner?.login || '',
        owner_type: repo.owner?.__typename || 'User',
        avatar_url: repo.owner?.avatarUrl || '',
        description: repo.description || '',
        url: repo.url || `https://github.com/${repo.nameWithOwner}`,
        homepage: repo.homepageUrl || '',
        category: categoryId,
        category_label: categoryLabel,
        language: repo.primaryLanguage?.name || '',
        license: spdx,
        topics: (repo.repositoryTopics?.nodes || []).map(n => n.topic.name).slice(0, 12),
        default_branch: defaultBranch,
        stars: repo.stargazerCount || 0,
        forks: repo.forkCount || 0,
        open_issues: repo.issues?.totalCount || 0,
        contributors_count: contributorsCount,
        pushed_at: repo.pushedAt || '',
        created_at: repo.createdAt || '',
        days_since_push: Math.max(0, Math.round(pushAgeDays)),
        install_cli: installCli,
        clone_cmd: `git clone https://github.com/${repo.nameWithOwner}.git`,
        composite_score,
        score_breakdown,
        security_score: security.security_score,
        security_tier: security.security_tier,
        security_checks: security.security_checks,
        security_notes: security.security_notes,
        has_skill_md: struct.hasSkillMd,
      });
    }
    await sleep(100);
  }

  const selected = selectTop150(approved);
  if (selected.length !== T.target_count) {
    throw new Error(`Expected ${T.target_count} approved repositories, got ${selected.length}`);
  }

  const verifiedCount = selected.filter(s => s.security_tier === 'VERIFIED').length;
  const auditedCount = selected.filter(s => s.security_tier === 'AUDITED').length;
  const standardCount = selected.filter(s => s.security_tier === 'STANDARD').length;
  const avgSecurityScore = Number(
    (selected.reduce((acc, s) => acc + s.security_score, 0) / selected.length).toFixed(1),
  );
  const osiLicensedCount = selected.filter(s => s.security_checks.osi_license).length;
  const securityPolicyCount = selected.filter(s => s.security_checks.has_security_policy).length;

  const securitySummary = {
    verified_count: verifiedCount,
    audited_count: auditedCount,
    standard_count: standardCount,
    avg_security_score: avgSecurityScore,
    osi_licensed_count: osiLicensedCount,
    security_policy_count: securityPolicyCount,
  };

  const curatedList = selected.map(s => ({
    rank: s.rank,
    full_name: s.repo,
    category: s.category,
    category_label: s.category_label,
    composite_score: s.composite_score,
    security_score: s.security_score,
    security_tier: s.security_tier,
  }));

  const catalogSeed = {
    schema_version: policy.schema_version || '2.0.0',
    generated_at: new Date().toISOString(),
    target_count: T.target_count,
    total_candidates_evaluated: seenCanonical.size,
    total_passed_gates: approved.length,
    total_rejected: rejected.length,
    weights: W,
    security_summary: securitySummary,
    skills: selected,
  };

  mkdirSync(resolve(root, 'data'), { recursive: true });
  mkdirSync(resolve(root, 'docs'), { recursive: true });

  writeFileSync(resolve(root, 'data/curated.json'), JSON.stringify(curatedList, null, 2) + '\n');
  writeFileSync(resolve(root, 'data/catalog-seed.json'), JSON.stringify(catalogSeed, null, 2) + '\n');
  writeFileSync(
    resolve(root, 'docs/CATALOG_AUDIT.md'),
    buildAuditMarkdown(selected, rejected, seenCanonical.size, approved.length, securitySummary),
  );

  console.log(`\n=== DONE: Top ${selected.length} written (evaluated=${seenCanonical.size}, approved=${approved.length}, rejected=${rejected.length}) ===`);
  console.log(`Security summary: VERIFIED=${verifiedCount}, AUDITED=${auditedCount}, STANDARD=${standardCount}, avg=${avgSecurityScore}`);
  selected.slice(0, 10).forEach(s => {
    console.log(
      `#${String(s.rank).padStart(3, '0')} ${s.repo.padEnd(38)} Comp:${s.composite_score.toFixed(1).padStart(5)} | Sec:${String(s.security_score).padStart(3)}(${s.security_tier.padEnd(8)}) | ★${String(s.stars).padStart(7)} | ${s.category_label}`,
    );
  });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(e => {
    console.error(e);
    process.exit(1);
  });
}
