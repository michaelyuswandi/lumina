<script lang="ts">
  import { tick, untrack } from "svelte";
  import BulkDeleteBar from "../../components/ui/BulkDeleteBar.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { beginLuminaDrag, dropZone } from "../../lib/drag";
  import { api } from "../../lib/ipc";
  import { setSongTempo } from "../../lib/bgIndexApi";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../lib/rangeSelect";
  import type { PresentationItem, ProjectionSnapshot, SongIndexTag, WorshipTempo } from "../../lib/types";
  import LibraryRail, { type RailFilterItem } from "./LibraryRail.svelte";
  import SmartPasteModal from "./SmartPasteModal.svelte";

  type SongViewMode = "list" | "grid";

  interface Props {
    allSongs: PresentationItem[];
    collections: string[];
    previewItemId: string | null;
    libReveal?: { itemId: string; seq: number } | null;
    songTags?: Record<string, SongIndexTag>;
    onOpenIndexer?: () => void;
    onSnapshot?: (snap: ProjectionSnapshot, notice?: string) => void;
    onPreviewItem: (itemId: string) => void;
    onGoLiveItem: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number, bulkIds?: string[]) => void;
    onDeleteMany: (itemIds: string[]) => void;
    onAddToSchedule: (itemId: string) => void;
    onNewSong: () => void;
    onEditSong: (item: PresentationItem) => void;
    onToggleFavorite: (itemId: string) => void;
    onCreateCollection: (name: string) => void;
    onDeleteCollection: (name: string) => void;
    onDropBgToItem: (mediaId: string, itemId: string) => void;
    onDropBgPresetToItem: (preset: string, itemId: string) => void;
    onDropAudioToItem: (mediaId: string, itemId: string) => void;
    onDropTemplateToItem: (templateId: string, itemId: string) => void;
  }

  let {
    allSongs, collections, previewItemId, libReveal = null, songTags, onOpenIndexer, onSnapshot,
    onPreviewItem, onGoLiveItem, onContextItem, onDeleteMany, onAddToSchedule, onNewSong, onEditSong,
    onToggleFavorite, onCreateCollection, onDeleteCollection,
    onDropBgToItem, onDropBgPresetToItem, onDropAudioToItem, onDropTemplateToItem,
  }: Props = $props();

  async function cycleTempo(e: MouseEvent, itemId: string, cur?: WorshipTempo) {
    e.stopPropagation();
    const next: WorshipTempo = cur === "slow" ? "medium" : cur === "medium" ? "fast" : "slow";
    const snap = await setSongTempo(itemId, next);
    onSnapshot?.(snap, `Tempo set to ${next.toUpperCase()}`);
  }

  let songView = $state<SongViewMode>(localStorage.getItem("lumina.songsView") === "grid" ? "grid" : "list");
  let activeFilter = $state("__all");
  let query = $state("");
  let ftsIds = $state<string[] | null>(null);
  let visibleLimit = $state(120);
  let dropSongId = $state<string | null>(null);
  let dropSongLabel = $state<string>("Drop to set BG");
  let listEl = $state<HTMLDivElement | null>(null);
  let flashId = $state<string | null>(null);
  let lastRevealSeq = 0;
  let showSmartPaste = $state(false);
  let selectedIds = $state<string[]>([]);
  let anchorId = $state<string | null>(null);
  let bulkBar = $state<{ triggerDelete: () => void } | null>(null);

  $effect(() => {
    const next = pruneSelection(untrack(() => selectedIds), allSongs.map((s) => s.id));
    if (next) selectedIds = next;
  });

  $effect(() => {
    const req = libReveal;
    if (!req || req.seq === lastRevealSeq) return;
    lastRevealSeq = req.seq;
    const allIdx = untrack(() => allSongs.findIndex((s) => s.id === req.itemId));
    if (allIdx < 0) return;
    if (untrack(() => activeFilter !== "__all" || query.trim().length > 0)) {
      const inCur = untrack(() => matchedSongs.some((s) => s.id === req.itemId));
      if (!inCur) { activeFilter = "__all"; query = ""; }
    }
    void tick().then(() => {
      const idx = matchedSongs.findIndex((s) => s.id === req.itemId);
      if (idx >= 0 && idx >= visibleLimit) visibleLimit = idx + 30;
      return tick();
    }).then(() => {
      const row = listEl?.querySelector(`[data-item-id="${CSS.escape(req.itemId)}"]`) as HTMLElement | null;
      row?.scrollIntoView({ block: "nearest", behavior: "smooth" });
      flashId = req.itemId;
      setTimeout(() => { if (flashId === req.itemId) flashId = null; }, 1200);
    });
  });

  $effect(() => {
    const q = query.trim();
    if (!q) { ftsIds = null; return; }
    const timer = setTimeout(() => {
      void api.searchSongs(q).then((ids) => (ftsIds = ids)).catch(() => (ftsIds = null));
    }, 80);
    return () => clearTimeout(timer);
  });

  $effect(() => { query; activeFilter; visibleLimit = 120; });

  function setSongView(m: SongViewMode) { songView = m; localStorage.setItem("lumina.songsView", m); }

  let favCount = $derived(allSongs.filter((i) => i.isFavorite).length);
  let railItems = $derived<RailFilterItem[]>([
    { id: "__all", label: "All Songs", icon: "music", count: allSongs.length },
    { id: "__fav", label: "Favorites", icon: "star", count: favCount, tone: "fav" },
  ]);

  let matchedSongs = $derived.by(() => {
    const base = activeFilter === "__fav" ? allSongs.filter((i) => i.isFavorite)
      : activeFilter !== "__all" ? allSongs.filter((i) => i.collections.includes(activeFilter)) : allSongs;
    const q = query.trim().toLowerCase();
    if (!q) return base;
    if (ftsIds) { const idSet = new Set(ftsIds); return base.filter((item) => idSet.has(item.id)); }
    return base.filter((item) =>
      item.title.toLowerCase().includes(q) || item.author.toLowerCase().includes(q) || item.slides.some((s) => s.lines.toLowerCase().includes(q)),
    );
  });

  let visibleSongs = $derived(matchedSongs.slice(0, visibleLimit));

  function onListScroll(e: Event) {
    if (visibleLimit >= matchedSongs.length) return;
    const el = e.currentTarget as HTMLDivElement;
    if (el.scrollHeight - el.scrollTop - el.clientHeight < 180) visibleLimit = Math.min(matchedSongs.length, visibleLimit + 120);
  }
  function handleSongClick(id: string, e: MouseEvent) {
    const res = applyRangeClick(visibleSongs.map((s) => s.id), selectedIds, anchorId, id, e);
    selectedIds = res.selected;
    anchorId = res.anchorId;
    if (!res.handled) onPreviewItem(id);
  }
  function deleteSelected() {
    if (selectedIds.length === 0) return;
    const ids = [...selectedIds];
    selectedIds = [];
    onDeleteMany(ids);
  }
</script>

<div class="songs-split">
  <LibraryRail
    items={railItems}
    activeId={activeFilter}
    onSelect={(id) => (activeFilter = id)}
    sectionTitle="Folders"
    {collections}
    activeCollection={activeFilter}
    onSelectCollection={(col) => (activeFilter = col)}
    onCreateCollection={onCreateCollection}
    onDeleteCollection={onDeleteCollection}
  />

  <div
    class="songs-main"
    use:libSelectionKeys={{
      hasSelection: selectedIds.length > 0,
      onSelectAll: () => (selectedIds = visibleSongs.map((s) => s.id)),
      onTriggerDelete: () => bulkBar?.triggerDelete(),
    }}
  >
    <div class="lib-toolbar">
      <input class="search-input" type="search" placeholder="Search songs & lyrics..." bind:value={query} />
      <span class="match-cnt tabular">{matchedSongs.length} songs</span>
      <div class="seg" role="group" aria-label="Song layout">
        <button class="seg-btn" class:active={songView === "list"} title="List View" aria-label="List View" onclick={() => setSongView("list")}><Icon name="list" size={11} /></button>
        <button class="seg-btn" class:active={songView === "grid"} title="Grid View" aria-label="Grid View" onclick={() => setSongView("grid")}><Icon name="layout-grid" size={11} /></button>
      </div>
      {#if onOpenIndexer}
        <button class="btn btn-compact" title="Batch Index Lagu & Auto-Group (AI / Offline)" onclick={onOpenIndexer}><Icon name="sparkles" size={11} /> Index</button>
      {/if}
      <button class="btn btn-compact" title="Smart Paste lirik dari internet (auto-split per 2 baris)" onclick={() => (showSmartPaste = true)}><Icon name="clipboard-paste" size={11} /> Smart Paste</button>
      <button class="btn btn-compact" title="New Song" onclick={onNewSong}><Icon name="plus" size={11} /> New Song</button>
    </div>

    <BulkDeleteBar
      bind:this={bulkBar}
      count={selectedIds.length}
      totalCount={visibleSongs.length}
      onSelectAll={() => (selectedIds = visibleSongs.map((s) => s.id))}
      onClear={() => (selectedIds = [])}
      onDelete={deleteSelected}
    />

    <div bind:this={listEl} class="scroll-area list" onscroll={onListScroll}>
      <div class:songs-grid={songView === "grid"}>
        {#each visibleSongs as item (item.id)}
          {@const stag = songTags?.[item.id]}
          <div
            data-item-id={item.id}
            class={songView === "grid" ? "song-card" : "row"}
            class:is-preview={previewItemId === item.id}
            class:is-multi-sel={selectedIds.includes(item.id)}
            class:is-flash={flashId === item.id}
            class:drop-bg={dropSongId === item.id}
            role="button" tabindex="0"
            onpointerdown={(e) => beginLuminaDrag(e, { kind: "item", itemId: item.id }, item.title)}
            use:dropZone={{
              onOver: (p) => {
                if (p.kind === "media" && p.category === "audio") { dropSongId = item.id; dropSongLabel = "Drop to link Audio ♪"; return true; }
                if (p.kind === "media" && p.category !== "audio") { dropSongId = item.id; dropSongLabel = "Drop to set BG"; return true; }
                if (p.kind === "bgPreset") { dropSongId = item.id; dropSongLabel = "Drop to set Shader BG"; return true; }
                if (p.kind === "template") { dropSongId = item.id; dropSongLabel = "Drop to apply Template"; return true; }
                return false;
              },
              onLeave: () => { if (dropSongId === item.id) dropSongId = null; },
              onDrop: (p) => {
                dropSongId = null;
                if (p.kind === "media" && p.category === "audio") onDropAudioToItem(p.mediaId, item.id);
                else if (p.kind === "media" && p.category !== "audio") onDropBgToItem(p.mediaId, item.id);
                else if (p.kind === "bgPreset") onDropBgPresetToItem(p.preset, item.id);
                else if (p.kind === "template") onDropTemplateToItem(p.templateId, item.id);
              },
            }}
            onclick={(e) => handleSongClick(item.id, e)}
            ondblclick={() => onGoLiveItem(item.id)}
            oncontextmenu={(e) => { e.preventDefault(); onContextItem(item, e.clientX, e.clientY, selectedIds.length > 1 && selectedIds.includes(item.id) ? selectedIds : undefined); }}
            onkeydown={(e) => { if (e.key === "Enter") onGoLiveItem(item.id); }}
          >
            <button class="fav-btn" class:on={item.isFavorite} title={item.isFavorite ? "Remove Favorite" : "Mark Favorite"} onclick={(e) => { e.stopPropagation(); onToggleFavorite(item.id); }}><Icon name="star" size={11} filled={item.isFavorite} /></button>
            <div class="meta">
              <div class="title">{#if item.audioMediaId}<span class="aud-ico" title="Linked Audio"><Icon name="music" size={10} /></span>{/if}{item.title}</div>
              <div class="sub">{dropSongId === item.id ? dropSongLabel : `${item.author || "Unknown"} • ${item.slides.length} slides${item.collections.length ? ` • ${item.collections.join(", ")}` : ""}`}</div>
            </div>
            <button class="tempo-chip {stag?.tempo ?? 'none'}" title="Klik untuk ganti Tempo (Slow / Med / Fast)" onclick={(e) => cycleTempo(e, item.id, stag?.tempo)}>{stag?.tempo === "slow" ? "SLOW" : stag?.tempo === "fast" ? "FAST" : stag?.tempo === "medium" ? "MED" : "TMP"}</button>
            <button class="row-edit-btn" title="Edit Song" aria-label="Edit Song" onclick={(e) => { e.stopPropagation(); onEditSong(item); }}><Icon name="pencil" size={10} /></button>
            <button class="btn-icon" title="Add to Schedule" aria-label="Add to Schedule" onclick={(e) => { e.stopPropagation(); onAddToSchedule(item.id); }}><Icon name="plus" size={12} /></button>
          </div>
        {:else}
          <div class="cap-note">No songs match this filter.</div>
        {/each}
      </div>
      {#if matchedSongs.length > visibleSongs.length}
        <div class="cap-note tabular">Showing {visibleSongs.length} of {matchedSongs.length} — scroll for more</div>
      {/if}
    </div>
  </div>
</div>

<SmartPasteModal
  open={showSmartPaste}
  existingIds={allSongs.map((s) => s.id)}
  onClose={() => (showSmartPaste = false)}
  onSaved={(snap, msg, newItemId) => {
    onSnapshot?.(snap, msg);
    if (activeFilter !== "__all") activeFilter = "__all";
    if (newItemId) onPreviewItem(newItemId);
  }}
/>

<style>
  .songs-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .songs-main { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .lib-toolbar { display: flex; align-items: center; gap: 6px; padding: 6px 10px; min-width: 0; border-bottom: 1px solid var(--border-hairline); }
  .search-input { width: 0; flex: 1 1 0; max-width: 360px; min-width: 120px; height: 24px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12px; outline: none; }
  .match-cnt { margin-left: auto; font-size: 10.5px; color: var(--text-muted); }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { display: inline-flex; align-items: center; justify-content: center; height: 22px; padding: 0 7px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .list { padding: 4px 0; overflow-x: hidden; }
  .songs-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(215px, 1fr)); gap: 7px; padding: 8px 10px; }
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
  .cap-note { grid-column: 1 / -1; padding: 14px 10px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
