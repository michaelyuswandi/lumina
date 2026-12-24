<script lang="ts">
  import { onMount } from "svelte";
  import { api, findLogoAsset, isTauriRuntime, isVideoAsset, mediaUrl, onProjectionUpdated } from "../../lib/ipc";
  import { computeFadeEnvelope, computeMediaFraming } from "../../lib/mediaFraming";
  import { resolveScreenLayout } from "../../lib/stagePresets";
  import { resolveItemStyle } from "../../lib/style";
  import type { OutputScreen, ProjectionSnapshot, SliceRegion } from "../../lib/types";
  import { emitVideoClock, listenVideoClock, snapVideoDrift } from "../../lib/videoClock";
  import OverrideOverlay from "./OverrideOverlay.svelte";
  import PropsOverlayLayer from "./PropsOverlayLayer.svelte";
  import StageCanvas from "./StageCanvas.svelte";

  interface Props {
    snapshot?: ProjectionSnapshot | null;
    screen?: OutputScreen | null;
  }

  let { snapshot: externalSnapshot = undefined, screen = null }: Props = $props();

  let internalSnapshot = $state<ProjectionSnapshot | null>(null);
  let snapshot = $derived(externalSnapshot !== undefined ? externalSnapshot : internalSnapshot);
  let clipVideoEl = $state<HTMLVideoElement | null>(null);
  let lastSeekNonce = $state(0);
  let lastProgressPushAt = 0;
  let clipError = $state(false);
  $effect(() => { clipUrl; clipError = false; });

  const pushOutProgress = (el: HTMLVideoElement, animateAudio: boolean, force = false) => {
    if (!animateAudio || !isTauriRuntime || !isPrimaryAudioScreen) return;
    const now = performance.now();
    if (!force && now - lastProgressPushAt < 1400) return;
    lastProgressPushAt = now;
    void api.reportVideoProgress(el.currentTime || 0, Number.isFinite(el.duration) ? el.duration : 0).catch(() => {});
  };

  let liveItem = $derived(snapshot?.live.item ?? null);
  let liveSlide = $derived(
    liveItem ? (liveItem.slides[snapshot?.live.slideIndex ?? 0] ?? null) : null,
  );
  let layout = $derived(screen ? resolveScreenLayout(screen) : null);
  let mode = $derived(
    screen && !screen.followOverrides ? "live" : (snapshot?.overrideMode ?? "live"),
  );
  let canvasWidth = $derived(screen?.canvasWidth ?? 1280);
  let canvasHeight = $derived(screen?.canvasHeight ?? 720);
  let contentMode = $derived(screen?.contentMode ?? "full");
  let packMode = $derived(screen?.packMode ?? "none");
  let sliceRegion = $derived(screen?.sliceRegion ?? null);
  let isVideoClip = $derived(liveItem?.kind === "video" && Boolean(liveItem.clipMediaId));
  let clipUrl = $derived(isVideoClip ? mediaUrl(liveItem?.clipMediaId) : null);
  let clipMeta = $derived(
    liveItem?.clipMediaId ? (snapshot?.audioMeta?.[liveItem.clipMediaId] ?? undefined) : undefined,
  );
  let clipFraming = $derived(computeMediaFraming(clipMeta, "contain"));

  let resolvedStyle = $derived.by(() => {
    if (!snapshot) return null;
    const base = resolveItemStyle(liveItem, snapshot, liveSlide);
    const scale = (screen?.fontScalePct ?? 100) / 100;
    return scale === 1 ? base : { ...base, fontSizePx: Math.round(base.fontSizePx * scale) };
  });

  let primaryAudioScreenId = $derived(
    snapshot?.screens.find((s) => s.enabled && s.transport === "display" && s.role === "main")?.id ??
      screen?.id ??
      null,
  );
  let isPrimaryAudioScreen = $derived(!screen || screen.id === primaryAudioScreenId);

  const STRIP3_SLICES: SliceRegion[] = [
    { xPct: 0, yPct: 0, wPct: 33.3333, hPct: 100 },
    { xPct: 33.3333, yPct: 0, wPct: 33.3333, hPct: 100 },
    { xPct: 66.6667, yPct: 0, wPct: 33.3333, hPct: 100 },
  ];

  $effect(() => {
    const el = clipVideoEl;
    const vt = snapshot?.videoTransport;
    if (!el || !vt || !isVideoClip) return;

    el.muted = !isTauriRuntime || !isPrimaryAudioScreen || vt.muted || mode === "blackout";
    el.loop = vt.looping;
    el.playbackRate = clipMeta?.playbackRate ?? vt.playbackRate ?? 1.0;

    if (vt.seekNonce !== lastSeekNonce) {
      lastSeekNonce = vt.seekNonce;
      if (el.readyState >= 1) el.currentTime = vt.seekSeconds;
    }

    if (vt.playing && (mode === "live" || mode === "clearText")) {
      void el.play().catch(() => {});
    } else {
      el.pause();
    }
  });

  onMount(() => {
    const unlistenClock = listenVideoClock((p) => {
      const el = clipVideoEl;
      if (!el || !isVideoClip || p.mediaId !== liveItem?.clipMediaId) return;
      if (!isPrimaryAudioScreen && p.source === "output") snapVideoDrift(el, p.currentTime, 0.35);
      else if (p.source === "operator" && el.currentTime < 0.6 && p.currentTime > 1.0) snapVideoDrift(el, p.currentTime, 0.5);
    });
    if (externalSnapshot !== undefined) return () => unlistenClock();
    let unlisten: (() => void) | undefined;
    void (async () => {
      internalSnapshot = await api.getSnapshot();
      unlisten = await onProjectionUpdated(
        (next) => {
          internalSnapshot = next;
        },
        () => internalSnapshot,
      );
    })();
    return () => { unlistenClock(); unlisten?.(); };
  });
</script>

{#snippet renderStageContent(animateAudio: boolean)}
  {#if isVideoClip && clipUrl && contentMode !== "lyricsBg"}
    {@const la = snapshot ? findLogoAsset(snapshot.media, snapshot.logoMediaId) : null}
    {#key clipUrl}
    <video
      bind:this={clipVideoEl}
      class="clip-video"
      src={clipUrl}
      autoplay
      muted={!animateAudio || !isTauriRuntime || !isPrimaryAudioScreen || (snapshot?.videoTransport.muted ?? false)}
      playsinline
      preload="auto"
      style:object-fit={clipFraming.objectFit}
      style:object-position={clipFraming.objectPosition}
      style:transform={clipFraming.transform}
      style:clip-path={clipFraming.clipPath}
      onerror={() => { clipError = true; }}
      onloadedmetadata={(e) => {
        const el = e.currentTarget;
        clipError = false;
        el.playbackRate = clipMeta?.playbackRate ?? snapshot?.videoTransport.playbackRate ?? 1.0;
        const tIn = clipMeta?.trimStartSec ?? 0;
        const target = Math.max(tIn, snapshot?.videoTransport.seekSeconds ?? 0);
        if (target > 0.05 && Math.abs(el.currentTime - target) > 0.15) el.currentTime = target;
        pushOutProgress(el, animateAudio, true);
      }}
      oncanplay={(e) => {
        const el = e.currentTarget;
        if (snapshot?.videoTransport.playing && (mode === "live" || mode === "clearText")) void el.play().catch(() => {});
      }}
      ontimeupdate={(e) => {
        if (!animateAudio) return;
        const el = e.currentTarget;
        pushOutProgress(el, animateAudio, false);
        const vt = snapshot?.videoTransport;
        const tIn = clipMeta?.trimStartSec ?? 0;
        const tOut = clipMeta?.trimEndSec ?? 0;
        const effOut = tOut > tIn + 0.1 ? tOut : (el.duration || 0);
        if (vt) {
          const env = computeFadeEnvelope(el.currentTime, tIn, effOut, clipMeta?.fadeInMs ?? 0, clipMeta?.fadeOutMs ?? 0);
          el.volume = Math.max(0, Math.min(1, vt.volume * env));
          if (vt.playing && !el.paused) emitVideoClock("output", liveItem?.clipMediaId, el.currentTime);
        }
        if (tOut > tIn + 0.1 && el.currentTime >= tOut && !el.paused) {
          if (vt?.looping) el.currentTime = tIn;
          else if (isTauriRuntime && isPrimaryAudioScreen) void api.controlVideo({ playing: false });
          else el.pause();
        }
      }}
      onended={() => {
        if (animateAudio && isTauriRuntime && isPrimaryAudioScreen && !snapshot?.videoTransport.looping) {
          void api.controlVideo({ playing: false });
        }
      }}
    >
      <track kind="captions" />
    </video>
    {/key}
    {#if clipFraming.overlayBackground && !clipError}
      <div class="clip-overlay" style:background={clipFraming.overlayBackground} style:opacity={clipFraming.overlayOpacity}></div>
    {/if}
    <OverrideOverlay {mode} logoUrl={la ? mediaUrl(la.id) : null} logoIsVideo={isVideoAsset(la)} overrideFadeMs={snapshot?.overrideFadeMs ?? 600} />
  {:else if resolvedStyle && snapshot}
    <StageCanvas
      style={resolvedStyle}
      text={liveSlide?.lines ?? ""}
      {mode}
      logoMediaId={snapshot.logoMediaId}
      logoAsset={findLogoAsset(snapshot.media, snapshot.logoMediaId)}
      allow3d={true}
      item={liveItem}
      slide={liveSlide}
      transitions={snapshot.transitions ?? null}
      mediaMeta={snapshot.audioMeta ?? {}}
      revealStep={snapshot.live.revealStep ?? 0}
      animateMotion={true}
      webPort={snapshot.webServer?.port ?? 4242}
      htmlNav={snapshot.htmlNav ?? null}
      {canvasWidth}
      {canvasHeight} {contentMode} pauseWhenHidden={false}
      overrideFadeMs={snapshot.overrideFadeMs ?? 600} clearTextFadeMs={snapshot.clearTextFadeMs ?? 300}
    />
  {/if}
{/snippet}

{#snippet renderSlice(s: SliceRegion, animateAudio: boolean)}
  <div
    class="slice-viewport"
    style:width="{(100 / Math.max(5, s.wPct)) * 100}%"
    style:height="{(100 / Math.max(5, s.hPct)) * 100}%"
    style:transform="translate(-{s.xPct}%, -{s.yPct}%)"
  >
    {@render renderStageContent(animateAudio)}
  </div>
{/snippet}

<div class="output-stage" style:background={layout?.bgColor || "#000000"}>
  <div
    class="safe-box"
    style:top="{layout?.safeTopPct ?? 0}%"
    style:right="{layout?.safeRightPct ?? 0}%"
    style:bottom="{layout?.safeBottomPct ?? 0}%"
    style:left="{layout?.safeLeftPct ?? 0}%"
  >
    {#if packMode === "strip3"}
      <div class="pack-strip3">
        {#each STRIP3_SLICES as sl, i (i)}
          <div class="pack-cell">{@render renderSlice(sl, i === 0)}</div>
        {/each}
      </div>
    {:else if packMode === "quad4"}
      <div class="pack-quad4">
        {#each STRIP3_SLICES as sl, i (i)}
          <div class="pack-cell">{@render renderSlice(sl, i === 0)}</div>
        {/each}
        <div class="pack-cell pack-empty"></div>
      </div>
    {:else if sliceRegion}
      {@render renderSlice(sliceRegion, true)}
    {:else}
      {@render renderStageContent(true)}
    {/if}
    {#if snapshot}
      <PropsOverlayLayer {snapshot} {screen} zIndex={30} />
    {/if}
  </div>
</div>

<style>
  .output-stage {
    position: relative;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background: #000000;
    cursor: none;
    user-select: none;
  }
  .safe-box {
    position: absolute;
    overflow: hidden;
  }
  .slice-viewport {
    position: absolute;
    top: 0;
    left: 0;
  }
  .pack-strip3 {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-rows: repeat(3, 1fr);
  }
  .pack-quad4 {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-template-rows: 1fr 1fr;
  }
  .pack-cell {
    position: relative;
    overflow: hidden;
  }
  .pack-empty {
    background: #000000;
  }
  .clip-video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    background: #000000;
  }
  .clip-overlay {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
</style>
