<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { AutoLyricsConfig, AutoLyricsStatus, DownloadProgress } from "../../lib/autoLyricsApi";

  interface Props {
    status: AutoLyricsStatus;
    busyAction: string | null;
    progress: DownloadProgress | null;
    onSavePatch: (patch: Partial<AutoLyricsConfig>) => void;
    onDownloadModel: (modelId: string) => void;
    onDeleteModel: (modelId: string) => void;
    onCancelDownload: () => void;
  }

  let {
    status, busyAction, progress,
    onSavePatch, onDownloadModel, onDeleteModel, onCancelDownload,
  }: Props = $props();
</script>

<div class="stg-section">
  <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>2. Model Bahasa Indonesia (Download Opsional)</div>

  {#if progress}
    <div class="dl-box">
      <div class="dl-top">
        <span class="dl-title">{progress.message}</span>
        <div class="dl-right">
          <span class="mono">{Math.round(progress.percent)}%</span>
          <button class="btn btn-compact danger" onclick={onCancelDownload}>Batal</button>
        </div>
      </div>
      <div class="dl-bar"><div class="dl-fill" style:width="{progress.percent}%"></div></div>
    </div>
  {/if}

  <div class="stg-group">
    {#each status.models as m (m.id)}
      {@const isSelected = status.config.modelId === m.id}
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">
            {m.name}
            <span class="pill">~{m.sizeMb} MB</span>
            {#if m.recommended}<span class="pill rec">REKOMENDASI</span>{/if}
            {#if isSelected && m.installed}<span class="pill on">DIPAKAI</span>{/if}
          </div>
          <div class="stg-sub">{m.description} · <span class="hw-hint">{m.hardwareHint}</span></div>
        </div>
        <div class="stg-ctrl">
          {#if m.installed}
            {#if !isSelected}
              <button class="btn btn-compact" onclick={() => onSavePatch({ modelId: m.id })}>Pakai</button>
            {/if}
            <button class="btn btn-compact danger" disabled={busyAction !== null} onclick={() => onDeleteModel(m.id)}>
              <Icon name="trash" size={11} />
            </button>
          {:else}
            <button
              class="btn btn-compact"
              class:btn-primary={m.recommended}
              disabled={busyAction !== null || progress !== null}
              onclick={() => onDownloadModel(m.id)}
            >
              <Icon name="download" size={11} /> Unduh
            </button>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</div>
