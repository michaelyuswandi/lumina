<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { IconName } from "../../components/ui/IconPaths";
  import { dropZone } from "../../lib/drag";
  import { api } from "../../lib/ipc";
  import { fmtMod } from "../../lib/shortcuts";
  import { BUILT_IN_BACKGROUNDS } from "../../lib/shaderPresets";
  import type { LibTab } from "../../lib/split";
  import type { CustomBackground, MediaAsset, PresentationItem, PresentationTemplate, ProjectionSnapshot, SlideTheme } from "../../lib/types";
  import BackgroundStudioTab from "./BackgroundStudioTab.svelte";
  import BiblePanel from "./BiblePanel.svelte";
  import DecksTabPanel from "./DecksTabPanel.svelte";
  import MediaTabPanel from "./MediaTabPanel.svelte";
  import SongsTabPanel from "./SongsTabPanel.svelte";
  import TemplatesTabPanel from "./TemplatesTabPanel.svelte";

  const LIB_TABS: ReadonlyArray<{ id: LibTab; label: string; icon: IconName; shortcut: string; sepBefore?: boolean }> = [
    { id: "songs", label: "Songs", icon: "music", shortcut: fmtMod("1") },
    { id: "bible", label: "Bible", icon: "book-open", shortcut: fmtMod("2") },
    { id: "decks", label: "Decks", icon: "layers", shortcut: fmtMod("3") },
    { id: "media", label: "Media", icon: "image", shortcut: fmtMod("4") },
    { id: "backgrounds", label: "BG Studio", icon: "sun", shortcut: fmtMod("5") },
    { id: "templates", label: "Styles", icon: "palette", shortcut: fmtMod("6"), sepBefore: true },
  ];

  interface Props {
    snapshot?: ProjectionSnapshot | null;
    activeTab: LibTab;
    libOpen: boolean;
    libReveal?: { itemId: string; seq: number } | null;
    onSelectTab: (tab: LibTab) => void;
    onToggleOpen: () => void;
    library: PresentationItem[]; media: MediaAsset[]; templates: PresentationTemplate[];
    theme: SlideTheme; activeTemplateId: string; collections: string[]; mediaCollections: string[];
    previewItemId: string | null; globalBgMediaId: string | null; audioTrackId: string | null;
    onPreviewItem: (itemId: string) => void; onGoLiveItem: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number, bulkIds?: string[]) => void;
    onAddToSchedule: (itemId: string) => void; onNewSong: () => void; onEditSong: (item: PresentationItem) => void;
    onNewDeck: () => void; onEditDeck: (item: PresentationItem) => void;
    onDeleteSongsMany: (itemIds: string[]) => void;
    onToggleFavorite: (itemId: string) => void; onCreateCollection: (name: string) => void; onDeleteCollection: (name: string) => void;
    onImportMedia: () => void; onImportPaths: (paths: string[]) => void; onRemoveMedia: (mediaId: string) => void;
    onRemoveMediaMany: (mediaIds: string[]) => void;
    onProjectMedia: (mediaId: string, target: "preview" | "live" | "schedule") => void;
    onCreateImageDeck: (title: string, mediaIds: string[]) => void;
    onSetBgForItem: (mediaId: string | null) => void; onSetBgGlobal: (mediaId: string | null) => void;
    onLoadAudio: (mediaId: string) => void; onQueueAudio: (mediaId: string) => void; onToggleMediaFavorite: (mediaId: string) => void;
    onSetMediaCollections: (mediaId: string, collections: string[]) => void;
    onCreateMediaCollection: (name: string) => void; onDeleteMediaCollection: (name: string) => void;
    onSetActiveTemplate: (templateId: string) => void; onApplyTemplateToPreview: (templateId: string) => void;
    onOpenTemplateEditor: (templateId?: string) => void; onDeleteTemplatesMany: (templateIds: string[]) => void;
    onInspectMedia: (asset: MediaAsset) => void; onSnapshot: (snap: ProjectionSnapshot) => void;
    onDropBgToItem: (mediaId: string, itemId: string) => void;
    onDropBgPresetToItem: (preset: string, itemId: string) => void;
    onDropAudioToItem: (mediaId: string, itemId: string) => void;
    onDropTemplateToItem: (templateId: string, itemId: string) => void;
    onSetBgPresetForItem: (preset: string) => void;
    onSetBgPresetGlobal: (preset: string | null) => void;
    onUpsertCustomBg: (bg: CustomBackground) => void;
    onDeleteCustomBg: (id: string) => void;
    onDeleteCustomBgsMany: (ids: string[]) => void;
    onSaveBgWithStyle: (bg: CustomBackground, tpl: PresentationTemplate) => void;
    onOpenIndexer?: (tab: "video" | "song") => void;
  }

  let {
    snapshot = null, activeTab, libOpen, libReveal = null, onSelectTab, onToggleOpen,
    library, media, templates, theme, activeTemplateId, collections, mediaCollections,
    previewItemId, globalBgMediaId, audioTrackId,
    onPreviewItem, onGoLiveItem, onContextItem, onAddToSchedule, onNewSong, onEditSong, onNewDeck, onEditDeck, onDeleteSongsMany,
    onToggleFavorite, onCreateCollection, onDeleteCollection, onImportMedia, onImportPaths,
    onRemoveMedia, onRemoveMediaMany, onProjectMedia, onCreateImageDeck, onSetBgForItem, onSetBgGlobal, onLoadAudio, onQueueAudio,
    onToggleMediaFavorite, onSetMediaCollections, onCreateMediaCollection, onDeleteMediaCollection,
    onSetActiveTemplate, onApplyTemplateToPreview, onOpenTemplateEditor, onDeleteTemplatesMany, onInspectMedia, onSnapshot,
    onDropBgToItem, onDropBgPresetToItem, onDropAudioToItem, onDropTemplateToItem,
    onSetBgPresetForItem, onSetBgPresetGlobal, onUpsertCustomBg, onDeleteCustomBg, onDeleteCustomBgsMany, onSaveBgWithStyle, onOpenIndexer,
  }: Props = $props();

  let springTimer: ReturnType<typeof setTimeout> | null = null;
  let bibleBadge = $state("");
  $effect(() => {
    activeTab;
    void api.getBibleStatus().then((st) => {
      bibleBadge = st.versions.length === 1 ? st.versions[0] : st.versions.length > 1 ? `${st.versions.length}v` : "";
    }).catch(() => {});
  });
  let allSongs = $derived(library.filter((item) => item.kind !== "video" && item.kind !== "image" && item.kind !== "scripture" && item.kind !== "presentation" && item.kind !== "announcement" && item.kind !== "live"));
  let allDecks = $derived(library.filter((item) => item.kind === "presentation" || item.kind === "image" || item.kind === "announcement"));
  let nonLogoMediaCount = $derived(media.filter((m) => m.kind !== "logo").length);
  const fmtBadge = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}k` : n > 0 ? String(n) : "");

  function badgeFor(tab: LibTab): string {
    if (tab === "songs") return fmtBadge(allSongs.length);
    if (tab === "bible") return bibleBadge;
    if (tab === "decks") return fmtBadge(allDecks.length);
    if (tab === "media") return fmtBadge(nonLogoMediaCount);
    if (tab === "backgrounds") return fmtBadge(BUILT_IN_BACKGROUNDS.length + (snapshot?.customBackgrounds?.length ?? 0));
    if (tab === "templates") return fmtBadge(templates.length);
    return "";
  }
</script>

<section class="pane library-dock" class:collapsed={!libOpen}>
  <div class="tab-bar">
    <div class="tabs-scroll">
      {#each LIB_TABS as t (t.id)}
        {@const badge = badgeFor(t.id)}
        <button
          type="button"
          class="tab-btn"
          class:sep-before={t.sepBefore}
          class:active={libOpen && activeTab === t.id}
          title="{t.label} ({t.shortcut})"
          onclick={() => onSelectTab(t.id)}
          use:dropZone={{
            onOver: (p) => {
              if (t.id !== "songs" || (libOpen && activeTab === "songs")) return false;
              if ((p.kind === "media" && p.category !== "audio") || p.kind === "template" || p.kind === "bgPreset") {
                if (!springTimer) springTimer = setTimeout(() => { if (!libOpen) onToggleOpen(); onSelectTab("songs"); springTimer = null; }, 140);
                return true;
              }
              return false;
            },
            onLeave: () => { if (springTimer) { clearTimeout(springTimer); springTimer = null; } },
            onDrop: () => { if (springTimer) { clearTimeout(springTimer); springTimer = null; } },
          }}
        >
          <Icon name={t.icon} size={12} />
          <span class="tab-lbl">{t.label}</span>
          {#if badge}<span class="tab-badge tabular">{badge}</span>{/if}
        </button>
      {/each}
    </div>

    <div class="tab-bar-right">
      <span class="lib-hint">{fmtMod("1")}–6</span>
      <button
        type="button"
        class="chev-btn"
        title={libOpen ? `Minimize Library (${fmtMod("L")})` : `Expand Library (${fmtMod("L")})`}
        aria-label={libOpen ? "Minimize Library" : "Expand Library"}
        onclick={onToggleOpen}
      >
        <Icon name={libOpen ? "chevron-down" : "arrow-up"} size={12} />
      </button>
    </div>
  </div>

  <div class="lib-body" class:hidden-body={!libOpen}>
    {#if activeTab === "decks"}
      <DecksTabPanel {library} {previewItemId} {libReveal} {onPreviewItem} {onGoLiveItem} {onAddToSchedule} {onNewDeck} {onEditDeck} {onToggleFavorite} {onContextItem} onDeleteMany={onDeleteSongsMany} {onSnapshot} />
    {:else if activeTab === "bible"}
      <BiblePanel />
    {:else if activeTab === "media"}
      <MediaTabPanel
        {media} {mediaCollections} {globalBgMediaId} {audioTrackId} hasPreviewItem={Boolean(previewItemId)}
        mediaTags={snapshot?.mediaTags}
        {onImportMedia} {onImportPaths} {onRemoveMedia} {onRemoveMediaMany} {onProjectMedia} {onCreateImageDeck}
        {onSetBgForItem} {onSetBgGlobal} {onLoadAudio} {onQueueAudio} onToggleFavorite={onToggleMediaFavorite}
        {onSetMediaCollections} {onCreateMediaCollection} {onDeleteMediaCollection} {onInspectMedia} {onSnapshot}
        onOpenIndexer={() => onOpenIndexer?.("video")}
      />
    {:else if activeTab === "backgrounds"}
      <BackgroundStudioTab
        customBackgrounds={snapshot?.customBackgrounds ?? []}
        globalBgPreset={snapshot?.globalBgPreset ?? null}
        hasPreviewItem={Boolean(previewItemId)}
        {media}
        {onSnapshot}
        onApplyToSong={onSetBgPresetForItem}
        onApplyGlobal={onSetBgPresetGlobal}
        {onUpsertCustomBg}
        {onDeleteCustomBg}
        {onDeleteCustomBgsMany}
        onSaveWithStyle={onSaveBgWithStyle}
      />
    {:else if activeTab === "templates"}
      <TemplatesTabPanel
        {templates} {media} {theme} {activeTemplateId} hasPreviewItem={Boolean(previewItemId)}
        onSetActive={onSetActiveTemplate} onApplyToPreview={onApplyTemplateToPreview} onOpenEditor={onOpenTemplateEditor} onDeleteMany={onDeleteTemplatesMany}
      />
    {:else}
      <SongsTabPanel
        {allSongs} {collections} {previewItemId} {libReveal}
        songTags={snapshot?.songTags} onOpenIndexer={() => onOpenIndexer?.("song")} {onSnapshot}
        {onPreviewItem} {onGoLiveItem} {onContextItem} onDeleteMany={onDeleteSongsMany} {onAddToSchedule} {onNewSong} {onEditSong}
        {onToggleFavorite} {onCreateCollection} {onDeleteCollection}
        {onDropBgToItem} {onDropBgPresetToItem} {onDropAudioToItem} {onDropTemplateToItem}
      />
    {/if}
  </div>
</section>

<style>
  .library-dock { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; user-select: none; -webkit-user-select: none; }
  .library-dock.collapsed { border-top: 1px solid var(--border-hairline); }
  .tab-bar { display: flex; align-items: stretch; justify-content: space-between; height: 30px; flex-shrink: 0; border-bottom: 1px solid var(--border-hairline); background: var(--bg-header); }
  .library-dock.collapsed .tab-bar { border-bottom: none; }
  .tabs-scroll { display: flex; align-items: stretch; flex: 1; min-width: 0; overflow-x: auto; scrollbar-width: none; }
  .tabs-scroll::-webkit-scrollbar { display: none; }
  .tab-btn { display: inline-flex; align-items: center; justify-content: center; gap: 5px; height: 30px; padding: 0 13px; border: none; border-right: 1px solid var(--border-hairline); border-bottom: 2px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; white-space: nowrap; flex-shrink: 0; }
  .tab-btn.sep-before { border-left: 2px solid var(--border-strong); margin-left: 4px; }
  .tab-btn:hover { color: var(--text-primary); background: var(--bg-row-hover); }
  .tab-btn.active { background: var(--bg-control); color: var(--text-primary); border-bottom-color: var(--accent-preview); }
  .tab-lbl { white-space: nowrap; }
  .tab-badge { font-size: 9.5px; padding: 0 4px; border-radius: 3px; background: var(--bg-control-hover); color: var(--text-secondary); flex-shrink: 0; }
  .tab-btn.active .tab-badge { background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .tab-bar-right { display: flex; align-items: center; gap: 6px; padding-left: 8px; border-left: 1px solid var(--border-hairline); flex-shrink: 0; }
  .lib-hint { font-family: var(--font-mono); font-size: 9.5px; color: var(--text-muted); }
  .chev-btn { display: inline-flex; align-items: center; justify-content: center; width: 30px; height: 30px; padding: 0; border: none; background: transparent; color: var(--text-secondary); cursor: pointer; }
  .chev-btn:hover { color: var(--text-primary); background: var(--bg-row-hover); }
  .lib-body { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .lib-body.hidden-body { display: none; }
</style>
