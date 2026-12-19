<script lang="ts">
  import { autoMatchScheduleBackgrounds } from "../../lib/bgIndexApi";
  import type { LuminaDragPayload } from "../../lib/drag";
  import { loadStoredNum, saveStoredNum, startSplitDrag, type LibTab } from "../../lib/split";
  import type { CustomBackground, MediaAsset, PresentationItem, PresentationTemplate, ProjectionSnapshot, ScheduleEntry, SlideTheme } from "../../lib/types";
  import LibraryIndexModal from "./LibraryIndexModal.svelte";
  import LibraryTabs from "./LibraryTabs.svelte";
  import SchedulePanel from "./SchedulePanel.svelte";
  import SlideDeck from "./SlideDeck.svelte";
  import SplitHandle from "./SplitHandle.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    previewItem: PresentationItem | null;
    previewClip: MediaAsset | null;
    activePreviewSeek: number | null;
    activeLibTab: LibTab;
    libOpen: boolean;
    onSelectLibTab: (tab: LibTab) => void;
    onToggleLibOpen: () => void;
    schedule: ScheduleEntry[];
    library: PresentationItem[];
    media: MediaAsset[];
    templates: PresentationTemplate[];
    theme: SlideTheme;
    activeTemplateId: string;
    collections: string[];
    mediaCollections: string[];
    previewItemId: string | null;
    liveItemId: string | null;
    globalBgMediaId: string | null;
    audioTrackId: string | null;
    onPreviewItem: (itemId: string) => void;
    onGoLiveItem: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number, bulkIds?: string[]) => void;
    onMoveSchedule: (entryId: string, delta: number) => void;
    onRemoveSchedule: (entryId: string) => void;
    onAddToSchedule: (itemId: string) => void;
    onDropToSchedule: (payload: LuminaDragPayload, targetIndex: number | null) => void;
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
    onSaveSchedule: () => void;
    onSaveScheduleAs?: () => void;
    onOpenScheduleLibrary?: () => void;
    onNewSchedule?: () => void;
    activeScheduleLabel?: string | null;
    onOpenSchedule: () => void;
    onClearSchedule: (keepSections?: boolean) => void;
    onAddTempSchedule: (kind: "pdf" | "video" | "image") => void;
    onAddSection: (title: string, color: string) => void;
    onUpdateSection: (entryId: string, title: string, color?: string) => void;
    onOpenQuickSearch: () => void;
    onNewSong: () => void;
    onEditSong: (item: PresentationItem) => void;
    onNewDeck: () => void;
    onEditDeck: (item: PresentationItem) => void;
    onToggleFavorite: (itemId: string) => void;
    onCreateCollection: (name: string) => void;
    onDeleteCollection: (name: string) => void;
    onImportMedia: () => void;
    onImportPaths: (paths: string[]) => void;
    onRemoveMedia: (mediaId: string) => void;
    onRemoveMediaMany: (mediaIds: string[]) => void;
    onProjectMedia: (mediaId: string, target: "preview" | "live" | "schedule") => void;
    onCreateImageDeck: (title: string, mediaIds: string[]) => void;
    onSetBgForItem: (mediaId: string | null) => void;
    onSetBgGlobal: (mediaId: string | null) => void;
    onLoadAudio: (mediaId: string) => void;
    onQueueAudio: (mediaId: string) => void;
    onToggleMediaFavorite: (mediaId: string) => void;
    onSetMediaCollections: (mediaId: string, collections: string[]) => void;
    onCreateMediaCollection: (name: string) => void;
    onDeleteMediaCollection: (name: string) => void;
    onSetActiveTemplate: (templateId: string) => void;
    onApplyTemplateToPreview: (templateId: string) => void;
    onOpenTemplateEditor: (templateId?: string) => void;
    onDeleteTemplatesMany: (templateIds: string[]) => void;
    onInspectMedia: (asset: MediaAsset) => void;
    onSnapshot: (snap: ProjectionSnapshot) => void;
    onSelectSlide: (idx: number) => void;
    onGoLiveSlide: (idx: number, seekSeconds?: number | null) => void;
    onPreviewVideoTime: (itemId: string, seconds: number) => void;
    onDeleteSong: (itemId: string) => void;
    onDeleteSongsMany: (itemIds: string[]) => void;
    onClearItemBg: (itemId: string) => void;
    onClearItemAudio: (itemId: string) => void;
    onSetSlideBg: (itemId: string, slideIdx: number, mediaId: string | null) => void;
    onToggleDeckStream: (item: PresentationItem) => void;
    onSetDeckLoop: (item: PresentationItem, sec: number) => void;
    onToggleSlideStream: (item: PresentationItem, slideIdx: number) => void;
    onOpenTransitions: (item: PresentationItem | null) => void;
  }

  let {
    snapshot, previewItem, previewClip, activePreviewSeek, activeLibTab, libOpen, onSelectLibTab, onToggleLibOpen,
    schedule, library, media, templates, theme, activeTemplateId, collections, mediaCollections,
    previewItemId, liveItemId, globalBgMediaId, audioTrackId,
    onPreviewItem, onGoLiveItem, onContextItem, onMoveSchedule, onRemoveSchedule, onAddToSchedule,
    onDropToSchedule, onDropBgToItem, onDropBgPresetToItem, onDropAudioToItem, onDropTemplateToItem, onSetBgPresetForItem, onSetBgPresetGlobal, onUpsertCustomBg, onDeleteCustomBg, onDeleteCustomBgsMany, onSaveBgWithStyle, onSaveSchedule, onSaveScheduleAs, onOpenScheduleLibrary, onNewSchedule, activeScheduleLabel = null, onOpenSchedule, onClearSchedule, onAddTempSchedule, onAddSection, onUpdateSection, onOpenQuickSearch,
    onNewSong, onEditSong, onNewDeck, onEditDeck, onToggleFavorite, onCreateCollection, onDeleteCollection, onImportMedia,
    onImportPaths, onRemoveMedia, onRemoveMediaMany, onProjectMedia, onCreateImageDeck, onSetBgForItem, onSetBgGlobal,
    onLoadAudio, onQueueAudio, onToggleMediaFavorite, onSetMediaCollections, onCreateMediaCollection,
    onDeleteMediaCollection, onSetActiveTemplate, onApplyTemplateToPreview, onOpenTemplateEditor, onDeleteTemplatesMany, onInspectMedia, onSnapshot,
    onSelectSlide, onGoLiveSlide, onPreviewVideoTime, onDeleteSong, onDeleteSongsMany, onClearItemBg, onClearItemAudio, onSetSlideBg,
    onToggleDeckStream, onSetDeckLoop, onToggleSlideStream, onOpenTransitions,
  }: Props = $props();

  let areaEl = $state<HTMLElement | null>(null);
  let leftColW = $state(loadStoredNum("lumina.opLeftW", 292, 220, 460));
  let libH = $state(loadStoredNum("lumina.libH", 286, 160, 560));
  let indexModalTab = $state<"video" | "song" | null>(null);
  let libReveal = $state<{ itemId: string; seq: number } | null>(null);

  function handleSchedulePreview(itemId: string) {
    onPreviewItem(itemId);
    const it = library.find((i) => i.id === itemId);
    if (!it) return;
    if (it.kind === "live") {
      onSelectLibTab("media");
      return;
    }
    if (it.kind === "presentation" || it.kind === "image" || it.kind === "announcement") {
      onSelectLibTab("decks");
    } else if (it.kind !== "video" && it.kind !== "scripture") {
      onSelectLibTab("songs");
    }
    libReveal = { itemId, seq: (libReveal?.seq ?? 0) + 1 };
  }

  async function handleAutoMatch() {
    try {
      const rep = await autoMatchScheduleBackgrounds(false, true);
      onSnapshot(rep.snapshot);
    } catch { /* user can open Shift-click indexer for diagnostics */ }
  }
</script>

<div
  bind:this={areaEl}
  class="left-center-area"
  style:grid-template-rows={libOpen ? `minmax(180px, 1fr) 7px ${libH}px` : "minmax(0, 1fr) 30px"}
>
  <div class="top-split" style:grid-template-columns="{leftColW}px 7px minmax(260px, 1fr)">
    <section class="pane schedule-pane">
      <SchedulePanel
        {schedule} {library} {media} {previewItemId} {liveItemId}
        luxoraEnabled={Boolean(snapshot.luxoraConfig?.enabled)}
        luxoraCues={snapshot.luxoraCues}
        onPreviewItem={handleSchedulePreview} {onGoLiveItem} {onContextItem} {onMoveSchedule} {onRemoveSchedule}
        {onDropToSchedule} {onDropBgToItem} {onDropBgPresetToItem} {onDropAudioToItem} {onDropTemplateToItem}
        {onSaveSchedule} {onSaveScheduleAs} {onOpenScheduleLibrary} {onNewSchedule} {activeScheduleLabel} {onOpenSchedule} {onClearSchedule} {onAddTempSchedule} {onAddSection} {onUpdateSection} {onOpenQuickSearch}
        onAutoMatch={handleAutoMatch} onOpenIndexer={() => (indexModalTab = "song")}
      />
    </section>

    <SplitHandle
      axis="x"
      label="Resize schedule and slide deck"
      onDragStart={(e) => {
        const maxW = Math.max(280, (areaEl?.clientWidth ?? 900) - 300);
        startSplitDrag("x", e, leftColW, 220, maxW, 1, (v) => (leftColW = v), (v) => saveStoredNum("lumina.opLeftW", v));
      }}
    />

    <SlideDeck
      {snapshot} item={previewItem} clipAsset={previewClip}
      previewVideoSeconds={activePreviewSeek}
      {onSelectSlide} {onGoLiveSlide} {onPreviewVideoTime}
      {onEditSong} {onEditDeck} {onDeleteSong}
      {onClearItemBg} {onClearItemAudio} {onSetSlideBg}
      {onToggleDeckStream} {onSetDeckLoop} {onToggleSlideStream} {onOpenTransitions} {onAddToSchedule}
    />
  </div>

  {#if libOpen}
    <SplitHandle
      axis="y"
      label="Resize workspace and library"
      onDragStart={(e) => {
        const maxH = Math.max(220, (areaEl?.clientHeight ?? 720) - 200);
        startSplitDrag("y", e, libH, 160, maxH, -1, (v) => (libH = v), (v) => saveStoredNum("lumina.libH", v));
      }}
    />
  {/if}

  <LibraryTabs
    {snapshot} activeTab={activeLibTab} {libOpen} {libReveal}
    onSelectTab={onSelectLibTab} onToggleOpen={onToggleLibOpen}
    {library} {media} {templates} {theme} {activeTemplateId} {collections} {mediaCollections} {previewItemId} {globalBgMediaId} {audioTrackId}
    {onPreviewItem} {onGoLiveItem} {onContextItem} {onAddToSchedule} {onNewSong} {onEditSong} {onNewDeck} {onEditDeck} {onDeleteSongsMany}
    {onToggleFavorite} {onCreateCollection} {onDeleteCollection}
    {onImportMedia} {onImportPaths} {onRemoveMedia} {onRemoveMediaMany} {onProjectMedia} {onCreateImageDeck}
    {onSetBgForItem} {onSetBgGlobal} {onLoadAudio} {onQueueAudio}
    {onToggleMediaFavorite} {onSetMediaCollections} {onCreateMediaCollection} {onDeleteMediaCollection}
    {onSetActiveTemplate} {onApplyTemplateToPreview} {onOpenTemplateEditor} {onDeleteTemplatesMany} {onInspectMedia} {onSnapshot}
    {onDropBgToItem} {onDropBgPresetToItem} {onDropAudioToItem} {onDropTemplateToItem}
    {onSetBgPresetForItem} {onSetBgPresetGlobal} {onUpsertCustomBg} {onDeleteCustomBg} {onDeleteCustomBgsMany} {onSaveBgWithStyle}
    onOpenIndexer={(t) => (indexModalTab = t)}
  />
</div>

{#if indexModalTab}
  <LibraryIndexModal {snapshot} initialTab={indexModalTab} onClose={() => (indexModalTab = null)} {onSnapshot} />
{/if}

<style>
  .left-center-area { display: grid; grid-template-columns: minmax(0, 1fr); min-width: 0; min-height: 0; overflow: hidden; }
  .top-split { display: grid; min-width: 0; min-height: 0; overflow: hidden; }
  .schedule-pane { min-width: 0; min-height: 0; overflow: hidden; }
</style>
