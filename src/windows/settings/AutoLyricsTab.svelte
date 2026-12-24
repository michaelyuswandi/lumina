<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "../../components/ui/Icon.svelte";
  import {
    autoLyricsApi,
    listAutoLyricsAudioInputs,
    startAutoLyricsCapture,
    stopAutoLyricsCapture,
    subscribeAutoLyricsRuntime,
    updateLiveCaptureConfig,
    type AutoLyricsConfig,
    type AutoLyricsRuntimeState,
    type AutoLyricsStatus,
    type DownloadProgress,
  } from "../../lib/autoLyricsApi";
  import AutoLyricsAudioSection from "./AutoLyricsAudioSection.svelte";
  import AutoLyricsBehaviorSection from "./AutoLyricsBehaviorSection.svelte";
  import AutoLyricsEngineSection from "./AutoLyricsEngineSection.svelte";
  import AutoLyricsModelsSection from "./AutoLyricsModelsSection.svelte";

  let status = $state<AutoLyricsStatus | null>(null);
  let progress = $state<DownloadProgress | null>(null);
  let runtime = $state<AutoLyricsRuntimeState | null>(null);
  let devices = $state<Array<{ deviceId: string; label: string }>>([]);
  let busyAction = $state<string | null>(null);
  let errMsg = $state<string | null>(null);
  let infoMsg = $state<string | null>(null);

  async function refresh() {
    try {
      status = await autoLyricsApi.getStatus();
      progress = status.activeDownload;
      errMsg = null;
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  async function refreshDevices() {
    devices = await listAutoLyricsAudioInputs();
  }

  onMount(() => {
    void refresh();
    void refreshDevices();
    const unsubRt = subscribeAutoLyricsRuntime((rt) => (runtime = rt));
    let unlistenProg: (() => void) | undefined;
    void autoLyricsApi.onDownloadProgress((p) => {
      progress = p;
      if (p === null) void refresh();
    }).then((fn) => (unlistenProg = fn));

    return () => {
      unsubRt();
      unlistenProg?.();
    };
  });

  onDestroy(() => {
    if (runtime?.testing) stopAutoLyricsCapture(false);
  });

  async function savePatch(patch: Partial<AutoLyricsConfig>) {
    if (!status) return;
    const nextCfg: AutoLyricsConfig = { ...status.config, ...patch };
    errMsg = null;
    try {
      status = await autoLyricsApi.updateConfig(nextCfg);
      updateLiveCaptureConfig(status.config);
      if (patch.mode === "off" && runtime?.listening) stopAutoLyricsCapture(true);
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  async function handleDownloadEngine() {
    busyAction = "engine";
    errMsg = null;
    infoMsg = null;
    try {
      status = await autoLyricsApi.downloadEngine();
      infoMsg = "Engine whisper.cpp lokal berhasil dipasang.";
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handlePickCustomEngine() {
    try {
      const picked = await open({ multiple: false, title: "Pilih Binary whisper-server atau whisper-cli" });
      if (typeof picked === "string" && picked.trim()) {
        await savePatch({ customEnginePath: picked.trim() });
        infoMsg = "Binary engine manual berhasil dipilih.";
      }
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  async function handleDeleteEngine() {
    busyAction = "engine-del";
    errMsg = null;
    try {
      stopAutoLyricsCapture(true);
      status = await autoLyricsApi.deleteEngine();
      if (status.config.customEnginePath) {
        status = await autoLyricsApi.updateConfig({ ...status.config, customEnginePath: "" });
      }
      infoMsg = "Engine lokal dihapus.";
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handleDownloadModel(modelId: string) {
    busyAction = `model:${modelId}`;
    errMsg = null;
    infoMsg = null;
    try {
      status = await autoLyricsApi.downloadModel(modelId);
      if (!status.activeModelInstalled) {
        status = await autoLyricsApi.updateConfig({ ...status.config, modelId });
      }
      infoMsg = "Model Whisper berhasil diunduh dan siap dipakai offline.";
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handleDeleteModel(modelId: string) {
    busyAction = `del:${modelId}`;
    errMsg = null;
    try {
      if (status?.config.modelId === modelId) stopAutoLyricsCapture(true);
      status = await autoLyricsApi.deleteModel(modelId);
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function toggleTestMic() {
    if (!status) return;
    errMsg = null;
    if (runtime?.testing) {
      stopAutoLyricsCapture(false);
      return;
    }
    const ok = await startAutoLyricsCapture(status.config, { testMode: true });
    if (ok) void refreshDevices();
  }

  let readyToRun = $derived(Boolean(status?.engineInstalled && status?.activeModelInstalled));
  let gatePct = $derived(Math.min(100, Math.round(((status?.config.gateThreshold ?? 0.035) * 3.2) * 100)));
  let vuPct = $derived(Math.min(100, Math.round((runtime?.vuLevel ?? 0) * 100)));
</script>

<div class="stg-pane al-pane">
  <div class="stg-header">
    <div class="hdr-row">
      <h3>Auto Lyrics (Whisper Lokal)</h3>
      <span class="beta-pill">BETA</span>
    </div>
    <p class="hdr-desc">
      Fitur eksperimental 100% offline (Bahasa Indonesia). Ambil jalur vokal Worship Leader terpisah (Pre-Fader / Direct Out) dari mixer agar tidak terganggu suara drum/band, lalu mulai uji coba dari mode <strong>Co-Pilot</strong>.
    </p>
  </div>

  {#if errMsg || status?.lastError || runtime?.error}
    <div class="al-banner err">
      <Icon name="alert-triangle" size={14} />
      <span>{errMsg ?? runtime?.error ?? status?.lastError}</span>
    </div>
  {/if}

  {#if infoMsg}
    <div class="al-banner ok">
      <Icon name="check" size={14} />
      <span>{infoMsg}</span>
    </div>
  {/if}

  {#if status}
    <AutoLyricsEngineSection
      {status}
      {busyAction}
      {progress}
      onSavePatch={(p) => void savePatch(p)}
      onDownloadEngine={() => void handleDownloadEngine()}
      onPickCustomEngine={() => void handlePickCustomEngine()}
      onDeleteEngine={() => void handleDeleteEngine()}
      onRefresh={() => void refresh()}
    />
    <AutoLyricsModelsSection
      {status}
      {busyAction}
      {progress}
      onSavePatch={(p) => void savePatch(p)}
      onDownloadModel={(id) => void handleDownloadModel(id)}
      onDeleteModel={(id) => void handleDeleteModel(id)}
      onCancelDownload={() => void autoLyricsApi.cancelDownload()}
    />
    <AutoLyricsAudioSection
      {status}
      {runtime}
      {devices}
      {readyToRun}
      {gatePct}
      {vuPct}
      onSavePatch={(p) => void savePatch(p)}
      onRefreshDevices={() => void refreshDevices()}
      onToggleTestMic={() => void toggleTestMic()}
    />
    <AutoLyricsBehaviorSection
      {status}
      onSavePatch={(p) => void savePatch(p)}
    />
  {/if}
</div>

<style>
  .hdr-row { display: flex; align-items: center; gap: 8px; }
  .hdr-desc { margin: 6px 0 0; font-size: 12px; color: var(--text-secondary); line-height: 1.45; }
  .beta-pill {
    font-family: var(--font-mono); font-size: 9.5px; font-weight: 700; letter-spacing: 0.08em;
    padding: 2px 6px; border-radius: 4px;
    background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg);
  }
  .al-banner {
    display: flex; align-items: center; gap: 8px; padding: 9px 12px; border-radius: 7px;
    font-size: 12px; margin-bottom: 12px; line-height: 1.4;
  }
  .al-banner.err { background: rgba(239, 68, 68, 0.12); border: 1px solid rgba(239, 68, 68, 0.35); color: #fca5a5; }
  .al-banner.ok { background: rgba(16, 185, 129, 0.12); border: 1px solid rgba(16, 185, 129, 0.35); color: #6ee7b7; }
  .al-pane :global(.stg-title) { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .al-pane :global(.pill) {
    font-family: var(--font-mono); font-size: 9px; font-weight: 700; letter-spacing: 0.04em;
    padding: 1px 6px; border-radius: 4px; background: var(--bg-well); border: 1px solid var(--border-strong); color: var(--text-muted);
  }
  .al-pane :global(.pill.on) { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .al-pane :global(.pill.rec) { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .al-pane :global(.hw-hint) { color: var(--text-muted); font-family: var(--font-mono); font-size: 10.5px; }
  .al-pane :global(.mono) { font-family: var(--font-mono); }
  .al-pane :global(.al-select) {
    height: 28px; padding: 0 8px; border-radius: 6px;
    border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-primary); font-size: 11.5px;
  }
  .al-pane :global(.al-select.wide) { max-width: 220px; }
  .al-pane :global(.btn.danger) { color: #fca5a5; border-color: rgba(239, 68, 68, 0.4); }
  .al-pane :global(.btn.danger:hover) { background: rgba(239, 68, 68, 0.15); }
  .al-pane :global(.dl-box) {
    padding: 10px 12px; margin-bottom: 8px; border-radius: 7px;
    background: var(--bg-elevated); border: 1px solid var(--badge-blue-border);
    display: flex; flex-direction: column; gap: 7px;
  }
  .al-pane :global(.dl-top) { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11.5px; }
  .al-pane :global(.dl-right) { display: flex; align-items: center; gap: 8px; }
  .al-pane :global(.dl-bar) { height: 6px; border-radius: 99px; background: var(--bg-well); overflow: hidden; }
  .al-pane :global(.dl-fill) { height: 100%; background: #3b82f6; transition: width 180ms ease; }
  .al-pane :global(.test-box) { padding: 10px 12px; display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--border-hairline); }
  .al-pane :global(.test-top) { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .al-pane :global(.vu-wrap) { flex: 1; display: flex; align-items: center; gap: 10px; min-width: 0; }
  .al-pane :global(.vu-track) { position: relative; flex: 1; height: 8px; border-radius: 99px; background: var(--bg-well); border: 1px solid var(--border-hairline); overflow: hidden; }
  .al-pane :global(.vu-fill) { height: 100%; background: #3b82f6; transition: width 60ms linear; }
  .al-pane :global(.vu-fill.hot) { background: #10b981; }
  .al-pane :global(.vu-gate) { position: absolute; top: 0; bottom: 0; width: 2px; background: #ef4444; }
  .al-pane :global(.vu-lbl) { font-size: 10px; color: var(--text-muted); width: 105px; text-align: right; flex-shrink: 0; }
  .al-pane :global(.test-hint) { font-size: 11px; color: var(--text-muted); }
  .al-pane :global(.test-out) {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 8px 10px; border-radius: 6px; background: var(--bg-well); border: 1px solid var(--border-hairline);
    font-size: 12px; color: var(--text-primary);
  }
  .al-pane :global(.test-txt) { font-style: italic; overflow: hidden; text-overflow: ellipsis; }
</style>
