<script lang="ts">
  import { onMount } from "svelte";
  import { api, applyStatePayload, isTauriRuntime, onMenuAction, onProjectionUpdated, onThumbnailReady } from "../../lib/ipc";
  import { dispatchOverrideOrToggleLive, dispatchScheduleDrop, runExportBundle, runImportAllMedia, runOpenSchedule, runSaveSchedule, runSaveScheduleAs, styleApplyNotice } from "../../lib/operatorHelpers";
  import { scheduleLibraryApi, type ActiveScheduleMeta } from "../../lib/scheduleLibraryApi";
  import { presentationApi } from "../../lib/presentationApi";
  import { syncNdiScreens } from "../../lib/ndiRenderer";
  import { pickAndAddTempToSchedule } from "../../lib/pdf";
  import { handleOperatorKeydown, isMacPlatform } from "../../lib/shortcuts";
  import { findSnapshotItem } from "../../lib/style";
  import { LIB_TAB_IDS, loadStoredNum, loadStoredStr, saveStoredNum, saveStoredStr, startSplitDrag, type LibTab } from "../../lib/split";
  import { isSlideSentToStream, type DisplayInfo, type MediaAsset, type OverrideMode, type PresentationItem, type ProjectionSnapshot, type StatePayload } from "../../lib/types";
  import type { SettingsTab } from "../settings/SettingsModal.svelte";
  import AiAgentPanel from "./AiAgentPanel.svelte";
  import WinMenuBar from "./WinMenuBar.svelte";
  import TopBar from "./TopBar.svelte";
  import LeftCenterArea from "./LeftCenterArea.svelte";
  import MonitorPair from "./MonitorPair.svelte";
  import AudioDeck from "./AudioDeck.svelte";
  import ModalHost from "./ModalHost.svelte";
  import PresentationEditorView from "./PresentationEditorView.svelte";
  import SongEditorView from "./SongEditorView.svelte";
  import SplitHandle from "./SplitHandle.svelte";
  import StatusBar from "./StatusBar.svelte";
  import BootScreen from "./BootScreen.svelte";

  let snapshot = $state<ProjectionSnapshot | null>(null);
  let displays = $state<DisplayInfo[]>([]);
  let statusNotice = $state<string | null>(null);
  let showSongModal = $state(false); let showDeckEditor = $state(false); let showTemplates = $state(false);
  let initialTemplateId = $state<string | null>(null);
  let showSettings = $state(false); let showQuickSearch = $state(false); let showScheduleLibrary = $state(false); let showAiPanel = $state(false);
  let activeSchMeta = $state<ActiveScheduleMeta>({ id: null, name: null, filePath: null });
  let settingsTab = $state<SettingsTab>("display");
  let editingSong = $state<PresentationItem | null>(null); let editingDeck = $state<PresentationItem | null>(null);
  let transitionModal = $state<{ item: PresentationItem | null; open: boolean }>({ item: null, open: false });
  let contextMenu = $state<{ item: PresentationItem; x: number; y: number; bulkIds?: string[] } | null>(null);
  let inspectingMedia = $state<MediaAsset | null>(null); let previewVideoSeek = $state<{ itemId: string; seconds: number } | null>(null);
  let rightColW = $state(loadStoredNum("lumina.opRightW", 356, 280, 540));
  const storedTab = loadStoredStr("lumina.libTab", "songs");
  let activeLibTab = $state<LibTab>(LIB_TAB_IDS.includes(storedTab as LibTab) ? (storedTab as LibTab) : "songs");
  let libOpen = $state(loadStoredStr("lumina.libOpen", "1") !== "0");
  const setLibOpen = (next: boolean) => { libOpen = next; saveStoredStr("lumina.libOpen", next ? "1" : "0"); };
  const openTab = (tab: LibTab) => { activeLibTab = tab; saveStoredStr("lumina.libTab", tab); setLibOpen(true); };
  const selectLibTab = (tab: LibTab) => openTab(tab);
  const jumpLibTab = (idx: number) => { if (LIB_TAB_IDS[idx]) openTab(LIB_TAB_IDS[idx]); };

  let previewItem = $derived(findSnapshotItem(snapshot, snapshot?.previewItemId));
  let activePreviewSeek = $derived(previewItem?.kind === "video" && previewVideoSeek?.itemId === previewItem.id ? previewVideoSeek.seconds : null);
  let previewClip = $derived(previewItem?.clipMediaId && snapshot ? (snapshot.media.find((m) => m.id === previewItem.clipMediaId) ?? null) : null);
  let audioTrack = $derived(snapshot?.audioDeck.trackId ? (snapshot.media.find((m) => m.id === snapshot?.audioDeck.trackId) ?? null) : null);

  let activeDisplay = $derived.by(() => {
    const id = snapshot?.screens.find((s) => s.role === "main")?.displayId;
    return (id ? displays.find((d) => d.id === id) : null) ?? displays.find((d) => !d.isPrimary) ?? displays[0] ?? null;
  });

  let actionSeq = 0;
  async function runAction(promise: Promise<StatePayload>, notice?: string) {
    const seq = ++actionSeq;
    try {
      statusNotice = notice ?? null;
      const payload = await promise;
      if (seq >= actionSeq) snapshot = applyStatePayload(snapshot, payload);
    } catch (err) { statusNotice = `Error: ${err instanceof Error ? err.message : String(err)}`; }
  }
  async function tryUi(work: () => Promise<void>) {
    try { await work(); } catch (err) { statusNotice = `Error: ${err instanceof Error ? err.message : String(err)}`; }
  }
  const openSettings = (tab: SettingsTab = "display") => { settingsTab = tab; showSettings = true; };
  const openItemEditor = (item: PresentationItem) => {
    if (item.kind === "presentation" || item.kind === "image" || item.kind === "announcement") {
      editingDeck = item; showDeckEditor = true;
    } else { editingSong = item; showSongModal = true; }
  };

  const handleImport = () => void tryUi(() => runImportAllMedia(runAction));
  const applySchPath = (p: string | null) => { if (p) { activeSchMeta = { ...activeSchMeta, filePath: p }; void scheduleLibraryApi.setActiveFilePath(p).catch(() => {}); } };
  const handleSaveSchedule = () => void tryUi(async () => applySchPath(await runSaveSchedule((m) => (statusNotice = m), activeSchMeta.filePath)));
  const handleSaveScheduleAs = () => void tryUi(async () => applySchPath(await runSaveScheduleAs((m) => (statusNotice = m))));
  const handleExportBundle = () => void tryUi(async () => { await runExportBundle((m) => (statusNotice = m)); });
  const handleOpenSchedule = () => void tryUi(async () => applySchPath(await runOpenSchedule((s) => (snapshot = s), (m) => (statusNotice = m), runAction)));
  const handleNewSchedule = () => void tryUi(async () => {
    const res = await scheduleLibraryApi.newBlank();
    activeSchMeta = res.active; snapshot = res.snapshot; statusNotice = "New blank schedule ready";
  });
  const handleAddTemp = (kind: "pdf" | "video" | "image") => void tryUi(async () => {
    const res = await pickAndAddTempToSchedule(kind, (msg) => (statusNotice = msg));
    if (res) { snapshot = res.snapshot; statusNotice = res.notice; }
  });
  const loadDisplays = () => void tryUi(async () => { displays = await api.getDisplays(); });

  const applyStyle = (tid: string, itemId: string, label: string) => {
    const target = findSnapshotItem(snapshot, itemId);
    void runAction(api.applyTemplateToItem(tid, itemId), styleApplyNotice(target, label));
  };
  const closeTopModal = () => {
    if (transitionModal.open) transitionModal = { item: null, open: false };
    else if (showScheduleLibrary) showScheduleLibrary = false;
    else if (showQuickSearch) showQuickSearch = false;
    else if (showTemplates || showSettings) { showTemplates = false; showSettings = false; }
    else if (showDeckEditor) showDeckEditor = false;
    else showSongModal = false;
  };
  const handleMenuAction = (action: string) => {
    if (action === "open_settings" || action === "open_display_settings") openSettings("display");
    else if (action === "open_schedule") void handleOpenSchedule();
    else if (action === "save_schedule") void handleSaveSchedule();
    else if (action === "toggle_output") void runAction(api.toggleOutputWindow(!snapshot?.outputOpen, null));
    else if (action === "toggle_stage") void runAction(api.toggleStageWindow(!snapshot?.stageOpen, null));
  };
  function onWindowKeydown(e: KeyboardEvent) {
    const modalOpen = showSongModal || showDeckEditor || showTemplates || showSettings || showQuickSearch || showScheduleLibrary || transitionModal.open;
    handleOperatorKeydown(e, modalOpen, snapshot, closeTopModal, (p) => void runAction(p), () => void runAction(api.goLive(null, null, activePreviewSeek)), () => setLibOpen(!libOpen), jumpLibTab,
      { onOpenSettings: () => openSettings("display"), onOpenSchedule: () => void handleOpenSchedule(), onSaveSchedule: () => void handleSaveSchedule(), onQuickSearch: () => (showQuickSearch = !showQuickSearch) });
  }
  onMount(() => {
    let unlisten: (() => void) | undefined; let unlistenMenu: (() => void) | undefined; let unlistenThumb: (() => void) | undefined;
    void (async () => {
      await runAction(api.getSnapshot());
      if (snapshot?.dbError) statusNotice = `Database error (changes won't be saved): ${snapshot.dbError}`;
      void loadDisplays();
      void scheduleLibraryApi.getLibrary().then((st) => (activeSchMeta = st.active)).catch(() => {});
      try {
        unlisten = await onProjectionUpdated((next) => { actionSeq += 1; snapshot = next; }, () => snapshot);
        unlistenThumb = await onThumbnailReady((mediaId) => {
          if (snapshot) snapshot = { ...snapshot, media: snapshot.media.map((m) => (m.id === mediaId ? { ...m, hasThumbnail: true } : m)) };
        });
        unlistenMenu = await onMenuAction(handleMenuAction);
      } catch (err) { statusNotice = `Event error: ${err instanceof Error ? err.message : String(err)}`; }
    })();
    return () => { unlisten?.(); unlistenMenu?.(); unlistenThumb?.(); };
  });

  $effect(() => { syncNdiScreens(snapshot); });
</script>

<svelte:window onkeydowncapture={onWindowKeydown} />

{#if snapshot}
  {@const showWinMenu = isTauriRuntime && !isMacPlatform}
  <div class="operator-shell" class:has-menubar={showWinMenu}>
    {#if showWinMenu}
      <WinMenuBar outputOpen={snapshot.outputOpen} stageOpen={snapshot.stageOpen} overrideMode={snapshot.overrideMode} textCleared={Boolean(snapshot.textCleared || snapshot.overrideMode === "clearText")} {libOpen} onNewSong={() => { editingSong = null; showSongModal = true; }} onNewDeck={() => { editingDeck = null; showDeckEditor = true; }} onOpenSchedule={handleOpenSchedule} onSaveSchedule={handleSaveSchedule} onExportBundle={handleExportBundle} onToggleOutput={() => void runAction(api.toggleOutputWindow(!snapshot?.outputOpen, null))} onToggleStage={() => void runAction(api.toggleStageWindow(!snapshot?.stageOpen, null))} onSetOverride={(mode: OverrideMode) => dispatchOverrideOrToggleLive(mode, snapshot, runAction)} onToggleLibrary={() => setLibOpen(!libOpen)} onOpenSettings={openSettings} onShowAbout={() => (statusNotice = "Lumina v0.1.6 — Church Presentation Engine")} />
    {/if}
    <TopBar
      {activeDisplay} outputOpen={snapshot.outputOpen} screens={snapshot.screens} webServer={snapshot.webServer} inEditor={showSongModal || showDeckEditor} aiOpen={showAiPanel}
      propsList={snapshot.props ?? []} activeProps={snapshot.activeProps ?? []}
      remoteConfig={snapshot.remoteConfig ?? { enabled: false, liveLocked: false, clickerPin: "1122", assistantPin: "3344", fullPin: "7788" }} remoteSessions={snapshot.remoteSessions ?? []}
      luxoraConfig={snapshot.luxoraConfig}
      liveStepLabel={snapshot.live.item ? `${snapshot.live.slideIndex + 1}/${snapshot.live.item.slides.length}` : null} overrideMode={snapshot.overrideMode} textCleared={Boolean(snapshot.textCleared || snapshot.overrideMode === "clearText")} stageControl={snapshot.stageControl}
      onSnapshot={(next) => (snapshot = next)}
      onToggleAi={() => (showAiPanel = !showAiPanel)}
      onToggleScreen={(id, en) => void runAction(api.toggleScreen(id, en))} onUpdateRemoteConfig={(cfg) => void runAction(api.updateRemoteConfig(cfg))} onKickRemote={(sid) => void runAction(api.kickRemoteSession(sid))}
      onUpdateStageControl={(opts) => void runAction(api.updateStageControl(opts))} onStepLive={(delta) => void runAction(api.stepLiveSlide(delta))}
      onSetOverride={(mode: OverrideMode) => dispatchOverrideOrToggleLive(mode, snapshot, runAction)} onOpenDisplaySettings={() => openSettings("display")} onOpenLuxoraSettings={() => openSettings("luxora")} onOpenAutoLyricsSettings={() => openSettings("autolyrics")} onOpenSettings={() => openSettings("display")}
    />

    {#if showSongModal}
      <SongEditorView
        {snapshot}
        editingItem={editingSong}
        isCurrentlyLive={Boolean(editingSong && snapshot.live.item?.id === editingSong.id)}
        onBack={() => (showSongModal = false)}
        onOpenTemplates={() => (showTemplates = true)}
        onSnapshot={(next) => (snapshot = next)}
        onSave={(opts) => {
          showSongModal = false;
          void runAction(api.upsertSong(opts), opts.applyToLive ? "Song saved & pushed live" : "Song saved");
        }}
      />
    {:else if showDeckEditor}
      <PresentationEditorView
        {snapshot}
        editingItem={editingDeck}
        isCurrentlyLive={Boolean(editingDeck && snapshot.live.item?.id === editingDeck.id)}
        onBack={() => (showDeckEditor = false)}
        onSave={(item, addToSchedule, applyToLive) => {
          showDeckEditor = false;
          void runAction(
            presentationApi.upsertPresentationDeck(item, addToSchedule, applyToLive),
            applyToLive ? "Presentation saved & pushed live" : addToSchedule ? "Presentation saved & added to Schedule" : "Presentation saved",
          );
        }}
        onSaveTransitionsConfig={(cfg) => void runAction(presentationApi.updateTransitionsConfig(cfg), "Transitions saved")}
      />
    {:else}
      <div class="workspace-grid" style:grid-template-columns="minmax(480px, 1fr) 7px {rightColW}px">
      <LeftCenterArea
        {snapshot} {previewItem} {previewClip} {activePreviewSeek}
        {activeLibTab} {libOpen}
        onSelectLibTab={selectLibTab} onToggleLibOpen={() => setLibOpen(!libOpen)}
        schedule={snapshot.schedule} library={snapshot.library} media={snapshot.media}
        templates={snapshot.templates} theme={snapshot.theme} activeTemplateId={snapshot.activeTemplateId}
        collections={snapshot.collections} mediaCollections={snapshot.mediaCollections}
        previewItemId={snapshot.previewItemId} liveItemId={snapshot.live.item?.id ?? null}
        globalBgMediaId={snapshot.globalBgMediaId} audioTrackId={snapshot.audioDeck.trackId}
        onPreviewItem={(id) => void runAction(api.selectPreviewItem(id, 0))}
        onGoLiveItem={(id) => void runAction(api.goLive(id, 0))}
        onContextItem={(item, x, y, bulkIds) => (contextMenu = { item, x, y, bulkIds })}
        onMoveSchedule={(entryId, delta) => void runAction(api.moveScheduleItem(entryId, delta))}
        onRemoveSchedule={(entryId) => void runAction(api.removeFromSchedule(entryId))}
        onAddToSchedule={(itemId) => void runAction(api.addToSchedule(itemId))}
        onDropToSchedule={(p, idx) => dispatchScheduleDrop(p, idx, snapshot?.schedule.length ?? 1, runAction)}
        onDropBgToItem={(mediaId, itemId) => void runAction(api.setBackgroundMedia(mediaId, itemId), "Updated song background")}
        onDropBgPresetToItem={(preset, itemId) => void runAction(api.setBackgroundPreset(preset, itemId), "Updated song shader background")}
        onDropAudioToItem={(mediaId, itemId) => void runAction(api.setItemAudio(itemId, mediaId), "Linked audio track to song")}
        onDropTemplateToItem={(tid, itemId) => applyStyle(tid, itemId, "Applied style to item")}
        onSetBgPresetForItem={(preset) => { if (previewItem) void runAction(api.setBackgroundPreset(preset, previewItem.id), "Applied shader background to song"); }}
        onSetBgPresetGlobal={(preset) => void runAction(api.setBackgroundPreset(preset, null), preset ? "Updated global shader background" : "Cleared global shader background")}
        onUpsertCustomBg={(bg) => void runAction(api.upsertCustomBackground(bg), `Saved "${bg.name}" to Background Studio`)}
        onDeleteCustomBg={(id) => void runAction(api.deleteCustomBackground(id), "Deleted custom background")} onDeleteCustomBgsMany={(ids) => void runAction(api.deleteCustomBackgroundsMany(ids), `Deleted ${ids.length} custom background(s)`)}
        onSaveBgWithStyle={(bg, tpl) => void tryUi(async () => { await runAction(api.upsertCustomBackground(bg)); await runAction(api.upsertTemplate(tpl), `Saved "${bg.name}" + Style`); })}
        onSaveSchedule={() => void handleSaveSchedule()} onSaveScheduleAs={() => void handleSaveScheduleAs()} onOpenScheduleLibrary={() => (showScheduleLibrary = true)} onNewSchedule={handleNewSchedule} activeScheduleLabel={activeSchMeta.name || (activeSchMeta.filePath ? (activeSchMeta.filePath.split(/[\\/]/).pop() ?? null) : null)} onOpenSchedule={() => void handleOpenSchedule()} onClearSchedule={(keepSections) => void runAction(api.clearSchedule(Boolean(keepSections)), keepSections ? "Cleared items from schedule" : "Schedule cleared")} onAddTempSchedule={handleAddTemp}
        onAddSection={(title, color) => void runAction(api.addScheduleSection(title, color), `Added section "${title}"`)}
        onUpdateSection={(entryId, title, color) => void runAction(api.updateScheduleSection(entryId, title, color ?? null))}
        onOpenQuickSearch={() => (showQuickSearch = true)}
        onNewSong={() => { editingSong = null; showSongModal = true; }}
        onEditSong={openItemEditor}
        onNewDeck={() => { editingDeck = null; showDeckEditor = true; }}
        onEditDeck={(item) => { editingDeck = item; showDeckEditor = true; }}
        onToggleFavorite={(id) => void runAction(api.toggleFavorite(id))}
        onCreateCollection={(name) => void runAction(api.createCollection(name))}
        onDeleteCollection={(name) => void runAction(api.deleteCollection(name))}
        onImportMedia={handleImport}
        onImportPaths={(paths) => void runAction(api.importMediaFiles(paths, null), `Imported ${paths.length} media file(s)`)}
        onRemoveMedia={(id) => void runAction(api.removeMedia(id))} onRemoveMediaMany={(ids) => void runAction(api.removeMediaMany(ids), `Removed ${ids.length} media item(s)`)}
        onProjectMedia={(mediaId, target) => void runAction(api.projectMediaClip(mediaId, target, null))}
        onCreateImageDeck={(title, mediaIds) => void runAction(api.createImageDeck(title, mediaIds, true), `Deck "${title}" created`)}
        onSetBgForItem={(bgId) => { if (previewItem) void runAction(api.setBackgroundMedia(bgId, previewItem.id)); }}
        onSetBgGlobal={(bgId) => void runAction(api.setBackgroundMedia(bgId, null))}
        onLoadAudio={(trackId) => void runAction(api.controlAudio({ trackId, playing: true }))}
        onQueueAudio={(mediaId) => void runAction(api.manageAudioQueue("add", { mediaId }), "Added track to Audio Queue")}
        onToggleMediaFavorite={(id) => void runAction(api.toggleMediaFavorite(id))}
        onSetMediaCollections={(id, cols) => void runAction(api.setMediaCollections(id, cols))}
        onCreateMediaCollection={(name) => void runAction(api.createMediaCollection(name))}
        onDeleteMediaCollection={(name) => void runAction(api.deleteMediaCollection(name))}
        onSetActiveTemplate={(tid) => void runAction(api.setActiveTemplate(tid), "Global style updated")}
        onApplyTemplateToPreview={(tid) => { if (previewItem) applyStyle(tid, previewItem.id, "Applied style to preview item"); }}
        onOpenTemplateEditor={(tid) => { initialTemplateId = tid ?? null; showTemplates = true; }} onDeleteTemplatesMany={(ids) => void runAction(api.deleteTemplatesMany(ids), `Deleted ${ids.length} style(s)`)}
        onInspectMedia={(asset) => (inspectingMedia = asset)}
        onSnapshot={(next) => (snapshot = next)}
        onSelectSlide={(idx) => { if (previewItem) void runAction(api.selectPreviewItem(previewItem.id, idx)); }}
        onGoLiveSlide={(idx, seekSeconds) => { if (previewItem) void runAction(api.goLive(previewItem.id, idx, seekSeconds ?? null)); }}
        onPreviewVideoTime={(itemId, seconds) => (previewVideoSeek = { itemId, seconds })}
        onDeleteSong={(itemId) => void runAction(api.deleteSong(itemId), "Song deleted")} onDeleteSongsMany={(ids) => void runAction(api.deleteSongsMany(ids), `Deleted ${ids.length} item(s)`)}
        onClearItemBg={(itemId) => void runAction(api.setBackgroundMedia(null, itemId))}
        onClearItemAudio={(itemId) => void runAction(api.setItemAudio(itemId, null), "Unlinked audio track")}
        onSetSlideBg={(itemId, idx, mediaId) => void runAction(api.setBackgroundMedia(mediaId, itemId, idx), mediaId ? "Slide background updated" : "Slide background cleared")}
        onToggleDeckStream={(it) => void runAction(presentationApi.updateDeckSettings(it.id, { sendToStream: it.sendToStream === false }), "Updated deck stream routing")}
        onSetDeckLoop={(it, sec) => void runAction(presentationApi.updateDeckSettings(it.id, { loopEnabled: sec > 0, loopIntervalSec: sec > 0 ? sec : (it.loopIntervalSec ?? 8) }), sec > 0 ? `Deck loop: ${sec}s` : "Deck loop off")}
        onToggleSlideStream={(it, idx) => { const cur = isSlideSentToStream(it, it.slides[idx]); void runAction(presentationApi.toggleSlideStream(it.id, idx, !cur)); }}
        onOpenTransitions={(it) => (transitionModal = { item: it, open: true })}
      />

      <SplitHandle axis="x" label="Resize workspace and monitors" onDragStart={(e) => startSplitDrag("x", e, rightColW, 280, 540, -1, (v) => (rightColW = v), (v) => saveStoredNum("lumina.opRightW", v))} />

      <MonitorPair
        {snapshot} {previewItem}
        onGoLive={() => void runAction(api.goLive(null, null, activePreviewSeek))}
        onStepLive={(delta, wrap) => void runAction(api.stepLiveSlide(delta, wrap))}
        onUpdateTheme={(theme, persist = true) => void runAction(api.updateTheme(theme, persist))}
        onOpenTemplates={() => (showTemplates = true)} onOpenSettings={() => openSettings("typography")} onOpenLuxoraSettings={() => openSettings("luxora")}
        onSnapshot={(next) => (snapshot = next)}
        onSetPreviewBg={(mediaId) => { if (previewItem) void runAction(api.setBackgroundMedia(mediaId, previewItem.id), "Updated song background"); }}
        onSetPreviewBgPreset={(preset) => { if (previewItem) void runAction(api.setBackgroundPreset(preset, previewItem.id), "Applied shader background to song"); }}
        onSetPreviewTemplate={(tid) => { if (previewItem) applyStyle(tid, previewItem.id, "Applied style to preview item"); }}
        onControlVideo={(opts) => void runAction(api.controlVideo(opts))}
        onExecuteMacro={(id) => void runAction(api.executeActionMacro(id), "Action pad executed")}
        onSaveMacros={(macros) => void runAction(api.saveActionMacros(macros), "Action pads saved")}
        onResetMacros={() => void runAction(api.resetActionMacros(), "Action pads reset")}
      />
    </div>
    {/if}

    <AudioDeck
      deck={snapshot.audioDeck} track={audioTrack} media={snapshot.media} fadeMs={snapshot.audioFadeMs}
      playlists={snapshot.audioPlaylists ?? []} audioMeta={snapshot.audioMeta ?? {}}
      videoLiveActive={Boolean(snapshot.live.item?.kind === "video" && snapshot.videoTransport.playing && !snapshot.videoTransport.muted && (snapshot.overrideMode === "live" || snapshot.overrideMode === "clearText"))}
      luxoraEnabled={Boolean(snapshot.luxoraConfig?.enabled)}
      onRunAction={(p, msg) => void runAction(p, msg)}
    />

    <StatusBar {statusNotice} {activeDisplay} />
  </div>

  <ModalHost
    {snapshot} {displays} {contextMenu} {inspectingMedia} {showTemplates} {initialTemplateId} {showSettings} {settingsTab} {showQuickSearch} {showScheduleLibrary} transitionTarget={transitionModal}
    onCloseContext={() => (contextMenu = null)} onCloseInspecting={() => (inspectingMedia = null)} onOpenEdit={openItemEditor}
    onCloseTemplates={() => { showTemplates = false; initialTemplateId = null; }} onCloseSettings={() => (showSettings = false)} onCloseQuickSearch={() => (showQuickSearch = false)} onCloseScheduleLibrary={() => (showScheduleLibrary = false)} onActiveScheduleMeta={(m) => (activeSchMeta = m)} onCloseTransitions={() => (transitionModal = { item: null, open: false })}
    onRefreshDisplays={() => void loadDisplays()} onRunAction={(p, msg) => void runAction(p, msg)} onSnapshot={(next, msg) => { snapshot = next; if (msg) statusNotice = msg; }}
  />
  <AiAgentPanel open={showAiPanel} onClose={() => (showAiPanel = false)} onOpenSettings={() => openSettings("mcp")} />
{/if}
<BootScreen ready={Boolean(snapshot)} {statusNotice} onRetry={() => void runAction(api.getSnapshot())} />
