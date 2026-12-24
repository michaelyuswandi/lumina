use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use tauri::{AppHandle, Manager, Theme, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::display::apply_bounds_sized;
use crate::display::screen::resolve_screen_monitor;
use crate::state::{AppState, HtmlNavState, OutputPlacement, OverrideMode, ScreenRole};

const WEB_OUT_LABEL: &str = "web-output";
static LAST_SEQ: AtomicU64 = AtomicU64::new(0);
static LAST_URL: Mutex<Option<String>> = Mutex::new(None);

fn normalize_external_url(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with("http://") || t.starts_with("https://") {
        t.to_string()
    } else {
        format!("https://{t}")
    }
}

fn eval_script_for_nav(nav: &HtmlNavState) -> Option<String> {
    match nav.action.as_str() {
        "next" => Some(
            "(function(){if(window.Reveal&&window.Reveal.next){window.Reveal.next();return;}var t=document.activeElement&&document.activeElement!==document.body?document.activeElement:document;var o={key:'ArrowRight',code:'ArrowRight',keyCode:39,which:39,bubbles:true,cancelable:true};t.dispatchEvent(new KeyboardEvent('keydown',o));window.dispatchEvent(new KeyboardEvent('keydown',o));})();".into(),
        ),
        "prev" => Some(
            "(function(){if(window.Reveal&&window.Reveal.prev){window.Reveal.prev();return;}var t=document.activeElement&&document.activeElement!==document.body?document.activeElement:document;var o={key:'ArrowLeft',code:'ArrowLeft',keyCode:37,which:37,bubbles:true,cancelable:true};t.dispatchEvent(new KeyboardEvent('keydown',o));window.dispatchEvent(new KeyboardEvent('keydown',o));})();".into(),
        ),
        "scrollDown" => Some("window.scrollBy({top:Math.round((window.innerHeight||720)*0.72),behavior:'smooth'});".into()),
        "scrollUp" => Some("window.scrollBy({top:-Math.round((window.innerHeight||720)*0.72),behavior:'smooth'});".into()),
        "reload" => Some("window.location.reload();".into()),
        "back" => Some("window.history.back();".into()),
        "forward" => Some("window.history.forward();".into()),
        "goto" => nav.slide_index.map(|n| format!("if(window.Reveal&&window.Reveal.slide)window.Reveal.slide({n});")),
        "key" => nav.key.as_ref().map(|k| {
            let k_json = serde_json::to_string(k).unwrap_or_else(|_| "\"\"".into());
            format!("(function(){{var k={k_json};var t=document.activeElement&&document.activeElement!==document.body?document.activeElement:document;t.dispatchEvent(new KeyboardEvent('keydown',{{key:k,code:k,bubbles:true}}));}})();")
        }),
        _ => None,
    }
}

fn ensure_browser_window(app: &AppHandle, state: &AppState, parsed: Url) -> Option<(WebviewWindow, bool)> {
    let snap = state.live_update().ok()?;
    let main_screen = snap.screens.iter().find(|s| s.role == ScreenRole::Main).cloned()?;
    let (monitor, _, is_primary) = resolve_screen_monitor(app, &main_screen, None).ok()?;
    let use_windowed = match main_screen.placement {
        OutputPlacement::Auto => is_primary,
        OutputPlacement::Windowed => true,
        OutputPlacement::Fullscreen => false,
    };

    if let Some(existing) = app.get_webview_window(WEB_OUT_LABEL) {
        let _ = apply_bounds_sized(&existing, &monitor, use_windowed, 960.0, 540.0);
        let _ = existing.show();
        return Some((existing, false));
    }

    let mut builder = WebviewWindowBuilder::new(app, WEB_OUT_LABEL, WebviewUrl::External(parsed))
        .title("Lumina — Web Output")
        .decorations(use_windowed)
        .shadow(use_windowed)
        .resizable(use_windowed)
        .always_on_top(!use_windowed)
        .skip_taskbar(!use_windowed)
        .visible(false)
        .focused(false)
        .theme(Some(Theme::Dark));
    if use_windowed {
        builder = builder.inner_size(960.0, 540.0);
    }
    let win = builder.build().ok()?;
    let _ = apply_bounds_sized(&win, &monitor, use_windowed, 960.0, 540.0);
    let _ = win.show();
    Some((win, true))
}

pub fn sync_browser_output(app: &AppHandle, state: &AppState) {
    let Ok(live) = state.live_update() else { return };
    let main_active = live.output_open
        || live.screens.iter().any(|s| s.role == ScreenRole::Main && s.enabled);
    let want_open = main_active
        && matches!(live.override_mode, OverrideMode::Live | OverrideMode::ClearText)
        && live.html_nav.browser_window
        && live.html_nav.url.as_deref().map(|u| !u.trim().is_empty()).unwrap_or(false);

    if !want_open {
        if let Some(win) = app.get_webview_window(WEB_OUT_LABEL) {
            let _ = win.hide();
        }
        LAST_SEQ.store(live.html_nav.seq, Ordering::Relaxed);
        return;
    }

    let raw_url = live.html_nav.url.as_deref().unwrap_or("");
    let norm = normalize_external_url(raw_url);
    let Ok(parsed) = Url::parse(&norm) else { return };

    let Some((win, created)) = ensure_browser_window(app, state, parsed.clone()) else { return };
    if let Ok(mut guard) = LAST_URL.lock() {
        let changed = guard.as_deref() != Some(norm.as_str());
        if changed {
            *guard = Some(norm);
            if !created {
                let _ = win.navigate(parsed);
            }
        }
    }

    let prev_seq = LAST_SEQ.swap(live.html_nav.seq, Ordering::Relaxed);
    if live.html_nav.seq != prev_seq && live.html_nav.action != "navigate" {
        if let Some(js) = eval_script_for_nav(&live.html_nav) {
            let _ = win.eval(&js);
        }
    }
}
