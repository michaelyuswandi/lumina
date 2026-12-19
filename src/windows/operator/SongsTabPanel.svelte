<script lang="ts">
  import { tick, untrack } from "svelte";
  import BulkDeleteBar from "../../components/ui/BulkDeleteBar.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { setSongTempo } from "../../lib/bgIndexApi";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../lib/rangeSelect";
  import { scheduleSearchApi, type SearchScope, type SongMatchCandidate } from "../../lib/scheduleSearchApi";
  import type { PresentationItem, ProjectionSnapshot, SongIndexTag, WorshipTempo } from "../../lib/types";
  import LibraryRail, { type RailFilterItem } from "./LibraryRail.svelte";
  import SmartPasteModal from "./SmartPasteModal.svelte";
  import SongListRow from "./SongListRow.svelte";
  import SongSearchBar from "./SongSearchBar.svelte";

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
  let searchScope = $state<SearchScope>("all");
  let smartHits = $state<SongMatchCandidate[] | null>(null);
  let searchSeq = 0;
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
    const sc = searchScope;
    if (!q) { searchSeq += 1; smartHits = null; return; }
    const seq = ++searchSeq;
    const timer = setTimeout(() => {
      void scheduleSearchApi.smartSearchItems(q, 200, sc)
        .then((hits) => { if (seq === searchSeq) smartHits = hits; })
        .catch(() => { if (seq === searchSeq) smartHits = null; });
    }, 90);
    return () => clearTimeout(timer);
  });

  $effect(() => { query; searchScope; activeFilter; visibleLimit = 120; });

  function setSongView(m: SongViewMode) { songView = m; localStorage.setItem("lumina.songsView", m); }

  let favCount = $derived(allSongs.filter((i) => i.isFavorite).length);
  let railItems = $derived<RailFilterItem[]>([
    { id: "__all", label: "All Songs", icon: "music", count: allSongs.length },
    { id: "__fav", label: "Favorites", icon: "star", count: favCount, tone: "fav" },
  ]);

  let hitById = $derived(new Map((smartHits ?? []).map((h) => [h.itemId, h])));
  let matchedSongs = $derived.by(() => {
    const base = activeFilter === "__fav" ? allSongs.filter((i) => i.isFavorite)
      : activeFilter !== "__all" ? allSongs.filter((i) => i.collections.includes(activeFilter)) : allSongs;
    const q = query.trim().toLowerCase();
    if (!q) return base;
    if (smartHits) {
      const byId = new Map(base.map((item) => [item.id, item]));
      const ranked: PresentationItem[] = [];
      for (const h of smartHits) { const it = byId.get(h.itemId); if (it) ranked.push(it); }
      return ranked;
    }
    return base.filter((item) =>
      (searchScope !== "lyrics" && searchScope !== "author" && item.title.toLowerCase().includes(q)) ||
      (searchScope !== "title" && searchScope !== "lyrics" && item.author.toLowerCase().includes(q)) ||
      (searchScope !== "title" && searchScope !== "author" && item.slides.some((s) => s.lines.toLowerCase().includes(q))),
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
    {onCreateCollection}
    {onDeleteCollection}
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
      <SongSearchBar {query} scope={searchScope} matchCount={matchedSongs.length} onQueryChange={(v) => (query = v)} onScopeChange={(s) => (searchScope = s)} />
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
          <SongListRow
            {item} {songView} {query}
            hit={query.trim() ? (hitById.get(item.id) ?? null) : null}
            stag={songTags?.[item.id]}
            isPreview={previewItemId === item.id}
            isMultiSel={selectedIds.includes(item.id)}
            isFlash={flashId === item.id}
            dropLabel={dropSongId === item.id ? dropSongLabel : null}
            onClick={(e) => handleSongClick(item.id, e)}
            onGoLive={() => onGoLiveItem(item.id)}
            onContext={(x, y) => onContextItem(item, x, y, selectedIds.length > 1 && selectedIds.includes(item.id) ? selectedIds : undefined)}
            onToggleFavorite={() => onToggleFavorite(item.id)}
            onCycleTempo={(e, cur) => cycleTempo(e, item.id, cur)}
            onEdit={() => onEditSong(item)}
            onAddToSchedule={() => onAddToSchedule(item.id)}
            onDropOver={(lbl) => { dropSongId = item.id; dropSongLabel = lbl; }}
            onDropLeave={() => { if (dropSongId === item.id) dropSongId = null; }}
            onDropBg={(mid) => onDropBgToItem(mid, item.id)}
            onDropPreset={(pre) => onDropBgPresetToItem(pre, item.id)}
            onDropAudio={(mid) => onDropAudioToItem(mid, item.id)}
            onDropTemplate={(tid) => onDropTemplateToItem(tid, item.id)}
          />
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
  .seg { display: inline-flex; margin-left: auto; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { display: inline-flex; align-items: center; justify-content: center; height: 22px; padding: 0 7px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .list { padding: 4px 0; overflow-x: hidden; }
  .songs-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(215px, 1fr)); gap: 7px; padding: 8px 10px; }
  .cap-note { grid-column: 1 / -1; padding: 14px 10px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
