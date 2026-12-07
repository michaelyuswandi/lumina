<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { beginLuminaDrag, dropZone } from "../../lib/drag";
  import { api } from "../../lib/ipc";
  import type { MediaAsset, PresentationItem, PresentationTemplate, ProjectionSnapshot, SlideTheme } from "../../lib/types";
  import BiblePanel from "./BiblePanel.svelte";
  import DecksTabPanel from "./DecksTabPanel.svelte";
  import GroupFilterBar from "./GroupFilterBar.svelte";
  import MediaTabPanel from "./MediaTabPanel.svelte";
  import PropsPanel from "./props/PropsPanel.svelte";
  import TemplatesTabPanel from "./TemplatesTabPanel.svelte";

  type LibTab = "songs" | "decks" | "bible" | "media" | "props" | "templates";
  type SongViewMode = "list" | "grid";

  interface Props {
    snapshot?: ProjectionSnapshot | null;
    library: PresentationItem[]; media: MediaAsset[]; templates: PresentationTemplate[];
    theme: SlideTheme; activeTemplateId: string; collections: string[]; mediaCollections: string[];
    previewItemId: string | null; globalBgMediaId: string | null; audioTrackId: string | null;
    onPreviewItem: (itemId: string) => void; onGoLiveItem: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number) => void;
    onAddToSchedule: (itemId: string) => void; onNewSong: () => void; onEditSong: (item: PresentationItem) => void;
    onNewDeck: () => void; onEditDeck: (item: PresentationItem) => void;
    onToggleFavorite: (itemId: string) => void; onCreateCollection: (name: string) => void; onDeleteCollection: (name: string) => void;
    onImportMedia: () => void; onImportPaths: (paths: string[]) => void; onRemoveMedia: (mediaId: string) => void;
    onProjectMedia: (mediaId: string, target: "preview" | "live" | "schedule") => void;
    onCreateImageDeck: (title: string, mediaIds: string[]) => void;
    onSetBgForItem: (mediaId: string | null) => void; onSetBgGlobal: (mediaId: string | null) => void;
    onLoadAudio: (mediaId: string) => void; onQueueAudio: (mediaId: string) => void; onToggleMediaFavorite: (mediaId: string) => void;
    onSetMediaCollections: (mediaId: string, collections: string[]) => void;
    onCreateMediaCollection: (name: string) => void; onDeleteMediaCollection: (name: string) => void;
    onSetActiveTemplate: (templateId: string) => void; onApplyTemplateToPreview: (templateId: string) => void;
    onOpenTemplateEditor: (templateId?: string) => void; onInspectMedia: (asset: MediaAsset) => void; onSnapshot: (snap: ProjectionSnapshot) => void;
    onDropBgToItem: (mediaId: string, itemId: string) => void;
    onDropAudioToItem: (mediaId: string, itemId: string) => void;
    onDropTemplateToItem: (templateId: string, itemId: string) => void;
  }

  let {
    snapshot = null, library, media, templates, theme, activeTemplateId, collections, mediaCollections,
    previewItemId, globalBgMediaId, audioTrackId,
    onPreviewItem, onGoLiveItem, onContextItem, onAddToSchedule, onNewSong, onEditSong, onNewDeck, onEditDeck,
    onToggleFavorite, onCreateCollection, onDeleteCollection, onImportMedia, onImportPaths,
    onRemoveMedia, onProjectMedia, onCreateImageDeck, onSetBgForItem, onSetBgGlobal, onLoadAudio, onQueueAudio,
    onToggleMediaFavorite, onSetMediaCollections, onCreateMediaCollection, onDeleteMediaCollection,
    onSetActiveTemplate, onApplyTemplateToPreview, onOpenTemplateEditor, onInspectMedia, onSnapshot,
    onDropBgToItem, onDropAudioToItem, onDropTemplateToItem,
  }: Props = $props();

  let activeTab = $state<LibTab>("songs");
  let songView = $state<SongViewMode>(localStorage.getItem("lumina.songsView") === "grid" ? "grid" : "list");
  let activeFilter = $state("__all");
  let query = $state("");
  let ftsIds = $state<string[] | null>(null);
  let visibleLimit = $state(120);
  let dropSongId = $state<string | null>(null);
  let dropSongLabel = $state<string>("Drop to set BG");
  let springTimer: ReturnType<typeof setTimeout> | null = null;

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
  let allSongs = $derived(library.filter((item) => item.kind !== "video" && item.kind !== "image" && item.kind !== "scripture" && item.kind !== "presentation"));
  let allDecks = $derived(library.filter((item) => item.kind === "presentation" || item.kind === "image" || item.kind === "announcement"));
  let favCount = $derived(allSongs.filter((i) => i.isFavorite).length);
  let nonLogoMediaCount = $derived(media.filter((m) => m.kind !== "logo").length);
  const fmtBadge = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}k` : n > 0 ? String(n) : "");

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
    if (activeTab !== "songs" || visibleLimit >= matchedSongs.length) return;
    const el = e.currentTarget as HTMLDivElement;
    if (el.scrollHeight - el.scrollTop - el.clientHeight < 180) visibleLimit = Math.min(matchedSongs.length, visibleLimit + 120);
  }
</script>

<section class="library-section">
  <div class="tab-bar">
    {#each [
      { id: "songs", label: "Songs", badge: fmtBadge(allSongs.length) },
      { id: "decks", label: "Decks", badge: fmtBadge(allDecks.length) },
      { id: "bible", label: "Bible", badge: "" },
      { id: "media", label: "Media", badge: fmtBadge(nonLogoMediaCount) },
      { id: "props", label: "Props", badge: fmtBadge(snapshot?.activeProps?.length ?? 0) },
      { id: "templates", label: "Styles", badge: fmtBadge(templates.length) },
    ] as t (t.id)}
      <button
        class="tab-btn"
        class:active={activeTab === t.id}
        onclick={() => (activeTab = t.id as LibTab)}
        use:dropZone={{
          onOver: (p) => {
            if (t.id !== "songs" || activeTab === "songs") return false;
            if ((p.kind === "media" && p.category !== "audio") || p.kind === "template") {
              if (!springTimer) springTimer = setTimeout(() => { activeTab = "songs"; springTimer = null; }, 140);
              return true;
            }
            return false;
          },
          onLeave: () => { if (springTimer) { clearTimeout(springTimer); springTimer = null; } },
          onDrop: () => { if (springTimer) { clearTimeout(springTimer); springTimer = null; } },
        }}
      >
        <span class="tab-lbl">{t.label}</span>
        {#if t.badge}<span class="tab-badge tabular">{t.badge}</span>{/if}
      </button>
    {/each}
  </div>

  {#if activeTab === "decks"}
    <DecksTabPanel
      {library} {previewItemId}
      {onPreviewItem} {onGoLiveItem} {onAddToSchedule} {onNewDeck} {onEditDeck}
      {onToggleFavorite} {onContextItem} {onSnapshot}
    />
  {:else if activeTab === "bible"}
    <BiblePanel />
  {:else if activeTab === "media"}
    <MediaTabPanel
      {media} {mediaCollections} {globalBgMediaId} {audioTrackId} hasPreviewItem={Boolean(previewItemId)}
      {onImportMedia} {onImportPaths} {onRemoveMedia} {onProjectMedia} {onCreateImageDeck}
      {onSetBgForItem} {onSetBgGlobal} {onLoadAudio} {onQueueAudio} onToggleFavorite={onToggleMediaFavorite}
      {onSetMediaCollections} {onCreateMediaCollection} {onDeleteMediaCollection} {onInspectMedia} {onSnapshot}
    />
  {:else if activeTab === "props" && snapshot}
    <PropsPanel {snapshot} {onSnapshot} />
  {:else if activeTab === "templates"}
    <TemplatesTabPanel
      {templates} {media} {theme} {activeTemplateId} hasPreviewItem={Boolean(previewItemId)}
      onSetActive={onSetActiveTemplate} onApplyToPreview={onApplyTemplateToPreview} onOpenEditor={onOpenTemplateEditor}
    />
  {:else}
    <div class="lib-toolbar">
      <input class="search-input" type="search" placeholder="Search songs & lyrics..." bind:value={query} />
      <div class="seg" role="group" aria-label="Song layout">
        <button class="seg-btn" class:active={songView === "list"} title="List View" aria-label="List View" onclick={() => setSongView("list")}><Icon name="list" size={11} /></button>
        <button class="seg-btn" class:active={songView === "grid"} title="Grid View" aria-label="Grid View" onclick={() => setSongView("grid")}><Icon name="layout-grid" size={11} /></button>
      </div>
      <button class="btn btn-compact" title="New Song" onclick={onNewSong}><Icon name="plus" size={11} /> Song</button>
    </div>

    <GroupFilterBar {collections} {activeFilter} {favCount} onSelect={(f) => (activeFilter = f)} onCreate={onCreateCollection} onDelete={onDeleteCollection} />

    <div class="scroll-area list" onscroll={onListScroll}>
      <div class:songs-grid={songView === "grid"}>
        {#each visibleSongs as item (item.id)}
          <div
            class={songView === "grid" ? "song-card" : "row"}
            class:is-preview={previewItemId === item.id}
            class:drop-bg={dropSongId === item.id}
            role="button" tabindex="0"
            onpointerdown={(e) => beginLuminaDrag(e, { kind: "item", itemId: item.id }, item.title)}
            use:dropZone={{
              onOver: (p) => {
                if (p.kind === "media" && p.category === "audio") {
                  dropSongId = item.id; dropSongLabel = "Drop to link Audio ♪"; return true;
                }
                if (p.kind === "media" && p.category !== "audio") {
                  dropSongId = item.id; dropSongLabel = "Drop to set BG"; return true;
                }
                if (p.kind === "template") {
                  dropSongId = item.id; dropSongLabel = "Drop to apply Template"; return true;
                }
                return false;
              },
              onLeave: () => { if (dropSongId === item.id) dropSongId = null; },
              onDrop: (p) => {
                dropSongId = null;
                if (p.kind === "media" && p.category === "audio") onDropAudioToItem(p.mediaId, item.id);
                else if (p.kind === "media" && p.category !== "audio") onDropBgToItem(p.mediaId, item.id);
                else if (p.kind === "template") onDropTemplateToItem(p.templateId, item.id);
              },
            }}
            onclick={() => onPreviewItem(item.id)}
            ondblclick={() => onGoLiveItem(item.id)}
            oncontextmenu={(e) => { e.preventDefault(); onContextItem(item, e.clientX, e.clientY); }}
            onkeydown={(e) => { if (e.key === "Enter") onGoLiveItem(item.id); }}
          >
            <button class="fav-btn" class:on={item.isFavorite} title={item.isFavorite ? "Remove Favorite" : "Mark Favorite"} onclick={(e) => { e.stopPropagation(); onToggleFavorite(item.id); }}><Icon name="star" size={11} filled={item.isFavorite} /></button>
            <div class="meta">
              <div class="title">{#if item.audioMediaId}<span class="aud-ico" title="Linked Audio"><Icon name="music" size={10} /></span>{/if}{item.title}</div>
              <div class="sub">{dropSongId === item.id ? dropSongLabel : `${item.author} • ${item.slides.length} sl`}</div>
            </div>
            <button class="row-edit-btn" title="Edit Song" aria-label="Edit Song" onclick={(e) => { e.stopPropagation(); onEditSong(item); }}><Icon name="pencil" size={10} /></button>
            <button class="btn-icon" title="Add to Schedule" aria-label="Add to Schedule" onclick={(e) => { e.stopPropagation(); onAddToSchedule(item.id); }}><Icon name="plus" size={12} /></button>
          </div>
        {/each}
      </div>
      {#if matchedSongs.length > visibleSongs.length}
        <div class="cap-note tabular">Showing {visibleSongs.length} of {matchedSongs.length} — scroll for more</div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .library-section { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; user-select: none; -webkit-user-select: none; }
  .tab-bar { display: flex; align-items: stretch; overflow-x: auto; scrollbar-width: none; border-bottom: 1px solid var(--border-hairline); background: var(--bg-header); }
  .tab-bar::-webkit-scrollbar { display: none; }
  .tab-btn { display: inline-flex; align-items: center; justify-content: center; gap: 3px; flex: 1 0 auto; min-width: 0; height: 28px; padding: 0 6px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10px; font-weight: 600; cursor: pointer; white-space: nowrap; user-select: none; -webkit-user-select: none; }
  .tab-lbl { white-space: nowrap; }
  .tab-badge { font-size: 9px; padding: 0 3px; border-radius: 3px; background: var(--bg-control-hover); color: var(--text-secondary); flex-shrink: 0; }
  .tab-btn:last-child { border-right: none; }
  .tab-btn.active { background: var(--bg-control); color: var(--text-primary); }
  .lib-toolbar { display: flex; align-items: center; gap: 4px; padding: 6px 8px; min-width: 0; border-bottom: 1px solid var(--border-hairline); }
  .search-input { width: 0; flex: 1 1 0; min-width: 0; height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12px; outline: none; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { display: inline-flex; align-items: center; justify-content: center; height: 22px; padding: 0 6px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .list { padding: 3px 0; overflow-x: hidden; }
  .songs-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6px; padding: 6px 8px; }
  .song-card { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 7px 8px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); cursor: grab; min-width: 0; user-select: none; -webkit-user-select: none; }
  .song-card:hover { border-color: var(--border-strong); background: var(--bg-row-hover); }
  .song-card.is-preview { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .row { display: flex; align-items: center; gap: 6px; min-width: 0; padding: 5px 8px; border-left: 2px solid transparent; cursor: grab; user-select: none; -webkit-user-select: none; }
  .row:hover { background: var(--bg-row-hover); }
  .fav-btn { width: 16px; height: 16px; padding: 0; border: none; background: transparent; color: var(--text-muted); cursor: pointer; flex-shrink: 0; opacity: 0.55; display: inline-flex; align-items: center; justify-content: center; }
  .fav-btn.on { color: #f59e0b; opacity: 1; }
  .row-edit-btn { opacity: 0; width: 20px; height: 20px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-secondary); cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center; }
  .row:hover .row-edit-btn, .song-card:hover .row-edit-btn, .is-preview .row-edit-btn { opacity: 1; }
  .aud-ico { display: inline-flex; align-items: center; color: var(--badge-blue-fg); margin-right: 4px; vertical-align: middle; }
  .row.is-preview { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .row.drop-bg, .song-card.drop-bg { background: rgba(16, 185, 129, 0.18); outline: 1px dashed var(--accent-logo); }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cap-note { padding: 12px 10px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
