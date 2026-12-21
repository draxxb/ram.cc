//! Local, reversible overrides for the standard Roblox pointer and Shift Lock.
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
#[derive(Clone, Copy)]
struct Pointer {
    profile: &'static str,
    dir: &'static str,
    files: &'static [&'static str],
    size: u32,
}
const STANDARD: Pointer = Pointer {
    profile: "cursor-profile.json",
    dir: TEXTURES,
    files: &NAMES,
    size: 64,
};
const SHIFT: Pointer = Pointer {
    profile: "shift-lock-profile.json",
    dir: "content/textures",
    files: &["MouseLockedCursor.png"],
    size: 32,
};
fn pointer(shift: bool) -> Pointer {
    if shift {
        SHIFT
    } else {
        STANDARD
    }
}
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

fn validate(data: &[u8], size: u32) -> Result<(), String> {
    if data.len() > MAX {
        return Err("Cursor PNG is too large".into());
    }
    let mut reader =
        png::Decoder::new_with_limits(Cursor::new(data), png::Limits { bytes: 1024 * 1024 })
            .read_info()
            .map_err(|_| "Invalid PNG")?;
    let info = reader.info();
    if info.width != size || info.height != size || info.animation_control.is_some() {
        return Err(format!("Expected a single {size} × {size} cursor image"));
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

pub(crate) fn replace(path: &Path, data: &[u8]) -> Result<(), String> {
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
        return Err(format!("Could not replace file. {e}"));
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

pub(crate) fn builds(root: &Path, subdir: &str) -> Result<Vec<(String, PathBuf)>, String> {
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
        let dir = build.join(subdir);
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

fn sync(
    kind: Pointer,
    root: &Path,
    path: &Path,
    action: Option<Option<Vec<u8>>>,
) -> Result<Status, String> {
    let mut p = read_profile(path)?;
    let dirs = builds(root, kind.dir)?;
    if let Some(next) = action {
        if let Some(ref png) = next {
            validate(png, kind.size)?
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
        validate(image, kind.size)?
    }
    let mut pending = 0;
    let mut restored = vec![];
    for (version, dir) in &dirs {
        for &name in kind.files {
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
                    if validate(&current, kind.size).is_err() {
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
                    && (validate(original, kind.size).is_err() || replace(&file, original).is_err())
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
    kind: Pointer,
) -> Result<Status, String> {
    let path = {
        let state = app.state::<Shared>();
        let s = state.lock().map_err(|_| "Manager unavailable")?;
        if s.read_only {
            return Err("Read-only data folder".into());
        }
        s.data_dir.join(kind.profile)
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
    sync(kind, &root, &path, action)
}
pub fn check_updates(app: &AppHandle) {
    for kind in [STANDARD, SHIFT] {
        if let Err(e) = run(app, None, true, kind) {
            if let Ok(s) = app.state::<Shared>().lock() {
                s.log.warn(&format!("Cursor check failed: {e}"));
            }
        }
    }
}
#[tauri::command]
pub fn cursor_status(app: AppHandle, shift: bool) -> Result<Status, String> {
    run(&app, None, false, pointer(shift))
}
#[tauri::command]
pub fn set_cursor(app: AppHandle, shift: bool, image: Option<Vec<u8>>) -> Result<Status, String> {
    run(&app, Some(image), false, pointer(shift))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn png(color: u8) -> Vec<u8> {
        texture(64, color)
    }
    fn texture(size: u32, color: u8) -> Vec<u8> {
        let mut bytes = vec![];
        let mut encoder = png::Encoder::new(&mut bytes, size, size);
        encoder.set_color(png::ColorType::Rgba);
        let mut out = encoder.write_header().unwrap();
        out.write_image_data(&vec![color; (size * size * 4) as usize])
            .unwrap();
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
            fs::write(
                dir.join(SHIFT.dir).join(SHIFT.files[0]),
                texture(32, color + 20),
            )
            .unwrap();
            dir.join(TEXTURES)
        };
        let a = install("version-a", 1);
        let profile = root.join("profile.json");
        assert!(sync(STANDARD, &root, &profile, Some(Some(vec![0; 20]))).is_err());
        assert_eq!(
            sync(STANDARD, &root, &profile, Some(Some(png(90))))
                .unwrap()
                .pending,
            0
        );
        assert_eq!(fs::read(a.join(NAMES[1])).unwrap(), png(90));
        let shift_path = root.join(SHIFT.profile);
        let shift_file = |v: &str| root.join(v).join(SHIFT.dir).join(SHIFT.files[0]);
        assert!(sync(SHIFT, &root, &shift_path, Some(Some(png(75)))).is_err());
        sync(SHIFT, &root, &shift_path, Some(Some(texture(32, 75)))).unwrap();
        assert_eq!(fs::read(shift_file("version-a")).unwrap(), texture(32, 75));
        let b = install("version-b", 3);
        sync(SHIFT, &root, &shift_path, None).unwrap();
        assert_eq!(fs::read(shift_file("version-b")).unwrap(), texture(32, 75));
        sync(STANDARD, &root, &profile, None).unwrap();
        assert_eq!(fs::read(b.join(NAMES[0])).unwrap(), png(90));
        sync(STANDARD, &root, &profile, Some(Some(png(91)))).unwrap();
        assert_eq!(fs::read(b.join(NAMES[1])).unwrap(), png(91));
        sync(SHIFT, &root, &shift_path, Some(None)).unwrap();
        assert_eq!(fs::read(shift_file("version-a")).unwrap(), texture(32, 21));
        assert_eq!(fs::read(shift_file("version-b")).unwrap(), texture(32, 23));
        assert_eq!(fs::read(b.join(NAMES[1])).unwrap(), png(91));
        sync(STANDARD, &root, &profile, Some(None)).unwrap();
        sync(STANDARD, &root, &profile, None).unwrap();
        for (dir, n) in [(&a, 1), (&b, 3)] {
            for (i, name) in NAMES.iter().enumerate() {
                assert_eq!(fs::read(dir.join(name)).unwrap(), png(n + i as u8));
            }
        }
        assert!(read_profile(&profile).unwrap().selected.is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
