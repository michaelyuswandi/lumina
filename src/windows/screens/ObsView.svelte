<script lang="ts">
  import { onMount, tick } from "svelte";
  import { findLogoAsset, isVideoAsset, mediaUrl, versionedMediaUrl } from "../../lib/ipc";
  import { fitDomLowerThirdFont, formatLowerThirdText, resolveObsTypography } from "../../lib/lowerThirdFit";
  import { resolveScreenLayout } from "../../lib/stagePresets";
  import { presetBgStyle, resolveItemStyle, stripSectionTag } from "../../lib/style";
  import ForegroundMotionLayer from "../output/ForegroundMotionLayer.svelte";
  import ShaderBgCanvas from "../output/ShaderBgCanvas.svelte";
  import { isSlideSentToStream, type OutputScreen, type ProjectionSnapshot } from "../../lib/types";
  import { listenVideoClock, snapVideoDrift } from "../../lib/videoClock";
  import PropsOverlayLayer from "../output/PropsOverlayLayer.svelte";
  import SlideElementsLayer from "../output/SlideElementsLayer.svelte";
  import StageWidgetContent from "../stage/StageWidgetContent.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    screen: OutputScreen;
    syncTime?: number | null;
  }

  let { snapshot, screen, syncTime = undefined }: Props = $props();
  let clipEl = $state<HTMLVideoElement | null>(null);
  let lastSeekNonce = $state(0);
  let hostEl = $state<HTMLDivElement | null>(null);
  let lyricInnerEl = $state<HTMLDivElement | null>(null);
  let fittedFontPx = $state<number | null>(null);
  let overlayScale = $state(1);
  let nowMs = $state(Date.now());

  let liveItem = $derived(snapshot.live.item);
  let liveSlide = $derived(liveItem ? (liveItem.slides[snapshot.live.slideIndex] ?? null) : null);
  let sentToStream = $derived(isSlideSentToStream(liveItem, liveSlide));
  let mode = $derived(screen.followOverrides ? snapshot.overrideMode : "live");
  let isVideoClip = $derived(
    sentToStream && screen.obsShowMedia && liveItem?.kind === "video" && Boolean(liveItem.clipMediaId),
  );
  let clipUrl = $derived(isVideoClip ? mediaUrl(liveItem?.clipMediaId) : null);

  let resolved = $derived(resolveItemStyle(liveItem, snapshot, liveSlide));
  let bgIsVideo = $derived(
    Boolean(resolved.bgAsset && resolved.bgAsset.kind !== "liveInput" && (resolved.bgAsset.kind === "bgVideo" || resolved.bgAsset.kind === "clipVideo" || resolved.bgAsset.mime.startsWith("video/"))),
  );
  let isLiveBgAsset = $derived(resolved.bgAsset?.kind === "liveInput");
  let isPresentationMedia = $derived(
    sentToStream &&
      screen.obsShowMedia &&
      (liveItem?.kind === "image" || liveItem?.kind === "presentation" || liveItem?.kind === "live" || Boolean(liveSlide?.elements?.length)),
  );
  let slideHasExplicitNonMediaBg = $derived(Boolean(liveSlide?.backgroundColor || liveSlide?.backgroundPreset));
  let fullBgUrl = $derived(
    isPresentationMedia
      ? mediaUrl(liveSlide?.backgroundMediaId ?? (slideHasExplicitNonMediaBg ? null : liveItem?.backgroundMediaId))
      : null,
  );
  let explicitSlideBg = $derived(
    isPresentationMedia && !fullBgUrl ? (liveSlide?.backgroundColor || liveSlide?.backgroundPreset || null) : null,
  );
  let cleanText = $derived(stripSectionTag(liveSlide?.lines ?? ""));
  let layout = $derived(resolveScreenLayout(screen));
  let displayText = $derived(
    screen.obsLowerThird ? formatLowerThirdText(cleanText, Boolean(layout.lowerThirdCompactLines)) : cleanText,
  );
  let logoAsset = $derived(findLogoAsset(snapshot.media, snapshot.logoMediaId));
  let logoIsVideo = $derived(isVideoAsset(logoAsset));
  let logoUrl = $derived(versionedMediaUrl(snapshot.logoMediaId, logoAsset));
  let cleanSub = $derived(Boolean(screen.obsLowerThird && (layout.lowerThirdCleanSubtitle ?? true)));
  let lowerBoxHeightPx = $derived(screen.obsLowerThird ? Math.round((720 * (layout.lowerThirdMaxHeightPct ?? 24)) / 100) : null);
  let scale = $derived((screen.fontScalePct || 100) / 100);
  let obsTypo = $derived(resolveObsTypography(cleanSub, scale, layout.obsShadowPx, resolved, 720));
  let activeFontPx = $derived(fittedFontPx ?? obsTypo.baseFontPx);
  let overlayWidgets = $derived(
    layout.widgets.filter((w) => {
      if (!w.visible) return false;
      if (w.kind === "alert" && !(snapshot.stageControl.alertActive && snapshot.stageControl.alertText.trim())) return false;
      if (w.hideOnBlackout && mode === "blackout") return false;
      return w.kind !== "currentSlide" && w.kind !== "nextSlide";
    }),
  );

  onMount(() => {
    const timer = setInterval(() => (nowMs = Date.now()), 500);
    const unlistenClock = syncTime === undefined
      ? listenVideoClock((p) => {
          if (p.mediaId === liveItem?.clipMediaId) snapVideoDrift(clipEl, p.currentTime, 0.35);
        })
      : () => {};
    if (!hostEl) return () => { clearInterval(timer); unlistenClock(); };
    const update = () => {
      if (!hostEl) return;
      const cw = hostEl.clientWidth;
      const ch = hostEl.clientHeight;
      if (cw > 0 && ch > 0) overlayScale = Math.min(cw / 1280, ch / 720);
    };
    update();
    const ro = new ResizeObserver(update);
    ro.observe(hostEl);
    return () => {
      clearInterval(timer);
      unlistenClock();
      ro.disconnect();
    };
  });

  function handlePresVideoTime(el: HTMLVideoElement) {
    const vs = liveSlide?.videoSettings;
    if (!vs || vs.endSec === null || vs.endSec === undefined) return;
    const start = vs.startSec ?? 0;
    if (vs.endSec > start && el.currentTime >= vs.endSec) {
      if (vs.loopVideo) { el.currentTime = start; void el.play().catch(() => {}); }
      else el.pause();
    }
  }

  let bgCss = $derived.by(() => {
    if (screen.obsBgMode === "chromaGreen") return "#00ff00";
    if (screen.obsBgMode === "chromaBlue") return "#0000ff";
    if (screen.obsBgMode === "solidBlack") return "#000000";
    return "transparent";
  });

  $effect(() => {
    const el = clipEl;
    const vt = snapshot.videoTransport;
    if (!el || !isVideoClip) return;
    el.muted = true;
    el.loop = vt.looping;
    el.playbackRate = vt.playbackRate || 1.0;
    if (vt.seekNonce !== lastSeekNonce) {
      lastSeekNonce = vt.seekNonce;
      if (el.readyState >= 1) el.currentTime = vt.seekSeconds;
    } else if (syncTime !== undefined && syncTime !== null) {
      snapVideoDrift(el, syncTime, 0.4);
    }
    if (vt.playing && (mode === "live" || mode === "clearText")) void el.play().catch(() => {});
    else el.pause();
  });

  $effect(() => {
    const active = mode === "live" && sentToStream;
    const autoFit = Boolean(screen.obsLowerThird && (layout.lowerThirdAutoFit ?? true));
    const boxPx = lowerBoxHeightPx;
    const basePx = obsTypo.baseFontPx;
    const txt = displayText;
    const isRef = Boolean(liveItem?.title && liveItem.kind === "scripture");
    const fontKey = `${cleanSub}|${isRef}|${obsTypo.fontCss}|${obsTypo.fontWeight}`;
    if (!active || !autoFit || !txt || !boxPx || !fontKey) { fittedFontPx = null; return; }
    let cancelled = false;
    void (async () => {
      fittedFontPx = basePx;
      await tick();
      const el = lyricInnerEl;
      if (cancelled || !el) return;
      const best = fitDomLowerThirdFont(el, basePx, 14, Math.max(24, boxPx - 28));
      if (!cancelled) fittedFontPx = best;
    })();
    return () => { cancelled = true; };
  });
  let overrideFadeMs = $derived(snapshot.overrideFadeMs ?? 600);
  let clearTextFadeMs = $derived(snapshot.clearTextFadeMs ?? 300);
  let obsLogoTx = $derived(overrideFadeMs > 0 ? `opacity ${overrideFadeMs}ms cubic-bezier(0.22, 1, 0.36, 1)` : "none");
  let obsTextTx = $derived(clearTextFadeMs > 0 ? `opacity ${clearTextFadeMs}ms ease` : "none");
</script>

<div bind:this={hostEl} class="obs-stage" style:background={bgCss}>
  <div class="obs-fade-wrap" style:opacity={mode === "blackout" || mode === "logo" ? 0 : 1} style:transition={obsLogoTx}>
  {#if !sentToStream}
    <!-- Slide marked Room Only: keep clean transparent/chroma/black frame on stream -->
  {:else if isVideoClip && clipUrl}
    {#key clipUrl}
      <video
        bind:this={clipEl} class="obs-full-video" src={clipUrl} autoplay muted playsinline preload="auto"
        onloadedmetadata={(e) => { const target = syncTime ?? snapshot.videoTransport.seekSeconds ?? 0; if (target > 0.05 && Math.abs(e.currentTarget.currentTime - target) > 0.15) e.currentTarget.currentTime = target; }}
        oncanplay={(e) => { if (snapshot.videoTransport.playing && (mode === "live" || mode === "clearText")) void e.currentTarget.play().catch(() => {}); }}
      ><track kind="captions" /></video>
    {/key}
  {:else if isPresentationMedia}
    <div class="obs-full-media" class:has-bg={Boolean(fullBgUrl || explicitSlideBg)} style:background={explicitSlideBg ? presetBgStyle(explicitSlideBg) : undefined}>
      {#if fullBgUrl && bgIsVideo}
        <video class="obs-full-video" src={fullBgUrl} autoplay loop={liveSlide?.videoSettings?.loopVideo ?? true} muted playsinline preload="auto" onloadedmetadata={(e) => { const v = e.currentTarget; const vs = liveSlide?.videoSettings; v.playbackRate = vs?.playbackRate ?? resolved.bgPlaybackRate ?? 1; if (vs?.startSec && vs.startSec > 0) v.currentTime = vs.startSec; }} ontimeupdate={(e) => handlePresVideoTime(e.currentTarget)}></video>
      {:else if fullBgUrl && !isLiveBgAsset}
        <img class="obs-full-img" src={fullBgUrl} alt="" style:object-fit={resolved.bgFit} />
      {:else if explicitSlideBg?.startsWith("shader:")}
        <ShaderBgCanvas preset={explicitSlideBg} pauseWhenHidden={false} />
      {/if}
      {#if (fullBgUrl || explicitSlideBg) && resolved.scrimOpacity > 0}
        <div class="obs-scrim" style:opacity={resolved.scrimOpacity}></div>
      {/if}
      {#if liveSlide?.elements?.length}
        <div class="obs-overlay-center">
          <div class="obs-virtual-1280" style:transform="scale({overlayScale})">
            <SlideElementsLayer
              elements={liveSlide.elements}
              revealStep={snapshot.live.revealStep ?? 0}
              slideKey={`${liveItem?.id ?? ""}-${liveSlide.id}`}
              animate={true}
            />
          </div>
        </div>
      {/if}
    </div>
  {:else if liveSlide?.foregroundMediaId}
    <div class="obs-text-fade" style:opacity={mode === "live" ? 1 : 0} style:transition={obsTextTx}>
      <ForegroundMotionLayer mediaId={liveSlide.foregroundMediaId} blendMode={liveSlide.foregroundBlendMode} loop={liveSlide.foregroundLoop} slideKey={`${liveItem?.id ?? ""}|${liveSlide.id}|${liveSlide.foregroundMediaId}`} animate={true} hidden={mode !== "live"} />
    </div>
  {:else if displayText}
    <div class="obs-overlay-center obs-text-fade" style:opacity={mode === "live" ? 1 : 0} style:transition={obsTextTx}>
      <div class="obs-virtual-1280" style:transform="scale({overlayScale})">
        <div
          class="obs-text-zone"
          class:lower={screen.obsLowerThird}
          style:padding="{layout.safeTopPct}% {layout.safeRightPct}% {layout.safeBottomPct}% {layout.safeLeftPct}%"
        >
          <div
            class="obs-lyric"
            class:lower-bar={screen.obsLowerThird}
            class:clean-sub={cleanSub}
            style:height={lowerBoxHeightPx ? `${lowerBoxHeightPx}px` : undefined}
            style:background={screen.obsLowerThird && (layout.lowerThirdBgOpacity ?? 0) > 0.01 ? `rgba(8, 10, 15, ${layout.lowerThirdBgOpacity})` : "transparent"}
            style:border={screen.obsLowerThird && (layout.lowerThirdBgOpacity ?? 0) > 0.01 ? `1px solid rgba(255, 255, 255, ${Math.min(0.16, (layout.lowerThirdBgOpacity ?? 0) * 0.22)})` : "none"}
            style:box-shadow={screen.obsLowerThird && (layout.lowerThirdBgOpacity ?? 0) > 0.01 ? "0 12px 32px rgba(0, 0, 0, 0.45)" : "none"}
            style:border-radius={screen.obsLowerThird ? `${layout.lowerThirdRadiusPx}px` : undefined}
            style:text-shadow={obsTypo.textShadow}
            style:-webkit-text-stroke={(layout.lowerThirdOutlinePx ?? 4) > 0 ? `${Math.round((layout.lowerThirdOutlinePx ?? 4) * 1.15)}px rgba(0, 0, 0, 0.94)` : "0px transparent"}
            style:font-family={obsTypo.fontCss}
            style:font-weight={obsTypo.fontWeight}
            style:color={obsTypo.textColor}
            style:text-transform={obsTypo.uppercase ? "uppercase" : "none"}
          >
            <div bind:this={lyricInnerEl} class="obs-lyric-inner" style:font-size="{activeFontPx}px">
              {#if liveItem?.title && liveItem.kind === "scripture"}
                <span class="ref-chip">{liveItem.title}</span>
              {/if}
              <span class="lyric-lines">{displayText}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  {/if}
  </div>

  {#if screen.obsShowMedia && logoUrl}
    <div class="obs-full-media obs-logo-fade" class:has-bg={logoIsVideo} class:is-on={mode === "logo"} style:transition={obsLogoTx}>
      {#if logoIsVideo}
        {#key logoUrl}
          <video class="obs-full-video" src={logoUrl} autoplay loop muted playsinline preload="auto" onloadedmetadata={(e) => { e.currentTarget.muted = true; e.currentTarget.volume = 0; }} onvolumechange={(e) => { if (!e.currentTarget.muted || e.currentTarget.volume !== 0) { e.currentTarget.muted = true; e.currentTarget.volume = 0; } }}><track kind="captions" /></video>
        {/key}
      {:else}
        <img class="obs-logo" src={logoUrl} alt="Church Logo" />
      {/if}
    </div>
  {/if}

  <PropsOverlayLayer {snapshot} {screen} zIndex={25} />

  {#if overlayWidgets.length > 0 && mode !== "blackout"}
    <div class="obs-overlay-center">
      <div class="obs-virtual-1280" style:transform="scale({overlayScale})">
        {#each overlayWidgets as widget (widget.id)}
          <div class="obs-w-slot" style:left="{widget.xPct}%" style:top="{widget.yPct}%" style:width="{widget.wPct}%" style:height="{widget.hPct}%">
            <StageWidgetContent {widget} {snapshot} {screen} {nowMs} />
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .obs-stage { position: relative; width: 100vw; height: 100vh; overflow: hidden; user-select: none; }
  .obs-full-media, .obs-full-video, .obs-scrim, .obs-fade-wrap, .obs-text-fade { position: absolute; inset: 0; width: 100%; height: 100%; }
  .obs-fade-wrap, .obs-text-fade, .obs-logo-fade { pointer-events: none; will-change: opacity; }
  .obs-logo-fade { opacity: 0; z-index: 20; }
  .obs-logo-fade.is-on { opacity: 1; }
  .obs-full-media { display: flex; align-items: center; justify-content: center; background: transparent; }
  .obs-full-media.has-bg { background: #000000; }
  .obs-full-video { background: #000000; }
  .obs-scrim { background: radial-gradient(circle at center, rgba(0,0,0,0.45) 0%, #000 100%); pointer-events: none; }
  .obs-full-video, .obs-full-img { width: 100%; height: 100%; object-fit: contain; }
  .obs-logo { max-width: 58%; max-height: 58%; object-fit: contain; }
  .obs-text-zone { position: absolute; inset: 0; box-sizing: border-box; display: flex; align-items: center; justify-content: center; padding: 4.5% 6%; }
  .obs-text-zone.lower { align-items: flex-end; padding: 3.5% 5%; }
  .obs-lyric { max-width: 92%; text-align: center; line-height: 1.24; white-space: pre-line; text-shadow: 0 3px 14px rgba(0, 0, 0, 0.96), 0 1px 4px rgba(0, 0, 0, 0.98); -webkit-text-stroke: 1px rgba(0, 0, 0, 0.72); paint-order: stroke fill; }
  .obs-lyric.clean-sub { line-height: 1.28; }
  .obs-lyric.lower-bar { width: min(1160px, 100%); padding: 14px 36px; box-sizing: border-box; display: flex; align-items: center; justify-content: center; overflow: hidden; border-radius: 10px; paint-order: stroke fill; }
  .obs-lyric-inner { width: 100%; }
  .obs-overlay-center { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; pointer-events: none; }
  .obs-virtual-1280 { position: relative; width: 1280px; height: 720px; flex-shrink: 0; transform-origin: center center; }
  .obs-w-slot { position: absolute; }
  .ref-chip { display: block; font-size: 0.48em; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: #93c5fd; margin-bottom: 4px; }
</style>
