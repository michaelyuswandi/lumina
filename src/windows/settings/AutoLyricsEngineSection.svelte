<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { AutoLyricsConfig, AutoLyricsStatus, DownloadProgress } from "../../lib/autoLyricsApi";

  interface Props {
    status: AutoLyricsStatus;
    busyAction: string | null;
    progress: DownloadProgress | null;
    onSavePatch: (patch: Partial<AutoLyricsConfig>) => void;
    onDownloadEngine: () => void;
    onPickCustomEngine: () => void;
    onDeleteEngine: () => void;
    onRefresh: () => void;
  }

  let {
    status, busyAction, progress,
    onSavePatch, onDownloadEngine, onPickCustomEngine, onDeleteEngine, onRefresh,
  }: Props = $props();
</script>

<div class="stg-section">
  <div class="stg-label"><span class="stg-label-dot" style="background:#06b6d4"></span>1. Engine Whisper Lokal (Opsional)</div>
  <div class="stg-group">
    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">
          Status Engine (<code class="mono">whisper.cpp</code>)
          {#if status.engineInstalled}
            <span class="pill on">TERPASANG • {status.engineKind.toUpperCase()}</span>
            <span class="pill">{status.engineSource === "system" ? "SISTEM" : status.engineSource === "manual" ? "MANUAL" : "LOKAL"}</span>
          {:else}
            <span class="pill">BELUM TERPASANG</span>
          {/if}
          {#if status.engineRunning}
            <span class="pill on">AKTIF{status.serverPort ? ` :${status.serverPort}` : ""}</span>
          {/if}
        </div>
        <div class="stg-sub mono">
          {status.enginePath ?? "Klik Pasang Engine untuk unduh otomatis (Windows) atau pasang via Homebrew (macOS), atau pilih binary manual."}
        </div>
      </div>
      <div class="stg-ctrl">
        {#if !status.engineInstalled}
          <button class="btn btn-primary" disabled={busyAction !== null || progress !== null} onclick={onDownloadEngine}>
            <Icon name="download" size={12} /> {busyAction === "engine" ? "Memasang..." : "Pasang Engine"}
          </button>
        {/if}
        <button class="btn btn-compact" disabled={busyAction !== null} onclick={onPickCustomEngine}>
          Pilih Manual
        </button>
        <button class="btn btn-compact" disabled={busyAction !== null} onclick={onRefresh}>
          Refresh
        </button>
        {#if status.engineInstalled && status.engineSource === "local"}
          <button class="btn btn-compact danger" disabled={busyAction !== null} onclick={onDeleteEngine}>
            Hapus
          </button>
        {:else if status.engineInstalled && status.engineSource === "manual"}
          <button class="btn btn-compact danger" disabled={busyAction !== null} onclick={() => onSavePatch({ customEnginePath: "" })}>
            Reset Path
          </button>
        {/if}
      </div>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Mode Komputasi</div>
        <div class="stg-sub">Gunakan <strong>Auto</strong> untuk Mac Apple Silicon (Metal) atau PC ber-GPU, atau <strong>CPU Only</strong> untuk PC gereja standar.</div>
      </div>
      <div class="stg-ctrl">
        <select
          class="al-select"
          value={status.config.computeMode}
          onchange={(e) => onSavePatch({ computeMode: e.currentTarget.value as "auto" | "cpu" })}
        >
          <option value="auto">Auto (GPU / Metal / CPU)</option>
          <option value="cpu">CPU Only (Hemat / Aman)</option>
        </select>
      </div>
    </div>
  </div>
</div>
