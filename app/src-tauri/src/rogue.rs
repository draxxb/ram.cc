//! Opt-in Rogue Lineage counter. Match four ivory cells and their separator,
//! normalize dark ink to digit boxes, then require independent matching frames.
use crate::state::{now, Shared};
use ram_core::model::HudReads;
use ram_core::{clientlog::LogFacts, model::RogueReading, platform::ProcKey};
use tauri::{AppHandle, Emitter, Manager, State};

// Published place IDs for universe 1087859240. Unknown or missing places fail closed.
pub(crate) fn eligible(f: &LogFacts, expected: Option<u64>, matched_launch: bool) -> bool {
    matches!(
        f.place_id,
        Some(3016661674 | 3541987450 | 5208655184 | 12687102410)
    ) && f.in_game
        // Roblox can finish tearing down the old connection AFTER the new
        // replicator starts. A timing-only teardown on a teleport is ambiguous.
        && (!f.disconnected || (f.teleporting && f.joins > 1 && f.reason_is_weak))
        && !f.shutdown
        && !f.left
        && !f.changing_place
        && !f.auth_failed
        && match (expected, f.user_id) {
            (Some(a), Some(b)) => a == b,
            _ => matched_launch,
        }
}

struct Frame<'a> {
    w: usize,
    h: usize,
    b: &'a [u8],
}
impl Frame<'_> {
    fn paper(&self, x: usize, y: usize) -> bool {
        let i = (y * self.w + x) * 4;
        let (r, g, b) = (self.b[i + 2], self.b[i + 1], self.b[i]);
        r >= 219 && g >= 206 && b >= 180 && r >= g && g >= b && (9..=61).contains(&(r - b))
    }
    fn green(&self, x: usize, y: usize) -> u8 {
        self.b[(y * self.w + x) * 4 + 1]
    }
    fn run(&self, x: usize, y: usize) -> usize {
        let mut end = x;
        while end < self.w && self.paper(end, y) {
            end += 1
        }
        end - x
    }
    fn cell(&self, x: usize, y: usize, w: usize) -> Option<(usize, usize)> {
        let mut start = x;
        while start < self.w && !self.paper(start, y) && start - x <= w {
            start += 1
        }
        let width = self.run(start, y);
        if width * 4 < w * 3 || width * 4 > w * 5 || start + width >= self.w {
            return None;
        }
        Some((start, width))
    }
    fn candidate(&self, x: usize, y: usize, w: usize, flags: HudReads) -> Option<Sample> {
        if x == 0 || x + 4 * w >= self.w || y == 0 || y + w >= self.h {
            return None;
        }
        let (b, bw) = self.cell(x + w, y, w)?;
        if (b - x - w) * 3 < w || b - x - w > w {
            return None;
        }
        let (c, cw) = self.cell(b + bw, y, w)?;
        let (d, dw) = self.cell(c + cw, y, w)?;
        if c - b - bw > w / 4 + 1 || d - c - cw > w / 4 + 1 {
            return None;
        }
        let mut digits = [None; 4];
        for (i, (left, width)) in [(x, w), (b, bw), (c, cw), (d, dw)].into_iter().enumerate() {
            let edge = left + width / 10;
            let mut top = y;
            while top > 0 && y - top <= width / 3 && self.paper(edge, top - 1) {
                top -= 1
            }
            if top == 0 || y - top > width / 3 {
                return None;
            }
            let mut bottom = y;
            while bottom < self.h && bottom - y <= 2 * width && self.paper(edge, bottom) {
                bottom += 1
            }
            let h = bottom - top;
            if h < width || h * 10 > width * 15 || bottom >= self.h {
                return None;
            }
            if self.green(left - 1, y + h / 2) > 155 || self.green(left + width, y + h / 2) > 155 {
                return None;
            }
            if (i == 0 && flags.lives) || (i > 0 && flags.days) {
                digits[i] = self.digit(left, top, width, h);
            }
        }
        // Require the entire four-cell frame, but a poor match on one side
        // of the separator must not discard a good reading on the other.
        let days = match digits {
            [_, Some(a), Some(b), Some(c)] => Some(100 * a as u16 + 10 * b as u16 + c as u16),
            _ => None,
        };
        Sample { lives: digits[0], days, silver: None }.any()
    }
    fn digit(&self, x: usize, y: usize, w: usize, h: usize) -> Option<u8> {
        let (mut x0, mut x1, mut y0, mut y1) = (w, 0, h, 0);
        for dy in 1..h - 1 {
            for dx in 1..w - 1 {
                if self.green(x + dx, y + dy) < 160 {
                    x0 = x0.min(dx);
                    x1 = x1.max(dx);
                    y0 = y0.min(dy);
                    y1 = y1.max(dy)
                }
            }
        }
        if x1 < x0 || y1 < y0 {
            return None;
        }
        let (iw, ih) = (1 + x1 - x0, 1 + y1 - y0);
        if ih * 10 < h * 4 || ih * 10 > h * 9 || iw * 10 > w * 8 || iw * 10 > ih * 11 {
            return None;
        }
        if iw * 10 <= ih * 4 {
            let tall = (x0..=x1).any(|dx| {
                (y0..=y1)
                    .filter(|dy| self.green(x + dx, y + *dy) < 168)
                    .count()
                    * 5
                    >= ih * 4
            });
            return tall.then_some(1);
        }
        // Each row is a five-bit stroke template. Alternative forms cover
        // common font weights and antialiased corners.
        let mut grid = [0f32; 45];
        for gy in 0..9 {
            for gx in 0..5 {
                for sy in 0..4 {
                    for sx in 0..4 {
                        let dx = (gx * 8 + 2 * sx + 1) * iw / 40;
                        let dy = (gy * 8 + 2 * sy + 1) * ih / 72;
                        let ink = (240. - self.green(x + x0 + dx, y + y0 + dy) as f32) / 190.;
                        grid[gy * 5 + gx] += ink.clamp(0., 1.) / 16.;
                    }
                }
            }
        }
        classify(&grid)
    }
}
const TEMPLATES: &[(u8, [u8; 9])] = &[
    (0, [14, 27, 17, 17, 17, 17, 17, 27, 14]),
    (0, [14, 17, 17, 17, 17, 17, 17, 17, 14]),
    (1, [12, 28, 4, 4, 4, 4, 4, 4, 14]),
    (2, [14, 27, 17, 1, 2, 4, 8, 16, 31]),
    (2, [14, 17, 1, 1, 2, 4, 8, 16, 31]),
    (3, [14, 27, 1, 6, 3, 1, 17, 27, 14]),
    (3, [14, 17, 1, 2, 6, 1, 1, 17, 14]),
    (4, [2, 6, 6, 10, 10, 18, 31, 2, 2]),
    (4, [2, 6, 10, 10, 18, 31, 2, 2, 2]),
    // Compact nine-pixel HUD font. The crossbar is above the midpoint
    // and the bottom stroke is offset to the left.
    (5, [31, 24, 30, 30, 3, 1, 3, 30, 28]),
    (5, [31, 16, 16, 30, 3, 1, 1, 17, 14]),
    (5, [31, 16, 16, 30, 17, 1, 1, 17, 14]),
    (6, [6, 8, 16, 30, 19, 17, 17, 27, 14]),
    (6, [14, 17, 16, 30, 17, 17, 17, 17, 14]),
    (7, [31, 1, 2, 2, 4, 4, 8, 8, 8]),
    (7, [31, 1, 1, 2, 2, 4, 4, 8, 8]),
    (8, [14, 27, 19, 14, 27, 17, 17, 27, 14]),
    (8, [14, 27, 17, 10, 14, 27, 17, 27, 14]),
    (8, [14, 17, 17, 17, 14, 17, 17, 17, 14]),
    (9, [14, 27, 17, 17, 19, 15, 1, 2, 12]),
    (9, [14, 17, 17, 17, 17, 15, 1, 17, 14]),
];
fn classify(grid: &[f32; 45]) -> Option<u8> {
    let mut scores = [f32::MAX; 10];
    for (n, rows) in TEMPLATES {
        let mut cost = 0.;
        for (i, v) in grid.iter().enumerate() {
            let ink = ((rows[i / 5] >> (4 - i % 5)) & 1) as f32;
            cost += (ink - v) * (ink - v);
        }
        scores[*n as usize] = scores[*n as usize].min(cost / 45.);
    }
    let mut order = [0usize, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    order.sort_by(|a, b| scores[*a].total_cmp(&scores[*b]));
    let (a, b) = (order[0], order[1]);
    (scores[a] < 0.215 && scores[b] - scores[a] > 0.009).then_some(a as u8)
}
#[cfg(test)]
fn read(w: usize, bytes: &[u8]) -> Option<(u8, u16)> {
    let v = read_enabled(w, bytes, HudReads::default())?;
    Some((v.lives?, v.days?))
}
fn read_enabled(w: usize, bytes: &[u8], flags: HudReads) -> Option<Sample> {
    if w < 45 || bytes.len() % (4 * w) != 0 {
        return None;
    }
    let h = bytes.len() / (4 * w);
    let f = Frame { w, h, b: bytes };
    let mut result = None;
    for y in 1..h.saturating_sub(8) {
        let mut x = 1;
        while x < w.saturating_sub(32) {
            if !f.paper(x, y) {
                x += 1;
                continue;
            }
            let n = f.run(x, y);
            if (8..=48).contains(&n) {
                if let Some(found) = f.candidate(x, y, n, flags) {
                    if result.is_some_and(|old| old != found) {
                        return None;
                    }
                    result = Some(found);
                }
            }
            x += n + 1;
        }
    }
    result
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum PlayPhase {
    #[default]
    Normal,
    StartScreen,
    Loading,
}

/// Roblox may reuse the same process and place for several joins. Each
/// join gets a separate scan budget and no frame from the previous server.
#[derive(Default)]
pub struct Budget {
    joins: u32,
    phase: PlayPhase,
    probe_until: i64,
    collected: Sample,
    tracker: Tracker,
    next_background: i64,
    preview: Option<(i64, Sample)>,
    zero_since: Option<i64>,
    silver_candidate: Option<(i64, u32)>,
    attempts: u8,
    next: i64,
    stopped: bool,
    final_candidate: Option<(u64, u64, RogueReading)>,
}
impl Budget {
    fn sync_join(&mut self, joins: u32, t: i64) -> bool {
        if self.joins == joins {
            return false;
        }
        let rejoin = self.joins != 0;
        let after_play = self.phase != PlayPhase::Normal;
        // Give the old HUD time to disappear after a teleport or quick rejoin.
        *self = Self {
            joins,
            phase: if after_play {
                PlayPhase::Loading
            } else {
                PlayPhase::Normal
            },
            next: if rejoin { t + 3 } else { 0 },
            ..Self::default()
        };
        true
    }
    fn menu_pair(&mut self, t: i64, fresh: Option<Sample>) -> Option<Sample> {
        let old = self
            .preview
            .take()
            .filter(|(at, _)| (0..=3).contains(&(t - *at)))
            .map(|(_, v)| v)
            .unwrap_or_default();
        let v = fresh.unwrap_or_default();
        Sample {
            lives: v.lives.or(old.lives),
            days: v.days.or(old.days),
            silver: v.silver.or(old.silver),
        }
        .any()
    }
    // A missing digit is not a conflicting balance. A new value, game join,
    // or start screen invalidates the previous candidate immediately.
    fn confirm_fields(
        &mut self,
        t: i64,
        value: Option<Sample>,
        mut pair: Option<Sample>,
    ) -> Option<Sample> {
        if let Some(v) = value {
            if v.lives.is_some() && self.collected.lives != v.lives {
                self.collected.lives = None;
            }
            if v.days.is_some() && self.collected.days != v.days {
                self.collected.days = None;
            }
        }
        if let Some(amount) = value.and_then(|v| v.silver) {
            if self.collected.silver != Some(amount) {
                self.collected.silver = None;
            }
            if self
                .silver_candidate
                .is_some_and(|(at, old)| old == amount && (0..=6).contains(&(t - at)))
            {
                pair.get_or_insert_with(Sample::default).silver = Some(amount);
            }
            self.silver_candidate = Some((t, amount));
        }
        pair
    }
    // A zero can be the initial loading balance. Only commit it if it
    // survives a second check after the other HUD fields have appeared.
    fn settle(
        &mut self,
        t: i64,
        value: Option<Sample>,
        mut confirmed: Option<Sample>,
    ) -> Option<Sample> {
        if value.and_then(|v| v.silver) == Some(0) {
            let start = *self.zero_since.get_or_insert(t);
            if t - start < 6 {
                if let Some(v) = &mut confirmed {
                    v.silver = None
                }
            }
        } else {
            self.zero_since = None
        }
        confirmed.and_then(Sample::any)
    }
    fn add_pair(&mut self, pair: Option<Sample>, flags: HudReads) -> bool {
        if let Some(p) = pair {
            self.collected.lives = p.lives.or(self.collected.lives);
            self.collected.days = p.days.or(self.collected.days);
            self.collected.silver = p.silver.or(self.collected.silver);
        }
        self.collected.complete(flags)
    }
    pub fn ready(&self, t: i64) -> bool {
        (self.probe_until > 0 && t <= self.probe_until) || (!self.stopped && t >= self.next)
    }
    fn enter_start(&mut self, t: i64) {
        *self = Self {
            joins: self.joins,
            phase: PlayPhase::StartScreen,
            next: t + 2,
            ..Self::default()
        };
    }
    fn leave_start(&mut self, t: i64) {
        self.phase = PlayPhase::Loading;
        self.next = t + 3;
        self.probe_until = 0;
    }
    fn record(&mut self, t: i64, once: bool, seen: bool, confirmed: bool, interval: u32) {
        if self.phase == PlayPhase::Loading {
            if !confirmed {
                self.attempts = self.attempts.saturating_add(1);
                self.next = t + if self.attempts <= 4 {
                    2
                } else if self.attempts <= 10 {
                    4
                } else if self.attempts <= 20 {
                    8
                } else {
                    16
                };
                return;
            }
            self.phase = PlayPhase::Normal;
        }
        self.attempts = self.attempts.saturating_add(1);
        self.stopped = once && (confirmed || self.attempts >= 12);
        let wait = if confirmed {
            interval.clamp(2, 60) as i64
        } else if seen {
            2
        } else if self.attempts < 3 {
            4
        } else if self.attempts < 6 {
            8
        } else {
            16
        };
        self.next = t + wait;
        if confirmed {
            self.attempts = 0;
        }
    }
}
pub fn reset_account(s: &mut crate::state::AppState, id: u64) {
    if s.hud.active == Some(id) {
        s.hud = Default::default();
    }
    for w in s
        .diag
        .watched
        .values_mut()
        .filter(|w| w.account == Some(id))
    {
        w.hud = Default::default()
    }
    if let Some(m) = s.close_monitor.as_ref() {
        m.set(
            s.diag
                .watched
                .keys()
                .filter(|k| target(s, **k).is_some())
                .copied()
                .collect(),
        );
    }
}
pub fn reset_tracking(s: &mut crate::state::AppState) {
    s.close_monitor = None;
    s.hud = Default::default();
    for w in s.diag.watched.values_mut() {
        w.hud = Default::default();
    }
}
#[tauri::command]
pub fn rescan(state: State<'_, Shared>) -> Result<(), String> {
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    reset_tracking(&mut s);
    Ok(())
}

#[derive(Default)]
pub struct Tracker {
    pub status: String,
    last: Option<(ProcKey, u64, u64, Sample)>,
    due: i64,
    pub active: Option<u64>,
}
impl Tracker {
    fn reset(&mut self, msg: &str) {
        self.last = None;
        if self.status != msg {
            self.status.clear();
            self.status.push_str(msg);
        }
        self.active = None;
        self.due = 0;
    }
    fn observe(
        &mut self,
        k: ProcKey,
        id: u64,
        place: u64,
        value: Option<Sample>,
        t: i64,
        interval: u32,
    ) -> Option<Sample> {
        self.active = Some(id);
        let Some(v) = value else {
            self.reset("HUD not found · keep the counter visible");
            self.active = Some(id);
            return None;
        };
        let sample = (k, id, place, v);
        let matched = self
            .last
            .filter(|(p, a, g, _)| (*p, *a, *g) == (k, id, place))
            .and_then(|(_, _, _, prior)| prior.paired(v));
        let confirmed = matched.is_some();
        self.last = Some(sample);
        self.status = if confirmed {
            "Reading confirmed"
        } else {
            "Checking a second frame"
        }
        .into();
        self.due = t + if confirmed {
            interval.clamp(2, 60) as i64
        } else {
            2
        };
        matched
    }
}
pub fn target(s: &crate::state::AppState, k: ProcKey) -> Option<(u64, u64)> {
    if !s.store.settings.rogue_enabled {
        return None;
    }
    let w = s.diag.watched.get(&k)?;
    let id = w.account?;
    let a = s.store.account(id)?;
    if !a.hud_reads.any() || !eligible(&w.facts, a.roblox_user_id, w.browser_tracker_id.is_some()) {
        return None;
    }
    Some((id, w.facts.place_id?))
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Sample {
    lives: Option<u8>,
    days: Option<u16>,
    silver: Option<u32>,
}
impl Sample {
    fn any(self) -> Option<Self> {
        (self.lives.is_some() || self.days.is_some() || self.silver.is_some()).then_some(self)
    }
    fn paired(self, other: Self) -> Option<Self> {
        Self {
            lives: self.lives.filter(|v| Some(*v) == other.lives),
            days: self.days.filter(|v| Some(*v) == other.days),
            silver: self.silver.filter(|v| Some(*v) == other.silver),
        }
        .any()
    }
    fn complete(self, flags: HudReads) -> bool {
        (!flags.lives || self.lives.is_some())
            && (!flags.days || self.days.is_some())
            && (!flags.silver || self.silver.is_some())
    }
    fn reading(self, t: i64, source: &str) -> RogueReading {
        RogueReading {
            lives: self.lives,
            days: self.days,
            silver: self.silver,
            lives_at: self.lives.map(|_| t),
            days_at: self.days.map(|_| t),
            silver_at: self.silver.map(|_| t),
            at: t,
            source: source.into(),
        }
    }
}
fn capture(key: ProcKey, flags: HudReads) -> Option<Sample> {
    let mut v = Sample::default();
    // The balance disappears immediately when the menu takes over.
    if flags.silver {
        v.silver = ram_win::hud::silver(key, crate::silver::read)
    }
    if flags.lives || flags.days {
        if let Some(center) = ram_win::hud::sample(key, |w, b| read_enabled(w, b, flags)) {
            v.lives = center.lives;
            v.days = center.days;
        }
    }
    v.any()
}
fn retain_previous(r: &mut RogueReading, old: Option<&RogueReading>) {
    let Some(old) = old else { return };
    if r.lives.is_none() {
        r.lives = old.lives;
        r.lives_at = old.lives.map(|_| old.lives_at.unwrap_or(old.at))
    }
    if r.days.is_none() {
        r.days = old.days;
        r.days_at = old.days.map(|_| old.days_at.unwrap_or(old.at))
    }
    if r.silver.is_none() {
        r.silver = old.silver;
        r.silver_at = old.silver_at
    }
}
fn flags_for(s: &crate::state::AppState, id: u64) -> HudReads {
    s.store
        .account(id)
        .map(|a| a.hud_reads)
        .unwrap_or(HudReads {
            lives: false,
            days: false,
            silver: false,
        })
}

// Never substitute the old reading for a final one. Bound retries so a missing
// counter can't stall the close flow. The caller requests close only on success.
fn final_pair(mut next: impl FnMut() -> Option<Sample>, flags: HudReads) -> Option<Sample> {
    let mut last: Option<Sample> = None;
    for _ in 0..5 {
        let current = next();
        if let (Some(a), Some(b)) = (last, current) {
            if let Some(pair) = a.paired(b).filter(|v| v.complete(flags)) {
                return Some(pair);
            }
        }
        last = current;
    }
    None
}

pub fn before_close(app: &AppHandle, key: ProcKey, expected: (u64, u64)) -> Result<bool, String> {
    use ram_core::platform::WindowApi;
    let shared = app.state::<Shared>();
    if ram_win::WinWindows::new(0).focus(key).is_err() {
        return Ok(false);
    }
    let flags = {
        let s = shared.lock().map_err(|_| "State unavailable")?;
        flags_for(&s, expected.0)
    };
    let final_reading = final_pair(
        || {
            std::thread::sleep(std::time::Duration::from_millis(190));
            {
                let s = shared.lock().ok()?;
                if target(&s, key) != Some(expected) || flags_for(&s, expected.0) != flags {
                    return None;
                }
            }
            capture(key, flags)
        },
        flags,
    );
    let Some(value) = final_reading else {
        return Ok(false);
    };
    let mut s = shared.lock().map_err(|_| "State unavailable")?;
    if s.read_only || target(&s, key) != Some(expected) || flags_for(&s, expected.0) != flags {
        return Ok(false);
    }
    let mut saved = s.store.clone();
    let Some(a) = saved.account_mut(expected.0) else {
        return Ok(false);
    };
    let mut reading = value.reading(now(), "Save & close");
    retain_previous(&mut reading, a.rogue.as_ref());
    a.rogue = Some(reading);
    s.store_file.save(&saved).map_err(|e| e.to_string())?;
    s.store = saved;
    if let Some(w) = s.diag.watched.get_mut(&key) {
        w.hud.stopped = true
    }
    s.hud.reset("Final reading saved");
    s.hud.active = Some(expected.0);
    drop(s);
    let _ = app.emit("account-updated", expected.0);
    Ok(true)
}

// A hint only requests a check. No click is synthesized and no values are
// accepted while the two start-menu labels are visible.
fn set_start_screen(s: &mut AppState, key: ProcKey, id: u64, t: i64) {
    let Some(w) = s.diag.watched.get_mut(&key) else {
        return;
    };
    let changed = w.hud.phase != PlayPhase::StartScreen;
    w.hud.enter_start(t);
    if changed {
        s.hud.reset("Start screen · waiting for Play");
        s.hud.active = Some(id);
    }
}

pub fn tick(app: &AppHandle) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WORKING: AtomicBool = AtomicBool::new(false);
    let shared = app.state::<Shared>();
    let t = now();
    let foreground = ram_win::client_ctl::foreground_pid();
    let keys = {
        let Ok(s) = shared.lock() else { return };
        if s.read_only || !s.store.settings.rogue_enabled {
            return;
        }
        s.diag
            .watched
            .iter()
            .filter_map(|(key, w)| {
                (w.hud.ready(t)
                    && (Some(key.pid) == foreground || t >= w.hud.next_background)
                    && target(&s, *key).is_some())
                .then_some(*key)
            })
            .collect::<Vec<_>>()
    };
    if let Some(&key) = keys.iter().find(|k| Some(k.pid) == foreground) {
        tick_window(app, key, false);
    }
    // Never block the client watcher on an unresponsive covered window.
    // One short-lived worker handles all background clients serially.
    if keys.iter().any(|k| Some(k.pid) != foreground) && !WORKING.swap(true, Ordering::AcqRel) {
        let handle = app.clone();
        if std::thread::Builder::new()
            .name("Background HUD".into())
            .spawn(move || {
                struct Guard;
                impl Drop for Guard {
                    fn drop(&mut self) {
                        WORKING.store(false, Ordering::Release);
                    }
                }
                let _guard = Guard;
                for key in keys {
                    if Some(key.pid) != foreground {
                        tick_window(&handle, key, true);
                    }
                }
            })
            .is_err()
        {
            WORKING.store(false, Ordering::Release);
        }
    }
}
fn tick_window(app: &AppHandle, key: ProcKey, background: bool) {
    let shared = app.state::<Shared>();
    let t = now();
    let (id, place, interval, flags, joins, phase, probe, scan) = {
        let Ok(s) = shared.lock() else { return };
        if s.read_only {
            return;
        }
        let Some((id, place)) = target(&s, key) else {
            return;
        };
        let budget = &s.diag.watched[&key].hud;
        if !budget.ready(t) {
            return;
        }
        let scan = !budget.stopped && t >= budget.next && budget.tracker.due <= t;
        let probe = budget.phase != PlayPhase::Normal
            || budget.probe_until >= t
            || budget.attempts > 0
            || (scan && s.store.settings.rogue_once);
        if !scan && !probe {
            return;
        }
        (
            id,
            place,
            s.store.settings.rogue_interval,
            flags_for(&s, id),
            s.diag.watched[&key].facts.joins,
            budget.phase,
            probe,
            scan,
        )
    };
    let covered = if background {
        let frame = ram_win::hud::covered(key, |w, b, c| {
            let mut v = Sample::default();
            if scan && (flags.lives || flags.days) {
                v = read_enabled(w, b, flags).unwrap_or_default();
            }
            if scan && flags.silver {
                v.silver = crate::silver::read(224, c);
            }
            v.any()
        });
        if frame.is_none() {
            if let Ok(mut s) = shared.lock() {
                if let Some(w) = s.diag.watched.get_mut(&key) {
                    w.hud.next_background = t + 12;
                }
            }
            return;
        }
        frame
    } else {
        None
    };
    if probe {
        let screen = if let Some((play, _)) = covered {
            Some(play)
        } else {
            ram_win::hud::play_screen(key)
        };
        if screen == Some(true) || phase == PlayPhase::StartScreen {
            let Ok(mut s) = shared.lock() else { return };
            if target(&s, key) != Some((id, place)) || s.diag.watched[&key].facts.joins != joins {
                return;
            }
            if screen == Some(true) {
                set_start_screen(&mut s, key, id, t);
                if background {
                    s.diag.watched.get_mut(&key).unwrap().hud.next_background = t + 10;
                }
            } else if screen == Some(false)
                && s.diag.watched[&key].hud.phase == PlayPhase::StartScreen
            {
                s.diag.watched.get_mut(&key).unwrap().hud.leave_start(t);
                s.hud.reset("Play · waiting for the HUD to load");
                s.hud.active = Some(id);
            }
            return;
        }
    }
    if !scan {
        return;
    }
    let value = if let Some((_, v)) = covered {
        v
    } else {
        capture(key, flags)
    };
    let Ok(mut s) = shared.lock() else { return };
    if target(&s, key) != Some((id, place))
        || flags_for(&s, id) != flags
        || s.diag.watched[&key].facts.joins != joins
        || s.diag.watched[&key].hud.phase != phase
    {
        return;
    }
    let once = s.store.settings.rogue_once;

    let Some(w) = s.diag.watched.get_mut(&key) else {
        return;
    };
    let confirmed = w.hud.tracker.observe(key, id, place, value, t, interval);
    // A confirmed life/day pair must never cancel retries for missing silver.
    let play = phase == PlayPhase::Loading;
    let confirmed = if once || play {
        let pair = w.hud.confirm_fields(t, value, confirmed);
        w.hud.settle(t, value, pair)
    } else {
        confirmed
    };
    let previous = w.hud.collected;
    let ok = if once || play {
        w.hud.add_pair(confirmed, flags)
    } else {
        confirmed.is_some()
    };
    w.hud.record(t, once, value.is_some(), ok, interval);
    let collected = w.hud.collected;
    if !ok && play && value.and_then(|v| v.silver).is_some() && collected.silver.is_none() {
        w.hud.next = t + 2;
    }
    if !ok && (once || play) {
        w.hud.tracker.due = 0;
    }
    if w.hud.stopped {
        w.hud.tracker.last = None;
        w.hud.tracker.due = 0;
    }
    let msg = if play && !ok {
        "Play · waiting for all enabled counters"
    } else if play {
        "Play · all enabled counters confirmed"
    } else if once && ok {
        "Saved · all enabled counters confirmed for this join"
    } else if w.hud.stopped {
        "Incomplete HUD · choose Scan again"
    } else {
        &w.hud.tracker.status
    };
    let status = msg.to_owned();
    s.hud.active = Some(id);
    s.hud.status = status;
    // Publish each newly confirmed field without waiting for unrelated HUD
    // elements. Do not rewrite the store on every repeated partial frame.
    let publish = if play && !ok {
        let mut delta = confirmed.unwrap_or_default();
        if delta.silver == previous.silver {
            delta.silver = None;
        }
        if delta.lives == previous.lives {
            delta.lives = None;
        }
        if delta.days == previous.days {
            delta.days = None;
        }
        delta.any()
    } else if play {
        collected.any()
    } else {
        confirmed
    };
    if let Some(pair) = publish {
        if let Some(a) = s.store.account_mut(id) {
            let mut r = pair.reading(
                t,
                if play {
                    "Play"
                } else if once {
                    "Launch"
                } else {
                    "Active"
                },
            );
            retain_previous(&mut r, a.rogue.as_ref());
            if a.rogue.as_ref().is_some_and(|old| {
                old.lives == r.lives
                    && old.days == r.days
                    && old.silver == r.silver
                    && t - old.at < 60
                    && !once
                    && !play
            }) {
                return;
            }
            a.rogue = Some(r);
            s.save();
            drop(s);
            let _ = app.emit("account-updated", id);
        }
    }
}
#[tauri::command]
pub fn rogue_status(state: State<'_, Shared>) -> Result<(String, Option<u64>), String> {
    let s = state.lock().map_err(|_| "State unavailable")?;
    Ok((s.hud.status.clone(), s.hud.active))
}
#[tauri::command]
pub fn clear_rogue(state: State<'_, Shared>, id: u64) -> Result<(), String> {
    let mut s = state.lock().map_err(|_| "State unavailable")?;
    if s.read_only {
        return Err("Read-only store".into());
    }
    let mut next = s.store.clone();
    next.account_mut(id).ok_or("Account unavailable")?.rogue = None;
    s.store_file.save(&next).map_err(|e| e.to_string())?;
    s.store = next;
    for w in s
        .diag
        .watched
        .values_mut()
        .filter(|w| w.account == Some(id))
    {
        w.hud.final_candidate = None;
        w.hud.tracker = Tracker::default();
        w.hud.preview = None;
        w.hud.collected = Sample::default();
    }
    s.hud.reset("Waiting for the counter");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_scan_requires_two_consecutive_results() {
        let flags = HudReads::default();
        let a = Sample {
            lives: Some(3),
            days: Some(11),
            silver: Some(50),
        };
        let b = Sample {
            lives: Some(2),
            ..a
        };
        let mut seq = [Some(a), None, Some(b), Some(b)].into_iter();
        assert_eq!(final_pair(|| seq.next().flatten(), flags), Some(b));
        let mut tries = 0;
        assert_eq!(
            final_pair(
                || {
                    tries += 1;
                    None
                },
                flags
            ),
            None
        );
        assert_eq!(tries, 5);
    }
    #[test]
    fn same_client_and_place_rejoin_rearms_and_updates_to_zero() {
        let mut f = LogFacts::default();
        let line="2026-12-21T08:42:48.000Z,1.000000,0724,6 [FLog::Output] ! Joining game '51e6a897-1176-40ee-ab5b-1effb0ba3dda' place 5208655184 at localhost";
        let mut b = Budget::default();
        ram_core::clientlog::parse_line(&mut f, line);
        assert!(b.sync_join(f.joins, 0));
        let flags = HudReads::default();
        let prior = Sample {
            lives: Some(3),
            days: Some(11),
            silver: Some(1293),
        };
        assert!(b.add_pair(Some(prior), flags));
        b.record(2, true, true, true, 30);
        b.final_candidate = Some((1, 5208655184, prior.reading(2, "Window ×")));
        assert!(!b.sync_join(f.joins, 6));
        assert!(!b.ready(6));
        ram_core::clientlog::parse_line(&mut f, line);
        assert_eq!(f.joins, 2);
        assert!(b.sync_join(f.joins, 10));
        assert!(b.final_candidate.is_none());
        assert!(!b.ready(11));
        assert!(b.ready(13));
        let partial = Sample {
            lives: Some(2),
            days: Some(11),
            silver: None,
        };
        for t in 13..20 {
            assert!(!b.add_pair(Some(partial), flags));
            b.record(t, true, true, false, 30);
        }
        assert!(b.ready(22));
        let next = Sample {
            silver: Some(0),
            ..partial
        };
        assert!(b.add_pair(next.paired(next), flags));
        let mut stored = next.reading(22, "Launch");
        retain_previous(&mut stored, Some(&prior.reading(2, "Launch")));
        assert_eq!(
            (stored.lives, stored.days, stored.silver, stored.silver_at),
            (Some(2), Some(11), Some(0), Some(22))
        );
        b.record(22, true, true, true, 30);
        assert!(!b.ready(100));
        assert!(b.sync_join(4, 102));
        assert!(b.ready(105));
    }
    #[test]
    fn play_waits_beyond_launch_budget_and_keeps_zero() {
        let flags = HudReads::default();
        let mut b = Budget::default();
        b.sync_join(3, 0);
        b.record(1, true, true, true, 30);
        assert!(!b.ready(5));
        b.probe_until = 26;
        assert!(b.ready(8));
        assert!(!b.ready(27));
        b.enter_start(30);
        assert!(b.ready(32));
        b.enter_start(300);
        assert_eq!(b.attempts, 0);
        b.leave_start(301);
        assert!(!b.ready(303));
        assert!(b.ready(304));
        let mut t = 304;
        for _ in 0..25 {
            assert!(b.ready(t));
            b.record(t, true, false, false, 30);
            assert!(!b.stopped);
            t = b.next;
        }
        let partial = Sample {
            lives: Some(2),
            days: Some(11),
            silver: None,
        };
        assert!(!b.add_pair(Some(partial), flags));
        b.record(t, true, true, false, 30);
        let silver = Sample {
            silver: Some(0),
            ..Sample::default()
        };
        assert!(b.add_pair(Some(silver), flags));
        let record = b.collected.reading(b.next, "Play");
        assert_eq!(
            (record.lives, record.days, record.silver),
            (Some(2), Some(11), Some(0))
        );
        b.record(b.next, true, true, true, 30);
        assert!(b.stopped);
        assert_eq!(b.phase, PlayPhase::Normal);
        b.enter_start(t + 30);
        assert_eq!(b.collected, Sample::default());
        b.sync_join(4, t + 31);
        assert_eq!(b.phase, PlayPhase::Loading);
    }
    #[test]
    fn silver_survives_a_single_unreadable_frame_but_not_a_transition() {
        let amount = |v| {
            Some(Sample {
                silver: Some(v),
                ..Default::default()
            })
        };
        let mut b = Budget::default();
        b.enter_start(1);
        b.leave_start(4);
        assert_eq!(b.confirm_fields(7, amount(5704), None), None);
        assert_eq!(b.confirm_fields(9, None, None), None);
        let pair = b.confirm_fields(11, amount(5704), None);
        assert_eq!(pair, amount(5704));
        assert!(!b.add_pair(pair, HudReads::default()));
        assert_eq!(b.confirm_fields(13, amount(5705), None), None);
        assert_eq!(b.collected.silver, None);
        assert_eq!(b.confirm_fields(15, amount(5704), None), None);
        b.enter_start(16);
        b.leave_start(17);
        assert_eq!(b.confirm_fields(20, amount(5704), None), None);
        assert_eq!(b.confirm_fields(29, amount(5704), None), None);
    }
    #[test]
    fn menu_to_play_ignores_temporary_zero() {
        let v = Sample {
            lives: Some(2),
            days: Some(11),
            silver: Some(110),
        };
        let zero = Sample {
            silver: Some(0),
            ..v
        };
        let mut b = Budget::default();
        b.preview = Some((5, v));
        assert_eq!(b.menu_pair(6, None), Some(v));
        assert_eq!(b.menu_pair(6, None), None);
        b.preview = Some((6, v));
        assert_eq!(b.menu_pair(10, None), None);
        b.enter_start(10);
        b.leave_start(12);
        assert_eq!(b.settle(15, Some(zero), None), None);
        let p = b.settle(17, Some(zero), Some(zero));
        assert!(!b.add_pair(p, HudReads::default()));
        let p = b.settle(19, Some(v), Some(v));
        assert!(b.add_pair(p, HudReads::default()));
        assert_eq!(b.collected, v);
        b.enter_start(21);
        b.leave_start(22);
        b.settle(25, Some(zero), None);
        assert_eq!(b.settle(31, Some(zero), Some(zero)), Some(zero));
    }
    #[test]
    fn play_reference_hud() {
        let Ok(dir) = std::env::var("GLASS_TEST_DIR") else {
            return;
        };
        let get = |n: &str| std::fs::read(std::path::Path::new(&dir).join(n)).unwrap();
        let mut frame = vec![0; 224 * 72 * 4];
        for (y, row) in get("current-coin.bgra").chunks_exact(59 * 4).enumerate() {
            let i = ((y + 30) * 224 + 8) * 4;
            frame[i..i + row.len()].copy_from_slice(row);
        }
        assert_eq!(crate::silver::read(224, &frame), Some(110));
        assert_eq!(read(636, &get("start-hud.bgra")), None);
        assert_eq!(crate::silver::read(224, &get("start-coin.bgra")), None);
        assert_eq!(read(636, &get("world-hud.bgra")), Some((2, 11)));
        assert_eq!(crate::silver::read(224, &get("world-coin.bgra")), Some(0));
    }
    #[test]
    fn once_per_launch_stops_and_limits_retries() {
        let mut a = Budget::default();
        assert!(a.ready(0));
        a.record(0, true, true, false, 30);
        assert!(!a.ready(1));
        assert!(a.ready(2));
        a.record(2, true, true, true, 30);
        assert!(!a.ready(10000));
        let mut b = Budget::default();
        for i in 0..12 {
            assert!(b.ready(i * 20));
            b.record(i * 20, true, false, false, 30)
        }
        assert!(!b.ready(999));
        let mut c = Budget::default();
        c.record(0, false, true, true, 30);
        assert!(!c.ready(29));
        assert!(c.ready(30));
    }
    #[test]
    fn compact_counter_and_partial_fields() {
        // Approximate ink weights for a 6x9 glyph, centered on 12x15 paper.
        let glyphs = [
            ["059950","696696","431049","010178","004981","069400","393000","795555","999999"],
            ["009930","002930","002930","001920","002920","002930","002930","002920","002920"],
            ["899993","975541","989750","996792","110077","000068","100296","565990","799610"],
            ["179840","786793","870294","499890","885795","920068","830086","785793","169830"],
        ];
        let frame = |missing: Option<usize>| {
            let mut b = vec![0u8; 72 * 20 * 4];
            for (i, left) in [4, 23, 36, 49].into_iter().enumerate() {
                for y in 0..15 {
                    for x in 0..12 {
                        let idx = ((y + 2) * 72 + left + x) * 4;
                        let weight = if Some(i) != missing && (3..9).contains(&x) && (3..12).contains(&y) {
                            glyphs[i][y-3].as_bytes()[x-3] - b'0'
                        } else { 0 };
                        let ink = weight * 21;
                        b[idx..idx+4].copy_from_slice(&[221-ink, 240-ink, 255-ink, 255]);
                    }
                }
            }
            b
        };
        let flags = HudReads::default();
        assert_eq!(read(72, &frame(None)), Some((2, 158)));
        for i in 0..4 {
            let v = read_enabled(72, &frame(Some(i)), flags).unwrap();
            assert_eq!(v.lives, (i != 0).then_some(2));
            assert_eq!(v.days, (i == 0).then_some(158));
        }
        let only_days = HudReads { lives: false, ..flags };
        let v = read_enabled(72, &frame(None), only_days).unwrap();
        assert_eq!((v.lives, v.days), (None, Some(158)));
    }

    #[test]
    fn changed_counter_must_be_reconfirmed_while_waiting_for_balance() {
        let mut budget = Budget::default();
        let old = Sample { lives: Some(1), days: Some(157), silver: None };
        budget.add_pair(Some(old), HudReads::default());
        let new = Sample { lives: Some(2), days: Some(158), silver: Some(405) };
        let coin = Sample { silver: Some(405), ..Default::default() };
        let confirmed = budget.confirm_fields(2, Some(new), Some(coin));
        assert!(!budget.add_pair(confirmed, HudReads::default()));
        assert_eq!(budget.collected, coin);
        assert!(budget.add_pair(Some(new), HudReads::default()));
        assert_eq!(budget.collected, new);
    }

    #[test]
    fn screenshot() {
        let Ok(path) = std::env::var("GLASS_HUD_FIXTURE") else {
            return;
        };
        let b = std::fs::read(path).unwrap();
        assert_eq!(read(136, &b), Some((3, 10)));
        let mut frame = vec![0u8; 640 * 224 * 4];
        for (y, row) in b.chunks_exact(136 * 4).enumerate() {
            let start = ((y + 114) * 640 + 280) * 4;
            frame[start..start + row.len()].copy_from_slice(row);
        }
        let start = std::time::Instant::now();
        for _ in 0..200 {
            assert_eq!(read(640, std::hint::black_box(&frame)), Some((3, 10)))
        }
        println!(
            "HUD: {} bytes, mean {:.1} us per decode on a sample fixture",
            frame.len(),
            start.elapsed().as_secs_f64() * 5000.
        );
        let mut big = Vec::new();
        for row in b.chunks_exact(136 * 4) {
            for _ in 0..2 {
                for px in row.chunks_exact(4) {
                    big.extend_from_slice(px);
                    big.extend_from_slice(px)
                }
            }
        }
        assert_eq!(read(272, &big), Some((3, 10)));
        // Replace individual cells with the other real glyphs to exercise ordering and leading zeroes.
        for (left, target) in [(34, 0), (53, 3), (66, 0), (79, 3)] {
            let mut v = b.clone();
            let src = if target == 0 { 53 } else { 34 };
            for y in 36..50 {
                let a = (136 * y + left) * 4;
                let z = (136 * y + src) * 4;
                v[a..a + 48].copy_from_slice(&b[z..z + 48]);
            }
            let expected = match left {
                34 => (0, 10),
                53 => (3, 310),
                66 => (3, 0),
                _ => (3, 13),
            };
            assert_eq!(read(136, &v), Some(expected));
        }
        let mut cut = b.clone();
        for y in 35..52 {
            cut[(136 * y + 50) * 4..(136 * y + 66) * 4].fill(0)
        }
        assert_eq!(read(136, &cut), None);
        assert_eq!(read(136, &vec![255; b.len()]), None);
    }
    #[test]
    fn restricted_places_and_identity() {
        let mut f = LogFacts {
            in_game: true,
            user_id: Some(42),
            ..Default::default()
        };
        for p in [3016661674, 3541987450, 5208655184, 12687102410] {
            f.place_id = Some(p);
            assert!(eligible(&f, Some(42), false))
        }
        assert!(!eligible(&f, Some(43), true));
        f.disconnected = true;
        assert!(!eligible(&f, Some(42), false));
        f.teleporting = true;
        f.joins = 2;
        f.reason_is_weak = true;
        assert!(eligible(&f, Some(42), false));
        f.reason_is_weak = false;
        assert!(!eligible(&f, Some(42), false));
        f.disconnected = false;
        f.changing_place = true;
        assert!(!eligible(&f, Some(42), true));
        f.changing_place = false;
        f.place_id = Some(4111023553);
        assert!(!eligible(&f, Some(42), true));
        f.place_id = None;
        assert!(!eligible(&f, Some(42), true));
    }
    #[test]
    fn simultaneous_windows_confirm_independently() {
        let mut a = Budget::default();
        let mut b = Budget::default();
        let k = ProcKey {
            pid: 1,
            start_time: 5,
        };
        let j = ProcKey {
            pid: 2,
            start_time: 6,
        };
        let x = Some(Sample {
            lives: Some(2),
            days: Some(12),
            silver: Some(6110),
        });
        let y = Some(Sample {
            lives: Some(3),
            days: Some(19),
            silver: Some(0),
        });
        assert_eq!(a.tracker.observe(k, 1, 3016661674, x, 0, 6), None);
        assert_eq!(b.tracker.observe(j, 2, 3016661674, y, 0, 6), None);
        assert_eq!(a.tracker.observe(k, 1, 3016661674, x, 2, 6), x);
        a.enter_start(3);
        assert_eq!(b.tracker.observe(j, 2, 3016661674, y, 3, 6), y);
        assert_eq!(a.tracker.observe(k, 1, 3016661674, x, 4, 6), None);
    }
    #[test]
    fn readings_cannot_cross_accounts() {
        let mut state = Tracker::default();
        let k = ProcKey {
            pid: 4,
            start_time: 12,
        };
        let a = Some(Sample {
            lives: Some(3),
            days: Some(10),
            silver: None,
        });
        assert!(state.observe(k, 1, 3016661674, a, 0, 6).is_none());
        assert!(state.observe(k, 2, 3016661674, a, 2, 6).is_none());
        assert_eq!(state.observe(k, 2, 3016661674, a, 4, 6), a);
        assert!(state.observe(k, 2, 3016661674, None, 10, 6).is_none());
        assert!(state.observe(k, 2, 3016661674, a, 12, 6).is_none());
    }
}

// The monitor arms only for verified, connected Rogue accounts. A tentative
// pair stays in that process's Watch until Windows confirms the process ended.
use crate::state::AppState;
use ram_win::close_events::{Monitor, Signal};

fn quick_pair(key: ProcKey, flags: HudReads) -> Option<Sample> {
    let a = capture(key, flags)?;
    std::thread::sleep(std::time::Duration::from_millis(7));
    a.paired(capture(key, flags)?)
}
fn menu_samples(mut next: impl FnMut() -> Option<Sample>, flags: HudReads) -> Option<Sample> {
    let mut previous = Sample::default();
    let mut result = Sample::default();
    for _ in 0..4 {
        let Some(v) = next() else { continue };
        // The coin and center cells may disappear on different frames.
        // A missing field carries no vote. A conflict cancels that field's pair.
        let pair = v.paired(previous).unwrap_or_default();
        if v.silver.is_some() {
            result.silver = pair.silver;
            previous.silver = v.silver;
        }
        if v.days.is_some() {
            result.days = pair.days;
            previous.days = v.days;
        }
        if v.lives.is_some() {
            result.lives = pair.lives;
            previous.lives = v.lives;
        }
        if result.complete(flags) {
            break;
        }
    }
    result.any()
}
fn on_close_signal(app: &AppHandle, key: ProcKey, signal: Signal) {
    let shared = app.state::<Shared>();
    let (expected, flags, joins) = {
        let lock = match signal {
            Signal::MenuArea | Signal::MenuClick | Signal::PlayClick | Signal::PlayArea => {
                shared.lock().ok()
            }
            _ => shared.try_lock().ok(),
        };
        let Some(mut s) = lock else { return };
        let Some(expected) = target(&s, key) else {
            return;
        };
        if signal == Signal::Unavailable {
            s.log
                .warn("Rogue HUD: Alt+F4 observer unavailable. Use X or Save & close.");
            s.hud.status = "Alt+F4 unavailable · use × or Save & close".into();
            return;
        }
        (
            expected,
            flags_for(&s, expected.0),
            s.diag.watched[&key].facts.joins,
        )
    };
    if matches!(
        signal,
        Signal::MenuArea | Signal::MenuClick | Signal::PlayArea | Signal::PlayClick
    ) {
        let hover = signal == Signal::MenuArea;
        let menu = signal == Signal::MenuClick;
        let visible = (hover || menu) && ram_win::hud::menu_button(key);
        let fresh = if visible || menu {
            let mut first = true;
            menu_samples(
                || {
                    if !first {
                        std::thread::sleep(std::time::Duration::from_millis(7));
                    }
                    first = false;
                    capture(key, flags)
                },
                flags,
            )
        } else {
            None
        };
        let start = !hover && !menu && ram_win::hud::play_screen(key) == Some(true);
        // A bright scene can wash out the Play / Controls signatures.
        // Only the tight click zone may re-arm a missed Play. Ignore ordinary
        // clicks in this region while the in-game Menu button is visible.
        let possible_play = signal == Signal::PlayClick && !start && !ram_win::hud::menu_button(key);
        let t = now();
        let Ok(mut s) = shared.lock() else { return };
        if s.read_only
            || target(&s, key) != Some(expected)
            || flags_for(&s, expected.0) != flags
            || s.diag.watched[&key].facts.joins != joins
        {
            return;
        }
        if start {
            set_start_screen(&mut s, key, expected.0, t);
            return;
        }
        let w = s.diag.watched.get_mut(&key).unwrap();
        if hover {
            w.hud.probe_until = t + 20;
            w.hud.preview = fresh.map(|v| (t, v));
            return;
        }
        if signal == Signal::PlayArea {
            return;
        }
        if signal == Signal::PlayClick && !possible_play && w.hud.phase == PlayPhase::Normal && w.hud.probe_until < t
        {
            return;
        }
        let pair = if menu {
            w.hud.menu_pair(t, fresh)
        } else {
            None
        };
        // Even a very short trip to the title screen invalidates the old
        // launch budget. Keep checking for Play if the transition is slow.
        w.hud.enter_start(t);
        w.hud.leave_start(t);
        s.hud.reset(if menu {
            "Menu · waiting for Play"
        } else {
            "Play · waiting for the HUD to load"
        });
        s.hud.active = Some(expected.0);
        if let Some(pair) = pair {
            if let Some(a) = s.store.account_mut(expected.0) {
                let mut r = pair.reading(t, "Menu");
                retain_previous(&mut r, a.rogue.as_ref());
                a.rogue = Some(r);
                s.save();
                drop(s);
                let _ = app.emit("account-updated", expected.0);
            }
        }
        return;
    }
    let Some(pair) = quick_pair(key, flags) else {
        return;
    };
    let Ok(mut s) = shared.try_lock() else { return };
    if target(&s, key) != Some(expected) || flags_for(&s, expected.0) != flags {
        return;
    }
    let Some(w) = s.diag.watched.get_mut(&key) else {
        return;
    };
    if w.facts.joins != joins {
        return;
    }
    let source = match signal {
        Signal::Shortcut => "Alt+F4",
        Signal::Caption => "Window ×",
        _ => "Window × (preview)",
    };
    if signal == Signal::NearCaption
        && w.hud
            .final_candidate
            .as_ref()
            .is_some_and(|(_, _, r)| r.source != "Window × (preview)" && now() - r.at <= 2)
    {
        return;
    }
    w.hud.final_candidate = Some((expected.0, expected.1, pair.reading(now(), source)));
}
pub fn sync_close_monitor(app: &AppHandle, s: &mut AppState) {
    if !s.store.settings.rogue_enabled || s.read_only {
        s.close_monitor = None;
        return;
    }
    // Run before the watcher asks Budget::ready, even for stopped readers.
    let t = now();
    for (key, w) in &mut s.diag.watched {
        if w.hud.sync_join(w.facts.joins, t)
            && (s.hud.last.is_some_and(|v| v.0 == *key)
                || (w.account.is_some() && s.hud.active == w.account))
        {
            s.hud.reset("New join · waiting for the HUD");
        }
    }
    let keys = s
        .diag
        .watched
        .keys()
        .filter(|k| target(s, **k).is_some())
        .copied()
        .collect::<Vec<_>>();
    if keys.is_empty() {
        s.close_monitor = None;
        return;
    }
    if s.close_monitor.is_none() {
        let handle = app.clone();
        s.close_monitor = Monitor::start(move |key, event| on_close_signal(&handle, key, event));
    }
    if let Some(m) = s.close_monitor.as_ref() {
        m.set(keys)
    }
}
fn valid_exit(candidate: &RogueReading, t: i64) -> bool {
    (0..=if candidate.source.ends_with("(preview)") {
        6
    } else {
        20
    })
        .contains(&(t - candidate.at))
}
pub fn commit_exit(s: &mut AppState, w: &mut crate::cmd_diag::Watch, t: i64) -> bool {
    if !s.store.settings.rogue_enabled
        || s.read_only
        || w.closed_by_ram
        || w.hud.joins != w.facts.joins
    {
        return false;
    }
    let Some((id, place, mut r)) = w.hud.final_candidate.take() else {
        return false;
    };
    if w.account != Some(id) || w.facts.place_id != Some(place) || !valid_exit(&r, t) {
        return false;
    }
    let Some(a) = s.store.account_mut(id) else {
        return false;
    };
    if matches!((a.roblox_user_id,w.facts.user_id),(Some(x),Some(y)) if x!=y)
        || a.rogue.as_ref().is_some_and(|v| v.at > r.at)
    {
        return false;
    }
    s.hud.status = format!("Final reading saved · {}", r.source);
    s.hud.active = Some(id);
    retain_previous(&mut r, a.rogue.as_ref());
    a.rogue = Some(r);
    s.log.info("Rogue HUD: exit reading confirmed");
    true
}
#[cfg(test)]
mod close_tests {
    use super::*;
    #[test]
    fn menu_confirms_silver_despite_a_gap_and_rejects_a_conflict() {
        let balance = Some(Sample {
            silver: Some(5704),
            ..Default::default()
        });
        let hud = Some(Sample {
            days: Some(14),
            lives: Some(2),
            ..Default::default()
        });
        let other = Some(Sample {
            silver: Some(5954),
            ..Default::default()
        });
        let mut frames = [balance, hud, balance, hud].into_iter();
        assert_eq!(
            menu_samples(|| frames.next().flatten(), HudReads::default()),
            Some(Sample {
                days: Some(14),
                lives: Some(2),
                silver: Some(5704)
            })
        );
        let mut frames = [balance, None, other, None].into_iter();
        assert_eq!(
            menu_samples(|| frames.next().flatten(), HudReads::default()),
            None
        );
    }
    #[test]
    fn silver_requires_matching_samples_and_keeps_its_own_timestamp() {
        let a = Sample {
            lives: Some(3),
            days: Some(11),
            silver: Some(1430),
        };
        let old = a.reading(10, "Launch");
        let b = Sample {
            silver: Some(1368),
            ..a
        };
        let mut newer = a.paired(b).unwrap().reading(50, "Alt+F4");
        retain_previous(&mut newer, Some(&old));
        assert_eq!(
            (newer.silver, newer.silver_at, newer.at),
            (Some(1430), Some(10), 50)
        );
    }
    #[test]
    fn individual_reads() {
        for bits in 0..8 {
            let f = HudReads {
                lives: bits & 1 != 0,
                days: bits & 2 != 0,
                silver: bits & 4 != 0,
            };
            let v = Sample {
                lives: f.lives.then_some(2),
                days: f.days.then_some(12),
                silver: f.silver.then_some(0),
            };
            assert_eq!(v.any().is_some(), f.any());
            assert_eq!(v.paired(v), v.any());
            assert!(v.complete(f));
            let mut r = v.reading(50, "Launch");
            let old = Sample {
                lives: Some(3),
                days: Some(11),
                silver: Some(120),
            }
            .reading(10, "Launch");
            retain_previous(&mut r, Some(&old));
            assert_eq!(r.lives, Some(if f.lives { 2 } else { 3 }));
            assert_eq!(r.days, Some(if f.days { 12 } else { 11 }));
            assert_eq!(r.silver, Some(if f.silver { 0 } else { 120 }));
            assert_eq!(r.silver_at, Some(if f.silver { 50 } else { 10 }));
        }
    }
    #[test]
    fn stale_caption_and_exit_pairs_expire() {
        let mut r = Sample::default().reading(5, "Window × (preview)");
        assert!(valid_exit(&r, 8));
        assert!(!valid_exit(&r, 14));
        r.source = "Alt+F4".into();
        assert!(valid_exit(&r, 14));
        assert!(!valid_exit(&r, 30));
    }
    #[test]
    #[ignore = "requires a locally opted-in Rogue session and a visible HUD"]
    fn check_live_hud() {
        let mut facts = LogFacts::default();
        let mut tail = ram_core::clientlog::Tail::new(std::env::var_os("GLASS_TEST_LOG").unwrap());
        let start = std::time::Instant::now();
        tail.read_new(&mut facts).unwrap();
        let user = std::env::var("GLASS_TEST_USER").unwrap().parse().unwrap();
        eprintln!("attached {:?} linked={} place={:?} in_game={} left={} disconnected={} changing={} auth_failed={}",
          start.elapsed(),facts.user_id==Some(user),facts.place_id,facts.in_game,facts.left,facts.disconnected,facts.changing_place,facts.auth_failed);
        assert!(eligible(&facts, Some(user), false));
        let key = ProcKey {
            pid: std::env::var("GLASS_TEST_PID").unwrap().parse().unwrap(),
            start_time: std::env::var("GLASS_TEST_FT").unwrap().parse().unwrap(),
        };
        if std::env::var_os("GLASS_TEST_COVERED").is_some() {
            let result =
                ram_win::hud::covered(key, |w, b, c| (read(w, b), crate::silver::read(224, c)));
            eprintln!("window-specific frame {result:?}");
            assert!(matches!(
                result,
                Some((true, _)) | Some((false, (Some(_), Some(_))))
            ));
            return;
        }
        let v = ram_win::hud::sample(key, |width, bytes| {
            let f = Frame {
                w: width,
                h: bytes.len() / (4 * width),
                b: bytes,
            };
            let mut paper = 0;
            for y in 0..f.h {
                for x in 0..f.w {
                    if f.paper(x, y) {
                        paper += 1
                    }
                }
            }
            eprintln!("region {} x {} ivory pixels {}", width, f.h, paper);
            read(width, bytes)
        });
        let pair = quick_pair(key, HudReads::default());
        eprintln!("reading: {v:?}, silver pair {pair:?}");
        if let Ok(amount) = std::env::var("GLASS_EXPECT_SILVER") {
            assert_eq!(pair.and_then(|v| v.silver), Some(amount.parse().unwrap()));
        }

        assert!(v.is_some());
    }
    #[test]
    #[ignore = "requires two overlapping local HUD fixtures"]
    fn overlapping_hud_windows() {
        for _ in 0..2 {
            for (tag, expected) in [("A", (3, 10, 1430)), ("B", (2, 11, 110))] {
                let key = ProcKey {
                    pid: std::env::var(format!("HUD_{tag}_PID"))
                        .unwrap()
                        .parse()
                        .unwrap(),
                    start_time: std::env::var(format!("HUD_{tag}_FT"))
                        .unwrap()
                        .parse()
                        .unwrap(),
                };
                let result = ram_win::hud::covered(key, |w, b, c| {
                    let (l, d) = read(w, b)?;
                    Some((l, d, crate::silver::read(224, c)?))
                });
                assert_eq!(result, Some((false, Some(expected))));
            }
        }
    }
    #[test]
    #[ignore = "interactive test with a disposable local HUD window"]
    fn exercise_window() {
        let pid = std::env::var("GLASS_TEST_PID").unwrap().parse().unwrap();
        let start_time = std::env::var("GLASS_TEST_FT").unwrap().parse().unwrap();
        let key = ProcKey { pid, start_time };
        let (tx, rx) = std::sync::mpsc::channel();
        let m = Monitor::start(move |k, sig| {
            let result = if matches!(
                sig,
                Signal::Unavailable | Signal::MenuArea | Signal::PlayArea
            ) {
                None
            } else {
                quick_pair(k, HudReads::default())
            };
            eprintln!("event {sig:?} reading {result:?}");
            let _ = tx.send((sig, result));
        })
        .unwrap();
        m.set(vec![key]);
        let procs = ram_win::WinProcesses::new();
        use ram_core::platform::ProcessApi;
        let start = std::time::Instant::now();
        while procs.is_alive(key) && start.elapsed().as_secs() < 120 {
            std::thread::sleep(std::time::Duration::from_millis(100))
        }
        assert!(!procs.is_alive(key));
        assert!(rx.try_iter().any(|(s, v)| s != Signal::Unavailable
            && v == Some(Sample {
                lives: Some(3),
                days: Some(10),
                silver: None
            })));
    }
}
