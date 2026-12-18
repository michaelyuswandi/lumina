<script lang="ts">
  import { untrack } from "svelte";
  import { mediaUrl } from "../../lib/ipc";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import LiveCameraVideo from "../../components/LiveCameraVideo.svelte";
  import LiveStreamPlayer from "../../components/LiveStreamPlayer.svelte";
  import { acquireLiveStream, isPhoneCamUri, isStreamBackedLiveInput, parseCameraUri, releaseLiveStream } from "../../lib/split";
  import { presetBgStyle } from "../../lib/style";
  import type { AudioTrackMeta, BgFitMode, HtmlNavState, MediaAsset, MotionTransitionKind } from "../../lib/types";
  import HtmlStageFrame from "./HtmlStageFrame.svelte";
  import ShaderBgCanvas from "./ShaderBgCanvas.svelte";

  interface Props {
    asset: MediaAsset | null;
    preset: string;
    hidden: boolean;
    transitionMs?: number;
    transitionKind?: MotionTransitionKind;
    bgFit?: BgFitMode;
    bgBlurPx?: number;
    bgPlaybackRate?: number;
    webPort?: number;
    mediaMeta?: Record<string, AudioTrackMeta>;
    htmlNav?: HtmlNavState | null;
    htmlInteractive?: boolean;
    htmlMirrorClicks?: boolean;
    onHtmlMirrorClick?: (xPct: number, yPct: number) => void;
    canvasWidth?: number;
    canvasHeight?: number;
    shaderMaxWidth?: number;
    shaderFps?: number;
    pauseWhenHidden?: boolean;
    onMediaReady?: (el: HTMLVideoElement | null) => void;
  }

  let {
    asset, preset, hidden, transitionMs = 1000, transitionKind = "crossfade", bgFit = "cover",
    bgBlurPx = 0, bgPlaybackRate = 1.0, webPort = 4242, mediaMeta = {},
    htmlNav = null, htmlInteractive = false, htmlMirrorClicks = false, onHtmlMirrorClick = undefined,
    canvasWidth = 1280, canvasHeight = 720, shaderMaxWidth = 1280, shaderFps = 60, pauseWhenHidden = true, onMediaReady = undefined,
  }: Props = $props();

  interface DeckSlot { asset: MediaAsset | null; preset: string; }

  const isVideoAsset = (a: MediaAsset | null) => Boolean(a && a.kind !== "liveInput" && (a.kind === "bgVideo" || a.kind === "clipVideo" || a.mime.startsWith("video/")));
  const isImageAsset = (a: MediaAsset | null) => Boolean(a && a.kind !== "liveInput" && !a.mime.startsWith("video/") && (a.kind === "bgImage" || a.kind === "logo" || a.mime.startsWith("image/")));
  const isCamLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && (a.path.startsWith("live://camera/") || a.path === "live://screen"));
  const isPhoneLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && isPhoneCamUri(a.path));
  const isHtmlLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && a.path.startsWith("live://html/"));
  const isMjpegLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && isStreamBackedLiveInput(a.path));

  let activeSlot = $state<"a" | "b">("a");
  let slotA = $state<DeckSlot>({ asset: null, preset: "slate-amber" });
  let slotB = $state<DeckSlot>({ asset: null, preset: "slate-amber" });
  let activeShaderPreset = $state("");
  let lastKey = $state("");
  let videoEls = $state<{ a: HTMLVideoElement | null; b: HTMLVideoElement | null }>({ a: null, b: null });
  let liveEls = $state<{ a: HTMLVideoElement | null; b: HTMLVideoElement | null }>({ a: null, b: null });
  let corsFailedUrl = $state<string | null>(null);
  let releaseTimer: ReturnType<typeof setTimeout> | null = null;

  $effect(() => {
    const key = `${asset?.id ?? ""}|${asset?.path ?? ""}|${preset}`;
    if (key === untrack(() => lastKey)) return;
    lastKey = key;
    if (releaseTimer) { clearTimeout(releaseTimer); releaseTimer = null; }
    const isShader = !asset && preset.startsWith("shader:");
    if (isShader) activeShaderPreset = preset;

    const current = untrack(() => activeSlot);
    const nextSlot = current === "a" ? "b" : "a";
    if (nextSlot === "a") slotA = isShader ? { asset: null, preset: "" } : { asset, preset };
    else slotB = isShader ? { asset: null, preset: "" } : { asset, preset };
    activeSlot = nextSlot;
    const fadeMs = untrack(() => (transitionKind === "cut" ? 0 : transitionMs));
    releaseTimer = setTimeout(() => {
      releaseTimer = null;
      if (current === "a") slotA = { asset: null, preset: "" };
      else slotB = { asset: null, preset: "" };
      if (!isShader) activeShaderPreset = "";
    }, Math.max(120, fadeMs + 100));
  });

  $effect(() => () => { if (releaseTimer) { clearTimeout(releaseTimer); releaseTimer = null; } });

  $effect(() => {
    const baseRate = bgPlaybackRate || 1.0;
    for (const slotId of ["a", "b"] as const) {
      const el = videoEls[slotId];
      if (!el) continue;
      const slotAsset = slotId === "a" ? slotA.asset : slotB.asset;
      const m = slotAsset ? mediaMeta[slotAsset.id] : undefined;
      el.playbackRate = m?.playbackRate ?? baseRate;
      if (hidden || activeSlot !== slotId) el.pause();
      else void el.play().catch(() => {});
    }
    const activeEl = !hidden ? (videoEls[activeSlot] ?? liveEls[activeSlot] ?? null) : null;
    onMediaReady?.(activeEl);
  });

  $effect(() => {
    const activeData = activeSlot === "a" ? slotA.asset : slotB.asset;
    const el = liveEls[activeSlot];
    if (!activeData || !isCamLive(activeData) || !el) return;
    const uri = activeData.path;
    let cancelled = false;
    let acquired = false;
    void acquireLiveStream(uri).then((stream) => {
      if (cancelled || !stream) { if (stream) releaseLiveStream(uri); return; }
      acquired = true;
      el.srcObject = stream;
      void el.play().catch(() => {});
    });
    return () => {
      cancelled = true;
      el.srcObject = null;
      if (acquired) releaseLiveStream(uri);
    };
  });
</script>

<div class="deck-wrap" class:hidden style:--tx-ms="{transitionKind === 'cut' ? 0 : transitionMs}ms">
  {#if activeShaderPreset}
    <div
      class="shader-bg-slot"
      style:filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
      style:transform={bgBlurPx > 0 ? "scale(1.04)" : undefined}
    >
      <ShaderBgCanvas
        preset={activeShaderPreset}
        {hidden}
        transitionMs={transitionKind === "cut" ? 0 : transitionMs}
        maxWidth={shaderMaxWidth}
        targetFps={shaderFps}
        {pauseWhenHidden}
      />
    </div>
  {/if}
  {#each [{ id: "a" as const, data: slotA }, { id: "b" as const, data: slotB }] as slot (slot.id)}
    {@const isActive = activeSlot === slot.id}
    {@const a = slot.data.asset}
    {@const url = mediaUrl(a?.id)}
    {@const aMeta = a ? mediaMeta[a.id] : undefined}
    {@const extraScale = bgBlurPx > 0 && (aMeta?.scaleMode ?? bgFit) === "cover" ? 1.04 : 1}
    {@const frm = computeMediaFraming(aMeta, bgFit, extraScale)}
    <div
      class="deck-layer bg-tx-{transitionKind} bg-preset-{slot.data.preset}"
      class:visible={isActive}
      class:interactive={isActive && htmlInteractive}
      style:background={presetBgStyle(slot.data.preset)}
    >
      {#if a && isPhoneLive(a)}
        <LiveCameraVideo
          uri={a.path}
          {webPort}
          muted={hidden || !isActive}
          objectFit={bgFit}
          filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
          transform={bgBlurPx > 0 && bgFit === "cover" ? "scale(1.04)" : undefined}
        />
      {:else if a && isCamLive(a)}
        <video
          bind:this={liveEls[slot.id]}
          class="bg-media"
          autoplay
          muted={hidden || !isActive || !parseCameraUri(a.path).audio}
          playsinline
          style:object-fit={bgFit}
          style:filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
          style:transform={bgBlurPx > 0 && bgFit === "cover" ? "scale(1.04)" : undefined}
        ></video>
      {:else if a && isHtmlLive(a)}
        <HtmlStageFrame
          asset={a}
          {webPort}
          htmlNav={isActive ? htmlNav : null}
          interactive={isActive && htmlInteractive}
          mirrorClicks={isActive && htmlMirrorClicks}
          onMirrorClick={onHtmlMirrorClick}
          blurPx={bgBlurPx}
          {canvasWidth}
          {canvasHeight}
        />
      {:else if a && isMjpegLive(a)}
        <LiveStreamPlayer
          mediaId={a.id}
          path={a.path}
          {webPort}
          muted={hidden || !isActive}
          objectFit={bgFit}
          filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
          transform={bgBlurPx > 0 && bgFit === "cover" ? "scale(1.04)" : undefined}
        />
      {:else if a && url && isVideoAsset(a)}
        {#key `${url}|${corsFailedUrl === url}`}
          <video
            bind:this={videoEls[slot.id]}
            class="bg-media"
            src={url}
            crossorigin={corsFailedUrl === url ? undefined : "anonymous"}
            autoplay loop muted playsinline preload="auto"
            style:object-fit={frm.objectFit}
            style:object-position={frm.objectPosition}
            style:clip-path={frm.clipPath}
            style:filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
            style:transform={frm.transform}
            onerror={() => { if (corsFailedUrl !== url) corsFailedUrl = url; }}
            onloadedmetadata={(e) => {
              const tIn = aMeta?.trimStartSec ?? 0;
              if (tIn > 0.05) e.currentTarget.currentTime = tIn;
            }}
            ontimeupdate={(e) => {
              const tIn = aMeta?.trimStartSec ?? 0;
              const tOut = aMeta?.trimEndSec ?? 0;
              if (tOut > tIn + 0.1 && e.currentTarget.currentTime >= tOut) {
                e.currentTarget.currentTime = tIn;
              }
            }}
            oncanplay={(e) => {
              e.currentTarget.playbackRate = aMeta?.playbackRate ?? bgPlaybackRate ?? 1.0;
              if (!hidden && activeSlot === slot.id) void e.currentTarget.play().catch(() => {});
            }}
          ></video>
        {/key}
      {:else if a && url && isImageAsset(a)}
        <img
          class="bg-media"
          src={url}
          alt=""
          style:object-fit={frm.objectFit}
          style:object-position={frm.objectPosition}
          style:clip-path={frm.clipPath}
          style:filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
          style:transform={frm.transform}
        />
      {/if}
      {#if frm.overlayBackground}
        <div
          class="bg-overlay"
          style:background={frm.overlayBackground}
          style:opacity={frm.overlayOpacity}
        ></div>
      {/if}
    </div>
  {/each}
</div>

<style>
  .deck-wrap, .deck-layer, .shader-bg-slot, .bg-media, .bg-overlay { position: absolute; inset: 0; width: 100%; height: 100%; }
  .shader-bg-slot { z-index: 0; pointer-events: none; }
  .bg-overlay { pointer-events: none; }
  .deck-wrap { transition: opacity var(--tx-ms, 220ms) ease; }
  .deck-wrap.hidden { opacity: 0; }
  .deck-layer {
    z-index: 1;
    opacity: 0;
    transition: opacity var(--tx-ms, 1000ms) ease, filter var(--tx-ms, 1000ms) ease, transform var(--tx-ms, 1000ms) cubic-bezier(0.16, 1, 0.3, 1);
    pointer-events: none;
    overflow: hidden;
  }
  .deck-layer.bg-tx-cut { transition: none; }
  .deck-layer.bg-tx-blurFade { filter: blur(14px); }
  .deck-layer.bg-tx-blurFade.visible { filter: blur(0px); }
  .deck-layer.bg-tx-zoom { transform: scale(1.06); }
  .deck-layer.bg-tx-zoom.visible { transform: scale(1); }
  .deck-layer.visible { opacity: 1; z-index: 2; }
  .deck-layer.visible.interactive { pointer-events: auto; }
  .bg-media { object-fit: cover; }
  .live-iframe { border: none; pointer-events: none; background: transparent; }
</style>
