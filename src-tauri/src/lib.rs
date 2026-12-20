mod accounts;
mod citations;
mod cloud;
mod compile;
mod db;
mod drive;
mod editor;
mod fonts;
mod git;
mod packages;
mod system;
mod templates;

use tauri::Manager;

use cloud::linked_sync::background::BackgroundSync;
use cloud::linked_sync::locks::SyncLocks;
use cloud::socket::WsState;
use compile::live::LiveState;
use db::Store;
use drive::workspace::load_settings;
use editor::lsp::LspState;

pub(crate) fn join_path(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{}/{}", parent.trim_end_matches('/'), name)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, arguments, folder| {
            system::tray::show_main_window(app);
            system::opened_files::request(app, system::opened_files::from_arguments(&arguments, std::path::Path::new(&folder)));
        }));
    }
    builder
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![system::tray::HIDDEN_ARGUMENT]),
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(system::quick_capture::plugin())
        .setup(|app| {
            let store = Store::open(app.handle())?;
            let mut settings = load_settings(app.handle(), &store)?;
            accounts::saved::activate(&store, &mut settings)?;
            let just_updated = system::updates::take_restart_marker(&store, &mut settings)?;
            app.manage(store);
            fonts::user::connect(app.handle());
            cloud::mirror::start(app.handle());
            packages::server::connect(app.handle());
            compile::tectonic::connect(app.handle());
            app.state::<BackgroundSync>().set_enabled(app.handle(), settings.background_sync);
            system::tray::start(app.handle(), settings.keep_in_tray, settings.minimize_on_close, !just_updated);
            system::quick_capture::start(app.handle(), settings.quick_capture);
            compile::cache::spawn_eviction()?;
            let handle = app.handle().clone();
            std::thread::spawn(move || git::context::remove_unused_caches(&handle));
            #[cfg(target_os = "macos")]
            system::app_menu::install(app.handle())?;
            let arguments: Vec<String> = std::env::args().collect();
            let current_folder = std::env::current_dir().unwrap_or_default();
            system::opened_files::request(app.handle(), system::opened_files::from_arguments(&arguments, &current_folder));
            Ok(())
        })
        .manage(LspState::default())
        .manage(LiveState::default())
        .manage(WsState::default())
        .manage(SyncLocks::default())
        .manage(BackgroundSync::default())
        .manage(system::tray::TrayState::default())
        .manage(cloud::mirror::MirrorState::default())
        .manage(system::opened_files::OpenedFiles::default())
        .manage(system::updates::PendingUpdate::default())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && system::tray::hides_on_close(window.app_handle()) {
                    api.prevent_close();
                    let _ = window.hide();
                } else if window.label() == "main" && system::tray::minimizes_on_close(window) {
                    api.prevent_close();
                    let _ = window.minimize();
                }
            }
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                if let Some(state) = window.app_handle().try_state::<LspState>() {
                    state.stop();
                }
                if let Some(preview) = window.app_handle().get_webview_window("preview") {
                    let _ = preview.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            system::settings::app_info,
            drive::drawings::create_drawing_entry,
            drive::drawings::read_drawing,
            drive::drawings::save_drawing,
            drive::drawings::read_scene_file,
            drive::tags::device_tags,
            drive::tags::device_tag_create,
            drive::tags::device_tag_update,
            drive::tags::device_tag_delete,
            drive::tags::device_tag_set,
            system::backup::create_backup,
            cloud::mirror::mirror_status,
            cloud::mirror::set_mirror_folder,
            cloud::mirror::run_mirror_now,
            citations::library::device_references,
            citations::library::device_reference_add,
            citations::library::device_reference_lookup,
            citations::library::device_reference_update,
            citations::library::device_references_remove,
            citations::library::device_collection_create,
            citations::library::device_collection_rename,
            citations::library::device_collection_delete,
            citations::library::device_collection_membership,
            citations::library::device_references_preview_import,
            citations::library::device_references_apply_import,
            citations::library::device_references_export,
            accounts::saved::cloud_saved_accounts,
            accounts::saved::cloud_switch_account,
            accounts::saved::cloud_forget_account,
            fonts::user::list_user_fonts,
            fonts::google::google_fonts_search,
            fonts::google::google_fonts_install,
            fonts::user::add_user_fonts,
            fonts::user::remove_user_fonts,
            fonts::user::user_fonts_folder,
            cloud::links::cloud_download_font,
            citations::export::save_bibliography_file,
            drive::drawings::read_drawing_library,
            drive::drawings::save_drawing_library,
            system::settings::get_settings,
            system::settings::update_settings,
            compile::tectonic::commands::latex_engine_status,
            compile::tectonic::commands::install_latex_engine,
            compile::tectonic::commands::remove_latex_engine,
            system::tray::system_options,
            system::opened_files::take_opened_files,
            system::tray::set_keep_in_tray,
            system::tray::set_minimize_on_close,
            system::tray::set_launch_at_login,
            system::quick_capture::set_quick_capture,
            system::quick_capture::quick_capture_enabled,
            system::quick_capture::save_quick_note,
            system::updates::check_for_update,
            system::updates::download_update,
            system::updates::install_update,
            system::updates::automatic_update_checks,
            system::updates::set_automatic_update_checks,
            drive::entries::browse_workspace,
            drive::entries::create_folder_entry,
            drive::entries::create_document_entry,
            drive::entries::create_project_entry,
            drive::zip_import::import_zip_project,
            drive::zip_import::documents::import_document_project,
            drive::zip_import::dropped::import_dropped,
            drive::search::search_entries,
            drive::search::search_text,
            drive::find_in_files::find_in_files,
            drive::entries::rename_entry,
            drive::entries::move_entry,
            drive::entries::duplicate_entry,
            drive::entries::absolute_path,
            drive::entries::delete_entry,
            drive::entries::upload_entry,
            drive::targets::target_info,
            drive::targets::read_target_file,
            drive::targets::write_target_file,
            drive::targets::write_target_bytes,
            drive::targets::merge_texts,
            drive::targets::set_target_entrypoint,
            drive::target_entries::rename_target_entry,
            drive::target_entries::delete_target_entries,
            templates::index::list_templates,
            templates::create::create_from_template,
            templates::layout::template_layout,
            templates::server::list_server_templates,
            templates::server::server_template_thumbnail,
            packages::server::list_server_packages,
            packages::server::publish_server_package,
            packages::local::local_package_info,
            packages::local::install_local_package,
            packages::local::remove_local_package,
            packages::local::listing::list_local_packages,
            packages::local::listing::local_packages_folder,
            git::account_commands::git_accounts,
            git::account_commands::git_connect,
            git::account_commands::git_disconnect,
            git::commands::git_scan_host_key,
            git::ssh_key::git_ssh_key,
            git::ssh_key::git_create_ssh_key,
            git::ssh_key::git_delete_ssh_key,
            git::commands::git_link_status,
            git::commands::git_linked_projects,
            git::commands::git_preview_link,
            git::commands::git_create_link,
            git::commands::git_update_link,
            git::commands::git_delete_link,
            git::commands::git_changes,
            git::commands::git_pull,
            git::commands::git_push,
            git::commands::git_preview_import,
            git::commands::git_import_project,
            citations::commands::citation_lookup,
            citations::commands::citation_files,
            citations::commands::citation_add,
            citations::commands::citation_add_items,
            citations::commands::zotero_status,
            citations::commands::zotero_connect,
            citations::commands::zotero_disconnect,
            citations::commands::zotero_libraries,
            citations::commands::zotero_collections,
            citations::commands::citation_syncs,
            citations::commands::citation_sync_create,
            citations::commands::citation_sync_run,
            citations::commands::citation_sync_delete,
            compile::live::commands::live_open,
            compile::live::commands::live_compile,
            compile::live::commands::live_view,
            compile::live::commands::live_close,
            compile::live::commands::live_cursor,
            compile::live::commands::live_click,
            compile::live::commands::live_caret,
            compile::live::commands::live_marks,
            drive::targets::export_target,
            drive::entries::set_folder_color,
            drive::shortcuts::list_shortcuts,
            drive::shortcuts::add_shortcut,
            drive::shortcuts::remove_shortcut,
            drive::viewer::read_pdf,
            accounts::spaces::cloud_list_spaces,
            accounts::spaces::cloud_set_space,
            drive::resources::pandoc_version,
            drive::resources::pandoc_import,
            drive::targets::render_target_png,
            drive::resources::thumbnail,
            drive::resources::read_image,
            drive::resources::clear_thumbnails,
            drive::resources::get_cloud_cache,
            drive::resources::save_cloud_cache,
            drive::resources::list_assets,
            drive::resources::list_resources,
            drive::resources::list_font_families,
            drive::resources::import_assets,
            drive::resources::delete_asset,
            drive::resources::import_into_target,
            drive::resources::import_into_folder,
            editor::commands::lsp_start,
            editor::commands::lsp_send,
            editor::commands::lsp_stop,
            editor::commands::lsp_running,
            accounts::commands::cloud_check_compatibility,
            accounts::commands::cloud_login,
            accounts::commands::cloud_logout,
            accounts::commands::cloud_account,
            accounts::commands::cloud_ws_start,
            accounts::commands::cloud_ws_stop,
            accounts::commands::cloud_ws_status,
            cloud::drive::cloud_list_projects,
            cloud::drive::cloud_list_folders,
            cloud::drive::cloud_create_folder,
            cloud::drive::cloud_rename_folder,
            cloud::drive::cloud_move_folder,
            cloud::drive::cloud_delete_folder,
            cloud::drive::cloud_set_folder_color,
            cloud::drive::cloud_move_project,
            cloud::drive::cloud_move_document,
            cloud::drive::cloud_list_documents,
            cloud::drive::cloud_list_shared,
            cloud::drive::cloud_list_files,
            cloud::drive::cloud_download_file,
            cloud::drive::cloud_delete_file,
            cloud::drive::cloud_upload_file,
            cloud::drive::cloud_rename_file,
            cloud::drive::cloud_move_file,
            cloud::links::cloud_download_document,
            cloud::drive::cloud_delete_document,
            cloud::linked_sync::commands::cloud_sync_document,
            cloud::links::cloud_review_request,
            cloud::library::cloud_stars,
            cloud::library::cloud_set_star,
            cloud::library::cloud_trash,
            cloud::library::cloud_restore_trash_entry,
            cloud::library::cloud_delete_trash_entry,
            cloud::library::cloud_empty_trash,
            cloud::library::cloud_search_text,
            cloud::library::cloud_storage,
            cloud::library::cloud_themes,
            cloud::sharing::cloud_share_info,
            cloud::sharing::cloud_collaborators,
            cloud::sharing::cloud_invite,
            cloud::sharing::cloud_remove_collaborator,
            cloud::sharing::cloud_link_status,
            cloud::sharing::cloud_save_link,
            accounts::commands::cloud_sign_in_url,
            cloud::links::cloud_user_avatar,
            cloud::links::cloud_room_id,
            cloud::linked_sync::commands::cloud_resolve_document,
            cloud::links::cloud_document_link,
            cloud::links::cloud_linked_documents,
            cloud::links::cloud_linked_projects,
            cloud::links::cloud_unlink_document,
            cloud::links::cloud_create_document,
            cloud::links::cloud_create_project,
            cloud::links::cloud_new_document,
            cloud::links::cloud_new_drawing,
            cloud::links::cloud_delete_project,
            cloud::links::cloud_clone_project,
            cloud::linked_sync::commands::cloud_link_project,
            cloud::links::cloud_unlink_project,
            cloud::linked_sync::commands::cloud_set_open_item,
            cloud::linked_sync::commands::cloud_push,
            cloud::linked_sync::commands::cloud_pull,
            cloud::linked_sync::commands::cloud_sync,
            cloud::linked_sync::commands::cloud_resolve_conflicts,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(handle_run_event);
}

#[cfg(target_os = "macos")]
fn handle_run_event(app: &tauri::AppHandle, event: tauri::RunEvent) {
    match event {
        tauri::RunEvent::Reopen { .. } => system::tray::show_main_window(app),
        tauri::RunEvent::Opened { urls } => {
            let files = urls.into_iter().filter_map(|url| url.to_file_path().ok()).collect();
            system::opened_files::request(app, files);
        }
        _ => {}
    }
}

#[cfg(not(target_os = "macos"))]
fn handle_run_event(_app: &tauri::AppHandle, _event: tauri::RunEvent) {}
