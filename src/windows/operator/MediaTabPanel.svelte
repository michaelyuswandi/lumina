<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import BulkDeleteBar from "../../components/ui/BulkDeleteBar.svelte";
  import GridSizeControl from "../../components/ui/GridSizeControl.svelte";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../lib/rangeSelect";
  import { loadGridSize, saveStoredStr, type GridSize } from "../../lib/split";
  import { enqueueThumbnails } from "../../lib/thumb";
  import type { MediaAsset, MediaIndexTag, ProjectionSnapshot } from "../../lib/types";
  import LibraryRail, { type RailFilterItem } from "./LibraryRail.svelte";
  import LiveInputModal from "./LiveInputModal.svelte";
  import MediaAssetItem from "./MediaAssetItem.svelte";
  import MediaContextMenu from "./MediaContextMenu.svelte";
  import MotionLyricImportModal from "./MotionLyricImportModal.svelte";

  type MediaTypeFilter = "all" | "video" | "image" | "audio" | "live";
  type LibViewMode = "list" | "grid";
  const MEDIA_EXT = /\.(mp4|mov|m4v|webm|mkv|png|jpe?g|webp|mp3|wav|m4a|aac|ogg|flac)$/i;

  interface Props {
    media: MediaAsset[]; mediaCollections: string[]; globalBgMediaId: string | null;
    audioTrackId: string | null; hasPreviewItem: boolean;
    mediaTags?: Record<string, MediaIndexTag>;
    onImportMedia: () => void; onImportPaths: (paths: string[]) => void;
    onRemoveMedia: (mediaId: string) => void;
    onRemoveMediaMany: (mediaIds: string[]) => void;
    onProjectMedia: (mediaId: string, target: "preview" | "live" | "schedule") => void;
    onCreateImageDeck: (title: string, mediaIds: string[]) => void;
    onSetBgForItem: (mediaId: string | null) => void; onSetBgGlobal: (mediaId: string | null) => void;
    onLoadAudio: (mediaId: string) => void; onQueueAudio: (mediaId: string) => void; onToggleFavorite: (mediaId: string) => void;
    onSetMediaCollections: (mediaId: string, collections: string[]) => void;
    onCreateMediaCollection: (name: string) => void; onDeleteMediaCollection: (name: string) => void;
    onInspectMedia: (asset: MediaAsset) => void;
    onSnapshot: (snap: ProjectionSnapshot) => void;
    onOpenIndexer?: () => void;
  }

  let {
    media, mediaCollections, globalBgMediaId, audioTrackId, hasPreviewItem, mediaTags,
    onImportMedia, onImportPaths, onRemoveMedia, onRemoveMediaMany, onProjectMedia, onCreateImageDeck,
    onSetBgForItem, onSetBgGlobal, onLoadAudio, onQueueAudio, onToggleFavorite,
    onSetMediaCollections, onCreateMediaCollection, onDeleteMediaCollection, onInspectMedia, onSnapshot, onOpenIndexer,
  }: Props = $props();

  let typeFilter = $state<MediaTypeFilter>("all");
  let activeGroup = $state("__all");
  let query = $state("");
  let viewMode = $state<LibViewMode>(localStorage.getItem("lumina.mediaView") === "list" ? "list" : "grid");
  let gridSize = $state<GridSize>(loadGridSize("lumina.mediaGridSize", "m"));
  let visibleLimit = $state(120);
  let ctxState = $state<{ asset: MediaAsset; x: number; y: number } | null>(null);
  let deckMode = $state(false);
  let showLiveModal = $state(false);
  let showMotionModal = $state(false);
  let deckTitle = $state("Warta Jemaat");
  let selectedIds = $state<string[]>([]);
  let multiIds = $state<string[]>([]);
  let anchorId = $state<string | null>(null);
  let bulkBar = $state<{ triggerDelete: () => void } | null>(null);
  let osDropActive = $state(false);

  $effect(() => { enqueueThumbnails(media, onSnapshot); });
  $effect(() => {
    const next = pruneSelection(untrack(() => multiIds), media.map((m) => m.id));
    if (next) multiIds = next;
  });

  onMount(() => {
    let unlisten: (() => void) | undefined;
    void getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "over") osDropActive = true;
        else if (event.payload.type === "leave") osDropActive = false;
        else if (event.payload.type === "drop") {
          osDropActive = false;
          const valid = event.payload.paths.filter((p) => MEDIA_EXT.test(p));
          if (valid.length > 0) onImportPaths(valid);
        }
      })
      .then((fn) => (unlisten = fn)).catch(() => {});
    return () => unlisten?.();
  });

  function setView(m: LibViewMode) { viewMode = m; localStorage.setItem("lumina.mediaView", m); }
  function setGridSize(s: GridSize) { gridSize = s; saveStoredStr("lumina.mediaGridSize", s); }
  function mediaCategory(m: MediaAsset): Exclude<MediaTypeFilter, "all"> {
    if (m.kind === "liveInput" || m.path.startsWith("live://")) return "live";
    if (m.kind === "audio" || m.mime.startsWith("audio/")) return "audio";
    if (m.kind === "bgVideo" || m.kind === "clipVideo" || m.mime.startsWith("video/")) return "video";
    return "image";
  }
  function togglePick(id: string, e?: MouseEvent) {
    if (e?.shiftKey) {
      const res = applyRangeClick(visibleMedia.map((m) => m.id), selectedIds, anchorId, id, { shiftKey: true, metaKey: true });
      selectedIds = res.selected;
      anchorId = res.anchorId;
      return;
    }
    anchorId = id;
    selectedIds = selectedIds.includes(id) ? selectedIds.filter((x) => x !== id) : [...selectedIds, id];
  }
  function handleCardClick(asset: MediaAsset, e: MouseEvent) {
    if (deckMode) { togglePick(asset.id, e); return; }
    const res = applyRangeClick(visibleMedia.map((m) => m.id), multiIds, anchorId, asset.id, e);
    multiIds = res.selected;
    anchorId = res.anchorId;
    if (res.handled) return;
    if (mediaCategory(asset) === "audio") onLoadAudio(asset.id);
    else onProjectMedia(asset.id, "preview");
  }
  function removeSelected() {
    if (multiIds.length === 0) return;
    const ids = [...multiIds];
    multiIds = [];
    onRemoveMediaMany(ids);
  }

  let nonLogoMedia = $derived(media.filter((m) => m.kind !== "logo"));
  let counts = $derived.by(() => {
    let video = 0, image = 0, audio = 0, live = 0, fav = 0;
    for (const m of nonLogoMedia) {
      const c = mediaCategory(m);
      if (c === "video") video++;
      else if (c === "image") image++;
      else if (c === "audio") audio++;
      else live++;
      if (m.isFavorite) fav++;
    }
    return { all: nonLogoMedia.length, video, image, audio, live, fav };
  });

  let railItems = $derived<RailFilterItem[]>([
    { id: "type:all", label: "All Media", icon: "layers", count: counts.all },
    { id: "type:video", label: "Video", icon: "video", count: counts.video },
    { id: "type:image", label: "Images", icon: "image", count: counts.image },
    { id: "type:audio", label: "Audio", icon: "music", count: counts.audio },
    { id: "type:live", label: "Inputs", icon: "cast", count: counts.live, tone: "live" },
    { id: "group:__fav", label: "Favorites", icon: "star", count: counts.fav, tone: "fav" },
  ]);

  let activeRailId = $derived(
    activeGroup === "__fav" ? "group:__fav" : activeGroup !== "__all" ? "" : `type:${typeFilter}`,
  );

  function selectRail(id: string) {
    deckMode = false;
    visibleLimit = 120;
    if (id === "group:__fav") { activeGroup = "__fav"; typeFilter = "all"; }
    else if (id.startsWith("type:")) { activeGroup = "__all"; typeFilter = id.slice(5) as MediaTypeFilter; }
  }

  let filteredMedia = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return nonLogoMedia.filter((m) => {
      if (deckMode && mediaCategory(m) !== "image") return false;
      if (typeFilter !== "all" && mediaCategory(m) !== typeFilter) return false;
      if (activeGroup === "__fav" && !m.isFavorite) return false;
      if (activeGroup !== "__all" && activeGroup !== "__fav" && !m.collections.includes(activeGroup)) return false;
      if (q && !m.name.toLowerCase().includes(q)) return false;
      return true;
    });
  });
  let visibleMedia = $derived(filteredMedia.slice(0, visibleLimit));
  let ctxAsset = $derived(ctxState ? (media.find((m) => m.id === ctxState?.asset.id) ?? null) : null);
</script>

<div class="media-split">
  <LibraryRail
    items={railItems} activeId={activeRailId} onSelect={selectRail} sectionTitle="Folders"
    collections={mediaCollections} activeCollection={activeGroup}
    onSelectCollection={(col) => { deckMode = false; typeFilter = "all"; activeGroup = col; visibleLimit = 120; }}
    onCreateCollection={onCreateMediaCollection} onDeleteCollection={onDeleteMediaCollection}
  />

  <div
    class="media-main"
    use:libSelectionKeys={{
      hasSelection: !deckMode && multiIds.length > 0,
      onSelectAll: () => { if (!deckMode) multiIds = visibleMedia.map((m) => m.id); },
      onTriggerDelete: () => { if (!deckMode) bulkBar?.triggerDelete(); },
    }}
  >
    <div class="media-toolbar">
      <input class="search-input" type="search" placeholder="Filter media..." bind:value={query} />
      <div class="type-seg view-seg">
        <button class="type-btn" class:active={viewMode === "grid"} onclick={() => setView("grid")}>Grid</button>
        <button class="type-btn" class:active={viewMode === "list"} onclick={() => setView("list")}>List</button>
      </div>
      {#if viewMode === "grid"}
        <GridSizeControl value={gridSize} onChange={setGridSize} title="Grid thumbnail size" />
      {/if}
      <button class="btn btn-compact motion-add" title="Import Motion Lyric Pack (.mov/.webm Alpha atau .mp4 Screen Blend)" onclick={() => (showMotionModal = true)}>+Motion</button>
      <button class="btn btn-compact" class:active-chip={deckMode} title="Multi-Slide Image Deck" onclick={() => { deckMode = !deckMode; selectedIds = []; multiIds = []; if (deckMode) { typeFilter = "image"; activeGroup = "__all"; } }}>+Deck</button>
      <button class="btn btn-compact live-add" title="Add HDMI, HTML, RTMP/RTSP, or NDI Live Input" onclick={() => (showLiveModal = true)}>+Live</button>
      {#if onOpenIndexer}
        <button class="btn btn-compact" title="Batch Index Videos & Auto-Group (Hemat Quota AI)" onclick={onOpenIndexer}>Index</button>
      {/if}
      <button class="btn btn-compact" onclick={onImportMedia}>+Add</button>
      {#if globalBgMediaId}
        <button class="btn btn-compact" title="Clear Global BG" onclick={() => onSetBgGlobal(null)}>Clr BG</button>
      {/if}
    </div>

    {#if !deckMode}
      <BulkDeleteBar
        bind:this={bulkBar}
        count={multiIds.length}
        totalCount={visibleMedia.length}
        onSelectAll={() => (multiIds = visibleMedia.map((m) => m.id))}
        onClear={() => (multiIds = [])}
        onDelete={removeSelected}
      />
    {/if}

    {#if deckMode}
      <div class="deck-bar">
        <input class="deck-input" placeholder="Deck title (e.g. Warta Jemaat)" bind:value={deckTitle} />
        <button class="btn btn-compact active-chip" disabled={selectedIds.length === 0} onclick={() => { onCreateImageDeck(deckTitle, selectedIds); deckMode = false; selectedIds = []; }}>
          Save Deck ({selectedIds.length})
        </button>
      </div>
    {/if}

    <div
      class="scroll-area media-list" class:os-drop={osDropActive}
      onscroll={(e) => {
        if (visibleLimit >= filteredMedia.length) return;
        const el = e.currentTarget as HTMLDivElement;
        if (el.scrollHeight - el.scrollTop - el.clientHeight < 180) visibleLimit = Math.min(filteredMedia.length, visibleLimit + 120);
      }}
    >
      <div class={viewMode === "grid" ? `media-grid size-${gridSize}` : ""}>
        {#each visibleMedia as asset (asset.id)}
          <MediaAssetItem
            {asset} cat={mediaCategory(asset)} {viewMode} {deckMode} picked={selectedIds.includes(asset.id)}
            multiSelected={!deckMode && multiIds.includes(asset.id)}
            isLiveBg={globalBgMediaId === asset.id} isAudioLoaded={audioTrackId === asset.id} {hasPreviewItem}
            indexTag={mediaTags?.[asset.id]}
            onTogglePick={togglePick} onCardClick={handleCardClick} {onProjectMedia} {onLoadAudio} {onQueueAudio} {onToggleFavorite}
            {onInspectMedia} {onSetBgForItem} {onSetBgGlobal} onContext={(a, x, y) => (ctxState = { asset: a, x, y })}
          />
        {:else}
          <div class="empty-hint">Drop Video, Image, or Audio files here — or click +Add / +Live.</div>
        {/each}
      </div>
    </div>
  </div>
</div>

{#if showLiveModal}<LiveInputModal onAdded={onSnapshot} onClose={() => (showLiveModal = false)} />{/if}
{#if showMotionModal}<MotionLyricImportModal onImported={onSnapshot} onClose={() => (showMotionModal = false)} />{/if}
{#if ctxAsset && ctxState}
  <MediaContextMenu
    asset={ctxAsset} collections={mediaCollections} x={ctxState.x} y={ctxState.y}
    onClose={() => (ctxState = null)} onPlayLive={() => onProjectMedia(ctxAsset.id, "live")}
    onAddSchedule={() => onProjectMedia(ctxAsset.id, "schedule")} onSetItemBg={() => onSetBgForItem(ctxAsset.id)}
    onSetGlobalBg={() => onSetBgGlobal(ctxAsset.id)} onLoadAudio={() => onLoadAudio(ctxAsset.id)}
    onToggleFavorite={() => onToggleFavorite(ctxAsset.id)} onSetCollections={(cols) => onSetMediaCollections(ctxAsset.id, cols)}
    onInspect={() => onInspectMedia(ctxAsset)} onRemove={() => onRemoveMedia(ctxAsset.id)}
    bulkCount={!deckMode && multiIds.includes(ctxAsset.id) ? multiIds.length : 0}
    onRemoveMany={removeSelected}
  />
{/if}

<style>
  .media-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .media-main { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .media-toolbar { display: flex; align-items: center; gap: 5px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); min-width: 0; }
  .search-input { width: 0; flex: 1 1 0; max-width: 280px; min-width: 90px; height: 22px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 11.5px; outline: none; margin-right: auto; }
  .type-seg { display: inline-flex; min-width: 0; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .view-seg { flex: 0 0 auto; }
  .type-btn { height: 22px; padding: 0 8px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .type-btn:last-child { border-right: none; }
  .type-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .live-add { border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .motion-add { border-color: var(--badge-purple-border); background: var(--badge-purple-bg); color: var(--badge-purple-fg); font-weight: 600; }
  .active-chip { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .deck-bar { display: flex; gap: 6px; padding: 5px 10px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); }
  .deck-input { flex: 1; max-width: 320px; min-width: 0; height: 23px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; }
  .media-list { padding: 4px 0; overflow-x: hidden; flex: 1; min-height: 0; }
  .media-list.os-drop { outline: 1px dashed var(--accent-preview); background: rgba(59, 130, 246, 0.06); }
  .media-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(136px, 1fr)); gap: 8px; padding: 8px 10px; }
  .media-grid.size-xs { grid-template-columns: repeat(auto-fill, minmax(76px, 1fr)); gap: 5px; padding: 6px 8px; }
  .media-grid.size-s { grid-template-columns: repeat(auto-fill, minmax(96px, 1fr)); gap: 6px; padding: 8px 10px; }
  .media-grid.size-l { grid-template-columns: repeat(auto-fill, minmax(196px, 1fr)); gap: 10px; padding: 10px; }
  .empty-hint { grid-column: 1 / -1; padding: 18px 12px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
