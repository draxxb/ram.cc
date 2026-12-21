//! RAM Glass custom Windows integrations.
use crate::state::{AppState, Shared};
use ram_core::{
    model::{AccountId, MacroFolder, Script, Store},
    platform::ProcKey,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
};
use tauri::State;

fn digest(p: &Path) -> Result<String, String> {
    if !p.is_file() || fs::metadata(p).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("Choose an existing file under 64 MB.".into());
    }
    Ok(Sha256::digest(fs::read(p).map_err(|e| e.to_string())?)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect())
}
fn check(p: &Script) -> Result<String, String> {
    let path = Path::new(&p.path);
    let rt = Path::new(&p.runtime);
    let exe = rt
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if !path.is_absolute()
        || !rt.is_absolute()
        || !p.path.to_lowercase().ends_with(".ahk")
        || !exe.starts_with("autohotkey")
        || !exe.ends_with(".exe")
        || [&p.path, &p.runtime].iter().any(|x| x.starts_with(r"\\"))
    {
        return Err("Choose a local .ahk file and an AutoHotkey executable.".into());
    }
    Ok(format!("{}:{}", digest(path)?, digest(rt)?))
}

// Folder membership is independent of executable profiles. Moving or renaming
// never re-approves a changed file or invalidates a queued job.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FolderEdit {
    Create { name: String },
    Rename { id: u64, name: String },
    Remove { id: u64 },
    Collapse { id: u64, collapsed: bool },
    Move { script: u64, folder: Option<u64> },
    Enable { id: u64, enabled: bool },
    Copy { id: u64, targets: Vec<AccountId>, name: String, keep_enabled: bool },
}

fn validate_folder_name(name: String) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
        return Err("Use a folder name between 1 and 48 characters.".into());
    }
    if name.eq_ignore_ascii_case("Unfiled") {
        return Err("Unfiled is reserved. Choose another folder name.".into());
    }
    Ok(name.to_owned())
}

fn folder_name(store: &Store, account: AccountId, name: String, except: Option<u64>) -> Result<String, String> {
    let name = validate_folder_name(name)?;
    if store.macro_folders.iter().any(|f| {
        f.account == account && Some(f.id) != except && f.name.to_lowercase() == name.to_lowercase()
    }) {
        return Err("Choose a different folder name for this account.".into());
    }
    Ok(name)
}

fn folder_index(store: &Store, account: AccountId, id: u64) -> Result<usize, String> {
    store.macro_folders.iter().position(|f| f.account == account && f.id == id)
        .ok_or_else(|| "Folder not found on this account.".to_string())
}

fn unfile(store: &mut Store, id: u64) {
    for f in &mut store.macro_folders {
        f.scripts.retain(|&s| s != id);
    }
}

fn assign_folder(store: &mut Store, account: AccountId, id: u64, folder: Option<u64>) -> Result<(), String> {
    if !store.scripts.iter().any(|p| p.id == id && p.account == account) {
        return Err("Script not found on this account.".into());
    }
    let dest = folder.map(|f| folder_index(store, account, f)).transpose()?;
    unfile(store, id);
    if let Some(i) = dest {
        store.macro_folders[i].scripts.push(id);
    }
    Ok(())
}

fn edit_folder(store: &mut Store, account: AccountId, change: FolderEdit) -> Result<(), String> {
    if store.account(account).is_none() {
        return Err("Select an existing account.".into());
    }
    match change {
        FolderEdit::Create { name } => {
            let name = folder_name(store, account, name, None)?;
            let id = store.alloc_id();
            store.macro_folders.push(MacroFolder { id, name, account, scripts: vec![], collapsed: false });
        }
        FolderEdit::Rename { id, name } => {
            let i = folder_index(store, account, id)?;
            store.macro_folders[i].name = folder_name(store, account, name, Some(id))?;
        }
        FolderEdit::Remove { id } => {
            let i = folder_index(store, account, id)?;
            store.macro_folders.remove(i);
        }
        FolderEdit::Collapse { id, collapsed } => {
            let i = folder_index(store, account, id)?;
            store.macro_folders[i].collapsed = collapsed;
        }
        FolderEdit::Move { script, folder } => assign_folder(store, account, script, folder)?,
        FolderEdit::Enable { id, enabled } => {
            let members = &store.macro_folders[folder_index(store, account, id)?].scripts;
            for p in &mut store.scripts {
                if p.account == account && members.contains(&p.id) {
                    p.enabled = enabled;
                }
            }
        }
        FolderEdit::Copy { id, targets, name, keep_enabled } => {
            // Validate the exact recipients before allocating any IDs. Group and search
            // selections are resolved in the UI so excluded accounts cannot be added back.
            let recipients: std::collections::HashSet<_> = targets.iter().copied().collect();
            if targets.is_empty() || recipients.len() != targets.len() || recipients.contains(&account)
                || store.accounts.iter().filter(|a| recipients.contains(&a.id)).count() != targets.len()
            {
                return Err("Check the selected accounts and try again.".into());
            }
            let name = validate_folder_name(name)?;
            let normalized = name.to_lowercase();
            if store.macro_folders.iter().any(|f| recipients.contains(&f.account) && f.name.to_lowercase() == normalized) {
                return Err("A selected account already has this folder. Change the name or exclude that account.".into());
            }
            let members = &store.macro_folders[folder_index(store, account, id)?].scripts;
            let copies: Vec<_> = store.scripts.iter()
                .filter(|p| p.account == account && members.contains(&p.id)).cloned().collect();
            if copies.is_empty() || copies.len() != members.len() {
                return Err("Check this folder’s scripts before copying.".into());
            }
            for target in targets {
                let id = store.alloc_id();
                let mut scripts = Vec::with_capacity(copies.len());
                for mut p in copies.iter().cloned() {
                    p.id = store.alloc_id();
                    p.account = target;
                    p.enabled &= keep_enabled;
                    scripts.push(p.id);
                    store.scripts.push(p);
                }
                store.macro_folders.push(MacroFolder { id, name: name.clone(), account: target, scripts, collapsed: false });
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn edit_macro_folder(state: State<'_, Shared>, account: AccountId, change: FolderEdit) -> Result<(), String> {
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    if s.read_only {
        return Err("Read-only store".into());
    }
    let mut next = s.store.clone();
    edit_folder(&mut next, account, change)?;
    s.store_file.save(&next).map_err(|e| e.to_string())?;
    s.store = next;
    Ok(())
}

#[tauri::command]
pub fn save_script(state: State<'_, Shared>, mut script: Script, folder: Option<u64>) -> Result<(), String> {
    script.label = script.label.trim().to_string();
    if script.label.is_empty()
        || script.label.len() > 120
        || script.delay > 600
        || script.minutes > 1440
        || (!script.place.is_empty() && script.place.parse::<u64>().unwrap_or_default() == 0)
        || script.arguments.len() > 32
        || script
            .arguments
            .iter()
            .any(|x| x.len() > 1024 || x.contains('\0'))
    {
        return Err("Check the script name, delay, time limit, place ID and arguments.".into());
    }
    script.fingerprint = check(&script)?;
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    if s.read_only || s.store.account(script.account).is_none() {
        return Err("Select an existing account in a writable store.".into());
    }
    let mut next = s.store.clone();
    if script.id == 0 {
        script.id = next.alloc_id();
        let id = script.id;
        let account = script.account;
        next.scripts.push(script);
        assign_folder(&mut next, account, id, folder)?;
    } else {
        let item = next
            .scripts
            .iter_mut()
            .find(|p| p.id == script.id)
            .ok_or("Missing script")?;
        let account = script.account;
        let id = script.id;
        *item = script;
        assign_folder(&mut next, account, id, folder)?;
    }
    s.store_file.save(&next).map_err(|e| e.to_string())?;
    s.store = next;
    Ok(())
}
#[tauri::command]
pub fn remove_script(state: State<'_, Shared>, id: u64) -> Result<(), String> {
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    if s.read_only {
        return Err("Read-only store".into());
    }
    let mut next = s.store.clone();
    next.scripts.retain(|p| p.id != id);
    unfile(&mut next, id);
    s.store_file.save(&next).map_err(|e| e.to_string())?;
    s.store = next;
    s.automation.cancel(|p| p.id == id);
    Ok(())
}

pub fn selected(all: &[Script], account: u64, ids: &[u64], place: u64) -> Vec<Script> {
    all.iter()
        .filter(|p| {
            p.account == account
                && p.enabled
                && ids.contains(&p.id)
                && (p.place.is_empty() || p.place == place.to_string())
        })
        .cloned()
        .collect()
}
struct Job {
    token: u64,
    profile: Script,
    tracker: String,
    place: u64,
    queued: i64,
    key: Option<ProcKey>,
    due: Option<i64>,
    child: Option<Child>,
    started: i64,
    status: String,
    ended: bool,
}
impl Job {
    fn finish(&mut self, message: &str) {
        if let Some(mut c) = self.child.take() {
            if let Err(e) = c.kill() {
                if !matches!(c.try_wait(), Ok(Some(_))) {
                    self.status = format!("Stop failed: {e}");
                    self.child = Some(c);
                    return;
                }
            }
            let _ = c.wait();
        }
        self.ended = true;
        self.status = message.into();
    }
    fn start(&mut self, key: ProcKey, t: i64) -> Result<(), String> {
        let p = &self.profile;
        if check(p)? != p.fingerprint {
            return Err("File changed. Review and save again.".into());
        }
        let mut cmd = Command::new(&p.runtime);
        cmd.arg("/ErrorStdOut")
            .arg(&p.path)
            .args(&p.arguments)
            .current_dir(Path::new(&p.path).parent().ok_or("Missing script folder")?)
            .env("RAM_ACCOUNT_ID", p.account.to_string())
            .env("RAM_CLIENT_PID", key.pid.to_string())
            .env("RAM_PLACE_ID", self.place.to_string())
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        self.child = Some(cmd.spawn().map_err(|e| e.to_string())?);
        self.started = t;
        self.status = "Running".into();
        Ok(())
    }
    fn update(&mut self, clients: &[Client], alive: &[ProcKey], t: i64) {
        if self.ended {
            return;
        }
        if let Some(c) = &mut self.child {
            if let Ok(Some(code)) = c.try_wait() {
                self.child = None;
                self.finish(if code.success() {
                    "Finished"
                } else {
                    "Script exited with an error"
                });
                return;
            }
            if self.profile.minutes > 0 && t - self.started >= 60 * i64::from(self.profile.minutes)
            {
                self.finish("Time limit reached");
                return;
            }
            if self.profile.stop_exit && !self.key.is_some_and(|k| alive.contains(&k)) {
                self.finish("Client closed")
            }
            return;
        }
        if self.key.is_some_and(|k| !alive.contains(&k)) {
            self.finish("Client closed");
            return;
        }
        if self.due.is_none() && t - self.queued >= 180 {
            self.finish("Timed out waiting for a matching client");
            return;
        }
        let Some(client) = clients.iter().find(|c| match self.key {
            Some(k) => c.key == k,
            None => c.tracker.as_ref() == Some(&self.tracker) && c.started >= self.queued - 8,
        }) else {
            return;
        };
        if client.account.is_some_and(|a| a != self.profile.account) || client.conflict {
            self.finish("Account mismatch");
            return;
        }
        self.key = Some(client.key);
        if self.profile.wait_game && !client.joined && self.due.is_none() {
            self.status = "Waiting for game".into();
            return;
        }
        let due = *self.due.get_or_insert(t + i64::from(self.profile.delay));
        if t < due {
            self.status = format!("Starts in {}s", due - t);
            return;
        }
        if let Err(e) = self.start(client.key, t) {
            self.finish(&e)
        }
    }
}
struct Client {
    key: ProcKey,
    account: Option<u64>,
    tracker: Option<String>,
    started: i64,
    joined: bool,
    conflict: bool,
}
#[derive(Default)]
pub struct Automation {
    seq: u64,
    jobs: Vec<Job>,
}
impl Automation {
    pub fn enqueue(
        &mut self,
        account: AccountId,
        tracker: String,
        place: u64,
        profiles: Vec<Script>,
        t: i64,
    ) {
        for p in profiles.into_iter().filter(|p| p.account == account) {
            self.seq += 1;
            self.jobs.push(Job {
                token: self.seq,
                profile: p,
                tracker: tracker.clone(),
                place,
                queued: t,
                key: None,
                due: None,
                child: None,
                started: 0,
                status: "Waiting for client".into(),
                ended: false,
            });
        }
    }
    fn stop_group(&mut self, account:Option<AccountId>, queued_only:bool)->Result<usize,String>{
        let (mut stopped,mut failed)=(0,0);
        for j in &mut self.jobs{
            if j.ended || account.is_some_and(|a|a!=j.profile.account) || (queued_only&&j.child.is_some()) {continue}
            j.finish(if queued_only{"Canceled before launch"}else{"Stopped"});
            if j.ended {stopped+=1}else{failed+=1}
        }
        if failed>0{Err(format!("Stopped {stopped} macros. {failed} could not be stopped."))}else{Ok(stopped)}
    }
    fn cancel(&mut self, filter: impl Fn(&Script) -> bool) {
        for j in &mut self.jobs {
            if !j.ended && filter(&j.profile) {
                j.finish("Stopped")
            }
        }
    }
    pub fn remove_account(&mut self, id: u64) {
        self.cancel(|p| p.account == id)
    }
    pub fn shutdown(&mut self) {
        self.cancel(|_| true)
    }
}
pub fn poll(s: &mut AppState, alive: &[ProcKey], t: i64) {
    if s.automation.jobs.is_empty() {
        return;
    }
    let clients: Vec<_> = s
        .diag
        .watched
        .iter()
        .filter(|(key, _)| alive.contains(key))
        .map(|(key, w)| {
            let expected = w
                .account
                .and_then(|id| s.store.account(id))
                .and_then(|a| a.roblox_user_id);
            Client {
                key: *key,
                account: w.account,
                tracker: w
                    .browser_tracker_id
                    .clone()
                    .or_else(|| w.facts.browser_tracker_id.map(|x| x.to_string())),
                started: w.started,
                joined: w.facts.in_game,
                conflict: matches!((expected,w.facts.user_id),(Some(a),Some(b)) if a!=b),
            }
        })
        .collect();
    for j in &mut s.automation.jobs {
        let previously = j.ended;
        if j.child.is_none() && !j.ended && !s.store.scripts.contains(&j.profile) {
            j.finish("Profile changed")
        }
        // Apply the account override to this exact client instance, including
        // jobs that were already running before the preference changed.
        let stop_all=s.store.account(j.profile.account).is_some_and(|a|a.stop_macros_on_exit);
        if !j.ended && stop_all && j.key.is_some_and(|k|!alive.contains(&k)){
            j.finish("Client closed");
        } else {
            j.update(&clients, alive, t);
        }
        if !previously && j.ended {
            s.log
                .info(&format!("AHK profile {}: {}", j.profile.id, j.status))
        }
    }
    while s.automation.jobs.iter().filter(|j| j.ended).count() > 30 {
        if let Some(i) = s.automation.jobs.iter().position(|j| j.ended) {
            s.automation.jobs.remove(i);
        }
    }
}
#[derive(Serialize)]
pub struct Status {
    token: u64,
    account: u64,
    label: String,
    client: Option<u32>,
    pid: Option<u32>,
    status: String,
    ended: bool,
}
#[tauri::command]
pub fn script_status(state: State<'_, Shared>) -> Result<Vec<Status>, String> {
    let s = state.lock().map_err(|_| "State unavailable")?;
    Ok(s.automation
        .jobs
        .iter()
        .rev()
        .map(|j| Status {
            token: j.token,
            account: j.profile.account,
            label: j.profile.label.clone(),
            client: j.key.map(|k| k.pid),
            pid: j.child.as_ref().map(Child::id),
            status: j.status.clone(),
            ended: j.ended,
        })
        .collect())
}
#[tauri::command]
pub fn stop_macros(state:State<'_,Shared>,account:Option<AccountId>,queued_only:bool)->Result<usize,String>{
    let mut s=state.lock().map_err(|_|"State unavailable")?;
    s.automation.stop_group(account,queued_only)
}
#[tauri::command]
pub fn stop_script(state: State<'_, Shared>, token: u64) -> Result<(), String> {
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    if let Some(j) = s
        .automation
        .jobs
        .iter_mut()
        .find(|j| j.token == token && !j.ended)
    {
        j.finish("Stopped")
    }
    Ok(())
}

fn rollback() -> Result<PathBuf, String> {
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("PlayerRollback")
        .join("PlayerRollback.exe");
    if digest(&path)? != "5531ee083d089e66bac0ca0f54f62bb26a4961753a8c40419abb8bcf1f7616ca" {
        return Err("The bundled PlayerRollback file has changed.".into());
    }
    Ok(path)
}
#[tauri::command]
pub fn open_rollback() -> Result<(), String> {
    let p = rollback()?;
    Command::new(&p)
        .current_dir(p.parent().unwrap())
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[derive(Serialize)]
pub struct PlayerInfo {
    handler: String,
    installed: Vec<String>,
    ready: bool,
    runtimes: Vec<String>,
}
#[tauri::command(async)]
pub fn player_info() -> PlayerInfo {
    let dir = ram_win::paths::local_app_data()
        .unwrap_or_default()
        .join("Roblox")
        .join("Versions");
    let mut installed: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.path().join("RobloxPlayerBeta.exe").is_file())
        .map(|f| f.file_name().to_string_lossy().into_owned())
        .collect();
    installed.sort();
    let mut runtimes = vec![];
    for root in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(root) {
            let path = PathBuf::from(base).join(if root == "LOCALAPPDATA" {
                "Programs/AutoHotkey"
            } else {
                "AutoHotkey"
            });
            for exe in [
                "AutoHotkey.exe",
                "v2/AutoHotkey64.exe",
                "v2/AutoHotkey32.exe",
                "AutoHotkeyU64.exe",
            ] {
                let file = path.join(exe);
                if file.is_file() {
                    runtimes.push(file.display().to_string())
                }
            }
        }
    }
    let handler = ram_win::launcher_info::detect()
        .exe
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    PlayerInfo {
        handler,
        installed,
        ready: rollback().is_ok(),
        runtimes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Script {
        Script {
            id: 7,
            account: 2,
            label: "Local test".into(),
            path: String::new(),
            runtime: String::new(),
            enabled: true,
            delay: 2,
            wait_game: true,
            stop_exit: true,
            minutes: 0,
            place: "345".into(),
            arguments: vec!["one two".into()],
            fingerprint: String::new(),
        }
    }
    fn folder_store() -> Store {
        let mut s = Store::default();
        s.next_id = 20;
        for id in [2, 3] {
            s.accounts.push(ram_core::model::Account { id, ..Default::default() });
        }
        let mut p = profile();
        p.fingerprint = "approved".into();
        s.scripts.push(p);
        s
    }

    #[test]
    fn folder_actions_preserve_launch_and_file_approvals() {
        let mut s = folder_store();
        let original = s.scripts.clone();
        edit_folder(&mut s, 2, FolderEdit::Create { name: "  Tools  ".into() }).unwrap();
        assert_eq!(s.macro_folders[0].name, "Tools");
        assign_folder(&mut s, 2, 7, Some(20)).unwrap();
        edit_folder(&mut s, 2, FolderEdit::Rename { id: 20, name: "Support".into() }).unwrap();
        edit_folder(&mut s, 2, FolderEdit::Collapse { id: 20, collapsed: true }).unwrap();
        let json = serde_json::to_string(&s).unwrap();
        let mut restored: Store = serde_json::from_str(&json).unwrap();
        assert!(restored.macro_folders[0].collapsed);
        assert_eq!(restored.macro_folders[0].scripts, vec![7]);
        assert_eq!(selected(&restored.scripts, 2, &[7], 345), original);
        edit_folder(&mut restored, 2, FolderEdit::Remove { id: 20 }).unwrap();
        assert!(restored.macro_folders.is_empty());
        assert_eq!(restored.scripts, original);
        let mut legacy = serde_json::to_value(&s).unwrap();
        legacy.as_object_mut().unwrap().remove("macro_folders");
        let old: Store = serde_json::from_value(legacy).unwrap();
        assert!(old.macro_folders.is_empty());
        assert_eq!(old.scripts, original);
    }

    #[test]
    fn folder_scope_and_single_membership() {
        let mut s = folder_store();
        for name in ["A", "B"] {
            edit_folder(&mut s, 2, FolderEdit::Create { name: name.into() }).unwrap();
        }
        for name in ["", " a ", "Unfiled", "A\nB"] {
            assert!(edit_folder(&mut s, 2, FolderEdit::Create { name: name.into() }).is_err());
        }
        assign_folder(&mut s, 2, 7, Some(20)).unwrap();
        assert!(assign_folder(&mut s, 2, 7, Some(40)).is_err());
        assert!(assign_folder(&mut s, 3, 7, Some(21)).is_err());
        assert!(edit_folder(&mut s, 3, FolderEdit::Remove { id: 20 }).is_err());
        assert_eq!(s.macro_folders[0].scripts, vec![7]);
        assign_folder(&mut s, 2, 7, Some(21)).unwrap();
        assert!(s.macro_folders[0].scripts.is_empty());
        assert_eq!(s.macro_folders[1].scripts, vec![7]);
        unfile(&mut s, 7);
        assert!(s.macro_folders[1].scripts.is_empty());
    }

    #[test]
    fn bulk_copy_excludes_unchecked_members_and_preserves_switches() {
        let mut s = folder_store();
        for id in [4, 5, 6] {
            s.accounts.push(ram_core::model::Account { id, group: "Main".into(), ..Default::default() });
        }
        let mut off = profile();
        off.id = 8;
        off.enabled = false;
        s.scripts.push(off);
        edit_folder(&mut s, 2, FolderEdit::Create { name: "Tools".into() }).unwrap();
        for id in [7, 8] {
            assign_folder(&mut s, 2, id, Some(20)).unwrap();
        }
        let request = serde_json::from_str::<FolderEdit>(
            r#"{"kind":"copy","id":20,"name":"Tools","targets":[3,4,6],"keep_enabled":true}"#
        ).unwrap();
        edit_folder(&mut s, 2, request).unwrap();
        assert_eq!(s.macro_folders.len(), 4);
        assert_eq!(s.scripts.len(), 8);
        assert!(!s.scripts.iter().any(|p| p.account == 5));
        let mut ids = std::collections::HashSet::new();
        for (f, a) in s.macro_folders.iter().zip([2, 3, 4, 6]) {
            assert_eq!(f.account, a);
            assert!(ids.insert(f.id));
            assert_eq!(f.scripts.len(), 2);
            for (&pid, on) in f.scripts.iter().zip([true, false]) {
                assert!(ids.insert(pid));
                let p = s.scripts.iter().find(|p| p.id == pid).unwrap();
                assert_eq!((p.account, p.enabled), (a, on));
            }
        }
    }

    #[test]
    fn bulk_copy_is_atomic_on_conflict_or_invalid_selection() {
        let mut s = folder_store();
        s.accounts.push(ram_core::model::Account { id: 4, ..Default::default() });
        for account in [2, 4] {
            edit_folder(&mut s, account, FolderEdit::Create { name: "Tools".into() }).unwrap();
        }
        assign_folder(&mut s, 2, 7, Some(20)).unwrap();
        let before = serde_json::to_value(&s).unwrap();
        for targets in [vec![], vec![3, 3], vec![3, 2], vec![3, 99], vec![3, 4]] {
            let change = FolderEdit::Copy { id: 20, targets, name: " tools ".into(), keep_enabled: false };
            assert!(edit_folder(&mut s, 2, change).is_err());
            assert_eq!(serde_json::to_value(&s).unwrap(), before);
        }
    }

    #[test]
    fn folder_copies_have_independent_ids_and_switches() {
        let mut s = folder_store();
        edit_folder(&mut s, 2, FolderEdit::Create { name: "Group".into() }).unwrap();
        assign_folder(&mut s, 2, 7, Some(20)).unwrap();
        let copy = |keep_enabled| FolderEdit::Copy { id: 20, targets: vec![3], name: "Group".into(), keep_enabled };
        edit_folder(&mut s, 2, copy(false)).unwrap();
        assert!(edit_folder(&mut s, 2, copy(true)).is_err());
        let id = s.macro_folders[1].id;
        let new_id = s.scripts[1].id;
        assert_ne!(new_id, 7);
        assert_eq!(s.macro_folders[1].scripts, vec![new_id]);
        assert!(selected(&s.scripts, 3, &[new_id], 345).is_empty());
        edit_folder(&mut s, 3, FolderEdit::Enable { id, enabled: true }).unwrap();
        edit_folder(&mut s, 2, FolderEdit::Enable { id: 20, enabled: false }).unwrap();
        assert!(selected(&s.scripts, 2, &[7], 345).is_empty());
        let cloned = selected(&s.scripts, 3, &[new_id], 345);
        assert_eq!(cloned[0].fingerprint, "approved");
        assert_eq!(cloned[0].arguments, profile().arguments);
        assert_eq!(cloned[0].delay, profile().delay);
    }

    fn sample() -> Client {
        Client {
            key: ProcKey {
                pid: 9876,
                start_time: 345,
            },
            account: Some(2),
            tracker: Some("102".into()),
            started: 10,
            joined: false,
            conflict: false,
        }
    }
    #[test]
    fn only_selected_enabled_matching_profiles() {
        let mut profiles = vec![profile()];
        assert_eq!(selected(&profiles, 2, &[7], 345).len(), 1);
        assert!(selected(&profiles, 2, &[7], 0).is_empty());
        assert!(selected(&profiles, 2, &[], 345).is_empty());
        assert!(selected(&profiles, 1, &[7], 345).is_empty());
        profiles[0].enabled = false;
        assert!(selected(&profiles, 2, &[7], 345).is_empty());
    }
    #[test]
    fn wrong_tracker_and_conflicting_account_do_not_launch() {
        let mut a = Automation::default();
        a.enqueue(2, "102".into(), 345, vec![profile()], 10);
        let j = &mut a.jobs[0];
        let mut c = sample();
        c.tracker = Some("103".into());
        let keys = [c.key];
        j.update(std::slice::from_ref(&c), &keys, 12);
        assert_eq!(j.key, None);
        c.tracker = Some("102".into());
        c.account = Some(1);
        j.update(&[c], &keys, 16);
        assert!(j.ended && j.child.is_none() && j.status == "Account mismatch");
    }
    #[test]
    fn stop_scopes_do_not_cross_accounts(){
        let mut a=Automation::default();
        a.enqueue(2,"102".into(),345,vec![profile(),profile()],10);
        let mut other=profile();
        other.account=3;
        a.enqueue(3,"103".into(),345,vec![other],10);
        assert_eq!(a.stop_group(Some(2),true),Ok(2));
        assert!(!a.jobs[2].ended);
        assert_eq!(a.stop_group(Some(2),false),Ok(0));
        assert_eq!(a.stop_group(None,false),Ok(1));
        assert!(a.jobs.iter().all(|j|j.ended));
    }
    #[test]
    fn cancel_and_expiry() {
        let mut a = Automation::default();
        a.enqueue(2, "102".into(), 345, vec![profile(), profile()], 10);
        a.jobs[0].update(&[], &[], 191);
        assert!(a.jobs[0].status.starts_with("Timed out"));
        a.shutdown();
        assert_eq!(a.jobs[1].status, "Stopped");
    }
    #[test]
    fn managed_script_lifecycle() {
        let Ok(test_dir) = std::env::var("GLASS_TEST_DIR") else {
            return;
        };
        let dir = PathBuf::from(test_dir).join(format!("example {}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hello world.ahk");
        let marker = dir.join("result.txt");
        fs::write(&path,"#NoTrayIcon\n#SingleInstance Off\nEnvGet, pid, RAM_CLIENT_PID\nEnvGet, id, RAM_ACCOUNT_ID\nEnvGet, place, RAM_PLACE_ID\nFileAppend, %pid%|%id%|%place%|%1%, result.txt\nSleep, 15000\nExitApp\n").unwrap();
        let mut p = profile();
        p.path = path.display().to_string();
        p.runtime = std::env::var("GLASS_TEST_AHK").unwrap();
        p.fingerprint = check(&p).unwrap();
        let mut a = Automation::default();
        a.enqueue(2, "102".into(), 345, vec![p.clone()], 10);
        let j = &mut a.jobs[0];
        let mut c = sample();
        let alive = [c.key];
        j.update(std::slice::from_ref(&c), &alive, 12);
        assert!(j.due.is_none());
        c.joined = true;
        j.update(std::slice::from_ref(&c), &alive, 14);
        assert!(j.child.is_none() && j.due == Some(16));
        j.update(std::slice::from_ref(&c), &alive, 16);
        let pid = j.child.as_ref().unwrap().id();
        for _ in 0..60 {
            if marker.is_file() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        j.update(std::slice::from_ref(&c), &alive, 18);
        assert_eq!(j.child.as_ref().unwrap().id(), pid);
        j.update(
            &[],
            &[ProcKey {
                pid: 9876,
                start_time: 888,
            }],
            20,
        );
        assert!(j.ended && j.child.is_none());
        assert_eq!(fs::read_to_string(marker).unwrap(), "9876|2|345|one two");
        fs::write(&path, "ExitApp\n").unwrap();
        a.enqueue(2, "102".into(), 345, vec![p], 10);
        let changed = &mut a.jobs[1];
        changed.update(std::slice::from_ref(&c), &alive, 12);
        changed.update(&[c], &alive, 14);
        assert!(changed.ended && changed.status.starts_with("File changed"));
    }
}

#[tauri::command(async)]
pub fn refresh_titles(state: State<'_, Shared>) -> Result<usize, String> {
    use ram_core::platform::HttpApi;
    let ids = {
        let s = state.lock().map_err(|_| "State unavailable")?;
        s.store
            .recent_places
            .iter()
            .filter_map(|id| {
                s.store
                    .games
                    .iter()
                    .find(|g| g.place_id == *id)?
                    .universe_id
            })
            .take(50)
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
    };
    if ids.is_empty() {
        return Ok(0);
    }
    let url = format!(
        "https://games.roblox.com/v1/games?universeIds={}",
        ids.join(",")
    );
    let response = ram_win::WinHttp::new()
        .request("GET", &url, &[("Accept", "application/json")], None, 12000)
        .map_err(|_| "Game lookup failed")?;
    let data: serde_json::Value =
        serde_json::from_slice(&response.body).map_err(|_| "No title data")?;
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    let mut n = 0;
    for row in data["data"].as_array().ok_or("No games returned")? {
        let (Some(uid), Some(title)) = (row["id"].as_u64(), row["name"].as_str()) else {
            continue;
        };
        if title.trim().is_empty() || title == "[TITLE UNAVAILABLE]" {
            continue;
        }
        for g in s
            .store
            .games
            .iter_mut()
            .filter(|g| g.universe_id == Some(uid))
        {
            g.name = title.to_string();
            g.fetched_at = Some(crate::state::now());
            n += 1;
        }
    }
    if n > 0 {
        s.save()
    }
    Ok(n)
}
