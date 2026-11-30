const STACK_STORAGE_KEY = 'openskill_my_stack_v1';

function loadSavedStack() {
    try {
        const raw = localStorage.getItem(STACK_STORAGE_KEY);
        if (!raw) return { ids: [], snapshots: {} };
        const parsed = JSON.parse(raw);
        const ids = Array.isArray(parsed?.ids) ? parsed.ids.filter(Boolean) : [];
        const snapshots = parsed?.snapshots && typeof parsed.snapshots === 'object' ? parsed.snapshots : {};
        return { ids, snapshots };
    } catch {
        return { ids: [], snapshots: {} };
    }
}

function persistStack(idsSet, snapshotsMap) {
    try {
        const ids = [...idsSet];
        const snapshots = {};
        for (const id of ids) {
            if (snapshotsMap.has(id)) {
                snapshots[id] = snapshotsMap.get(id);
            }
        }
        localStorage.setItem(STACK_STORAGE_KEY, JSON.stringify({ ids, snapshots }));
    } catch {
        /* ignore storage quota errors */
    }
}

const savedStack = loadSavedStack();

export const state = {
    catalogSkills: [],
    skills: [],
    categories: [],
    scoringWeights: { stars: 0.3, forks: 0.2, contributions: 0.3, trust: 0.2 },
    criteria: { gates: [], subscores: {} },
    generatedAt: '',
    activeTab: 'catalog', // 'catalog' | 'stack'
    currentCategory: 'all',
    currentSort: 'rank',
    currentSearch: '',
    viewMode: 'grid',
    isLiveSearch: false,
    stackIds: new Set(savedStack.ids),
    stackMap: new Map(Object.entries(savedStack.snapshots)),
};

export function syncStackWithCatalog(catalogSkills) {
    let changed = false;
    for (const skill of catalogSkills) {
        if (state.stackIds.has(skill.id)) {
            state.stackMap.set(skill.id, skill);
            changed = true;
        }
    }
    if (changed) {
        persistStack(state.stackIds, state.stackMap);
    }
}

export function findSkill(skillId) {
    return state.skills.find(s => s.id === skillId)
        || state.catalogSkills.find(s => s.id === skillId)
        || state.stackMap.get(skillId)
        || null;
}

export function isInStack(skillId) {
    return state.stackIds.has(skillId);
}

export function toggleStack(skill) {
    if (!skill || !skill.id) return false;
    if (state.stackIds.has(skill.id)) {
        state.stackIds.delete(skill.id);
        state.stackMap.delete(skill.id);
        persistStack(state.stackIds, state.stackMap);
        return false;
    }
    state.stackIds.add(skill.id);
    state.stackMap.set(skill.id, skill);
    persistStack(state.stackIds, state.stackMap);
    return true;
}

export function removeFromStack(skillId) {
    state.stackIds.delete(skillId);
    state.stackMap.delete(skillId);
    persistStack(state.stackIds, state.stackMap);
}

export function clearStack() {
    state.stackIds.clear();
    state.stackMap.clear();
    persistStack(state.stackIds, state.stackMap);
}

export function getStackSkills() {
    const out = [];
    for (const id of state.stackIds) {
        const found = findSkill(id);
        if (found) out.push(found);
    }
    return out;
}

export function restoreCatalogView() {
    state.skills = [...state.catalogSkills];
    state.isLiveSearch = false;
}

export function getCategoryCounts() {
    const source = state.activeTab === 'stack' ? getStackSkills() : state.skills;
    const counts = new Map();
    for (const s of source) {
        const cat = s.category || 'Coding & Dev';
        counts.set(cat, (counts.get(cat) || 0) + 1);
    }
    return { total: source.length, counts };
}

export function getFilteredSkills() {
    let list = state.activeTab === 'stack'
        ? getStackSkills()
        : [...state.skills];

    if (state.currentCategory && state.currentCategory !== 'all') {
        const target = state.currentCategory.toLowerCase();
        list = list.filter(s => (s.category || '').toLowerCase() === target);
    }

    if (state.currentSearch) {
        const q = state.currentSearch.toLowerCase();
        list = list.filter(s =>
            s.name.toLowerCase().includes(q) ||
            s.full_name.toLowerCase().includes(q) ||
            s.author.toLowerCase().includes(q) ||
            (s.description || '').toLowerCase().includes(q) ||
            (s.category || '').toLowerCase().includes(q) ||
            (s.topics || []).some(t => t.toLowerCase().includes(q)) ||
            (s.supported_agents || []).some(a => a.toLowerCase().includes(q)),
        );
    }

    list.sort((a, b) => {
        switch (state.currentSort) {
            case 'rank': {
                const ar = a.rank ?? 9999;
                const br = b.rank ?? 9999;
                if (ar !== br) return ar - br;
                return (b.skill_score || 0) - (a.skill_score || 0) || (b.stars || 0) - (a.stars || 0);
            }
            case 'stars':
                return (b.stars || 0) - (a.stars || 0);
            case 'forks':
                return (b.forks || 0) - (a.forks || 0);
            case 'contributions':
                return (b.contributors || 0) - (a.contributors || 0) || (b.commits_recent || 0) - (a.commits_recent || 0);
            case 'trust':
                return (b.trust_score || 0) - (a.trust_score || 0) || (b.skill_score || 0) - (a.skill_score || 0);
            case 'recent':
                return (b.pushed_at || '').localeCompare(a.pushed_at || '');
            case 'name_asc':
                return a.name.localeCompare(b.name);
            default:
                return (a.rank ?? 9999) - (b.rank ?? 9999);
        }
    });

    return list;
}
