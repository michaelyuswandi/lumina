<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { beginLuminaDrag, dropZone, type DropPosition, type LuminaDragPayload } from "../../lib/drag";
  import { formatLuxoraCueLabel } from "../../lib/luxoraApi";
  import { acceptsScheduleDrop, resolveScheduleRowDrop } from "../../lib/operatorHelpers";
  import { loadStoredStr, saveStoredStr } from "../../lib/split";
  import { resolveScheduleItem } from "../../lib/style";
  import type { LuxoraCue, MediaAsset, PresentationItem, ScheduleEntry } from "../../lib/types";
  import ScheduleHeader, { type ScheduleViewMode } from "./ScheduleHeader.svelte";
  import ScheduleRowThumb from "./ScheduleRowThumb.svelte";

  interface Props {
    schedule: ScheduleEntry[];
    library: PresentationItem[];
    media?: MediaAsset[];
    previewItemId: string | null;
    liveItemId: string | null;
    luxoraEnabled?: boolean;
    luxoraCues?: Record<string, LuxoraCue>;
    onPreviewItem: (itemId: string) => void;
    onGoLiveItem: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number) => void;
    onMoveSchedule: (entryId: string, delta: number) => void;
    onRemoveSchedule: (entryId: string) => void;
    onDropToSchedule: (payload: LuminaDragPayload, targetIndex: number | null) => void;
    onDropBgToItem: (mediaId: string, itemId: string) => void;
    onDropBgPresetToItem: (preset: string, itemId: string) => void;
    onDropAudioToItem: (mediaId: string, itemId: string) => void;
    onDropTemplateToItem: (templateId: string, itemId: string) => void;
    onSaveSchedule: () => void;
    onSaveScheduleAs?: () => void;
    onOpenScheduleLibrary?: () => void;
    onNewSchedule?: () => void;
    onOpenSchedule: () => void;
    activeScheduleLabel?: string | null;
    onClearSchedule: (keepSections?: boolean) => void;
    onAddTempSchedule: (kind: "pdf" | "video" | "image") => void;
    onAddSection: (title: string, color: string) => void;
    onUpdateSection: (entryId: string, title: string, color?: string) => void;
    onOpenQuickSearch: () => void;
    onAutoMatch?: () => void;
    onOpenIndexer?: () => void;
  }

  let {
    schedule, library, media = [], previewItemId, liveItemId,
    luxoraEnabled = false, luxoraCues = {},
    onPreviewItem, onGoLiveItem, onContextItem, onMoveSchedule, onRemoveSchedule,
    onDropToSchedule, onDropBgToItem, onDropBgPresetToItem, onDropAudioToItem, onDropTemplateToItem,
    onSaveSchedule, onSaveScheduleAs, onOpenScheduleLibrary, onNewSchedule, onOpenSchedule, activeScheduleLabel = null,
    onClearSchedule, onAddTempSchedule, onAddSection, onUpdateSection, onOpenQuickSearch,
    onAutoMatch, onOpenIndexer,
  }: Props = $props();

  let listEl = $state<HTMLDivElement | null>(null);
  let dropIdx = $state<number | null>(null);
  let dropTargetItemId = $state<string | null>(null);
  let dropTargetLabel = $state<string>("Set Song BG");
  let dropActive = $state(false);
  let confirmLiveDelId = $state<string | null>(null);
  let showNewSec = $state(false);
  let secTitle = $state("");
  let secColor = $state("#3b82f6");
  let editingSecId = $state<string | null>(null);
  let editingSecTitle = $state("");
  let swipedId = $state<string | null>(null);
  let swipePx = $state(0);
  let tempMenu = $state<{ entryId: string; x: number; y: number } | null>(null);
  let viewMode = $state<ScheduleViewMode>(loadStoredStr("lumina.scheduleView", "list") === "thumb" ? "thumb" : "list");
  const SEC_COLORS = ["#3b82f6", "#d97706", "#16a34a", "#dc2626", "#a855f7"];

  function setView(m: ScheduleViewMode) { viewMode = m; saveStoredStr("lumina.scheduleView", m); }
  function safeRemove(entryId: string, isLive: boolean) {
    if (isLive && confirmLiveDelId !== entryId) { confirmLiveDelId = entryId; setTimeout(() => { if (confirmLiveDelId === entryId) confirmLiveDelId = null; }, 3500); return; }
    confirmLiveDelId = null; onRemoveSchedule(entryId);
  }
  function commitSectionEdit(entryId: string) { const t = editingSecTitle.trim(); editingSecId = null; if (t) onUpdateSection(entryId, t); }

  function rowDropHandlers(item: PresentationItem, idx: number) {
    return {
      onOver: (p: LuminaDragPayload, pos: DropPosition, zone?: HTMLElement) => {
        const hit = resolveScheduleRowDrop(p, item, idx, pos, zone);
        if (!hit) return false;
        dropActive = false;
        if (hit.mode === "itemBg") { dropTargetItemId = item.id; dropTargetLabel = hit.label; dropIdx = null; }
        else { dropTargetItemId = null; dropIdx = hit.index; }
        return true;
      },
      onLeave: () => { if (dropTargetItemId === item.id) dropTargetItemId = null; if (dropIdx === idx || dropIdx === idx + 1) dropIdx = null; },
      onDrop: (p: LuminaDragPayload, pos: DropPosition, zone?: HTMLElement) => {
        dropActive = false; dropIdx = null; dropTargetItemId = null;
        const hit = resolveScheduleRowDrop(p, item, idx, pos, zone);
        if (!hit) return;
        if (hit.mode === "itemBg") {
          if (p.kind === "bgPreset") onDropBgPresetToItem(p.preset, item.id);
          else if (p.kind === "media" && p.category === "audio") onDropAudioToItem(p.mediaId, item.id);
          else if (p.kind === "media") onDropBgToItem(p.mediaId, item.id);
          else if (p.kind === "template") onDropTemplateToItem(p.templateId, item.id);
        } else onDropToSchedule(p, hit.index);
      },
    };
  }
  function onRowWheel(e: WheelEvent, entryId: string) {
    if (Math.abs(e.deltaX) <= Math.abs(e.deltaY) * 1.6 || Math.abs(e.deltaX) < 6) return;
    e.preventDefault();
    if (swipedId !== entryId) { swipedId = entryId; swipePx = 0; }
    swipePx = Math.max(0, Math.min(108, swipePx + e.deltaX));
    if (swipePx >= 96) { swipedId = null; swipePx = 0; onRemoveSchedule(entryId); }
    else if (swipePx < 8 && e.deltaX < 0) { swipedId = null; swipePx = 0; }
  }
</script>

<div class="schedule-half" role="region" aria-label="Service Schedule" class:drag-over={dropActive} use:dropZone={{
  onOver: (p, pos) => {
    if (!acceptsScheduleDrop(p)) return false;
    dropActive = true; dropTargetItemId = null;
    const topEdge = listEl?.getBoundingClientRect().top ?? 0;
    dropIdx = pos.clientY < topEdge + 10 ? 0 : null;
    return true;
  },
  onLeave: () => { dropActive = false; dropIdx = null; },
  onDrop: (p) => {
    const targetIdx = dropIdx;
    dropActive = false; dropIdx = null; dropTargetItemId = null;
    if (acceptsScheduleDrop(p)) onDropToSchedule(p, targetIdx);
  },
}}>
  <ScheduleHeader
    itemCount={schedule.filter((s) => !s.sectionHeader).length}
    scheduleLen={schedule.length}
    {activeScheduleLabel}
    {viewMode}
    onSetView={setView}
    {onOpenQuickSearch}
    onStartNewSection={() => { showNewSec = true; secTitle = ""; }}
    {onAddTempSchedule}
    {onNewSchedule}
    {onOpenScheduleLibrary}
    {onAutoMatch}
    {onOpenIndexer}
    {onOpenSchedule}
    {onSaveSchedule}
    {onSaveScheduleAs}
    {onClearSchedule}
  />

  {#if showNewSec}
    <div class="sec-form">
      <input class="sec-in" placeholder="Section (e.g. WORSHIP 1)" bind:value={secTitle} onkeydown={(e) => { if (e.key === "Enter" && secTitle.trim()) { onAddSection(secTitle.trim(), secColor); showNewSec = false; } else if (e.key === "Escape") { showNewSec = false; } }} />
      <div class="sec-cols">
        {#each SEC_COLORS as c (c)}<button type="button" class="sec-dot" class:sel={secColor === c} style:background={c} onclick={() => (secColor = c)} aria-label="Color"></button>{/each}
      </div>
      <button class="btn-mini" onclick={() => { if (secTitle.trim()) { onAddSection(secTitle.trim(), secColor); showNewSec = false; } }}>Add</button>
      <button class="btn-mini" onclick={() => (showNewSec = false)}>×</button>
    </div>
  {/if}

  <div
    bind:this={listEl}
    class="scroll-area list"
    class:drop-tail={(dropActive && dropIdx === null && dropTargetItemId === null) || dropIdx === schedule.length}
    role="list"
    onscroll={() => { if (swipedId) { swipedId = null; swipePx = 0; } }}
  >
    {#each schedule as entry, idx (`${entry.entryId}-${idx}`)}
      {#if entry.sectionHeader}
        <div class="row-shell" class:drop-here={dropIdx === idx} role="listitem" onpointerdown={(e) => beginLuminaDrag(e, { kind: "schedule", entryId: entry.entryId, fromIndex: idx }, entry.sectionHeader ?? "Section")} use:dropZone={{ onOver: (p) => { if (!acceptsScheduleDrop(p)) return false; dropActive = false; dropTargetItemId = null; dropIdx = idx; return true; }, onLeave: () => { if (dropIdx === idx) dropIdx = null; }, onDrop: (p) => { dropActive = false; dropIdx = null; if (acceptsScheduleDrop(p)) onDropToSchedule(p, idx); } }} ondblclick={() => { editingSecId = entry.entryId; editingSecTitle = entry.sectionHeader ?? ""; }}>
          <div class="sec-row" style:border-left-color={entry.sectionColor || "#3b82f6"}>
            {#if editingSecId === entry.entryId}
              <input class="sec-in" bind:value={editingSecTitle} onkeydown={(e) => { if (e.key === "Enter") commitSectionEdit(entry.entryId); else if (e.key === "Escape") editingSecId = null; }} onblur={() => commitSectionEdit(entry.entryId)} />
            {:else}
              <span class="sec-badge" style:background={entry.sectionColor || "#3b82f6"}></span>
              <span class="sec-title" title="Double-click to rename">{entry.sectionHeader}</span>
            {/if}
            <div class="row-actions">
              <button class="btn-icon" title="Move Up" onclick={(e) => { e.stopPropagation(); onMoveSchedule(entry.entryId, -1); }}><Icon name="arrow-up" size={11} /></button>
              <button class="btn-icon" title="Move Down" onclick={(e) => { e.stopPropagation(); onMoveSchedule(entry.entryId, 1); }}><Icon name="arrow-down" size={11} /></button>
              <button class="btn-icon btn-del" title="Remove" onclick={(e) => { e.stopPropagation(); onRemoveSchedule(entry.entryId); }}><Icon name="x" size={11} /></button>
            </div>
          </div>
        </div>
      {:else}
        {@const item = resolveScheduleItem({ library }, entry)}
        {#if item}
          {@const rowSwipe = swipedId === entry.entryId ? Math.min(62, swipePx) : 0}
          {@const rowCue = luxoraEnabled ? (luxoraCues[`sch:${entry.entryId}`] ?? luxoraCues[`item:${item.id}`] ?? null) : null}
          <div class="row-shell" class:drop-here={dropIdx === idx} class:drop-after={dropIdx === schedule.length && idx === schedule.length - 1} onwheel={(e) => onRowWheel(e, entry.entryId)}>
            {#if rowSwipe > 20}
              <button class="swipe-del" title="Delete from schedule" onclick={(e) => { e.stopPropagation(); swipedId = null; swipePx = 0; onRemoveSchedule(entry.entryId); }}>Delete</button>
            {/if}
            <div
              class="row"
              class:is-preview={previewItemId === item.id}
              class:is-live={liveItemId === item.id}
              class:drop-bg={dropTargetItemId === item.id}
              style:transform={rowSwipe > 0 ? `translateX(-${rowSwipe}px)` : undefined}
              role="button" tabindex="0"
              onpointerdown={(e) => { if (swipedId && swipedId !== entry.entryId) { swipedId = null; swipePx = 0; } beginLuminaDrag(e, { kind: "schedule", entryId: entry.entryId, fromIndex: idx }, item.title); }}
              use:dropZone={rowDropHandlers(item, idx)}
              onclick={() => { if (rowSwipe > 20) { swipedId = null; swipePx = 0; return; } tempMenu = null; onPreviewItem(item.id); }}
              ondblclick={() => onGoLiveItem(item.id)}
              oncontextmenu={(e) => { e.preventDefault(); if (entry.inlineItem) tempMenu = { entryId: entry.entryId, x: e.clientX, y: e.clientY }; else { tempMenu = null; onContextItem(item, e.clientX, e.clientY); } }}
              onkeydown={(e) => { if (e.key === "Enter") onGoLiveItem(item.id); }}
            >
              <span class="grip-dots" title="Hold & drag to reorder">⋮⋮</span>
              <span class="idx tabular">{schedule.slice(0, idx + 1).filter((s) => !s.sectionHeader).length}</span>
              {#if viewMode === "thumb"}<ScheduleRowThumb {item} {media} />{/if}
              <div class="meta">
                <div class="title">{item.title}{#if item.audioMediaId} <span class="aud-tag" title="Linked Audio"><Icon name="music" size={9} /></span>{/if}{#if entry.inlineItem} <span class="temp-tag">TEMP</span>{/if}{#if rowCue} <span class="lux-tag" title="Luxora Lighting Cue">{formatLuxoraCueLabel(rowCue)}</span>{/if}</div>
                <div class="sub">{dropTargetItemId === item.id ? dropTargetLabel : entry.inlineItem ? (item.kind === "video" ? "temp video" : `temp slides • ${item.slides.length} sl`) : item.kind === "video" ? "video" : item.kind === "live" ? "live input" : `${item.kind} • ${item.slides.length} sl`}</div>
              </div>
              <div class="row-actions" class:pinned={confirmLiveDelId === entry.entryId}>
                <button class="btn-icon" title="Move Up" onclick={(e) => { e.stopPropagation(); onMoveSchedule(entry.entryId, -1); }}><Icon name="arrow-up" size={11} /></button>
                <button class="btn-icon" title="Move Down" onclick={(e) => { e.stopPropagation(); onMoveSchedule(entry.entryId, 1); }}><Icon name="arrow-down" size={11} /></button>
                <button class:btn-icon={confirmLiveDelId !== entry.entryId} class:btn-del={confirmLiveDelId !== entry.entryId} class:live-warn={confirmLiveDelId === entry.entryId} title={liveItemId === item.id ? (confirmLiveDelId === entry.entryId ? "Click again to remove LIVE item" : "Item is LIVE — click again to remove") : "Remove from schedule"} onclick={(e) => { e.stopPropagation(); safeRemove(entry.entryId, liveItemId === item.id); }}>{#if confirmLiveDelId === entry.entryId}Hapus?{:else}<Icon name="x" size={11} />{/if}</button>
              </div>
            </div>
          </div>
        {/if}
      {/if}
    {:else}
      <div class="empty-sch">Schedule empty. Drag songs, clips, or Bible verses here.</div>
    {/each}
  </div>
</div>

{#if tempMenu}
  <button type="button" class="ctx-backdrop" aria-label="Close menu" onclick={() => (tempMenu = null)}></button>
  <div class="tmp-menu" role="menu" style:left="{tempMenu.x}px" style:top="{tempMenu.y}px">
    <button type="button" role="menuitem" class="tmp-del" onclick={() => { const id = tempMenu?.entryId; tempMenu = null; if (id) onRemoveSchedule(id); }}>Remove from Schedule</button>
  </div>
{/if}

<style>
  .schedule-half { display: flex; flex: 1; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; }
  .schedule-half.drag-over { background: rgba(59, 130, 246, 0.06); }
  .btn-mini { display: inline-flex; align-items: center; justify-content: center; gap: 3px; height: 20px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; cursor: pointer; white-space: nowrap; }
  .btn-mini:hover { color: var(--text-primary); background: var(--bg-control); }
  .btn-del:hover { color: var(--badge-live-fg); background: var(--badge-live-bg); }
  .live-warn { height: 20px; padding: 0 6px; border: 1px solid #ef4444; border-radius: 4px; background: #dc2626; color: #fff; font-size: 10px; font-weight: 700; cursor: pointer; white-space: nowrap; }
  .row-actions.pinned { opacity: 1; }
  .ctx-backdrop { position: fixed; inset: 0; border: none; background: transparent; z-index: 95; }
  .tmp-menu { position: fixed; z-index: 96; min-width: 168px; padding: 4px; border-radius: 6px; border: 1px solid var(--border-strong); background: var(--bg-modal); box-shadow: 0 10px 26px rgba(0, 0, 0, 0.45); }
  .tmp-del { width: 100%; height: 26px; padding: 0 8px; border: none; border-radius: 4px; background: transparent; color: var(--badge-live-fg); font-size: 12px; font-weight: 600; text-align: left; cursor: pointer; }
  .tmp-del:hover { background: var(--badge-live-bg); }
  .aud-tag { display: inline-flex; align-items: center; padding: 1px 4px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); vertical-align: middle; }
  .temp-tag { font-size: 9px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: var(--badge-amber-bg); color: var(--badge-amber-fg); vertical-align: middle; }
  .lux-tag { font-size: 9px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: var(--badge-green-bg); color: var(--badge-green-fg); vertical-align: middle; }
  .list { padding: 3px 0; border-bottom: 2px solid transparent; }
  .list.drop-tail { border-bottom-color: var(--accent-preview); }
  .row-shell { position: relative; overflow: hidden; border-top: 2px solid transparent; border-bottom: 2px solid transparent; }
  .row-shell.drop-here { border-top-color: var(--accent-preview); box-shadow: inset 0 2px 0 rgba(59, 130, 246, 0.4); }
  .row-shell.drop-after { border-bottom-color: var(--accent-preview); box-shadow: inset 0 -2px 0 rgba(59, 130, 246, 0.4); }
  .swipe-del { position: absolute; right: 0; top: 0; bottom: 0; width: 62px; border: none; background: #dc2626; color: #fff; font-size: 11px; font-weight: 600; cursor: pointer; z-index: 1; }
  .row { position: relative; z-index: 2; display: flex; align-items: center; gap: 5px; padding: 5px 8px; border-left: 2px solid transparent; background: var(--bg-panel); cursor: grab; transition: transform 90ms ease-out; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .row.drop-bg { background: rgba(16, 185, 129, 0.18); outline: 1px dashed var(--accent-logo); }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-preview { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .row.is-live { border-left-color: var(--accent-live); }
  .grip-dots { font-size: 10px; color: var(--text-muted); opacity: 0.35; letter-spacing: -1px; flex-shrink: 0; pointer-events: none; }
  .row:hover .grip-dots { opacity: 0.8; }
  .idx { width: 14px; font-size: 11px; color: var(--text-muted); text-align: right; flex-shrink: 0; pointer-events: none; }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10.5px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .row-actions { display: flex; align-items: center; opacity: 0; }
  .row:hover .row-actions, .sec-row:hover .row-actions { opacity: 1; }
  .sec-form { display: flex; align-items: center; gap: 4px; padding: 5px 8px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); }
  .sec-in { flex: 1; min-width: 0; height: 22px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; }
  .sec-cols { display: flex; gap: 3px; }
  .sec-dot { width: 12px; height: 12px; border-radius: 50%; border: 1px solid var(--border-strong); cursor: pointer; padding: 0; }
  .sec-dot.sel { outline: 2px solid var(--text-primary); outline-offset: 1px; }
  .sec-row { display: flex; align-items: center; gap: 6px; padding: 4px 8px; margin: 3px 0 1px; background: var(--bg-header); border-left: 3px solid #3b82f6; cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .sec-badge { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .sec-title { flex: 1; font-size: 10px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .empty-sch { padding: 18px 12px; text-align: center; font-size: 11.5px; color: var(--text-muted); }
</style>
