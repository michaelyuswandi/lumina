<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { dropZone } from "../../lib/drag";
  import { findItemHtmlAsset, listenHtmlMeta, type HtmlNavState } from "../../lib/htmlBridge";
  import { mediaUrl } from "../../lib/ipc";
  import { resolveVideoDramaSync, setVideoDramaSync } from "../../lib/luxoraApi";
  import { computeMediaFraming } from "../../lib/mediaFraming";
  import { presentationApi } from "../../lib/presentationApi";
  import { resolveItemStyle } from "../../lib/style";
  import { isSlideSentToStream, maxRevealStep, type ActionMacro, type PresentationItem, type ProjectionSnapshot, type SlideTheme } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";
  import ObsView from "../screens/ObsView.svelte";
  import StageView from "../stage/StageView.svelte";
  import HtmlWebControlBar from "./HtmlWebControlBar.svelte";
  import LiveMonitorVideo from "./LiveMonitorVideo.svelte";
  import RightBottomDrawer from "./RightBottomDrawer.svelte";
  import VideoTransportBar from "./VideoTransportBar.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    previewItem: PresentationItem | null;
    previewVideoSeconds?: number | null;
    onGoLive: () => void;
    onStepLive: (delta: number, wrap?: boolean) => void;
    onUpdateTheme: (theme: SlideTheme) => void;
    onOpenTemplates: () => void;
    onOpenSettings: () => void;
    onOpenLuxoraSettings?: () => void;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onSetPreviewBg: (mediaId: string) => void;
    onSetPreviewBgPreset?: (preset: string) => void;
    onSetPreviewTemplate: (templateId: string) => void;
    onControlVideo: (opts: { playing?: boolean; looping?: boolean; muted?: boolean; volume?: number; seekSeconds?: number; playbackRate?: number }) => void;
    onExecuteMacro: (macroId: string) => void;
    onSaveMacros: (macros: ActionMacro[]) => void;
    onResetMacros: () => void;
  }

  let {
    snapshot, previewItem, previewVideoSeconds = null, onGoLive, onStepLive, onUpdateTheme, onOpenTemplates, onOpenSettings, onOpenLuxoraSettings, onSnapshot,
    onSetPreviewBg, onSetPreviewBgPreset, onSetPreviewTemplate, onControlVideo, onExecuteMacro, onSaveMacros, onResetMacros,
  }: Props = $props();

  let previewDrop = $state(false);
  let autoAdvanceSec = $state<number>(0);
  let liveView = $state<"main" | "obs" | "stage">("main");
  let previewHtmlInteractive = $state(false);
  let previewHtmlMirror = $state(false);
  let previewHtmlCmd = $state<HtmlNavState | null>(null);
  let lastPreviewHtmlKey = $state("");
  let lastLiveHtmlSeq = $state(0);
  let lastReportedMeta = $state("");

  let liveItem = $derived(snapshot.live.item);
  let previewSlide = $derived(previewItem?.slides[snapshot.previewSlideIndex] ?? null);
  let liveSlide = $derived(liveItem?.slides[snapshot.live.slideIndex] ?? null);
  let previewHtmlAsset = $derived(findItemHtmlAsset(previewItem, snapshot.previewSlideIndex, snapshot.media));
  let liveHtmlAsset = $derived(findItemHtmlAsset(liveItem, snapshot.live.slideIndex, snapshot.media));
  let webPort = $derived(snapshot.webServer?.port ?? 4242);

  $effect(() => {
    const k = `${previewItem?.id ?? ""}|${previewHtmlAsset?.id ?? ""}`;
    if (k !== untrack(() => lastPreviewHtmlKey)) {
      lastPreviewHtmlKey = k;
      previewHtmlInteractive = false;
      previewHtmlMirror = false;
      previewHtmlCmd = null;
    }
  });

  $effect(() => {
    const nav = snapshot.htmlNav;
    if (!nav || nav.seq <= 0 || nav.seq === untrack(() => lastLiveHtmlSeq)) return;
    lastLiveHtmlSeq = nav.seq;
    if (previewItem?.id && previewItem.id === liveItem?.id) {
      previewHtmlCmd = { ...nav, seq: untrack(() => (previewHtmlCmd?.seq ?? 0) + 1) };
    }
  });

  onMount(() => listenHtmlMeta((m) => {
    if (!liveHtmlAsset || m.mediaId !== liveHtmlAsset.id) return;
    const key = `${m.mediaId}|${m.totalSlides}|${m.currentSlide}`;
    if (key === lastReportedMeta) return;
    lastReportedMeta = key;
    void presentationApi.reportHtmlDeckMeta(m.mediaId, m.totalSlides, m.currentSlide);
  }));
  let liveMaxStep = $derived(maxRevealStep(liveSlide));
  let liveStep = $derived(snapshot.live.revealStep ?? 0);
  let liveSentToStream = $derived(isSlideSentToStream(liveItem, liveSlide));
  let isLiveVideo = $derived(liveItem?.kind === "video");
  let obsScreen = $derived(snapshot.screens.find((s) => s.role === "obs") ?? null);
  let stageScreen = $derived(snapshot.screens.find((s) => s.role === "singer" || s.role === "backstage") ?? null);
  let mainActive = $derived(snapshot.outputOpen || snapshot.screens.some((s) => s.role === "main" && s.enabled));
  let obsActive = $derived(Boolean(obsScreen?.enabled));
  let stageActive = $derived(snapshot.stageOpen || Boolean(stageScreen?.enabled));

  let lastDeckLoopKey = $state("");
  $effect(() => {
    const key = `${liveItem?.id ?? ""}|${Boolean(liveItem?.loopEnabled)}|${liveItem?.loopIntervalSec ?? 8}`;
    if (key === untrack(() => lastDeckLoopKey)) return;
    lastDeckLoopKey = key;
    autoAdvanceSec = liveItem?.loopEnabled ? (liveItem.loopIntervalSec ?? 8) : 0;
  });

  $effect(() => {
    const baseSec = autoAdvanceSec;
    const slideSec = liveSlide?.durationSec ?? null;
    const sec = baseSec > 0 ? (slideSec && slideSec > 0 ? slideSec : baseSec) : 0;
    const count = liveItem?.slides.length ?? 0;
    const slideIdx = snapshot.live.slideIndex;
    const step = snapshot.live.revealStep ?? 0;
    if (sec <= 0 || isLiveVideo || (count <= 1 && liveMaxStep === 0) || snapshot.overrideMode !== "live") return;
    const id = setTimeout(() => onStepLive(1, true), sec * 1000);
    return () => clearTimeout(id);
    void slideIdx;
    void step;
  });

  let previewClipUrl = $derived(previewItem?.kind === "video" ? mediaUrl(previewItem.clipMediaId) : null);
  let liveClipUrl = $derived(isLiveVideo ? mediaUrl(liveItem?.clipMediaId) : null);
  let previewClipMeta = $derived(previewItem?.clipMediaId ? (snapshot.audioMeta?.[previewItem.clipMediaId] ?? undefined) : undefined);
  let liveClipMeta = $derived(liveItem?.clipMediaId ? (snapshot.audioMeta?.[liveItem.clipMediaId] ?? undefined) : undefined);
  let liveClipAsset = $derived(liveItem?.clipMediaId ? (snapshot.media.find((m) => m.id === liveItem.clipMediaId) ?? null) : null);
  let liveDramaSync = $derived(isLiveVideo ? resolveVideoDramaSync(snapshot, liveItem, liveClipMeta) : { enabled: false, autoArmed: false });
  let previewClipFraming = $derived(computeMediaFraming(previewClipMeta, "contain"));
  let previewVideoEl = $state<HTMLVideoElement | null>(null);
  let curTime = $state(0);
  let durTime = $state(0);

  $effect(() => {
    const el = previewVideoEl;
    const sec = previewVideoSeconds;
    if (!el || previewItem?.kind !== "video" || sec === null || !Number.isFinite(sec)) return;
    if (el.readyState >= 1 && Math.abs(el.currentTime - sec) > 0.12) el.currentTime = sec;
  });

  let previewStyle = $derived(resolveItemStyle(previewItem, snapshot, previewSlide));
  let liveStyle = $derived(resolveItemStyle(liveItem, snapshot, liveSlide));
</script>

<aside class="pane monitors-pane">
  <div class="monitors-scroll">
    <section class="monitor-block">
      <div class="pane-header">
        <span class="tally preview">PREVIEW</span>
        {#if previewItem}<span class="tabular">{snapshot.previewSlideIndex + 1} / {previewItem.slides.length}</span>{/if}
      </div>
      <div class="stage-pad">
        <div
          class="stage-box"
          class:drop-bg={previewDrop}
          role="region"
          aria-label="Preview Stage Drop Target"
          use:dropZone={{
            onOver: (p) => {
              if (previewItem && previewItem.kind !== "video" && previewItem.kind !== "presentation" && ((p.kind === "media" && p.category !== "audio") || p.kind === "template" || p.kind === "bgPreset")) { previewDrop = true; return true; }
              return false;
            },
            onLeave: () => { previewDrop = false; },
            onDrop: (p) => {
              previewDrop = false;
              if (!previewItem || previewItem.kind === "video" || previewItem.kind === "presentation") return;
              if (p.kind === "media" && p.category !== "audio") onSetPreviewBg(p.mediaId);
              else if (p.kind === "bgPreset") onSetPreviewBgPreset?.(p.preset);
              else if (p.kind === "template") onSetPreviewTemplate(p.templateId);
            },
          }}
        >
          {#if previewItem?.kind === "video" && previewClipUrl}
            <video
              bind:this={previewVideoEl} class="monitor-video" src={previewClipUrl} muted playsinline preload="metadata"
              style:object-fit={previewClipFraming.objectFit} style:object-position={previewClipFraming.objectPosition}
              style:transform={previewClipFraming.transform} style:clip-path={previewClipFraming.clipPath}
              onloadedmetadata={(e) => {
                const tIn = previewClipMeta?.trimStartSec ?? 0;
                const target = previewVideoSeconds !== null && previewVideoSeconds > 0.05 ? Math.max(tIn, previewVideoSeconds) : tIn;
                if (target > 0.05) e.currentTarget.currentTime = target;
              }}
            ></video>
            {#if previewClipFraming.overlayBackground}<div class="monitor-overlay" style:background={previewClipFraming.overlayBackground} style:opacity={previewClipFraming.overlayOpacity}></div>{/if}
          {:else if previewItem}
            <StageCanvas style={previewStyle} text={previewSlide?.lines ?? ""} item={previewItem} slide={previewSlide} transitions={snapshot.transitions ?? null} mediaMeta={snapshot.audioMeta ?? {}} revealStep={999} animateMotion={true} allow3d={true} {webPort} htmlNav={previewHtmlAsset ? (previewItem?.id === liveItem?.id ? (previewHtmlCmd ?? snapshot.htmlNav ?? null) : previewHtmlCmd) : null} htmlInteractive={Boolean(previewHtmlAsset && previewHtmlInteractive)} htmlMirrorClicks={Boolean(previewHtmlAsset && previewHtmlMirror)} onHtmlMirrorClick={(xPct, yPct) => void presentationApi.controlLiveHtml({ action: "clickPct", xPct, yPct })} />
          {:else}
            <div class="stage-empty">No preview</div>
          {/if}
        </div>
        {#if previewHtmlAsset}
          <HtmlWebControlBar asset={previewHtmlAsset} mode="preview" htmlNav={snapshot.htmlNav ?? null} interactive={previewHtmlInteractive} mirrorClicks={previewHtmlMirror} onToggleInteractive={() => (previewHtmlInteractive = !previewHtmlInteractive)} onToggleMirror={() => { previewHtmlMirror = !previewHtmlMirror; if (previewHtmlMirror) previewHtmlInteractive = true; }} onPreviewCmd={(action, extra) => { previewHtmlCmd = { seq: (previewHtmlCmd?.seq ?? 0) + 1, action, url: extra?.url ?? null, totalSlides: 0, currentSlide: 0, activeMediaId: previewHtmlAsset?.id ?? null, browserWindow: false }; }} />
        {/if}
        <div class="transport">
          <span class="item-name">{previewItem?.title ?? "—"}</span>
          <button class="btn go-live-btn" disabled={!previewItem} onclick={onGoLive}><Icon name="radio" size={12} /> Go Live <span class="kbd">⏎</span></button>
        </div>
      </div>
    </section>

    <section class="monitor-block section-sep">
      <div class="pane-header">
        <span class="tally live">LIVE • {snapshot.overrideMode === "live" ? "ON AIR" : snapshot.overrideMode.toUpperCase()}</span>
        <div class="live-hdr-right">
          {#if liveItem && !isLiveVideo && liveItem.slides.length > 1}
            <select class="auto-sel tabular" title="Auto-advance live slides" bind:value={autoAdvanceSec}>
              <option value={0}>Auto: Off</option><option value={5}>Auto: 5s</option><option value={8}>Auto: 8s</option><option value={12}>Auto: 12s</option><option value={20}>Auto: 20s</option>
            </select>
          {/if}
          {#if liveItem}<span class="tabular">{#if liveHtmlAsset && (snapshot.htmlNav?.totalSlides ?? 0) > 0}HTML {(snapshot.htmlNav?.currentSlide ?? 0) + 1}/{snapshot.htmlNav?.totalSlides}{:else}{snapshot.live.slideIndex + 1}/{liveItem.slides.length}{#if liveMaxStep > 0} • {liveStep}/{liveMaxStep}{/if}{/if}</span>{/if}
        </div>
      </div>
      <div class="stage-pad">
        <div class="stage-box" class:checker={liveView === "obs"} role="region" aria-label="Live Stage Monitor">
          {#if isLiveVideo && liveClipUrl && snapshot.overrideMode === "live"}
            <div class="live-video-layer" class:hidden-layer={liveView !== "main"}>
              <LiveMonitorVideo clipUrl={liveClipUrl} {liveItem} liveAsset={liveClipAsset} meta={liveClipMeta} transport={snapshot.videoTransport} overrideMode={snapshot.overrideMode} luxoraEnabled={Boolean(snapshot.luxoraConfig?.enabled)} luxoraPaused={Boolean(snapshot.luxoraConfig?.paused)} syncDramaTimecode={Boolean(snapshot.luxoraConfig?.syncDramaTimecode)} dramaSyncActive={liveDramaSync.enabled} onTime={(c, d) => { curTime = c; if (d > 0) durTime = d; }} />
            </div>
          {/if}
          {#if liveView === "obs" && obsScreen}
            <div class="mini-embed"><ObsView {snapshot} screen={obsScreen} syncTime={curTime} /></div>
            {#if !liveSentToStream && snapshot.overrideMode === "live"}<span class="room-only-pill">ROOM ONLY — HIDDEN ON STREAM</span>{/if}
          {:else if liveView === "stage" && stageScreen}
            <div class="mini-embed"><StageView {snapshot} screen={stageScreen} /></div>
          {:else if !(isLiveVideo && liveClipUrl && snapshot.overrideMode === "live")}
            <StageCanvas style={liveStyle} text={liveSlide?.lines ?? ""} mode={snapshot.overrideMode} logoMediaId={snapshot.logoMediaId} item={liveItem} slide={liveSlide} transitions={snapshot.transitions ?? null} mediaMeta={snapshot.audioMeta ?? {}} revealStep={liveStep} animateMotion={true} allow3d={true} {webPort} htmlNav={snapshot.htmlNav ?? null} />
          {/if}
          {#if liveHtmlAsset && snapshot.htmlNav?.browserWindow && snapshot.overrideMode === "live"}
            <span class="override-pill">BROWSER WINDOW ACTIVE</span>
          {/if}
          {#if snapshot.overrideMode !== "live"}
            <span class="override-pill">{snapshot.overrideMode === "blackout" ? "BLACKOUT • Esc" : snapshot.overrideMode === "clearText" ? "TEXT CLEARED • F2" : "LOGO • F3"}</span>
          {/if}
        </div>
        <div class="out-switcher" role="tablist" aria-label="Live Output Switcher">
          <button class="sw-pill" class:active={liveView === "main"} onclick={() => (liveView = "main")}><span class="dot" class:on={mainActive}></span>Main</button>
          {#if obsScreen}<button class="sw-pill" class:active={liveView === "obs"} onclick={() => (liveView = "obs")}><span class="dot" class:on={obsActive}></span>OBS / NDI</button>{/if}
          {#if stageScreen}<button class="sw-pill" class:active={liveView === "stage"} onclick={() => (liveView = "stage")}><span class="dot" class:on={stageActive}></span>Stage</button>{/if}
        </div>
        {#if liveHtmlAsset && !isLiveVideo}
          <HtmlWebControlBar asset={liveHtmlAsset} mode="live" htmlNav={snapshot.htmlNav ?? null} />
        {/if}
        {#if isLiveVideo}
          <VideoTransportBar
            transport={snapshot.videoTransport} {curTime} {durTime} meta={liveClipMeta}
            luxoraEnabled={Boolean(snapshot.luxoraConfig?.enabled)} dramaSync={liveDramaSync.enabled}
            onToggleDramaSync={() => { if (liveItem?.clipMediaId) void setVideoDramaSync(liveItem.clipMediaId, liveClipMeta, !liveDramaSync.enabled); }}
            {onControlVideo}
          />
        {:else}
          <div class="transport">
            <span class="item-name">{liveItem?.title ?? "—"}</span>
            <div class="step-group">
              <button class="btn" disabled={!liveItem || (!liveHtmlAsset && snapshot.live.slideIndex <= 0 && liveStep <= 0)} onclick={() => onStepLive(-1)}><Icon name="chevron-left" size={12} /> Prev</button>
              <button class="btn" disabled={!liveItem || (!liveHtmlAsset && snapshot.live.slideIndex >= (liveItem?.slides.length ?? 1) - 1 && liveStep >= liveMaxStep)} onclick={() => onStepLive(1)}>Next <Icon name="chevron-right" size={12} /></button>
            </div>
          </div>
        {/if}
      </div>
    </section>
  </div>

  <RightBottomDrawer {snapshot} {onUpdateTheme} {onOpenTemplates} {onOpenSettings} {onOpenLuxoraSettings} {onSnapshot} {onExecuteMacro} {onSaveMacros} {onResetMacros} />
</aside>

<style>
  .monitors-pane { background: var(--bg-panel); display: flex; flex-direction: column; min-height: 0; overflow: hidden; }
  .monitors-scroll { flex: 1; min-height: 0; overflow-y: auto; }
  .monitor-block { display: flex; flex-direction: column; }
  .section-sep { border-top: 1px solid var(--border-hairline); }
  .tally { font-weight: 700; letter-spacing: 0.06em; }
  .tally.preview { color: var(--accent-preview); }
  .tally.live { color: var(--accent-live); }
  .live-hdr-right { display: flex; align-items: center; gap: 7px; }
  .auto-sel { height: 19px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; cursor: pointer; }
  .stage-pad { padding: 8px 12px 10px; display: flex; flex-direction: column; gap: 7px; }
  .stage-box { position: relative; aspect-ratio: 16 / 9; width: 100%; border: 1px solid var(--border-strong); border-radius: 6px; background: #0a0b0d; display: flex; align-items: center; justify-content: center; overflow: hidden; }
  .stage-box.checker { background-image: linear-gradient(45deg, #161922 25%, transparent 25%), linear-gradient(-45deg, #161922 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #161922 75%), linear-gradient(-45deg, transparent 75%, #161922 75%); background-size: 16px 16px; background-position: 0 0, 0 8px, 8px -8px, -8px 0; }
  .live-video-layer { position: absolute; inset: 0; }
  .live-video-layer.hidden-layer { opacity: 0; pointer-events: none; z-index: 0; }
  .mini-embed { position: absolute; inset: 0; container-type: size; overflow: hidden; z-index: 2; }
  .mini-embed :global(.obs-stage), .mini-embed :global(.stage-host), .mini-embed :global(.stage-root) { width: 100% !important; height: 100% !important; }
  .room-only-pill { position: absolute; z-index: 5; bottom: 6px; left: 50%; transform: translateX(-50%); font-family: var(--font-mono); font-size: 9.5px; font-weight: 700; padding: 2px 7px; border-radius: 4px; background: rgba(120, 53, 15, 0.9); color: #fcd34d; border: 1px solid rgba(245, 158, 11, 0.5); white-space: nowrap; }
  .override-pill { position: absolute; z-index: 5; top: 6px; right: 6px; font-family: var(--font-mono); font-size: 9px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: rgba(9, 9, 11, 0.82); color: #e4e4e7; border: 1px solid rgba(255, 255, 255, 0.2); pointer-events: none; }
  .stage-box.drop-bg { border-color: var(--accent-logo); box-shadow: 0 0 0 2px var(--accent-logo); }
  .stage-empty { font-family: var(--font-mono); font-size: 11px; color: var(--text-secondary); letter-spacing: 0.08em; }
  .monitor-video { width: 100%; height: 100%; object-fit: contain; background: #000000; }
  .monitor-overlay { position: absolute; inset: 0; pointer-events: none; }
  .out-switcher { display: flex; gap: 4px; }
  .sw-pill { flex: 1; height: 22px; display: inline-flex; align-items: center; justify-content: center; gap: 5px; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .sw-pill.active { border-color: var(--accent-preview); background: var(--bg-row-selected); color: var(--text-primary); }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: #475569; }
  .dot.on { background: #22c55e; box-shadow: 0 0 6px #22c55e; }
  .transport { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .item-name { font-size: 12px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .step-group { display: flex; gap: 5px; flex-shrink: 0; }
  .go-live-btn { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); font-weight: 600; flex-shrink: 0; }
  .go-live-btn:hover:not(:disabled) { filter: brightness(1.06); }
</style>
