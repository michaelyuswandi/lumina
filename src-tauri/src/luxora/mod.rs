mod catalog;
pub mod discovery;
#[cfg(test)]
mod discovery_tests;
pub mod http_client;
pub mod models;
mod worker;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::time::Duration;

use tauri::AppHandle;

use models::{LuxoraConfig, LuxoraCue, LuxoraStatus, LuxoraTimecodeReport};
use worker::{run_worker, WorkerMsg};

pub struct LuxoraHub {
    tx: Mutex<Option<mpsc::Sender<WorkerMsg>>>,
    status: Arc<RwLock<LuxoraStatus>>,
    pending_tc: Arc<Mutex<Option<LuxoraTimecodeReport>>>,
    tc_notified: Arc<AtomicBool>,
}

impl Default for LuxoraHub {
    fn default() -> Self {
        Self::new()
    }
}

impl LuxoraHub {
    pub fn new() -> Self {
        Self {
            tx: Mutex::new(None),
            status: Arc::new(RwLock::new(LuxoraStatus::default())),
            pending_tc: Arc::new(Mutex::new(None)),
            tc_notified: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn ensure_started(&self, app: &AppHandle, initial_cfg: LuxoraConfig) {
        let Ok(mut guard) = self.tx.lock() else { return };
        if guard.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let st = Arc::clone(&self.status);
        let tc = Arc::clone(&self.pending_tc);
        let tc_flag = Arc::clone(&self.tc_notified);
        let handle = app.clone();
        let _ = std::thread::Builder::new()
            .name("lumina-luxora-bridge".into())
            .spawn(move || run_worker(handle, rx, st, tc, tc_flag, initial_cfg));
        *guard = Some(tx);
    }

    pub fn status(&self) -> LuxoraStatus {
        self.status.read().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn update_config(&self, app: &AppHandle, cfg: LuxoraConfig) {
        self.ensure_started(app, cfg.clone());
        if let Ok(guard) = self.tx.lock() {
            if let Some(tx) = guard.as_ref() {
                let _ = tx.send(WorkerMsg::SetConfig(cfg));
            }
        }
    }

    pub fn trigger_cue(&self, app: &AppHandle, cfg: &LuxoraConfig, cue: LuxoraCue) {
        self.send_cue(app, cfg, cue, true);
    }

    pub fn trigger_slide_cue(&self, app: &AppHandle, cfg: &LuxoraConfig, cue: LuxoraCue) {
        self.send_cue(app, cfg, cue, false);
    }

    pub fn reset_live_cue(&self) {
        if let Ok(guard) = self.tx.lock() {
            if let Some(tx) = guard.as_ref() {
                let _ = tx.send(WorkerMsg::ResetLiveCue);
            }
        }
    }

    fn send_cue(&self, app: &AppHandle, cfg: &LuxoraConfig, cue: LuxoraCue, force: bool) {
        if !cfg.enabled || cfg.paused || cfg.host.trim().is_empty() {
            return;
        }
        self.ensure_started(app, cfg.clone());
        if let Ok(guard) = self.tx.lock() {
            if let Some(tx) = guard.as_ref() {
                let _ = tx.send(WorkerMsg::TriggerCue { cue, force });
            }
        }
    }

    pub fn report_timecode(&self, app: &AppHandle, cfg: &LuxoraConfig, report: LuxoraTimecodeReport) {
        if !cfg.enabled || cfg.paused || !cfg.sync_drama_timecode || cfg.host.trim().is_empty() {
            return;
        }
        self.ensure_started(app, cfg.clone());
        if let Ok(mut slot) = self.pending_tc.lock() {
            *slot = Some(report);
        }
        if !self.tc_notified.swap(true, Ordering::AcqRel) {
            if let Ok(guard) = self.tx.lock() {
                if let Some(tx) = guard.as_ref() {
                    let _ = tx.send(WorkerMsg::WakeTimecode);
                }
            }
        }
    }

    pub fn refresh_catalog(&self, app: &AppHandle, cfg: &LuxoraConfig) {
        self.ensure_started(app, cfg.clone());
        if let Ok(guard) = self.tx.lock() {
            if let Some(tx) = guard.as_ref() {
                let _ = tx.send(WorkerMsg::RefreshCatalog);
            }
        }
    }

    pub fn pair_pin(&self, app: &AppHandle, cfg: &LuxoraConfig, pin: String) -> Result<String, String> {
        self.ensure_started(app, cfg.clone());
        let (reply_tx, reply_rx) = mpsc::channel();
        {
            let guard = self.tx.lock().map_err(|_| "Luxora worker lock error".to_string())?;
            let tx = guard.as_ref().ok_or_else(|| "Luxora worker belum siap".to_string())?;
            tx.send(WorkerMsg::PairPin { pin, reply: reply_tx })
                .map_err(|_| "Gagal mengirim perintah pairing".to_string())?;
        }
        reply_rx
            .recv_timeout(Duration::from_secs(3))
            .map_err(|_| "Timeout pairing ke Luxora".to_string())?
    }
}
