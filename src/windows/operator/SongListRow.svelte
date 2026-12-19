<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { beginLuminaDrag, dropZone } from "../../lib/drag";
  import type { SongMatchCandidate } from "../../lib/scheduleSearchApi";
  import type { PresentationItem, SongIndexTag, WorshipTempo } from "../../lib/types";
  import HighlightText from "./HighlightText.svelte";

  interface Props {
    item: PresentationItem;
    songView: "list" | "grid";
    query: string;
    hit: SongMatchCandidate | null;
    stag?: SongIndexTag;
    isPreview: boolean;
    isMultiSel: boolean;
    isFlash: boolean;
    dropLabel: string | null;
    onClick: (e: MouseEvent) => void;
    onGoLive: () => void;
    onContext: (x: number, y: number) => void;
    onToggleFavorite: () => void;
    onCycleTempo: (e: MouseEvent, cur?: WorshipTempo) => void;
    onEdit: () => void;
    onAddToSchedule: () => void;
    onDropOver: (label: string) => void;
    onDropLeave: () => void;
    onDropBg: (mediaId: string) => void;
    onDropPreset: (preset: string) => void;
    onDropAudio: (mediaId: string) => void;
    onDropTemplate: (templateId: string) => void;
  }

  let {
    item, songView, query, hit, stag, isPreview, isMultiSel, isFlash, dropLabel,
    onClick, onGoLive, onContext, onToggleFavorite, onCycleTempo, onEdit, onAddToSchedule,
    onDropOver, onDropLeave, onDropBg, onDropPreset, onDropAudio, onDropTemplate,
  }: Props = $props();
</script>

<div
  data-item-id={item.id}
  class={songView === "grid" ? "song-card" : "row"}
  class:is-preview={isPreview}
  class:is-multi-sel={isMultiSel}
  class:is-flash={isFlash}
  class:drop-bg={Boolean(dropLabel)}
  role="button" tabindex="0"
  onpointerdown={(e) => beginLuminaDrag(e, { kind: "item", itemId: item.id }, item.title)}
  use:dropZone={{
    onOver: (p) => {
      if (p.kind === "media" && p.category === "audio") { onDropOver("Drop to link Audio ♪"); return true; }
      if (p.kind === "media" && p.category !== "audio") { onDropOver("Drop to set BG"); return true; }
      if (p.kind === "bgPreset") { onDropOver("Drop to set Shader BG"); return true; }
      if (p.kind === "template") { onDropOver("Drop to apply Style"); return true; }
      return false;
    },
    onLeave: onDropLeave,
    onDrop: (p) => {
      onDropLeave();
      if (p.kind === "media" && p.category === "audio") onDropAudio(p.mediaId);
      else if (p.kind === "media" && p.category !== "audio") onDropBg(p.mediaId);
      else if (p.kind === "bgPreset") onDropPreset(p.preset);
      else if (p.kind === "template") onDropTemplate(p.templateId);
    },
  }}
  onclick={onClick}
  ondblclick={onGoLive}
  oncontextmenu={(e) => { e.preventDefault(); onContext(e.clientX, e.clientY); }}
  onkeydown={(e) => { if (e.key === "Enter") onGoLive(); }}
>
  <button class="fav-btn" class:on={item.isFavorite} title={item.isFavorite ? "Remove Favorite" : "Mark Favorite"} onclick={(e) => { e.stopPropagation(); onToggleFavorite(); }}>
    <Icon name="star" size={11} filled={item.isFavorite} />
  </button>
  <div class="meta">
    <div class="title">
      {#if item.audioMediaId}<span class="aud-ico" title="Linked Audio"><Icon name="music" size={10} /></span>{/if}
      <HighlightText text={item.title} {query} />
      {#if hit?.matchedIn === "lyrics" || hit?.matchedIn === "title+lyrics"}<span class="hit-tag">LYRICS</span>{:else if hit?.matchedIn === "author"}<span class="hit-tag">AUTHOR</span>{/if}
      {#if hit?.isFuzzy}<span class="hit-tag fuzzy" title="Matched via typo/synonym tolerance">≈</span>{/if}
    </div>
    <div class="sub">
      {#if dropLabel}{dropLabel}
      {:else if hit?.matchedSnippet && (hit.matchedIn === "lyrics" || hit.matchedIn === "title+lyrics" || hit.matchedIn === "author")}<HighlightText text={hit.matchedSnippet} {query} />
      {:else}{item.author || "Unknown"} • {item.slides.length} slides{item.collections.length ? ` • ${item.collections.join(", ")}` : ""}{/if}
    </div>
  </div>
  <button class="tempo-chip {stag?.tempo ?? 'none'}" title="Klik untuk ganti Tempo (Slow / Med / Fast)" onclick={(e) => onCycleTempo(e, stag?.tempo)}>
    {stag?.tempo === "slow" ? "SLOW" : stag?.tempo === "fast" ? "FAST" : stag?.tempo === "medium" ? "MED" : "TMP"}
  </button>
  <button class="row-edit-btn" title="Edit Song" aria-label="Edit Song" onclick={(e) => { e.stopPropagation(); onEdit(); }}><Icon name="pencil" size={10} /></button>
  <button class="btn-icon" title="Add to Schedule" aria-label="Add to Schedule" onclick={(e) => { e.stopPropagation(); onAddToSchedule(); }}><Icon name="plus" size={12} /></button>
</div>

<style>
  .song-card { display: flex; align-items: center; gap: 6px; padding: 7px 9px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); cursor: grab; min-width: 0; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .song-card:hover { border-color: var(--border-strong); background: var(--bg-row-hover); }
  .song-card.is-preview { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .row { display: flex; align-items: center; gap: 7px; min-width: 0; padding: 5px 10px; border-left: 2px solid transparent; border-bottom: 1px solid var(--border-hairline); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .row:hover { background: var(--bg-row-hover); }
  .fav-btn { width: 16px; height: 16px; padding: 0; border: none; background: transparent; color: var(--text-muted); cursor: pointer; flex-shrink: 0; opacity: 0.55; display: inline-flex; align-items: center; justify-content: center; }
  .fav-btn.on { color: #f59e0b; opacity: 1; }
  .row-edit-btn { opacity: 0; width: 20px; height: 20px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-secondary); cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center; }
  .tempo-chip { font-family: var(--font-mono); font-size: 9px; padding: 1px 4px; border-radius: 3px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-muted); cursor: pointer; flex-shrink: 0; opacity: 0.7; }
  .row:hover .tempo-chip, .song-card:hover .tempo-chip, .tempo-chip:not(.none) { opacity: 1; }
  .tempo-chip.slow { color: #93c5fd; border-color: rgba(59, 130, 246, 0.45); }
  .tempo-chip.medium { color: #fde68a; border-color: rgba(245, 158, 11, 0.45); }
  .tempo-chip.fast { color: #fca5a5; border-color: rgba(239, 68, 68, 0.45); }
  .row:hover .row-edit-btn, .song-card:hover .row-edit-btn, .is-preview .row-edit-btn { opacity: 1; }
  .aud-ico { display: inline-flex; align-items: center; color: var(--badge-blue-fg); margin-right: 4px; vertical-align: middle; }
  .row.is-preview, .row.is-multi-sel { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .song-card.is-multi-sel { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); background: var(--bg-row-selected); }
  .row.is-flash, .song-card.is-flash { box-shadow: inset 0 0 0 1px var(--accent-preview); background: rgba(59, 130, 246, 0.22); }
  .row.drop-bg, .song-card.drop-bg { background: rgba(16, 185, 129, 0.18); outline: 1px dashed var(--accent-logo); }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .hit-tag { font-family: var(--font-mono); font-size: 8px; font-weight: 700; padding: 0 4px; margin-left: 5px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); vertical-align: middle; }
  .hit-tag.fuzzy { background: rgba(245, 158, 11, 0.22); color: #fde68a; }
</style>
