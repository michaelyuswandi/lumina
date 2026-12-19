<script lang="ts">
  import { api } from "../../lib/ipc";
  import { audioApi } from "../../lib/audioApi";
  import { presentationApi } from "../../lib/presentationApi";
  import { DEFAULT_TRANSITION_CONFIG, workspaceScopeForItem } from "../../lib/transitions";
  import type { DisplayInfo, MediaAsset, PresentationItem, ProjectionSnapshot, StatePayload } from "../../lib/types";
  import MediaInspectorModal from "./MediaInspectorModal.svelte";
  import ScheduleLibraryModal from "./ScheduleLibraryModal.svelte";
  import ScheduleQuickSearchModal from "./ScheduleQuickSearchModal.svelte";
  import type { ActiveScheduleMeta } from "../../lib/scheduleLibraryApi";
  import SongContextMenu from "./SongContextMenu.svelte";
  import TemplateModal from "./TemplateModal.svelte";
  import TransitionPicker from "./TransitionPicker.svelte";
  import SettingsModal, { type SettingsTab } from "../settings/SettingsModal.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    displays: DisplayInfo[];
    contextMenu: { item: PresentationItem; x: number; y: number; bulkIds?: string[] } | null;
    inspectingMedia?: MediaAsset | null;
    showTemplates: boolean;
    initialTemplateId?: string | null;
    showSettings: boolean;
    settingsTab: SettingsTab;
    showQuickSearch?: boolean;
    showScheduleLibrary?: boolean;
    transitionTarget?: { item: PresentationItem | null; open: boolean };
    onCloseContext: () => void;
    onCloseInspecting?: () => void;
    onOpenEdit: (item: PresentationItem) => void;
    onCloseTemplates: () => void;
    onCloseSettings: () => void;
    onCloseQuickSearch?: () => void;
    onCloseScheduleLibrary?: () => void;
    onActiveScheduleMeta?: (meta: ActiveScheduleMeta) => void;
    onCloseTransitions: () => void;
    onRefreshDisplays: () => void;
    onRunAction: (promise: Promise<StatePayload>, notice?: string) => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let {
    snapshot, displays, contextMenu, inspectingMedia = null, showTemplates, initialTemplateId = null,
    showSettings, settingsTab, showQuickSearch = false, showScheduleLibrary = false, transitionTarget = { item: null, open: false },
    onCloseContext, onCloseInspecting, onOpenEdit, onCloseTemplates, onCloseSettings, onCloseQuickSearch, onCloseScheduleLibrary, onActiveScheduleMeta, onCloseTransitions,
    onRefreshDisplays, onRunAction, onSnapshot,
  }: Props = $props();
</script>

{#if contextMenu}
  {@const activeCtx = contextMenu}
  <SongContextMenu
    item={activeCtx.item}
    collections={snapshot.collections}
    {snapshot}
    x={activeCtx.x}
    y={activeCtx.y}
    onClose={onCloseContext}
    onPreview={() => onRunAction(api.selectPreviewItem(activeCtx.item.id, 0))}
    onGoLive={() => onRunAction(api.goLive(activeCtx.item.id, 0))}
    onEdit={() => onOpenEdit(activeCtx.item)}
    onToggleFavorite={() => onRunAction(api.toggleFavorite(activeCtx.item.id))}
    onSetCollections={(cols) => onRunAction(api.setItemCollections(activeCtx.item.id, cols))}
    onAddSchedule={() => onRunAction(api.addToSchedule(activeCtx.item.id))}
    onDuplicate={() => onRunAction(api.duplicateSong(activeCtx.item.id), "Song duplicated")}
    onDelete={() => onRunAction(api.deleteSong(activeCtx.item.id), "Song deleted")}
    bulkCount={activeCtx.bulkIds?.length ?? 0}
    onDeleteMany={() => { if (activeCtx.bulkIds?.length) onRunAction(api.deleteSongsMany(activeCtx.bulkIds), `Deleted ${activeCtx.bulkIds.length} item(s)`); }}
    {onSnapshot}
  />
{/if}

{#if showTemplates}
  <TemplateModal
    {snapshot}
    {initialTemplateId}
    onClose={onCloseTemplates}
    onSaveTemplate={(tpl) => onRunAction(api.upsertTemplate(tpl), `Style "${tpl.name}" saved`)}
    onDeleteTemplate={(id) => onRunAction(api.deleteTemplate(id), "Style deleted")}
    onSetActive={(id) => onRunAction(api.setActiveTemplate(id), "Global style updated")}
  />
{/if}

{#if showSettings}
  <SettingsModal
    {snapshot}
    {displays}
    initialTab={settingsTab}
    onClose={onCloseSettings}
    {onSnapshot}
    {onRefreshDisplays}
    onSetAutoOpenOutput={(enabled) => onRunAction(api.setAutoOpenOutputOnLive(enabled))}
    onSetCopyMedia={(enabled) => onRunAction(api.setCopyMediaOnImport(enabled))}
    onUpdateTheme={(theme) => onRunAction(api.updateTheme(theme))}
    onSetLogoPath={(path) =>
      onRunAction(api.setLogoMedia(path), path ? "Church logo updated" : "Logo reset")}
    onToggleScreen={(id, en) => onRunAction(api.toggleScreen(id, en))}
    onUpsertScreen={(scr) => onRunAction(api.upsertScreen(scr), `Saved screen "${scr.name}"`)}
    onDeleteScreen={(id) => onRunAction(api.deleteScreen(id), "Screen deleted")}
    onSetWebPort={(port) => onRunAction(api.setWebPort(port), `Web port updated to ${port}`)}
    onResetScreens={() => onRunAction(api.resetScreens(), "Screens reset to defaults")}
    onSetLiveSafety={(opts) => onRunAction(api.setLiveSafetyPrefs(opts))}
  />
{/if}

{#if transitionTarget.open}
  <TransitionPicker
    config={snapshot.transitions ?? DEFAULT_TRANSITION_CONFIG}
    mode={transitionTarget.item ? "item" : "workspace"}
    initialScope={workspaceScopeForItem(transitionTarget.item, null)}
    currentOverride={transitionTarget.item?.transition ?? null}
    targetLabel={transitionTarget.item ? `Deck: ${transitionTarget.item.title}` : ""}
    onSaveConfig={(cfg) => onRunAction(presentationApi.updateTransitionsConfig(cfg), "Transitions saved")}
    onApplyOverride={(spec) => {
      if (transitionTarget.item) {
        onRunAction(presentationApi.updateDeckSettings(transitionTarget.item.id, { transition: spec }), "Deck transition updated");
      }
    }}
    onClose={onCloseTransitions}
  />
{/if}

{#if inspectingMedia}
  <MediaInspectorModal
    asset={inspectingMedia}
    meta={(snapshot.audioMeta ?? {})[inspectingMedia.id] ?? {}}
    screens={snapshot.screens}
    {displays}
    isCurrentAudioTrack={Boolean(snapshot.audioDeck.trackId === inspectingMedia.id)}
    onSeekAudioPreview={(sec) => void onRunAction(api.controlAudio({ seekSeconds: sec }))}
    onSave={(m) => inspectingMedia && void onRunAction(audioApi.setAudioTrackMeta(inspectingMedia.id, m), "Media settings saved")}
    onClose={() => onCloseInspecting?.()}
  />
{/if}

{#if showQuickSearch}
  <ScheduleQuickSearchModal
    library={snapshot.library}
    onClose={() => onCloseQuickSearch?.()}
    {onRunAction}
    {onSnapshot}
  />
{/if}

{#if showScheduleLibrary}
  <ScheduleLibraryModal
    currentItemCount={snapshot.schedule.filter((s) => !s.sectionHeader).length}
    {onSnapshot}
    onActiveMetaChange={onActiveScheduleMeta}
    onClose={() => onCloseScheduleLibrary?.()}
  />
{/if}
