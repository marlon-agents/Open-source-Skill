export function esc(value) {
    return String(value ?? '')
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;');
}

export function safeUrl(url) {
    if (!url || typeof url !== 'string') return '';
    try {
        const u = new URL(url.trim());
        return (u.protocol === 'https:' || u.protocol === 'http:') ? u.href : '';
    } catch {
        return '';
    }
}

export function formatInt(num) {
    const n = Number(num || 0);
    if (!Number.isFinite(n)) return '0';
    return Math.round(n).toLocaleString('en-US');
}

export function formatCompact(num) {
    const n = Number(num || 0);
    if (!Number.isFinite(n) || n < 0) return '0';
    if (n >= 1_000_000) return (n / 1_000_000).toFixed(1).replace(/\.0$/, '') + 'M';
    if (n >= 10_000) return (n / 1_000).toFixed(1).replace(/\.0$/, '') + 'k';
    if (n >= 1_000) return (n / 1_000).toFixed(1).replace(/\.0$/, '') + 'k';
    return String(Math.round(n));
}

export function formatRank(rank) {
    const n = Number(rank);
    if (!Number.isFinite(n) || n <= 0) return 'LIVE';
    return '#' + String(Math.round(n)).padStart(2, '0');
}

export function formatScore(score) {
    const n = Number(score);
    if (!Number.isFinite(n)) return '0.0';
    return n.toFixed(1);
}

const MONTHS_EN = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

export function formatDate(isoString) {
    if (!isoString) return '-';
    const d = new Date(isoString);
    if (Number.isNaN(d.getTime())) return String(isoString).slice(0, 10);
    return `${MONTHS_EN[d.getUTCMonth()]} ${d.getUTCDate()}, ${d.getUTCFullYear()}`;
}

export function getAgeDays(isoString, nowMs = Date.now()) {
    if (!isoString || typeof isoString !== 'string') return null;
    const trimmed = isoString.trim();
    if (!trimmed) return null;
    const parsed = Date.parse(trimmed);
    if (Number.isNaN(parsed)) return null;
    return Math.max(0, Math.floor((nowMs - parsed) / 86_400_000));
}

export function formatRelativeAge(isoString, nowMs = Date.now()) {
    const days = getAgeDays(isoString, nowMs);
    if (days === null) return '-';
    if (days === 0) return 'today';
    if (days < 30) return `${days}d ago`;
    if (days < 365) return `${Math.floor(days / 30)}mo ago`;
    return `${Math.floor(days / 365)}y ago`;
}

export async function copyToClipboard(text) {
    const str = String(text ?? '');
    if (!str) return false;
    if (navigator.clipboard && window.isSecureContext) {
        try {
            await navigator.clipboard.writeText(str);
            return true;
        } catch {
            /* fall back to textarea copy */
        }
    }
    try {
        const ta = document.createElement('textarea');
        ta.value = str;
        ta.setAttribute('readonly', '');
        ta.style.position = 'fixed';
        ta.style.top = '-9999px';
        ta.style.left = '-9999px';
        document.body.appendChild(ta);
        ta.select();
        const ok = document.execCommand('copy');
        document.body.removeChild(ta);
        return ok;
    } catch {
        return false;
    }
}
