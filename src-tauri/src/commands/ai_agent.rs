use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

use super::ai::{load_ai_config, normalize_base};
use super::ai_agent_context::{
    agent_system_prompt, build_context_note, build_live_context_block, plan_tool_definition,
    requires_approval, is_mutating_tool, truncate_tool_output, MAX_TOOL_RESULT_CHARS,
};
use super::ai_agent_labels::{
    compact_result_summary_with_state, format_approval_detail_with_state,
    summarize_tool_call_with_state,
};
use super::ai_agent_stream::run_streaming_chat_turn;
use super::broadcast_snapshot;
use crate::mcp::{dispatch_tool_call, openai_tool_definitions};
use crate::state::agent_undo::AgentPrepCheckpoint;
use crate::state::{AppState, ProjectionSnapshot};

const MAX_AGENT_TURNS: usize = 15;

pub struct AiAgentHub {
    running: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    approval_tx: Mutex<Option<mpsc::Sender<bool>>>,
    last_undo: Mutex<Option<(String, AgentPrepCheckpoint)>>,
}

impl Default for AiAgentHub {
    fn default() -> Self { Self::new() }
}

impl AiAgentHub {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)), cancel: Arc::new(AtomicBool::new(false)),
            approval_tx: Mutex::new(None), last_undo: Mutex::new(None),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentChatMessage { pub role: String, pub content: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentTaskItem { pub id: String, pub title: String, pub status: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStepLog {
    pub step_id: String, pub tool: String, pub status: String, pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiAgentRunResult {
    pub reply: String, pub tasks: Vec<AgentTaskItem>, pub steps: Vec<AgentStepLog>,
    pub thoughts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub context_note: Option<String>,
    pub can_undo: bool, pub aborted: bool,
}

fn wait_for_approval(
    app: &AppHandle, hub: &AiAgentHub, run_id: &str, step_id: &str, tool: &str, summary: &str, detail: &str,
) -> bool {
    let (tx, rx) = mpsc::channel();
    if let Ok(mut guard) = hub.approval_tx.lock() { *guard = Some(tx); }
    let _ = app.emit("ai:agent-event", json!({
        "runId": run_id, "kind": "approval_request", "stepId": step_id, "tool": tool, "summary": summary, "detail": detail,
    }));
    let deadline = std::time::Instant::now() + Duration::from_secs(120);
    let decision = loop {
        if hub.cancel.load(Ordering::SeqCst) { break false; }
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(v) => break v,
            Err(mpsc::RecvTimeoutError::Timeout) if std::time::Instant::now() < deadline => continue,
            _ => break false,
        }
    };
    if let Ok(mut guard) = hub.approval_tx.lock() { *guard = None; }
    decision
}

#[tauri::command]
pub fn stop_ai_agent(hub: State<'_, AiAgentHub>) {
    hub.cancel.store(true, Ordering::SeqCst);
    if let Ok(mut guard) = hub.approval_tx.lock() {
        if let Some(tx) = guard.take() { let _ = tx.send(false); }
    }
}

#[tauri::command]
pub fn approve_ai_agent_action(hub: State<'_, AiAgentHub>, approved: bool) {
    if let Ok(mut guard) = hub.approval_tx.lock() {
        if let Some(tx) = guard.take() { let _ = tx.send(approved); }
    }
}

#[tauri::command]
pub fn undo_ai_agent_run(
    app: AppHandle, state: State<'_, AppState>, hub: State<'_, AiAgentHub>, run_id: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    if hub.running.load(Ordering::SeqCst) {
        return Err("Tunggu AI Agent selesai atau klik Stop sebelum Undo.".into());
    }
    let cp = {
        let mut guard = hub.last_undo.lock().map_err(|_| "Agent undo lock poisoned".to_string())?;
        let Some((saved_id, _)) = guard.as_ref() else {
            return Err("Tidak ada perubahan AI Agent yang bisa di-undo.".into());
        };
        if let Some(ref wanted) = run_id {
            if wanted != saved_id { return Err("Checkpoint Undo sudah digantikan oleh run yang lebih baru.".into()); }
        }
        guard.take().map(|(_, c)| c)
    }
    .ok_or_else(|| "Tidak ada perubahan AI Agent yang bisa di-undo.".to_string())?;
    let snap = state.restore_agent_checkpoint(cp)?;
    broadcast_snapshot(&app, &snap);
    Ok(snap)
}

fn store_undo_if_mutated(hub: &AiAgentHub, run_id: &str, mutated: bool, checkpoint: Option<AgentPrepCheckpoint>) -> bool {
    if !mutated { return false; }
    if let Some(cp) = checkpoint {
        if let Ok(mut guard) = hub.last_undo.lock() {
            *guard = Some((run_id.to_string(), cp));
            return true;
        }
    }
    false
}

fn finish_run(
    app: &AppHandle, hub: &AiAgentHub, run_id: &str, reply: String, aborted: bool,
    tasks: Vec<AgentTaskItem>, steps: Vec<AgentStepLog>, thoughts: Vec<String>,
    hints: &[String], mutated: bool, checkpoint: Option<AgentPrepCheckpoint>,
) -> AiAgentRunResult {
    let can_undo = store_undo_if_mutated(hub, run_id, mutated, checkpoint);
    let _ = app.emit("ai:agent-event", json!({ "runId": run_id, "kind": "done", "aborted": aborted, "reply": reply }));
    AiAgentRunResult { reply, tasks, steps, thoughts, context_note: build_context_note(hints), can_undo, aborted }
}

#[tauri::command]
pub async fn run_ai_agent(
    app: AppHandle, state: State<'_, AppState>, hub: State<'_, AiAgentHub>,
    run_id: String, messages: Vec<AgentChatMessage>, allow_live_control: Option<bool>,
) -> Result<AiAgentRunResult, String> {
    if hub.running.swap(true, Ordering::SeqCst) {
        return Err("AI Agent sedang berjalan. Tunggu selesai atau klik Stop terlebih dahulu.".into());
    }
    hub.cancel.store(false, Ordering::SeqCst);
    let cfg = load_ai_config(&state);
    let allow_live = allow_live_control.unwrap_or(cfg.allow_live_control);
    let context_block = build_live_context_block(&state);
    let checkpoint = state.capture_agent_checkpoint().ok();
    let app_c = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        struct RunGuard(Arc<AtomicBool>);
        impl Drop for RunGuard { fn drop(&mut self) { self.0.store(false, Ordering::SeqCst); } }
        let agent_hub = app_c.state::<AiAgentHub>();
        let _guard = RunGuard(Arc::clone(&agent_hub.running));

        let base = normalize_base(&cfg.base_url)?;
        let url = if base.ends_with("/chat/completions") { base } else { format!("{base}/chat/completions") };
        let model = cfg.model.trim().to_string();
        if model.is_empty() {
            return Err("Model AI belum dipilih. Buka Pengaturan AI untuk cek & pilih model aktif.".into());
        }

        let mut tools = vec![plan_tool_definition()];
        tools.extend(openai_tool_definitions(allow_live));

        let mut convo: Vec<Value> = vec![json!({ "role": "system", "content": agent_system_prompt(allow_live, &context_block) })];
        for m in messages.into_iter().rev().take(16).collect::<Vec<_>>().into_iter().rev() {
            convo.push(json!({ "role": m.role, "content": m.content }));
        }

        let (mut tasks, mut steps, mut thoughts, mut hints) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut step_seq, mut mutated) = (0usize, false);

        for _turn in 0..MAX_AGENT_TURNS {
            if agent_hub.cancel.load(Ordering::SeqCst) {
                return Ok(finish_run(&app_c, &agent_hub, &run_id, "Dibatalkan oleh operator.".into(), true, tasks, steps, thoughts, &hints, mutated, checkpoint));
            }
            let payload = json!({ "model": model, "messages": convo, "tools": tools, "tool_choice": "auto", "temperature": 0.2 });
            let streamed = run_streaming_chat_turn(&url, &cfg.api_key, &payload, &agent_hub.cancel, |delta| {
                let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "token", "delta": delta }));
            })?;
            if agent_hub.cancel.load(Ordering::SeqCst) {
                return Ok(finish_run(&app_c, &agent_hub, &run_id, "Dibatalkan oleh operator.".into(), true, tasks, steps, thoughts, &hints, mutated, checkpoint));
            }
            if streamed.tool_calls.is_empty() {
                let reply = if streamed.content.trim().is_empty() { "Selesai.".to_string() } else { streamed.content.trim().to_string() };
                return Ok(finish_run(&app_c, &agent_hub, &run_id, reply, false, tasks, steps, thoughts, &hints, mutated, checkpoint));
            }

            let note = streamed.content.trim();
            if !note.is_empty() {
                thoughts.push(note.to_string());
                let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "thought", "text": note }));
            }
            convo.push(json!({ "role": "assistant", "content": if note.is_empty() { Value::Null } else { json!(note) }, "tool_calls": streamed.tool_calls }));

            for tc in streamed.tool_calls {
                if agent_hub.cancel.load(Ordering::SeqCst) { break; }
                let call_id = tc.get("id").and_then(Value::as_str).unwrap_or("call_0");
                let fname = tc["function"]["name"].as_str().unwrap_or("");
                let raw_args = tc["function"]["arguments"].as_str().unwrap_or("{}");
                let args: Value = match serde_json::from_str(raw_args) {
                    Ok(v) => v,
                    Err(parse_err) => {
                        step_seq += 1;
                        let log = AgentStepLog {
                            step_id: format!("step-{step_seq}"), tool: fname.into(), status: "failed".into(),
                            summary: format!("{fname} (argumen JSON invalid)"), detail: Some(format!("Parse error: {parse_err}")),
                        };
                        steps.push(log.clone());
                        let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "step_done", "step": log }));
                        convo.push(json!({ "role": "tool", "tool_call_id": call_id, "content": json!({ "error": format!("Invalid JSON arguments for {fname}: {parse_err}. Fix JSON syntax and retry.") }).to_string() }));
                        continue;
                    }
                };
                if fname == "set_task_plan" {
                    if let Ok(next_tasks) = serde_json::from_value::<Vec<AgentTaskItem>>(args.get("tasks").cloned().unwrap_or_else(|| json!([]))) {
                        tasks = next_tasks;
                        let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "plan", "tasks": tasks }));
                    }
                    convo.push(json!({ "role": "tool", "tool_call_id": call_id, "content": "{\"ok\":true}" }));
                    continue;
                }

                step_seq += 1;
                let step_id = format!("step-{step_seq}");
                let state_ref = app_c.state::<AppState>();
                let (summary, arg_detail) = summarize_tool_call_with_state(&state_ref, fname, &args);
                if requires_approval(fname, &args) {
                    let app_detail = format_approval_detail_with_state(&state_ref, fname, &args);
                    if !wait_for_approval(&app_c, &agent_hub, &run_id, &step_id, fname, &summary, &app_detail) {
                        let log = AgentStepLog { step_id, tool: fname.into(), status: "denied".into(), summary: format!("{summary} (Ditolak)"), detail: Some(app_detail) };
                        steps.push(log.clone());
                        let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "step_done", "step": log }));
                        convo.push(json!({ "role": "tool", "tool_call_id": call_id, "content": "{\"error\":\"Operator denied this sensitive action.\"}" }));
                        continue;
                    }
                }

                let start_log = AgentStepLog { step_id: step_id.clone(), tool: fname.into(), status: "running".into(), summary: summary.clone(), detail: Some(arg_detail.clone()) };
                let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "step_start", "step": start_log }));

                let (status, content_str, done_detail) = match dispatch_tool_call(&app_c, fname, &args, allow_live) {
                    Ok(v) => {
                        if is_mutating_tool(fname) { mutated = true; }
                        let hint = compact_result_summary_with_state(&state_ref, fname, &v);
                        if let Some(ref h) = hint { hints.push(h.clone()); }
                        let safe_json = truncate_tool_output(serde_json::to_string(&v).unwrap_or_else(|_| "{}".into()), MAX_TOOL_RESULT_CHARS);
                        let det = hint.map(|h| format!("Args: {arg_detail}\nHasil: {h}")).unwrap_or_else(|| format!("Args: {arg_detail}"));
                        ("done".to_string(), safe_json, Some(det))
                    }
                    Err(e) => ("failed".to_string(), json!({ "error": e }).to_string(), Some(format!("Args: {arg_detail}\nError: {e}"))),
                };
                let done_log = AgentStepLog { step_id, tool: fname.into(), status, summary, detail: done_detail };
                steps.push(done_log.clone());
                let _ = app_c.emit("ai:agent-event", json!({ "runId": run_id, "kind": "step_done", "step": done_log }));
                convo.push(json!({ "role": "tool", "tool_call_id": call_id, "content": content_str }));
            }
        }

        let reply = format!("Batas langkah agent ({MAX_AGENT_TURNS} iterasi) tercapai. Periksa hasil di panel.");
        Ok(finish_run(&app_c, &agent_hub, &run_id, reply, false, tasks, steps, thoughts, &hints, mutated, checkpoint))
    })
    .await
    .map_err(|e| format!("Task AI Agent gagal: {e}"))?
}
