<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { mediaUrl } from "../../lib/ipc";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import LiveCameraVideo from "../../components/LiveCameraVideo.svelte";
  import LiveStreamPlayer from "../../components/LiveStreamPlayer.svelte";
  import { isStreamBackedLiveInput } from "../../lib/split";
  import { presetBgStyle, type ResolvedRenderStyle } from "../../lib/style";
  import { directionVector, wipeClipFrom } from "../../lib/transitions";
  import { clonePlain, type AudioTrackMeta, type ForegroundBlendMode, type HtmlNavState, type MediaAsset, type SlideElement, type SlideVideoSettings, type TransitionSpec } from "../../lib/types";
  import ForegroundMotionLayer from "./ForegroundMotionLayer.svelte";
  import HtmlStageFrame from "./HtmlStageFrame.svelte";
  import ShaderBgCanvas from "./ShaderBgCanvas.svelte";
  import SlideElementsLayer from "./SlideElementsLayer.svelte";

  interface Props {
    slideKey: string; style: ResolvedRenderStyle; cleanText: string; elements: SlideElement[];
    revealStep: number; enterSpec: TransitionSpec; exitSpec: TransitionSpec;
    foregroundMediaId?: string | null; foregroundBlendMode?: ForegroundBlendMode | null; foregroundLoop?: boolean | null;
    videoSettings?: SlideVideoSettings | null; mediaMeta?: Record<string, AudioTrackMeta>;
    stageScale?: number; canvasWidth?: number; canvasHeight?: number; hidden?: boolean; animate?: boolean;
    webPort?: number; htmlNav?: HtmlNavState | null; htmlInteractive?: boolean; htmlMirrorClicks?: boolean;
    pauseWhenHidden?: boolean;
    hideContent?: boolean;
    contentFadeMs?: number;
    onHtmlMirrorClick?: (xPct: number, yPct: number) => void;
  }

  interface SlideFrame {
    seq: number; slideKey: string; style: ResolvedRenderStyle; cleanText: string; elements: SlideElement[];
    bgAsset: MediaAsset | null; foregroundMediaId: string | null; foregroundBlendMode: ForegroundBlendMode | null; foregroundLoop: boolean | null;
    videoSettings: SlideVideoSettings | null; enterSpec: TransitionSpec; exitSpec: TransitionSpec;
  }

  let {
    slideKey, style, cleanText, elements, revealStep, enterSpec, exitSpec,
    foregroundMediaId = null, foregroundBlendMode = null, foregroundLoop = null,
    videoSettings = null, mediaMeta = {}, stageScale = 1, canvasWidth = 1280, canvasHeight = 720, hidden = false, animate = true,
    webPort = 4242, htmlNav = null, htmlInteractive = false, htmlMirrorClicks = false, pauseWhenHidden = true, hideContent = false, contentFadeMs = 300, onHtmlMirrorClick = undefined,
  }: Props = $props();

  let seq = 1;
  const snapFrame = (): SlideFrame => ({
    seq, slideKey, style, cleanText, elements: clonePlain(elements), bgAsset: style.bgAsset,
    foregroundMediaId, foregroundBlendMode, foregroundLoop,
    videoSettings: videoSettings ? { ...videoSettings } : null, enterSpec: { ...enterSpec }, exitSpec: { ...exitSpec },
  });

  let active = $state<SlideFrame>(untrack(() => snapFrame()));
  let exiting = $state<SlideFrame | null>(null);
  let exitTimer: ReturnType<typeof setTimeout> | null = null;
  let lastKey = untrack(() => slideKey);

  $effect(() => {
    const nextKey = slideKey;
    if (nextKey === untrack(() => lastKey)) {
      // Sync live reveal/edits on the active slide without re-triggering whole-slide transition
      active = { ...untrack(() => active), style, cleanText, elements: clonePlain(elements), bgAsset: style.bgAsset, foregroundMediaId, foregroundBlendMode, foregroundLoop, videoSettings: videoSettings ?? null };
      return;
    }
    lastKey = nextKey;
    if (exitTimer) { clearTimeout(exitTimer); exitTimer = null; }
    const prev = untrack(() => active);
    const nextEnter = enterSpec;
    const nextExit = prev.exitSpec ?? nextEnter;
    if (animate && nextEnter.kind !== "cut") {
      exiting = { ...prev, exitSpec: nextExit };
      const maxMs = Math.max(nextEnter.durationMs, nextExit.durationMs);
      exitTimer = setTimeout(() => { exiting = null; exitTimer = null; }, Math.max(120, maxMs + 60));
    } else {
      exiting = null;
    }
    seq += 1;
    active = snapFrame();
  });

  onDestroy(() => { if (exitTimer) clearTimeout(exitTimer); });

  const isVideo = (a: MediaAsset | null) => Boolean(a && a.kind !== "liveInput" && (a.kind === "bgVideo" || a.kind === "clipVideo" || a.mime.startsWith("video/")));
  const isImage = (a: MediaAsset | null) => Boolean(a && a.kind !== "liveInput" && !a.mime.startsWith("video/") && (a.kind === "bgImage" || a.kind === "logo" || a.mime.startsWith("image/")));

  function cssVarsFor(spec: TransitionSpec): string {
    const vec = directionVector(spec.direction);
    const clip = wipeClipFrom(spec.direction);
    return `--tx-ms:${spec.durationMs}ms;--vec-x:${vec.x}%;--vec-y:${vec.y}%;--wipe-from:${clip};`;
  }

  function handleVideoTime(el: HTMLVideoElement, vs: SlideVideoSettings | null, aMeta: AudioTrackMeta | undefined) {
    const start = vs?.startSec ?? aMeta?.trimStartSec ?? 0;
    const end = vs?.endSec ?? aMeta?.trimEndSec ?? null;
    if (end === null || end === undefined) return;
    const loop = vs?.loopVideo ?? true;
    if (end > start + 0.1 && el.currentTime >= end) {
      if (loop) { el.currentTime = start; void el.play().catch(() => {}); }
      else el.pause();
    }
  }
</script>

{#snippet renderSlideContent(frame: SlideFrame, isCurrent: boolean)}
  {@const url = mediaUrl(frame.bgAsset?.id)}
  {@const vs = frame.videoSettings}
  {@const aMeta = frame.bgAsset ? mediaMeta[frame.bgAsset.id] : undefined}
  {@const frm = computeMediaFraming(aMeta, frame.style.bgFit)}
  <div class="slide-bg bg-preset-{frame.style.bgPreset}" style:background={presetBgStyle(frame.style.bgPreset)}>
    {#if frame.bgAsset && url && isVideo(frame.bgAsset)}
      <video
        class="bg-media"
        src={url}
        autoplay
        loop={vs?.loopVideo ?? true}
        muted={vs?.muted ?? true}
        playsinline
        preload="auto"
        style:object-fit={frm.objectFit}
        style:object-position={frm.objectPosition}
        style:transform={frm.transform}
        style:clip-path={frm.clipPath}
        style:filter={frame.style.bgBlurPx > 0 ? `blur(${frame.style.bgBlurPx}px)` : undefined}
        onloadedmetadata={(e) => {
          const v = e.currentTarget;
          v.playbackRate = vs?.playbackRate ?? aMeta?.playbackRate ?? frame.style.bgPlaybackRate ?? 1.0;
          const start = vs?.startSec ?? aMeta?.trimStartSec ?? 0;
          if (start > 0.05) v.currentTime = start;
          if (!hidden && isCurrent) void v.play().catch(() => {});
        }}
        oncanplay={(e) => {
          if (!hidden && isCurrent) void e.currentTarget.play().catch(() => {});
        }}
        ontimeupdate={(e) => handleVideoTime(e.currentTarget, vs, aMeta)}
      ></video>
    {:else if frame.bgAsset && url && isImage(frame.bgAsset)}
      <img
        class="bg-media"
        src={url}
        alt=""
        style:object-fit={frm.objectFit}
        style:object-position={frm.objectPosition}
        style:transform={frm.transform}
        style:clip-path={frm.clipPath}
        style:filter={frame.style.bgBlurPx > 0 ? `blur(${frame.style.bgBlurPx}px)` : undefined}
      />
    {:else if frame.bgAsset?.kind === "liveInput" && (frame.bgAsset.path.startsWith("live://camera/") || frame.bgAsset.path === "live://screen" || frame.bgAsset.path.startsWith("live://phone/"))}
      <LiveCameraVideo
        uri={frame.bgAsset.path}
        {webPort}
        muted={hidden || !isCurrent}
        objectFit={frame.style.bgFit}
        filter={frame.style.bgBlurPx > 0 ? `blur(${frame.style.bgBlurPx}px)` : undefined}
        transform={frame.style.bgBlurPx > 0 && frame.style.bgFit === "cover" ? "scale(1.04)" : undefined}
      />
    {:else if frame.bgAsset?.kind === "liveInput" && frame.bgAsset.path.startsWith("live://html/")}
      <HtmlStageFrame
        asset={frame.bgAsset}
        {webPort}
        htmlNav={isCurrent ? htmlNav : null}
        interactive={isCurrent && htmlInteractive}
        mirrorClicks={isCurrent && htmlMirrorClicks}
        onMirrorClick={onHtmlMirrorClick}
        blurPx={frame.style.bgBlurPx}
        {canvasWidth}
        {canvasHeight}
      />
    {:else if frame.bgAsset?.kind === "liveInput" && isStreamBackedLiveInput(frame.bgAsset.path)}
      <LiveStreamPlayer mediaId={frame.bgAsset.id} path={frame.bgAsset.path} {webPort} muted={hidden || !isCurrent} objectFit={frame.style.bgFit} />
    {:else if !frame.bgAsset && frame.style.bgPreset.startsWith("shader:")}
      <ShaderBgCanvas preset={frame.style.bgPreset} hidden={hidden || !isCurrent} {pauseWhenHidden} />
    {/if}
    {#if frm.overlayBackground}
      <div class="bg-overlay" style:background={frm.overlayBackground} style:opacity={frm.overlayOpacity}></div>
    {/if}
    {#if frame.style.scrimOpacity > 0}
      <div class="scrim" style:opacity={frame.style.scrimOpacity}></div>
    {/if}
  </div>

  <div class="virtual-viewport" style:opacity={hideContent ? 0 : 1} style:transition={contentFadeMs > 0 ? `opacity ${contentFadeMs}ms ease` : "none"}>
    <div class="virtual-1280" style:width="{canvasWidth}px" style:height="{canvasHeight}px" style:transform="scale({stageScale})">
      {#if frame.foregroundMediaId}
        <ForegroundMotionLayer mediaId={frame.foregroundMediaId} blendMode={frame.foregroundBlendMode} loop={frame.foregroundLoop} slideKey={frame.slideKey} animate={animate && isCurrent} hidden={hidden || !isCurrent} />
      {/if}
      {#if frame.elements.length > 0}
        <SlideElementsLayer
          elements={frame.elements}
          revealStep={isCurrent ? revealStep : 999}
          slideKey={frame.slideKey}
          animate={animate && isCurrent}
          exiting={!isCurrent}
        />
      {/if}
      {#if frame.cleanText}
        <div class="fallback-text v-{frame.style.textAlign} h-{frame.style.horizontalAlign}" style:padding="{frame.style.safeMarginPct}%">
          <div
            class="lyric-box"
            style:font-family={frame.style.fontCss}
            style:font-size="{frame.style.fontSizePx}px"
            style:font-weight={frame.style.fontWeight}
            style:color={frame.style.textColor}
            style:line-height={frame.style.lineHeight}
            style:text-align={frame.style.horizontalAlign}
          >{frame.cleanText}</div>
        </div>
      {/if}
    </div>
  </div>
{/snippet}

<div class="tx-stage" class:hidden>
  {#if exiting}
    {#key `out-${exiting.seq}`}
      {@const isDoor = exiting.exitSpec.kind === "door" || active.enterSpec.kind === "door"}
      {#if isDoor}
        <div class="tx-slot door-wrap" style={cssVarsFor(exiting.exitSpec)}>
          <div class="door-half door-left">{@render renderSlideContent(exiting, false)}</div>
          <div class="door-half door-right">{@render renderSlideContent(exiting, false)}</div>
        </div>
      {:else}
        <div class="tx-slot is-out out-{exiting.exitSpec.kind}" style={cssVarsFor(exiting.exitSpec)}>
          {@render renderSlideContent(exiting, false)}
        </div>
      {/if}
    {/key}
  {/if}
  {#key `in-${active.seq}`}
    {@const isDoorIn = exiting && (exiting.exitSpec.kind === "door" || active.enterSpec.kind === "door")}
    <div class="tx-slot {isDoorIn ? 'is-door-back' : 'is-in'} {animate && exiting ? `in-${active.enterSpec.kind}` : ''}" style={cssVarsFor(active.enterSpec)}>
      {@render renderSlideContent(active, true)}
    </div>
  {/key}
</div>

<style>
  .tx-stage, .tx-slot, .slide-bg, .bg-media, .bg-overlay, .scrim, .virtual-viewport {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .bg-overlay { pointer-events: none; }
  .tx-stage { overflow: hidden; background: #000; transition: opacity 200ms ease; }
  .tx-stage.hidden { opacity: 0; }
  .scrim { background: radial-gradient(circle at center, rgba(0, 0, 0, 0.45) 0%, #000 100%); pointer-events: none; }
  .virtual-viewport { display: flex; align-items: center; justify-content: center; pointer-events: none; will-change: opacity; }
  .virtual-1280 { width: 1280px; height: 720px; flex-shrink: 0; transform-origin: center center; position: relative; }
  .fallback-text { position: absolute; inset: 0; display: flex; flex-direction: column; }
  .v-center { justify-content: center; } .v-top { justify-content: flex-start; } .v-lower { justify-content: flex-end; }
  .h-left { align-items: flex-start; } .h-center { align-items: center; } .h-right { align-items: flex-end; }
  .lyric-box { max-width: 100%; white-space: pre-line; text-shadow: 0 4px 20px rgba(0,0,0,0.85); }

  .is-in { z-index: 2; }
  .is-out { z-index: 1; }
  .is-door-back { z-index: 1; }
  .door-wrap { z-index: 3; perspective: 1400px; transform-style: preserve-3d; pointer-events: none; }
  .door-half { position: absolute; inset: 0; backface-visibility: hidden; }
  .door-left { clip-path: inset(0 50% 0 0); transform-origin: left center; animation: txDoorLeft var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) forwards; }
  .door-right { clip-path: inset(0 0 0 50%); transform-origin: right center; animation: txDoorRight var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) forwards; }
  .in-fade, .in-crossfade { animation: txFadeIn var(--tx-ms) ease both; }
  .out-fade, .out-crossfade { animation: txFadeOut var(--tx-ms) ease forwards; }
  .in-zoom { animation: txZoomIn var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .out-zoom { animation: txZoomOut var(--tx-ms) cubic-bezier(0.4, 0, 0.8, 1) forwards; }
  .in-push { animation: txPushIn var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .out-push { animation: txPushOut var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) forwards; }
  .in-wipe { animation: txWipeIn var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .out-wipe { animation: txFadeOut var(--tx-ms) ease forwards; }
  .in-door { animation: txDoorBackIn var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .out-door { animation: txFadeOut var(--tx-ms) ease forwards; }
  .in-blurFade { animation: txBlurIn var(--tx-ms) ease both; }
  .out-blurFade { animation: txBlurOut var(--tx-ms) ease forwards; }
  .in-ripple { animation: txRippleIn var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .out-ripple { animation: txFadeOut var(--tx-ms) ease forwards; }

  @keyframes txFadeIn { from { opacity: 0; } to { opacity: 1; } }
  @keyframes txFadeOut { from { opacity: 1; } to { opacity: 0; } }
  @keyframes txZoomIn { from { opacity: 0; transform: scale(1.12); } to { opacity: 1; transform: scale(1); } }
  @keyframes txZoomOut { from { opacity: 1; transform: scale(1); } to { opacity: 0; transform: scale(0.92); } }
  @keyframes txPushIn { from { transform: translate(var(--vec-x), var(--vec-y)); } to { transform: translate(0, 0); } }
  @keyframes txPushOut { from { transform: translate(0, 0); } to { transform: translate(calc(var(--vec-x) * -1), calc(var(--vec-y) * -1)); } }
  @keyframes txWipeIn { from { clip-path: var(--wipe-from); } to { clip-path: inset(0 0 0 0); } }
  @keyframes txDoorLeft { from { transform: rotateY(0deg); opacity: 1; } to { transform: rotateY(-88deg); opacity: 0; } }
  @keyframes txDoorRight { from { transform: rotateY(0deg); opacity: 1; } to { transform: rotateY(88deg); opacity: 0; } }
  @keyframes txDoorBackIn { from { opacity: 0.45; transform: scale(0.94); } to { opacity: 1; transform: scale(1); } }
  @keyframes txBlurIn { from { opacity: 0; filter: blur(18px); transform: scale(1.03); } to { opacity: 1; filter: blur(0); transform: scale(1); } }
  @keyframes txBlurOut { from { opacity: 1; filter: blur(0); } to { opacity: 0; filter: blur(16px); } }
  @keyframes txRippleIn { from { clip-path: circle(0% at 50% 50%); opacity: 0.7; } to { clip-path: circle(90% at 50% 50%); opacity: 1; } }
</style>
