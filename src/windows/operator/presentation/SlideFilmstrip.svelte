<script lang="ts">
  import Icon from "../../../components/ui/Icon.svelte";
  import IconButton from "../../../components/ui/IconButton.svelte";
  import { isSlideSentToStream, maxRevealStep } from "../../../lib/presentationTypes";
  import type { SlideLayoutDef } from "../../../lib/slideLayouts";
  import { resolveItemStyle } from "../../../lib/style";
  import type { MediaAsset, PresentationItem, ProjectionSnapshot } from "../../../lib/types";
  import StageCanvas from "../../output/StageCanvas.svelte";
  import SlideLayoutPopover from "./SlideLayoutPopover.svelte";

  interface Props {
    deck: PresentationItem;
    snapshot: ProjectionSnapshot;
    activeIdx: number;
    visualMedia: MediaAsset[];
    onSelectSlide: (idx: number) => void;
    onAddSlide: (layout?: SlideLayoutDef) => void;
    onAddMediaSlide: (asset: MediaAsset) => void;
    onDuplicateSlide: (idx: number) => void;
    onRemoveSlide: (idx: number) => void;
    onReorderSlide: (fromIdx: number, toIdx: number) => void;
    onSetSlideStream: (idx: number, val: boolean | null) => void;
    onToggleSlideDisabled: (idx: number) => void;
  }

  let {
    deck, snapshot, activeIdx, visualMedia,
    onSelectSlide, onAddSlide, onAddMediaSlide, onDuplicateSlide,
    onRemoveSlide, onReorderSlide, onSetSlideStream, onToggleSlideDisabled,
  }: Props = $props();

  let showMediaAdd = $state(false);
  let showLayoutMenu = $state(false);
  let dragFromIdx = $state<number | null>(null);
  let dropTargetIdx = $state<number | null>(null);
  let ctxMenu = $state<{ idx: number; x: number; y: number } | null>(null);

  function handlePointerUp() {
    if (dragFromIdx !== null && dropTargetIdx !== null && dragFromIdx !== dropTargetIdx) {
      onReorderSlide(dragFromIdx, dropTargetIdx);
    }
    dragFromIdx = null;
    dropTargetIdx = null;
  }

  function openContext(e: MouseEvent, idx: number) {
    e.preventDefault();
    onSelectSlide(idx);
    ctxMenu = { idx, x: e.clientX, y: e.clientY };
  }
</script>

<svelte:window onclick={() => { ctxMenu = null; showLayoutMenu = false; }} onpointerup={handlePointerUp} />

<aside class="filmstrip">
  <div class="film-head">
    <span class="tabular">SLIDES ({deck.slides.length})</span>
    <div class="film-h-acts">
      <div class="media-add-wrap">
        <IconButton icon="image-plus" tooltip="Add Media Slide" onclick={() => (showMediaAdd = !showMediaAdd)} />
        {#if showMediaAdd}
          <div class="media-pop">
            {#each visualMedia as m (m.id)}
              <button type="button" class="media-opt" onclick={() => { showMediaAdd = false; onAddMediaSlide(m); }}>{m.name}</button>
            {:else}
              <div class="media-empty">No media in library</div>
            {/each}
          </div>
        {/if}
      </div>
      <div class="layout-wrap">
        <IconButton icon="plus" label="Slide" tooltip="Add Blank Slide" variant="primary" onclick={() => onAddSlide()} />
        <IconButton icon="layout-template" tooltip="New Slide from Layout Template" onclick={(e) => { e.stopPropagation(); showLayoutMenu = !showLayoutMenu; }} />
        {#if showLayoutMenu}
          <SlideLayoutPopover onPick={(lay) => onAddSlide(lay)} onClose={() => (showLayoutMenu = false)} />
        {/if}
      </div>
    </div>
  </div>

  <div class="scroll-area film-list">
    {#each deck.slides as sl, idx (sl.id)}
      {@const style = resolveItemStyle(deck, snapshot, sl)}
      {@const steps = maxRevealStep(sl)}
      <div
        class="film-card"
        class:active={idx === activeIdx}
        class:disabled={sl.disabled}
        class:dragging={dragFromIdx === idx}
        class:drop-above={dropTargetIdx === idx && dragFromIdx !== null && dragFromIdx > idx}
        class:drop-below={dropTargetIdx === idx && dragFromIdx !== null && dragFromIdx < idx}
        style:border-left={sl.groupColor ? `3px solid ${sl.groupColor}` : undefined}
        role="button" tabindex="0"
        onpointerdown={(e) => { if (e.button === 0) { dragFromIdx = idx; dropTargetIdx = idx; } }}
        onpointerenter={() => { if (dragFromIdx !== null) dropTargetIdx = idx; }}
        onclick={() => onSelectSlide(idx)}
        oncontextmenu={(e) => openContext(e, idx)}
        onkeydown={(e) => { if (e.key === "Enter") onSelectSlide(idx); }}
      >
        <div class="film-thumb">
          <StageCanvas {style} text={sl.lines} item={deck} slide={sl} playVideoBg={false} revealStep={999} />
          {#if sl.groupLabel}
            <span class="grp-tag" style:background={sl.groupColor ?? "#3b82f6"}>{sl.groupLabel}</span>
          {/if}
          <div class="hover-acts">
            <button type="button" class="hv-btn" title="Duplicate Slide" onclick={(e) => { e.stopPropagation(); onDuplicateSlide(idx); }}>
              <Icon name="copy" size={11} />
            </button>
            <button type="button" class="hv-btn danger" title="Delete Slide" disabled={deck.slides.length <= 1} onclick={(e) => { e.stopPropagation(); onRemoveSlide(idx); }}>
              <Icon name="trash" size={11} />
            </button>
          </div>
        </div>
        <div class="film-meta">
          <span class="sl-lbl tabular">{idx + 1}. {sl.label}</span>
          <span class="badges">
            {#if sl.disabled}<span class="b-skip">SKIP</span>{/if}
            {#if sl.durationSec}<span class="b-step">{sl.durationSec}s</span>{/if}
            {#if !isSlideSentToStream(deck, sl)}<span class="b-room">ROOM</span>{/if}
            {#if steps > 0}<span class="b-step">{steps}st</span>{/if}
          </span>
        </div>
      </div>
    {/each}
  </div>
</aside>

{#if ctxMenu}
  {@const cIdx = ctxMenu.idx}
  {@const cSlide = deck.slides[cIdx]}
  <div class="ctx-menu" style:left="{ctxMenu.x}px" style:top="{ctxMenu.y}px" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") ctxMenu = null; }}>
    <button type="button" class="ctx-item" onclick={() => { onDuplicateSlide(cIdx); ctxMenu = null; }}><Icon name="copy" size={13} /> Duplicate Slide</button>
    <button type="button" class="ctx-item" onclick={() => { onToggleSlideDisabled(cIdx); ctxMenu = null; }}>
      <Icon name={cSlide?.disabled ? "eye" : "eye-off"} size={13} /> {cSlide?.disabled ? "Enable Slide" : "Skip / Disable Slide"}
    </button>
    <div class="ctx-sep"></div>
    <button type="button" class="ctx-item" onclick={() => { onSetSlideStream(cIdx, null); ctxMenu = null; }}><Icon name="radio" size={13} /> Stream: Inherit Deck</button>
    <button type="button" class="ctx-item" onclick={() => { onSetSlideStream(cIdx, true); ctxMenu = null; }}><Icon name="radio" size={13} /> Stream: Force ON</button>
    <button type="button" class="ctx-item" onclick={() => { onSetSlideStream(cIdx, false); ctxMenu = null; }}><Icon name="monitor" size={13} /> Stream: Room Only</button>
    <div class="ctx-sep"></div>
    <button type="button" class="ctx-item danger" disabled={deck.slides.length <= 1} onclick={() => { onRemoveSlide(cIdx); ctxMenu = null; }}><Icon name="trash" size={13} /> Delete Slide</button>
  </div>
{/if}

<style>
  .filmstrip { width: 204px; flex-shrink: 0; border-right: 1px solid var(--border-hairline); background: var(--bg-panel); display: flex; flex-direction: column; min-height: 0; }
  .film-head { display: flex; align-items: center; justify-content: space-between; padding: 7px 8px; border-bottom: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; color: var(--text-secondary); letter-spacing: 0.04em; }
  .film-h-acts, .layout-wrap { display: flex; gap: 3px; align-items: center; position: relative; }
  .media-add-wrap { position: relative; }
  .media-pop { position: absolute; top: 28px; left: 0; z-index: 45; width: 175px; max-height: 220px; overflow-y: auto; padding: 4px; border-radius: 6px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 12px 28px rgba(0,0,0,0.6); display: flex; flex-direction: column; gap: 2px; }
  .media-opt { padding: 5px 7px; border: none; border-radius: 4px; background: transparent; color: var(--text-primary); font-size: 11px; text-align: left; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .media-opt:hover { background: var(--bg-row-selected); }
  .media-empty { padding: 8px; font-size: 10.5px; color: var(--text-muted); text-align: center; }
  .film-list { padding: 8px; display: flex; flex-direction: column; gap: 7px; }
  .film-card { position: relative; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); padding: 5px; cursor: pointer; display: flex; flex-direction: column; gap: 4px; user-select: none; }
  .film-card.active { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .film-card.disabled { opacity: 0.45; }
  .film-card.dragging { opacity: 0.5; }
  .film-card.drop-above { box-shadow: 0 -2px 0 0 #22d3ee; }
  .film-card.drop-below { box-shadow: 0 2px 0 0 #22d3ee; }
  .film-thumb { position: relative; aspect-ratio: 16 / 9; border-radius: 3px; overflow: hidden; background: #000; }
  .grp-tag { position: absolute; top: 3px; left: 3px; padding: 1px 4px; border-radius: 3px; font-size: 8.5px; font-weight: 700; color: #fff; text-shadow: 0 1px 2px rgba(0,0,0,0.6); }
  .hover-acts { position: absolute; top: 4px; right: 4px; display: flex; gap: 3px; opacity: 0; transition: opacity 120ms ease; }
  .film-card:hover .hover-acts { opacity: 1; }
  .hv-btn { width: 20px; height: 20px; display: inline-flex; align-items: center; justify-content: center; border-radius: 4px; border: 1px solid rgba(255,255,255,0.2); background: rgba(15, 23, 42, 0.85); color: #e2e8f0; cursor: pointer; }
  .hv-btn:hover:not(:disabled) { background: #1e293b; color: #fff; }
  .hv-btn.danger:hover:not(:disabled) { background: rgba(229, 72, 77, 0.85); }
  .hv-btn:disabled { opacity: 0.35; cursor: not-allowed; }
  .film-meta { display: flex; align-items: center; justify-content: space-between; font-size: 10.5px; color: var(--text-primary); gap: 4px; }
  .sl-lbl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .badges { display: flex; gap: 3px; flex-shrink: 0; }
  .b-skip { font-size: 8.5px; padding: 0 3px; border-radius: 2px; background: rgba(239, 68, 68, 0.25); color: #fca5a5; }
  .b-room { font-size: 8.5px; padding: 0 3px; border-radius: 2px; background: rgba(245, 158, 11, 0.25); color: #fcd34d; }
  .b-step { font-size: 8.5px; padding: 0 3px; border-radius: 2px; background: rgba(59, 130, 246, 0.25); color: #93c5fd; }
  .ctx-menu { position: fixed; z-index: 120; min-width: 175px; padding: 4px; border-radius: 6px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 14px 32px rgba(0,0,0,0.65); display: flex; flex-direction: column; gap: 1px; }
  .ctx-item { display: flex; align-items: center; gap: 7px; padding: 5px 8px; border: none; border-radius: 4px; background: transparent; color: var(--text-primary); font-size: 11.5px; text-align: left; cursor: pointer; }
  .ctx-item:hover:not(:disabled) { background: var(--bg-row-selected); }
  .ctx-item.danger { color: #fda4af; }
  .ctx-item:disabled { opacity: 0.35; cursor: not-allowed; }
  .ctx-sep { height: 1px; background: var(--border-hairline); margin: 3px 4px; }
</style>
