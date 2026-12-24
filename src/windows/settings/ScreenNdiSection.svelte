<script lang="ts">
  import { api, isTauriRuntime } from "../../lib/ipc";
  import type { NdiStatus, OutputScreen } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    onUpdate: (patch: Partial<OutputScreen>) => void;
  }

  let { screen, onUpdate }: Props = $props();
  let ndiStatus = $state<NdiStatus | null>(null);

  $effect(() => {
    void screen.enabled;
    void screen.ndiStreamName;
    void screen.ndiFps;
    if (isTauriRuntime) {
      const t = setTimeout(() => {
        void api.getNdiStatus().then((st) => (ndiStatus = st)).catch(() => {});
      }, 150);
      return () => clearTimeout(t);
    }
  });
</script>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">NDI Stream Name</div>
    <div class="stg-sub">
      {#if ndiStatus?.error}
        <span class="err-txt">{ndiStatus.error}</span>
      {:else if ndiStatus?.available}
        {ndiStatus.activeSenders > 0 ? `NDI aktif (${ndiStatus.activeSenders} sender)` : "NDI siap — aktifkan screen untuk mulai broadcast"} • Alpha RGBA{ndiStatus.ffmpegAvailable ? " + Video FFmpeg" : ""}
      {:else}
        Checking NDI Runtime…
      {/if}
    </div>
  </div>
  <input
    class="ndi-input"
    value={screen.ndiStreamName ?? ""}
    placeholder={`Lumina - ${screen.name}`}
    onchange={(e) => onUpdate({ ndiStreamName: e.currentTarget.value.trim() || null })}
  />
</div>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">NDI Frame Rate</div>
  </div>
  <div class="stg-seg">
    <button
      class="stg-seg-btn"
      class:active={(screen.ndiFps ?? 30) === 30}
      onclick={() => onUpdate({ ndiFps: 30 })}
    >30 fps</button>
    <button
      class="stg-seg-btn"
      class:active={screen.ndiFps === 60}
      onclick={() => onUpdate({ ndiFps: 60 })}
    >60 fps</button>
  </div>
</div>

{#if ndiStatus?.available}
  <div class="ndi-hint">
    Runtime: <code>{ndiStatus.runtimePath ?? "libndi"}</code>. Jika OBS belum auto-detect di macOS: aktifkan izin <strong>Local Network</strong> untuk Lumina & OBS, atau gunakan <strong>DistroAV</strong> / tambahkan IP Mac ke <code>~/.ndi/ndi-config.v1.json</code>.
  </div>
{/if}

<style>
  .ndi-input {
    max-width: 210px;
    flex: 1;
    height: 30px;
    padding: 0 10px;
    border: 1px solid #343944;
    border-radius: 5px;
    background: #121418;
    color: #f1f5f9;
    font-weight: 600;
    font-size: 12.5px;
  }
  .err-txt { color: #fca5a5; }
  .ndi-hint {
    margin-top: 6px;
    padding: 8px 10px;
    border-radius: 5px;
    border: 1px solid var(--border-hairline);
    background: var(--bg-well);
    color: var(--text-secondary);
    font-size: 11px;
    line-height: 1.45;
  }
  .ndi-hint code { font-family: var(--font-mono); font-size: 10.5px; color: var(--text-primary); }
</style>
