//! Account list, editing and settings commands.

use crate::dto::{self, AccountPatch, AccountView, Snapshot};
use crate::state::{now, Shared};
use ram_core::model::{Account, AccountId, Settings};
use ram_core::signin;
use tauri::State;

fn lock<'a>(state: &'a State<'_, Shared>) -> Result<std::sync::MutexGuard<'a, crate::state::AppState>, String> {
    state.lock().map_err(|_| "application state is unavailable".to_string())
}

#[tauri::command]
pub fn snapshot(state: State<'_, Shared>) -> Result<Snapshot, String> {
    let s = lock(&state)?;
    Ok(dto::snapshot(&s))
}

#[tauri::command]
pub fn add_account(state: State<'_, Shared>, username: String, alias: String) -> Result<AccountView, String> {
    let name = username.trim();
    if name.len() < 3 || name.len() > 20 || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Usernames are 3–20 letters, digits or underscores.".into());
    }
    let mut s = lock(&state)?;
    if s.store.accounts.iter().any(|a| a.username.eq_ignore_ascii_case(name)) {
        return Err("That account is already in the list.".into());
    }
    let id = s.store.alloc_id();
    let mut account = Account { id, username: name.to_string(), alias: alias.trim().to_string(), created: now(), ..Default::default() };
    signin::require_fresh_sign_in(&mut account.sign_in);
    account.sign_in.detail = "Add a cookie, or open the browser and sign in.".into();
    s.store.accounts.push(account);
    s.save();
    dto::account_view(&s, id).ok_or_else(|| "account not found".into())
}

#[tauri::command]
pub fn update_account(state: State<'_, Shared>, patch: AccountPatch) -> Result<AccountView, String> {
    let mut s = lock(&state)?;
    {
        let a = s.store.account_mut(patch.id).ok_or("account not found")?;
        if let Some(v) = patch.alias {
            a.alias = v.trim().to_string();
        }
        if let Some(v) = patch.group {
            a.group = v.trim().to_string();
        }
        if let Some(v) = patch.tags {
            a.tags = v.into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
        }
        if let Some(v) = patch.notes {
            a.notes = v;
        }
        if let Some(v) = patch.stop_macros_on_exit { a.stop_macros_on_exit=v; }
        if let Some(v) = patch.hud_reads {
            a.hud_reads = v;
        }
        if let Some(v) = patch.counter_display {
            a.counter_display = v;
        }
        if let Some(v) = patch.favorite {
            a.favorite = v;
        }
        if let Some(v) = patch.full_quality {
            a.full_quality = v;
        }
        if patch.clear_fps_cap {
            a.fps_cap = None;
        } else if let Some(v) = patch.fps_cap {
            a.fps_cap = Some(v.clamp(5, 360));
        }
    }
    if patch.hud_reads.is_some() {
        crate::rogue::reset_account(&mut s, patch.id);
    }
    s.save();
    dto::account_view(&s, patch.id).ok_or_else(|| "account not found".into())
}

// Only preferences that are safe to share. Identity, secrets and scripts are
// deliberately absent from the patch.
#[derive(Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedPreferences {
    lives: Option<bool>,
    days: Option<bool>,
    silver: Option<bool>,
    counter_display: Option<ram_core::model::CounterDisplay>,
    stop_macros_on_exit: Option<bool>,
    full_quality: Option<bool>,
}

fn edit_preferences(accounts: &mut [Account], ids: &[AccountId], patch: &SharedPreferences) -> Result<Vec<AccountId>, String> {
    let chosen: std::collections::HashSet<_> = ids.iter().copied().collect();
    if chosen.is_empty() || accounts.iter().filter(|a| chosen.contains(&a.id)).count() != chosen.len() {
        return Err("The account list changed. Review your selection and try again.".into());
    }
    let mut reset = Vec::new();
    for a in accounts.iter_mut().filter(|a| chosen.contains(&a.id)) {
        let before = a.hud_reads;
        if let Some(v) = patch.lives { a.hud_reads.lives = v; }
        if let Some(v) = patch.days { a.hud_reads.days = v; }
        if let Some(v) = patch.silver { a.hud_reads.silver = v; }
        if let Some(v) = &patch.counter_display { a.counter_display = v.clone(); }
        if let Some(v) = patch.stop_macros_on_exit { a.stop_macros_on_exit = v; }
        if let Some(v) = patch.full_quality { a.full_quality = v; }
        if before != a.hud_reads { reset.push(a.id); }
    }
    Ok(reset)
}

#[tauri::command]
pub fn apply_preferences(state: State<'_, Shared>, ids: Vec<AccountId>, patch: SharedPreferences) -> Result<(), String> {
    let mut s = lock(&state)?;
    if s.read_only { return Err("This profile is read-only.".into()); }
    let mut next = s.store.clone();
    let reset = edit_preferences(&mut next.accounts, &ids, &patch)?;
    next.links = s.clients.links().to_vec();
    s.store_file.save(&next).map_err(|e| format!("Unable to save preferences: {e}"))?;
    s.store = next;
    for id in reset { crate::rogue::reset_account(&mut s, id); }
    Ok(())
}

#[test]
fn shared_settings_only_touch_selected_accounts_and_fields() {
    let mut accounts: Vec<Account> = (1..=3).map(|id| Account { id, ..Default::default() }).collect();
    let before = accounts.clone();
    let silver = !accounts[0].hud_reads.silver;
    let patch = SharedPreferences { silver: Some(silver), stop_macros_on_exit: Some(true), ..Default::default() };
    assert!(edit_preferences(&mut accounts, &[1, 4], &patch).is_err());
    assert_eq!(accounts, before);
    assert_eq!(edit_preferences(&mut accounts, &[3, 1, 1], &patch).unwrap(), vec![1, 3]);
    let mut expected = before;
    for i in [0, 2] {
        expected[i].hud_reads.silver = silver;
        expected[i].stop_macros_on_exit = true;
    }
    assert_eq!(accounts, expected);
    assert!(edit_preferences(&mut accounts, &[1], &patch).unwrap().is_empty());
}

#[tauri::command]
pub fn remove_accounts(state: State<'_, Shared>, ids: Vec<AccountId>) -> Result<(), String> {
    let mut s = lock(&state)?;
    for id in &ids {
        let _ = s.vault.remove_secret(*id);
        let _ = s.vault.remove_password(*id);
        s.clients.forget_account(*id);
          s.store.scripts.retain(|p| p.account != *id);
          s.store.macro_folders.retain(|f| f.account != *id);
          s.automation.remove_account(*id);
        if s.store.is_main(*id) {
            s.store.main_account = None;
        }
    }
    s.store.accounts.retain(|a| !ids.contains(&a.id));
    s.store.recent.retain(|r| !ids.contains(&r.account));
    s.save();
    Ok(())
}

#[tauri::command]
pub fn set_main(state: State<'_, Shared>, id: Option<AccountId>) -> Result<(), String> {
    let mut s = lock(&state)?;
    if let Some(id) = id {
        if s.store.account(id).is_none() {
            return Err("account not found".into());
        }
    }
    s.store.main_account = id;
    s.save();
    Ok(())
}

#[tauri::command]
pub fn reorder_accounts(state: State<'_, Shared>, ids: Vec<AccountId>) -> Result<(), String> {
    let mut s = lock(&state)?;
    let mut ordered: Vec<Account> = Vec::with_capacity(s.store.accounts.len());
    for id in &ids {
        if let Some(pos) = s.store.accounts.iter().position(|a| a.id == *id) {
            ordered.push(s.store.accounts.remove(pos));
        }
    }
    let rest = std::mem::take(&mut s.store.accounts);
    ordered.extend(rest);
    s.store.accounts = ordered;
    s.save();
    Ok(())
}

#[tauri::command]
pub fn set_settings(state: State<'_, Shared>, settings: Settings) -> Result<Settings, String> {
    let mut s = lock(&state)?;
    let multi_changed = s.store.settings.multi_instance != settings.multi_instance;
    if s.store.settings.rogue_enabled!=settings.rogue_enabled || s.store.settings.rogue_once!=settings.rogue_once || s.store.settings.rogue_interval!=settings.rogue_interval{
        crate::rogue::reset_tracking(&mut s);
    }
    let count=settings.max_recent.clamp(1,50);
    s.store.recent_places.truncate(count);
    s.store.settings = settings;
    if multi_changed {
        s.apply_multi_instance();
    }
    s.save();
    Ok(s.store.settings.clone())
}

#[tauri::command]
pub fn set_graphics(state: State<'_, Shared>, graphics: ram_core::client_settings::GraphicsSettings) -> Result<ram_core::client_settings::GraphicsSettings, String> {
    ram_core::client_settings::validate_custom(&graphics.custom_flags)?;
    let mut s = lock(&state)?;
    let mut g = graphics;
    g.fps_cap = ram_core::client_settings::clamp_fps(g.fps_cap);
    s.store.graphics = g;
    s.save();
    Ok(s.store.graphics.clone())
}

/// Saves the client limits. The bandwidth limit is a system QoS policy and
/// is applied separately (`apply_bandwidth`), because it needs an
/// administrator prompt.
#[tauri::command]
pub fn set_limits(state: State<'_, Shared>, limits: ram_core::model::LimitSettings) -> Result<ram_core::model::LimitSettings, String> {
    let mut s = lock(&state)?;
    let mut l = limits;
    l.cpu_limit_percent = l.cpu_limit_percent.min(100);
    l.trim_every_min = l.trim_every_min.min(720);
    l.tiny_width = l.tiny_width.clamp(160, 1920);
    l.tiny_height = l.tiny_height.clamp(120, 1080);
    // The stored bandwidth value changes only through apply_bandwidth.
    l.bandwidth_kbps = s.store.limits.bandwidth_kbps;
    s.store.limits = l;
    s.save();
    Ok(s.store.limits.clone())
}

#[tauri::command]
pub fn open_data_folder(app: tauri::AppHandle, state: State<'_, Shared>) -> Result<String, String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = {
        let s = lock(&state)?;
        s.data_dir.display().to_string()
    };
    app.opener().open_path(&dir, None::<&str>).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Development hook: `RAM_START_VIEW` picks the initial view and
/// `RAM_SELECT_FIRST` selects the first account, so screenshots need no
/// simulated input. Both are empty in normal use.
#[tauri::command]
pub fn start_hint() -> (String, bool, String) {
    (
        std::env::var("RAM_START_VIEW").unwrap_or_default(),
        std::env::var("RAM_SELECT_FIRST").map(|v| v == "1").unwrap_or(false),
        std::env::var("RAM_START_DIALOG").unwrap_or_default(),
    )
}
