//! The foreground path reads a small visible HUD or menu area of the linked
//! window. DirectX can leave the window DC blank, so use its screen coordinates.
//! No capture is saved, transmitted, or used to bring a window forward.
use ram_core::platform::ProcKey;
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::*,
    System::Threading::PROCESS_QUERY_LIMITED_INFORMATION,
    UI::WindowsAndMessaging::{
        GetClientRect, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, WindowFromPoint,
    },
};

/// Examine the DIB in place, then free it before returning to the watcher.
pub fn sample<T>(key: ProcKey, inspect: impl FnOnce(usize, &[u8]) -> Option<T>) -> Option<T> {
    region(key, Area::Counters, inspect)
}

pub fn silver<T>(key: ProcKey, inspect: impl FnOnce(usize, &[u8]) -> Option<T>) -> Option<T> {
    region(key, Area::Coin, inspect)
}

pub fn play_screen(key: ProcKey) -> Option<bool> {
    region(key, Area::Play, |w, b| Some(has_play_menu(w, b)))
}

// Look for the parchment button with lettering at the top-right inset.
// The crop matches the same client coordinates used by click_zone.
pub fn menu_button(key: ProcKey) -> bool {
    region(key, Area::Menu, |w, b| Some(has_menu(w, b))) == Some(true)
}
fn has_menu(w: usize, b: &[u8]) -> bool {
    if w < 52 || b.len() < 4 * w * 22 {
        return false;
    }
    let pixel = |x: usize, y: usize| &b[(y * w + x) * 4..][..3];
    let paper = |x, y| {
        let p = pixel(x, y);
        p[2] >= 204 && p[1] >= 175 && p[2].saturating_sub(p[0]) >= 38 && p[1] > p[0]
    };
    for y in 11..=b.len() / (4 * w) - 11 {
        for x in 26..=w - 26 {
            if !paper(x - 20, y) || !paper(x + 20, y) || !paper(x, y - 7) || !paper(x, y + 7) {
                continue;
            }
            if paper(x - 25, y) || paper(x + 25, y) {
                continue;
            }
            let dark = (y - 4..y + 6)
                .map(|j| (x - 14..x + 14).filter(|&i| pixel(i, j)[2] < 110).count())
                .sum::<usize>();
            if (20..=125).contains(&dark) {
                return true;
            }
        }
    }
    false
}
enum Area {
    Menu,
    Counters,
    Coin,
    Play,
}
fn region<T>(
    key: ProcKey,
    area: Area,
    inspect: impl FnOnce(usize, &[u8]) -> Option<T>,
) -> Option<T> {
    let _guard = crate::util::open_verified(key, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    let wnd = HWND(crate::client_ctl::main_window(key.pid)? as *mut _);
    unsafe {
        if GetForegroundWindow() != wnd || IsIconic(wnd).as_bool() {
            return None;
        }
        let mut client = RECT::default();
        GetClientRect(wnd, &mut client).ok()?;
        if client.right < 200 || client.bottom < 120 {
            return None;
        }
        let (x, y, width, height) = match area {
            Area::Counters => {
                let width = (client.right / 3).clamp(360, 640).min(client.right);
                let height = (client.bottom / 6).clamp(120, 224).min(client.bottom);
                (
                    (client.right - width) / 2,
                    client.bottom - height,
                    width,
                    height,
                )
            }
            Area::Menu => {
                if client.right < 366 {
                    return None;
                }
                (client.right - 366, 53, 110, 50)
            }
            Area::Coin => (0, client.bottom - 72, client.right.min(224), 72),
            Area::Play => {
                if client.bottom < 290 {
                    return None;
                }
                (0, client.bottom - 290, 200, 204)
            }
        };
        let mut base = POINT { x, y };
        if !ClientToScreen(wnd, &mut base).as_bool() {
            return None;
        }
        for dx in [1, width / 2, width - 2] {
            for dy in [1, height / 2, height - 2] {
                let pt = POINT {
                    x: base.x + dx,
                    y: base.y + dy,
                };
                let mut pid = 0;
                GetWindowThreadProcessId(WindowFromPoint(pt), Some(&mut pid));
                if pid != key.pid {
                    return None;
                }
            }
        }
        let src = GetDC(None);
        if src.0.is_null() {
            return None;
        }
        let mem = CreateCompatibleDC(Some(src));
        if mem.0.is_null() {
            ReleaseDC(None, src);
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB.0;
        let mut ptr = std::ptr::null_mut();
        let mut pixels = None;
        if let Ok(bitmap) = CreateDIBSection(Some(src), &info, DIB_RGB_COLORS, &mut ptr, None, 0) {
            let prev = SelectObject(mem, HGDIOBJ(bitmap.0));
            if !prev.0.is_null()
                && !ptr.is_null()
                && BitBlt(mem, 0, 0, width, height, Some(src), base.x, base.y, SRCCOPY).is_ok()
                && GdiFlush().as_bool()
                && GetForegroundWindow() == wnd
            {
                let bytes =
                    std::slice::from_raw_parts(ptr as *const u8, (width * height * 4) as usize);
                pixels = inspect(width as usize, bytes);
            }
            let _ = SelectObject(mem, prev);
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
        }
        let _ = DeleteDC(mem);
        ReleaseDC(None, src);
        pixels
    }
}

/// A window-specific snapshot for an opted-in client covered by another
/// window. PrintWindow needs a client-sized surface. Only the bottom
/// strip is inspected and the bitmap is released before the next client.
/// Never read desktop coordinates for a background process.
pub fn covered<T>(
    key: ProcKey,
    inspect: impl FnOnce(usize, &[u8], &[u8]) -> T,
) -> Option<(bool, T)> {
    use windows::Win32::{
        Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS},
        UI::WindowsAndMessaging::IsHungAppWindow,
    };
    let _guard = crate::util::open_verified(key, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    let wnd = HWND(crate::client_ctl::main_window(key.pid)? as _);
    unsafe {
        if IsIconic(wnd).as_bool() || IsHungAppWindow(wnd).as_bool() {
            return None;
        }
        let mut client = RECT::default();
        GetClientRect(wnd, &mut client).ok()?;
        let (w, h) = (client.right, client.bottom);
        if !(360..=8192).contains(&w) || h < 290 || w.saturating_mul(h) > 16_777_216 {
            return None;
        }
        let width = w as usize;
        let mem = CreateCompatibleDC(None);
        if mem.0.is_null() {
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB.0;
        let mut ptr = std::ptr::null_mut();
        let mut out = None;
        if let Ok(bitmap) = CreateDIBSection(Some(mem), &info, DIB_RGB_COLORS, &mut ptr, None, 0) {
            let prev = SelectObject(mem, HGDIOBJ(bitmap.0));
            let mut pid = 0;
            GetWindowThreadProcessId(wnd, Some(&mut pid));
            // PW_CLIENTONLY | PW_RENDERFULLCONTENT. A blank result or a
            // window from another process must never supply a reading.
            if pid == key.pid
                && !prev.0.is_null()
                && !ptr.is_null()
                && PrintWindow(wnd, mem, PRINT_WINDOW_FLAGS(3)).as_bool()
                && GdiFlush().as_bool()
            {
                let pixels = std::slice::from_raw_parts(
                    (ptr as *const u8).add((h as usize - 290) * width * 4),
                    width * 290 * 4,
                );
                let crop = |x: usize, y: usize, cw: usize, ch: usize| {
                    let mut buf = Vec::with_capacity(cw * ch * 4);
                    for j in y..y + ch {
                        let start = 4 * (j * width + x);
                        buf.extend_from_slice(&pixels[start..start + cw * 4]);
                    }
                    buf
                };
                let play = has_play_menu(200, &crop(0, 0, 200, 204));
                let cw = (width / 3).clamp(360, 640);
                let ch = (h as usize / 6).clamp(120, 224);
                let bar = crop((width - cw) / 2, 290 - ch, cw, ch);
                let coin = crop(0, 290 - 72, 224, 72);
                if play || bar.chunks_exact(4).step_by(29).any(|v| v[1] > 30) {
                    out = Some((play, inspect(cw, &bar, &coin)));
                }
            }
            let _ = SelectObject(mem, prev);
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
        }
        let _ = DeleteDC(mem);
        out
    }
}

// Two short text signatures from the supplied start screen. Matching both
// lines at the expected spacing rejects chat, toolbar labels and HUD digits.
const PLAY: [u64; 12] = [
    0xfe3807186,
    0xff380f1c6,
    0xe7380f0ce,
    0xe3380d8cc,
    0xe3380d87c,
    0xe73819878,
    0xff3819c78,
    0xfc381fc30,
    0xe0383fc30,
    0xe03838c30,
    0xe03e10610,
    0xe03c80030,
];
const CONTROLS: [u64; 12] = [
    0x1e0f0619f,
    0x3f3f8719f,
    0x7239c7183,
    0xe070c7983,
    0xc060c7983,
    0xc060c6d83,
    0xc060c6d83,
    0xc060c6783,
    0xe070c6783,
    0x7339c6383,
    0x7f3f86383,
    0x1e0e06183,
];
fn has_play_menu(w: usize, pixels: &[u8]) -> bool {
    if w != 200 || pixels.len() != 200 * 204 * 4 {
        return false;
    }
    // Precompute a small bitmap. Only the leftmost 128 columns contain
    // the beginnings of the two labels.
    let mut rows = [0u128; 204];
    for (row, line) in rows.iter_mut().zip(pixels.chunks_exact(w * 4)) {
        for px in line.chunks_exact(4).take(128) {
            let light = px[1] >= 125 && px[2] >= 130 && px[0] >= 104;
            *row = (*row << 1) | u128::from(light);
        }
    }
    let matches = |x: usize, y: usize, template: &[u64; 12]| {
        let mut diff = 0;
        for (j, expected) in template.iter().enumerate() {
            let got = ((rows[y + j] >> (92 - x)) as u64) & 0xfffffffff;
            diff += (got ^ expected).count_ones();
            if diff > 88 {
                return false;
            }
        }
        true
    };
    if matches(46, 66, &PLAY) && matches(46, 96, &CONTROLS) {
        return true;
    }
    for y in 3..159 {
        for x in 20..=88 {
            if matches(x, y, &PLAY) && (28..=32).any(|gap| matches(x, y + gap, &CONTROLS)) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod play_tests {
    use super::*;
    #[test]
    fn requires_both_labels() {
        let mut b = vec![0u8; 200 * 204 * 4];
        assert!(!has_play_menu(200, &b));
        for (y0, shape) in [(66, PLAY), (96, CONTROLS)] {
            for (j, row) in shape.iter().enumerate() {
                for i in 0..36 {
                    if row & (1 << (35 - i)) != 0 {
                        let idx = ((y0 + j) * 200 + 46 + i) * 4;
                        b[idx..idx + 4].fill(255);
                    }
                }
            }
            assert_eq!(has_play_menu(200, &b), y0 == 96);
        }
    }
    #[test]
    fn reference_screens() {
        let Ok(dir) = std::env::var("GLASS_TEST_DIR") else {
            return;
        };
        let button = std::fs::read(std::path::Path::new(&dir).join("menu-button.bgra")).unwrap();
        assert!(has_menu(110, &button));
        assert!(!has_menu(110, &vec![0; button.len()]));
        for (name, expected) in [("start-play.bgra", true), ("world-play.bgra", false)] {
            let bytes = std::fs::read(std::path::Path::new(&dir).join(name)).unwrap();
            assert_eq!(has_play_menu(200, &bytes), expected)
        }
    }
}
