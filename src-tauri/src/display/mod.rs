pub mod screen;

use serde::Serialize;
use tauri::{AppHandle, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub scale_factor: f64,
    pub is_primary: bool,
}

pub(crate) fn monitor_unique_id(idx: usize, m: &Monitor, all: &[Monitor]) -> String {
    let raw_name = m.name().cloned().unwrap_or_else(|| format!("Display {}", idx + 1));
    let dup_count = all
        .iter()
        .filter(|other| other.name().map(|n| n == &raw_name).unwrap_or(false))
        .count();
    if dup_count > 1 {
        let pos = m.position();
        format!("{raw_name}@{},{}", pos.x, pos.y)
    } else {
        raw_name
    }
}

pub fn list_displays(app: &AppHandle) -> Result<Vec<DisplayInfo>, String> {
    let primary_name = app
        .primary_monitor()
        .map_err(|e| e.to_string())?
        .and_then(|m| m.name().cloned());

    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    Ok(monitors
        .iter()
        .enumerate()
        .map(|(idx, m)| monitor_to_info(idx, m, &monitors, primary_name.as_deref()))
        .collect())
}

fn friendly_display_name(raw_name: &str, idx: usize) -> String {
    if let Some(rest) = raw_name.strip_prefix("\\\\.\\DISPLAY") {
        if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
            return format!("Display {rest}");
        }
        return format!("Display {}", idx + 1);
    }
    raw_name.to_string()
}

fn monitor_to_info(
    idx: usize,
    m: &Monitor,
    all: &[Monitor],
    primary_name: Option<&str>,
) -> DisplayInfo {
    let raw_name = m.name().cloned().unwrap_or_else(|| format!("Display {}", idx + 1));
    let id = monitor_unique_id(idx, m, all);
    let name = friendly_display_name(&raw_name, idx);
    let pos = m.position();
    let size = m.size();
    let is_primary = primary_name.map(|p| p == raw_name).unwrap_or(idx == 0);
    DisplayInfo {
        id,
        name,
        width: size.width,
        height: size.height,
        x: pos.x,
        y: pos.y,
        scale_factor: m.scale_factor(),
        is_primary,
    }
}

pub(crate) fn apply_bounds_sized(
    win: &WebviewWindow,
    monitor: &Monitor,
    windowed: bool,
    win_w: f64,
    win_h: f64,
) -> Result<(), String> {
    let pos = *monitor.position();
    let size = *monitor.size();
    let scale = monitor.scale_factor().max(1.0);

    if windowed {
        let phys_w = (win_w * scale).round().max(320.0) as u32;
        let phys_h = (win_h * scale).round().max(180.0) as u32;
        let pad_x = (24.0 * scale).round() as i32;
        let pad_y = (48.0 * scale).round() as i32;
        let target_x = pos.x + (size.width as i32 - phys_w as i32 - pad_x).max(pad_x);
        let target_y = pos.y + (size.height as i32 - phys_h as i32 - pad_y).max(pad_y);
        win.set_position(PhysicalPosition::new(target_x, target_y))
            .map_err(|e| e.to_string())?;
        win.set_size(PhysicalSize::new(phys_w, phys_h))
            .map_err(|e| e.to_string())?;
        let _ = win.set_size(PhysicalSize::new(phys_w, phys_h));
    } else {
        win.set_position(PhysicalPosition::new(pos.x, pos.y))
            .map_err(|e| e.to_string())?;
        win.set_size(PhysicalSize::new(size.width, size.height))
            .map_err(|e| e.to_string())?;
        // Re-apply size once after cross-monitor DPI change (Windows WM_DPICHANGED).
        let _ = win.set_size(PhysicalSize::new(size.width, size.height));
    }
    Ok(())
}
