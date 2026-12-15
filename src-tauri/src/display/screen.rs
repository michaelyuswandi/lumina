use tauri::window::Color;
use tauri::{AppHandle, Manager, Monitor, Theme, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::state::{AppState, ObsBgMode, OutputPlacement, OutputScreen, ScreenRole};

use super::{apply_bounds_sized, monitor_unique_id};

pub fn screen_window_label(screen_id: &str) -> String {
    format!("screen-{screen_id}")
}

fn default_window_size(role: ScreenRole) -> (f64, f64) {
    match role {
        ScreenRole::Main => (680.0, 382.5),
        ScreenRole::Obs => (960.0, 540.0),
        ScreenRole::Singer | ScreenRole::Backstage => (920.0, 540.0),
    }
}

pub(crate) fn resolve_screen_monitor(
    app: &AppHandle,
    screen: &OutputScreen,
    exclude_display: Option<&str>,
) -> Result<(Monitor, String, bool), String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("No displays detected".to_string());
    }
    let primary_name = app
        .primary_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().cloned());

    let ids: Vec<String> = monitors
        .iter()
        .enumerate()
        .map(|(i, m)| monitor_unique_id(i, m, &monitors))
        .collect();

    if let Some(wanted) = screen.display_id.as_deref() {
        if let Some((idx, m)) = monitors.iter().enumerate().find(|(i, m)| {
            ids[*i] == wanted || m.name().map(|n| n == wanted).unwrap_or(false)
        }) {
            let is_primary = primary_name.as_deref() == m.name().map(|s| s.as_str());
            return Ok((m.clone(), ids[idx].clone(), is_primary));
        }
    }

    if screen.role == ScreenRole::Main {
        if let Some((idx, m)) = monitors
            .iter()
            .enumerate()
            .find(|(_, m)| m.name().cloned() != primary_name)
        {
            return Ok((m.clone(), ids[idx].clone(), false));
        }
    } else if let Some((idx, m)) = monitors.iter().enumerate().find(|(i, m)| {
        m.name().cloned() != primary_name
            && exclude_display.map(|ex| ex != ids[*i]).unwrap_or(true)
    }) {
        return Ok((m.clone(), ids[idx].clone(), false));
    }

    if let Some((idx, m)) = monitors
        .iter()
        .enumerate()
        .find(|(_, m)| m.name().cloned() == primary_name)
    {
        return Ok((m.clone(), ids[idx].clone(), true));
    }
    Ok((monitors[0].clone(), ids[0].clone(), true))
}

pub fn open_or_update_screen_window(
    app: &AppHandle,
    screen: &OutputScreen,
    exclude_display: Option<&str>,
) -> Result<String, String> {
    let (monitor, chosen_id, is_primary) = resolve_screen_monitor(app, screen, exclude_display)?;
    let use_windowed = match screen.placement {
        OutputPlacement::Auto => is_primary,
        OutputPlacement::Windowed => true,
        OutputPlacement::Fullscreen => false,
    };
    let (win_w, win_h) = default_window_size(screen.role);
    let label = screen_window_label(&screen.id);

    let transparent = screen.role == ScreenRole::Obs && screen.obs_bg_mode == ObsBgMode::Transparent;

    if let Some(existing) = app.get_webview_window(&label) {
        if use_windowed {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            let _ = existing.set_fullscreen(false);
            let _ = existing.set_resizable(true);
            let _ = existing.set_decorations(!transparent);
            let _ = existing.set_shadow(!transparent);
            let _ = existing.set_always_on_top(false);
            let _ = existing.set_skip_taskbar(false);
            apply_bounds_sized(&existing, &monitor, true, win_w, win_h)?;
            let _ = existing.show();
        } else {
            let _ = existing.set_resizable(false);
            let _ = existing.set_decorations(false);
            let _ = existing.set_shadow(false);
            let _ = existing.set_always_on_top(true);
            let _ = existing.set_skip_taskbar(true);
            apply_bounds_sized(&existing, &monitor, false, win_w, win_h)?;
            let _ = existing.show();
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            {
                let _ = existing.set_decorations(false);
                if !transparent {
                    let _ = existing.set_fullscreen(true);
                } else {
                    let _ = apply_bounds_sized(&existing, &monitor, false, win_w, win_h);
                }
            }
            #[cfg(target_os = "macos")]
            let _ = apply_bounds_sized(&existing, &monitor, false, win_w, win_h);
        }
        return Ok(chosen_id);
    }

    let url = WebviewUrl::App("index.html".into());
    let mut builder = WebviewWindowBuilder::new(app, &label, url)
        .title(format!("Lumina — {}", screen.name))
        .decorations(use_windowed && !transparent)
        .shadow(use_windowed && !transparent)
        .transparent(transparent)
        .resizable(use_windowed)
        .always_on_top(!use_windowed)
        .skip_taskbar(!use_windowed)
        .visible(false)
        .focused(false)
        .theme(Some(Theme::Dark));

    if !transparent {
        builder = builder.background_color(Color(0, 0, 0, 255));
    }

    if use_windowed {
        builder = builder.inner_size(win_w, win_h);
    }

    let win = builder
        .build()
        .map_err(|e| format!("Failed to create screen window '{}': {e}", screen.name))?;

    #[cfg(not(target_os = "macos"))]
    {
        let _ = win.remove_menu();
    }

    apply_bounds_sized(&win, &monitor, use_windowed, win_w, win_h)?;
    let _ = win.show();
    if !use_windowed {
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            let _ = win.set_decorations(false);
            if !transparent {
                let _ = win.set_fullscreen(true);
            } else {
                let _ = apply_bounds_sized(&win, &monitor, false, win_w, win_h);
            }
        }
        #[cfg(target_os = "macos")]
        let _ = apply_bounds_sized(&win, &monitor, false, win_w, win_h);
    }

    let app_handle = app.clone();
    let sid = screen.id.clone();
    win.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                if let Ok(snap) = state.set_screen_enabled(&sid, false, None) {
                    crate::commands::broadcast_snapshot(&app_handle, &snap);
                }
            }
        }
    });

    Ok(chosen_id)
}

pub fn close_screen_window(app: &AppHandle, screen_id: &str) -> Result<(), String> {
    let label = screen_window_label(screen_id);
    if let Some(existing) = app.get_webview_window(&label) {
        existing.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn handle_main_window_event(window: &tauri::Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    if matches!(event, WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed) {
        let app = window.app_handle();
        for (label, win) in app.webview_windows() {
            if label != "main" {
                let _ = win.destroy();
            }
        }
        if matches!(event, WindowEvent::Destroyed) {
            app.exit(0);
        }
    }
}
