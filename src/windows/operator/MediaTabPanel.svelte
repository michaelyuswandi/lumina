<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { beginLuminaDrag } from "../../lib/drag";
  import { thumbUrl } from "../../lib/ipc";
  import { liveInputKindLabel } from "../../lib/split";
  import { enqueueThumbnails } from "../../lib/thumb";
  import type { MediaAsset, ProjectionSnapshot } from "../../lib/types";
  import GroupFilterBar from "./GroupFilterBar.svelte";
  import LiveInputModal from "./LiveInputModal.svelte";
  import MediaContextMenu from "./MediaContextMenu.svelte";

  type MediaTypeFilter = "all" | "video" | "image" | "audio" | "live";
  type LibViewMode = "list" | "grid";
  type GridSize = "s" | "m" | "l";
  const MEDIA_EXT = /\.(mp4|mov|m4v|webm|mkv|png|jpe?g|webp|mp3|wav|m4a|aac|ogg|flac)$/i;

  interface Props {
    media: MediaAsset[]; mediaCollections: string[]; globalBgMediaId: string | null;
    audioTrackId: string | null; hasPreviewItem: boolean;
    onImportMedia: () => void; onImportPaths: (paths: string[]) => void;
    onRemoveMedia: (mediaId: string) => void;
    onProjectMedia: (mediaId: string, target: "preview" | "live" | "schedule") => void;
    onCreateImageDeck: (title: string, mediaIds: string[]) => void;
    onSetBgForItem: (mediaId: string | null) => void; onSetBgGlobal: (mediaId: string | null) => void;
    onLoadAudio: (mediaId: string) => void; onQueueAudio: (mediaId: string) => void; onToggleFavorite: (mediaId: string) => void;
    onSetMediaCollections: (mediaId: string, collections: string[]) => void;
    onCreateMediaCollection: (name: string) => void; onDeleteMediaCollection: (name: string) => void;
    onInspectMedia: (asset: MediaAsset) => void;
    onSnapshot: (snap: ProjectionSnapshot) => void;
  }

  let {
    media, mediaCollections, globalBgMediaId, audioTrackId, hasPreviewItem,
    onImportMedia, onImportPaths, onRemoveMedia, onProjectMedia, onCreateImageDeck,
    onSetBgForItem, onSetBgGlobal, onLoadAudio, onQueueAudio, onToggleFavorite,
    onSetMediaCollections, onCreateMediaCollection, onDeleteMediaCollection, onInspectMedia, onSnapshot,
  }: Props = $props();

  let typeFilter = $state<MediaTypeFilter>("all");
  let activeGroup = $state("__all");
  let viewMode = $state<LibViewMode>(localStorage.getItem("lumina.mediaView") === "list" ? "list" : "grid");
  const storedSize = localStorage.getItem("lumina.mediaGridSize");
  let gridSize = $state<GridSize>(storedSize === "s" || storedSize === "l" ? storedSize : "m");
  let visibleLimit = $state(120);
  let ctxState = $state<{ asset: MediaAsset; x: number; y: number } | null>(null);
  let deckMode = $state(false);
  let showLiveModal = $state(false);
  let deckTitle = $state("Warta Jemaat");
  let selectedIds = $state<string[]>([]);
  let osDropActive = $state(false);

  $effect(() => { enqueueThumbnails(media, onSnapshot); });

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
  function setGridSize(s: GridSize) { gridSize = s; localStorage.setItem("lumina.mediaGridSize", s); }
  function mediaCategory(m: MediaAsset): Exclude<MediaTypeFilter, "all"> {
    if (m.kind === "liveInput" || m.path.startsWith("live://")) return "live";
    if (m.kind === "audio" || m.mime.startsWith("audio/")) return "audio";
    if (m.kind === "bgVideo" || m.kind === "clipVideo" || m.mime.startsWith("video/")) return "video";
    return "image";
  }
  function dragCat(c: Exclude<MediaTypeFilter, "all">): "video" | "image" | "audio" {
    return c === "audio" ? "audio" : c === "video" ? "video" : "image";
  }
  function togglePick(id: string) {
    selectedIds = selectedIds.includes(id) ? selectedIds.filter((x) => x !== id) : [...selectedIds, id];
  }

  let nonLogoMedia = $derived(media.filter((m) => m.kind !== "logo"));
  let favCount = $derived(nonLogoMedia.filter((m) => m.isFavorite).length);
  let filteredMedia = $derived.by(() =>
    nonLogoMedia.filter((m) => {
      if (deckMode && mediaCategory(m) !== "image") return false;
      if (typeFilter !== "all" && mediaCategory(m) !== typeFilter) return false;
      if (activeGroup === "__fav") return m.isFavorite;
      if (activeGroup !== "__all") return m.collections.includes(activeGroup);
      return true;
    }),
  );
  let visibleMedia = $derived(filteredMedia.slice(0, visibleLimit));
  let ctxAsset = $derived(ctxState ? (media.find((m) => m.id === ctxState?.asset.id) ?? null) : null);
</script>

<div class="media-toolbar">
  <div class="type-seg">
    {#each [["all", "All"], ["video", "Vid"], ["image", "Img"], ["audio", "Aud"], ["live", "Live"]] as [id, label] (id)}
      <button class="type-btn" class:active={typeFilter === id} onclick={() => { typeFilter = id as MediaTypeFilter; deckMode = false; visibleLimit = 120; }}>{label}</button>
    {/each}
  </div>
  <div class="type-seg view-seg">
    <button class="type-btn" class:active={viewMode === "grid"} onclick={() => setView("grid")}>Grid</button>
    <button class="type-btn" class:active={viewMode === "list"} onclick={() => setView("list")}>List</button>
  </div>
  {#if viewMode === "grid"}
    <div class="type-seg view-seg" title="Grid thumbnail size">
      {#each [["s", "S"], ["m", "M"], ["l", "L"]] as [sz, lbl] (sz)}
        <button class="type-btn" class:active={gridSize === sz} onclick={() => setGridSize(sz as GridSize)}>{lbl}</button>
      {/each}
    </div>
  {/if}
  <button class="btn btn-compact" class:active-chip={deckMode} title="Multi-Slide Image Deck" onclick={() => { deckMode = !deckMode; selectedIds = []; if (deckMode) typeFilter = "image"; }}>+Deck</button>
  <button class="btn btn-compact live-add" title="Add HDMI, HTML, RTMP/RTSP, or NDI Live Input" onclick={() => (showLiveModal = true)}>+Live</button>
  <button class="btn btn-compact" onclick={onImportMedia}>+Add</button>
  {#if globalBgMediaId}
    <button class="btn btn-compact" title="Clear Global BG" onclick={() => onSetBgGlobal(null)}>Clr</button>
  {/if}
</div>

{#if deckMode}
  <div class="deck-bar">
    <input class="deck-input" placeholder="Deck title (e.g. Warta)" bind:value={deckTitle} />
    <button class="btn btn-compact active-chip" disabled={selectedIds.length === 0} onclick={() => { onCreateImageDeck(deckTitle, selectedIds); deckMode = false; selectedIds = []; }}>
      Save ({selectedIds.length})
    </button>
  </div>
{/if}

<GroupFilterBar collections={mediaCollections} activeFilter={activeGroup} {favCount} onSelect={(f) => { activeGroup = f; visibleLimit = 120; }} onCreate={onCreateMediaCollection} onDelete={onDeleteMediaCollection} />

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
      {@const cat = mediaCategory(asset)}
      {@const badge = cat === "live" ? liveInputKindLabel(asset.path) : cat === "video" ? "VID" : cat === "audio" ? "AUD" : "IMG"}
      {@const picked = selectedIds.includes(asset.id)}
      <div
        class={viewMode === "grid" ? "m-card" : "row"}
        class:is-live={globalBgMediaId === asset.id}
        class:is-preview={audioTrackId === asset.id || picked}
        class:missing={!asset.fileExists}
        role="button" tabindex="0"
        onpointerdown={(e) => { if (!deckMode) beginLuminaDrag(e, { kind: "media", mediaId: asset.id, category: dragCat(cat) }, `Media: ${asset.name}`); }}
        onclick={() => { if (deckMode) togglePick(asset.id); else if (cat === "audio") onLoadAudio(asset.id); else onProjectMedia(asset.id, "preview"); }}
        ondblclick={() => { if (!deckMode) { cat === "audio" ? onLoadAudio(asset.id) : onProjectMedia(asset.id, "live"); } }}
        oncontextmenu={(e) => { e.preventDefault(); ctxState = { asset, x: e.clientX, y: e.clientY }; }}
        onkeydown={(e) => { if (e.key === "Enter" && !deckMode) { cat === "audio" ? onLoadAudio(asset.id) : onProjectMedia(asset.id, "live"); } }}
      >
        {#if viewMode === "grid"}
          <div class="card-thumb">
            {#if cat !== "audio" && cat !== "live" && asset.hasThumbnail}<img class="thumb-img" src={thumbUrl(asset.id)} alt="" loading="lazy" />
            {:else}<span class="kind-pill" class:live-pill={cat === "live"}>{badge}</span>{/if}
            <div class="card-top">
              <span class="thumb-tag" class:live-tag={cat === "live"}>{badge}</span>
              {#if deckMode}<input class="pick-box" type="checkbox" checked={picked} onclick={(e) => e.stopPropagation()} onchange={() => togglePick(asset.id)} />
              {:else}<button class="fav-btn" class:on={asset.isFavorite} onclick={(e) => { e.stopPropagation(); onToggleFavorite(asset.id); }}>{asset.isFavorite ? "★" : "☆"}</button>{/if}
            </div>
            {#if !deckMode}
              <div class="card-acts">
                {#if cat !== "live"}
                  <button class="ov-btn" title="Inspect / Prepare Media" onclick={(e) => { e.stopPropagation(); onInspectMedia(asset); }}>⚙</button>
                {/if}
                {#if cat === "audio"}
                  <button class="ov-btn" onclick={(e) => { e.stopPropagation(); onLoadAudio(asset.id); }}>Play</button>
                  <button class="ov-btn" title="Add to Audio Queue" onclick={(e) => { e.stopPropagation(); onQueueAudio(asset.id); }}>+Q</button>
                {:else}
                  <button class="ov-btn" onclick={(e) => { e.stopPropagation(); (e.shiftKey || !hasPreviewItem) ? onSetBgGlobal(asset.id) : onSetBgForItem(asset.id); }}>BG</button>
                  <button class="ov-btn" onclick={(e) => { e.stopPropagation(); onProjectMedia(asset.id, "schedule"); }}>+</button>
                {/if}
              </div>
            {/if}
          </div>
          <div class="card-name">{asset.name}</div>
        {:else}
          {#if deckMode}<input class="pick-box" type="checkbox" checked={picked} onclick={(e) => e.stopPropagation()} onchange={() => togglePick(asset.id)} />
          {:else}<button class="fav-btn" class:on={asset.isFavorite} onclick={(e) => { e.stopPropagation(); onToggleFavorite(asset.id); }}>{asset.isFavorite ? "★" : "☆"}</button>{/if}
          <div class="thumb-box">
            {#if cat !== "audio" && cat !== "live" && asset.hasThumbnail}<img class="thumb-img" src={thumbUrl(asset.id)} alt="" loading="lazy" />{#if cat === "video"}<span class="thumb-tag abs">VID</span>{/if}
            {:else}<span class="kind-pill" class:live-pill={cat === "live"}>{badge}</span>{/if}
          </div>
          <div class="meta">
            <div class="title">{asset.name}</div>
            <div class="sub">{cat === "live" ? badge : !asset.fileExists ? "Missing" : asset.managedCopy ? "Lumina" : "External"}{asset.collections.length ? ` • ${asset.collections.join(", ")}` : ""}</div>
          </div>
          {#if !deckMode}
            {#if cat !== "live"}
              <button class="btn-mini" title="Inspect / Prepare Media" onclick={(e) => { e.stopPropagation(); onInspectMedia(asset); }}>⚙</button>
            {/if}
            {#if cat === "audio"}
              <button class="btn-mini" onclick={(e) => { e.stopPropagation(); onLoadAudio(asset.id); }}>Play</button>
              <button class="btn-mini" title="Add to Audio Queue" onclick={(e) => { e.stopPropagation(); onQueueAudio(asset.id); }}>+Q</button>
            {:else}
              <button class="btn-mini" onclick={(e) => { e.stopPropagation(); (e.shiftKey || !hasPreviewItem) ? onSetBgGlobal(asset.id) : onSetBgForItem(asset.id); }}>BG</button>
              <button class="btn-icon" onclick={(e) => { e.stopPropagation(); onProjectMedia(asset.id, "schedule"); }}>+</button>
            {/if}
          {/if}
        {/if}
      </div>
    {:else}
      <div class="empty-hint">Drop Video, Image, or Audio files here — or click +Add / +Live.</div>
    {/each}
  </div>
</div>

{#if showLiveModal}
  <LiveInputModal onAdded={onSnapshot} onClose={() => (showLiveModal = false)} />
{/if}

{#if ctxAsset && ctxState}
  <MediaContextMenu
    asset={ctxAsset} collections={mediaCollections} x={ctxState.x} y={ctxState.y}
    onClose={() => (ctxState = null)} onPlayLive={() => onProjectMedia(ctxAsset.id, "live")}
    onAddSchedule={() => onProjectMedia(ctxAsset.id, "schedule")} onSetItemBg={() => onSetBgForItem(ctxAsset.id)}
    onSetGlobalBg={() => onSetBgGlobal(ctxAsset.id)} onLoadAudio={() => onLoadAudio(ctxAsset.id)}
    onToggleFavorite={() => onToggleFavorite(ctxAsset.id)} onSetCollections={(cols) => onSetMediaCollections(ctxAsset.id, cols)}
    onInspect={() => onInspectMedia(ctxAsset)}
    onRemove={() => onRemoveMedia(ctxAsset.id)}
  />
{/if}

<style>
  .media-toolbar { display: flex; align-items: center; gap: 4px; padding: 6px 8px; border-bottom: 1px solid var(--border-hairline); min-width: 0; }
  .type-seg { display: inline-flex; flex: 1; min-width: 0; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .view-seg { flex: 0 0 auto; }
  .type-btn { flex: 1; min-width: 0; height: 22px; padding: 0 4px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10px; font-weight: 600; cursor: pointer; }
  .type-btn:last-child { border-right: none; }
  .type-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .live-add { border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .active-chip { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .deck-bar { display: flex; gap: 5px; padding: 5px 8px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); }
  .deck-input { flex: 1; min-width: 0; height: 22px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; }
  .media-list { padding: 3px 0; overflow-x: hidden; flex: 1; min-height: 0; }
  .media-list.os-drop { outline: 1px dashed var(--accent-preview); background: rgba(59, 130, 246, 0.06); }
  .media-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 7px; padding: 7px 8px; }
  .media-grid.size-s { grid-template-columns: repeat(auto-fill, minmax(74px, 1fr)); gap: 5px; padding: 6px; }
  .media-grid.size-l { grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 8px; padding: 8px; }
  .media-grid.size-s .card-name { padding: 3px 4px; font-size: 10px; }
  .media-grid.size-s .ov-btn { height: 16px; padding: 0 4px; font-size: 9px; }
  .m-card { display: flex; flex-direction: column; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; background: var(--bg-well); cursor: grab; user-select: none; -webkit-user-select: none; }
  .m-card:hover { border-color: rgba(255, 255, 255, 0.35); }
  .m-card.is-preview { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .m-card.is-live { border-color: var(--accent-live); box-shadow: 0 0 0 1px var(--accent-live); }
  .card-thumb { position: relative; aspect-ratio: 16 / 9; background: #0d0f14; display: flex; align-items: center; justify-content: center; overflow: hidden; }
  .card-top { position: absolute; top: 3px; left: 4px; right: 4px; display: flex; justify-content: space-between; align-items: center; }
  .card-acts { position: absolute; right: 4px; bottom: 4px; display: flex; gap: 3px; opacity: 0; transition: opacity 120ms ease; }
  .m-card:hover .card-acts { opacity: 1; }
  .ov-btn { height: 18px; padding: 0 5px; border: 1px solid rgba(255, 255, 255, 0.25); border-radius: 3px; background: rgba(12, 14, 18, 0.85); color: #f8fafc; font-size: 9.5px; cursor: pointer; }
  .ov-btn:hover { background: var(--accent-preview); border-color: var(--accent-preview); }
  .card-name { padding: 4px 6px; font-size: 11px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; pointer-events: none; }
  .row { display: flex; align-items: center; gap: 6px; min-width: 0; padding: 4px 8px; border-left: 2px solid transparent; cursor: grab; user-select: none; -webkit-user-select: none; }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-preview { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .row.is-live { border-left-color: var(--accent-live); }
  .missing { opacity: 0.6; }
  .fav-btn { width: 14px; height: 14px; padding: 0; border: none; background: transparent; color: var(--text-muted); font-size: 11px; cursor: pointer; flex-shrink: 0; opacity: 0.6; }
  .fav-btn.on { color: #fbbf24; opacity: 1; }
  .pick-box { width: 14px; height: 14px; accent-color: var(--accent-preview); flex-shrink: 0; }
  .thumb-box { position: relative; width: 44px; height: 25px; border-radius: 3px; background: #0d0f14; border: 1px solid var(--border-hairline); overflow: hidden; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .thumb-img { width: 100%; height: 100%; object-fit: cover; display: block; pointer-events: none; }
  .thumb-tag { padding: 0 3px; border-radius: 2px; background: rgba(0, 0, 0, 0.72); font-family: var(--font-mono); font-size: 8px; color: #f8fafc; }
  .thumb-tag.live-tag { background: rgba(229, 72, 77, 0.75); }
  .thumb-tag.abs { position: absolute; right: 1px; bottom: 1px; font-size: 7.5px; }
  .kind-pill { font-family: var(--font-mono); font-size: 9px; font-weight: 700; color: var(--text-secondary); }
  .kind-pill.live-pill { color: #fda4af; }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .empty-hint { grid-column: 1 / -1; padding: 14px 10px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
