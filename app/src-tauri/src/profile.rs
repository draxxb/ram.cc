//! Public ZIPs start with their own Windows-local store. Only a random,
//! non-secret profile identifier ever sits alongside the release files.
use ring::rand::{SecureRandom, SystemRandom};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const MARKER: &str = "ram.cc.fresh";
const PROFILE: &str = ".ramcc-profile";

pub struct Profile {
    pub data_dir: PathBuf,
    pub webview: Option<PathBuf>,
}

pub fn current() -> io::Result<Profile> {
    let exe = std::env::current_exe()?;
    let dir = exe.parent().ok_or(io::ErrorKind::NotFound)?;
    let local = ram_win::paths::local_app_data().ok_or(io::ErrorKind::NotFound)?;
    resolve(
        dir,
        &local,
        std::env::var_os("RAM_DATA_DIR").map(PathBuf::from),
    )
}

fn resolve(dir: &Path, local: &Path, legacy: Option<PathBuf>) -> io::Result<Profile> {
    let token = dir.join(PROFILE);
    if !dir.join(MARKER).try_exists()? && !token.try_exists()? {
        return Ok(Profile {
            data_dir: legacy.unwrap_or_else(|| local.join("RAM Glass")),
            webview: None,
        });
    }
    if !token.try_exists()? {
        let mut random = [0u8; 16];
        SystemRandom::new()
            .fill(&mut random)
            .map_err(|_| io::Error::other("Profile creation failed"))?;
        let mut staged = tempfile::NamedTempFile::new_in(dir)?;
        for b in random {
            write!(staged, "{b:02x}")?;
        }
        staged.as_file().sync_all()?;
        if let Err(e) = staged.persist_noclobber(&token) {
            if e.error.kind() != io::ErrorKind::AlreadyExists {
                return Err(e.error);
            }
        }
    }
    // Never accept paths or silently fall back to an older profile on error.
    let meta = fs::symlink_metadata(&token)?;
    if !meta.is_file() || meta.len() != 32 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let id = fs::read_to_string(token)?;
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let relative = PathBuf::from("ram.cc").join("Profiles").join(id);
    let data_dir = local.join(&relative);
    fs::create_dir_all(&data_dir)?;
    Ok(Profile {
        webview: Some(data_dir.join("WebView")),
        data_dir,
    })
}

pub fn new_store() -> ram_core::model::Store {
    let mut store = ram_core::model::Store::default();
    store.use_builtin_games = false;
    store.games.clear();
    store.settings.saved_place.clear();
    store.settings.multi_instance = false;
    store.settings.life_colors = false;
    store
}

#[cfg(test)]
mod tests {
    use super::*;
    use ram_core::store::StoreFile;
    use ram_core::vault::Vault;
    #[test]
    fn new_installs_are_empty_and_independent() {
        let temp = tempfile::tempdir().unwrap();
        let local = temp.path().join("local");
        let legacy = local.join("RAM Glass");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("vault.bin"), b"test placeholder").unwrap();
        let install = |folder: &str| {
            let path = temp.path().join(folder);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join(MARKER), b"").unwrap();
            resolve(&path, &local, Some(legacy.clone())).unwrap()
        };
        let a = install("A");
        let b = install("B");
        assert_ne!(a.data_dir, b.data_dir);
        assert_ne!(a.webview, b.webview);
        assert_ne!(a.data_dir, legacy);
        assert_eq!(install("A").data_dir, a.data_dir);
        assert!(!Vault::open(&a.data_dir.join("vault.bin"))
            .unwrap()
            .is_configured());
        let file = StoreFile::new(a.data_dir.join("store.json"));
        let mut store = new_store();
        file.save(&store).unwrap();
        let saved = file.load().unwrap().store;
        assert!(saved.accounts.is_empty() && saved.scripts.is_empty() && saved.links.is_empty());
        assert!(
            saved.games.is_empty() && saved.recent_places.is_empty() && saved.recent.is_empty()
        );
        assert!(saved.settings.saved_place.is_empty() && saved.settings.saved_follow.is_empty());
        assert!(
            !saved.settings.multi_instance
                && !saved.settings.rogue_enabled
                && !saved.graphics.enabled
        );
        store.settings.life_colors = true;
        file.save(&store).unwrap();
        assert!(file.load().unwrap().store.settings.life_colors);
        assert!(!b.data_dir.join("store.json").exists());
        assert_eq!(
            fs::read(legacy.join("vault.bin")).unwrap(),
            b"test placeholder"
        );
    }
    #[test]
    fn invalid_profile_cannot_open_old_store() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        assert_eq!(
            resolve(root, root, None).unwrap().data_dir,
            root.join("RAM Glass")
        );
        let custom = root.join("custom");
        assert_eq!(
            resolve(root, root, Some(custom.clone())).unwrap().data_dir,
            custom
        );
        fs::write(root.join(PROFILE), b"../../other").unwrap();
        assert!(resolve(root, root, None).is_err());
    }
}
