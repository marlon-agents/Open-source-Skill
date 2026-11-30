pub mod catalog;
pub mod commands;
pub mod installer;
pub mod security;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::get_catalog,
            commands::get_categories,
            commands::get_curation_policy,
            commands::get_install_targets,
            commands::list_installed_skills,
            commands::install_skill,
            commands::uninstall_skill,
            commands::audit_installed_skill,
            commands::open_skill_folder,
            commands::open_external_url,
            commands::search_github_skills,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OpenSkill Store");
}
