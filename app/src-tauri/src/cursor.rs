//! Local, reversible overrides for the standard Roblox mouse arrows.
//! Only fixed texture names in installed player builds are writable.
use crate::state::Shared;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager};

static LOCK: Mutex<()> = Mutex::new(());
const NAMES: [&str; 2] = ["ArrowCursor.png", "ArrowFarCursor.png"];
const TEXTURES: &str = "content/textures/Cursors/KeyboardMouse";
const MAX: usize = 65536;
#[derive(Default, Serialize, Deserialize)]
struct Profile {
    selected: Option<Vec<u8>>,
    originals: BTreeMap<String, Vec<u8>>,
    // Keep prior overrides until all installations have accepted an update.
    previous: Vec<Vec<u8>>,
}
#[derive(Serialize)]
pub struct Status {
    selected: Option<Vec<u8>>,
    builds: usize,
    pending: usize,
}

fn validate(data: &[u8]) -> Result<(), String> {
    if data.len() > MAX {
        return Err("Cursor PNG is too large".into());
    }
    let mut reader =
        png::Decoder::new_with_limits(Cursor::new(data), png::Limits { bytes: 1024 * 1024 })
            .read_info()
            .map_err(|_| "Invalid PNG")?;
    let info = reader.info();
    if info.width != 64 || info.height != 64 || info.animation_control.is_some() {
        return Err("Expected a single 64 × 64 cursor image".into());
    }
    let mut pixels = vec![
        0;
        reader
            .output_buffer_size()
            .filter(|n| *n <= MAX)
            .ok_or("Invalid PNG size")?
    ];
    reader
        .next_frame(&mut pixels)
        .map_err(|_| "Incomplete PNG")?;
    Ok(())
}

fn replace(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("ramcc-{}-tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = file.write_all(data).and_then(|_| file.sync_all());
    drop(file);
    if let Err(e) = result.and_then(|_| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(tmp);
        return Err(format!("Could not update cursor. {e}"));
    }
    Ok(())
}
fn read_profile(path: &Path) -> Result<Profile, String> {
    match fs::read(path) {
        Ok(b) => serde_json::from_slice(&b)
            .map_err(|_| "Cursor backup unreadable. No textures changed.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Profile::default()),
        Err(e) => Err(e.to_string()),
    }
}
fn persist(path: &Path, p: &Profile) -> Result<(), String> {
    replace(path, &serde_json::to_vec(p).map_err(|e| e.to_string())?)
}

fn builds(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    if !root.try_exists().map_err(|e| e.to_string())? {
        return Ok(vec![]);
    }
    let base = root.canonicalize().map_err(|e| e.to_string())?;
    let mut result = vec![];
    for entry in fs::read_dir(&base).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("version-")
            || !name.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'-')
        {
            continue;
        }
        let build = entry.path();
        if !build.join("RobloxPlayerBeta.exe").is_file() {
            continue;
        }
        let dir = build.join(TEXTURES);
        if !dir.is_dir() {
            continue;
        }
        if dir.canonicalize().ok().as_ref() != Some(&dir) {
            continue;
        }
        result.push((name, dir));
    }
    Ok(result)
}

fn sync(root: &Path, path: &Path, action: Option<Option<Vec<u8>>>) -> Result<Status, String> {
    let mut p = read_profile(path)?;
    let dirs = builds(root)?;
    if let Some(next) = action {
        if let Some(ref png) = next {
            validate(png)?
        }
        if p.selected != next {
            if let Some(old) = p.selected.take() {
                if !p.previous.contains(&old) {
                    p.previous.push(old)
                }
            }
            p.selected = next;
            persist(path, &p)?;
        }
    }
    if let Some(image) = p.selected.as_ref() {
        validate(image)?
    }
    let mut pending = 0;
    let mut restored = vec![];
    for (version, dir) in &dirs {
        for name in NAMES {
            let key = format!("{version}/{name}");
            if p.selected.is_none() && !p.originals.contains_key(&key) {
                continue;
            }
            let file = dir.join(name);
            if file.canonicalize().ok().as_ref() != Some(&file)
                || fs::metadata(&file).map_or(true, |m| m.len() > MAX as u64)
            {
                pending += 1;
                continue;
            }
            let Ok(current) = fs::read(&file) else {
                pending += 1;
                continue;
            };
            if p.selected.as_ref() == Some(&current) {
                continue;
            }
            if let Some(image) = p.selected.as_ref() {
                if !p.previous.contains(&current) && p.originals.get(&key) != Some(&current) {
                    if validate(&current).is_err() {
                        pending += 1;
                        continue;
                    }
                    p.originals.insert(key.clone(), current);
                    // Never replace a texture until its exact original is on disk.
                    persist(path, &p)?;
                }
                if !p.originals.contains_key(&key) || replace(&file, image).is_err() {
                    pending += 1
                }
            } else if let Some(original) = p.originals.get(&key) {
                // A newer Roblox repair or a user replacement takes precedence.
                if p.previous.contains(&current)
                    && (validate(original).is_err() || replace(&file, original).is_err())
                {
                    pending += 1;
                    continue;
                }
                restored.push(key)
            }
        }
    }
    let mut dirty = !restored.is_empty();
    for key in restored {
        p.originals.remove(&key);
    }
    if pending == 0
        && !dirs.is_empty()
        && !p.previous.is_empty()
        && (p.selected.is_some() || p.originals.is_empty())
    {
        p.previous.clear();
        dirty = true;
    }
    if dirty {
        persist(path, &p)?
    }
    Ok(Status {
        selected: p.selected,
        builds: dirs.len(),
        pending,
    })
}

fn run(
    app: &AppHandle,
    action: Option<Option<Vec<u8>>>,
    automatic: bool,
) -> Result<Status, String> {
    let path = {
        let state = app.state::<Shared>();
        let s = state.lock().map_err(|_| "Manager unavailable")?;
        if s.read_only {
            return Err("Read-only data folder".into());
        }
        s.data_dir.join("cursor-profile.json")
    };
    let _lock = LOCK.lock().map_err(|_| "Cursor service unavailable")?;
    if automatic && !path.is_file() {
        return Ok(Status {
            selected: None,
            builds: 0,
            pending: 0,
        });
    }
    let root = ram_win::paths::local_app_data()
        .ok_or("Local Roblox folder unavailable")?
        .join("Roblox/Versions");
    sync(&root, &path, action)
}
pub fn check_updates(app: &AppHandle) {
    if let Err(e) = run(app, None, true) {
        if let Ok(s) = app.state::<Shared>().lock() {
            s.log.warn(&format!("Cursor check failed: {e}"));
        }
    }
}
#[tauri::command]
pub fn cursor_status(app: AppHandle) -> Result<Status, String> {
    run(&app, None, false)
}
#[tauri::command]
pub fn set_cursor(app: AppHandle, image: Option<Vec<u8>>) -> Result<Status, String> {
    run(&app, Some(image), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn png(color: u8) -> Vec<u8> {
        let mut bytes = vec![];
        let mut encoder = png::Encoder::new(&mut bytes, 64, 64);
        encoder.set_color(png::ColorType::Rgba);
        let mut out = encoder.write_header().unwrap();
        out.write_image_data(&vec![color; 64 * 64 * 4]).unwrap();
        drop(out);
        bytes
    }
    #[test]
    fn apply_replace_update_and_restore_independent_builds() {
        let root = std::env::temp_dir().join(format!(
            "ramcc-cursor-{}-{}",
            std::process::id(),
            crate::state::now()
        ));
        fs::create_dir(&root).unwrap();
        let install = |version: &str, color: u8| {
            let dir = root.join(version);
            fs::create_dir_all(dir.join(TEXTURES)).unwrap();
            fs::write(dir.join("RobloxPlayerBeta.exe"), []).unwrap();
            for (i, name) in NAMES.iter().enumerate() {
                fs::write(dir.join(TEXTURES).join(name), png(color + i as u8)).unwrap();
            }
            dir.join(TEXTURES)
        };
        let a = install("version-a", 1);
        let profile = root.join("profile.json");
        assert!(sync(&root, &profile, Some(Some(vec![0; 20]))).is_err());
        assert_eq!(
            sync(&root, &profile, Some(Some(png(90)))).unwrap().pending,
            0
        );
        assert_eq!(fs::read(a.join(NAMES[1])).unwrap(), png(90));
        let b = install("version-b", 3);
        sync(&root, &profile, None).unwrap();
        assert_eq!(fs::read(b.join(NAMES[0])).unwrap(), png(90));
        sync(&root, &profile, Some(Some(png(91)))).unwrap();
        assert_eq!(fs::read(b.join(NAMES[1])).unwrap(), png(91));
        sync(&root, &profile, Some(None)).unwrap();
        sync(&root, &profile, None).unwrap();
        for (dir, n) in [(&a, 1), (&b, 3)] {
            for (i, name) in NAMES.iter().enumerate() {
                assert_eq!(fs::read(dir.join(name)).unwrap(), png(n + i as u8));
            }
        }
        assert!(read_profile(&profile).unwrap().selected.is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
