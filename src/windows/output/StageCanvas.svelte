<script lang="ts">
  import { onMount } from "svelte";
  import { isImageAsset, isVideoAsset, mediaUrl, thumbUrl, versionedMediaUrl } from "../../lib/ipc";
  import { isKineticLyricTx } from "../../lib/motionLyrics";
  import { observeResize } from "../../lib/resizePool";
  import { shaderCssPreview } from "../../lib/shaderCatalog";
  import { presetBgStyle, stripSectionTag, type ResolvedRenderStyle } from "../../lib/style";
  import { resolveSlideTransition, specForScope } from "../../lib/transitions";
  import type { AudioTrackMeta, HtmlNavState, MediaAsset, OverrideMode, PresentationItem, ScreenContentMode, Slide, TransitionConfig } from "../../lib/types";
  import type { Component } from "svelte";
  import BackgroundDeck from "./BackgroundDeck.svelte";
  import ForegroundMotionLayer from "./ForegroundMotionLayer.svelte";
  import KineticTextLayer from "./KineticTextLayer.svelte";
  import OverrideOverlay from "./OverrideOverlay.svelte";
  import SlideElementsLayer from "./SlideElementsLayer.svelte";
  import SlideTransitionStage from "./SlideTransitionStage.svelte";

  interface Props {
    style: ResolvedRenderStyle; text: string; mode?: OverrideMode; logoMediaId?: string | null; logoAsset?: MediaAsset | null;
    playVideoBg?: boolean; allow3d?: boolean; item?: PresentationItem | null; slide?: Slide | null;
    transitions?: TransitionConfig | null; mediaMeta?: Record<string, AudioTrackMeta>;
    revealStep?: number; animateMotion?: boolean; canvasWidth?: number; canvasHeight?: number;
    contentMode?: ScreenContentMode; webPort?: number; htmlNav?: HtmlNavState | null;
    htmlInteractive?: boolean; htmlMirrorClicks?: boolean;
    shaderMaxWidth?: number; shaderFps?: number; pauseWhenHidden?: boolean;
    overrideFadeMs?: number; clearTextFadeMs?: number;
    onHtmlMirrorClick?: (xPct: number, yPct: number) => void;
  }

  let {
    style, text, mode = "live", logoMediaId = null, logoAsset = null, playVideoBg = true, allow3d = false,
    item = null, slide = null, transitions = null, mediaMeta = {}, revealStep = 999,
    animateMotion = false, canvasWidth = 1280, canvasHeight = 720, contentMode = "full",
    webPort = 4242, htmlNav = null, htmlInteractive = false, htmlMirrorClicks = false,
    shaderMaxWidth = 1280, shaderFps = 60, pauseWhenHidden = true,
    overrideFadeMs = 600, clearTextFadeMs = 300, onHtmlMirrorClick = undefined,
  }: Props = $props();

  let stageEl = $state<HTMLDivElement | null>(null);
  let stageScale = $state(1);
  let activeVideoEl = $state<HTMLVideoElement | null>(null);
  let webglFallback = $state(false);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  let LazyStage3D = $state<Component<any> | null>(null);
  $effect(() => {
    style.renderMode;
    webglFallback = false;
  });
  $effect(() => {
    if (allow3d && style.renderMode === "stage3d" && !webglFallback && !LazyStage3D) {
      void import("./Stage3DCanvas.svelte")
        .then((m) => { LazyStage3D = m.default; })
        .catch(() => { webglFallback = true; });
    }
  });

  let logoIsVideo = $derived(isVideoAsset(logoAsset));
  let logoUrl = $derived(versionedMediaUrl(logoMediaId, logoAsset));
  let bgUrl = $derived(mediaUrl(style.bgAsset?.id));
  let staticBgSrc = $derived.by(() => {
    const a = style.bgAsset;
    if (!a) return null;
    if (a.hasThumbnail) return thumbUrl(a.id);
    if (isImageAsset(a)) return bgUrl;
    return null;
  });
  let rawCleanText = $derived(stripSectionTag(text));
  let cleanText = $derived(
    contentMode === "bgOnly" || (contentMode === "mediaOnly" && (item?.kind === "song" || item?.kind === "scripture"))
      ? ""
      : rawCleanText,
  );
  let effectiveText = $derived(mode === "clearText" ? "" : cleanText);
  let slideElements = $derived(
    contentMode === "bgOnly" || (contentMode === "lyricsBg" && (item?.kind === "presentation" || item?.kind === "image"))
      ? []
      : (slide?.elements ?? []),
  );
  let useWholeSlideStage = $derived(
    contentMode !== "bgOnly" &&
      playVideoBg &&
      animateMotion &&
      (mode === "live" || mode === "clearText" || mode === "blackout") &&
      (item?.kind === "presentation" ||
        item?.kind === "image" ||
        slideElements.length > 0 ||
        Boolean(slide?.transitionIn || slide?.transitionOut || slide?.videoSettings)),
  );
  let resolvedTx = $derived(resolveSlideTransition(item, slide, slide, transitions, style.bgAsset));
  let songChangeTx = $derived(specForScope(transitions, "songChange"));
  let songChangeGapMs = $derived(transitions?.songChangeGapMs ?? 180);
  let bgTxSpec = $derived(specForScope(transitions, "background"));
  let effectiveBgTxMs = $derived(style.bgTransitionMs ?? bgTxSpec.durationMs ?? style.transitionMs);
  let slideStageKey = $derived(
    `${item?.id ?? ""}|${slide?.id ?? ""}|${slide?.backgroundMediaId ?? ""}|${slide?.foregroundMediaId ?? ""}|${effectiveText}`,
  );

  let textShadowCss = $derived(
    `0 4px 20px rgba(0, 0, 0, ${style.shadowStrength}), 0 2px 5px rgba(0, 0, 0, 0.95)`,
  );
  let strokeCss = $derived(
    style.outlinePx > 0 ? `${style.outlinePx}px ${style.outlineColor}` : "0px transparent",
  );

  // Measure actual container size so the virtual 1280x720 stage scales with exact 1:1 proportions
  // across Grid cards, Preview/Live monitors, Song Editor preview, and Audience Output screens.
  onMount(() => {
    if (!stageEl) return;
    const updateScale = () => {
      if (!stageEl) return;
      const w = stageEl.clientWidth;
      const h = stageEl.clientHeight;
      if (w > 0 && h > 0) {
        stageScale = Math.min(w / canvasWidth, h / canvasHeight);
      }
    };
    updateScale();
    return observeResize(stageEl, updateScale);
  });
</script>

<div bind:this={stageEl} class="stage-canvas">
  {#if useWholeSlideStage}
    <SlideTransitionStage
      slideKey={slideStageKey} {style} {cleanText} elements={slideElements} {revealStep}
      foregroundMediaId={slide?.foregroundMediaId ?? null} foregroundBlendMode={slide?.foregroundBlendMode ?? null}
      foregroundLoop={slide?.foregroundLoop ?? null}
      enterSpec={resolvedTx.enter} exitSpec={resolvedTx.exit} videoSettings={slide?.videoSettings ?? null}
      {mediaMeta} {stageScale} {canvasWidth} {canvasHeight} hidden={false}
      animate={animateMotion} {webPort} {htmlNav} {htmlInteractive} {htmlMirrorClicks} {pauseWhenHidden}
      hideContent={mode !== "live"} contentFadeMs={clearTextFadeMs} {onHtmlMirrorClick}
    />
  {:else}
    {#if !playVideoBg}
      <div
        class="mini-static bg-preset-{style.bgPreset}"
        style:background={style.bgAsset ? undefined : style.bgPreset.startsWith("shader:") ? shaderCssPreview(style.bgPreset) : presetBgStyle(style.bgPreset)}
      >
        {#if staticBgSrc}
          <img
            class="mini-img"
            src={staticBgSrc}
            alt=""
            style:object-fit={style.bgFit}
            style:filter={style.bgBlurPx > 0 ? `blur(${Math.max(1, Math.round(style.bgBlurPx / 2))}px)` : undefined}
          />
        {/if}
      </div>
    {:else}
      <BackgroundDeck
        asset={style.bgAsset}
        preset={style.bgPreset}
        hidden={false}
        transitionMs={effectiveBgTxMs}
        transitionKind={bgTxSpec.kind}
        bgFit={style.bgFit}
        bgBlurPx={style.bgBlurPx}
        bgPlaybackRate={style.bgPlaybackRate}
        {mediaMeta}
        {webPort}
        {htmlNav}
        {htmlInteractive}
        {htmlMirrorClicks}
        {onHtmlMirrorClick}
        {canvasWidth}
        {canvasHeight}
        {shaderMaxWidth}
        {shaderFps}
        {pauseWhenHidden}
        onMediaReady={(el) => (activeVideoEl = el)}
      />
    {/if}

    <div
      class="scrim"
      style:opacity={style.scrimOpacity}
      style:transition="opacity {style.transitionMs}ms ease"
    ></div>

    <div
      class="virtual-viewport"
      style:opacity={mode === "live" ? 1 : 0}
      style:transition={clearTextFadeMs > 0 ? `opacity ${clearTextFadeMs}ms ease` : "none"}
    >
      <div class="virtual-1280" style:width="{canvasWidth}px" style:height="{canvasHeight}px" style:transform="scale({stageScale})">
          {#if slide?.foregroundMediaId && contentMode !== "bgOnly"}
            <ForegroundMotionLayer
              mediaId={slide.foregroundMediaId}
              blendMode={slide.foregroundBlendMode}
              loop={slide.foregroundLoop}
              slideKey={slideStageKey}
              animate={animateMotion}
              hidden={mode !== "live"}
            />
          {/if}
          {#if slideElements.length > 0}
            <SlideElementsLayer elements={slideElements} {revealStep} slideKey={slideStageKey} animate={false} />
          {/if}
          {#if allow3d && style.renderMode === "stage3d" && !webglFallback && LazyStage3D}
            {@const Stage3D = LazyStage3D}
            <Stage3D
              {style}
              text={effectiveText}
              videoEl={activeVideoEl}
              {pauseWhenHidden}
              onFallback={() => (webglFallback = true)}
            />
          {:else if animateMotion || style.renderMode === "kinetic" || style.renderMode === "stage3d" || isKineticLyricTx(style.transitionType)}
            <KineticTextLayer
              {style}
              text={effectiveText}
              slideKey={slideStageKey}
              slideLabel={slide?.label ?? ""}
              groupLabel={slide?.groupLabel ?? ""}
              itemId={item?.id ?? ""}
              songChangeSpec={songChangeTx}
              {songChangeGapMs}
              animate={animateMotion}
            />
          {:else if effectiveText}
            <div
              class="text-layer v-{style.textAlign} h-{style.horizontalAlign}"
              style:padding="{style.safeMarginPct}% {style.safeMarginPct}%"
            >
              <div
                class="lyric-box"
                class:lower-bar={style.lowerThirdBg}
                style:font-family={style.fontCss}
                style:font-size="{style.fontSizePx}px"
                style:font-weight={style.fontWeight}
                style:color={style.textColor}
                style:line-height={style.lineHeight}
                style:text-transform={style.uppercase ? "uppercase" : "none"}
                style:text-align={style.horizontalAlign}
                style:text-shadow={textShadowCss}
                style:-webkit-text-stroke={strokeCss}
              >
                {effectiveText}
              </div>
            </div>
          {/if}
      </div>
    </div>
  {/if}
  <OverrideOverlay {mode} {logoUrl} {logoIsVideo} {playVideoBg} {overrideFadeMs} />
</div>

<style>
  .stage-canvas, .mini-static, .mini-img, .scrim, .virtual-viewport { position: absolute; inset: 0; }
  .stage-canvas { overflow: hidden; background: #000000; }

  .mini-static { transition: opacity 200ms ease; }
  .mini-img { width: 100%; height: 100%; object-fit: cover; }

  .scrim { background: radial-gradient(circle at center, rgba(0, 0, 0, 0.45) 0%, #000000 100%); pointer-events: none; }
  .virtual-viewport { display: flex; align-items: center; justify-content: center; pointer-events: none; will-change: opacity; }
  .virtual-1280 { width: 1280px; height: 720px; flex-shrink: 0; transform-origin: center center; position: relative; }
  .text-layer { position: absolute; inset: 0; display: flex; flex-direction: column; }
  .v-center { justify-content: center; } .v-top { justify-content: flex-start; } .v-lower { justify-content: flex-end; }
  .h-left { align-items: flex-start; } .h-center { align-items: center; } .h-right { align-items: flex-end; }
  .lyric-box { max-width: 100%; white-space: pre-line; letter-spacing: -0.01em; paint-order: stroke fill; }
  .lyric-box.lower-bar { width: 100%; padding: 22px 38px; border-radius: 10px; background: rgba(10, 11, 15, 0.78); border: 1px solid rgba(255, 255, 255, 0.16); }
  :global(.logo-emblem) { margin-bottom: 10px; filter: drop-shadow(0 8px 24px rgba(245, 158, 11, 0.2)); }
</style>
