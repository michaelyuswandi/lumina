<script lang="ts">
  import { untrack } from "svelte";
  import { decodeWaveformPeaks } from "../../lib/audioGraph";
  import { mediaUrl } from "../../lib/ipc";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import {
    buildMediaMetaPayload, duplicateMarkerInList, initInspectorDraft,
    resetInspectorDraftFramingAndTrim, resolvePreviewAspect,
  } from "../../lib/mediaInspectorHelpers";
  import { fmtSec } from "../../lib/waveformDraw";
  import type { AudioTrackMeta, DisplayInfo, MediaAsset, OutputScreen } from "../../lib/types";
  import AudioInspectorExtras from "./AudioInspectorExtras.svelte";
  import MediaInspectorFramingTab from "./MediaInspectorFramingTab.svelte";
  import MediaInspectorPreview from "./MediaInspectorPreview.svelte";
  import MediaInspectorTimeline from "./MediaInspectorTimeline.svelte";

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
    asset, meta, screens = [], displays = [],
    activeCurrentTime = 0, isCurrentAudioTrack = false,
    onSeekAudioPreview, onSave, onClose,
  }: Props = $props();

  let mediaKind = $derived<"video" | "image" | "audio">(
    asset.kind === "audio" || asset.mime.startsWith("audio/") ? "audio"
      : asset.kind === "bgVideo" || asset.kind === "clipVideo" || asset.mime.startsWith("video/") ? "video" : "image",
  );

  let d = $state(untrack(() => initInspectorDraft(meta, mediaKind)));
  let previewScreenId = $state("16:9");
  let decodedDuration = $state(0);
  let peaks = $state<number[] | null>(null), loadErr = $state<string | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null), videoPlaying = $state(false);
  let videoCurrentTime = $state(0), videoDuration = $state(0);
  let pendingSeekSec = $state<number | null>(null), initializedId = $state("");

  let srcUrl = $derived(mediaUrl(asset.id) ?? "");
  let duration = $derived(videoDuration > 0 ? videoDuration : decodedDuration > 0 ? decodedDuration : (meta.durationSec ?? 0));
  let effectiveCurrentTime = $derived(mediaKind === "video" ? videoCurrentTime : isCurrentAudioTrack ? activeCurrentTime : d.trimIn);
  let canJump = $derived(mediaKind === "video" || isCurrentAudioTrack);
  let previewAspect = $derived(resolvePreviewAspect(previewScreenId, screens, displays));
  // While editing crop visually, don't clip the underlying media so the user sees what is being cropped out
  let liveFraming = $derived(computeMediaFraming({
    scaleMode: d.scaleMode, rotateDeg: d.rotateDeg, flipH: d.flipH, flipV: d.flipV, alignX: d.alignX, alignY: d.alignY,
    cropTop: d.cropEditMode ? 0 : d.cropTop, cropRight: d.cropEditMode ? 0 : d.cropRight,
    cropBottom: d.cropEditMode ? 0 : d.cropBottom, cropLeft: d.cropEditMode ? 0 : d.cropLeft,
    overlayColor: d.overlayColor, overlayOpacity: d.overlayOpacity,
  }));

  $effect(() => {
    const id = asset.id;
    if (id === initializedId) return;
    initializedId = id;
    untrack(() => {
      d = initInspectorDraft(meta, mediaKind);
      videoCurrentTime = d.trimIn;
      pendingSeekSec = d.trimIn > 0.05 ? d.trimIn : null;
    });
  });

  $effect(() => {
    if (mediaKind === "image") return;
    const id = asset.id, url = srcUrl;
    peaks = null; loadErr = null;
    void decodeWaveformPeaks(id, url, 240)
      .then((res) => {
        peaks = res.peaks;
        if (res.duration > 0) {
          decodedDuration = res.duration;
          if (d.trimOut <= 0 || d.trimOut > res.duration) d.trimOut = Number(res.duration.toFixed(1));
        }
      })
      .catch((err) => { loadErr = err instanceof Error ? err.message : String(err); });
  });

  $effect(() => {
    const el = videoEl;
    if (el && mediaKind === "video") el.playbackRate = d.playbackRate;
  });

  function seekTo(sec: number, autoPlay = false) {
    const clamped = Math.max(0, Math.min(duration || sec, sec));
    if (mediaKind === "video" && videoEl) {
      pendingSeekSec = videoEl.readyState >= 1 ? null : clamped;
      if (videoEl.readyState >= 1) videoEl.currentTime = clamped;
      videoCurrentTime = clamped;
      if (autoPlay) void videoEl.play().catch(() => {});
    } else if (isCurrentAudioTrack) {
      onSeekAudioPreview?.(clamped);
    }
  }

  function toggleVideoPlay() {
    const el = videoEl;
    if (!el) return;
    if (el.paused) {
      if (el.currentTime < d.trimIn || (d.trimOut > d.trimIn && el.currentTime >= d.trimOut)) el.currentTime = d.trimIn;
      void el.play().catch(() => {});
    } else {
      el.pause();
    }
  }

  function jumpVideo(delta: number) {
    seekTo(Math.max(0, Math.min(duration || Number.MAX_SAFE_INTEGER, videoCurrentTime + delta)));
  }

  function apply() {
    onSave(buildMediaMetaPayload(d, duration, meta));
    onClose();
  }
</script>

<div class="insp-backdrop" role="presentation" onclick={onClose}>
  <div
    class="insp-pop"
    class:wide={mediaKind !== "audio"}
    role="dialog" tabindex="-1" aria-label="Media Inspector"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  >
    <div class="insp-head">
      <span class="kind-badge" class:vid={mediaKind === "video"} class:img={mediaKind === "image"}>
        {mediaKind === "video" ? "VID" : mediaKind === "image" ? "IMG" : "AUD"}
      </span>
      <div class="insp-title">{asset.name}</div>
      {#if mediaKind !== "image"}
        <span class="insp-dur tabular">Total {duration > 0 ? fmtSec(duration) : "—"}</span>
      {/if}
      {#if mediaKind !== "audio"}
        <label class="prev-on">
          <span>Preview on</span>
          <select bind:value={previewScreenId}>
            <option value="16:9">16:9 Screen</option>
            <option value="9:16">9:16 Portrait</option>
            <option value="4:3">4:3 Classic</option>
            {#each screens as scr (scr.id)}<option value={scr.id}>{scr.name}</option>{/each}
          </select>
        </label>
      {/if}
      <button class="x-btn" onclick={onClose} aria-label="Close">✕</button>
    </div>

    <div class="insp-body" class:split={mediaKind !== "audio"}>
      {#if mediaKind !== "audio"}
        <MediaInspectorPreview
          {mediaKind} assetName={asset.name} {srcUrl} {previewAspect} {liveFraming} cropEditMode={d.cropEditMode}
          bind:cropTop={d.cropTop} bind:cropRight={d.cropRight} bind:cropBottom={d.cropBottom} bind:cropLeft={d.cropLeft}
          playbackRate={d.playbackRate} trimIn={d.trimIn} trimOut={d.trimOut} fadeInMs={d.fadeInMs} fadeOutMs={d.fadeOutMs}
          {duration} markers={d.markers}
          bind:videoEl bind:videoPlaying bind:videoCurrentTime bind:videoDuration bind:pendingSeekSec
          onSeek={(sec) => seekTo(sec)} onTogglePlay={toggleVideoPlay} onJump={jumpVideo}
          onMetaLoaded={(dur) => { if (d.trimOut <= 0 || d.trimOut > dur) d.trimOut = Number(dur.toFixed(1)); }}
        />
      {/if}

      <div class="controls-col">
        <div class="tab-strip">
          {#if mediaKind !== "audio"}
            <button class="t-btn" class:on={d.activeTab === "framing"} onclick={() => (d.activeTab = "framing")}>Picture</button>
          {/if}
          {#if mediaKind !== "image"}
            <button class="t-btn" class:on={d.activeTab === "trim"} onclick={() => { d.activeTab = "trim"; d.cropEditMode = false; }}>Trim &amp; Fade</button>
            <button class="t-btn" class:on={d.activeTab === "bookmarks"} onclick={() => { d.activeTab = "bookmarks"; d.cropEditMode = false; }}>
              Bookmarks {#if d.markers.length > 0}<span class="cnt">{d.markers.length}</span>{/if}
            </button>
          {/if}
          {#if mediaKind === "audio"}
            <button class="t-btn" class:on={d.activeTab === "audiomix"} onclick={() => (d.activeTab = "audiomix")}>Audio Mix</button>
          {/if}
        </div>

        {#if mediaKind !== "image" && (d.activeTab === "trim" || d.activeTab === "bookmarks")}
          <MediaInspectorTimeline
            {mediaKind} showTrimFields={d.activeTab === "trim"}
            {duration} {effectiveCurrentTime} {canJump} {peaks} {loadErr} markers={d.markers}
            bind:trimIn={d.trimIn} bind:trimOut={d.trimOut} bind:fadeInMs={d.fadeInMs} bind:fadeOutMs={d.fadeOutMs} bind:playbackRate={d.playbackRate}
            onSeek={(sec, autoPlay) => seekTo(sec, autoPlay)}
          />
        {/if}

        {#if d.activeTab === "framing" && mediaKind !== "audio"}
          <MediaInspectorFramingTab
            {mediaKind}
            bind:scaleMode={d.scaleMode} bind:rotateDeg={d.rotateDeg} bind:flipH={d.flipH} bind:flipV={d.flipV}
            bind:alignX={d.alignX} bind:alignY={d.alignY} bind:cropEditMode={d.cropEditMode}
            bind:cropTop={d.cropTop} bind:cropBottom={d.cropBottom} bind:cropLeft={d.cropLeft} bind:cropRight={d.cropRight}
            bind:overlayColor={d.overlayColor} bind:overlayOpacity={d.overlayOpacity} bind:playbackRate={d.playbackRate}
          />
        {:else if (d.activeTab === "bookmarks" && mediaKind !== "image") || (d.activeTab === "audiomix" && mediaKind === "audio")}
          <div class="pad-x">
            <AudioInspectorExtras
              markers={d.markers} channelMode={d.channelMode} gainL={d.gainL} gainR={d.gainR}
              currentTime={effectiveCurrentTime} {canJump} showAudioMix={d.activeTab === "audiomix"}
              onAddMarker={(label, color, timeSec) => { d.markers = [...d.markers, { id: `cue-${Date.now()}`, label, color, timeSec }]; }}
              onUpdateMarker={(id, patch) => { d.markers = d.markers.map((m) => (m.id === id ? { ...m, ...patch } : m)); }}
              onDuplicateMarker={(id) => { d.markers = duplicateMarkerInList(d.markers, id); }}
              onRemoveMarker={(id) => { d.markers = d.markers.filter((m) => m.id !== id); }}
              onJumpMarker={(sec) => seekTo(sec)}
              onChannelChange={(m, gl, gr) => { d.channelMode = m; d.gainL = gl; d.gainR = gr; }}
            />
          </div>
        {/if}
      </div>
    </div>

    <div class="insp-foot">
      <button class="f-btn" title="Reset framing, trim, fades, and play rate (keeps bookmarks)" onclick={() => resetInspectorDraftFramingAndTrim(d, duration)}>Reset</button>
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
  .controls-col { display: flex; flex-direction: column; padding-bottom: 10px; min-width: 0; }
  .tab-strip { display: flex; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .t-btn { flex: 1; height: 30px; border: none; border-bottom: 2px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 5px; }
  .t-btn.on { color: var(--text-primary); border-bottom-color: var(--accent-preview); background: var(--bg-row-selected); }
  .cnt { font-size: 9.5px; padding: 0 5px; border-radius: 99px; background: var(--bg-control); color: var(--text-secondary); }
  .pad-x { padding: 4px 12px 8px; }
  .insp-foot { display: flex; align-items: center; gap: 6px; padding: 8px 12px; border-top: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .spacer { flex: 1; }
  .f-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); border-radius: 5px; height: 26px; padding: 0 11px; font-size: 11.5px; cursor: pointer; }
  .f-btn.primary { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); font-weight: 600; }
</style>
