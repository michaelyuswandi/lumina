<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { dropZone } from "../../lib/drag";
  import { formatLuxoraCueLabel, resolveEffectiveSlideLuxoraCue } from "../../lib/luxoraApi";
  import { kineticBadgeLabel } from "../../lib/motionLyrics";
  import { resolveItemStyle } from "../../lib/style";
  import type { PresentationItem, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    snapshot: ProjectionSnapshot;
    item: PresentationItem;
    liveItemId: string | null;
    liveSlideIndex: number;
    isHotLiveItem: boolean;
    aiPredictedIdx: number | null;
    aiPredictedPct: number;
    dropSlideIdx: number | null;
    onSlideClick: (idx: number, e: MouseEvent) => void;
    onSlideKey: (idx: number, e: KeyboardEvent) => void;
    onGoLiveSlide: (idx: number) => void;
    onSetSlideBg: (itemId: string, slideIdx: number, mediaId: string | null) => void;
    slideDropHandlers: (idx: number) => {
      onOver: (p: { kind: string; category?: string }) => boolean;
      onLeave: () => void;
      onDrop: (p: { kind: string; category?: string; mediaId?: string }) => void;
    };
  }

  let {
    snapshot, item, liveItemId, liveSlideIndex, isHotLiveItem,
    aiPredictedIdx, aiPredictedPct, dropSlideIdx,
    onSlideClick, onSlideKey, onGoLiveSlide, onSetSlideBg, slideDropHandlers,
  }: Props = $props();
</script>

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
      onclick={(e) => onSlideClick(idx, e)}
      ondblclick={() => { if (!isHotLiveItem) onGoLiveSlide(idx); }}
      onkeydown={(e) => onSlideKey(idx, e)}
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

<style>
  .slide-list { display: flex; flex-direction: column; gap: 4px; }
  .list-row { display: flex; align-items: center; gap: 10px; width: 100%; padding: 8px 10px; border: 1px solid var(--border-hairline); border-left: 3px solid transparent; border-radius: 5px; background: var(--bg-panel); text-align: left; cursor: pointer; }
  .list-row:hover { background: var(--bg-row-hover); }
  .list-row.is-preview { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .list-row.is-live { border-left-color: var(--accent-live); }
  .list-row.is-ai-next { border-left-color: #10b981; background: rgba(16, 185, 129, 0.08); }
  .list-row.drop-bg { box-shadow: 0 0 0 2px var(--accent-logo); border-color: var(--accent-logo); }
  .row-idx { width: 18px; font-size: 11px; color: var(--text-muted); text-align: right; flex-shrink: 0; }
  .list-lines { flex: 1; min-width: 0; white-space: pre-line; font-size: 12.5px; line-height: 1.35; color: var(--text-primary); }
  .stanza-tag { font-family: var(--font-mono); font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px; background: rgba(0, 0, 0, 0.65); color: #e4e4e7; flex-shrink: 0; }
  .live-mark { font-family: var(--font-mono); font-size: 10px; font-weight: 700; padding: 1px 5px; border-radius: 3px; background: var(--accent-live); color: #ffffff; flex-shrink: 0; }
  .ai-next-mark { font-family: var(--font-mono); font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 3px; background: rgba(16, 185, 129, 0.22); border: 1px solid rgba(16, 185, 129, 0.65); color: #6ee7b7; flex-shrink: 0; }
  .ml-pill { font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; padding: 1px 4px; border-radius: 3px; border: 1px solid rgba(236, 72, 153, 0.55); background: rgba(131, 24, 67, 0.78); color: #fbcfe8; }
  .bg-pill { font-size: 9.5px; padding: 1px 5px; border-radius: 3px; background: rgba(59, 130, 246, 0.25); color: #bfdbfe; max-width: 110px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bg-clr { width: 15px; height: 15px; padding: 0; border: none; border-radius: 3px; background: rgba(0,0,0,0.72); color: #fda4af; font-size: 11px; line-height: 1; cursor: pointer; }
  .lux-mini { display: inline-flex; align-items: center; gap: 3px; font-size: 9px; font-weight: 600; padding: 1px 5px; border-radius: 3px; border: 1px solid rgba(245, 158, 11, 0.28); background: rgba(120, 53, 15, 0.55); color: #fde68a; max-width: 105px; overflow: hidden; white-space: nowrap; opacity: 0.85; }
  .lux-mini span { overflow: hidden; text-overflow: ellipsis; }
  .lux-mini.is-override { border-color: rgba(245, 158, 11, 0.75); background: rgba(180, 83, 9, 0.85); color: #fef3c7; opacity: 1; }
</style>
