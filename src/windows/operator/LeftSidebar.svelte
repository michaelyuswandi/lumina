<script lang="ts">
  import type { LuminaDragPayload } from "../../lib/drag";
  import { loadStoredNum, saveStoredNum, startSplitDrag } from "../../lib/split";
  import type { MediaAsset, PresentationItem, PresentationTemplate, ProjectionSnapshot, ScheduleEntry, SlideTheme } from "../../lib/types";
  import LibraryTabs from "./LibraryTabs.svelte";
  import SchedulePanel from "./SchedulePanel.svelte";
  import SplitHandle from "./SplitHandle.svelte";

  interface Props {
    snapshot?: ProjectionSnapshot | null;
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
    onContextItem: (item: PresentationItem, x: number, y: number) => void;
    onMoveSchedule: (entryId: string, delta: number) => void;
    onRemoveSchedule: (entryId: string) => void;
    onAddToSchedule: (itemId: string) => void;
    onDropToSchedule: (payload: LuminaDragPayload, targetIndex: number | null) => void;
    onDropBgToItem: (mediaId: string, itemId: string) => void;
    onDropAudioToItem: (mediaId: string, itemId: string) => void;
    onDropTemplateToItem: (templateId: string, itemId: string) => void;
    onSaveSchedule: () => void;
    onExportBundle: () => void;
    onOpenSchedule: () => void;
    onClearSchedule: () => void;
    onAddTempSchedule: (kind: "pdf" | "video" | "image") => void;
    onAddSection: (title: string, color: string) => void;
    onUpdateSection: (entryId: string, title: string, color?: string) => void;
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
    onInspectMedia: (asset: MediaAsset) => void;
    onSnapshot: (snap: ProjectionSnapshot) => void;
  }

  let {
    snapshot = null, schedule, library, media, templates, theme, activeTemplateId, collections, mediaCollections,
    previewItemId, liveItemId, globalBgMediaId, audioTrackId,
    onPreviewItem, onGoLiveItem, onContextItem, onMoveSchedule, onRemoveSchedule, onAddToSchedule,
    onDropToSchedule, onDropBgToItem, onDropAudioToItem, onDropTemplateToItem, onSaveSchedule, onExportBundle, onOpenSchedule, onClearSchedule, onAddTempSchedule, onAddSection, onUpdateSection,
    onNewSong, onEditSong, onNewDeck, onEditDeck, onToggleFavorite, onCreateCollection, onDeleteCollection, onImportMedia,
    onImportPaths, onRemoveMedia, onProjectMedia, onCreateImageDeck, onSetBgForItem, onSetBgGlobal,
    onLoadAudio, onQueueAudio, onToggleMediaFavorite, onSetMediaCollections, onCreateMediaCollection,
    onDeleteMediaCollection, onSetActiveTemplate, onApplyTemplateToPreview, onOpenTemplateEditor, onInspectMedia, onSnapshot,
  }: Props = $props();

  let sidebarEl = $state<HTMLElement | null>(null);
  let schPx = $state(loadStoredNum("lumina.schH", 260, 110, 560));
</script>

<aside bind:this={sidebarEl} class="pane sidebar" style:grid-template-rows="{schPx}px 7px minmax(0, 1fr)">
  <SchedulePanel
    {schedule} {library} {previewItemId} {liveItemId}
    luxoraEnabled={Boolean(snapshot?.luxoraConfig?.enabled)}
    luxoraCues={snapshot?.luxoraCues}
    {onPreviewItem} {onGoLiveItem} {onContextItem} {onMoveSchedule} {onRemoveSchedule}
    {onDropToSchedule} {onDropBgToItem} {onDropAudioToItem} {onDropTemplateToItem}
    {onSaveSchedule} {onExportBundle} {onOpenSchedule} {onClearSchedule} {onAddTempSchedule} {onAddSection} {onUpdateSection}
  />

  <SplitHandle
    axis="y"
    label="Resize schedule and library"
    onDragStart={(e) => {
      const maxH = Math.max(220, (sidebarEl?.clientHeight ?? 680) - 160);
      startSplitDrag("y", e, schPx, 110, maxH, 1, (v) => (schPx = v), (v) => saveStoredNum("lumina.schH", v));
    }}
  />

  <LibraryTabs
    {snapshot} {library} {media} {templates} {theme} {activeTemplateId} {collections} {mediaCollections} {previewItemId} {globalBgMediaId} {audioTrackId}
    {onPreviewItem} {onGoLiveItem} {onContextItem} {onAddToSchedule} {onNewSong} {onEditSong} {onNewDeck} {onEditDeck}
    {onToggleFavorite} {onCreateCollection} {onDeleteCollection}
    {onImportMedia} {onImportPaths} {onRemoveMedia} {onProjectMedia} {onCreateImageDeck}
    {onSetBgForItem} {onSetBgGlobal} {onLoadAudio} {onQueueAudio}
    {onToggleMediaFavorite} {onSetMediaCollections} {onCreateMediaCollection} {onDeleteMediaCollection}
    {onSetActiveTemplate} {onApplyTemplateToPreview} {onOpenTemplateEditor} {onInspectMedia} {onSnapshot}
    {onDropBgToItem} {onDropAudioToItem} {onDropTemplateToItem}
  />
</aside>

<style>
  .sidebar { display: grid; grid-template-columns: minmax(0, 1fr); min-width: 0; overflow: hidden; user-select: none; -webkit-user-select: none; }
</style>
