//! One explicitly selected Rogue session. No auth or store data reaches the helper.
use crate::state::{AppState, Shared};
use ram_core::platform::ProcKey;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::{
        mpsc::{sync_channel, SyncSender},
        Mutex,
    },
    thread,
};
use tauri::{AppHandle, Emitter, State};
static WORKER: Mutex<Option<Session>> = Mutex::new(None);
struct Session {
    id: u64,
    key: ProcKey,
    tx: SyncSender<String>,
    serial: u64,
}

fn linked(s: &AppState, k: ProcKey) -> Option<u64> {
    let w = s.diag.watched.get(&k)?;
    let id = w.account?;
    let a = s.store.account(id)?;
    crate::rogue::eligible(&w.facts, a.roblox_user_id, w.browser_tracker_id.is_some()).then_some(id)
}
#[tauri::command]
pub fn assist_clients(state: State<'_, Shared>) -> Vec<(u64, u32)> {
    let s = state.lock().unwrap();
    s.diag
        .watched
        .keys()
        .filter_map(|&k| Some((linked(&s, k)?, k.pid)))
        .collect()
}
#[tauri::command]
pub fn assist_stop() {
    WORKER.lock().unwrap().take();
}
pub fn sync(s: &AppState) {
    let mut g = WORKER.lock().unwrap();
    if g.as_ref().is_some_and(|w| linked(s, w.key) != Some(w.id)) {
        g.take();
    }
}
fn spawn(app: AppHandle, s: &AppState, id: u64, key: ProcKey) -> Result<Session, String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    static BIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ramcc.Assist.exe"));
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let hwnd = ram_win::client_ctl::main_window(key.pid).ok_or("Open the selected game window.")?;
    let path = s.data_dir.join(format!(
        "Assist-{}.exe",
        Sha256::digest(BIN)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    ));
    if !path.exists() {
        fs::write(&path, BIN).map_err(|e| e.to_string())?;
    }
    if fs::read(&path).map_err(|e| e.to_string())? != BIN {
        return Err("Helper verification failed.".into());
    }
    let mut child = Command::new(path)
        .args([
            key.pid.to_string(),
            key.start_time.to_string(),
            hwnd.to_string(),
        ])
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child.stdout.take().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let (tx, rx) = sync_channel::<String>(32);
    thread::spawn(move || {
        while let Ok(msg) = rx.recv() {
            if !WORKER
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|w| w.serial == serial)
            {
                break;
            }
            if writeln!(stdin, "{msg}").is_err() {
                break;
            }
        }
        // EOF cancels any run, releases held keys and closes both overlays.
    });
    thread::spawn(move || {
        let send = |data: Value| {
            let _ = app.emit("assist-event", json!({"id":id,"pid":key.pid,"data":data}));
        };
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Ok(data) = serde_json::from_str::<Value>(&line) {
                if WORKER
                    .lock()
                    .unwrap()
                    .as_ref()
                    .is_some_and(|w| w.serial == serial)
                {
                    // A one-shot balance check is scoped to this linked helper.
                    // Never consult cached account data or publish it to the UI.
                    if data["kind"] == "rollBalance" {
                        if let Some(request) = data["request"].as_u64() {
                            let amount = ram_win::hud::silver(key, crate::silver::read);
                            let reply = json!({
                                "cmd":"rollBalance", "request":request,
                                "amount": amount.map(i64::from).unwrap_or(-1)
                            });
                            if let Some(w) = WORKER.lock().unwrap().as_ref().filter(|w| w.serial == serial) {
                                let _ = w.tx.try_send(reply.to_string());
                            }
                        }
                    } else {
                        send(data);
                    }
                }
            }
        }
        let _ = child.wait();
        let mut g = WORKER.lock().unwrap();
        if g.as_ref().is_some_and(|w| w.serial == serial) {
            g.take();
            send(
                json!({"kind":"run","running":false,"message":"Companion closed. Check the selected session."}),
            );
        }
    });
    Ok(Session {
        id,
        key,
        tx,
        serial,
    })
}
#[tauri::command]
pub fn assist_command(
    app: AppHandle,
    state: State<'_, Shared>,
    id: u64,
    pid: u32,
    message: Value,
) -> Result<(), String> {
    let s = state.lock().unwrap();
    let key = s
        .diag
        .watched
        .keys()
        .find(|k| k.pid == pid && linked(&s, **k) == Some(id))
        .copied()
        .ok_or("Join Rogue Lineage on this account first.")?;
    // Only an explicit Day Farm or Gacha action can transfer focus. Do not keep
    // reactivating a client after the user intentionally switches away.
    let day = message["mode"] == "day" && message["options"]["day"] == true;
    let gacha = message["mode"] == "gacha" && message["options"]["gacha"] == true;
    if (day || gacha) && matches!(message["cmd"].as_str(), Some("start" | "testPlay" | "pick" | "inspectNpc" | "testBag" | "testNpc" | "returnMenu")) {
        use ram_core::platform::WindowApi;
        if ram_win::window::foreground_pid() != Some(key.pid) {
            // Windows may deny foreground activation. The helper waits for
            // manual focus and never sends input to a background client.
            let _ = ram_win::WinWindows::new(0).focus(key);
        }
    }
    let mut worker = WORKER.lock().unwrap();
    if !worker.as_ref().is_some_and(|w| w.key == key && w.id == id) {
        worker.take();
        *worker = Some(spawn(app, &s, id, key)?);
    }
    worker
        .as_ref()
        .unwrap()
        .tx
        .try_send(message.to_string())
        .map_err(|_| "Companion busy. Please retry.".into())
}
