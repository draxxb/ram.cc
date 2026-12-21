//! Signed portable releases. The only install target is the current launcher.
use crate::state::Shared;
use ring::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State};

pub const GITHUB_REPO: &str = "draxxb/ram.cc";
const PUBLIC_KEY: &str = "047CD890DF0D637E0E8C572356003470250F38E224EE7E73E047D2C67037CA20B5ADAB8C368DD471070124AD74BAFA45B7558AAB708B3181AD18522A18A24E5E17";
const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
struct Envelope {
    payload: String,
    signature: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Release {
    version: String,
    notes: String,
    date: String,
    sha256: String,
    size: u64,
}

fn hex<const N: usize>(s: &str) -> Result<[u8; N], String> {
    if !s.is_ascii() || s.len() != 2 * N {
        return Err("Invalid release data".into());
    }
    let mut bytes = [0; N];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| "Invalid release data")?;
    }
    Ok(bytes)
}

fn verify_manifest(body: &[u8], key: &[u8], current: &str) -> Result<Option<Release>, String> {
    let env: Envelope = serde_json::from_slice(body).map_err(|_| "Invalid update manifest")?;
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, key)
        .verify(env.payload.as_bytes(), &hex::<64>(&env.signature)?)
        .map_err(|_| "Release signature verification failed")?;
    let release: Release =
        serde_json::from_str(&env.payload).map_err(|_| "Invalid release details")?;
    let v = semver::Version::parse(&release.version).map_err(|_| "Invalid version")?;
    if !v.pre.is_empty() || !v.build.is_empty() || release.size == 0 || release.size > LIMIT {
        return Err("Expected a stable Windows release".into());
    }
    hex::<32>(&release.sha256)?;
    Ok(
        (v > semver::Version::parse(current).map_err(|_| "Unknown launcher version")?)
            .then_some(release),
    )
}

struct Staged {
    file: tempfile::NamedTempFile,
    release: Release,
}

#[derive(Default)]
pub struct UpdateSlot {
    offered: Option<Release>,
    pending: Option<Staged>,
}

impl UpdateSlot {
    pub fn finish(&mut self) -> Result<(), String> {
        let Some(staged) = self.pending.take() else {
            return Ok(());
        };
        let target = std::env::current_exe().map_err(io_error)?;
        staged.file.as_file().sync_all().map_err(io_error)?;
        install(staged.file, &target, &staged.release)
    }
}

fn io_error(e: io::Error) -> String {
    format!("Could not update the launcher file. {e}")
}

fn install(file: tempfile::NamedTempFile, target: &Path, release: &Release) -> Result<(), String> {
    use std::io::{Read, Seek};
    let mut handle = file.as_file();
    handle.rewind().map_err(io_error)?;
    let mut digest = Sha256::new();
    let mut len = 0;
    let mut buffer = [0u8; 65536];
    loop {
        let n = handle.read(&mut buffer).map_err(io_error)?;
        if n == 0 {
            break;
        }
        len += n as u64;
        if len > release.size {
            return Err("Unexpected file size".into());
        }
        digest.update(&buffer[..n]);
    }
    if len != release.size || digest.finalize()[..] != hex::<32>(&release.sha256)? {
        return Err("Update failed verification before installation".into());
    }
    // Windows allows renaming a running image. Keep the previous build next
    // to it and restore it if promotion of the staged file fails.
    let backup = target.with_extension("exe.ramcc-previous");
    fs::rename(target, &backup).map_err(io_error)?;
    if let Err(e) = file.persist_noclobber(target) {
        fs::rename(&backup, target).map_err(io_error)?;
        return Err(io_error(e.error));
    }
    Ok(())
}

async fn fetch(path: &str, seconds: u64) -> Result<reqwest::Response, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(seconds))
        .user_agent(concat!("ram.cc/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "Cannot start update check")?;
    let response = client
        .get(format!("https://github.com/{GITHUB_REPO}/releases/{path}"))
        .send()
        .await
        .map_err(|_| "Could not reach GitHub. Check your connection and try again.")?;
    if !response.status().is_success() {
        return Err(format!(
            "GitHub returned {}. Try again later.",
            response.status()
        ));
    }
    Ok(response)
}

async fn latest(current: &str) -> Result<Option<Release>, String> {
    let mut response = fetch("latest/download/latest.json", 20).await?;
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Interrupted update check")?
    {
        if body.len() + chunk.len() > 65536 {
            return Err("Release details are too large".into());
        }
        body.extend_from_slice(&chunk);
    }
    verify_manifest(&body, &hex::<65>(PUBLIC_KEY)?, current)
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<Release>, String> {
    let state = app.state::<Shared>();
    let result = latest(VERSION).await?;
    let mut s = state.lock().map_err(|_| "Settings unavailable")?;
    s.updates.offered = result.clone();
    s.log.info(if result.is_some() {
        "New signed ram.cc release available"
    } else {
        "ram.cc is up to date"
    });
    Ok(result)
}

async fn download(
    release: &Release,
    dir: &Path,
    mut progress: impl FnMut(u64) -> Result<(), String>,
) -> Result<tempfile::NamedTempFile, String> {
    let mut response = fetch(&format!("download/v{}/ram.cc.exe", release.version), 120).await?;
    let mut file = tempfile::Builder::new()
        .prefix(".ramcc-")
        .suffix(".tmp")
        .tempfile_in(dir)
        .map_err(io_error)?;
    let mut hash = Sha256::new();
    let mut got = 0;
    let mut last = 0;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Download interrupted. Try again.")?
    {
        got += chunk.len() as u64;
        if got > release.size {
            return Err("Unexpected download size".into());
        }
        hash.update(&chunk);
        file.write_all(&chunk).map_err(io_error)?;
        if got == release.size || got - last >= 256 * 1024 {
            progress(got)?;
            last = got;
        }
    }
    if got != release.size || hash.finalize()[..] != hex::<32>(&release.sha256)? {
        return Err("Download verification failed. The current version is unchanged.".into());
    }
    Ok(file)
}

#[tauri::command]
pub async fn update_install(app: AppHandle, version: String) -> Result<(), String> {
    let state = app.state::<Shared>();
    let release = {
        let s = state.lock().map_err(|_| "Settings unavailable")?;
        let release = s
            .updates
            .offered
            .clone()
            .filter(|r| r.version == version)
            .ok_or("Check for updates again")?;
        release
    };
    let exe = std::env::current_exe().map_err(io_error)?;
    let file = download(
        &release,
        exe.parent().ok_or("Cannot locate the launcher")?,
        |got| {
            let _ = app.emit(
                "update-progress",
                serde_json::json!({"got":got,"total":release.size}),
            );
            Ok(())
        },
    )
    .await?;
    let mut s = state.lock().map_err(|_| "Settings unavailable")?;
    s.updates.pending = Some(Staged { file, release });
    Ok(())
}

/// The CHANGELOG section for `version` (`## <version>` up to the next
/// `## `), or an empty string.
pub fn notes_for(changelog: &str, version: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in changelog.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if inside {
                break;
            }
            let v = rest
                .trim()
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_start_matches('v');
            inside = v == version;
            continue;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.trim().to_string()
}

#[tauri::command]
pub fn release_notes() -> String {
    notes_for(CHANGELOG, env!("CARGO_PKG_VERSION"))
}

#[tauri::command]
pub fn mark_seen_version(state: State<'_, Shared>) -> Result<(), String> {
    let mut s = state
        .lock()
        .map_err(|_| "application state is unavailable".to_string())?;
    s.store.settings.seen_version = env!("CARGO_PKG_VERSION").to_string();
    s.save();
    Ok(())
}

/// Opens an https URL in the default browser. Only GitHub and Roblox
/// addresses pass, so a page cannot talk RAM into opening anything else.
#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let ok = url.starts_with("https://github.com/") || url.starts_with("https://www.roblox.com/");
    if !ok {
        return Err("refusing to open that address".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_pick_one_section() {
        let log = "# Changelog\n\n## 0.3.0 (2026-11-22)\n\n### New\n- A thing\n\n## 0.2.0\n- Old\n";
        assert_eq!(notes_for(log, "0.3.0"), "### New\n- A thing");
        assert_eq!(notes_for(log, "0.2.0"), "- Old");
        assert_eq!(notes_for(log, "9.9.9"), "");
    }
    fn release(bytes: &[u8]) -> Release {
        Release {
            version: "1.2.3".into(),
            notes: "Test".into(),
            date: "2026-12-21".into(),
            size: bytes.len() as u64,
            sha256: Sha256::digest(bytes).iter().map(|x|format!("{x:02x}")).collect(),
        }
    }

    #[test]
    fn signed_manifest_requires_authentic_newer_stable_version() {
        use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
        let rng = ring::rand::SystemRandom::new();
        let pkcs = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs.as_ref(), &rng)
            .unwrap();
        let key = pair.public_key().as_ref();
        let payload = serde_json::to_string(&release(b"test")).unwrap();
        let sig = pair.sign(&rng, payload.as_bytes()).unwrap();
        let signature: String = sig.as_ref().iter().map(|x| format!("{x:02x}")).collect();
        let body = serde_json::json!({"payload":payload,"signature":signature}).to_string();
        assert!(verify_manifest(body.as_bytes(), key, "1.2.2")
            .unwrap()
            .is_some());
        assert!(verify_manifest(body.as_bytes(), key, "1.2.3")
            .unwrap()
            .is_none());
        assert!(verify_manifest(body.as_bytes(), key, "1.3.0")
            .unwrap()
            .is_none());
        assert!(verify_manifest(body.replace("1.2.3", "1.2.4").as_bytes(), key, "1.2.2").is_err());
        assert!(
            verify_manifest(body.as_bytes(), &hex::<65>(PUBLIC_KEY).unwrap(), "0.1.0").is_err()
        );
    }

    #[test]
    fn damaged_download_leaves_original_in_place() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("ram.cc.exe");
        fs::write(&target, b"old").unwrap();
        let mut file = tempfile::NamedTempFile::new_in(tmp.path()).unwrap();
        file.write_all(b"bad").unwrap();
        assert!(install(file, &target, &release(b"new")).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"old");
    }

    #[test]
    fn replace_while_running_and_keep_backup() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("ram.cc.exe");
        let before = fs::read(std::env::current_exe().unwrap()).unwrap();
        fs::write(&target, &before).unwrap();
        let mut child = std::process::Command::new(&target)
            .args(["--ignored", "--exact", "cmd_update::tests::hold_test_image"])
            .spawn()
            .unwrap();
        let mut file = tempfile::NamedTempFile::new_in(tmp.path()).unwrap();
        file.write_all(b"new").unwrap();
        assert!(child.try_wait().unwrap().is_none());
        let result = install(file, &target, &release(b"new"));
        child.wait().unwrap();
        result.unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new");
        assert!(fs::read(target.with_extension("exe.ramcc-previous")).unwrap() == before);
    }

    #[test]
    #[ignore]
    fn hold_test_image() {
        std::thread::sleep(Duration::from_millis(800))
    }

    #[test]
    #[ignore = "Checks the public GitHub release in a temporary directory"]
    fn public_release() {
        tauri::async_runtime::block_on(async {
            assert!(latest(VERSION).await.unwrap().is_none());
            let release = latest("0.4.2").await.unwrap().unwrap();
            assert_eq!(release.version, VERSION);
            let tmp = tempfile::tempdir().unwrap();
            let file = download(&release, tmp.path(), |_| Ok(())).await.unwrap();
            let target = tmp.path().join("ram.cc.exe");
            fs::write(&target, b"old").unwrap();
            install(file, &target, &release).unwrap();
            assert_eq!(fs::metadata(&target).unwrap().len(), release.size);
        });
    }
}
