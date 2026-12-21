//! Reads only UI and launch preferences. AccountData stays in RAM's import dialog.
use crate::state::Shared;
use ram_core::model::{Game, Store};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use tauri::State;

#[derive(Default, Serialize, Debug)]
pub struct Legacy {
    path: String,
    limit: Option<usize>,
    delay: Option<u32>,
    multi: Option<bool>,
    hide: Option<bool>,
    place: Option<String>,
    follow: Option<String>,
    fps: Option<u32>,
    games: Vec<Game>,
    skipped: usize,
}
fn parse(text: &str) -> Legacy {
    let mut general = false;
    let mut fields = HashMap::new();
    let mut data = Legacy::default();
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.starts_with('[') {
            general = line.eq_ignore_ascii_case("[general]");
            continue;
        }
        if !general || line.starts_with([';', '#']) {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            match k.trim().to_ascii_lowercase().as_str() {
                key @ ("maxrecentgames" | "accountjoindelayms" | "accountjoindelay"
                | "enablemultirbx" | "hideusernames" | "savedplaceid"
                | "savedfollowuser" | "unlockfps" | "maxfpsvalue") => {
                    fields.insert(key.to_owned(), v.trim());
                }
                _ => data.skipped += 1,
            }
        }
    }
    let get = |k: &str| fields.get(k).copied().unwrap_or("");
    let number = |k: &str| get(k).parse::<u32>().ok();
    let flag = |k: &str| get(k).to_lowercase().parse::<bool>().ok();
    data.delay = number("accountjoindelayms")
        .map(|ms| ms.saturating_add(500) / 1000)
        .or_else(|| number("accountjoindelay"))
        .map(|v| v.min(120));
    data.limit = number("maxrecentgames").map(|n| n.clamp(1, 50) as usize);
    data.multi = flag("enablemultirbx");
    data.hide = flag("hideusernames");
    data.place = get("savedplaceid")
        .parse::<u64>()
        .ok()
        .filter(|v| *v > 0 && *v <= 9007199254740991)
        .map(|v| v.to_string());
    let f = get("savedfollowuser");
    if (3..=20).contains(&f.len()) && f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        data.follow = Some(f.into())
    }
    if flag("unlockfps") == Some(true) {
        data.fps = number("maxfpsvalue").filter(|v| *v > 0)
    }
    data
}
fn read_file(p: &Path) -> Result<String, String> {
    if !p.is_file() || fs::metadata(p).map_err(|e| e.to_string())?.len() > 8_388_608 {
        return Err("Choose a settings file under 8 MB.".into());
    }
    let bytes = fs::read(p).map_err(|e| e.to_string())?;
    if bytes.starts_with(&[255, 254]) {
        Ok(String::from_utf16_lossy(
            &bytes[2..]
                .chunks_exact(2)
                .map(|x| u16::from_le_bytes([x[0], x[1]]))
                .collect::<Vec<_>>(),
        ))
    } else {
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
fn read(path: PathBuf) -> Result<Legacy, String> {
    if !path.is_absolute()
        || path.to_string_lossy().starts_with(r"\\")
        || !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("ini"))
    {
        return Err("Choose a local RAMSettings.ini file.".into());
    }
    let mut data = parse(&read_file(&path)?);
    data.path = path.display().to_string();
    if let Ok(raw) = read_file(&path.with_file_name("RecentGames.json")) {
        if let Ok(serde_json::Value::Array(list)) = serde_json::from_str(&raw) {
            for row in list.into_iter().take(100) {
                let d = &row["Details"];
                let Some(place_id) = d["placeId"]
                    .as_u64()
                    .or_else(|| d["placeId"].as_str()?.parse().ok())
                else {
                    continue;
                };
                if place_id == 0
                    || place_id > 9007199254740991
                    || data.games.iter().any(|g| g.place_id == place_id)
                {
                    continue;
                }
                let name = d["name"]
                    .as_str()
                    .or_else(|| d["filteredName"].as_str())
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(100)
                    .collect::<String>();
                let name = if name.eq_ignore_ascii_case("unknown") {
                    String::new()
                } else {
                    name
                };
                data.games.push(Game {
                    place_id,
                    name,
                    pinned: true,
                    ..Default::default()
                });
            }
        }
    }
    Ok(data)
}
#[tauri::command]
pub fn read_legacy(path: Option<String>) -> Result<Option<Legacy>, String> {
    if let Some(p) = path {
        return read(PathBuf::from(p)).map(Some);
    }
    for source in ["USERPROFILE", "OneDrive"] {
        if let Some(home) = std::env::var_os(source) {
            for root in ["Desktop", "Documents", "Downloads"] {
                for folder in ["account manager", "Roblox Account Manager", "RAM", ""] {
                    let p = PathBuf::from(&home)
                        .join(root)
                        .join(folder)
                        .join("RAMSettings.ini");
                    if p.is_file() {
                        return read(p).map(Some);
                    }
                }
            }
        }
    }
    Ok(None)
}
fn merge(s: &mut Store, data: Legacy, keys: &[String]) {
    let has = |key: &str| keys.iter().any(|k| k == key);
    let prefs = &mut s.settings;
    if has("delay") {
        if let Some(n) = data.delay {
            prefs.launch_spacing_secs = n
        }
    }
    if has("multi") {
        if let Some(b) = data.multi {
            prefs.multi_instance = b
        }
    }
    if has("hide") {
        if let Some(b) = data.hide {
            prefs.hide_usernames = b
        }
    }
    if has("place") {
        if let Some(v) = data.place {
            prefs.saved_place = v
        }
    }
    if has("follow") {
        if let Some(v) = data.follow {
            prefs.saved_follow = v
        }
    }
    if has("fps") {
        if let Some(n) = data.fps {
            s.graphics.enabled = true;
            s.graphics.fps_cap = ram_core::client_settings::clamp_fps(n)
        }
    }
    if has("limit") {
        s.settings.max_recent = data.limit.unwrap_or(s.settings.max_recent)
    }
    if has("games") {
        for game in data.games {
            if !s.recent_places.contains(&game.place_id) {
                s.recent_places.push(game.place_id)
            }
            if let Some(g) = s.games.iter_mut().find(|g| g.place_id == game.place_id) {
                g.pinned = true
            } else {
                s.games.push(game)
            }
        }
    }
    s.recent_places.truncate(s.settings.max_recent.clamp(1, 50));
}
pub fn seed_games(s: &mut Store) {
    if let Ok(Some(d)) = read_legacy(None) {
        merge(s, d, &["games".into(), "limit".into()]);
    }
}
#[tauri::command]
pub fn apply_legacy(
    state: State<'_, Shared>,
    path: String,
    keys: Vec<String>,
) -> Result<(), String> {
    let data = read(PathBuf::from(path))?;
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    if s.read_only {
        return Err("Store is read-only.".into());
    }
    let mut next = s.store.clone();
    merge(&mut next, data, &keys);
    s.store_file.save(&next).map_err(|e| e.to_string())?;
    let multi = next.settings.multi_instance != s.store.settings.multi_instance;
    s.store = next;
    if multi {
        s.apply_multi_instance()
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_only_checked_items() {
        let l=parse("\u{feff}[General]\nAccountJoinDelay=8\nAccountJoinDelayMS=14000\nSavedPlaceId=123456\nEnableMultiRbx=False\nHideUsernames=true\nMaxFPSValue=3\nUnlockFPS=True\n[WebServer]\nHideUsernames=false\nAllowGetCookie=True");
        assert_eq!(l.hide, Some(true));
        assert_eq!(l.multi, Some(false));
        let mut s = Store::default();
        merge(&mut s, l, &["delay".into(), "fps".into(), "place".into()]);
        assert_eq!(s.settings.launch_spacing_secs, 14);
        assert_eq!(s.settings.saved_place, "123456");
        assert!(!s.settings.hide_usernames);
        assert!(s.settings.multi_instance);
        assert_eq!(s.graphics.fps_cap, 5);
        assert!(s.scripts.is_empty());
    }
    #[test]
    fn recent_games_keep_launch_order() {
        let mut s = Store::default();
        s.settings.max_recent = 2;
        for id in [5, 10, 5, 20] {
            s.remember_place(id)
        }
        assert_eq!(s.recent_places, vec![20, 5]);
    }
    #[test]
    fn preview_if_available() {
        if let Ok(p) = std::env::var("GLASS_TEST_INI") {
            let l = read(p.into()).unwrap();
            println!("Legacy preview: {} recent places, delay {:?}, FPS {:?}, multi {:?}, place {}, follow {}",l.games.len(),l.delay,l.fps,l.multi,l.place.is_some(),l.follow.is_some());
            assert!(l.delay.is_some() && l.place.is_some());
            let mut s = Store::default();
            merge(&mut s, l, &["games".into(), "limit".into()]);
            assert!(!s.recent_places.is_empty());
            assert!(s
                .recent_places
                .iter()
                .all(|id| s.games.iter().any(|g| g.place_id == *id)));
        }
    }
}
