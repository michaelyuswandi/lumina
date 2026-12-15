<script lang="ts">
  import { computeFadeEnvelope, type MediaFramingStyles } from "../../lib/mediaFraming";
  import { fmtSec } from "../../lib/waveformDraw";
  import type { AudioCueMarker } from "../../lib/types";

  interface Props {
    mediaKind: "video" | "image";
    assetName: string;
    srcUrl: string;
    previewAspect: string;
    liveFraming: MediaFramingStyles;
    cropEditMode: boolean;
    cropTop: number;
    cropRight: number;
    cropBottom: number;
    cropLeft: number;
    playbackRate: number;
    trimIn: number;
    trimOut: number;
    fadeInMs: number;
    fadeOutMs: number;
    duration: number;
    markers: AudioCueMarker[];
    videoEl: HTMLVideoElement | null;
    videoPlaying: boolean;
    videoCurrentTime: number;
    videoDuration: number;
    pendingSeekSec: number | null;
    onSeek: (sec: number) => void;
    onTogglePlay: () => void;
    onJump: (delta: number) => void;
    onMetaLoaded: (dur: number) => void;
  }

  let {
    mediaKind, assetName, srcUrl, previewAspect, liveFraming, cropEditMode,
    cropTop = $bindable(), cropRight = $bindable(), cropBottom = $bindable(), cropLeft = $bindable(),
    playbackRate, trimIn, trimOut, fadeInMs, fadeOutMs, duration, markers,
    videoEl = $bindable(), videoPlaying = $bindable(), videoCurrentTime = $bindable(),
    videoDuration = $bindable(), pendingSeekSec = $bindable(),
    onSeek, onTogglePlay, onJump, onMetaLoaded,
  }: Props = $props();

  let cropDragEdge = $state<"top" | "right" | "bottom" | "left" | null>(null);
  let previewFrameEl = $state<HTMLDivElement | null>(null);
  let trimInPct = $derived(duration > 0 ? Math.min(100, (trimIn / duration) * 100) : 0);
  let trimOutPct = $derived(duration > 0 ? Math.min(100, ((trimOut > trimIn ? trimOut : duration) / duration) * 100) : 100);

  function updateCropEdge(e: PointerEvent) {
    if (!cropDragEdge || !previewFrameEl) return;
    const rect = previewFrameEl.getBoundingClientRect();
    const rx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width)) * 100;
    const ry = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height)) * 100;
    if (cropDragEdge === "top") cropTop = Math.round(Math.max(0, Math.min(45, Math.min(ry, 95 - cropBottom))));
    else if (cropDragEdge === "bottom") cropBottom = Math.round(Math.max(0, Math.min(45, Math.min(100 - ry, 95 - cropTop))));
    else if (cropDragEdge === "left") cropLeft = Math.round(Math.max(0, Math.min(45, Math.min(rx, 95 - cropRight))));
    else if (cropDragEdge === "right") cropRight = Math.round(Math.max(0, Math.min(45, Math.min(100 - rx, 95 - cropLeft))));
  }
</script>

<div class="preview-col">
  <div class="preview-stage">
    <div bind:this={previewFrameEl} class="preview-frame" style:aspect-ratio={previewAspect}>
      {#if mediaKind === "video"}
        <video
          bind:this={videoEl} class="prev-media" src={srcUrl} playsinline preload="auto"
          style:object-fit={liveFraming.objectFit} style:object-position={liveFraming.objectPosition}
          style:transform={liveFraming.transform} style:clip-path={liveFraming.clipPath}
          onplay={() => (videoPlaying = true)} onpause={() => (videoPlaying = false)}
          onloadedmetadata={(e) => {
            const el = e.currentTarget;
            const d = el.duration || 0;
            videoDuration = d;
            onMetaLoaded(d);
            if (pendingSeekSec !== null) {
              el.currentTime = Math.min(d, pendingSeekSec);
              videoCurrentTime = el.currentTime;
              pendingSeekSec = null;
            }
          }}
          ontimeupdate={(e) => {
            const el = e.currentTarget;
            videoCurrentTime = el.currentTime;
            const effOut = trimOut > trimIn ? trimOut : duration;
            if (effOut > trimIn && el.currentTime >= effOut && !el.paused) { el.pause(); el.currentTime = trimIn; }
            el.volume = computeFadeEnvelope(el.currentTime, trimIn, effOut, fadeInMs, fadeOutMs);
          }}
        ><track kind="captions" /></video>
      {:else}
        <img
          class="prev-media" src={srcUrl} alt={assetName}
          style:object-fit={liveFraming.objectFit} style:object-position={liveFraming.objectPosition}
          style:transform={liveFraming.transform} style:clip-path={liveFraming.clipPath}
        />
      {/if}
      {#if liveFraming.overlayBackground}
        <div class="prev-overlay" style:background={liveFraming.overlayBackground} style:opacity={liveFraming.overlayOpacity}></div>
      {/if}
      {#if cropEditMode}
        <div class="crop-ui" role="presentation" onpointermove={(e) => { if (cropDragEdge) updateCropEdge(e); }} onpointerup={() => (cropDragEdge = null)}>
          <div class="crop-mask top" style:height="{cropTop}%"></div>
          <div class="crop-mask bottom" style:height="{cropBottom}%"></div>
          <div class="crop-mask left" style:top="{cropTop}%" style:bottom="{cropBottom}%" style:width="{cropLeft}%"></div>
          <div class="crop-mask right" style:top="{cropTop}%" style:bottom="{cropBottom}%" style:width="{cropRight}%"></div>
          <div class="crop-box" style:top="{cropTop}%" style:right="{cropRight}%" style:bottom="{cropBottom}%" style:left="{cropLeft}%">
            <button type="button" class="ch edge-t" aria-label="Crop Top" onpointerdown={(e) => { cropDragEdge = "top"; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); }}></button>
            <button type="button" class="ch edge-b" aria-label="Crop Bottom" onpointerdown={(e) => { cropDragEdge = "bottom"; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); }}></button>
            <button type="button" class="ch edge-l" aria-label="Crop Left" onpointerdown={(e) => { cropDragEdge = "left"; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); }}></button>
            <button type="button" class="ch edge-r" aria-label="Crop Right" onpointerdown={(e) => { cropDragEdge = "right"; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); }}></button>
          </div>
        </div>
      {/if}
    </div>
  </div>
  {#if mediaKind === "video"}
    <div class="vid-scrub">
      {#if trimInPct > 0 || trimOutPct < 100}<div class="trim-bar" style:left="{trimInPct}%" style:width="{Math.max(0, trimOutPct - trimInPct)}%"></div>{/if}
      {#each markers as mk (mk.id)}
        {#if duration > 0}<button type="button" class="v-pip" style:left="{Math.min(100, (mk.timeSec / duration) * 100)}%" style:background={mk.color} title="{mk.label} ({fmtSec(mk.timeSec)})" onclick={() => onSeek(mk.timeSec)}></button>{/if}
      {/each}
      <input class="v-range" type="range" min="0" max={duration || 100} step="0.1" value={videoCurrentTime} disabled={duration <= 0} oninput={(e) => onSeek(Number(e.currentTarget.value))} />
    </div>
    <div class="vid-ctrl">
      <button class="mini-btn" onclick={() => onJump(-15)}>-15s</button>
      <button class="mini-btn primary" onclick={onTogglePlay}>{videoPlaying ? "Pause" : "Play"}</button>
      <button class="mini-btn" onclick={() => onJump(15)}>+15s</button>
      <span class="vid-time tabular">{fmtSec(videoCurrentTime)} / {fmtSec(duration)}</span>
      <span class="rate-pill tabular">{Math.round(playbackRate * 100)}%</span>
    </div>
  {/if}
</div>

<style>
  .preview-col { display: flex; flex-direction: column; gap: 8px; padding: 12px; background: var(--bg-nav); border-right: 1px solid var(--border-hairline); }
  .preview-stage { flex: 1; min-height: 220px; display: flex; align-items: center; justify-content: center; background: #090b0f; border: 1px solid var(--border-strong); border-radius: 6px; padding: 10px; overflow: hidden; }
  .preview-frame { position: relative; max-width: 100%; max-height: 300px; width: 100%; background: #000; overflow: hidden; border: 1px solid rgba(255, 255, 255, 0.12); }
  .prev-media { width: 100%; height: 100%; display: block; }
  .prev-overlay { position: absolute; inset: 0; pointer-events: none; }
  .crop-ui { position: absolute; inset: 0; z-index: 4; }
  .crop-mask { position: absolute; background: rgba(0, 0, 0, 0.62); pointer-events: none; }
  .crop-mask.top { top: 0; left: 0; right: 0; } .crop-mask.bottom { bottom: 0; left: 0; right: 0; } .crop-mask.left { left: 0; } .crop-mask.right { right: 0; }
  .crop-box { position: absolute; border: 1.5px dashed #38bdf8; box-shadow: inset 0 0 0 1px rgba(0,0,0,0.5); }
  .ch { position: absolute; background: #38bdf8; border: none; padding: 0; opacity: 0.85; }
  .ch.edge-t { top: -4px; left: 20%; right: 20%; height: 8px; cursor: ns-resize; border-radius: 3px; }
  .ch.edge-b { bottom: -4px; left: 20%; right: 20%; height: 8px; cursor: ns-resize; border-radius: 3px; }
  .ch.edge-l { left: -4px; top: 20%; bottom: 20%; width: 8px; cursor: ew-resize; border-radius: 3px; }
  .ch.edge-r { right: -4px; top: 20%; bottom: 20%; width: 8px; cursor: ew-resize; border-radius: 3px; }
  .vid-scrub { position: relative; display: flex; align-items: center; height: 18px; }
  .trim-bar { position: absolute; height: 4px; background: rgba(34, 197, 94, 0.45); border-radius: 2px; pointer-events: none; }
  .v-pip { position: absolute; top: 0; width: 7px; height: 7px; border-radius: 50%; border: 1px solid #0b0d12; padding: 0; cursor: pointer; z-index: 3; transform: translateX(-50%); }
  .v-range { width: 100%; accent-color: var(--accent-preview); position: relative; z-index: 1; }
  .vid-ctrl { display: flex; align-items: center; gap: 6px; }
  .vid-time { flex: 1; text-align: right; font-size: 11px; font-family: var(--font-mono); color: var(--text-secondary); }
  .rate-pill { font-size: 10px; font-family: var(--font-mono); padding: 2px 6px; border-radius: 4px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .mini-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); border-radius: 4px; height: 24px; padding: 0 8px; font-size: 10.5px; cursor: pointer; flex-shrink: 0; }
  .mini-btn.primary { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); font-weight: 600; }
</style>
