<script lang="ts">
  import { onMount, tick } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import {
    aiAgentApi, type AgentChatMessage, type AgentStepLog, type AgentTaskItem,
  } from "../../lib/aiAgentApi";
  import { aiConfigApi, EMPTY_AI_CONFIG, type AiProviderConfig } from "../../lib/aiConfig";
  import AgentMarkdown from "./AgentMarkdown.svelte";
  import AgentStepList from "./AgentStepList.svelte";

  interface Props {
    open?: boolean;
    onClose: () => void;
    onOpenSettings: () => void;
  }

  let { open = true, onClose, onOpenSettings }: Props = $props();

  let cfg = $state<AiProviderConfig>({ ...EMPTY_AI_CONFIG });
  let allowLive = $state(false);
  let running = $state(false);
  let undoing = $state(false);
  let inputText = $state("");
  let tasks = $state<AgentTaskItem[]>([]);
  let liveSteps = $state<AgentStepLog[]>([]);
  let liveThoughts = $state<string[]>([]);
  let liveDraft = $state("");
  let messages = $state<AgentChatMessage[]>([]);
  let approval = $state<{ stepId: string; tool: string; summary: string; detail?: string } | null>(null);
  let activeRunId = $state("");
  let scrollEl = $state<HTMLDivElement | null>(null);

  const STARTERS = [
    "Cek jadwal ibadah saat ini dan rapikan background video yang belum ada",
    "Buatkan 4 slide pengumuman Warta Jemaat minggu ini lalu masukkan ke schedule",
    "Tambahkan Yohanes 3:16-18 ke schedule dan buatkan lower-third Pdt. Budi",
  ];

  async function scrollToBottom() {
    await tick();
    if (scrollEl) scrollEl.scrollTop = scrollEl.scrollHeight;
  }

  onMount(() => {
    void aiConfigApi.getConfig().then((loaded) => {
      cfg = loaded;
      allowLive = loaded.allowLiveControl;
    }).catch(() => {});

    const onCfgUpdate = (e: Event) => {
      const next = (e as CustomEvent<AiProviderConfig>).detail;
      if (next) { cfg = next; allowLive = next.allowLiveControl; }
    };
    window.addEventListener("lumina:ai-config-updated", onCfgUpdate);

    let unlisten: (() => void) | undefined;
    void aiAgentApi.onEvent((ev) => {
      if (ev.runId !== activeRunId) return;
      if (ev.kind === "plan" && ev.tasks) tasks = ev.tasks;
      else if (ev.kind === "token" && ev.delta) { liveDraft += ev.delta; void scrollToBottom(); }
      else if (ev.kind === "thought" && ev.text) { liveDraft = ""; liveThoughts = [...liveThoughts, ev.text]; void scrollToBottom(); }
      else if (ev.kind === "step_start" && ev.step) { liveDraft = ""; liveSteps = [...liveSteps, ev.step]; void scrollToBottom(); }
      else if (ev.kind === "step_done" && ev.step) {
        const doneStep = ev.step;
        liveSteps = liveSteps.map((s) => (s.stepId === doneStep.stepId ? doneStep : s));
        if (approval?.stepId === doneStep.stepId) approval = null;
      } else if (ev.kind === "approval_request" && ev.stepId) {
        approval = { stepId: ev.stepId, tool: ev.tool ?? "", summary: ev.summary ?? "", detail: ev.detail };
        void scrollToBottom();
      } else if (ev.kind === "done") approval = null;
    }).then((fn) => (unlisten = fn));

    return () => {
      window.removeEventListener("lumina:ai-config-updated", onCfgUpdate);
      unlisten?.();
    };
  });

  async function toggleLiveSafety() {
    allowLive = !allowLive;
    try { cfg = await aiConfigApi.saveConfig({ ...cfg, allowLiveControl: allowLive }); } catch {}
  }

  async function handleUndo(msgIndex: number, runId?: string) {
    if (running || undoing) return;
    undoing = true;
    try {
      await aiAgentApi.undo(runId);
      messages = messages.map((m, idx) => (idx === msgIndex ? { ...m, canUndo: false, undone: true } : { ...m, canUndo: false }));
    } catch (e) {
      const err = e instanceof Error ? e.message : String(e);
      messages = [...messages, { role: "assistant", content: `Gagal Undo: ${err}` }];
    } finally {
      undoing = false;
      void scrollToBottom();
    }
  }

  function serializeHistory(list: AgentChatMessage[]) {
    return list.map((m) => ({
      role: m.role,
      content: m.role === "assistant" && m.contextNote ? `${m.content}\n\n${m.contextNote}` : m.content,
    }));
  }

  async function sendPrompt(overrideText?: string) {
    const text = (overrideText ?? inputText).trim();
    if (!text || running) return;
    if (!cfg.baseUrl.trim() || !cfg.model.trim()) { onOpenSettings(); return; }
    inputText = "";
    const nextHistory: AgentChatMessage[] = [...messages.map((m) => ({ ...m, canUndo: false })), { role: "user", content: text }];
    messages = nextHistory;
    tasks = []; liveSteps = []; liveThoughts = []; liveDraft = ""; approval = null;
    const runId = `run-${Date.now()}`;
    activeRunId = runId;
    running = true;
    void scrollToBottom();

    try {
      const res = await aiAgentApi.run({ runId, messages: serializeHistory(nextHistory), allowLiveControl: allowLive });
      if (res.tasks.length > 0) tasks = res.tasks;
      const th = res.thoughts && res.thoughts.length > 0 ? res.thoughts : liveThoughts;
      messages = [...messages, {
        role: "assistant", content: res.reply, runId, steps: res.steps, thoughts: th,
        contextNote: res.contextNote, canUndo: Boolean(res.canUndo),
      }];
    } catch (e) {
      const err = e instanceof Error ? e.message : String(e);
      messages = [...messages, { role: "assistant", content: `Error: ${err}`, steps: liveSteps, thoughts: liveThoughts }];
    } finally {
      running = false; approval = null; liveSteps = []; liveThoughts = []; liveDraft = "";
      void scrollToBottom();
    }
  }

  let configured = $derived(Boolean(cfg.baseUrl.trim() && cfg.model.trim()));
</script>

<aside class="agent-drawer" class:hidden={!open} aria-label="AI Agent Panel" aria-hidden={!open}>
  <header class="ag-head">
    <div class="ag-title-row">
      <Icon name="sparkles" size={13} />
      <span class="ag-title">AI Agent</span>
      <button type="button" class="model-chip" class:ok={configured} title={configured ? `Model aktif: ${cfg.model} (klik untuk ubah di Settings)` : "Klik untuk atur Endpoint, API Key & Model di Settings"} onclick={onOpenSettings}>
        <span class="mdot"></span>
        <span>{cfg.model || "Setup AI"}</span>
      </button>
    </div>
    <div class="ag-actions">
      <button type="button" class="btn btn-compact" class:live-on={allowLive} title={allowLive ? "Live Control aktif (aksi sensitif tetap minta Approve)" : "Mode Prep (aman, tidak bisa ubah Live Output)"} onclick={() => void toggleLiveSafety()}>{allowLive ? "Live" : "Prep"}</button>
      <button type="button" class="btn-icon" title="Pengaturan AI di Settings" onclick={onOpenSettings}><Icon name="settings" size={12} /></button>
      <button type="button" class="btn-icon" title="Clear Chat" disabled={running} onclick={() => { messages = []; tasks = []; }}><Icon name="trash" size={12} /></button>
      <button type="button" class="btn-icon" title="Tutup Panel AI" onclick={onClose}><Icon name="x" size={12} /></button>
    </div>
  </header>

  {#if tasks.length > 0}
    <div class="task-box">
      <div class="task-hdr tabular">
        <span>Tasks</span>
        <span>{tasks.filter((t) => t.status === "done").length}/{tasks.length}</span>
      </div>
      <div class="task-list">
        {#each tasks as t (t.id)}
          <div class="task-row" class:done={t.status === "done"} class:active={t.status === "in_progress"} class:fail={t.status === "failed"}>
            <span class="t-ico">{t.status === "done" ? "✓" : t.status === "in_progress" ? "◉" : t.status === "failed" ? "✕" : "○"}</span>
            <span class="t-lbl">{t.title}</span>
          </div>
        {/each}
      </div>
    </div>
  {/if}

  <div class="ag-body scroll-area" bind:this={scrollEl}>
    {#if messages.length === 0}
      <div class="empty-ag">
        {#if !configured}
          <div class="setup-box">
            <span>Endpoint &amp; Model AI belum diatur.</span>
            <button type="button" class="btn btn-compact setup-btn" onclick={onOpenSettings}>Buka Settings → AI &amp; MCP</button>
          </div>
        {/if}
        <p class="empty-hint">Beri perintah ke Agent untuk menyusun jadwal, membuat lagu/slide, mencocokkan background, atau menyiapkan props secara bertahap.</p>
        <div class="starters">
          {#each STARTERS as s (s)}
            <button type="button" class="starter-btn" disabled={!configured || running} onclick={() => void sendPrompt(s)}>{s}</button>
          {/each}
        </div>
      </div>
    {:else}
      {#each messages as m, i (i)}
        <div class="msg {m.role}">
          <div class="msg-head">
            <span class="msg-role">{m.role === "user" ? "Anda" : "Agent"}</span>
            {#if m.canUndo && !running}
              <button type="button" class="undo-btn" disabled={undoing} title="Batalkan semua perubahan prep dari run ini" onclick={() => void handleUndo(i, m.runId)}>{undoing ? "Undoing…" : "↺ Undo"}</button>
            {:else if m.undone}
              <span class="undone-tag">Di-undo</span>
            {/if}
          </div>
          <AgentStepList steps={m.steps} thoughts={m.thoughts} />
          {#if m.role === "assistant"}
            <AgentMarkdown text={m.content} />
          {:else}
            <div class="msg-text">{m.content}</div>
          {/if}
        </div>
      {/each}

      {#if running}
        <div class="msg assistant">
          <div class="msg-role">Agent • Bekerja…</div>
          <AgentStepList steps={liveSteps} thoughts={liveThoughts} live={true} />
          {#if liveDraft}
            <AgentMarkdown text={liveDraft} streaming={true} />
          {/if}
        </div>
      {/if}
    {/if}
  </div>

  {#if approval}
    <div class="approve-bar">
      <div class="app-info">
        <div class="app-txt">Izinkan aksi sensitif: <strong>{approval.summary}</strong>?</div>
        {#if approval.detail}<div class="app-detail">{approval.detail}</div>{/if}
      </div>
      <div class="app-btns">
        <button type="button" class="btn btn-compact app-ok" onclick={() => void aiAgentApi.approve(true)}>Approve</button>
        <button type="button" class="btn btn-compact app-no" onclick={() => void aiAgentApi.approve(false)}>Tolak</button>
      </div>
    </div>
  {/if}

  <footer class="ag-foot">
    <textarea class="ag-input" rows="2" placeholder={configured ? "Ketik perintah untuk AI Agent… (Enter kirim)" : "Atur Endpoint, API Key & Model dulu di atas…"} bind:value={inputText} onkeydown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); void sendPrompt(); } }}></textarea>
    {#if running}
      <button type="button" class="btn stop-btn" onclick={() => void aiAgentApi.stop()}>Stop</button>
    {:else}
      <button type="button" class="btn send-btn" disabled={!inputText.trim() || !configured} onclick={() => void sendPrompt()}>Run</button>
    {/if}
  </footer>
</aside>

<style>
  .agent-drawer { position: fixed; top: 44px; right: 0; bottom: 24px; width: 392px; max-width: 96vw; z-index: 45; display: flex; flex-direction: column; background: var(--bg-panel); border-left: 1px solid var(--border-strong); box-shadow: -10px 0 30px rgba(0, 0, 0, 0.45); }
  .agent-drawer.hidden { display: none; }
  .ag-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; height: 36px; padding: 0 9px; background: var(--bg-header); border-bottom: 1px solid var(--border-hairline); flex-shrink: 0; }
  .ag-title-row { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .ag-title { font-size: 12px; font-weight: 700; white-space: nowrap; }
  .model-chip { display: inline-flex; align-items: center; gap: 5px; max-width: 150px; height: 21px; padding: 0 7px; border-radius: 4px; border: 1px solid var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); font-family: var(--font-mono); font-size: 10px; cursor: pointer; }
  .model-chip span:last-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .model-chip.ok { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .mdot { width: 5px; height: 5px; border-radius: 50%; background: currentColor; flex-shrink: 0; }
  .ag-actions { display: flex; align-items: center; gap: 3px; flex-shrink: 0; }
  .live-on { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .setup-box { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 8px 10px; border-radius: 6px; border: 1px solid var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); font-size: 11px; }
  .setup-btn { background: var(--bg-panel); border-color: var(--border-strong); color: var(--text-primary); font-weight: 600; flex-shrink: 0; }
  .task-box { padding: 7px 10px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); display: flex; flex-direction: column; gap: 4px; }
  .task-hdr { display: flex; justify-content: space-between; font-size: 10px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-muted); }
  .task-list { display: flex; flex-direction: column; gap: 3px; }
  .task-row { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-secondary); }
  .task-row.active { color: var(--accent-preview); font-weight: 600; }
  .task-row.done { color: var(--text-muted); text-decoration: line-through; }
  .task-row.fail { color: var(--badge-live-fg); }
  .t-ico { width: 12px; text-align: center; font-size: 10px; flex-shrink: 0; }
  .ag-body { flex: 1; padding: 10px; display: flex; flex-direction: column; gap: 8px; }
  .empty-ag { display: flex; flex-direction: column; gap: 8px; padding: 6px 2px; }
  .empty-hint { margin: 0; font-size: 11.5px; line-height: 1.45; color: var(--text-secondary); }
  .starters { display: flex; flex-direction: column; gap: 5px; }
  .starter-btn { padding: 7px 9px; border-radius: 6px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-primary); font-size: 11px; text-align: left; cursor: pointer; line-height: 1.35; }
  .starter-btn:hover:not(:disabled) { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .starter-btn:disabled { opacity: 0.45; cursor: default; }
  .msg { display: flex; flex-direction: column; gap: 4px; padding: 7px 9px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .msg.user { background: var(--bg-row-selected); border-color: var(--badge-blue-border); }
  .msg-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .msg-role { font-size: 9.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); }
  .undo-btn { height: 18px; padding: 0 6px; border-radius: 4px; border: 1px solid var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); font-size: 9.5px; font-weight: 600; cursor: pointer; }
  .undo-btn:hover:not(:disabled) { filter: brightness(1.1); }
  .undone-tag { font-size: 9.5px; font-style: italic; color: var(--text-muted); }
  .msg-text { font-size: 12px; line-height: 1.45; white-space: pre-wrap; color: var(--text-primary); }
  .approve-bar { padding: 8px 10px; background: var(--badge-amber-bg); border-top: 1px solid var(--badge-amber-border); display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .app-info { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .app-txt { font-size: 11px; color: var(--badge-amber-fg); }
  .app-detail { font-family: var(--font-mono); font-size: 9.5px; color: var(--badge-amber-fg); opacity: 0.85; word-break: break-word; }
  .app-btns { display: flex; gap: 4px; flex-shrink: 0; }
  .app-ok { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); font-weight: 600; }
  .app-no { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .ag-foot { display: flex; align-items: flex-end; gap: 6px; padding: 8px 9px; border-top: 1px solid var(--border-hairline); background: var(--bg-header); }
  .ag-input { flex: 1; resize: none; min-height: 44px; max-height: 110px; padding: 6px 8px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-family: inherit; font-size: 12px; outline: none; }
  .send-btn { height: 34px; padding: 0 12px; background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); font-weight: 600; }
  .stop-btn { height: 34px; padding: 0 12px; background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); font-weight: 600; }
</style>
