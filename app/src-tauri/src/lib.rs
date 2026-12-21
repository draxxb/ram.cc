//! RAM Tauri shell: wires the Rust core to the React front-end.

mod cmd_accounts;
mod cmd_add;
mod cmd_browser;
mod cmd_diag;
mod cmd_io;
mod cmd_launch;
mod cmd_update;
mod cmd_vault;
mod dto;
mod state;
mod svc;
mod studio;
mod cursor;
mod skies;
mod skybox;
mod assist;
mod rogue;
mod silver;
mod transfer;
mod profile;
mod window_size;
mod follow_names;

use state::{AppState, Shared};
use std::sync::Mutex;
use tauri::Manager;

#[tauri::command]
fn glass_effect(window:tauri::WebviewWindow, mode:String)->Result<(),String>{
    use tauri::window::{Effect,EffectsBuilder,Color};
    let effect=match mode.as_str(){
        "acrylic"=>Some(Effect::Acrylic),
        "blur"=>Some(Effect::Blur),
        _=>None,
    };
    window.set_effects(None).map_err(|e|e.to_string())?;
    if let Some(e)=effect{
        window.set_effects(EffectsBuilder::new().effect(e).color(Color(15,25,45,32)).build()).map_err(|e|e.to_string())?;
    }
    Ok(())
}

pub fn run() {
    let Ok(profile) = profile::current() else {
        ram_win::window::profile_error();
        return;
    };
    let mut context = tauri::generate_context!();
    // Apply the per-install WebView path directly. The pinned runtime drops
    // data_directory when converting WindowConfig into WebviewAttributes.
    let webview = profile.webview.clone();
    if webview.is_some() {
        context.config_mut().app.windows[0].create = false;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage::<Shared>(Mutex::new(AppState::init(profile)))
        .invoke_handler(tauri::generate_handler![
            skybox::skybox,skybox::skybox_previews,skybox::skybox_panorama,
            cursor::cursor_status, cursor::set_cursor,
            assist::assist_clients, assist::assist_command, assist::assist_stop,
            glass_effect, rogue::rogue_status, rogue::rescan, rogue::clear_rogue, studio::refresh_titles, studio::player_info, studio::open_rollback, studio::edit_macro_folder, studio::save_script, studio::remove_script, studio::script_status, studio::stop_script,studio::stop_macros,
            transfer::read_legacy, transfer::apply_legacy,
            cmd_accounts::app_version,
            cmd_accounts::start_hint,
            cmd_accounts::snapshot,
            cmd_accounts::add_account,
            cmd_accounts::update_account,
            cmd_accounts::apply_preferences,
            cmd_accounts::remove_accounts,
            cmd_accounts::set_main,
            cmd_accounts::reorder_accounts,
            cmd_accounts::set_settings,
            cmd_accounts::set_graphics,
            cmd_accounts::set_limits,
            cmd_accounts::open_data_folder,
            cmd_vault::vault_status,
            cmd_vault::vault_setup_dpapi,
            cmd_vault::vault_setup_password,
            cmd_vault::vault_unlock,
            cmd_vault::vault_unlock_recovery,
            cmd_vault::vault_lock,
            cmd_vault::vault_change_password,
            cmd_vault::vault_remove,
            cmd_vault::vault_options,
            cmd_vault::vault_tick,
            cmd_vault::cookie_set,
            cmd_vault::cookie_remove,
            cmd_vault::cookie_reveal,
            cmd_launch::check_accounts,
            cmd_launch::refresh_avatars,
            cmd_launch::place_info,
            cmd_launch::launch,
            cmd_launch::follow,
            follow_names::username_suggestions,
            cmd_add::add_by_cookie,
            cmd_add::add_many,
            cmd_add::signin_start,
            cmd_add::signin_poll,
            cmd_add::signin_cancel,
            cmd_add::signin_queue_skip,
            cmd_add::signin_queue_stop,
            cmd_browser::list_browsers,
            cmd_browser::open_browser,
            cmd_browser::browser_capture,
            cmd_browser::browser_clear,
            cmd_io::import_find,
            cmd_io::import_scan,
            cmd_io::import_apply,
            cmd_io::export_accounts,
            cmd_io::clients_snapshot,
            cmd_io::close_client,
            cmd_diag::clients_minimize_all,
            cmd_diag::apply_bandwidth,
            cmd_diag::crashes_list,
            cmd_diag::crashes_clear,
            cmd_diag::crash_open_log,
            cmd_diag::crashes_export,
            cmd_diag::log_tail,
            cmd_diag::open_log_folder,
            cmd_diag::diagnostics_text,
            cmd_update::update_check,

            cmd_update::update_install,
            cmd_update::release_notes,
            cmd_update::mark_seen_version,
            cmd_update::open_url,
        ])
        .on_window_event(window_size::remember)
        .setup(move |app| {
            if let Some(dir) = webview {
                tauri::WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
                    .data_directory(dir)
                    .build()?;
            }
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(hwnd) = window.hwnd() {
                    ram_win::window::set_manager_taskbar_icon(hwnd.0 as isize);
                }
                if let Err(e) = window_size::restore(&window) {
                    if let Ok(s) = app.state::<Shared>().lock() {
                        s.log.warn(&format!("Could not restore launcher size: {e}"));
                    }
                }
                window.show()?;
            }
            cmd_diag::spawn_watcher(app.handle().clone());
            Ok(())
        })
        .build(context)
        .expect("error while building RAM")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                if let Ok(mut s) = app.state::<Shared>().lock() {
                    assist::assist_stop();
                    s.restore_client_settings();
                    s.automation.shutdown();
                    if let Err(e) = s.updates.finish() {
                        s.log.error(&format!("Update failed on exit: {e}"));
                    }
                    s.log.info("RAM exiting");
                    s.save();
                }
            }
        });
}
