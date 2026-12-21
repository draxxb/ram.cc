//! The frame is stored in logical pixels so a change in Windows display
//! scaling preserves the usable size. Only the main launcher is affected.
use crate::state::Shared;
use ram_core::model::LauncherSize;
use tauri::{Manager, PhysicalSize};

pub fn remember(window: &tauri::Window, event: &tauri::WindowEvent) {
    if let Some(frame) = frame_at_close(window, event) {
        if let Ok(mut s) = window.state::<Shared>().lock() {
            s.store.launcher_size = Some(frame);
            // ExitRequested saves this with the rest of the store.
        }
    }
}

fn frame_at_close(window: &tauri::Window, event: &tauri::WindowEvent) -> Option<LauncherSize> {
    if window.label() != "main" || !matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
        return None;
    }
    let scale = window.scale_factor().ok()?;
    let (width, height, maximized) =
        ram_win::window::manager_frame(window.hwnd().ok()?.0 as isize)?;
    Some(LauncherSize {
        width: width as f64 / scale,
        height: height as f64 / scale,
        maximized,
    })
}

fn client_extent(logical: f64, scale: f64, frame: u32, work: u32) -> Option<u32> {
    let outer = (logical * scale).round() as u32;
    outer.min(work).checked_sub(frame).filter(|&n| n > 0)
}

pub fn restore(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let saved = window
        .state::<Shared>()
        .lock()
        .ok()
        .and_then(|s| s.store.launcher_size);
    restore_frame(window, saved)
}

fn restore_frame(window: &tauri::WebviewWindow, saved: Option<LauncherSize>) -> tauri::Result<()> {
    let Some(saved) = saved else { return Ok(()) };
    let scale = window.scale_factor()?;
    let outer = window.outer_size()?;
    let inner = window.inner_size()?;
    let work = window
        .current_monitor()?
        .map(|m| m.work_area().size)
        .unwrap_or(PhysicalSize::new(u32::MAX, u32::MAX));
    let width = client_extent(
        saved.width,
        scale,
        outer.width.saturating_sub(inner.width),
        work.width,
    );
    let height = client_extent(
        saved.height,
        scale,
        outer.height.saturating_sub(inner.height),
        work.height,
    );
    if let (Some(w), Some(h)) = (width, height) {
        window.set_size(PhysicalSize::new(w, h))?;
        window.center()?;
        if saved.maximized {
            window.maximize()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_round_trip_and_display_changes() {
        assert_eq!(client_extent(1082.0, 1.0, 16, 1920), Some(1066));
        assert_eq!(client_extent(1083.0 / 1.25, 1.25, 20, 1920), Some(1063));
        assert_eq!(client_extent(1082.0, 1.5, 24, 1920), Some(1599));
        assert_eq!(client_extent(1792.0, 1.0, 16, 1280), Some(1264));
        assert_eq!(client_extent(0.0, 1.0, 16, 1920), None);
    }

    #[test]
    fn old_profiles_get_defaults_and_new_profiles_round_trip() {
        use ram_core::model::Store;
        let mut store: Store = serde_json::from_str("{}").unwrap();
        assert_eq!(store.launcher_size, None);
        store.launcher_size = Some(LauncherSize {
            width: 1048.0,
            height: 691.2,
            maximized: true,
        });
        let data = serde_json::to_vec(&store).unwrap();
        let loaded: Store = serde_json::from_slice(&data).unwrap();
        assert_eq!(loaded.launcher_size, store.launcher_size);
    }
    // Use one event loop per process and a blank, hidden WebView so the test
    // never opens the manager profile or starts the Roblox client watcher.
    #[test]
    #[ignore = "Windows desktop integration test"]
    fn close_and_reopen() {
        const PROFILE: &str = "RAM_CC_WINDOW_TEST_DIR";
        let Some(dir) = std::env::var_os(PROFILE) else {
            let dir = tempfile::tempdir().unwrap();
            for _ in 0..2 {
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--ignored",
                        "--exact",
                        "window_size::tests::close_and_reopen",
                        "--nocapture",
                    ])
                    .env(PROFILE, dir.path())
                    .status()
                    .unwrap();
                assert!(status.success());
                assert!(dir.path().join("size.json").is_file());
            }
            return;
        };
        let path = std::path::PathBuf::from(dir).join("size.json");
        let mut context = tauri::generate_context!();
        let config = &mut context.config_mut().app.windows[0];
        config.data_directory = Some(path.with_extension("webview"));
        config.url = tauri::WebviewUrl::External("about:blank".parse().unwrap());
        let output = path.clone();
        let app = tauri::Builder::default()
            .any_thread()
            .on_window_event(move |w, e| {
                if let Some(frame) = frame_at_close(w, e) {
                    std::fs::write(&output, serde_json::to_vec(&frame).unwrap()).unwrap();
                }
            })
            .setup(move |app| {
                let w = app.get_webview_window("main").unwrap();
                let expected =
                    tauri::LogicalSize::new(1040.0, 665.0).to_physical::<u32>(w.scale_factor()?);
                if path.exists() {
                    let size = serde_json::from_slice(&std::fs::read(&path)?)?;
                    restore_frame(&w, Some(size))?;
                    eprintln!("Reopened with client size {:?}", w.inner_size()?);
                } else {
                    w.set_size(expected)?;
                    eprintln!("Resized client to {:?}", w.inner_size()?);
                }
                assert_eq!(w.inner_size()?, expected);
                w.close()?;
                Ok(())
            })
            .build(context)
            .unwrap();
        assert_eq!(app.run_return(|_, _| {}), 0);
    }
}
