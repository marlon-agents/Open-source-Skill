use crate::{catalog, installer};
use openskill_core::{
    AppInfo, CatalogSeed, Category, CurationPolicy, InstallTarget, InstalledSkill,
    SecurityScanReport, SkillEntry,
};

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    let catalog_count = catalog::load_catalog()
        .map(|c| c.skills.len())
        .unwrap_or(0);

    AppInfo {
        name: "OpenSkill Store".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        is_desktop: true,
        catalog_count,
    }
}

#[tauri::command]
pub fn get_catalog() -> Result<CatalogSeed, String> {
    catalog::load_catalog()
}

#[tauri::command]
pub fn get_categories() -> Result<Vec<Category>, String> {
    catalog::load_categories()
}

#[tauri::command]
pub fn get_curation_policy() -> Result<CurationPolicy, String> {
    catalog::load_curation_policy()
}

#[tauri::command]
pub fn get_install_targets() -> Vec<InstallTarget> {
    installer::get_install_targets()
}

#[tauri::command]
pub fn list_installed_skills(target_id: Option<String>) -> Result<Vec<InstalledSkill>, String> {
    installer::list_installed_skills(target_id.as_deref())
}

#[tauri::command]
pub async fn install_skill(
    app: tauri::AppHandle,
    repo: String,
    target_id: String,
    branch: Option<String>,
) -> Result<InstalledSkill, String> {
    installer::install_skill(&app, &repo, &target_id, branch.as_deref()).await
}

#[tauri::command]
pub fn uninstall_skill(repo: String, target_id: String) -> Result<bool, String> {
    installer::uninstall_skill(&repo, &target_id)
}

#[tauri::command]
pub fn audit_installed_skill(repo: String, target_id: String) -> Result<SecurityScanReport, String> {
    installer::audit_installed_skill(&repo, &target_id)
}

#[tauri::command]
pub fn open_skill_folder(repo: String, target_id: String) -> Result<(), String> {
    installer::open_skill_folder(&repo, &target_id)
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    installer::open_external_url(&url)
}

#[tauri::command]
pub async fn search_github_skills(
    query: String,
    token: Option<String>,
) -> Result<Vec<SkillEntry>, String> {
    catalog::search_github_skills(&query, token.as_deref()).await
}
