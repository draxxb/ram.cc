//! Window close signals for the opt-in HUD reader. Nothing is injected into
//! the client. Only a foreground, linked window can trigger Alt+F4.
use ram_core::platform::ProcKey;
use std::sync::{Arc, Mutex};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    System::Threading::{GetCurrentThreadId, PROCESS_QUERY_LIMITED_INFORMATION},
    UI::{
        Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK},
        WindowsAndMessaging::*,
    },
};

const REFRESH: u32 = WM_APP + 61;
const BUTTON: u32 = WM_APP + 62;
const MENU_CLICK: u32 = WM_APP + 63;
const PLAY_CLICK: u32 = WM_APP + 64;
const F4: u32 = 0x73;
thread_local! {
    static PLAYER: std::cell::Cell<Option<HWND>>=const{std::cell::Cell::new(None)};
    static ALT_FOUR:std::cell::RefCell<Option<Box<dyn Fn()>>>=const{std::cell::RefCell::new(None)};
}
// Windows reserves Alt+F4 on many desktops. This observer only exists while
// the eligible player is foreground. It never consumes, stores or replays input.
unsafe extern "system" fn close_chord(code: i32, msg: WPARAM, data: LPARAM) -> LRESULT {
    if code == 0 && msg.0 == WM_SYSKEYDOWN as usize && data.0 != 0 {
        let e = &*(data.0 as *const KBDLLHOOKSTRUCT);
        if e.vkCode == F4 && e.flags.contains(LLKHF_ALTDOWN) {
            let _ = ALT_FOUR.try_with(|f| {
                if let Ok(cb) = f.try_borrow() {
                    if let Some(run) = cb.as_ref() {
                        run()
                    }
                }
            });
        }
    }
    CallNextHookEx(None, code, msg, data)
}
// Only while the linked game is foreground. Pass input through immediately.
// Post a button hint, never a coordinate. Capturing pixels here would delay input.
unsafe extern "system" fn game_click(code: i32, msg: WPARAM, data: LPARAM) -> LRESULT {
    if code == 0 && msg.0 == WM_LBUTTONDOWN as usize && data.0 != 0 {
        let _ = PLAYER.try_with(|player| {
            let Some(wnd) = player.get() else { return };
            if GetForegroundWindow() != wnd {
                return;
            }
            let p = (*(data.0 as *const MSLLHOOKSTRUCT)).pt;
            let signal = match client_zone(wnd, p, true) {
                Some(Signal::MenuArea) => MENU_CLICK,
                Some(Signal::PlayArea) => PLAY_CLICK,
                _ => return,
            };
            let _ = PostThreadMessageW(
                GetCurrentThreadId(),
                signal,
                WPARAM(0),
                LPARAM(wnd.0 as isize),
            );
        });
    }
    CallNextHookEx(None, code, msg, data)
}
fn release_mouse(h: &mut Option<HHOOK>) {
    PLAYER.with(|p| p.set(None));
    if let Some(h) = h.take() {
        unsafe {
            let _ = UnhookWindowsHookEx(h);
        }
    }
}
fn disarm(h: &mut Option<HHOOK>) {
    if let Some(h) = h.take() {
        unsafe {
            let _ = UnhookWindowsHookEx(h);
        }
    }
    ALT_FOUR.with(|f| *f.borrow_mut() = None)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Caption,
    Shortcut,
    NearCaption,
    MenuArea,
    MenuClick,
    PlayClick,
    PlayArea,
    Unavailable,
}
pub struct Monitor {
    thread: u32,
    keys: Arc<Mutex<Vec<ProcKey>>>,
}
impl Monitor {
    pub fn start(handler: impl FnMut(ProcKey, Signal) + Send + 'static) -> Option<Self> {
        let keys = Arc::new(Mutex::new(Vec::new()));
        let shared = keys.clone();
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("HUD close events".into())
            .spawn(move || unsafe {
                let mut m = MSG::default();
                let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
                let thread = GetCurrentThreadId();
                if tx.send(thread).is_ok() {
                    pump(shared, handler)
                }
            })
            .ok()?;
        Some(Self {
            thread: rx.recv().ok()?,
            keys,
        })
    }
    pub fn set(&self, mut targets: Vec<ProcKey>) {
        targets.sort();
        let Ok(mut keys) = self.keys.lock() else {
            return;
        };
        if *keys == targets {
            return;
        }
        *keys = targets;
        drop(keys);
        unsafe {
            let _ = PostThreadMessageW(self.thread, REFRESH, WPARAM(0), LPARAM(0));
        }
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}
unsafe extern "system" fn notification(
    _: HWINEVENTHOOK,
    event: u32,
    wnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let msg = if event == EVENT_SYSTEM_FOREGROUND {
        REFRESH
    } else {
        BUTTON
    };
    let _ = PostThreadMessageW(GetCurrentThreadId(), msg, WPARAM(0), LPARAM(wnd.0 as isize));
}
fn active(keys: &Mutex<Vec<ProcKey>>) -> Option<(ProcKey, HWND)> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let key = keys.lock().ok()?.iter().find(|k| k.pid == pid).copied()?;
        let _guard = crate::util::open_verified(key, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
        (crate::client_ctl::main_window(pid)? == hwnd.0 as isize).then_some((key, hwnd))
    }
}
unsafe fn at_close(wnd: HWND, p: POINT) -> bool {
    let mut r = RECT::default();
    if GetWindowRect(wnd, &mut r).is_err() {
        return false;
    }
    if p.x < r.right - 160 || p.x >= r.right || p.y < r.top || p.y > r.top + 90 {
        return false;
    }
    let coord = (p.x & 65535) | ((p.y & 65535) << 16);
    let mut hit = 0;
    let _ = SendMessageTimeoutW(
        wnd,
        WM_NCHITTEST,
        WPARAM(0),
        LPARAM(coord as isize),
        SMTO_ABORTIFHUNG | SMTO_BLOCK,
        16,
        Some(&mut hit),
    );
    hit == HTCLOSE as usize
}

// The existing pointer check wakes the reader only near the two game
// buttons. Hovering cannot confirm Play: we verify the start screen and
// its subsequent disappearance in the foreground client.
fn game_zone(width: i32, height: i32, x: i32, y: i32) -> Option<Signal> {
    if !(0..width).contains(&x) || !(0..height).contains(&y) {
        return None;
    }
    if x < 176 && (150..=274).contains(&(height - y)) {
        return Some(Signal::PlayArea);
    }
    if (40..=122).contains(&y)
        && ((242..=372).contains(&(width - x)) || (80..=87).contains(&(100 * x / width)))
    {
        return Some(Signal::MenuArea);
    }
    None
}
fn click_zone(width: i32, height: i32, x: i32, y: i32) -> Option<Signal> {
    match game_zone(width, height, x, y)? {
        Signal::MenuArea if (width - x - 311).abs() <= 28 && (y - 78).abs() <= 13 => {
            Some(Signal::MenuArea)
        }
        Signal::PlayArea if x <= 110 && (height - y - 218).abs() <= 16 => Some(Signal::PlayArea),
        _ => None,
    }
}
unsafe fn client_zone(wnd: HWND, mut p: POINT, click: bool) -> Option<Signal> {
    use windows::Win32::Graphics::Gdi::ScreenToClient;

    if !ScreenToClient(wnd, &mut p).as_bool() {
        return None;
    }
    let mut rect = RECT::default();
    GetClientRect(wnd, &mut rect).ok()?;
    if click {
        click_zone(rect.right, rect.bottom, p.x, p.y)
    } else {
        game_zone(rect.right, rect.bottom, p.x, p.y)
    }
}

unsafe fn pump(keys: Arc<Mutex<Vec<ProcKey>>>, handler: impl FnMut(ProcKey, Signal) + 'static) {
    let handler = std::rc::Rc::new(std::cell::RefCell::new(handler));
    let focus = SetWinEventHook(
        EVENT_SYSTEM_FOREGROUND,
        EVENT_SYSTEM_FOREGROUND,
        None,
        Some(notification),
        0,
        0,
        WINEVENT_OUTOFCONTEXT,
    );
    let mut capture = HWINEVENTHOOK::default();
    let mut current = None;
    let mut shortcut = None;
    let mut mouse = None;
    let mut timer = 0;
    let mut near = false;
    let mut zone = None;
    let mut m = MSG::default();
    while GetMessageW(&mut m, None, 0, 0).0 > 0 {
        match m.message {
            REFRESH => {
                let next = active(&keys);
                if next == current {
                    continue;
                }
                release_mouse(&mut mouse);
                disarm(&mut shortcut);
                if timer != 0 {
                    let _ = KillTimer(None, timer);
                    timer = 0
                }
                if !capture.0.is_null() {
                    let _ = UnhookWinEvent(capture);
                    capture = HWINEVENTHOOK::default()
                }
                current = next;
                near = false;
                zone = None;
                if let Some((key, window)) = current {
                    if !focus.0.is_null() {
                        PLAYER.with(|p| p.set(Some(window)));
                        mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(game_click), None, 0).ok();
                        let callback = handler.clone();
                        ALT_FOUR.with(|f| {
                            *f.borrow_mut() = Some(Box::new(move || {
                                if GetForegroundWindow() == window {
                                    if let Ok(mut run) = callback.try_borrow_mut() {
                                        run(key, Signal::Shortcut)
                                    }
                                }
                            }))
                        });
                        shortcut =
                            SetWindowsHookExW(WH_KEYBOARD_LL, Some(close_chord), None, 0).ok();
                    }
                    if shortcut.is_none() {
                        (handler.borrow_mut())(key, Signal::Unavailable)
                    }
                    capture = SetWinEventHook(
                        EVENT_SYSTEM_CAPTURESTART,
                        EVENT_SYSTEM_CAPTURESTART,
                        None,
                        Some(notification),
                        key.pid,
                        0,
                        WINEVENT_OUTOFCONTEXT,
                    );
                    // Recheck for a start screen when switching back to a linked window.
                    (handler.borrow_mut())(key, Signal::PlayArea);
                    timer = SetTimer(None, 0, 100, None);
                }
            }
            MENU_CLICK | PLAY_CLICK => {
                let Some((key, wnd)) = current else { continue };
                if m.lParam.0 == wnd.0 as isize && active(&keys) == current {
                    (handler.borrow_mut())(
                        key,
                        if m.message == MENU_CLICK {
                            Signal::MenuClick
                        } else {
                            Signal::PlayClick
                        },
                    );
                }
            }
            BUTTON | WM_TIMER => {
                let Some((key, wnd)) = current else { continue };
                if GetForegroundWindow() != wnd {
                    let _ = PostThreadMessageW(GetCurrentThreadId(), REFRESH, WPARAM(0), LPARAM(0));
                    continue;
                }
                if m.message == BUTTON && m.lParam.0 != wnd.0 as isize {
                    continue;
                }
                let mut p = POINT::default();
                if GetCursorPos(&mut p).is_err() {
                    continue;
                }
                let inside = at_close(wnd, p);
                if inside && (!near || m.message == BUTTON) && active(&keys) == current {
                    (handler.borrow_mut())(
                        key,
                        if m.message == BUTTON {
                            Signal::Caption
                        } else {
                            Signal::NearCaption
                        },
                    );
                }
                near = inside;
                let next = client_zone(wnd, p, false);
                if next != zone {
                    zone = next;
                    if let Some(event) = zone {
                        if active(&keys) == current {
                            (handler.borrow_mut())(key, event)
                        }
                    }
                }
            }
            _ => {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
    release_mouse(&mut mouse);
    disarm(&mut shortcut);
    if timer != 0 {
        let _ = KillTimer(None, timer);
    }
    if !capture.0.is_null() {
        let _ = UnhookWinEvent(capture);
    }
    if !focus.0.is_null() {
        let _ = UnhookWinEvent(focus);
    }
}

#[cfg(test)]
mod area_tests {
    use super::*;
    #[test]
    fn reference_mouse_zones() {
        assert_eq!(click_zone(1910, 1007, 1599, 78), Some(Signal::MenuArea));
        assert_eq!(click_zone(1910, 1007, 1650, 78), None);
        assert_eq!(click_zone(1907, 1007, 65, 789), Some(Signal::PlayArea));
        assert_eq!(click_zone(1907, 1007, 65, 819), None);
        assert_eq!(
            game_zone(1910, 1007, 1599, 101 - 23),
            Some(Signal::MenuArea)
        );
        assert_eq!(game_zone(1907, 1007, 65, 789), Some(Signal::PlayArea));
        assert_eq!(game_zone(1907, 1007, 954, 502), None);
        assert_eq!(game_zone(1907, 1007, -50, 789), None);
    }
}
