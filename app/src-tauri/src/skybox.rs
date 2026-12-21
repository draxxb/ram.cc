//! Six outdoor textures only. Cache complete sky sets outside Roblox,
//! with per-build originals and a recovery journal before each replacement.
use crate::{
    cursor::{builds, replace},
    skies::{self, NAMES, PRESETS, SIZE},
    state::Shared,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::SystemTime,
};
use tauri::{AppHandle, Manager};
const DIR: &str = "PlatformContent/pc/textures/sky";
type Set = [String; 6];
type Stamps = BTreeMap<PathBuf, Vec<SystemTime>>;
static CACHE: Mutex<Stamps> = Mutex::new(BTreeMap::new());

#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Pack {
    name: String,
    ids: Set,
}
#[derive(Serialize, Deserialize, Clone, Default)]
struct Installed {
    originals: Set,
    owned: [Vec<String>; 6],
}
#[derive(Serialize, Deserialize, Default)]
struct Profile {
    selected: Option<Pack>,
    versions: BTreeMap<String, Installed>,
}
#[derive(Serialize)]
pub struct Status {
    active: Option<String>,
    builds: usize,
    pending: usize,
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}
fn file(dir: &Path, i: usize) -> PathBuf {
    dir.join(format!("sky512_{}.tex", NAMES[i]))
}
fn verify(data: &[u8]) -> bool {
    data.len() == SIZE
        && &data[..4] == b"DDS "
        && data[4..8] == 124u32.to_le_bytes()
        && data[12..16] == 1024u32.to_le_bytes()
        && data[16..20] == 1024u32.to_le_bytes()
        && data[28..32] == 11u32.to_le_bytes()
        && &data[84..88] == b"DXT1"
}
fn texture(path: &Path) -> Result<Vec<u8>, String> {
    if fs::symlink_metadata(path).map_or(true, |m| !m.is_file() || m.len() != SIZE as u64) {
        return Err("Missing or incompatible sky texture".into());
    }
    let data = fs::read(path).map_err(|e| e.to_string())?;
    if !verify(&data) {
        return Err("Unsupported sky format".into());
    }
    Ok(data)
}
fn cache(dir: &Path, data: &[u8]) -> Result<String, String> {
    if !verify(data) {
        return Err("Invalid sky face".into());
    }
    let id = hash(data);
    let path = dir.join(format!("{id}.dds"));
    if fs::read(&path).ok().as_deref() != Some(data) {
        replace(&path, data)?
    }
    Ok(id)
}
fn fetch(dir: &Path, id: &str) -> Result<Vec<u8>, String> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid sky backup ID".into());
    }
    let b = texture(&dir.join(format!("{id}.dds")))?;
    if hash(&b) != id {
        return Err("Sky backup failed verification".into());
    }
    Ok(b)
}
fn prepare(dir: &Path, p: usize, image: Option<&[u8]>) -> Result<Pack, String> {
    if image.is_some_and(|b| b.len() != skies::PANO * skies::PANO * 2) {
        return Err("Invalid panorama size".into());
    }
    let name = if image.is_some() {
        "Custom"
    } else {
        *PRESETS.get(p).ok_or("Unknown preset")?
    };
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut ids = Set::default();
    for (i, id) in ids.iter_mut().enumerate() {
        *id = cache(dir, &skies::face(i, p, image))?;
    }
    Ok(Pack {
        name: name.into(),
        ids,
    })
}
fn save(dir: &Path, profile: &Profile) -> Result<(), String> {
    replace(
        &dir.join("profile.json"),
        &serde_json::to_vec(profile).map_err(|e| e.to_string())?,
    )
}
fn read(dir: &Path) -> Result<Profile, String> {
    match fs::read(dir.join("profile.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|_| "Skybox settings are unreadable. Originals were left alone.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Profile::default()),
        Err(e) => Err(e.to_string()),
    }
}
fn stamps(path: &Path) -> Option<Vec<SystemTime>> {
    (0..6)
        .map(|i| {
            let m = fs::symlink_metadata(file(path, i)).ok()?;
            if !m.is_file() || m.len() != SIZE as u64 {
                return None;
            }
            m.modified().ok()
        })
        .collect()
}
fn change_build(
    dir: &Path,
    path: &Path,
    version: &str,
    profile: &mut Profile,
) -> Result<(), String> {
    let mut item = profile.versions.get(version).cloned().unwrap_or_default();
    let mut changes = vec![];
    for i in 0..6 {
        let dest = file(path, i);
        if dest.canonicalize().ok().as_ref() != Some(&dest) {
            return Err("Linked sky texture skipped".into());
        }
        let old = texture(&dest)?;
        let id = hash(&old);
        let ours = item.owned[i].contains(&id);
        let next = if let Some(active) = &profile.selected {
            if active.ids[i] == id {
                continue;
            }
            if !ours {
                item.originals[i] = cache(dir, &old)?;
            }
            if item.originals[i].is_empty() {
                return Err("Missing original".into());
            }
            if !item.owned[i].contains(&active.ids[i]) {
                item.owned[i].push(active.ids[i].clone());
            }
            fetch(dir, &active.ids[i])?
        } else {
            // Avoid overwriting a later user edit when restoring defaults.
            if !ours {
                continue;
            }
            fetch(dir, &item.originals[i])?
        };
        changes.push((dest, old, next));
    }
    if !changes.is_empty() {
        profile.versions.insert(version.to_owned(), item);
        save(dir, profile)?;
        for (index, (dest, old, next)) in changes.iter().enumerate() {
            if fs::read(dest).ok().as_ref() != Some(old) || replace(dest, next).is_err() {
                for (prior, original, written) in changes[..index].iter().rev() {
                    if fs::read(prior).ok().as_ref() == Some(written) {
                        let _ = replace(prior, original);
                    }
                }
                return Err("A sky texture was busy. Retrying later.".into());
            }
        }
    }
    if profile.selected.is_none() && profile.versions.remove(version).is_some() {
        save(dir, profile)?
    }
    Ok(())
}
fn sync(
    root: &Path,
    dir: &Path,
    profile: &mut Profile,
    seen: &mut Stamps,
) -> Result<Status, String> {
    let dirs = builds(root, DIR)?;
    let mut pending = 0;
    for (version, path) in &dirs {
        if profile.selected.is_none() && !profile.versions.contains_key(version) {
            continue;
        }
        if let Some(times) = stamps(path) {
            if seen.get(path) == Some(&times) {
                continue;
            }
        }
        seen.remove(path);
        match change_build(dir, path, version, profile) {
            Ok(()) => {
                if let Some(t) = stamps(path) {
                    seen.insert(path.clone(), t);
                }
            }
            Err(_) => pending += 1,
        }
    }
    Ok(Status {
        active: profile.selected.as_ref().map(|a| a.name.clone()),
        builds: dirs.len(),
        pending,
    })
}

enum Action {
    Check,
    Status,
    Restore,
    Preset(usize),
    Panorama(Vec<u8>),
}
fn run(app: &AppHandle, action: Action) -> Result<Status, String> {
    let dir = {
        let state = app.state::<Shared>();
        let s = state.lock().map_err(|_| "Manager unavailable")?;
        if s.read_only {
            return Err("Read-only data folder".into());
        }
        s.data_dir.join("skybox")
    };
    let root = ram_win::paths::local_app_data()
        .ok_or("Local Roblox folder unavailable")?
        .join("Roblox/Versions");
    let mut seen = if matches!(action, Action::Check) {
        if !dir.join("profile.json").is_file() {
            return Ok(Status {
                active: None,
                builds: 0,
                pending: 0,
            });
        }
        CACHE.try_lock().map_err(|_| "Skybox busy")?
    } else {
        CACHE.lock().map_err(|_| "Skybox unavailable")?
    };
    let mut profile = read(&dir)?;
    let selection = match action {
        Action::Preset(n) => Some(prepare(&dir, n, None)?),
        Action::Panorama(bytes) => Some(prepare(&dir, 0, Some(&bytes))?),
        Action::Restore => None,
        Action::Check | Action::Status => return sync(&root, &dir, &mut profile, &mut seen),
    };
    if selection != profile.selected {
        profile.selected = selection;
        save(&dir, &profile)?;
    }
    seen.clear();
    sync(&root, &dir, &mut profile, &mut seen)
}
pub fn check_updates(app: &AppHandle) {
    let _ = run(app, Action::Check);
}
#[tauri::command]
pub async fn skybox_previews() -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        PRESETS
            .iter()
            .enumerate()
            .map(|(i, name)| Ok((*name, skies::preview(i)?)))
            .collect()
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn skybox(app: AppHandle, choice: String) -> Result<Status, String> {
    let action = match choice.as_str() {
        "status" => Action::Status,
        "default" => Action::Restore,
        name => Action::Preset(
            PRESETS
                .iter()
                .position(|p| *p == name)
                .ok_or("Unknown skybox")?,
        ),
    };
    tauri::async_runtime::spawn_blocking(move || run(&app, action))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn skybox_panorama(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<Status, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("Expected panorama pixels".into());
    };
    if bytes.len() != skies::PANO * skies::PANO * 2 {
        return Err("Expected a 2:1 panorama".into());
    }
    let bytes = bytes.clone();
    tauri::async_runtime::spawn_blocking(move || run(&app, Action::Panorama(bytes)))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persists_across_update_and_restores_each_build() {
        let root = std::env::temp_dir().join(format!(
            "ramcc-sky-{}-{}",
            std::process::id(),
            crate::state::now()
        ));
        fs::create_dir(&root).unwrap();
        let dir = root.join("data");
        let install = |v: &str, seed: u8| {
            let base = root.join(v);
            let path = base.join(DIR);
            fs::create_dir_all(&path).unwrap();
            fs::write(base.join("RobloxPlayerBeta.exe"), []).unwrap();
            for i in 0..6 {
                let mut bytes = if let Some(source) = std::env::var_os("RAMCC_SKY_FIXTURE") {
                    texture(&file(Path::new(&source), i)).unwrap()
                } else {
                    skies::face(i, 0, None)
                };
                bytes[128] = seed;
                fs::write(file(&path, i), bytes).unwrap();
            }
            path
        };
        let ids =
            |p: &Path| -> Set { std::array::from_fn(|i| hash(&texture(&file(p, i)).unwrap())) };
        let a = install("version-a", 11);
        let original = ids(&a);
        let first = prepare(&dir, 2, None).unwrap();
        let mut profile = Profile {
            selected: Some(first.clone()),
            ..Default::default()
        };
        save(&dir, &profile).unwrap();
        let mut stamps = Stamps::new();
        assert_eq!(
            sync(&root, &dir, &mut profile, &mut stamps)
                .unwrap()
                .pending,
            0
        );
        assert_eq!(ids(&a), first.ids);
        let b = install("version-b", 21);
        let update = ids(&b);
        let last = texture(&file(&b, 5)).unwrap();
        fs::write(file(&b, 5), b"partial update").unwrap();
        let mut p = read(&dir).unwrap();
        assert_eq!(sync(&root, &dir, &mut p, &mut stamps).unwrap().pending, 1);
        for i in 0..5 {
            assert_eq!(hash(&texture(&file(&b, i)).unwrap()), update[i]);
        }
        fs::write(file(&b, 5), last).unwrap();
        assert_eq!(sync(&root, &dir, &mut p, &mut stamps).unwrap().pending, 0);
        assert_eq!(ids(&b), first.ids);
        let second = prepare(&dir, 0, Some(&vec![100; skies::PANO * skies::PANO * 2])).unwrap();
        p.selected = Some(second.clone());
        save(&dir, &p).unwrap();
        stamps.clear();
        sync(&root, &dir, &mut p, &mut stamps).unwrap();
        assert_eq!(ids(&a), second.ids);
        assert_eq!(ids(&b), second.ids);
        p.selected = None;
        save(&dir, &p).unwrap();
        stamps.clear();
        sync(&root, &dir, &mut p, &mut stamps).unwrap();
        assert_eq!(ids(&a), original);
        assert_eq!(ids(&b), update);
        assert!(read(&dir).unwrap().versions.is_empty());
        fs::remove_dir_all(&root).unwrap();
    }
}
