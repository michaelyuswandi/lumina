<script lang="ts">
  import { tick, untrack } from "svelte";
  import BulkDeleteBar from "../../components/ui/BulkDeleteBar.svelte";
  import GridSizeControl from "../../components/ui/GridSizeControl.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import IconButton from "../../components/ui/IconButton.svelte";
  import { importPresentationFiles } from "../../lib/deckImport";
  import { beginLuminaDrag } from "../../lib/drag";
  import { pickPresentationFiles } from "../../lib/presentationApi";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../lib/rangeSelect";
  import { loadGridSize, saveStoredStr, type GridSize } from "../../lib/split";
  import type { PresentationItem, ProjectionSnapshot } from "../../lib/types";
  import AiDeckModal from "./AiDeckModal.svelte";
  import LibraryRail, { type RailFilterItem } from "./LibraryRail.svelte";

  type DeckFilter = "all" | "fav" | "presentation" | "image" | "stream" | "room";
  type DeckViewMode = "list" | "grid";

  interface Props {
    library: PresentationItem[];
    previewItemId: string | null;
    libReveal?: { itemId: string; seq: number } | null;
    onPreviewItem: (itemId: string) => void;
    onGoLiveItem: (itemId: string) => void;
    onAddToSchedule: (itemId: string) => void;
    onNewDeck: () => void;
    onEditDeck: (item: PresentationItem) => void;
    onToggleFavorite: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number, bulkIds?: string[]) => void;
    onDeleteMany: (itemIds: string[]) => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let {
    library, previewItemId, libReveal = null, onPreviewItem, onGoLiveItem, onAddToSchedule,
    onNewDeck, onEditDeck, onToggleFavorite, onContextItem, onDeleteMany, onSnapshot,
  }: Props = $props();

  let query = $state("");
  let filter = $state<DeckFilter>("all");
  let viewMode = $state<DeckViewMode>(localStorage.getItem("lumina.decksView") === "grid" ? "grid" : "list");
  let gridSize = $state<GridSize>(loadGridSize("lumina.decksGridSize", "m"));
  const DECK_GRID_MIN: Record<GridSize, number> = { xs: 140, s: 180, m: 220, l: 280 };
  let importing = $state(false);
  let showAiModal = $state(false);
  let statusMsg = $state<string | null>(null);
  let listEl = $state<HTMLDivElement | null>(null);
  let flashId = $state<string | null>(null);
  let lastRevealSeq = 0;
  let selectedIds = $state<string[]>([]);
  let anchorId = $state<string | null>(null);
  let bulkBar = $state<{ triggerDelete: () => void } | null>(null);

  $effect(() => {
    const req = libReveal;
    if (!req || req.seq === lastRevealSeq) return;
    lastRevealSeq = req.seq;
    if (!untrack(() => decks.some((d) => d.id === req.itemId))) return;
    if (!untrack(() => filtered.some((d) => d.id === req.itemId))) {
      filter = "all"; query = "";
    }
    void tick().then(() => {
      const row = listEl?.querySelector(`[data-item-id="${CSS.escape(req.itemId)}"]`) as HTMLElement | null;
      row?.scrollIntoView({ block: "nearest", behavior: "smooth" });
      flashId = req.itemId;
      setTimeout(() => { if (flashId === req.itemId) flashId = null; }, 1200);
    });
  });

  function setView(m: DeckViewMode) { viewMode = m; localStorage.setItem("lumina.decksView", m); }
  function setGridSize(sz: GridSize) { gridSize = sz; saveStoredStr("lumina.decksGridSize", sz); }

  let decks = $derived(
    library.filter((i) => i.kind === "presentation" || i.kind === "image" || i.kind === "announcement"),
  );
  $effect(() => {
    const next = pruneSelection(untrack(() => selectedIds), decks.map((d) => d.id));
    if (next) selectedIds = next;
  });

  function handleDeckClick(id: string, e: MouseEvent) {
    const res = applyRangeClick(filtered.map((d) => d.id), selectedIds, anchorId, id, e);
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

  let railItems = $derived<RailFilterItem[]>([
    { id: "all", label: "All Decks", icon: "layers", count: decks.length },
    { id: "fav", label: "Favorites", icon: "star", count: decks.filter((d) => d.isFavorite).length, tone: "fav" },
    { id: "presentation", label: "Presentations", icon: "file-text", count: decks.filter((d) => d.kind === "presentation").length },
    { id: "image", label: "Image / Warta", icon: "image", count: decks.filter((d) => d.kind === "image" || d.kind === "announcement").length },
    { id: "stream", label: "Stream Enabled", icon: "cast", count: decks.filter((d) => d.sendToStream !== false).length },
    { id: "room", label: "Room Only", icon: "monitor", count: decks.filter((d) => d.sendToStream === false).length },
  ]);

  let filtered = $derived.by(() => {
    const base = decks.filter((d) => {
      if (filter === "fav") return d.isFavorite;
      if (filter === "presentation") return d.kind === "presentation";
      if (filter === "image") return d.kind === "image" || d.kind === "announcement";
      if (filter === "stream") return d.sendToStream !== false;
      if (filter === "room") return d.sendToStream === false;
      return true;
    });
    const q = query.trim().toLowerCase();
    if (!q) return base;
    return base.filter(
      (d) =>
        d.title.toLowerCase().includes(q) ||
        d.author.toLowerCase().includes(q) ||
        d.slides.some(
          (s) =>
            s.lines.toLowerCase().includes(q) ||
            (s.elements ?? []).some((el) => el.text.toLowerCase().includes(q)),
        ),
    );
  });

  async function handleImport() {
    if (importing) return;
    try {
      const paths = await pickPresentationFiles();
      if (paths.length === 0) return;
      importing = true;
      const snap = await importPresentationFiles(paths, true, (msg) => { statusMsg = msg; });
      if (snap) onSnapshot(snap, `Imported presentation (${paths.length} file(s))`);
    } catch (err) {
      statusMsg = err instanceof Error ? err.message : String(err);
    } finally {
      importing = false;
      setTimeout(() => { if (!importing) statusMsg = null; }, 2200);
    }
  }
</script>

<div class="decks-split">
  <LibraryRail items={railItems} activeId={filter} onSelect={(id) => (filter = id as DeckFilter)} />

  <div
    class="decks-wrap"
    use:libSelectionKeys={{
      hasSelection: selectedIds.length > 0,
      onSelectAll: () => (selectedIds = filtered.map((d) => d.id)),
      onTriggerDelete: () => bulkBar?.triggerDelete(),
    }}
  >
    <div class="decks-toolbar">
      <input class="search-input" type="search" placeholder="Search decks…" bind:value={query} />
      <div class="seg" role="group" aria-label="Deck layout">
        <button type="button" class="seg-btn" class:active={viewMode === "list"} title="List View" onclick={() => setView("list")}><Icon name="list" size={11} /></button>
        <button type="button" class="seg-btn" class:active={viewMode === "grid"} title="Grid View" onclick={() => setView("grid")}><Icon name="layout-grid" size={11} /></button>
      </div>
      {#if viewMode === "grid"}<GridSizeControl value={gridSize} onChange={setGridSize} title="Deck Card Size" />{/if}
      <IconButton icon="plus" label="New" tooltip="Create New Presentation Deck" onclick={onNewDeck} />
      <IconButton icon="sparkles" label="AI" tooltip="AI / Smart Deck Builder" variant="primary" onclick={() => (showAiModal = true)} />
      <IconButton icon="folder-input" label={importing ? "…" : "Import"} tooltip="Import PDF, PPTX, Keynote, HTML, Images, or Video" disabled={importing} onclick={handleImport} />
    </div>

    {#if statusMsg}<div class="imp-status">{statusMsg}</div>{/if}

    <BulkDeleteBar
      bind:this={bulkBar}
      count={selectedIds.length}
      totalCount={filtered.length}
      onSelectAll={() => (selectedIds = filtered.map((d) => d.id))}
      onClear={() => (selectedIds = [])}
      onDelete={deleteSelected}
    />

    <div bind:this={listEl} class="scroll-area list">
      <div class:decks-grid={viewMode === "grid"} style:--deck-min="{DECK_GRID_MIN[gridSize]}px">
        {#each filtered as deck (deck.id)}
          <div
            data-item-id={deck.id}
            class={viewMode === "grid" ? "deck-card" : "row"}
            class:is-preview={previewItemId === deck.id}
            class:is-multi-sel={selectedIds.includes(deck.id)}
            class:is-flash={flashId === deck.id}
            role="button"
            tabindex="0"
            onpointerdown={(e) => beginLuminaDrag(e, { kind: "item", itemId: deck.id }, deck.title)}
            onclick={(e) => handleDeckClick(deck.id, e)}
            ondblclick={() => onGoLiveItem(deck.id)}
            oncontextmenu={(e) => { e.preventDefault(); onContextItem(deck, e.clientX, e.clientY, selectedIds.length > 1 && selectedIds.includes(deck.id) ? selectedIds : undefined); }}
            onkeydown={(e) => { if (e.key === "Enter") onGoLiveItem(deck.id); }}
          >
            <button type="button" class="fav-btn" class:on={deck.isFavorite} title={deck.isFavorite ? "Remove Favorite" : "Favorite Deck"} onclick={(e) => { e.stopPropagation(); onToggleFavorite(deck.id); }}>
              <Icon name="star" size={12} filled={deck.isFavorite} />
            </button>
            <div class="meta">
              <div class="title">{deck.title}</div>
              <div class="sub tabular">
                {deck.slides.length} sl
                <span class="tag" class:room={deck.sendToStream === false}>{deck.sendToStream === false ? "ROOM" : "STRM"}</span>
                {#if deck.loopEnabled}<span class="tag loop"><Icon name="repeat" size={9} /> {deck.loopIntervalSec ?? 8}s</span>{/if}
              </div>
            </div>
            <button type="button" class="row-edit-btn" title="Edit Deck" onclick={(e) => { e.stopPropagation(); onEditDeck(deck); }}><Icon name="pencil" size={11} /></button>
            <button type="button" class="btn-icon" title="Add to Schedule" onclick={(e) => { e.stopPropagation(); onAddToSchedule(deck.id); }}><Icon name="plus" size={12} /></button>
          </div>
        {:else}
          <div class="empty-note">No presentation decks yet. Click <strong>New</strong> or <strong>Import</strong> (.pdf, .pptx, .key, images, videos).</div>
        {/each}
      </div>
    </div>

    {#if showAiModal}<AiDeckModal onClose={() => (showAiModal = false)} {onSnapshot} />{/if}
  </div>
</div>

<style>
  .decks-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .decks-wrap { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .decks-toolbar { display: flex; align-items: center; gap: 6px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); }
  .search-input { width: 0; flex: 1 1 0; max-width: 340px; min-width: 100px; height: 24px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12px; outline: none; margin-right: auto; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { display: inline-flex; align-items: center; justify-content: center; height: 22px; padding: 0 7px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .imp-status { padding: 4px 10px; font-size: 10.5px; color: var(--badge-blue-fg); background: var(--badge-blue-bg); border-bottom: 1px solid var(--border-hairline); }
  .list { padding: 4px 0; overflow-x: hidden; }
  .decks-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--deck-min, 220px), 1fr)); gap: 7px; padding: 8px 10px; }
  .deck-card { display: flex; align-items: center; gap: 7px; padding: 8px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; min-width: 0; }
  .deck-card:hover { border-color: var(--border-strong); background: var(--bg-row-hover); }
  .deck-card.is-preview { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .row { display: flex; align-items: center; gap: 7px; min-width: 0; padding: 5px 10px; border-left: 2px solid transparent; border-bottom: 1px solid var(--border-hairline); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-preview, .row.is-multi-sel { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .deck-card.is-multi-sel { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); background: var(--bg-row-selected); }
  .row.is-flash, .deck-card.is-flash { box-shadow: inset 0 0 0 1px var(--accent-preview); background: rgba(59, 130, 246, 0.22); }
  .fav-btn { width: 16px; height: 16px; padding: 0; border: none; background: transparent; color: var(--text-muted); cursor: pointer; flex-shrink: 0; opacity: 0.45; display: inline-flex; align-items: center; justify-content: center; }
  .fav-btn.on { color: #fbbf24; opacity: 1; }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { display: flex; align-items: center; gap: 4px; font-size: 10px; color: var(--text-secondary); margin-top: 2px; }
  .tag { display: inline-flex; align-items: center; gap: 2px; font-family: var(--font-mono); font-size: 9px; font-weight: 600; padding: 0 4px; border-radius: 3px; background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .tag.room { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .tag.loop { background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .row-edit-btn { opacity: 0; width: 20px; height: 20px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-secondary); cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center; }
  .row:hover .row-edit-btn, .deck-card:hover .row-edit-btn, .is-preview .row-edit-btn { opacity: 1; }
  .empty-note { grid-column: 1 / -1; padding: 24px 12px; text-align: center; font-size: 11px; color: var(--text-muted); line-height: 1.5; }
</style>
