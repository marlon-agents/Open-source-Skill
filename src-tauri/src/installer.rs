use crate::security::{self, META_FILENAME};
use chrono::Utc;
use openskill_core::{
    is_valid_repo_slug, InstallProgressEvent, InstallTarget, InstalledSkill, SecurityScanReport,
};
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

const USER_AGENT: &str = "OpenSkill-Store/0.2.0";
const MAX_ARCHIVE_FILES: usize = 5_000;
const MAX_EXTRACTED_BYTES: u64 = 250 * 1024 * 1024; // 250 MB safety cap

fn home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "Unable to resolve user home directory".to_string())
}

/// Returns the 4 supported local AI agent skill installation directories.
pub fn get_install_targets() -> Vec<InstallTarget> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));

    let defs = [
        (
            "openskill",
            "OpenSkill (~/.openskill/skills)",
            home.join(".openskill").join("skills"),
        ),
        (
            "antigravity",
            "Antigravity (~/.gemini/config/skills)",
            home.join(".gemini").join("config").join("skills"),
        ),
        (
            "claude",
            "Claude Code (~/.claude/skills)",
            home.join(".claude").join("skills"),
        ),
        (
            "agents",
            "Agents (~/.agents/skills)",
            home.join(".agents").join("skills"),
        ),
    ];

    defs.into_iter()
        .map(|(id, label, path)| InstallTarget {
            id: id.to_string(),
            label: label.to_string(),
            exists: path.exists(),
            path: path.to_string_lossy().to_string(),
        })
        .collect()
}

pub fn resolve_target_dir(target_id: &str) -> Result<PathBuf, String> {
    let home = home_dir()?;
    match target_id {
        "openskill" => Ok(home.join(".openskill").join("skills")),
        "antigravity" => Ok(home.join(".gemini").join("config").join("skills")),
        "claude" => Ok(home.join(".claude").join("skills")),
        "agents" => Ok(home.join(".agents").join("skills")),
        other => Err(format!(
            "Unsupported install target '{other}'. Expected one of: openskill, antigravity, claude, agents"
        )),
    }
}

/// Converts a validated `owner/repo` slug into a collision-free, filesystem-safe directory name.
pub fn repo_to_folder_name(repo: &str) -> Result<String, String> {
    if !is_valid_repo_slug(repo) {
        return Err(format!("Invalid GitHub repository slug: '{repo}'"));
    }
    Ok(repo.replace('/', "__"))
}

fn emit_progress(app: &AppHandle, repo: &str, stage: &str, progress: u8, message: &str) {
    let payload = InstallProgressEvent {
        repo: repo.to_string(),
        stage: stage.to_string(),
        progress,
        message: message.to_string(),
    };
    let _ = app.emit("install-progress", payload);
}

/// Downloads a GitHub repository zipball cleanly in pure Rust.
/// Primary: `https://codeload.github.com/{owner}/{repo}/zip/refs/heads/{branch}`
/// Fallback: `https://api.github.com/repos/{owner}/{repo}/zipball/{branch}`
async fn download_repo_zipball(
    repo: &str,
    branch: Option<&str>,
) -> Result<(Vec<u8>, String), String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))?;

    let mut candidate_urls: Vec<(String, String)> = Vec::new();
    if let Some(b) = branch.map(str::trim).filter(|b| !b.is_empty()) {
        candidate_urls.push((
            format!("https://codeload.github.com/{repo}/zip/refs/heads/{b}"),
            b.to_string(),
        ));
        candidate_urls.push((
            format!("https://api.github.com/repos/{repo}/zipball/{b}"),
            b.to_string(),
        ));
    } else {
        candidate_urls.push((
            format!("https://codeload.github.com/{repo}/zip/refs/heads/main"),
            "main".to_string(),
        ));
        candidate_urls.push((
            format!("https://codeload.github.com/{repo}/zip/refs/heads/master"),
            "master".to_string(),
        ));
        candidate_urls.push((
            format!("https://api.github.com/repos/{repo}/zipball"),
            "default".to_string(),
        ));
    }

    let mut last_err = String::from("No download URL succeeded");

    for (url, resolved_branch) in candidate_urls {
        let resp = match client
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("Network error fetching {url}: {e}");
                continue;
            }
        };

        if resp.status().is_success() {
            let bytes = resp
                .bytes()
                .await
                .map_err(|e| format!("Failed reading zipball body from {url}: {e}"))?;
            if !bytes.is_empty() {
                return Ok((bytes.to_vec(), resolved_branch));
            }
            last_err = format!("Empty archive received from {url}");
        } else {
            last_err = format!("HTTP {} from {url}", resp.status());
        }
    }

    Err(format!(
        "Failed to download skill archive for {repo}: {last_err}"
    ))
}

/// Safely extracts a GitHub zipball into `dest_dir`, stripping the top-level GitHub folder,
/// blocking Zip-Slip traversal, blocking symlinks, and enforcing file/size limits.
pub fn extract_zip_safely(zip_bytes: &[u8], dest_dir: &Path) -> Result<(), String> {
    let reader = Cursor::new(zip_bytes);
    let mut archive =
        ZipArchive::new(reader).map_err(|e| format!("Invalid ZIP archive: {e}"))?;

    if archive.len() > MAX_ARCHIVE_FILES {
        return Err(format!(
            "Archive exceeds maximum file limit ({} > {MAX_ARCHIVE_FILES})",
            archive.len()
        ));
    }

    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create staging directory: {e}"))?;

    let mut total_written: u64 = 0;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read ZIP entry #{i}: {e}"))?;

        if security::is_symlink_mode(entry.unix_mode()) {
            return Err(format!(
                "Security block: symbolic link disallowed in archive entry '{}'",
                entry.name()
            ));
        }

        let Some(rel_path) = security::strip_github_zip_root(entry.name())? else {
            continue;
        };

        let out_path = dest_dir.join(&rel_path);

        if entry.is_dir() {
            fs::create_dir_all(&out_path)
                .map_err(|e| format!("Failed to create directory {}: {e}", out_path.display()))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create parent dir: {e}"))?;
            }

            let mut out_file = fs::File::create(&out_path)
                .map_err(|e| format!("Failed to create file {}: {e}", out_path.display()))?;
            let written = io::copy(&mut entry, &mut out_file)
                .map_err(|e| format!("Failed to extract {}: {e}", out_path.display()))?;

            total_written = total_written.saturating_add(written);
            if total_written > MAX_EXTRACTED_BYTES {
                return Err(format!(
                    "Security block: extracted archive exceeds {MAX_EXTRACTED_BYTES} byte limit"
                ));
            }
        }
    }

    Ok(())
}

/// Downloads, safely extracts, scans, and atomically installs a skill into the chosen target dir.
pub async fn install_skill(
    app: &AppHandle,
    repo: &str,
    target_id: &str,
    branch: Option<&str>,
) -> Result<InstalledSkill, String> {
    let folder_name = repo_to_folder_name(repo)?;
    let target_root = resolve_target_dir(target_id)?;
    fs::create_dir_all(&target_root)
        .map_err(|e| format!("Failed to create target directory {}: {e}", target_root.display()))?;

    emit_progress(
        app,
        repo,
        "downloading",
        15,
        "Downloading repository zipball from GitHub...",
    );

    let (zip_bytes, resolved_branch) = download_repo_zipball(repo, branch).await?;

    emit_progress(
        app,
        repo,
        "extracting",
        45,
        "Extracting archive with Zip-Slip & symlink protection...",
    );

    // Stage inside target_root so the final rename is atomic on the same volume
    let staging_name = format!(
        ".openskill-staging-{}-{}",
        folder_name,
        Utc::now().timestamp_millis()
    );
    let staging_dir = target_root.join(&staging_name);
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }

    if let Err(err) = extract_zip_safely(&zip_bytes, &staging_dir) {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(err);
    }

    emit_progress(
        app,
        repo,
        "scanning",
        70,
        "Running local Rust security scanner & SHA-256 manifest...",
    );

    let scan_report = match security::scan_directory(&staging_dir) {
        Ok(report) => report,
        Err(err) => {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(err);
        }
    };

    emit_progress(
        app,
        repo,
        "installing",
        90,
        "Writing .openskill-meta.json and finalizing atomic install...",
    );

    let final_dir = target_root.join(&folder_name);
    let skill_name = repo.split('/').nth(1).unwrap_or(repo).to_string();

    let installed = InstalledSkill {
        repo: repo.to_string(),
        name: skill_name,
        target_id: target_id.to_string(),
        install_path: final_dir.to_string_lossy().to_string(),
        branch: resolved_branch,
        installed_at: Utc::now().to_rfc3339(),
        sha256_manifest: scan_report.sha256_manifest.clone(),
        security_report: Some(scan_report),
    };

    let meta_json = serde_json::to_string_pretty(&installed)
        .map_err(|e| format!("Failed to serialize metadata: {e}"))?;
    if let Err(err) = fs::write(staging_dir.join(META_FILENAME), meta_json) {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(format!("Failed to write {META_FILENAME}: {err}"));
    }

    // Replace existing installation cleanly
    if final_dir.exists() {
        fs::remove_dir_all(&final_dir).map_err(|e| {
            let _ = fs::remove_dir_all(&staging_dir);
            format!("Failed to replace existing installation: {e}")
        })?;
    }

    fs::rename(&staging_dir, &final_dir).map_err(|e| {
        let _ = fs::remove_dir_all(&staging_dir);
        format!("Failed to move staged skill into target folder: {e}")
    })?;

    emit_progress(app, repo, "done", 100, "Skill installed and audited.");

    Ok(installed)
}

pub fn uninstall_skill(repo: &str, target_id: &str) -> Result<bool, String> {
    let folder_name = repo_to_folder_name(repo)?;
    let target_root = resolve_target_dir(target_id)?;
    let install_dir = target_root.join(folder_name);

    if !install_dir.exists() {
        return Ok(false);
    }

    fs::remove_dir_all(&install_dir)
        .map_err(|e| format!("Failed to remove {}: {e}", install_dir.display()))?;
    Ok(true)
}

pub fn list_installed_skills(target_id: Option<&str>) -> Result<Vec<InstalledSkill>, String> {
    let target_ids: Vec<&str> = match target_id {
        Some(id) if !id.trim().is_empty() => vec![id.trim()],
        _ => vec!["openskill", "antigravity", "claude", "agents"],
    };

    let mut skills = Vec::new();

    for tid in target_ids {
        let root = resolve_target_dir(tid)?;
        if !root.exists() || !root.is_dir() {
            continue;
        }

        let entries = match fs::read_dir(&root) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let meta_path = path.join(META_FILENAME);
            if !meta_path.is_file() {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&meta_path) {
                if let Ok(mut meta) = serde_json::from_str::<InstalledSkill>(&raw) {
                    meta.target_id = tid.to_string();
                    meta.install_path = path.to_string_lossy().to_string();
                    skills.push(meta);
                }
            }
        }
    }

    skills.sort_by(|a, b| b.installed_at.cmp(&a.installed_at));
    Ok(skills)
}

pub fn audit_installed_skill(repo: &str, target_id: &str) -> Result<SecurityScanReport, String> {
    let folder_name = repo_to_folder_name(repo)?;
    let target_root = resolve_target_dir(target_id)?;
    let install_dir = target_root.join(folder_name);

    if !install_dir.exists() {
        return Err(format!(
            "Skill '{repo}' is not installed in target '{target_id}'"
        ));
    }

    let report = security::scan_directory(&install_dir)?;

    // Refresh stored security report in .openskill-meta.json if present
    let meta_path = install_dir.join(META_FILENAME);
    if let Ok(raw) = fs::read_to_string(&meta_path) {
        if let Ok(mut meta) = serde_json::from_str::<InstalledSkill>(&raw) {
            meta.sha256_manifest = report.sha256_manifest.clone();
            meta.security_report = Some(report.clone());
            if let Ok(updated) = serde_json::to_string_pretty(&meta) {
                let _ = fs::write(&meta_path, updated);
            }
        }
    }

    Ok(report)
}

pub fn open_skill_folder(repo: &str, target_id: &str) -> Result<(), String> {
    let folder_name = repo_to_folder_name(repo)?;
    let target_root = resolve_target_dir(target_id)?;
    let install_dir = target_root.join(folder_name);

    if !install_dir.exists() {
        return Err(format!(
            "Installed skill folder does not exist: {}",
            install_dir.display()
        ));
    }

    open::that(&install_dir)
        .map_err(|e| format!("Failed to open folder {}: {e}", install_dir.display()))
}

/// Strictly validates and opens external HTTPS URLs only (`https://`).
pub fn open_external_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err("Security block: only https:// URLs may be opened externally".to_string());
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Security block: URL contains whitespace or control characters".to_string());
    }
    open::that(trimmed).map_err(|e| format!("Failed to open URL: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_https_external_urls() {
        assert!(open_external_url("http://example.com").is_err());
        assert!(open_external_url("file:///C:/Windows/win.ini").is_err());
        assert!(open_external_url("javascript:alert(1)").is_err());
        assert!(open_external_url("https://example.com/bad url").is_err());
    }

    #[test]
    fn maps_valid_repo_slugs_safely() {
        assert_eq!(
            repo_to_folder_name("anthropics/skills").unwrap(),
            "anthropics__skills"
        );
        assert!(repo_to_folder_name("../evil/repo").is_err());
        assert!(repo_to_folder_name("onlyone").is_err());
    }

    #[test]
    fn lists_all_four_install_targets() {
        let targets = get_install_targets();
        let ids: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["openskill", "antigravity", "claude", "agents"]);
    }
}
