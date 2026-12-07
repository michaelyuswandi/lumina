<script lang="ts">
  import { untrack } from "svelte";
  import { decodeWaveformPeaks } from "../../lib/audioGraph";
  import { mediaUrl } from "../../lib/ipc";
  import { computeFadeEnvelope, computeMediaFraming } from "../../lib/mediaFraming";
  import type {
    AudioChannelMode,
    AudioCueMarker,
    AudioTrackMeta,
    DisplayInfo,
    MediaAlignX,
    MediaAlignY,
    MediaAsset,
    MediaScaleMode,
    OutputScreen,
  } from "../../lib/types";
  import AudioInspectorExtras from "./AudioInspectorExtras.svelte";

  interface Props {
    asset: MediaAsset;
    meta: AudioTrackMeta;
    screens?: OutputScreen[];
    displays?: DisplayInfo[];
    activeCurrentTime?: number;
    isCurrentAudioTrack?: boolean;
    onSeekAudioPreview?: (sec: number) => void;
    onSave: (meta: AudioTrackMeta) => void;
    onClose: () => void;
  }

  let {
    asset,
    meta,
    screens = [],
    displays = [],
    activeCurrentTime = 0,
    isCurrentAudioTrack = false,
    onSeekAudioPreview,
    onSave,
    onClose,
  }: Props = $props();

  let mediaKind = $derived<"video" | "image" | "audio">(
    asset.kind === "audio" || asset.mime.startsWith("audio/")
      ? "audio"
      : asset.kind === "bgVideo" || asset.kind === "clipVideo" || asset.mime.startsWith("video/")
        ? "video"
        : "image",
  );

  type TabId = "framing" | "trim" | "bookmarks" | "audiomix";
  type DragMode = "auto" | "in" | "out" | "fadeIn" | "fadeOut" | "scrub";

  let activeTab = $state<TabId>("trim");
  let previewScreenId = $state("16:9");
  let cropEditMode = $state(false);
  let cropDragEdge = $state<"top" | "right" | "bottom" | "left" | null>(null);
  let previewFrameEl = $state<HTMLDivElement | null>(null);

  // Trim, fade, playback rate
  let trimIn = $state(0);
  let trimOut = $state(0);
  let fadeInMs = $state(0);
  let fadeOutMs = $state(0);
  let playbackRate = $state(1);
  let decodedDuration = $state(0);

  // Framing
  let scaleMode = $state<MediaScaleMode>("cover");
  let rotateDeg = $state(0);
  let flipH = $state(false);
  let flipV = $state(false);
  let alignX = $state<MediaAlignX>("center");
  let alignY = $state<MediaAlignY>("center");
  let cropTop = $state(0);
  let cropRight = $state(0);
  let cropBottom = $state(0);
  let cropLeft = $state(0);
  let overlayColor = $state("#000000");
  let overlayOpacity = $state(0);

  // Bookmarks & Audio Mix
  let markers = $state<AudioCueMarker[]>([]);
  let channelMode = $state<AudioChannelMode>("stereo");
  let gainL = $state(1);
  let gainR = $state(1);

  // Waveform & Video Preview state
  let dragMode = $state<DragMode>("auto");
  let activeDragKind = $state<Exclude<DragMode, "auto"> | null>(null);
  let waveZoom = $state(1);
  let peaks = $state<number[] | null>(null);
  let loadErr = $state<string | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let videoPlaying = $state(false);
  let videoCurrentTime = $state(0);
  let videoDuration = $state(0);
  let pendingSeekSec = $state<number | null>(null);
  let initializedId = $state("");

  let srcUrl = $derived(mediaUrl(asset.id) ?? "");
  let duration = $derived(
    videoDuration > 0
      ? videoDuration
      : decodedDuration > 0
        ? decodedDuration
        : (meta.durationSec ?? 0),
  );
  let effectiveCurrentTime = $derived(
    mediaKind === "video"
      ? videoCurrentTime
      : isCurrentAudioTrack
        ? activeCurrentTime
        : trimIn,
  );
  let canJump = $derived(mediaKind === "video" || isCurrentAudioTrack);

  let previewAspect = $derived.by(() => {
    if (previewScreenId === "9:16") return "9 / 16";
    if (previewScreenId === "4:3") return "4 / 3";
    const scr = screens.find((s) => s.id === previewScreenId);
    if (scr?.displayId) {
      const disp = displays.find((d) => d.id === scr.displayId);
      if (disp && disp.width > 0 && disp.height > 0) return `${disp.width} / ${disp.height}`;
    }
    return "16 / 9";
  });

  // While editing crop visually, don't clip the underlying media so the user sees what is being cropped out
  let liveFraming = $derived(
    computeMediaFraming({
      scaleMode,
      rotateDeg,
      flipH,
      flipV,
      alignX,
      alignY,
      cropTop: cropEditMode ? 0 : cropTop,
      cropRight: cropEditMode ? 0 : cropRight,
      cropBottom: cropEditMode ? 0 : cropBottom,
      cropLeft: cropEditMode ? 0 : cropLeft,
      overlayColor,
      overlayOpacity,
    }),
  );

  let trimInPct = $derived(duration > 0 ? Math.min(100, (trimIn / duration) * 100) : 0);
  let trimOutPct = $derived(
    duration > 0 ? Math.min(100, ((trimOut > trimIn ? trimOut : duration) / duration) * 100) : 100,
  );

  $effect(() => {
    const id = asset.id;
    if (id === initializedId) return;
    initializedId = id;
    untrack(() => {
      activeTab = mediaKind === "image" ? "framing" : mediaKind === "video" ? "framing" : "trim";
      trimIn = Math.max(0, meta.trimStartSec ?? 0);
      trimOut = meta.trimEndSec && meta.trimEndSec > 0 ? meta.trimEndSec : (meta.durationSec ?? 0);
      fadeInMs = meta.fadeInMs ?? 0;
      fadeOutMs = meta.fadeOutMs ?? 0;
      playbackRate = meta.playbackRate ?? 1;
      scaleMode = meta.scaleMode ?? "cover";
      rotateDeg = meta.rotateDeg ?? 0;
      flipH = Boolean(meta.flipH);
      flipV = Boolean(meta.flipV);
      alignX = meta.alignX ?? "center";
      alignY = meta.alignY ?? "center";
      cropTop = meta.cropTop ?? 0;
      cropRight = meta.cropRight ?? 0;
      cropBottom = meta.cropBottom ?? 0;
      cropLeft = meta.cropLeft ?? 0;
      overlayColor = meta.overlayColor ?? "#000000";
      overlayOpacity = meta.overlayOpacity ?? 0;
      markers = [...(meta.cueMarkers ?? [])];
      channelMode = meta.channelMode ?? "stereo";
      gainL = meta.gainL ?? 1;
      gainR = meta.gainR ?? 1;
      waveZoom = 1;
      cropEditMode = false;
      videoCurrentTime = trimIn;
      pendingSeekSec = trimIn > 0.05 ? trimIn : null;
    });
  });

  $effect(() => {
    if (mediaKind === "image") return;
    const id = asset.id;
    const url = srcUrl;
    peaks = null;
    loadErr = null;
    void decodeWaveformPeaks(id, url, 240)
      .then((res) => {
        peaks = res.peaks;
        if (res.duration > 0) {
          decodedDuration = res.duration;
          if (trimOut <= 0 || trimOut > res.duration) trimOut = Number(res.duration.toFixed(1));
        }
      })
      .catch((err) => {
        loadErr = err instanceof Error ? err.message : String(err);
      });
  });

  $effect(() => {
    const el = videoEl;
    if (!el || mediaKind !== "video") return;
    el.playbackRate = playbackRate;
  });

  $effect(() => {
    const canvas = canvasEl;
    if (!canvas || mediaKind === "image") return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = "#0e1015";
    ctx.fillRect(0, 0, w, h);

    ctx.strokeStyle = "rgba(148,163,184,0.14)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(0, h / 2); ctx.lineTo(w, h / 2); ctx.stroke();

    const dur = duration || 1;
    const inX = Math.max(0, Math.min(w, (trimIn / dur) * w));
    const effOut = trimOut > trimIn ? trimOut : dur;
    const outX = Math.max(inX, Math.min(w, (effOut / dur) * w));

    if (peaks && peaks.length > 0) {
      const barW = w / peaks.length;
      for (let i = 0; i < peaks.length; i++) {
        const x = i * barW;
        const barH = Math.max(4, peaks[i] * (h - 22));
        ctx.fillStyle = x >= inX && x <= outX ? "#60a5fa" : "#2f3a4d";
        ctx.fillRect(x + 0.5, (h - barH) / 2, Math.max(1.2, barW - 1.0), barH);
      }
    } else if (dur > 0) {
      // Fallback timeline ticks when audio waveform is unavailable (e.g. silent video or >100MB)
      ctx.fillStyle = "rgba(96, 165, 250, 0.16)";
      ctx.fillRect(inX, h * 0.35, Math.max(2, outX - inX), h * 0.3);
    }

    ctx.fillStyle = "rgba(0,0,0,0.48)";
    if (inX > 0) ctx.fillRect(0, 0, inX, h);
    if (outX < w) ctx.fillRect(outX, 0, w - outX, h);

    const fiW = Math.min(outX - inX, ((fadeInMs / 1000) / dur) * w);
    const foW = Math.min(outX - inX, ((fadeOutMs / 1000) / dur) * w);
    ctx.strokeStyle = "rgba(255,255,255,0.78)";
    ctx.lineWidth = 1.5;
    if (fiW > 1) {
      ctx.beginPath(); ctx.moveTo(inX, h); ctx.lineTo(inX + fiW, 14); ctx.stroke();
    }
    ctx.fillStyle = "#e2e8f0";
    ctx.beginPath(); ctx.arc(Math.min(outX - 4, inX + fiW), 14, 4, 0, Math.PI * 2); ctx.fill();

    if (foW > 1) {
      ctx.beginPath(); ctx.moveTo(outX - foW, 14); ctx.lineTo(outX, h); ctx.stroke();
    }
    ctx.fillStyle = "#e2e8f0";
    ctx.beginPath(); ctx.arc(Math.max(inX + 4, outX - foW), 14, 4, 0, Math.PI * 2); ctx.fill();

    for (const mk of markers) {
      const mx = Math.max(0, Math.min(w, (mk.timeSec / dur) * w));
      ctx.strokeStyle = mk.color;
      ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.moveTo(mx, 0); ctx.lineTo(mx, h); ctx.stroke();
      ctx.fillStyle = mk.color;
      ctx.fillRect(mx - 5, 0, 10, 9);
    }

    if (canJump && dur > 0) {
      const playX = Math.max(0, Math.min(w, (effectiveCurrentTime / dur) * w));
      ctx.strokeStyle = "#f8fafc";
      ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.moveTo(playX, 0); ctx.lineTo(playX, h); ctx.stroke();
    }

    ctx.strokeStyle = "#22c55e"; ctx.lineWidth = 2.5;
    ctx.beginPath(); ctx.moveTo(inX, 0); ctx.lineTo(inX, h); ctx.stroke();
    ctx.fillStyle = "#22c55e";
    ctx.fillRect(Math.max(0, inX - 3), h - 8, 6, 8);

    ctx.strokeStyle = "#f59e0b"; ctx.lineWidth = 2.5;
    ctx.beginPath(); ctx.moveTo(outX, 0); ctx.lineTo(outX, h); ctx.stroke();
    ctx.fillStyle = "#f59e0b";
    ctx.fillRect(Math.min(w - 6, outX - 3), h - 8, 6, 8);
  });

  function seekTo(sec: number, autoPlay = false) {
    const clamped = Math.max(0, Math.min(duration || sec, sec));
    if (mediaKind === "video" && videoEl) {
      if (videoEl.readyState >= 1) {
        videoEl.currentTime = clamped;
        videoCurrentTime = clamped;
        pendingSeekSec = null;
      } else {
        pendingSeekSec = clamped;
        videoCurrentTime = clamped;
      }
      if (autoPlay) void videoEl.play().catch(() => {});
    } else if (isCurrentAudioTrack) {
      onSeekAudioPreview?.(clamped);
    }
  }

  function toggleVideoPlay() {
    const el = videoEl;
    if (!el) return;
    if (el.paused) {
      if (el.currentTime < trimIn || (trimOut > trimIn && el.currentTime >= trimOut)) {
        el.currentTime = trimIn;
      }
      void el.play().catch(() => {});
    } else {
      el.pause();
    }
  }

  function jumpVideo(delta: number) {
    const target = Math.max(0, Math.min(duration || Number.MAX_SAFE_INTEGER, videoCurrentTime + delta));
    seekTo(target);
  }

  function detectCanvasTarget(e: PointerEvent): Exclude<DragMode, "auto"> {
    if (e.shiftKey) return "out";
    if (dragMode !== "auto") return dragMode;
    if (!canvasEl || duration <= 0) return "scrub";
    const rect = canvasEl.getBoundingClientRect();
    const px = e.clientX - rect.left;
    const py = e.clientY - rect.top;
    const w = rect.width;
    const inX = (trimIn / duration) * w;
    const effOut = trimOut > trimIn ? trimOut : duration;
    const outX = (effOut / duration) * w;
    const fiX = inX + (((fadeInMs / 1000) / duration) * w);
    const foX = outX - (((fadeOutMs / 1000) / duration) * w);

    // Check bookmark flags near top edge first
    if (py <= 16) {
      for (const mk of markers) {
        const mx = (mk.timeSec / duration) * w;
        if (Math.abs(px - mx) <= 9) {
          seekTo(mk.timeSec);
          return "scrub";
        }
      }
      if (Math.abs(px - fiX) <= 10) return "fadeIn";
      if (Math.abs(px - foX) <= 10) return "fadeOut";
    }
    if (Math.abs(px - inX) <= 10) return "in";
    if (Math.abs(px - outX) <= 10) return "out";
    return "scrub";
  }

  function applyCanvasPointer(e: PointerEvent, kind: Exclude<DragMode, "auto">) {
    if (!canvasEl || duration <= 0) return;
    const rect = canvasEl.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const sec = Number((ratio * duration).toFixed(1));
    const effOut = trimOut > 0 ? trimOut : duration;
    if (kind === "in") {
      trimIn = Math.min(sec, Math.max(0, effOut - 0.5));
    } else if (kind === "out") {
      trimOut = Math.max(trimIn + 0.5, Math.min(duration, sec));
    } else if (kind === "fadeIn") {
      const ms = Math.round(Math.max(0, Math.min(10, sec - trimIn)) * 1000);
      fadeInMs = Math.min(10000, Math.max(0, ms));
    } else if (kind === "fadeOut") {
      const ms = Math.round(Math.max(0, Math.min(10, effOut - sec)) * 1000);
      fadeOutMs = Math.min(10000, Math.max(0, ms));
    } else if (kind === "scrub") {
      seekTo(sec);
    }
  }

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

  function fmt(sec: number): string {
    if (!Number.isFinite(sec) || sec < 0) return "0:00.0";
    return `${Math.floor(sec / 60)}:${(sec % 60).toFixed(1).padStart(4, "0")}`;
  }

  function apply() {
    const dur = duration;
    const cleanIn = Math.max(0, Number(trimIn) || 0);
    const rawOut = Number(trimOut) || 0;
    const cleanOut = rawOut > cleanIn + 0.2 && (dur <= 0 || rawOut < dur - 0.05) ? Number(rawOut.toFixed(2)) : null;
    onSave({
      durationSec: dur > 0 ? Number(dur.toFixed(2)) : (meta.durationSec ?? null),
      trimStartSec: cleanIn > 0.05 ? Number(cleanIn.toFixed(2)) : null,
      trimEndSec: cleanOut,
      fadeInMs: fadeInMs > 0 ? Math.min(10000, Math.round(fadeInMs)) : null,
      fadeOutMs: fadeOutMs > 0 ? Math.min(10000, Math.round(fadeOutMs)) : null,
      playbackRate: Math.abs(playbackRate - 1) > 0.02 ? Number(playbackRate.toFixed(2)) : null,
      scaleMode: scaleMode !== "cover" ? scaleMode : null,
      rotateDeg: Math.abs(rotateDeg) > 0.5 ? rotateDeg : null,
      flipH: flipH || null,
      flipV: flipV || null,
      alignX: alignX !== "center" ? alignX : null,
      alignY: alignY !== "center" ? alignY : null,
      cropTop: cropTop > 0 ? cropTop : null,
      cropRight: cropRight > 0 ? cropRight : null,
      cropBottom: cropBottom > 0 ? cropBottom : null,
      cropLeft: cropLeft > 0 ? cropLeft : null,
      overlayColor: overlayOpacity > 0 ? overlayColor : null,
      overlayOpacity: overlayOpacity > 0 ? Number(overlayOpacity.toFixed(2)) : null,
      cueMarkers: markers,
      channelMode,
      gainL: Math.abs(gainL - 1) > 0.02 ? gainL : null,
      gainR: Math.abs(gainR - 1) > 0.02 ? gainR : null,
    });
    onClose();
  }

  function resetFramingAndTrim() {
    trimIn = 0;
    trimOut = duration > 0 ? Number(duration.toFixed(1)) : 0;
    fadeInMs = 0;
    fadeOutMs = 0;
    playbackRate = 1;
    scaleMode = "cover";
    rotateDeg = 0;
    flipH = false;
    flipV = false;
    alignX = "center";
    alignY = "center";
    cropTop = 0;
    cropRight = 0;
    cropBottom = 0;
    cropLeft = 0;
    overlayOpacity = 0;
  }
</script>

<div class="insp-backdrop" role="presentation" onclick={onClose}>
  <div
    class="insp-pop"
    class:wide={mediaKind !== "audio"}
    role="dialog"
    tabindex="-1"
    aria-label="Media Inspector"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  >
    <div class="insp-head">
      <span class="kind-badge" class:vid={mediaKind === "video"} class:img={mediaKind === "image"}>
        {mediaKind === "video" ? "VID" : mediaKind === "image" ? "IMG" : "AUD"}
      </span>
      <div class="insp-title">{asset.name}</div>
      {#if mediaKind !== "image"}
        <span class="insp-dur tabular">Total {duration > 0 ? fmt(duration) : "—"}</span>
      {/if}
      {#if mediaKind !== "audio"}
        <label class="prev-on">
          <span>Preview on</span>
          <select bind:value={previewScreenId}>
            <option value="16:9">16:9 Screen</option>
            <option value="9:16">9:16 Portrait</option>
            <option value="4:3">4:3 Classic</option>
            {#each screens as scr (scr.id)}
              <option value={scr.id}>{scr.name}</option>
            {/each}
          </select>
        </label>
      {/if}
      <button class="x-btn" onclick={onClose} aria-label="Close">✕</button>
    </div>

    <div class="insp-body" class:split={mediaKind !== "audio"}>
      {#if mediaKind !== "audio"}
        <div class="preview-col">
          <div class="preview-stage">
            <div bind:this={previewFrameEl} class="preview-frame" style:aspect-ratio={previewAspect}>
              {#if mediaKind === "video"}
                <video
                  bind:this={videoEl}
                  class="prev-media"
                  src={srcUrl}
                  playsinline
                  preload="auto"
                  style:object-fit={liveFraming.objectFit}
                  style:object-position={liveFraming.objectPosition}
                  style:transform={liveFraming.transform}
                  style:clip-path={liveFraming.clipPath}
                  onplay={() => (videoPlaying = true)}
                  onpause={() => (videoPlaying = false)}
                  onloadedmetadata={(e) => {
                    const el = e.currentTarget;
                    const d = el.duration || 0;
                    videoDuration = d;
                    if (trimOut <= 0 || trimOut > d) trimOut = Number(d.toFixed(1));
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
                    if (effOut > trimIn && el.currentTime >= effOut && !el.paused) {
                      el.pause();
                      el.currentTime = trimIn;
                    }
                    el.volume = computeFadeEnvelope(el.currentTime, trimIn, effOut, fadeInMs, fadeOutMs);
                  }}
                >
                  <track kind="captions" />
                </video>
              {:else}
                <img
                  class="prev-media"
                  src={srcUrl}
                  alt={asset.name}
                  style:object-fit={liveFraming.objectFit}
                  style:object-position={liveFraming.objectPosition}
                  style:transform={liveFraming.transform}
                  style:clip-path={liveFraming.clipPath}
                />
              {/if}
              {#if liveFraming.overlayBackground}
                <div
                  class="prev-overlay"
                  style:background={liveFraming.overlayBackground}
                  style:opacity={liveFraming.overlayOpacity}
                ></div>
              {/if}

              {#if cropEditMode}
                <div
                  class="crop-ui"
                  role="presentation"
                  onpointermove={(e) => { if (cropDragEdge) updateCropEdge(e); }}
                  onpointerup={() => (cropDragEdge = null)}
                >
                  <div class="crop-mask top" style:height="{cropTop}%"></div>
                  <div class="crop-mask bottom" style:height="{cropBottom}%"></div>
                  <div class="crop-mask left" style:top="{cropTop}%" style:bottom="{cropBottom}%" style:width="{cropLeft}%"></div>
                  <div class="crop-mask right" style:top="{cropTop}%" style:bottom="{cropBottom}%" style:width="{cropRight}%"></div>
                  <div
                    class="crop-box"
                    style:top="{cropTop}%"
                    style:right="{cropRight}%"
                    style:bottom="{cropBottom}%"
                    style:left="{cropLeft}%"
                  >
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
              {#if trimInPct > 0 || trimOutPct < 100}
                <div class="trim-bar" style:left="{trimInPct}%" style:width="{Math.max(0, trimOutPct - trimInPct)}%"></div>
              {/if}
              {#each markers as mk (mk.id)}
                {#if duration > 0}
                  <button
                    type="button"
                    class="v-pip"
                    style:left="{Math.min(100, (mk.timeSec / duration) * 100)}%"
                    style:background={mk.color}
                    title="{mk.label} ({fmt(mk.timeSec)})"
                    onclick={() => seekTo(mk.timeSec)}
                  ></button>
                {/if}
              {/each}
              <input
                class="v-range"
                type="range"
                min="0"
                max={duration || 100}
                step="0.1"
                value={videoCurrentTime}
                disabled={duration <= 0}
                oninput={(e) => seekTo(Number(e.currentTarget.value))}
              />
            </div>
            <div class="vid-ctrl">
              <button class="mini-btn" onclick={() => jumpVideo(-15)}>-15s</button>
              <button class="mini-btn primary" onclick={toggleVideoPlay}>{videoPlaying ? "Pause" : "Play"}</button>
              <button class="mini-btn" onclick={() => jumpVideo(15)}>+15s</button>
              <span class="vid-time tabular">{fmt(videoCurrentTime)} / {fmt(duration)}</span>
              <span class="rate-pill tabular">{Math.round(playbackRate * 100)}%</span>
            </div>
          {/if}
        </div>
      {/if}

      <div class="controls-col">
        <div class="tab-strip">
          {#if mediaKind !== "audio"}
            <button class="t-btn" class:on={activeTab === "framing"} onclick={() => (activeTab = "framing")}>Picture</button>
          {/if}
          {#if mediaKind !== "image"}
            <button class="t-btn" class:on={activeTab === "trim"} onclick={() => { activeTab = "trim"; cropEditMode = false; }}>Trim &amp; Fade</button>
            <button class="t-btn" class:on={activeTab === "bookmarks"} onclick={() => { activeTab = "bookmarks"; cropEditMode = false; }}>
              Bookmarks {#if markers.length > 0}<span class="cnt">{markers.length}</span>{/if}
            </button>
          {/if}
          {#if mediaKind === "audio"}
            <button class="t-btn" class:on={activeTab === "audiomix"} onclick={() => (activeTab = "audiomix")}>Audio Mix</button>
          {/if}
        </div>

        {#if mediaKind !== "image" && (activeTab === "trim" || activeTab === "bookmarks")}
          <div class="wave-tools">
            <div class="seg">
              {#each [
                ["auto", "Auto"],
                ["in", `In (${fmt(trimIn)})`],
                ["out", `Out (${fmt(trimOut > 0 ? trimOut : duration)})`],
                ["fadeIn", "Fade In"],
                ["fadeOut", "Fade Out"],
                ["scrub", "Scrub"],
              ] as [mode, lbl] (mode)}
                <button
                  class="seg-btn"
                  class:in={mode === "in"}
                  class:out={mode === "out"}
                  class:on={dragMode === mode}
                  onclick={() => (dragMode = mode as DragMode)}
                >{lbl}</button>
              {/each}
            </div>
            {#if canJump}
              <button class="mini-btn" onclick={() => seekTo(trimIn, mediaKind === "video")}>Test In</button>
              <button class="mini-btn" onclick={() => seekTo(Math.max(trimIn, (trimOut > 0 ? trimOut : duration) - 3), mediaKind === "video")}>Test Out</button>
            {/if}
          </div>

          <div class="wave-scroll">
            <div class="wave-wrap" style:width="{waveZoom * 100}%">
              <canvas
                bind:this={canvasEl}
                width={Math.round(520 * waveZoom)}
                height="82"
                class="wave-canvas"
                onpointerdown={(e) => {
                  const kind = detectCanvasTarget(e);
                  activeDragKind = kind;
                  (e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId);
                  applyCanvasPointer(e, kind);
                }}
                onpointermove={(e) => { if (activeDragKind) applyCanvasPointer(e, activeDragKind); }}
                onpointerup={() => (activeDragKind = null)}
              ></canvas>
              {#if !peaks && !loadErr}<span class="wave-msg">Analyzing waveform…</span>{/if}
              {#if loadErr && duration <= 0}<span class="wave-msg err">Waveform unavailable: {loadErr}</span>{/if}
            </div>
          </div>

          <div class="zoom-row">
            <span class="z-lbl">Zoom:</span>
            {#each [1, 2, 4, 8] as z (z)}
              <button class="z-btn" class:on={waveZoom === z} onclick={() => (waveZoom = z)}>{z}×</button>
            {/each}
            <span class="z-hint">Auto: drag garis In/Out/Fade, klik flag bookmark, klik area lain untuk scrub</span>
          </div>
        {/if}

        {#if activeTab === "framing" && mediaKind !== "audio"}
          <div class="frm-grid">
            <label class="fld"><span>Scale Mode</span>
              <select bind:value={scaleMode}>
                <option value="cover">Cover (Fill Screen)</option>
                <option value="contain">Contain (Fit Inside)</option>
                <option value="fill">Stretch to Fill</option>
              </select>
            </label>
            <div class="fld">
              <span>Flip</span>
              <div class="row-in">
                <button type="button" class="mini-btn flex-1" class:active-b={flipH} onclick={() => (flipH = !flipH)}>Flip H</button>
                <button type="button" class="mini-btn flex-1" class:active-b={flipV} onclick={() => (flipV = !flipV)}>Flip V</button>
              </div>
            </div>

            <div class="fld">
              <span>Rotate ({Math.round(rotateDeg)}°)</span>
              <div class="row-in">
                {#each [0, 90, 180, 270] as deg (deg)}
                  <button type="button" class="mini-btn" class:active-b={rotateDeg === deg} onclick={() => (rotateDeg = deg)}>{deg}°</button>
                {/each}
              </div>
            </div>
            <div class="fld">
              <span>9-Point Align</span>
              <div class="align-grid">
                {#each ["top", "center", "bottom"] as ay (ay)}
                  {#each ["left", "center", "right"] as ax (ax)}
                    <button
                      type="button"
                      class="al-cell"
                      class:on={alignX === ax && alignY === ay}
                      title="{ay} {ax}"
                      onclick={() => { alignX = ax as MediaAlignX; alignY = ay as MediaAlignY; }}
                    >•</button>
                  {/each}
                {/each}
              </div>
            </div>

            <div class="fld span-2 crop-bar">
              <span>Crop</span>
              <div class="row-in">
                <button type="button" class="mini-btn" class:active-b={cropEditMode} onclick={() => (cropEditMode = !cropEditMode)}>
                  {cropEditMode ? "Done Crop" : "Edit Crop on Preview"}
                </button>
                <button type="button" class="mini-btn" onclick={() => { cropTop = 0; cropRight = 0; cropBottom = 0; cropLeft = 0; }}>
                  Reset Crop
                </button>
              </div>
            </div>

            <label class="fld"><span>Crop Top ({cropTop}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropTop} /></label>
            <label class="fld"><span>Crop Bottom ({cropBottom}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropBottom} /></label>
            <label class="fld"><span>Crop Left ({cropLeft}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropLeft} /></label>
            <label class="fld"><span>Crop Right ({cropRight}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropRight} /></label>

            <label class="fld"><span>Overlay Color</span><input class="col-pick" type="color" bind:value={overlayColor} /></label>
            <label class="fld"><span>Overlay Opacity ({Math.round(overlayOpacity * 100)}%)</span><input type="range" min="0" max="0.9" step="0.05" bind:value={overlayOpacity} /></label>

            {#if mediaKind === "video"}
              <label class="fld span-2">
                <span>Play Rate ({Math.round(playbackRate * 100)}% / {playbackRate.toFixed(2)}×)</span>
                <input type="range" min="0.2" max="2" step="0.05" bind:value={playbackRate} />
              </label>
            {/if}
          </div>
        {:else if activeTab === "trim" && mediaKind !== "image"}
          <div class="grid-2">
            <label class="fld">
              <span class="lbl-in">In Point (sec) — {fmt(trimIn)}</span>
              <div class="row-in">
                <input class="num tabular" type="number" min="0" step="0.5" max={duration || 3600} bind:value={trimIn} />
                {#if canJump}<button class="mini-btn" onclick={() => (trimIn = Number(effectiveCurrentTime.toFixed(1)))}>Now</button>{/if}
              </div>
            </label>
            <label class="fld">
              <span class="lbl-out">Out Point (sec) — {fmt(trimOut > 0 ? trimOut : duration)}</span>
              <div class="row-in">
                <input class="num tabular" type="number" min="0" step="0.5" max={duration || 3600} bind:value={trimOut} />
                {#if canJump}<button class="mini-btn" onclick={() => (trimOut = Number(effectiveCurrentTime.toFixed(1)))}>Now</button>{/if}
              </div>
            </label>
            <label class="fld"><span>Fade In (ms)</span><input class="num tabular" type="number" min="0" max="10000" step="250" bind:value={fadeInMs} /></label>
            <label class="fld"><span>Fade Out (ms)</span><input class="num tabular" type="number" min="0" max="10000" step="250" bind:value={fadeOutMs} /></label>
            {#if mediaKind === "video"}
              <label class="fld span-2">
                <span>Play Rate ({Math.round(playbackRate * 100)}% / {playbackRate.toFixed(2)}×)</span>
                <input type="range" min="0.2" max="2" step="0.05" bind:value={playbackRate} />
              </label>
            {/if}
          </div>
        {:else if activeTab === "bookmarks" && mediaKind !== "image"}
          <div class="pad-x">
            <AudioInspectorExtras
              {markers}
              {channelMode}
              {gainL}
              {gainR}
              currentTime={effectiveCurrentTime}
              {canJump}
              showAudioMix={false}
              onAddMarker={(label, color, timeSec) => {
                markers = [...markers, { id: `cue-${Date.now()}`, label, color, timeSec }];
              }}
              onUpdateMarker={(id, patch) => {
                markers = markers.map((m) => (m.id === id ? { ...m, ...patch } : m));
              }}
              onDuplicateMarker={(id) => {
                const src = markers.find((m) => m.id === id);
                if (!src) return;
                markers = [
                  ...markers,
                  { ...src, id: `cue-${Date.now()}`, label: `${src.label} (copy)`, timeSec: Number((src.timeSec + 0.5).toFixed(1)) },
                ];
              }}
              onRemoveMarker={(id) => { markers = markers.filter((m) => m.id !== id); }}
              onJumpMarker={(sec) => seekTo(sec)}
              onChannelChange={(m, gl, gr) => { channelMode = m; gainL = gl; gainR = gr; }}
            />
          </div>
        {:else if activeTab === "audiomix" && mediaKind === "audio"}
          <div class="pad-x">
            <AudioInspectorExtras
              {markers}
              {channelMode}
              {gainL}
              {gainR}
              currentTime={effectiveCurrentTime}
              {canJump}
              showAudioMix={true}
              onAddMarker={(label, color, timeSec) => {
                markers = [...markers, { id: `cue-${Date.now()}`, label, color, timeSec }];
              }}
              onUpdateMarker={(id, patch) => {
                markers = markers.map((m) => (m.id === id ? { ...m, ...patch } : m));
              }}
              onDuplicateMarker={(id) => {
                const src = markers.find((m) => m.id === id);
                if (!src) return;
                markers = [
                  ...markers,
                  { ...src, id: `cue-${Date.now()}`, label: `${src.label} (copy)`, timeSec: Number((src.timeSec + 0.5).toFixed(1)) },
                ];
              }}
              onRemoveMarker={(id) => { markers = markers.filter((m) => m.id !== id); }}
              onJumpMarker={(sec) => seekTo(sec)}
              onChannelChange={(m, gl, gr) => { channelMode = m; gainL = gl; gainR = gr; }}
            />
          </div>
        {/if}
      </div>
    </div>

    <div class="insp-foot">
      <button class="f-btn" title="Reset framing, trim, fades, and play rate (keeps bookmarks)" onclick={resetFramingAndTrim}>Reset</button>
      <div class="spacer"></div>
      <button class="f-btn" onclick={onClose}>Cancel</button>
      <button class="f-btn primary" onclick={apply}>Apply</button>
    </div>
  </div>
</div>

<style>
  .insp-backdrop { position: fixed; inset: 0; z-index: 90; background: var(--backdrop-scrim); display: flex; align-items: center; justify-content: center; padding: 16px; }
  .insp-pop { width: 560px; max-width: 96vw; max-height: calc(100vh - 40px); display: flex; flex-direction: column; overflow: hidden; background: var(--bg-modal); border: 1px solid var(--border-strong); border-radius: 9px; box-shadow: var(--shadow-modal); }
  .insp-pop.wide { width: 900px; }
  .insp-head { display: flex; align-items: center; gap: 8px; padding: 9px 12px; background: var(--bg-panel); border-bottom: 1px solid var(--border-hairline); }
  .kind-badge { font-family: var(--font-mono); font-size: 9.5px; font-weight: 700; padding: 2px 5px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .kind-badge.vid { background: var(--badge-purple-bg); color: var(--badge-purple-fg); }
  .kind-badge.img { background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .insp-title { flex: 1; min-width: 0; font-size: 12.5px; font-weight: 600; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .insp-dur { font-size: 11px; color: var(--text-secondary); font-family: var(--font-mono); }
  .prev-on { display: flex; align-items: center; gap: 5px; font-size: 10.5px; color: var(--text-secondary); }
  .prev-on select { height: 22px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 10.5px; padding: 0 5px; }
  .x-btn { border: none; background: transparent; color: var(--text-secondary); cursor: pointer; font-size: 12px; padding: 2px 4px; }

  .insp-body { overflow-y: auto; display: flex; flex-direction: column; }
  .insp-body.split { display: grid; grid-template-columns: 1.05fr 1fr; }
  .preview-col { display: flex; flex-direction: column; gap: 8px; padding: 12px; background: var(--bg-nav); border-right: 1px solid var(--border-hairline); }
  .preview-stage { flex: 1; min-height: 220px; display: flex; align-items: center; justify-content: center; background: #090b0f; border: 1px solid var(--border-strong); border-radius: 6px; padding: 10px; overflow: hidden; }
  .preview-frame { position: relative; max-width: 100%; max-height: 300px; width: 100%; background: #000; overflow: hidden; border: 1px solid rgba(255, 255, 255, 0.12); }
  .prev-media { width: 100%; height: 100%; display: block; }
  .prev-overlay { position: absolute; inset: 0; pointer-events: none; }

  .crop-ui { position: absolute; inset: 0; z-index: 4; }
  .crop-mask { position: absolute; background: rgba(0, 0, 0, 0.62); pointer-events: none; }
  .crop-mask.top { top: 0; left: 0; right: 0; }
  .crop-mask.bottom { bottom: 0; left: 0; right: 0; }
  .crop-mask.left { left: 0; }
  .crop-mask.right { right: 0; }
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

  .controls-col { display: flex; flex-direction: column; padding-bottom: 10px; min-width: 0; }
  .tab-strip { display: flex; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .t-btn { flex: 1; height: 30px; border: none; border-bottom: 2px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 5px; }
  .t-btn.on { color: var(--text-primary); border-bottom-color: var(--accent-preview); background: var(--bg-row-selected); }
  .cnt { font-size: 9.5px; padding: 0 5px; border-radius: 99px; background: var(--bg-control); color: var(--text-secondary); }

  .wave-tools { display: flex; align-items: center; gap: 5px; padding: 8px 12px 0; }
  .seg { display: flex; flex: 1; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .seg-btn { flex: 1; border: none; background: transparent; color: var(--text-secondary); font-size: 10px; padding: 4px 4px; cursor: pointer; font-family: var(--font-mono); white-space: nowrap; }
  .seg-btn.on { background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-weight: 600; }
  .seg-btn.in.on { background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .seg-btn.out.on { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }

  .wave-scroll { margin: 8px 12px 4px; border: 1px solid var(--border-strong); border-radius: 5px; overflow-x: auto; background: #0e1015; }
  .wave-wrap { position: relative; height: 82px; cursor: ew-resize; }
  .wave-canvas { width: 100%; height: 100%; display: block; }
  .wave-msg { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; font-size: 11px; color: #94a3b8; pointer-events: none; padding: 0 8px; text-align: center; }
  .wave-msg.err { color: #fda4af; }

  .zoom-row { display: flex; align-items: center; gap: 4px; padding: 0 12px 6px; }
  .z-lbl { font-size: 10px; color: var(--text-muted); }
  .z-btn { border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-secondary); font-size: 10px; border-radius: 3px; padding: 1px 6px; cursor: pointer; }
  .z-btn.on { border-color: var(--badge-blue-border); color: var(--badge-blue-fg); background: var(--badge-blue-bg); }
  .z-hint { margin-left: auto; font-size: 9.5px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .grid-2, .frm-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 10px; padding: 8px 12px; }
  .crop-bar { display: flex; flex-direction: column; gap: 4px; }
  .pad-x { padding: 4px 12px 8px; }
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 10.5px; color: var(--text-secondary); }
  .fld select { height: 24px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; padding: 0 6px; }
  .fld input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .col-pick { width: 100%; height: 24px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); padding: 1px 2px; }
  .span-2 { grid-column: span 2; }
  .lbl-in { color: var(--badge-green-fg); } .lbl-out { color: var(--badge-amber-fg); }
  .row-in { display: flex; gap: 4px; }
  .flex-1 { flex: 1; }
  .num { width: 100%; min-width: 0; height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; font-family: var(--font-mono); }
  .mini-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); border-radius: 4px; height: 24px; padding: 0 8px; font-size: 10.5px; cursor: pointer; flex-shrink: 0; }
  .mini-btn.primary { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); font-weight: 600; }
  .mini-btn.active-b { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }

  .align-grid { display: grid; grid-template-columns: repeat(3, 22px); gap: 2px; }
  .al-cell { height: 18px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-muted); border-radius: 3px; font-size: 10px; cursor: pointer; padding: 0; }
  .al-cell.on { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }

  .insp-foot { display: flex; align-items: center; gap: 6px; padding: 8px 12px; border-top: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .spacer { flex: 1; }
  .f-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); border-radius: 5px; height: 26px; padding: 0 11px; font-size: 11.5px; cursor: pointer; }
  .f-btn.primary { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); font-weight: 600; }
</style>
