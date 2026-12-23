<script lang="ts">
  import { onMount, untrack } from "svelte";
  import GridSizeControl from "../../components/ui/GridSizeControl.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { subscribeAutoLyricsRuntime, type AutoLyricsRuntimeState } from "../../lib/autoLyricsApi";
  import { dropZone } from "../../lib/drag";
  import { mediaUrl } from "../../lib/ipc";
  import { kineticBadgeLabel } from "../../lib/motionLyrics";
  import { formatLuxoraCueLabel, resolveEffectiveSlideLuxoraCue } from "../../lib/luxoraApi";
  import { presentationApi } from "../../lib/presentationApi";
  import { loadGridSize, saveStoredStr, type GridSize } from "../../lib/split";
  import { resolveItemStyle } from "../../lib/style";
  import { isSlideSentToStream, maxRevealStep, type ForegroundBlendMode, type MediaAsset, type PresentationItem, type ProjectionSnapshot, type Slide } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";
  import DeckToolbar from "./DeckToolbar.svelte";
  import LiveInputDeckView from "./LiveInputDeckView.svelte";
  import VideoClipPreview from "./VideoClipPreview.svelte";

  type ViewMode = "grid" | "list";

  interface Props {
    snapshot: ProjectionSnapshot; item: PresentationItem | null; clipAsset: MediaAsset | null;
    previewVideoSeconds?: number | null;
    onSelectSlide: (idx: number) => void; onGoLiveSlide: (idx: number, seekSeconds?: number | null) => void;
    onPreviewVideoTime?: (itemId: string, seconds: number) => void;
    onEditSong: (item: PresentationItem) => void; onEditDeck: (item: PresentationItem) => void;
    onDeleteSong: (itemId: string) => void;
    onClearItemBg: (itemId: string) => void; onClearItemAudio: (itemId: string) => void;
    onSetSlideBg: (itemId: string, slideIdx: number, mediaId: string | null) => void;
    onToggleDeckStream: (item: PresentationItem) => void; onSetDeckLoop: (item: PresentationItem, sec: number) => void;
    onToggleSlideStream: (item: PresentationItem, slideIdx: number) => void; onOpenTransitions: (item: PresentationItem | null) => void;
    onAddToSchedule?: (itemId: string) => void;
  }

  let {
    snapshot, item, clipAsset, previewVideoSeconds = null, onSelectSlide, onGoLiveSlide, onPreviewVideoTime,
    onEditSong, onEditDeck, onDeleteSong, onClearItemBg, onClearItemAudio, onSetSlideBg,
    onToggleDeckStream, onSetDeckLoop, onToggleSlideStream, onOpenTransitions, onAddToSchedule,
  }: Props = $props();

  let linkedAudio = $derived(
    item?.audioMediaId ? snapshot.media.find((m) => m.id === item.audioMediaId) ?? null : null,
  );
  let dropSlideIdx = $state<number | null>(null);

  function canDropSlideBg(p: { kind: string; category?: string }, curItem: PresentationItem): boolean {
    return curItem.kind !== "video" && p.kind === "media" && p.category !== "audio";
  }

  let viewMode = $state<ViewMode>((localStorage.getItem("lumina.deckView") as ViewMode) === "list" ? "list" : "grid");
  let gridSize = $state<GridSize>(loadGridSize("lumina.deckGridSize", "m"));
  const SLIDE_GRID_CSS: Record<GridSize, [number, number]> = { xs: [112, 7], s: [152, 9], m: [205, 12], l: [275, 14] };
  let confirmDeleteId = $state<string | null>(null);

  $effect(() => {
    const id = item?.id ?? null;
    if (id !== untrack(() => confirmDeleteId)) confirmDeleteId = null;
  });

  const setViewMode = (mode: ViewMode) => { viewMode = mode; localStorage.setItem("lumina.deckView", mode); };
  const setGridSize = (sz: GridSize) => { gridSize = sz; saveStoredStr("lumina.deckGridSize", sz); };

  let clipUrl = $derived(mediaUrl(clipAsset?.id ?? item?.clipMediaId));
  let baseStyle = $derived(resolveItemStyle(item, snapshot));
  let liveItemId = $derived(snapshot.live.item?.id ?? null);
  let liveSlideIndex = $derived(snapshot.live.slideIndex);
  let isHotLiveItem = $derived(Boolean(item && liveItemId === item.id && snapshot.outputOpen && snapshot.overrideMode === "live"));
  let alRuntime = $state<AutoLyricsRuntimeState | null>(null);
  onMount(() => subscribeAutoLyricsRuntime((rt) => (alRuntime = rt)));
  let aiPredictedIdx = $derived(
    alRuntime?.listening && item && alRuntime.prediction?.itemId === item.id
      ? alRuntime.prediction.predictedSlideIndex
      : null,
  );
  let aiPredictedPct = $derived(Math.round((alRuntime?.prediction?.confidence ?? 0) * 100));

  let sectionJumpList = $derived.by(() => {
    if (!item || item.kind === "video" || item.kind === "live") return [];
    const seen = new Set<string>();
    const list: Array<{ label: string; index: number }> = [];
    item.slides.forEach((s, idx) => {
      if (!seen.has(s.label)) {
        seen.add(s.label);
        list.push({ label: s.label, index: idx });
      }
    });
    return list;
  });

  function handleSlideClick(idx: number, e: MouseEvent) {
    if (isHotLiveItem) {
      onGoLiveSlide(idx);
    } else if (e.detail <= 1) {
      onSelectSlide(idx);
    }
  }
  function handleSlideKey(idx: number, e: KeyboardEvent) {
    if (e.key === "Enter") { e.preventDefault(); e.stopPropagation(); onGoLiveSlide(idx); }
  }
  function slideDropHandlers(idx: number) {
    return {
      onOver: (p: { kind: string; category?: string }) => {
        if (item && canDropSlideBg(p, item)) { dropSlideIdx = idx; return true; }
        return false;
      },
      onLeave: () => { if (dropSlideIdx === idx) dropSlideIdx = null; },
      onDrop: (p: { kind: string; category?: string; mediaId?: string }) => {
        dropSlideIdx = null;
        if (item && canDropSlideBg(p, item) && p.kind === "media" && p.mediaId) onSetSlideBg(item.id, idx, p.mediaId);
      },
    };
  }
  const BLEND_ORDER: ForegroundBlendMode[] = ["screen", "alpha", "lighten"];
  const cycleFgBlend = (it: PresentationItem, idx: number, s: Slide, e: MouseEvent) => { e.stopPropagation(); void presentationApi.updateSlideForeground(it.id, idx, { foregroundBlendMode: BLEND_ORDER[(BLEND_ORDER.indexOf(s.foregroundBlendMode ?? "screen") + 1) % 3] }); };
  const toggleFgLoop = (it: PresentationItem, idx: number, s: Slide, e: MouseEvent) => { e.stopPropagation(); void presentationApi.updateSlideForeground(it.id, idx, { foregroundLoop: !s.foregroundLoop }); };
</script>

<main class="pane deck-pane">
  <div class="pane-header">
    <span class="deck-title">
      {item ? item.title : "No Item Selected"}
      {#if item && item.kind !== "video" && item.kind !== "live"}
        <span class="tpl-pill">• {baseStyle.templateName}</span>
      {/if}
    </span>
    <div class="header-actions">
      {#if item && item.kind !== "video" && item.kind !== "live"}
        <div class="seg" role="group" aria-label="Slide layout">
          <button class="seg-btn" class:active={viewMode === "grid"} title="Grid View" aria-label="Grid View" onclick={() => setViewMode("grid")}><Icon name="layout-grid" size={12} /></button>
          <button class="seg-btn" class:active={viewMode === "list"} title="List View" aria-label="List View" onclick={() => setViewMode("list")}><Icon name="list" size={12} /></button>
        </div>
        {#if viewMode === "grid"}
          <GridSizeControl value={gridSize} onChange={setGridSize} title="Slide Thumbnail Size" />
        {/if}
      {/if}
      <DeckToolbar {item} linkedAudioName={linkedAudio?.name ?? null} {confirmDeleteId} {onEditSong} {onEditDeck} {onDeleteSong} onConfirmDelete={(id) => (confirmDeleteId = id)} {onClearItemBg} {onClearItemAudio} {onToggleDeckStream} {onSetDeckLoop} onOpenTransitions={() => onOpenTransitions(item)} />
    </div>
  </div>

  {#if sectionJumpList.length > 1}
    <div class="section-bar">
      <span class="sec-caption">Jump</span>
      {#each sectionJumpList as sec (sec.label + sec.index)}
        <button class="sec-btn" class:is-live={liveItemId === item?.id && liveSlideIndex === sec.index} onclick={() => (isHotLiveItem ? onGoLiveSlide(sec.index) : onSelectSlide(sec.index))}>
          {sec.label}
        </button>
      {/each}
    </div>
  {/if}

  <div class="scroll-area deck-scroll">
    {#if item && item.kind === "video" && clipUrl}
      <VideoClipPreview
        {item}
        {clipUrl}
        meta={item.clipMediaId ? snapshot.audioMeta?.[item.clipMediaId] : undefined}
        previewSeekSeconds={previewVideoSeconds}
        onSeekChange={(id, sec) => onPreviewVideoTime?.(id, sec)}
        onForwardLive={(sec) => onGoLiveSlide(0, sec)}
        onAddToSchedule={onAddToSchedule && snapshot.library.some((i) => i.id === item.id) ? () => onAddToSchedule(item.id) : null}
      />
    {:else if item && item.kind === "live"}
      <LiveInputDeckView {item} {baseStyle} webPort={snapshot.webServer?.port ?? 4242} onGoLive={() => onGoLiveSlide(0)} onAddToSchedule={onAddToSchedule ? () => onAddToSchedule(item.id) : null} />
    {:else if item && viewMode === "list"}
      <div class="slide-list">
        {#each item.slides as slide, idx (`${slide.id}-${idx}`)}
          {@const isPreview = snapshot.previewSlideIndex === idx}
          {@const isLive = liveItemId === item.id && liveSlideIndex === idx}
          {@const slideStyle = resolveItemStyle(item, snapshot, slide)}
          {@const slideLux = snapshot.luxoraConfig?.enabled ? resolveEffectiveSlideLuxoraCue(snapshot.luxoraCues, item.id, slide) : { cue: null, source: null }}
          {@const mBadge = kineticBadgeLabel(slideStyle.transitionType, slide.label, slide.groupLabel ?? "", slide.lines)}
          <div
            class="list-row"
            class:is-preview={isPreview}
            class:is-live={isLive}
            class:is-ai-next={aiPredictedIdx === idx && !isLive}
            class:drop-bg={dropSlideIdx === idx}
            role="button"
            tabindex="0"
            onclick={(e) => handleSlideClick(idx, e)}
            ondblclick={() => { if (!isHotLiveItem) onGoLiveSlide(idx); }}
            onkeydown={(e) => handleSlideKey(idx, e)}
            use:dropZone={slideDropHandlers(idx)}
          >
            <span class="row-idx tabular">{idx + 1}</span>
            <span class="stanza-tag">{slide.label}</span>
            <span class="list-lines">{slide.lines}</span>
            {#if mBadge}<span class="ml-pill" title="Kinetic Motion Preset">{mBadge}</span>{/if}
            {#if slide.backgroundMediaId && slideStyle.bgAsset && item.kind !== "presentation"}
              <span class="bg-pill">{slideStyle.bgAsset.name}</span>
              <button class="bg-clr" title="Clear Slide BG" onclick={(e) => { e.stopPropagation(); onSetSlideBg(item.id, idx, null); }}>×</button>
            {/if}
            {#if slideLux.cue}<span class="lux-mini" class:is-override={slideLux.source !== "default"} title={`Luxora (${slideLux.source}): ${formatLuxoraCueLabel(slideLux.cue)}`}><Icon name="lightbulb" size={9} /> <span>{formatLuxoraCueLabel(slideLux.cue)}</span></span>{/if}
            {#if aiPredictedIdx === idx && !isLive}<span class="ai-next-mark">AI NEXT • {aiPredictedPct}%</span>{/if}
            {#if isLive}<span class="live-mark">LIVE</span>{/if}
          </div>
        {/each}
      </div>
    {:else if item}
      <div class="slide-grid size-{gridSize}" style:--grid-min="{SLIDE_GRID_CSS[gridSize][0]}px" style:--grid-gap="{SLIDE_GRID_CSS[gridSize][1]}px">
        {#each item.slides as slide, idx (`${slide.id}-${idx}`)}
          {@const isPreview = snapshot.previewSlideIndex === idx}
          {@const isLive = liveItemId === item.id && liveSlideIndex === idx}
          {@const slideStyle = resolveItemStyle(item, snapshot, slide)}
          {@const slideLux = snapshot.luxoraConfig?.enabled ? resolveEffectiveSlideLuxoraCue(snapshot.luxoraCues, item.id, slide) : { cue: null, source: null }}
          {@const mBadge = kineticBadgeLabel(slideStyle.transitionType, slide.label, slide.groupLabel ?? "", slide.lines)}
          <div
            class="slide-card"
            class:is-preview={isPreview}
            class:is-live={isLive}
            class:is-ai-next={aiPredictedIdx === idx && !isLive}
            class:drop-bg={dropSlideIdx === idx}
            role="button"
            tabindex="0"
            onclick={(e) => handleSlideClick(idx, e)}
            ondblclick={() => { if (!isHotLiveItem) onGoLiveSlide(idx); }}
            onkeydown={(e) => handleSlideKey(idx, e)}
            use:dropZone={slideDropHandlers(idx)}
          >
            <StageCanvas style={slideStyle} text={slide.lines} {item} {slide} playVideoBg={false} revealStep={999} animateMotion={false} />
            <div class="slide-top">
              <span class="stanza-tag" style:border-left={slide.groupColor ? `3px solid ${slide.groupColor}` : undefined}>{slide.label}{#if maxRevealStep(slide) > 0} • {maxRevealStep(slide)}st{/if}</span>
              <div class="slide-top-r">
                {#if item.kind === "presentation" || item.kind === "image" || item.kind === "announcement"}
                  <button class="strm-mini" class:room={!isSlideSentToStream(item, slide)} title="Toggle Stream output for this slide" onclick={(e) => { e.stopPropagation(); onToggleSlideStream(item, idx); }}>{isSlideSentToStream(item, slide) ? "STRM" : "ROOM"}</button>
                {/if}
                {#if slideLux.cue}<span class="lux-mini" class:is-override={slideLux.source !== "default"} title={`Luxora (${slideLux.source}): ${formatLuxoraCueLabel(slideLux.cue)}`}><Icon name="lightbulb" size={9} /> <span>{formatLuxoraCueLabel(slideLux.cue)}</span></span>{/if}
                {#if aiPredictedIdx === idx && !isLive}<span class="ai-next-mark">AI {aiPredictedPct}%</span>{/if}
                {#if isLive}<span class="live-mark">LIVE</span>{/if}
              </div>
            </div>
            <div class="slide-foot tabular">
              {#if mBadge}<span class="ml-pill" title="Kinetic Motion Preset">{mBadge}</span>{/if}
              {#if slide.foregroundMediaId}
                <button class="ml-pill" title="Ganti mode blend Motion Lyric (Screen / Alpha / Lighten)" onclick={(e) => cycleFgBlend(item, idx, slide, e)}>{(slide.foregroundBlendMode ?? "screen").slice(0, 3).toUpperCase()}</button>
                <button class="ml-pill" class:loop-on={slide.foregroundLoop} title="Toggle Loop Motion Lyric" onclick={(e) => toggleFgLoop(item, idx, slide, e)}>⟳</button>
              {/if}
              {#if slide.backgroundMediaId && slideStyle.bgAsset && item.kind !== "presentation"}
                <span class="bg-pill">{slideStyle.bgAsset.name}</span>
                <button class="bg-clr" title="Clear Slide BG" onclick={(e) => { e.stopPropagation(); onSetSlideBg(item.id, idx, null); }}>×</button>
              {:else if slideStyle.bgAsset && slideStyle.bgAsset.kind !== "liveInput" && (slideStyle.bgAsset.mime.startsWith("video/") || slideStyle.bgAsset.kind === "bgVideo")}
                <span>VID BG • </span>
              {/if}
              <span>{idx + 1}</span>
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="empty">Select an item from Schedule or Library.</div>
    {/if}
  </div>
</main>

<style>
  .deck-pane { background: var(--bg-well); }
  .deck-title { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tpl-pill { color: var(--text-muted); font-weight: 500; text-transform: none; margin-left: 4px; }
  .header-actions { display: flex; align-items: center; gap: 5px; flex-shrink: 0; }

  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); }
  .seg-btn { display: inline-flex; align-items: center; justify-content: center; height: 22px; padding: 0 7px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; text-transform: none; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }

  .section-bar { display: flex; align-items: center; flex-wrap: wrap; gap: 5px; padding: 6px 12px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .sec-caption { font-size: 10.5px; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 4px; }
  .sec-btn { height: 22px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); font-family: var(--font-mono); font-size: 11px; font-weight: 600; cursor: pointer; }
  .sec-btn:hover { background: var(--bg-control-hover); }
  .sec-btn.is-live { border-color: var(--accent-live); background: rgba(229, 72, 77, 0.22); }

  .deck-scroll { padding: 12px; }
  .slide-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--grid-min, 205px), 1fr)); gap: var(--grid-gap, 12px); }
  .slide-grid.size-xs .slide-card { padding: 4px 5px; }
  .slide-grid.size-xs .stanza-tag, .slide-grid.size-xs .live-mark { font-size: 8.5px; padding: 0 4px; }
  .slide-card { position: relative; display: flex; flex-direction: column; justify-content: space-between; aspect-ratio: 16 / 9; padding: 6px 8px; border: 1px solid var(--border-strong); border-radius: 6px; text-align: left; cursor: pointer; overflow: hidden; }
  .slide-card:hover { border-color: rgba(255, 255, 255, 0.35); }
  .slide-card.is-preview { box-shadow: 0 0 0 2px var(--accent-preview); border-color: var(--accent-preview); }
  .slide-card.is-live { box-shadow: 0 0 0 2px var(--accent-live); border-color: var(--accent-live); }
  .slide-card.is-ai-next { box-shadow: 0 0 0 2px #10b981; border-color: #10b981; }
  .list-row.is-ai-next { border-left-color: #10b981; background: rgba(16, 185, 129, 0.08); }
  .ai-next-mark { font-family: var(--font-mono); font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 3px; background: rgba(16, 185, 129, 0.22); border: 1px solid rgba(16, 185, 129, 0.65); color: #6ee7b7; flex-shrink: 0; }
  .slide-card.drop-bg, .list-row.drop-bg { box-shadow: 0 0 0 2px var(--accent-logo); border-color: var(--accent-logo); }
  .bg-clr { width: 15px; height: 15px; padding: 0; border: none; border-radius: 3px; background: rgba(0,0,0,0.72); color: #fda4af; font-size: 11px; line-height: 1; cursor: pointer; }
  .slide-top, .slide-foot { position: relative; z-index: 2; }
  .slide-top { display: flex; align-items: center; justify-content: space-between; gap: 4px; }
  .slide-top-r { display: flex; align-items: center; gap: 3px; }
  .strm-mini { font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; padding: 1px 4px; border-radius: 3px; border: 1px solid rgba(16, 185, 129, 0.45); background: rgba(6, 78, 59, 0.72); color: #6ee7b7; cursor: pointer; }
  .strm-mini.room { border-color: rgba(245, 158, 11, 0.55); background: rgba(120, 53, 15, 0.75); color: #fcd34d; }
  .slide-foot { display: flex; align-items: center; justify-content: flex-end; gap: 4px; font-size: 10px; color: rgba(255, 255, 255, 0.72); text-shadow: 0 1px 3px #000; }

  .slide-list { display: flex; flex-direction: column; gap: 4px; }
  .list-row { display: flex; align-items: center; gap: 10px; width: 100%; padding: 8px 10px; border: 1px solid var(--border-hairline); border-left: 3px solid transparent; border-radius: 5px; background: var(--bg-panel); text-align: left; cursor: pointer; }
  .list-row:hover { background: var(--bg-row-hover); }
  .list-row.is-preview { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .list-row.is-live { border-left-color: var(--accent-live); }
  .row-idx { width: 18px; font-size: 11px; color: var(--text-muted); text-align: right; flex-shrink: 0; }
  .list-lines { flex: 1; min-width: 0; white-space: pre-line; font-size: 12.5px; line-height: 1.35; color: var(--text-primary); }

  .stanza-tag { font-family: var(--font-mono); font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px; background: rgba(0, 0, 0, 0.65); color: #e4e4e7; flex-shrink: 0; }
  .live-mark { font-family: var(--font-mono); font-size: 10px; font-weight: 700; padding: 1px 5px; border-radius: 3px; background: var(--accent-live); color: #ffffff; flex-shrink: 0; }
  .ml-pill { font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; padding: 1px 4px; border-radius: 3px; border: 1px solid rgba(236, 72, 153, 0.55); background: rgba(131, 24, 67, 0.78); color: #fbcfe8; cursor: pointer; }
  .ml-pill.loop-on { border-color: rgba(52, 211, 153, 0.7); background: rgba(6, 78, 59, 0.82); color: #6ee7b7; }
  .bg-pill { font-size: 9.5px; padding: 1px 5px; border-radius: 3px; background: rgba(59, 130, 246, 0.25); color: #bfdbfe; max-width: 110px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .lux-mini { display: inline-flex; align-items: center; gap: 3px; font-size: 9px; font-weight: 600; padding: 1px 5px; border-radius: 3px; border: 1px solid rgba(245, 158, 11, 0.28); background: rgba(120, 53, 15, 0.55); color: #fde68a; max-width: 105px; overflow: hidden; white-space: nowrap; opacity: 0.85; }
  .lux-mini span { overflow: hidden; text-overflow: ellipsis; }
  .lux-mini.is-override { border-color: rgba(245, 158, 11, 0.75); background: rgba(180, 83, 9, 0.85); color: #fef3c7; opacity: 1; }

  .empty { padding: 36px 16px; text-align: center; color: var(--text-muted); }
</style>
