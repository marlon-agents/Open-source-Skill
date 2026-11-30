use js_sys::{Function, Object, Promise, Reflect};
use openskill_core::{
    security_tier_for_score, AppInfo, CatalogSeed, Category, CurationPolicy, InstallProgressEvent,
    InstallTarget, InstalledSkill, ScoreBreakdown, SecurityChecks, SecurityScanReport, SkillEntry,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, Request, RequestInit, RequestMode, Response};

use crate::dom::{storage_get, storage_remove, storage_set, window};

const TOKEN_STORAGE_KEY: &str = "openskill_github_token";

pub fn get_saved_token() -> String {
    storage_get(TOKEN_STORAGE_KEY).unwrap_or_default()
}

pub fn save_github_token(token: &str) -> String {
    let clean = token.trim().to_string();
    if clean.is_empty() {
        storage_remove(TOKEN_STORAGE_KEY);
    } else {
        storage_set(TOKEN_STORAGE_KEY, &clean);
    }
    clean
}

pub fn clear_github_token() {
    storage_remove(TOKEN_STORAGE_KEY);
}

pub fn is_desktop() -> bool {
    let Some(win) = window() else {
        return false;
    };
    Reflect::get(&win, &JsValue::from_str("__TAURI_INTERNALS__"))
        .map(|v| !v.is_undefined() && !v.is_null())
        .unwrap_or(false)
}

pub async fn tauri_invoke<A: Serialize, R: DeserializeOwned>(
    cmd: &str,
    args: &A,
) -> Result<R, String> {
    let win = window().ok_or_else(|| "No window object".to_string())?;
    let internals = Reflect::get(&win, &JsValue::from_str("__TAURI_INTERNALS__"))
        .map_err(|_| "Tauri runtime not available".to_string())?;
    if internals.is_undefined() || internals.is_null() {
        return Err("Not running in Tauri desktop runtime".to_string());
    }
    let invoke_fn = Reflect::get(&internals, &JsValue::from_str("invoke"))
        .map_err(|_| "Tauri invoke missing".to_string())?
        .dyn_into::<Function>()
        .map_err(|_| "Tauri invoke is not a function".to_string())?;

    let js_args = serde_wasm_bindgen::to_value(args)
        .map_err(|e| format!("Failed to serialize Tauri args: {e}"))?;
    let promise_val = invoke_fn
        .call2(&internals, &JsValue::from_str(cmd), &js_args)
        .map_err(|e| format!("Tauri invoke call failed: {e:?}"))?;
    let promise = promise_val
        .dyn_into::<Promise>()
        .map_err(|_| "Tauri invoke did not return a Promise".to_string())?;
    let result = JsFuture::from(promise)
        .await
        .map_err(|e| js_err_to_string(e))?;

    serde_wasm_bindgen::from_value(result)
        .map_err(|e| format!("Failed to deserialize Tauri response for {cmd}: {e}"))
}

pub fn listen_install_progress<F>(mut on_event: F)
where
    F: FnMut(InstallProgressEvent) + 'static,
{
    if !is_desktop() {
        return;
    }
    let Some(win) = window() else { return };
    let Ok(internals) = Reflect::get(&win, &JsValue::from_str("__TAURI_INTERNALS__")) else {
        return;
    };
    let Ok(transform_cb) = Reflect::get(&internals, &JsValue::from_str("transformCallback"))
        .and_then(|v| v.dyn_into::<Function>())
    else {
        return;
    };
    let Ok(invoke_fn) = Reflect::get(&internals, &JsValue::from_str("invoke"))
        .and_then(|v| v.dyn_into::<Function>())
    else {
        return;
    };

    let closure = Closure::<dyn FnMut(JsValue)>::new(move |raw: JsValue| {
        if let Ok(payload) = Reflect::get(&raw, &JsValue::from_str("payload")) {
            if let Ok(ev) = serde_wasm_bindgen::from_value::<InstallProgressEvent>(payload) {
                on_event(ev);
            }
        }
    });

    if let Ok(cb_id) = transform_cb.call1(&internals, closure.as_ref().unchecked_ref()) {
        let listen_args = Object::new();
        let _ = Reflect::set(&listen_args, &"event".into(), &"install-progress".into());
        let target = Object::new();
        let _ = Reflect::set(&target, &"kind".into(), &"Any".into());
        let _ = Reflect::set(&listen_args, &"target".into(), &target);
        let _ = Reflect::set(&listen_args, &"handler".into(), &cb_id);
        let _ = invoke_fn.call2(&internals, &"plugin:event|listen".into(), &listen_args);
        closure.forget();
    }
}

fn js_err_to_string(err: JsValue) -> String {
    if let Some(s) = err.as_string() {
        return s;
    }
    if let Ok(msg) = Reflect::get(&err, &JsValue::from_str("message")) {
        if let Some(s) = msg.as_string() {
            return s;
        }
    }
    format!("{err:?}")
}

fn raw_github_data_url(filename: &str) -> String {
    if let Some(win) = window() {
        if let Ok(host) = win.location().hostname() {
            if let Some(user) = host.strip_suffix(".github.io") {
                if let Ok(path) = win.location().pathname() {
                    let repo = path.split('/').nth(1).unwrap_or("");
                    if !user.is_empty() && !repo.is_empty() {
                        return format!(
                            "https://raw.githubusercontent.com/{user}/{repo}/main/data/{filename}"
                        );
                    }
                }
            }
        }
    }
    format!("https://raw.githubusercontent.com/marlonferreira1800-hue/Open-source-Skill/main/data/{filename}")
}

async fn fetch_text(url: &str, headers_list: &[(&str, &str)]) -> Result<String, String> {
    let win = window().ok_or_else(|| "Window unavailable".to_string())?;
    let opts = RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(RequestMode::Cors);

    if !headers_list.is_empty() {
        let headers = Headers::new().map_err(js_err_to_string)?;
        for (k, v) in headers_list {
            headers.set(k, v).map_err(js_err_to_string)?;
        }
        opts.set_headers(&headers);
    }

    let request = Request::new_with_str_and_init(url, &opts).map_err(js_err_to_string)?;
    let resp_val = JsFuture::from(win.fetch_with_request(&request))
        .await
        .map_err(js_err_to_string)?;
    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "Invalid fetch response".to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {} fetching {}", resp.status(), url));
    }
    let text_promise = resp.text().map_err(js_err_to_string)?;
    let text_val = JsFuture::from(text_promise).await.map_err(js_err_to_string)?;
    text_val
        .as_string()
        .ok_or_else(|| "Response body was not text".to_string())
}

async fn fetch_json_with_fallback<T: DeserializeOwned>(
    local_path: &str,
    filename: &str,
) -> Result<T, String> {
    if let Ok(txt) = fetch_text(local_path, &[]).await {
        if let Ok(parsed) = serde_json::from_str::<T>(&txt) {
            return Ok(parsed);
        }
    }
    let remote = raw_github_data_url(filename);
    let txt = fetch_text(&remote, &[]).await?;
    serde_json::from_str::<T>(&txt).map_err(|e| format!("Failed parsing {filename}: {e}"))
}

#[derive(Serialize)]
struct EmptyArgs {}

pub async fn fetch_catalog() -> Result<CatalogSeed, String> {
    if is_desktop() {
        if let Ok(seed) = tauri_invoke::<EmptyArgs, CatalogSeed>("get_catalog", &EmptyArgs {}).await
        {
            if !seed.skills.is_empty() {
                return Ok(seed);
            }
        }
    }
    fetch_json_with_fallback("./data/catalog-seed.json", "catalog-seed.json").await
}

pub async fn fetch_categories() -> Result<Vec<Category>, String> {
    if is_desktop() {
        if let Ok(cats) =
            tauri_invoke::<EmptyArgs, Vec<Category>>("get_categories", &EmptyArgs {}).await
        {
            if !cats.is_empty() {
                return Ok(cats);
            }
        }
    }
    fetch_json_with_fallback("./data/categories.json", "categories.json").await
}

pub async fn fetch_policy() -> Result<CurationPolicy, String> {
    if is_desktop() {
        if let Ok(pol) =
            tauri_invoke::<EmptyArgs, CurationPolicy>("get_curation_policy", &EmptyArgs {}).await
        {
            return Ok(pol);
        }
    }
    fetch_json_with_fallback("./data/curation-policy.json", "curation-policy.json").await
}

// ===== Desktop IPC Wrappers =====

pub async fn desktop_app_info() -> Result<AppInfo, String> {
    tauri_invoke("get_app_info", &EmptyArgs {}).await
}

pub async fn desktop_install_targets() -> Result<Vec<InstallTarget>, String> {
    tauri_invoke("get_install_targets", &EmptyArgs {}).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListInstalledArgs {
    target_id: Option<String>,
}

pub async fn desktop_list_installed(target_id: Option<String>) -> Result<Vec<InstalledSkill>, String> {
    tauri_invoke("list_installed_skills", &ListInstalledArgs { target_id }).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallSkillArgs {
    repo: String,
    target_id: String,
    branch: Option<String>,
}

pub async fn desktop_install_skill(
    repo: String,
    target_id: String,
    branch: Option<String>,
) -> Result<InstalledSkill, String> {
    tauri_invoke(
        "install_skill",
        &InstallSkillArgs {
            repo,
            target_id,
            branch,
        },
    )
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RepoTargetArgs {
    repo: String,
    target_id: String,
}

pub async fn desktop_uninstall_skill(repo: String, target_id: String) -> Result<bool, String> {
    tauri_invoke("uninstall_skill", &RepoTargetArgs { repo, target_id }).await
}

pub async fn desktop_audit_installed(
    repo: String,
    target_id: String,
) -> Result<SecurityScanReport, String> {
    tauri_invoke("audit_installed_skill", &RepoTargetArgs { repo, target_id }).await
}

pub async fn desktop_open_folder(repo: String, target_id: String) -> Result<(), String> {
    tauri_invoke("open_skill_folder", &RepoTargetArgs { repo, target_id }).await
}

#[derive(Serialize)]
struct OpenUrlArgs {
    url: String,
}

pub async fn open_external_url(url: &str) {
    if is_desktop() {
        let _ = tauri_invoke::<OpenUrlArgs, ()>(
            "open_external_url",
            &OpenUrlArgs {
                url: url.to_string(),
            },
        )
        .await;
    } else {
        crate::dom::open_browser_url(url);
    }
}

// ===== Live GitHub Search =====

#[derive(Deserialize)]
struct GhSearchResponse {
    #[serde(default)]
    items: Vec<GhRepoItem>,
}

#[derive(Deserialize)]
struct GhRepoItem {
    #[serde(default)]
    full_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    homepage: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    default_branch: Option<String>,
    #[serde(default)]
    stargazers_count: u64,
    #[serde(default)]
    forks_count: u64,
    #[serde(default)]
    open_issues_count: u64,
    #[serde(default)]
    pushed_at: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    fork: bool,
    #[serde(default)]
    archived: bool,
    #[serde(default)]
    disabled: bool,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    license: Option<GhLicense>,
    #[serde(default)]
    owner: Option<GhOwner>,
}

#[derive(Deserialize)]
struct GhLicense {
    #[serde(default)]
    spdx_id: Option<String>,
}

#[derive(Deserialize)]
struct GhOwner {
    #[serde(default)]
    login: String,
    #[serde(default)]
    avatar_url: String,
    #[serde(rename = "type", default)]
    owner_type: String,
}

#[derive(Serialize)]
struct DesktopSearchArgs {
    query: String,
    token: Option<String>,
}

const BLOCKED_TERMS: &[&str] = &[
    "crack", "keygen", "warez", "stealer", "ransomware", "rootkit", "botnet", "free-claude",
    "free-gpt", "unlimited-api", "v2ray", "shadowsocks", "sing-box", "bypass", "paywall",
    "keylogger", "bruteforce", "ddos", "exploit",
];

fn infer_category(hay: &str) -> (&'static str, &'static str) {
    if hay.contains("security") || hay.contains("audit") || hay.contains("appsec") {
        ("security-audit", "Security & Audit")
    } else if hay.contains("design")
        || hay.contains("frontend")
        || hay.contains("react")
        || hay.contains("ui")
        || hay.contains("tailwind")
    {
        ("design-frontend", "Design & Frontend")
    } else if hay.contains("doc") || hay.contains("pdf") || hay.contains("writing") {
        ("docs-content", "Docs & Content")
    } else if hay.contains("data") || hay.contains("ml") || hay.contains("rag") {
        ("data-ai", "Data & AI")
    } else if hay.contains("docker") || hay.contains("k8s") || hay.contains("devops") {
        ("devops-cloud", "DevOps & Cloud")
    } else if hay.contains("browser") || hay.contains("playwright") {
        ("productivity-browser", "Productivity & Browser")
    } else if hay.contains("orchestr") || hay.contains("registry") || hay.contains("awesome") {
        ("agents-orchestration", "Agents & Orchestration")
    } else {
        ("coding-dev", "Coding & Dev")
    }
}

pub async fn search_github(query: &str, existing: &[SkillEntry]) -> Result<Vec<SkillEntry>, String> {
    let clean = query.trim();
    let token = get_saved_token();

    if is_desktop() && !clean.is_empty() {
        let token_opt = if token.is_empty() { None } else { Some(token.clone()) };
        if let Ok(mut items) = tauri_invoke::<DesktopSearchArgs, Vec<SkillEntry>>(
            "search_github_skills",
            &DesktopSearchArgs {
                query: clean.to_string(),
                token: token_opt,
            },
        )
        .await
        {
            for item in &mut items {
                if item.id.is_empty() {
                    item.id = item.repo.clone();
                }
            }
            return Ok(items);
        }
    }

    let q_lower = clean.to_ascii_lowercase();
    let mut results: Vec<SkillEntry> = existing
        .iter()
        .filter(|s| {
            clean.is_empty()
                || s.repo.to_ascii_lowercase().contains(&q_lower)
                || s.name.to_ascii_lowercase().contains(&q_lower)
                || s.description.to_ascii_lowercase().contains(&q_lower)
                || s.topics.iter().any(|t| t.to_ascii_lowercase().contains(&q_lower))
        })
        .cloned()
        .collect();

    let gh_query = if clean.is_empty() {
        "(\"SKILL.md\" OR \"agent-skills\" OR \"claude-skills\") stars:>=200 fork:false archived:false".to_string()
    } else {
        format!("{clean} (\"SKILL.md\" OR \"agent-skills\" OR \"claude-skills\" OR \"codex-skills\" OR \"gemini-skills\") fork:false archived:false")
    };

    let encoded = js_sys::encode_uri_component(&gh_query)
        .as_string()
        .unwrap_or_default();
    let url = format!(
        "https://api.github.com/search/repositories?q={encoded}&sort=stars&order=desc&per_page=30"
    );

    let auth_header = format!("Bearer {token}");
    let mut hdrs = vec![("Accept", "application/vnd.github+json")];
    if !token.is_empty() {
        hdrs.push(("Authorization", auth_header.as_str()));
    }

    let body = fetch_text(&url, &hdrs).await.map_err(|e| {
        if e.contains("403") || e.contains("429") {
            "GitHub API rate limit reached. Open Settings and save a GitHub token.".to_string()
        } else {
            e
        }
    })?;

    let parsed: GhSearchResponse =
        serde_json::from_str(&body).map_err(|e| format!("Failed parsing GitHub response: {e}"))?;

    for it in parsed.items {
        if it.fork || it.archived || it.disabled || it.full_name.is_empty() {
            continue;
        }
        let desc = it.description.unwrap_or_default();
        let hay = format!(
            "{} {} {}",
            it.full_name,
            desc,
            it.topics.join(" ")
        )
        .to_ascii_lowercase();
        if BLOCKED_TERMS.iter().any(|b| hay.contains(b)) {
            continue;
        }
        if results
            .iter()
            .any(|s| s.repo.eq_ignore_ascii_case(&it.full_name))
        {
            continue;
        }

        let (cat_slug, cat_label) = infer_category(&hay);
        let spdx = it
            .license
            .and_then(|l| l.spdx_id)
            .filter(|s| !s.is_empty() && s != "NOASSERTION")
            .unwrap_or_else(|| "Custom".to_string());
        let osi = matches!(
            spdx.as_str(),
            "MIT" | "Apache-2.0" | "BSD-2-Clause" | "BSD-3-Clause" | "ISC" | "MPL-2.0" | "GPL-3.0" | "GPL-2.0" | "Unlicense"
        );
        let stars_sub = (((it.stargazers_count.max(100) as f64).log10() - 2.0) / 3.48 * 100.0)
            .clamp(0.0, 100.0);
        let forks_sub = (((it.forks_count.max(10) as f64).log10() - 1.0) / 3.6 * 100.0)
            .clamp(0.0, 100.0);
        let sec_score: f64 = if osi { 72.0 } else { 55.0 };
        let trust_sub: f64 = if osi { 74.0 } else { 52.0 };
        let contrib_sub: f64 = 55.0;
        let composite = ((stars_sub * 0.25
            + forks_sub * 0.15
            + contrib_sub * 0.25
            + trust_sub * 0.15
            + sec_score * 0.20)
            * 10.0)
            .round()
            / 10.0;

        let owner = it.owner.as_ref().map(|o| o.login.clone()).unwrap_or_default();
        let owner_type = it
            .owner
            .as_ref()
            .map(|o| o.owner_type.clone())
            .unwrap_or_else(|| "User".to_string());
        let avatar_url = it
            .owner
            .as_ref()
            .map(|o| o.avatar_url.clone())
            .unwrap_or_default();

        results.push(SkillEntry {
            rank: 0,
            id: it.full_name.clone(),
            repo: it.full_name.clone(),
            name: it.name,
            owner,
            owner_type,
            avatar_url,
            description: desc,
            url: it.html_url.clone(),
            homepage: it.homepage.unwrap_or_default(),
            category: cat_slug.to_string(),
            category_label: cat_label.to_string(),
            language: it.language.unwrap_or_default(),
            license: spdx,
            topics: it.topics,
            default_branch: it.default_branch.unwrap_or_else(|| "main".to_string()),
            stars: it.stargazers_count,
            forks: it.forks_count,
            open_issues: it.open_issues_count,
            contributors_count: 0,
            pushed_at: it.pushed_at.unwrap_or_default(),
            created_at: it.created_at.unwrap_or_default(),
            days_since_push: 0,
            install_cli: format!("npx skills add {}", it.full_name),
            clone_cmd: format!("git clone {}.git", it.html_url),
            composite_score: composite,
            score_breakdown: ScoreBreakdown {
                stars: stars_sub.round(),
                forks: forks_sub.round(),
                contributions: contrib_sub,
                trust: trust_sub,
                security: sec_score,
            },
            security_score: sec_score,
            security_tier: security_tier_for_score(sec_score).to_string(),
            security_checks: SecurityChecks {
                osi_license: osi,
                has_security_policy: false,
                no_root_binaries: true,
                inspectable_source: true,
                active_maintenance: true,
                has_releases_or_tags: false,
                established_owner: true,
            },
            security_notes: vec![
                "Live GitHub Search result — inspect SKILL.md before installing.".to_string(),
            ],
            has_skill_md: true,
        });
    }

    Ok(results)
}
