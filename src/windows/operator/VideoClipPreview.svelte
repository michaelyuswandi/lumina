<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { setVideoDramaSync } from "../../lib/luxoraApi";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import { loadStoredNum, saveStoredNum } from "../../lib/split";
  import { formatTimecode } from "../../lib/timecode";
  import type { AudioTrackMeta, PresentationItem, VideoTransport } from "../../lib/types";
  import VideoTransportBar from "./VideoTransportBar.svelte";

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
  let durTime = $state(0);
  let playing = $state(false);
  let looping = $state(false);
  let muted = $state(true);
  let volume = $state(1);
  let playbackRate = $state(1);
  let loadErr = $state<string | null>(null);
  let boxMaxW = $state(loadStoredNum("lumina.videoPreviewMaxW", 680, 360, 1400));
  let fullWidth = $state(loadStoredNum("lumina.videoPreviewFull", 0, 0, 1) === 1);

  $effect(() => { clipUrl; loadErr = null; playing = false; });

  let trimIn = $derived(Math.max(0, meta?.trimStartSec ?? 0));
  let isCuedLater = $derived(curTime > trimIn + 0.25);
  let framing = $derived(computeMediaFraming(meta, "contain"));
  let previewTransport = $derived<VideoTransport>({
    playing, looping, muted, volume, seekSeconds: curTime, seekNonce: 0, playbackRate,
  });

  function syncTime(el: HTMLVideoElement) {
    curTime = el.currentTime;
    if (Number.isFinite(el.duration) && el.duration > 0) durTime = el.duration;
    onSeekChange(item.id, el.currentTime);
  }

  function controlPreview(opts: {
    playing?: boolean; looping?: boolean; muted?: boolean;
    volume?: number; seekSeconds?: number; playbackRate?: number;
  }) {
    const v = videoEl;
    if (opts.looping !== undefined) { looping = opts.looping; if (v) v.loop = opts.looping; }
    if (opts.muted !== undefined) { muted = opts.muted; if (v) v.muted = opts.muted; }
    if (opts.volume !== undefined) { volume = opts.volume; if (v) v.volume = opts.volume; }
    if (opts.playbackRate !== undefined) { playbackRate = opts.playbackRate; if (v) v.playbackRate = opts.playbackRate; }
    if (opts.seekSeconds !== undefined && Number.isFinite(opts.seekSeconds)) {
      const clamped = Math.max(0, durTime > 0 ? Math.min(durTime, opts.seekSeconds) : opts.seekSeconds);
      curTime = clamped;
      if (v) v.currentTime = clamped;
      onSeekChange(item.id, clamped);
    }
    if (opts.playing !== undefined && v) {
      if (opts.playing) void v.play().catch(() => {});
      else v.pause();
      playing = opts.playing;
    }
  }

  function forwardToLive() {
    const t = videoEl ? videoEl.currentTime : curTime;
    videoEl?.pause();
    playing = false;
    onForwardLive(t > 0.05 ? t : trimIn);
  }

  function playFromStart() {
    if (videoEl) { videoEl.pause(); videoEl.currentTime = trimIn; }
    playing = false;
    curTime = trimIn;
    onSeekChange(item.id, trimIn);
    onForwardLive(trimIn);
  }

  function toggleWidth() {
    fullWidth = !fullWidth;
    saveStoredNum("lumina.videoPreviewFull", fullWidth ? 1 : 0);
  }

  function startResize(e: PointerEvent) {
    e.preventDefault();
    fullWidth = false;
    saveStoredNum("lumina.videoPreviewFull", 0);
    const startX = e.clientX;
    const startW = boxMaxW;
    const onMove = (ev: PointerEvent) => {
      const next = Math.max(360, Math.min(1400, startW + (ev.clientX - startX) * 1.6));
      boxMaxW = Math.round(next);
    };
    const onUp = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      saveStoredNum("lumina.videoPreviewMaxW", boxMaxW);
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
  }
</script>

<div class="clip-preview-wrap" style:max-width={fullWidth ? "100%" : `${boxMaxW}px`}>
  <div class="clip-stage">
    {#key clipUrl}
    <video
      bind:this={videoEl}
      class="clip-preview"
      src={clipUrl}
      {muted}
      loop={looping}
      playsinline
      preload="metadata"
      style:object-fit={framing.objectFit}
      style:object-position={framing.objectPosition}
      style:transform={framing.transform}
      style:clip-path={framing.clipPath}
      onerror={() => { loadErr = "Video gagal diputar. Pastikan file memakai codec MP4 (H.264/VP9) atau file masih ada."; }}
      onloadedmetadata={(e) => {
        const el = e.currentTarget;
        loadErr = null;
        durTime = Number.isFinite(el.duration) ? el.duration : 0;
        el.volume = volume;
        el.playbackRate = playbackRate;
        const target = previewSeekSeconds !== null && previewSeekSeconds > 0.05 ? Math.max(trimIn, previewSeekSeconds) : trimIn;
        if (target > 0.05) el.currentTime = target;
        curTime = target;
        onSeekChange(item.id, target);
      }}
      onplay={() => (playing = true)}
      onpause={() => (playing = false)}
      onseeked={(e) => syncTime(e.currentTarget)}
      ontimeupdate={(e) => syncTime(e.currentTarget)}
      onclick={() => controlPreview({ playing: !playing })}
    ></video>
    {/key}
    {#if framing.overlayBackground}
      <div class="clip-overlay" style:background={framing.overlayBackground} style:opacity={framing.overlayOpacity}></div>
    {/if}
    <button
      type="button"
      class="resize-grip"
      title="Drag to resize preview & slider width"
      aria-label="Resize video preview"
      onpointerdown={startResize}
    ></button>
  </div>

  {#if loadErr}<div class="clip-err">{loadErr}</div>{/if}

  <div class="transport-card">
    <VideoTransportBar
      transport={previewTransport}
      {curTime}
      {durTime}
      {meta}
      luxoraEnabled={luxoraEnabled && Boolean(item.clipMediaId)}
      dramaSync={dramaSync.enabled}
      onToggleDramaSync={() => { if (item.clipMediaId) void setVideoDramaSync(item.clipMediaId, meta, !dramaSync.enabled); }}
      onControlVideo={controlPreview}
    />
  </div>

  <div class="clip-footer">
    <span class="clip-hint">
      Click timestamp for exact seek • <span class="kbd">⏎</span> Live
      <button type="button" class="w-btn" onclick={toggleWidth} title="Toggle full-width scrubber">
        <Icon name="maximize" size={10} /> {fullWidth ? "Fit" : "Wide"}
      </button>
    </span>
    <div class="clip-actions">
      {#if luxoraEnabled && item.clipMediaId}
        <button
          type="button"
          class="btn"
          class:drama-on={dramaSync.enabled}
          title="Preview is OFF. When enabled, Timeline Sync starts automatically on Go Live."
          onclick={() => { if (item.clipMediaId) void setVideoDramaSync(item.clipMediaId, meta, !dramaSync.enabled); }}
        >
          Timeline: {dramaSync.enabled ? (dramaSync.autoArmed ? "Auto" : "On Live") : "Off"}
        </button>
      {/if}
      {#if onAddToSchedule}
        <button type="button" class="btn" title="Add video to Schedule" onclick={onAddToSchedule}>
          <Icon name="plus" size={12} /> Schedule
        </button>
      {/if}
      {#if isCuedLater}
        <button type="button" class="btn" title="Play Live from start" onclick={playFromStart}>
          <Icon name="skip-back" size={12} /> From Start
        </button>
      {/if}
      <button type="button" class="btn forward-btn" title="Send video to Live at current preview position" onclick={forwardToLive}>
        <Icon name="radio" size={12} />
        {isCuedLater ? `Go Live (${formatTimecode(curTime, true)})` : "Forward to Live"}
      </button>
    </div>
  </div>
</div>

<style>
  .clip-preview-wrap { width: 100%; margin: 0 auto; display: flex; flex-direction: column; gap: 8px; }
  .clip-stage { position: relative; width: 100%; aspect-ratio: 16 / 9; background: #000000; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; }
  .clip-preview { width: 100%; height: 100%; display: block; background: #000000; cursor: pointer; }
  .clip-overlay { position: absolute; inset: 0; pointer-events: none; }
  .resize-grip {
    position: absolute; right: 2px; bottom: 2px; width: 14px; height: 14px; padding: 0;
    border: none; background: linear-gradient(135deg, transparent 45%, rgba(255,255,255,0.45) 45%, rgba(255,255,255,0.45) 55%, transparent 55%, transparent 72%, rgba(255,255,255,0.65) 72%, rgba(255,255,255,0.65) 82%, transparent 82%);
    cursor: ew-resize; opacity: 0.55;
  }
  .resize-grip:hover { opacity: 1; }
  .transport-card { padding: 7px 9px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .clip-footer { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; color: var(--text-secondary); font-size: 11.5px; }
  .clip-hint { display: inline-flex; align-items: center; gap: 6px; min-width: 0; }
  .w-btn { display: inline-flex; align-items: center; gap: 3px; height: 19px; padding: 0 5px; border: 1px solid var(--border-hairline); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; cursor: pointer; }
  .w-btn:hover { color: var(--text-primary); border-color: var(--border-strong); }
  .clip-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .forward-btn { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); font-weight: 600; }
  .forward-btn:hover { filter: brightness(1.06); }
  .drama-on { border-color: var(--accent-preview); background: rgba(59, 130, 246, 0.18); color: #dbeafe; }
  .clip-err { padding: 6px 10px; border-radius: 5px; border: 1px solid var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); font-size: 11.5px; }
</style>
