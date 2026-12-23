<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import {
    autoLyricsApi,
    startAutoLyricsCapture,
    stopAutoLyricsCapture,
    subscribeAutoLyricsRuntime,
    type AutoLyricsMode,
    type AutoLyricsRuntimeState,
    type AutoLyricsStatus,
  } from "../../lib/autoLyricsApi";

  interface Props {
    anchorLeft?: number;
    onOpenSettings: () => void;
    onClose: () => void;
  }

  let { anchorLeft = 320, onOpenSettings, onClose }: Props = $props();

  let status = $state<AutoLyricsStatus | null>(null);
  let runtime = $state<AutoLyricsRuntimeState | null>(null);
  let busy = $state(false);
  let errMsg = $state<string | null>(null);

  async function refresh() {
    try {
      status = await autoLyricsApi.getStatus();
      errMsg = null;
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  onMount(() => {
    void refresh();
    return subscribeAutoLyricsRuntime((rt) => (runtime = rt));
  });

  async function setMode(mode: AutoLyricsMode) {
    if (!status) return;
    busy = true;
    errMsg = null;
    try {
      const nextCfg = { ...status.config, mode, enabled: mode !== "off" };
      status = await autoLyricsApi.updateConfig(nextCfg);
      if (mode === "off") {
        stopAutoLyricsCapture(true);
      } else {
        const ok = await startAutoLyricsCapture(status.config, { testMode: false });
        if (!ok && runtime?.error) errMsg = runtime.error;
      }
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  let ready = $derived(Boolean(status?.engineInstalled && status?.activeModelInstalled));
  let activeMode = $derived<AutoLyricsMode>(runtime?.listening ? runtime.mode : "off");
  let vuPct = $derived(Math.min(100, Math.round((runtime?.vuLevel ?? 0) * 100)));
</script>

<div class="pop-backdrop" role="presentation" onclick={onClose}>
  <div
    class="pop-card"
    style:left="{Math.max(12, Math.min(anchorLeft, window.innerWidth - 320))}px"
    role="dialog"
    aria-label="Auto Lyrics BETA"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  >
    <div class="pop-head">
      <div class="pop-title">
        <Icon name="mic" size={13} />
        <span>Auto Lyrics</span>
        <span class="beta-tag">BETA</span>
      </div>
      <button class="btn btn-compact" onclick={() => { onClose(); onOpenSettings(); }}>
        <Icon name="settings" size={11} /> Setup
      </button>
    </div>

    {#if !ready}
      <div class="setup-note">
        Engine atau model Whisper lokal belum dipasang. Unduh terlebih dahulu di <strong>Settings → Auto Lyrics (BETA)</strong>.
      </div>
      <button class="btn btn-primary full-btn" onclick={() => { onClose(); onOpenSettings(); }}>
        <Icon name="download" size={12} /> Buka Download &amp; Pengaturan
      </button>
    {:else}
      <div class="mode-seg" role="group" aria-label="Auto Lyrics Mode">
        <button class="m-btn" class:active={activeMode === "off"} disabled={busy} onclick={() => void setMode("off")}>Off</button>
        <button class="m-btn" class:active={activeMode === "copilot"} disabled={busy} onclick={() => void setMode("copilot")}>Co-Pilot</button>
        <button class="m-btn auto" class:active={activeMode === "auto"} disabled={busy} onclick={() => void setMode("auto")}>Auto</button>
      </div>

      <div class="mode-desc">
        {#if activeMode === "off"}
          Engine nonaktif (0% CPU &amp; RAM).
        {:else if activeMode === "copilot"}
          Menyorot prediksi slide berikutnya di layar operator tanpa pindah otomatis.
        {:else}
          Otomatis memindahkan slide Live mengikuti suara WL (manual override selalu aktif).
        {/if}
      </div>

      {#if runtime?.listening}
        <div class="live-box">
          <div class="vu-row">
            <div class="vu-track">
              <div class="vu-fill" class:hot={runtime.voiceActive} style:width="{vuPct}%"></div>
            </div>
            <span class="vu-txt mono">{runtime.voiceActive ? "VOKAL" : "DIAM"}</span>
          </div>
          <div class="hear-txt">
            {runtime.lastTranscript ? `"${runtime.lastTranscript}"` : "Mendengarkan vokal WL..."}
          </div>
          {#if runtime.prediction?.predictedSlideIndex !== null && runtime.prediction?.predictedSlideIndex !== undefined}
            <div class="pred-row">
              <span class="pred-pill">
                Prediksi Slide #{runtime.prediction.predictedSlideIndex + 1} • {Math.round(runtime.prediction.confidence * 100)}%
              </span>
              <span class="mono lat">{runtime.lastLatencyMs} ms</span>
            </div>
          {/if}
        </div>
      {/if}
    {/if}

    {#if errMsg || runtime?.error}
      <div class="err-box">{errMsg ?? runtime?.error}</div>
    {/if}
  </div>
</div>

<style>
  .pop-backdrop { position: fixed; inset: 0; z-index: 55; }
  .pop-card {
    position: fixed; top: 42px; width: 304px; padding: 12px;
    background: var(--bg-modal); border: 1px solid var(--border-strong); border-radius: 9px;
    box-shadow: var(--shadow-modal); display: flex; flex-direction: column; gap: 10px;
  }
  .pop-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .pop-title { display: flex; align-items: center; gap: 6px; font-size: 12.5px; font-weight: 700; color: var(--text-primary); }
  .beta-tag {
    font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; letter-spacing: 0.06em;
    padding: 1px 5px; border-radius: 4px;
    background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg);
  }
  .setup-note { font-size: 11.5px; color: var(--text-secondary); line-height: 1.45; }
  .full-btn { width: 100%; justify-content: center; }
  .mode-seg { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; background: var(--bg-well); padding: 3px; border-radius: 7px; border: 1px solid var(--border-hairline); }
  .m-btn {
    height: 28px; border: 1px solid transparent; border-radius: 5px; background: transparent;
    color: var(--text-secondary); font-size: 11.5px; font-weight: 600; cursor: pointer;
  }
  .m-btn:hover { color: var(--text-primary); }
  .m-btn.active { background: var(--bg-control-hover); border-color: var(--border-strong); color: var(--text-primary); }
  .m-btn.auto.active { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .mode-desc { font-size: 11px; color: var(--text-muted); line-height: 1.4; }
  .live-box { display: flex; flex-direction: column; gap: 6px; padding: 8px 9px; border-radius: 6px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .vu-row { display: flex; align-items: center; gap: 8px; }
  .vu-track { flex: 1; height: 6px; border-radius: 99px; background: var(--bg-panel); overflow: hidden; }
  .vu-fill { height: 100%; background: #3b82f6; transition: width 60ms linear; }
  .vu-fill.hot { background: #10b981; }
  .vu-txt { font-size: 9.5px; color: var(--text-muted); width: 38px; text-align: right; }
  .hear-txt { font-size: 11.5px; color: var(--text-primary); font-style: italic; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pred-row { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .pred-pill { font-family: var(--font-mono); font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: rgba(16, 185, 129, 0.16); border: 1px solid rgba(16, 185, 129, 0.45); color: #6ee7b7; }
  .lat { font-size: 10px; color: var(--text-muted); }
  .mono { font-family: var(--font-mono); }
  .err-box { font-size: 11px; color: #fca5a5; background: rgba(239, 68, 68, 0.12); border: 1px solid rgba(239, 68, 68, 0.35); padding: 6px 8px; border-radius: 6px; }
</style>
