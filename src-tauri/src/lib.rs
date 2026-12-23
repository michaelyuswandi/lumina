mod auto_lyrics;
mod bible;
mod capture;
mod commands;
mod db;
mod display;
mod import;
mod luxora;
mod mcp;
mod media;
#[cfg(target_os = "macos")]
mod menu;
mod ndi;
mod state;
mod web;

use tauri::Manager;

use commands::ai::{ai_chat_completion, ai_list_models, get_ai_config, probe_ai_models, save_ai_config};
use commands::ai_agent::{approve_ai_agent_action, run_ai_agent, stop_ai_agent, undo_ai_agent_run, AiAgentHub};
use commands::bg_index::{auto_match_schedule_backgrounds, save_media_index_tags, save_song_index_tags, set_song_tempo};
use commands::audio::{delete_audio_playlist, load_audio_playlist, read_audio_bytes, reorder_audio_queue, save_audio_playlist, set_audio_deck_prefs, set_audio_track_meta, shuffle_audio_queue};
use commands::auto_lyrics::{
    auto_lyrics_notify_manual_override, auto_lyrics_process_audio, auto_lyrics_transcribe_test,
    cancel_auto_lyrics_download, delete_auto_lyrics_engine, delete_auto_lyrics_model,
    download_auto_lyrics_engine, download_auto_lyrics_model, get_auto_lyrics_status,
    start_auto_lyrics_engine, stop_auto_lyrics_engine, update_auto_lyrics_config,
};
use commands::bible::{get_bible_status, import_bible_file, list_bible_books, project_bible_verses, search_bible};
use commands::capture::{get_capture_permission, list_capture_targets, open_capture_settings, request_capture_permission};
use commands::display::{
    get_displays, set_auto_open_output_on_live, set_output_display, set_output_placement,
    set_stage_display, set_stage_placement, toggle_output_window, toggle_stage_window,
    update_stage_control,
};
use commands::ephemeral::{
    add_ephemeral_media_to_schedule, begin_ephemeral_deck, cancel_ephemeral_deck,
    clear_ephemeral_cache, commit_ephemeral_deck, read_pdf_bytes, save_ephemeral_slide,
};
use commands::media::{
    add_audio_files_to_deck, add_live_input, control_audio, control_video, create_image_deck,
    create_media_collection, delete_custom_background, delete_custom_backgrounds_many,
    delete_media_collection, import_media_files, manage_audio_queue, project_media_clip,
    remove_media, remove_media_many, report_video_progress, save_media_thumbnail,
    set_background_media, set_background_preset, set_item_audio, set_logo_media,
    set_media_collections, toggle_media_favorite, upsert_custom_background,
};
use commands::song::{delete_song, delete_songs_many, duplicate_song, search_songs, upsert_song};
use commands::presentation::{
    create_presentation_from_media, import_deck_media_files, import_keynote_deck,
    import_motion_lyric_pack, import_pptx_deck, save_pdf_deck_to_library, set_slide_transitions,
    toggle_slide_stream, update_deck_settings, update_slide_foreground, update_transitions_config,
    upsert_presentation_deck,
};
use commands::fonts::list_system_fonts;
use commands::html::{control_live_html, create_html_slide_deck, report_html_deck_meta};
use commands::luxora::{
    discover_luxora_servers, get_luxora_status, pair_luxora, refresh_luxora_catalog,
    report_media_timecode, set_luxora_cue, trigger_luxora_cue, update_luxora_config,
};
use commands::mcp::{get_mcp_status, regenerate_mcp_token, update_mcp_config};
use commands::presentation_export::{save_exported_pdf, save_exported_slide_images};
use commands::projection::{
    add_schedule_section, add_to_schedule, clear_schedule, execute_action_macro,
    export_service_bundle, get_snapshot, go_live, import_service_bundle, jump_live_section,
    load_schedule_file, move_schedule_item, remove_from_schedule, reorder_schedule,
    reset_action_macros, save_action_macros, save_schedule_file, select_preview_item,
    set_override_mode, step_live_slide, update_schedule_section, update_theme,
};
use commands::props::{clear_all_props, delete_prop, delete_props_many, duplicate_prop, reorder_props, set_schedule_prop_cues, toggle_prop, update_prop_routing, upsert_prop};
use commands::schedule_library::{delete_saved_schedule, duplicate_saved_schedule, get_schedule_library, load_saved_schedule, new_blank_schedule, rename_saved_schedule, save_schedule_to_library, set_active_schedule_file_path};
use commands::schedule_search::{add_many_to_schedule, match_schedule_list, smart_search_items};
use commands::screens::{
    delete_screen, ensure_live_server, ensure_phone_cam_server, get_ndi_status,
    get_phone_cam_status, kick_remote_session, list_ndi_sources, push_ndi_frame,
    refresh_web_status, calibrate_screen, reset_screens, set_live_safety_prefs, set_web_port,
    toggle_screen, update_remote_config, upsert_screen,
};
use commands::settings::{
    auto_backup_before_update, backup_database, clear_all_songs, clear_sample_songs,
    consolidate_external_media, export_full_backup, get_storage_stats, import_ew_folder,
    import_openlp_db, import_song_files, import_txt_files, restore_database, scan_ew_folder,
    scan_openlp_db, set_copy_media_on_import,
};
use commands::template::{
    apply_template_to_item, create_collection, delete_collection, delete_template,
    delete_templates_many, set_active_template, set_item_collections, toggle_favorite,
    upsert_template,
};
use db::Database;
use media::handle_media_request;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build());
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .menu(menu::build_app_menu)
            .on_menu_event(|app, event| menu::handle_menu_event(app, event.id().as_ref()));
    }
    builder
        .on_window_event(display::screen::handle_main_window_event)
        .register_asynchronous_uri_scheme_protocol("media", |ctx, req, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(handle_media_request(&app, req));
            });
        })
        .setup(|app| {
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
            app.manage(state);
            app.manage(mcp_hub);
            app.manage(web_hub);
            app.manage(ndi::NdiHub::new());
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
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_displays,
            toggle_output_window,
            toggle_stage_window,
            set_output_display,
            set_output_placement,
            set_auto_open_output_on_live,
            set_stage_display,
            set_stage_placement,
            update_stage_control,
            select_preview_item,
            go_live,
            step_live_slide,
            set_override_mode,
            update_theme,
            add_to_schedule,
            reorder_schedule,
            remove_from_schedule,
            move_schedule_item,
            clear_schedule,
            save_schedule_file,
            load_schedule_file,
            export_service_bundle, import_service_bundle,
            get_schedule_library, set_active_schedule_file_path, save_schedule_to_library, load_saved_schedule,
            rename_saved_schedule, duplicate_saved_schedule, delete_saved_schedule, new_blank_schedule,
            add_schedule_section,
            update_schedule_section,
            execute_action_macro, save_action_macros, reset_action_macros,
            jump_live_section,
            import_media_files,
            add_live_input,
            create_html_slide_deck, control_live_html, report_html_deck_meta,
            project_media_clip,
            toggle_media_favorite,
            set_media_collections,
            create_media_collection,
            delete_media_collection,
            save_media_thumbnail,
            create_image_deck,
            remove_media,
            remove_media_many,
            set_background_media,
            set_background_preset,
            upsert_custom_background,
            delete_custom_background,
            delete_custom_backgrounds_many,
            set_logo_media,
            manage_audio_queue,
            reorder_audio_queue,
            shuffle_audio_queue,
            set_audio_deck_prefs,
            save_audio_playlist,
            load_audio_playlist,
            delete_audio_playlist,
            set_audio_track_meta,
            read_audio_bytes,
            add_audio_files_to_deck,
            set_item_audio,
            control_video, control_audio, report_video_progress,
            upsert_song,
            duplicate_song,
            delete_song,
            delete_songs_many,
            upsert_template,
            delete_template,
            delete_templates_many,
            set_active_template,
            apply_template_to_item,
            toggle_favorite,
            set_item_collections,
            create_collection,
            delete_collection,
            scan_ew_folder,
            import_ew_folder,
            scan_openlp_db,
            import_openlp_db,
            import_song_files,
            import_txt_files,
            get_storage_stats,
            backup_database,
            clear_sample_songs,
            clear_all_songs,
            set_copy_media_on_import, consolidate_external_media, export_full_backup, restore_database, auto_backup_before_update,
            search_songs, get_bible_status, list_bible_books, search_bible, import_bible_file, project_bible_verses,
            toggle_screen,
            upsert_screen, calibrate_screen,
            delete_screen,
            set_web_port,
            refresh_web_status,
            reset_screens,
            set_live_safety_prefs,
            get_ndi_status,
            list_ndi_sources,
            list_capture_targets,
            get_capture_permission,
            request_capture_permission,
            open_capture_settings,
            ensure_live_server, ensure_phone_cam_server, get_phone_cam_status, push_ndi_frame,
            update_remote_config,
            kick_remote_session,
            read_pdf_bytes,
            begin_ephemeral_deck,
            save_ephemeral_slide,
            commit_ephemeral_deck,
            cancel_ephemeral_deck,
            add_ephemeral_media_to_schedule,
            clear_ephemeral_cache,
            upsert_presentation_deck, update_deck_settings, toggle_slide_stream,
            set_slide_transitions, update_transitions_config, create_presentation_from_media,
            save_pdf_deck_to_library, import_pptx_deck, import_keynote_deck, import_deck_media_files,
            import_motion_lyric_pack, update_slide_foreground,
            save_exported_slide_images, save_exported_pdf, list_system_fonts,
            upsert_prop, delete_prop, delete_props_many, duplicate_prop, toggle_prop, clear_all_props,
            update_prop_routing, reorder_props, set_schedule_prop_cues,
            ai_chat_completion, ai_list_models, get_ai_config, save_ai_config, probe_ai_models,
            run_ai_agent, stop_ai_agent, approve_ai_agent_action, undo_ai_agent_run,
            save_media_index_tags, save_song_index_tags, set_song_tempo, auto_match_schedule_backgrounds,
            discover_luxora_servers, get_luxora_status, update_luxora_config, pair_luxora, refresh_luxora_catalog,
            trigger_luxora_cue, set_luxora_cue, report_media_timecode,
            get_mcp_status, update_mcp_config, regenerate_mcp_token,
            smart_search_items, match_schedule_list, add_many_to_schedule,
            get_auto_lyrics_status, update_auto_lyrics_config,
            download_auto_lyrics_model, cancel_auto_lyrics_download, delete_auto_lyrics_model,
            download_auto_lyrics_engine, delete_auto_lyrics_engine,
            start_auto_lyrics_engine, stop_auto_lyrics_engine,
            auto_lyrics_transcribe_test, auto_lyrics_process_audio, auto_lyrics_notify_manual_override,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SLI application");
}
