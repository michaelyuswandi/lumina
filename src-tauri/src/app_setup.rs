use tauri::Manager;

use crate::commands::ai_agent::AiAgentHub;
use crate::db::Database;
use crate::state::AppState;
use crate::{auto_lyrics, commands, luxora, mcp, media, ndi, state, web};

pub fn init_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir().ok();
    let db_path = data_dir.as_ref().map(|dir| dir.join("lumina.db"));
    let media_dir = data_dir.as_ref().map(|dir| dir.join("media"));
    let mut db_error: Option<String> = None;
    let db = db_path.and_then(|p| match Database::open(&p) {
        Ok(d) => Some(d),
        Err(e) => {
            eprintln!("[Lumina] DB open error: {e}");
            db_error = Some(e);
            None
        }
    });
    let state = AppState::new_with_media_dir(db, media_dir);
    if db_error.is_some() {
        state.set_db_error(db_error);
    }
    if let Some(mport) = media::http_stream::start_media_stream_server(app.handle().clone()) {
        state.set_media_port(mport);
    }
    let lux_cfg = state.luxora_config();
    let mcp_hub = mcp::McpHub::new();
    mcp_hub.init_from_state(&app.handle(), &state);
    let phone_hub = web::phone_cam::PhoneCamHub::new();
    app.manage(phone_hub);
    let web_hub = web::WebServerHub::new();
    web_hub.sync_for_state(&app.handle(), &state);
    let ndi_hub = ndi::NdiHub::new();
    ndi_hub.sync_for_state(&state);
    app.manage(state);
    app.manage(mcp_hub);
    app.manage(web_hub);
    app.manage(ndi_hub);
    app.manage(AiAgentHub::new());
    app.manage(auto_lyrics::AutoLyricsHub::new());
    app.manage(media::stream_bridge::LiveStreamHub::new());
    let lux_hub = luxora::LuxoraHub::new();
    if lux_cfg.enabled {
        lux_hub.ensure_started(&app.handle(), lux_cfg);
    }
    app.manage(lux_hub);
    let bg_app = app.handle().clone();
    std::thread::spawn(move || {
        if let Some(st) = bg_app.try_state::<AppState>() {
            if st.verify_media_files_bg() {
                if let Ok(snap) = st.snapshot() {
                    commands::broadcast_snapshot(&bg_app, &snap);
                }
            }
        }
    });
    let reaper_app = app.handle().clone();
    std::thread::spawn(move || loop {
        if let Some(st) = reaper_app.try_state::<AppState>() {
            st.wait_prop_reaper(state::prop_ops::now_epoch_ms());
            let now_ms = state::prop_ops::now_epoch_ms();
            if let Some(snap) = st.reap_expired_props(now_ms) {
                commands::broadcast_snapshot(&reaper_app, &snap);
            }
        } else {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
    Ok(())
}
