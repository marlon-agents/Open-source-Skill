pub mod render;
pub mod state;

use std::cell::RefCell;
use std::rc::Rc;

use openskill_core::{export_stack_ps1, export_stack_sh, SecurityFilter, SortBy};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, Event, HtmlImageElement, KeyboardEvent, MouseEvent};

use crate::api::{
    self, clear_github_token, get_saved_token, is_desktop, listen_install_progress,
    open_external_url, save_github_token, search_github,
};
use crate::dom::{
    by_id, copy_to_clipboard, document, download_text_file, esc, focus_id, input_value,
    query_param, select_value, set_html, set_input_value, set_text,
};
use crate::store::render::{
    close_all_modals, close_menu, close_modal, render_all, render_desktop_targets,
    render_export_modal, render_install_progress, render_methodology_modal, render_skill_detail,
    shell_html, show_status, toggle_menu,
};
use crate::store::state::{ActiveTab, StoreState, ViewMode};

pub fn boot() {
    let desktop = is_desktop();
    set_html("store-root", &shell_html(desktop));

    let st = Rc::new(RefCell::new(StoreState::new(desktop)));

    // Apply deep-link query params (?category=<slug>&skill=<owner/repo>)
    if let Some(cat) = query_param("category") {
        st.borrow_mut().category = cat;
    }
    if let Some(skill_repo) = query_param("skill") {
        st.borrow_mut().pending_deep_link_skill = Some(skill_repo);
    }

    sync_token_ui();
    bind_events(st.clone());

    if desktop {
        let st_prog = st.clone();
        listen_install_progress(move |ev| {
            let mut s = st_prog.borrow_mut();
            let done = ev.progress >= 100 || ev.stage.eq_ignore_ascii_case("done");
            s.install_progress = if done { None } else { Some(ev) };
            render_install_progress(&s);
        });
    }

    // Async hydration
    let st_init = st.clone();
    spawn_local(async move {
        let cat_res = api::fetch_categories().await;
        let policy_res = api::fetch_policy().await;
        let catalog_res = api::fetch_catalog().await;

        if desktop {
            if let Ok(info) = api::desktop_app_info().await {
                st_init.borrow_mut().app_info = Some(info);
            }
            if let Ok(targets) = api::desktop_install_targets().await {
                let mut s = st_init.borrow_mut();
                if let Some(first) = targets.first() {
                    if !targets.iter().any(|t| t.id == s.selected_target) {
                        s.selected_target = first.id.clone();
                    }
                }
                s.install_targets = targets;
                render_desktop_targets(&s);
            }
            if let Ok(installed) = api::desktop_list_installed(None).await {
                st_init.borrow_mut().installed = installed;
            }
        }

        match catalog_res {
            Ok(seed) => {
                let total = seed.skills.len();
                let mut s = st_init.borrow_mut();
                if let Ok(cats) = cat_res {
                    s.categories = cats;
                }
                if let Ok(pol) = policy_res {
                    s.policy = Some(pol);
                }
                s.skills = seed.skills.clone();
                s.catalog = seed;
                s.sync_stack_cache();

                // Normalize deep-link category if matched by id or name
                if s.category != "all" {
                    let wanted = s.category.clone();
                    if let Some(found) = s.categories.iter().find(|c| {
                        c.id.eq_ignore_ascii_case(&wanted) || c.name.eq_ignore_ascii_case(&wanted)
                    }) {
                        s.category = found.id.clone();
                    }
                }

                render_all(&s);
                show_status(&format!(
                    "Loaded Top {total} security-audited AI agent skill repositories"
                ));

                if let Some(deep_repo) = s.pending_deep_link_skill.take() {
                    if let Some(skill) = s.find_skill(&deep_repo) {
                        s.active_detail_repo = Some(skill.repo.clone());
                        render_skill_detail(&s, &skill);
                    }
                }
            }
            Err(err) => {
                set_html(
                    "skills-grid",
                    &format!(
                        r#"<div class="no-results"><p>Failed to load catalog: {}</p></div>"#,
                        esc(&err)
                    ),
                );
            }
        }
    });
}

fn sync_token_ui() {
    let token = get_saved_token();
    if !token.is_empty() {
        set_input_value("github-token-input", &token);
        set_text(
            "token-status-hint",
            "GitHub token saved in localStorage (5,000 req/hr limit active).",
        );
    } else {
        set_input_value("github-token-input", "");
        set_text(
            "token-status-hint",
            "Using anonymous GitHub API limit (60 req/hr).",
        );
    }
}

fn bind_events(st: Rc<RefCell<StoreState>>) {
    let Some(doc) = document() else { return };

    // Sort select change
    if let Some(sort_el) = by_id("sort-select") {
        let st_sort = st.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let val = select_value("sort-select");
            let mut s = st_sort.borrow_mut();
            s.sort = SortBy::from_str_key(&val);
            render_all(&s);
        });
        let _ = sort_el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Desktop target select change
    if let Some(target_el) = by_id("target-select") {
        let st_t = st.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let val = select_value("target-select");
            let mut s = st_t.borrow_mut();
            s.selected_target = val;
            render_all(&s);
            if let Some(repo) = s.active_detail_repo.clone() {
                if let Some(skill) = s.find_skill(&repo) {
                    render_skill_detail(&s, &skill);
                }
            }
        });
        let _ = target_el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Search input (instant local filter)
    if let Some(search_el) = by_id("search-input") {
        let st_in = st.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let q = input_value("search-input");
            let mut s = st_in.borrow_mut();
            s.search = q.trim().to_string();
            if s.search.is_empty() {
                s.restore_catalog_view();
            }
            render_all(&s);
        });
        let _ = search_el.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref());
        cb.forget();

        // Enter triggers live GitHub Search
        let st_key = st.clone();
        let key_cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if ev.key() == "Enter" {
                ev.prevent_default();
                let q = input_value("search-input").trim().to_string();
                trigger_github_search(st_key.clone(), q);
            }
        });
        let _ =
            search_el.add_event_listener_with_callback("keydown", key_cb.as_ref().unchecked_ref());
        key_cb.forget();
    }

    // Image error fallback (capture phase)
    {
        let err_cb = Closure::<dyn FnMut(Event)>::new(move |ev: Event| {
            if let Some(target) = ev.target() {
                if let Ok(img) = target.dyn_into::<HtmlImageElement>() {
                    if let Some(fallback) = img.get_attribute("data-fallback") {
                        if img.get_attribute("data-fallback-applied").is_none() {
                            let _ = img.set_attribute("data-fallback-applied", "1");
                            img.set_src(&fallback);
                        }
                    }
                }
            }
        });
        let _ = doc.add_event_listener_with_callback_and_bool(
            "error",
            err_cb.as_ref().unchecked_ref(),
            true,
        );
        err_cb.forget();
    }

    // Escape key closes modals & sidebar
    {
        let st_esc = st.clone();
        let esc_cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if ev.key() == "Escape" {
                st_esc.borrow_mut().active_detail_repo = None;
                st_esc.borrow_mut().active_scan_report = None;
                close_all_modals();
                close_menu();
            }
        });
        let _ = doc.add_event_listener_with_callback("keydown", esc_cb.as_ref().unchecked_ref());
        esc_cb.forget();
    }

    // Global click delegation via [data-action]
    {
        let st_click = st.clone();
        let click_cb = Closure::<dyn FnMut(MouseEvent)>::new(move |ev: MouseEvent| {
            let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return;
            };
            let Ok(Some(el)) = target.closest("[data-action]") else {
                return;
            };
            let Some(action) = el.get_attribute("data-action") else {
                return;
            };

            if el.tag_name().eq_ignore_ascii_case("A") || action == "filter-category" {
                ev.prevent_default();
            }
            ev.stop_propagation();

            handle_action(st_click.clone(), &action, &el);
        });
        let _ = doc.add_event_listener_with_callback("click", click_cb.as_ref().unchecked_ref());
        click_cb.forget();
    }
}

fn handle_action(st: Rc<RefCell<StoreState>>, action: &str, el: &Element) {
    let skill_id = el.get_attribute("data-skill-id").unwrap_or_default();

    match action {
        "tab-catalog" => {
            let mut s = st.borrow_mut();
            s.active_tab = ActiveTab::Catalog;
            if s.search.is_empty() {
                s.restore_catalog_view();
            }
            render_all(&s);
        }
        "tab-stack" => {
            let mut s = st.borrow_mut();
            s.active_tab = ActiveTab::Stack;
            render_all(&s);
        }
        "tab-installed" => {
            let mut s = st.borrow_mut();
            s.active_tab = ActiveTab::Installed;
            render_all(&s);
        }
        "show-all-skills" => {
            let mut s = st.borrow_mut();
            s.active_tab = ActiveTab::Catalog;
            s.category = "all".to_string();
            s.security_filter = SecurityFilter::All;
            s.search.clear();
            set_input_value("search-input", "");
            s.restore_catalog_view();
            render_all(&s);
            close_menu();
        }
        "show-stack" => {
            let mut s = st.borrow_mut();
            s.active_tab = ActiveTab::Stack;
            render_all(&s);
            close_menu();
        }
        "show-installed" => {
            let mut s = st.borrow_mut();
            s.active_tab = ActiveTab::Installed;
            render_all(&s);
            close_menu();
        }
        "filter-category" => {
            let cat = el
                .get_attribute("data-category")
                .unwrap_or_else(|| "all".to_string());
            let mut s = st.borrow_mut();
            s.category = cat;
            render_all(&s);
            close_menu();
        }
        "filter-security" => {
            let sec = el
                .get_attribute("data-security")
                .unwrap_or_else(|| "all".to_string());
            let mut s = st.borrow_mut();
            s.security_filter = SecurityFilter::from_str_key(&sec);
            render_all(&s);
        }
        "set-view" => {
            let view = el.get_attribute("data-view").unwrap_or_default();
            let mut s = st.borrow_mut();
            s.view_mode = if view == "list" {
                ViewMode::List
            } else {
                ViewMode::Grid
            };
            render_all(&s);
        }
        "clear-search" => {
            set_input_value("search-input", "");
            let mut s = st.borrow_mut();
            s.search.clear();
            s.restore_catalog_view();
            render_all(&s);
        }
        "search-github" => {
            let q = st.borrow().search.clone();
            trigger_github_search(st, q);
        }
        "refresh-catalog" => {
            let q = st.borrow().search.clone();
            let live = st.borrow().is_live_search;
            if live && !q.is_empty() {
                trigger_github_search(st, q);
            } else {
                reload_catalog(st);
            }
        }
        "install-cli" => {
            let cmd = {
                let s = st.borrow();
                s.find_skill(&skill_id).map(|sk| {
                    if sk.install_cli.is_empty() {
                        format!("npx skills add {}", sk.repo)
                    } else {
                        sk.install_cli
                    }
                })
            };
            if let Some(cmd) = cmd {
                let btn = el.clone();
                spawn_local(async move {
                    if copy_to_clipboard(&cmd).await {
                        show_status(&format!("Copied CLI command: {cmd}"));
                        btn.set_text_content(Some("COPIED!"));
                    }
                });
            }
        }
        "toggle-stack" | "toggle-stack-detail" => {
            let reopen = action == "toggle-stack-detail";
            let mut s = st.borrow_mut();
            if let Some(skill) = s.find_skill(&skill_id) {
                let added = s.toggle_stack(&skill);
                render_all(&s);
                if reopen {
                    render_skill_detail(&s, &skill);
                }
                show_status(&if added {
                    format!("Added {} to My Stack", skill.repo)
                } else {
                    format!("Removed {} from My Stack", skill.repo)
                });
            }
        }
        "remove-stack-item" => {
            let mut s = st.borrow_mut();
            s.remove_from_stack(&skill_id);
            render_all(&s);
            render_export_modal(&s);
        }
        "clear-stack" => {
            let mut s = st.borrow_mut();
            s.clear_stack();
            render_all(&s);
            render_export_modal(&s);
            show_status("Cleared My Stack");
        }
        "export-stack" => {
            let s = st.borrow();
            render_export_modal(&s);
        }
        "download-stack-sh" => {
            let stack = st.borrow().stack.clone();
            let content = export_stack_sh(&stack);
            download_text_file("install-openskill-stack.sh", &content);
            show_status("Downloaded install-openskill-stack.sh");
        }
        "download-stack-ps1" => {
            let stack = st.borrow().stack.clone();
            let content = export_stack_ps1(&stack);
            download_text_file("install-openskill-stack.ps1", &content);
            show_status("Downloaded install-openskill-stack.ps1");
        }
        "copy-text" => {
            let text = el.get_attribute("data-copy").unwrap_or_default();
            let btn = el.clone();
            spawn_local(async move {
                if copy_to_clipboard(&text).await {
                    btn.set_text_content(Some("COPIED!"));
                    show_status("Copied to clipboard");
                }
            });
        }
        "detail" => {
            let mut s = st.borrow_mut();
            s.active_scan_report = None;
            if let Some(skill) = s.find_skill(&skill_id) {
                s.active_detail_repo = Some(skill.repo.clone());
                render_skill_detail(&s, &skill);
            }
        }
        "open-url" => {
            let url = el.get_attribute("data-url").unwrap_or_default();
            spawn_local(async move {
                open_external_url(&url).await;
            });
        }
        "open-methodology" => {
            close_menu();
            let s = st.borrow();
            render_methodology_modal(&s);
        }
        "open-settings" => {
            if let Some(menu) = by_id("menu-sidebar") {
                if menu.class_list().contains("hidden") {
                    toggle_menu();
                }
            }
            focus_id("github-token-input");
        }
        "toggle-menu" => toggle_menu(),
        "save-token" => {
            let val = input_value("github-token-input");
            let saved = save_github_token(&val);
            sync_token_ui();
            show_status(if saved.is_empty() {
                "GitHub token cleared"
            } else {
                "GitHub token saved in localStorage"
            });
        }
        "clear-token" => {
            clear_github_token();
            sync_token_ui();
            show_status("GitHub token removed");
        }
        "close-detail-modal" => {
            st.borrow_mut().active_detail_repo = None;
            st.borrow_mut().active_scan_report = None;
            close_modal("skill-detail-modal");
        }
        "close-methodology-modal" => close_modal("methodology-modal"),
        "close-export-modal" => close_modal("export-modal"),
        "close-all-modals" => {
            st.borrow_mut().active_detail_repo = None;
            st.borrow_mut().active_scan_report = None;
            close_all_modals();
        }
        // Desktop-only actions
        "desktop-install" => trigger_desktop_install(st, skill_id),
        "desktop-uninstall" => trigger_desktop_uninstall(st, skill_id),
        "desktop-audit" => trigger_desktop_audit(st, skill_id),
        "desktop-open-folder" => trigger_desktop_open_folder(st, skill_id),
        _ => {}
    }
}

fn trigger_github_search(st: Rc<RefCell<StoreState>>, q: String) {
    if q.is_empty() {
        let mut s = st.borrow_mut();
        s.restore_catalog_view();
        render_all(&s);
        return;
    }
    show_status(&format!("Searching GitHub for \"{q}\" skills..."));
    let existing = st.borrow().catalog.skills.clone();
    spawn_local(async move {
        match search_github(&q, &existing).await {
            Ok(results) => {
                let count = results.len();
                let mut s = st.borrow_mut();
                s.skills = results;
                s.is_live_search = true;
                s.active_tab = ActiveTab::Catalog;
                s.category = "all".to_string();
                render_all(&s);
                show_status(&format!("Found {count} matching skill repositories on GitHub"));
            }
            Err(err) => {
                show_status(&err);
            }
        }
    });
}

fn reload_catalog(st: Rc<RefCell<StoreState>>) {
    show_status("Reloading catalog...");
    spawn_local(async move {
        match api::fetch_catalog().await {
            Ok(seed) => {
                let total = seed.skills.len();
                let mut s = st.borrow_mut();
                s.skills = seed.skills.clone();
                s.catalog = seed;
                s.is_live_search = false;
                s.sync_stack_cache();
                if s.is_desktop {
                    drop(s);
                    if let Ok(inst) = api::desktop_list_installed(None).await {
                        st.borrow_mut().installed = inst;
                    }
                    let s2 = st.borrow();
                    render_all(&s2);
                } else {
                    render_all(&s);
                }
                show_status(&format!("Reloaded Top {total} curated skills"));
            }
            Err(err) => show_status(&format!("Reload failed: {err}")),
        }
    });
}

fn trigger_desktop_install(st: Rc<RefCell<StoreState>>, repo: String) {
    let (target_id, branch) = {
        let mut s = st.borrow_mut();
        if !s.is_desktop {
            return;
        }
        s.installing_repo = Some(repo.clone());
        let br = s
            .find_skill(&repo)
            .map(|sk| sk.default_branch)
            .filter(|b| !b.is_empty());
        let tid = s.selected_target.clone();
        render_all(&s);
        (tid, br)
    };

    show_status(&format!("Installing {repo} into {target_id}..."));
    spawn_local(async move {
        let res = api::desktop_install_skill(repo.clone(), target_id, branch).await;
        let inst_list = api::desktop_list_installed(None).await.ok();
        let mut s = st.borrow_mut();
        s.installing_repo = None;
        s.install_progress = None;
        if let Some(list) = inst_list {
            s.installed = list;
        }
        match res {
            Ok(installed) => {
                s.active_scan_report = installed.security_report.clone();
                show_status(&format!("Installed {} cleanly", installed.repo));
            }
            Err(err) => {
                show_status(&format!("Install failed for {repo}: {err}"));
            }
        }
        render_all(&s);
        if let Some(active_repo) = s.active_detail_repo.clone() {
            if let Some(skill) = s.find_skill(&active_repo) {
                render_skill_detail(&s, &skill);
            }
        }
    });
}

fn trigger_desktop_uninstall(st: Rc<RefCell<StoreState>>, repo: String) {
    let target_id = {
        let s = st.borrow();
        s.find_installed(&repo)
            .map(|i| i.target_id.clone())
            .unwrap_or_else(|| s.selected_target.clone())
    };
    show_status(&format!("Uninstalling {repo}..."));
    spawn_local(async move {
        let res = api::desktop_uninstall_skill(repo.clone(), target_id).await;
        let inst_list = api::desktop_list_installed(None).await.ok();
        let mut s = st.borrow_mut();
        if let Some(list) = inst_list {
            s.installed = list;
        }
        s.active_scan_report = None;
        match res {
            Ok(_) => show_status(&format!("Uninstalled {repo}")),
            Err(err) => show_status(&format!("Uninstall failed: {err}")),
        }
        render_all(&s);
        if let Some(active_repo) = s.active_detail_repo.clone() {
            if let Some(skill) = s.find_skill(&active_repo) {
                render_skill_detail(&s, &skill);
            }
        }
    });
}

fn trigger_desktop_audit(st: Rc<RefCell<StoreState>>, repo: String) {
    let target_id = {
        let s = st.borrow();
        s.find_installed(&repo)
            .map(|i| i.target_id.clone())
            .unwrap_or_else(|| s.selected_target.clone())
    };
    show_status(&format!("Running local Rust security scan on {repo}..."));
    spawn_local(async move {
        match api::desktop_audit_installed(repo.clone(), target_id).await {
            Ok(report) => {
                let mut s = st.borrow_mut();
                let risk = report.risk_level.clone();
                let score = report.score;
                s.active_scan_report = Some(report);
                if let Some(skill) = s.find_skill(&repo) {
                    render_skill_detail(&s, &skill);
                }
                show_status(&format!(
                    "Local security scan complete: {score}/100 (Risk: {risk})"
                ));
            }
            Err(err) => show_status(&format!("Local audit failed: {err}")),
        }
    });
}

fn trigger_desktop_open_folder(st: Rc<RefCell<StoreState>>, repo: String) {
    let target_id = {
        let s = st.borrow();
        s.find_installed(&repo)
            .map(|i| i.target_id.clone())
            .unwrap_or_else(|| s.selected_target.clone())
    };
    spawn_local(async move {
        if let Err(err) = api::desktop_open_folder(repo, target_id).await {
            show_status(&format!("Failed to open folder: {err}"));
        }
    });
}
