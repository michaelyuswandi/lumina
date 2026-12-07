use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter};

pub fn build_app_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let settings_item = MenuItem::with_id(
        app,
        "open_settings",
        "Settings…",
        true,
        Some("CmdOrCtrl+,"),
    )?;
    let display_item = MenuItem::with_id(
        app,
        "open_display_settings",
        "Display & Output Settings…",
        true,
        None::<&str>,
    )?;
    let open_sch = MenuItem::with_id(
        app,
        "open_schedule",
        "Open Schedule…",
        true,
        Some("CmdOrCtrl+O"),
    )?;
    let save_sch = MenuItem::with_id(
        app,
        "save_schedule",
        "Save Schedule…",
        true,
        Some("CmdOrCtrl+S"),
    )?;
    let toggle_output = MenuItem::with_id(
        app,
        "toggle_output",
        "Toggle Audience Output",
        true,
        None::<&str>,
    )?;
    let toggle_stage = MenuItem::with_id(
        app,
        "toggle_stage",
        "Toggle Stage Monitor",
        true,
        None::<&str>,
    )?;

    #[cfg(target_os = "macos")]
    let app_submenu = Submenu::with_items(
        app,
        "Lumina",
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &PredefinedMenuItem::separator(app)?,
            &settings_item,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;

    #[cfg(target_os = "macos")]
    let file_submenu = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &open_sch,
            &save_sch,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;

    #[cfg(not(target_os = "macos"))]
    let file_submenu = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &open_sch,
            &save_sch,
            &PredefinedMenuItem::separator(app)?,
            &settings_item,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;

    let edit_submenu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;

    let projection_submenu = Submenu::with_items(
        app,
        "Projection",
        true,
        &[
            &toggle_output,
            &toggle_stage,
            &PredefinedMenuItem::separator(app)?,
            &display_item,
        ],
    )?;

    let window_submenu = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;

    #[cfg(target_os = "macos")]
    {
        Menu::with_items(
            app,
            &[
                &app_submenu,
                &file_submenu,
                &edit_submenu,
                &projection_submenu,
                &window_submenu,
            ],
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        Menu::with_items(app, &[&file_submenu, &edit_submenu, &projection_submenu])
    }
}

pub fn handle_menu_event(app: &AppHandle, event_id: &str) {
    match event_id {
        "open_settings"
        | "open_display_settings"
        | "open_schedule"
        | "save_schedule"
        | "toggle_output"
        | "toggle_stage" => {
            let _ = app.emit("app:menu-action", event_id);
        }
        _ => {}
    }
}
