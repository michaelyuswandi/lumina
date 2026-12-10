<script lang="ts">
  import { untrack } from "svelte";
  import { mediaUrl } from "../../lib/ipc";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import { acquireLiveStream, releaseLiveStream, resolveLiveHttpBase } from "../../lib/split";
  import { presetBgStyle } from "../../lib/style";
  import type { AudioTrackMeta, BgFitMode, HtmlNavState, MediaAsset } from "../../lib/types";
  import HtmlStageFrame from "./HtmlStageFrame.svelte";
  import ShaderBgCanvas from "./ShaderBgCanvas.svelte";

  interface Props {
    asset: MediaAsset | null;
    preset: string;
    hidden: boolean;
    transitionMs?: number;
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
    onMediaReady?: (el: HTMLVideoElement | null) => void;
  }

  let {
    asset, preset, hidden, transitionMs = 240, bgFit = "cover",
    bgBlurPx = 0, bgPlaybackRate = 1.0, webPort = 4242, mediaMeta = {},
    htmlNav = null, htmlInteractive = false, htmlMirrorClicks = false, onHtmlMirrorClick = undefined,
    canvasWidth = 1280, canvasHeight = 720, onMediaReady = undefined,
  }: Props = $props();

  interface DeckSlot { asset: MediaAsset | null; preset: string; }

  const isVideoAsset = (a: MediaAsset | null) => Boolean(a && (a.kind === "bgVideo" || a.kind === "clipVideo" || a.mime.startsWith("video/")));
  const isImageAsset = (a: MediaAsset | null) => Boolean(a && (a.kind === "bgImage" || a.kind === "logo" || a.mime.startsWith("image/")));
  const isCamLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && (a.path.startsWith("live://camera/") || a.path === "live://screen"));
  const isHtmlLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && a.path.startsWith("live://html/"));
  const isMjpegLive = (a: MediaAsset | null) => Boolean(a?.kind === "liveInput" && (a.path.startsWith("live://stream/") || a.path.startsWith("live://rtmp-listen/") || a.path.startsWith("live://ndi/")));

  let activeSlot = $state<"a" | "b">("a");
  let slotA = $state<DeckSlot>({ asset: null, preset: "slate-amber" });
  let slotB = $state<DeckSlot>({ asset: null, preset: "slate-amber" });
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
    const current = untrack(() => activeSlot);
    const nextSlot = current === "a" ? "b" : "a";
    if (nextSlot === "a") slotA = { asset, preset };
    else slotB = { asset, preset };
    activeSlot = nextSlot;
    const fadeMs = untrack(() => transitionMs);
    releaseTimer = setTimeout(() => {
      releaseTimer = null;
      if (current === "a") slotA = { asset: null, preset: "slate-amber" };
      else slotB = { asset: null, preset: "slate-amber" };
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

<div class="deck-wrap" class:hidden style:--tx-ms="{transitionMs}ms">
  {#each [{ id: "a" as const, data: slotA }, { id: "b" as const, data: slotB }] as slot (slot.id)}
    {@const isActive = activeSlot === slot.id}
    {@const a = slot.data.asset}
    {@const url = mediaUrl(a?.id)}
    {@const aMeta = a ? mediaMeta[a.id] : undefined}
    {@const extraScale = bgBlurPx > 0 && (aMeta?.scaleMode ?? bgFit) === "cover" ? 1.04 : 1}
    {@const frm = computeMediaFraming(aMeta, bgFit, extraScale)}
    <div
      class="deck-layer bg-preset-{slot.data.preset}"
      class:visible={isActive}
      class:interactive={isActive && htmlInteractive}
      style:background={presetBgStyle(slot.data.preset)}
    >
      {#if a && isCamLive(a)}
        <video
          bind:this={liveEls[slot.id]}
          class="bg-media"
          autoplay muted playsinline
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
        <img
          class="bg-media"
          src="{resolveLiveHttpBase(webPort)}/api/live-stream/{a.id}"
          alt=""
          style:object-fit={bgFit}
          style:filter={bgBlurPx > 0 ? `blur(${bgBlurPx}px)` : undefined}
          style:transform={bgBlurPx > 0 && bgFit === "cover" ? "scale(1.04)" : undefined}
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
      {:else if !a && slot.data.preset.startsWith("shader:")}
        <ShaderBgCanvas preset={slot.data.preset} hidden={hidden || !isActive} />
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
  .deck-wrap, .deck-layer, .bg-media, .bg-overlay { position: absolute; inset: 0; width: 100%; height: 100%; }
  .bg-overlay { pointer-events: none; }
  .deck-wrap { transition: opacity var(--tx-ms, 220ms) ease; }
  .deck-wrap.hidden { opacity: 0; }
  .deck-layer { opacity: 0; transition: opacity var(--tx-ms, 240ms) ease; pointer-events: none; overflow: hidden; }
  .deck-layer.visible { opacity: 1; }
  .deck-layer.visible.interactive { pointer-events: auto; }
  .bg-media { object-fit: cover; }
  .live-iframe { border: none; pointer-events: none; background: transparent; }
</style>
