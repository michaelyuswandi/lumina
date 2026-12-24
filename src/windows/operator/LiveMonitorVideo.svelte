<script lang="ts">
  import { onMount } from "svelte";
  import { api, isTauriRuntime } from "../../lib/ipc";
  import { pushLiveVideoTimecode } from "../../lib/luxoraApi";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import type { AudioTrackMeta, MediaAsset, OverrideMode, PresentationItem, VideoTransport } from "../../lib/types";
  import { emitVideoClock, listenVideoClock, snapVideoDrift } from "../../lib/videoClock";

  interface Props {
    clipUrl: string;
    liveItem: PresentationItem | null;
    liveAsset: MediaAsset | null;
    meta?: AudioTrackMeta;
    transport: VideoTransport;
    overrideMode: OverrideMode;
    luxoraEnabled?: boolean;
    luxoraPaused?: boolean;
    syncDramaTimecode?: boolean;
    dramaSyncActive?: boolean;
    onTime: (cur: number, dur: number) => void;
  }

  let {
    clipUrl, liveItem, liveAsset, meta = undefined, transport, overrideMode,
    luxoraEnabled = false, luxoraPaused = false, syncDramaTimecode = false, dramaSyncActive = false, onTime,
  }: Props = $props();

  let el = $state<HTMLVideoElement | null>(null);
  let lastSeekNonce = $state(0);
  let lastOutputClockAt = 0;
  let lastProgressPushAt = 0;
  let videoError = $state<string | null>(null);
  $effect(() => { clipUrl; videoError = null; });

  const pushProgress = (v: HTMLVideoElement, force = false) => {
    if (!isTauriRuntime) return;
    const now = performance.now();
    if (!force && now - lastProgressPushAt < 1400) return;
    lastProgressPushAt = now;
    void api.reportVideoProgress(v.currentTime || 0, Number.isFinite(v.duration) ? v.duration : 0).catch(() => {});
  };

  onMount(() =>
    listenVideoClock((p) => {
      if (p.source !== "output" || p.mediaId !== liveItem?.clipMediaId) return;
      lastOutputClockAt = performance.now();
      snapVideoDrift(el, p.currentTime, 0.35);
    }),
  );

  let framing = $derived(computeMediaFraming(meta, "contain"));
  let luxoraSyncOn = $derived(Boolean(luxoraEnabled && !luxoraPaused && syncDramaTimecode && dramaSyncActive));
  const isStageMode = $derived(overrideMode === "live" || overrideMode === "clearText");
  const pushTc = (v: HTMLVideoElement, force = false) => {
    if (luxoraSyncOn) pushLiveVideoTimecode(v, liveItem?.clipMediaId, liveAsset?.name || liveItem?.title || "video", isStageMode, force);
  };

  $effect(() => {
    const v = el;
    if (!v) return;
    v.loop = transport.looping;
    v.playbackRate = meta?.playbackRate ?? transport.playbackRate ?? 1.0;
    if (transport.seekNonce !== lastSeekNonce) {
      lastSeekNonce = transport.seekNonce;
      if (v.readyState >= 1) v.currentTime = transport.seekSeconds;
      onTime(transport.seekSeconds, Number.isFinite(v.duration) ? v.duration : 0);
    }
    if (transport.playing && isStageMode) void v.play().catch(() => {});
    else v.pause();
  });
</script>

{#key clipUrl}
<video
  bind:this={el}
  class="monitor-video"
  src={clipUrl}
  autoplay
  muted
  playsinline
  preload="auto"
  style:object-fit={framing.objectFit}
  style:object-position={framing.objectPosition}
  style:transform={framing.transform}
  style:clip-path={framing.clipPath}
  onerror={() => { videoError = "Video gagal dimuat / codec tidak didukung (gunakan MP4 H.264/VP9)"; }}
  oncanplay={(e) => { if (transport.playing && isStageMode) void e.currentTarget.play().catch(() => {}); }}
  ontimeupdate={(e) => {
    const v = e.currentTarget;
    onTime(v.currentTime, v.duration || 0);
    pushTc(v, false);
    pushProgress(v, false);
    if (!v.paused && performance.now() - lastOutputClockAt > 1400) {
      emitVideoClock("operator", liveItem?.clipMediaId, v.currentTime);
    }
    const tIn = meta?.trimStartSec ?? 0;
    const tOut = meta?.trimEndSec ?? 0;
    if (tOut > tIn + 0.1 && v.currentTime >= tOut && !v.paused) {
      if (transport.looping) v.currentTime = tIn;
      else v.pause();
    }
  }}
  onplay={(e) => { pushTc(e.currentTarget, true); pushProgress(e.currentTarget, true); }}
  onpause={(e) => { pushTc(e.currentTarget, true); pushProgress(e.currentTarget, true); }}
  onseeked={(e) => { pushTc(e.currentTarget, true); pushProgress(e.currentTarget, true); }}
  onended={(e) => { pushTc(e.currentTarget, true); pushProgress(e.currentTarget, true); }}
  onloadedmetadata={(e) => {
    const v = e.currentTarget;
    videoError = null;
    v.playbackRate = meta?.playbackRate ?? transport.playbackRate ?? 1.0;
    const dur = v.duration || 0;
    const tIn = meta?.trimStartSec ?? 0;
    const target = Math.max(tIn, transport.seekSeconds ?? 0);
    if (target > 0.05 && Math.abs(v.currentTime - target) > 0.15) v.currentTime = target;
    onTime(v.currentTime || target, dur);
    pushProgress(v, true);
  }}
></video>
{/key}
{#if videoError}
  <div class="video-err">{videoError}</div>
{/if}
{#if framing.overlayBackground}
  <div class="monitor-overlay" style:background={framing.overlayBackground} style:opacity={framing.overlayOpacity}></div>
{/if}

<style>
  .monitor-video { width: 100%; height: 100%; object-fit: contain; background: #000000; }
  .monitor-overlay { position: absolute; inset: 0; pointer-events: none; }
  .video-err { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; padding: 12px; text-align: center; font-size: 11px; color: #fca5a5; background: rgba(0,0,0,0.82); }
</style>
