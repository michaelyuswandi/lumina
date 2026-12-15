<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { setVideoDramaSync } from "../../lib/luxoraApi";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import type { AudioTrackMeta, PresentationItem } from "../../lib/types";

  interface Props {
    item: PresentationItem;
    clipUrl: string;
    meta?: AudioTrackMeta;
    previewSeekSeconds?: number | null;
    luxoraEnabled?: boolean;
    dramaSync?: { enabled: boolean; autoArmed: boolean };
    onSeekChange: (itemId: string, seconds: number) => void;
    onForwardLive: (seekSeconds: number) => void;
    onAddToSchedule?: (() => void) | null;
  }

  let {
    item,
    clipUrl,
    meta = undefined,
    previewSeekSeconds = null,
    luxoraEnabled = false,
    dramaSync = { enabled: false, autoArmed: false },
    onSeekChange,
    onForwardLive,
    onAddToSchedule = null,
  }: Props = $props();

  let videoEl = $state<HTMLVideoElement | null>(null);
  let curTime = $state(0);
  let loadErr = $state<string | null>(null);
  $effect(() => { clipUrl; loadErr = null; });

  let trimIn = $derived(Math.max(0, meta?.trimStartSec ?? 0));
  let isCuedLater = $derived(curTime > trimIn + 0.25);
  let framing = $derived(computeMediaFraming(meta, "contain"));

  function fmtTime(sec: number): string {
    if (!Number.isFinite(sec) || sec <= 0) return "00:00";
    const s = Math.floor(sec);
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const rem = s % 60;
    return h > 0
      ? `${h}:${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`
      : `${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
  }

  function syncTime(el: HTMLVideoElement) {
    curTime = el.currentTime;
    onSeekChange(item.id, el.currentTime);
  }

  function forwardToLive() {
    const t = videoEl ? videoEl.currentTime : curTime;
    videoEl?.pause();
    onForwardLive(t > 0.05 ? t : trimIn);
  }

  function playFromStart() {
    if (videoEl) {
      videoEl.pause();
      videoEl.currentTime = trimIn;
    }
    curTime = trimIn;
    onSeekChange(item.id, trimIn);
    onForwardLive(trimIn);
  }
</script>

<div class="clip-preview-wrap">
  <div class="clip-stage">
    {#key clipUrl}
    <video
      bind:this={videoEl}
      class="clip-preview"
      src={clipUrl}
      controls
      muted
      playsinline
      preload="metadata"
      style:object-fit={framing.objectFit}
      style:object-position={framing.objectPosition}
      style:transform={framing.transform}
      style:clip-path={framing.clipPath}
      onerror={() => { loadErr = "Video gagal diputar. Di Windows, pastikan file memakai codec MP4 (H.264/VP9) atau file masih ada."; }}
      onloadedmetadata={(e) => {
        const el = e.currentTarget;
        loadErr = null;
        const target = previewSeekSeconds !== null && previewSeekSeconds > 0.05 ? Math.max(trimIn, previewSeekSeconds) : trimIn;
        if (target > 0.05) el.currentTime = target;
        curTime = target;
        onSeekChange(item.id, target);
      }}
      onseeked={(e) => syncTime(e.currentTarget)}
      ontimeupdate={(e) => syncTime(e.currentTarget)}
    ></video>
    {/key}
    {#if framing.overlayBackground}
      <div class="clip-overlay" style:background={framing.overlayBackground} style:opacity={framing.overlayOpacity}></div>
    {/if}
  </div>
  {#if loadErr}<div class="clip-err">{loadErr}</div>{/if}
  <div class="clip-footer">
    <span class="clip-hint">
      Scrub to cue start point • <span class="kbd">⏎</span> Forward to Live
    </span>
    <div class="clip-actions">
      {#if luxoraEnabled && item.clipMediaId}
        <button
          class="btn"
          class:drama-on={dramaSync.enabled}
          title="Preview is always OFF. When enabled, Drama Sync starts automatically on Go Live."
          onclick={() => { if (item.clipMediaId) void setVideoDramaSync(item.clipMediaId, meta, !dramaSync.enabled); }}
        >
          Drama Sync: {dramaSync.enabled ? (dramaSync.autoArmed ? "Auto on Live" : "On Live") : "Off"}
        </button>
      {/if}
      {#if onAddToSchedule}
        <button class="btn" title="Add video to Schedule" onclick={onAddToSchedule}>
          <Icon name="plus" size={12} /> Schedule
        </button>
      {/if}
      {#if isCuedLater}
        <button class="btn" title="Play Live from start" onclick={playFromStart}>
          <Icon name="skip-back" size={12} /> From Start
        </button>
      {/if}
      <button class="btn forward-btn" title="Send video to Live at current preview position" onclick={forwardToLive}>
        <Icon name="radio" size={12} />
        {isCuedLater ? `Forward to Live (${fmtTime(curTime)})` : "Forward to Live"}
      </button>
    </div>
  </div>
</div>

<style>
  .clip-preview-wrap { max-width: 640px; margin: 0 auto; display: flex; flex-direction: column; gap: 10px; }
  .clip-stage { position: relative; width: 100%; aspect-ratio: 16 / 9; background: #000000; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; }
  .clip-preview { width: 100%; height: 100%; display: block; background: #000000; }
  .clip-overlay { position: absolute; inset: 0; pointer-events: none; }
  .clip-footer { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; color: var(--text-secondary); font-size: 12px; }
  .clip-hint { min-width: 0; }
  .clip-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .forward-btn { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); font-weight: 600; }
  .forward-btn:hover { filter: brightness(1.06); }
  .drama-on { border-color: var(--accent-preview); background: rgba(59, 130, 246, 0.18); color: #dbeafe; }
  .clip-err { padding: 6px 10px; border-radius: 5px; border: 1px solid var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); font-size: 11.5px; }
</style>
