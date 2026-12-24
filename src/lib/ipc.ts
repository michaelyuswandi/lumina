import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime, setMediaServerPort } from "./mediaUrls";
import { mergeLiveUpdate } from "./snapshotMerge";
import type {
  ActionMacro, BibleBookInfo, BibleStatus, BibleVerse, BundleExportReport, BundleImportReport,
  CapturePermissionStatus, CaptureTarget, CustomBackground, DisplayInfo, EwScanReport,
  ImportConflictMode, ImportResult, KeystoneCorners, LiveProjectionUpdate, MediaKind,
  NdiSourceInfo, NdiStatus, OutputPlacement, OutputScreen, OverrideMode, PhoneCamStatus, PresentationTemplate,
  ProjectionSnapshot, RemoteConfig, Slide, SlideTheme, SongStyleOverride, StorageStats,
  WebServerStatus,
} from "./types";

export * from "./mediaUrls";
export * from "./pickers";
export { applyStatePayload, mergeLiveUpdate } from "./snapshotMerge";

export const api = {
  getSnapshot: async (): Promise<ProjectionSnapshot> => {
    if (!isTauriRuntime) {
      const res = await fetch("/api/snapshot", { cache: "no-store" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return (await res.json()) as ProjectionSnapshot;
    }
    const snap = await invoke<ProjectionSnapshot>("get_snapshot");
    setMediaServerPort(snap.mediaPort);
    return snap;
  },
  getDisplays: () => invoke<DisplayInfo[]>("get_displays"),
  toggleOutputWindow: (openWin: boolean, displayId: string | null) =>
    invoke<ProjectionSnapshot>("toggle_output_window", { open: openWin, displayId }),
  toggleStageWindow: (openWin: boolean, displayId: string | null) =>
    invoke<ProjectionSnapshot>("toggle_stage_window", { open: openWin, displayId }),
  setOutputDisplay: (displayId: string) =>
    invoke<ProjectionSnapshot>("set_output_display", { displayId }),
  setOutputPlacement: (placement: OutputPlacement) =>
    invoke<ProjectionSnapshot>("set_output_placement", { placement }),
  setAutoOpenOutputOnLive: (enabled: boolean) =>
    invoke<ProjectionSnapshot>("set_auto_open_output_on_live", { enabled }),
  setStageDisplay: (displayId: string) =>
    invoke<ProjectionSnapshot>("set_stage_display", { displayId }),
  setStagePlacement: (placement: OutputPlacement) =>
    invoke<ProjectionSnapshot>("set_stage_placement", { placement }),
  updateStageControl: (opts: {
    alertText?: string;
    alertActive?: boolean;
    timerDurationSec?: number;
    timerAction?: "start" | "pause" | "reset";
  }) => invoke<LiveProjectionUpdate>("update_stage_control", opts),
  selectPreviewItem: (itemId: string, slideIndex = 0) =>
    invoke<LiveProjectionUpdate>("select_preview_item", { itemId, slideIndex }),
  goLive: (itemId: string | null = null, slideIndex: number | null = null, seekSeconds: number | null = null) =>
    invoke<LiveProjectionUpdate>("go_live", { itemId, slideIndex, seekSeconds }),
  stepLiveSlide: (delta: number, wrap = false) =>
    invoke<LiveProjectionUpdate>("step_live_slide", { delta, wrap }),
  jumpLiveSection: (prefix: string) =>
    invoke<LiveProjectionUpdate>("jump_live_section", { prefix }),
  setOverrideMode: (mode: OverrideMode) =>
    invoke<LiveProjectionUpdate>("set_override_mode", { mode }),
  setTextCleared: (cleared: boolean) =>
    invoke<LiveProjectionUpdate>("set_text_cleared", { cleared }),
  updateTheme: (theme: SlideTheme, persist = true) =>
    invoke<LiveProjectionUpdate>("update_theme", { theme, persist }),
  addToSchedule: (itemId: string, index: number | null = null) =>
    invoke<ProjectionSnapshot>("add_to_schedule", { itemId, index }),
  reorderSchedule: (entryId: string, targetIndex: number) =>
    invoke<ProjectionSnapshot>("reorder_schedule", { entryId, targetIndex }),
  removeFromSchedule: (entryId: string) =>
    invoke<ProjectionSnapshot>("remove_from_schedule", { entryId }),
  moveScheduleItem: (entryId: string, delta: number) =>
    invoke<ProjectionSnapshot>("move_schedule_item", { entryId, delta }),
  clearSchedule: (keepSections = false) => invoke<ProjectionSnapshot>("clear_schedule", { keepSections }),
  addScheduleSection: (title: string, color: string | null = null, index: number | null = null) =>
    invoke<ProjectionSnapshot>("add_schedule_section", { title, color, index }),
  updateScheduleSection: (entryId: string, title: string, color: string | null = null) =>
    invoke<ProjectionSnapshot>("update_schedule_section", { entryId, title, color }),
  executeActionMacro: (macroId: string) => invoke<ProjectionSnapshot>("execute_action_macro", { macroId }),
  saveActionMacros: (macros: ActionMacro[]) => invoke<ProjectionSnapshot>("save_action_macros", { macros }),
  resetActionMacros: () => invoke<ProjectionSnapshot>("reset_action_macros"),
  saveScheduleFile: (filePath: string) => invoke<void>("save_schedule_file", { filePath }),
  loadScheduleFile: (filePath: string) =>
    invoke<ProjectionSnapshot>("load_schedule_file", { filePath }),
  exportServiceBundle: (filePath: string) =>
    invoke<BundleExportReport>("export_service_bundle", { filePath }),
  importServiceBundle: (filePath: string) =>
    invoke<BundleImportReport>("import_service_bundle", { filePath }),
  importMediaFiles: (paths: string[], kind: MediaKind | null = null) =>
    invoke<ProjectionSnapshot>("import_media_files", { paths, kind }),
  addLiveInput: (name: string, path: string, mime: string) =>
    invoke<ProjectionSnapshot>("add_live_input", { name, path, mime }),
  projectMediaClip: (
    mediaId: string,
    target: "preview" | "live" | "schedule",
    index: number | null = null,
  ) => invoke<ProjectionSnapshot>("project_media_clip", { mediaId, target, index }),
  toggleMediaFavorite: (mediaId: string) =>
    invoke<ProjectionSnapshot>("toggle_media_favorite", { mediaId }),
  setMediaCollections: (mediaId: string, collections: string[]) =>
    invoke<ProjectionSnapshot>("set_media_collections", { mediaId, collections }),
  createMediaCollection: (name: string) =>
    invoke<ProjectionSnapshot>("create_media_collection", { name }),
  deleteMediaCollection: (name: string) =>
    invoke<ProjectionSnapshot>("delete_media_collection", { name }),
  saveMediaThumbnail: (mediaId: string, jpegBytes: Uint8Array) =>
    invoke<void>("save_media_thumbnail", jpegBytes, { headers: { "x-media-id": mediaId } }),
  createImageDeck: (title: string, mediaIds: string[], addToSchedule = true) =>
    invoke<ProjectionSnapshot>("create_image_deck", { title, mediaIds, addToSchedule }),
  removeMedia: (mediaId: string) =>
    invoke<ProjectionSnapshot>("remove_media", { mediaId }),
  removeMediaMany: (mediaIds: string[]) =>
    invoke<ProjectionSnapshot>("remove_media_many", { mediaIds }),
  setBackgroundMedia: (
    mediaId: string | null,
    itemId: string | null,
    slideIndex: number | null = null,
  ) => invoke<ProjectionSnapshot>("set_background_media", { mediaId, itemId, slideIndex }),
  setBackgroundPreset: (
    preset: string | null,
    itemId: string | null,
    slideIndex: number | null = null,
  ) => invoke<ProjectionSnapshot>("set_background_preset", { preset, itemId, slideIndex }),
  upsertCustomBackground: (background: CustomBackground) =>
    invoke<ProjectionSnapshot>("upsert_custom_background", { background }),
  deleteCustomBackground: (id: string) =>
    invoke<ProjectionSnapshot>("delete_custom_background", { id }),
  deleteCustomBackgroundsMany: (ids: string[]) =>
    invoke<ProjectionSnapshot>("delete_custom_backgrounds_many", { ids }),
  setLogoMedia: (path: string | null) => invoke<ProjectionSnapshot>("set_logo_media", { path }),
  controlVideo: (opts: { playing?: boolean; looping?: boolean; muted?: boolean; volume?: number; seekSeconds?: number; playbackRate?: number }) =>
    invoke<LiveProjectionUpdate>("control_video", opts),
  reportVideoProgress: (positionSeconds: number, durationSeconds: number) =>
    invoke<void>("report_video_progress", { positionSeconds, durationSeconds }),
  controlAudio: (opts: { trackId?: string | null; playing?: boolean; looping?: boolean; volume?: number; triggerFadeOut?: boolean; seekSeconds?: number }) =>
    invoke<LiveProjectionUpdate>("control_audio", opts),
  upsertSong: (opts: {
    id: string | null;
    title: string;
    author: string;
    rawLyrics: string;
    slides: Slide[] | null;
    templateId: string | null;
    styleOverride: SongStyleOverride | null;
    backgroundMediaId: string | null;
    backgroundPreset: string | null;
    applyToLive: boolean;
  }) => invoke<ProjectionSnapshot>("upsert_song", opts),
  duplicateSong: (itemId: string) => invoke<ProjectionSnapshot>("duplicate_song", { itemId }),
  deleteSong: (itemId: string) => invoke<ProjectionSnapshot>("delete_song", { itemId }),
  deleteSongsMany: (itemIds: string[]) =>
    invoke<ProjectionSnapshot>("delete_songs_many", { itemIds }),
  upsertTemplate: (template: PresentationTemplate) =>
    invoke<ProjectionSnapshot>("upsert_template", { template }),
  deleteTemplate: (templateId: string) =>
    invoke<ProjectionSnapshot>("delete_template", { templateId }),
  deleteTemplatesMany: (templateIds: string[]) =>
    invoke<ProjectionSnapshot>("delete_templates_many", { templateIds }),
  setActiveTemplate: (templateId: string) =>
    invoke<ProjectionSnapshot>("set_active_template", { templateId }),
  applyTemplateToItem: (templateId: string | null, itemId: string) =>
    invoke<ProjectionSnapshot>("apply_template_to_item", { templateId, itemId }),
  toggleFavorite: (itemId: string) =>
    invoke<ProjectionSnapshot>("toggle_favorite", { itemId }),
  setItemCollections: (itemId: string, collections: string[]) =>
    invoke<ProjectionSnapshot>("set_item_collections", { itemId, collections }),
  createCollection: (name: string) =>
    invoke<ProjectionSnapshot>("create_collection", { name }),
  deleteCollection: (name: string) =>
    invoke<ProjectionSnapshot>("delete_collection", { name }),
  scanEwFolder: (folderPath: string) =>
    invoke<EwScanReport>("scan_ew_folder", { folderPath }),
  importEwFolder: (folderPath: string, mode: ImportConflictMode) =>
    invoke<ImportResult>("import_ew_folder", { folderPath, mode }),
  scanOpenLpDb: (dbPath: string) =>
    invoke<EwScanReport>("scan_openlp_db", { dbPath }),
  importOpenLpDb: (dbPath: string, mode: ImportConflictMode) =>
    invoke<ImportResult>("import_openlp_db", { dbPath, mode }),
  importSongFiles: (paths: string[], mode: ImportConflictMode) =>
    invoke<ImportResult>("import_song_files", { paths, mode }),
  importTxtFiles: (paths: string[], mode: ImportConflictMode) =>
    invoke<ImportResult>("import_txt_files", { paths, mode }),
  getStorageStats: () => invoke<StorageStats>("get_storage_stats"),
  backupDatabase: (destPath: string) => invoke<void>("backup_database", { destPath }),
  exportFullBackup: (destPath: string) =>
    invoke<{ dbBytes: number; mediaFiles: number; mediaBytes: number; totalBytes: number }>("export_full_backup", { destPath }),
  restoreDatabase: (srcPath: string) =>
    invoke<{ backupPath: string; snapshot: ProjectionSnapshot }>("restore_database", { srcPath }),
  autoBackupBeforeUpdate: () => invoke<string>("auto_backup_before_update"),
  clearSampleSongs: () => invoke<ProjectionSnapshot>("clear_sample_songs"),
  clearAllSongs: () => invoke<ProjectionSnapshot>("clear_all_songs"),
  setCopyMediaOnImport: (enabled: boolean) =>
    invoke<ProjectionSnapshot>("set_copy_media_on_import", { enabled }),
  consolidateExternalMedia: () =>
    invoke<{ copied: number; snapshot: ProjectionSnapshot }>("consolidate_external_media"),
  searchSongs: (query: string) => invoke<string[]>("search_songs", { query }),
  getBibleStatus: () => invoke<BibleStatus>("get_bible_status"),
  listBibleBooks: (version: string | null) =>
    invoke<BibleBookInfo[]>("list_bible_books", { version }),
  searchBible: (
    query: string,
    version: string | null,
    book: string | null = null,
    chapter: number | null = null,
    verseStart: number | null = null,
    verseEnd: number | null = null,
  ) => invoke<BibleVerse[]>("search_bible", { query, version, book, chapter, verseStart, verseEnd }),
  importBibleFile: (path: string, version: string) =>
    invoke<BibleStatus>("import_bible_file", { path, version }),
  projectBibleVerses: (
    verses: BibleVerse[],
    action: "preview" | "live" | "schedule",
    index: number | null = null,
  ) => invoke<ProjectionSnapshot>("project_bible_verses", { verses, action, index }),
  toggleScreen: (screenId: string, enabled: boolean) =>
    invoke<ProjectionSnapshot>("toggle_screen", { screenId, enabled }),
  upsertScreen: (screen: OutputScreen) => invoke<ProjectionSnapshot>("upsert_screen", { screen }),
  calibrateScreen: (screenId: string, keystone: KeystoneCorners | null, keystoneGrid: boolean, persist: boolean) =>
    invoke<ProjectionSnapshot>("calibrate_screen", { screenId, keystone, keystoneGrid, persist }),
  deleteScreen: (screenId: string) =>
    invoke<ProjectionSnapshot>("delete_screen", { screenId }),
  setWebPort: (port: number) =>
    invoke<ProjectionSnapshot>("set_web_port", { port }),
  refreshWebStatus: () => invoke<ProjectionSnapshot>("refresh_web_status"),
  resetScreens: () => invoke<ProjectionSnapshot>("reset_screens"),
  updateRemoteConfig: (config: RemoteConfig) => invoke<ProjectionSnapshot>("update_remote_config", { config }),
  kickRemoteSession: (sessionId: string) => invoke<ProjectionSnapshot>("kick_remote_session", { sessionId }),
  getNdiStatus: () => invoke<NdiStatus>("get_ndi_status"),
  listNdiSources: () => invoke<NdiSourceInfo[]>("list_ndi_sources"),
  listCaptureTargets: () => invoke<CaptureTarget[]>("list_capture_targets"),
  getCapturePermission: () => invoke<CapturePermissionStatus>("get_capture_permission"),
  requestCapturePermission: () => invoke<boolean>("request_capture_permission"),
  openCaptureSettings: () => invoke<void>("open_capture_settings"),
  ensureLiveServer: () => invoke<WebServerStatus>("ensure_live_server"),
  ensurePhoneCamServer: () => invoke<PhoneCamStatus>("ensure_phone_cam_server"),
  getPhoneCamStatus: () => invoke<PhoneCamStatus>("get_phone_cam_status"),
  pushNdiFrame: (screenId: string, width: number, height: number, rgba: Uint8Array) =>
    invoke<void>("push_ndi_frame", rgba, { headers: { "x-screen-id": screenId, "x-width": String(width), "x-height": String(height) } }),
  setLiveSafetyPrefs: (opts: { blackoutMutesAudio?: boolean; audioFadeMs?: number; overrideFadeMs?: number; clearTextFadeMs?: number }) =>
    invoke<ProjectionSnapshot>("set_live_safety_prefs", opts),
  manageAudioQueue: (
    action: "add" | "remove" | "clear" | "next" | "prev" | "playIndex" | "toggleRepeatAll",
    opts?: { mediaId?: string; index?: number },
  ) =>
    invoke<LiveProjectionUpdate>("manage_audio_queue", {
      action,
      mediaId: opts?.mediaId ?? null,
      index: opts?.index ?? null,
    }),
  setItemAudio: (itemId: string, audioMediaId: string | null) =>
    invoke<ProjectionSnapshot>("set_item_audio", { itemId, audioMediaId }),
  addAudioFilesToDeck: (paths: string[], autoPlay = true) =>
    invoke<ProjectionSnapshot>("add_audio_files_to_deck", { paths, autoPlay }),
  readPdfBytes: (path: string) => invoke<ArrayBuffer>("read_pdf_bytes", { path }),
  beginEphemeralDeck: () => invoke<string>("begin_ephemeral_deck"),
  saveEphemeralSlide: (deckId: string, slideIndex: number, jpegBytes: number[]) =>
    invoke<string>("save_ephemeral_slide", { deckId, slideIndex, jpegBytes }),
  commitEphemeralDeck: (
    deckId: string,
    title: string,
    slideMediaIds: string[],
    index: number | null = null,
  ) => invoke<ProjectionSnapshot>("commit_ephemeral_deck", { deckId, title, slideMediaIds, index }),
  cancelEphemeralDeck: (deckId: string) => invoke<void>("cancel_ephemeral_deck", { deckId }),
  addEphemeralMediaToSchedule: (
    paths: string[],
    kind: "video" | "image",
    index: number | null = null,
  ) => invoke<ProjectionSnapshot>("add_ephemeral_media_to_schedule", { paths, kind, index }),
  clearEphemeralCache: () => invoke<ProjectionSnapshot>("clear_ephemeral_cache"),
};

export type ConnectionState = "connecting" | "live" | "reconnecting";
export function onProjectionUpdated(
  handler: (snapshot: ProjectionSnapshot) => void,
  getCurrent?: () => ProjectionSnapshot | null,
  onConnectionState?: (state: ConnectionState) => void,
): Promise<UnlistenFn> {
  const applyLive = (patch: LiveProjectionUpdate) => { const cur = getCurrent?.(); if (cur) handler(mergeLiveUpdate(cur, patch)); };
  if (!isTauriRuntime) {
    onConnectionState?.("connecting");
    const es = new EventSource("/api/events");
    const onOpen = () => onConnectionState?.("live");
    const onError = () => onConnectionState?.("reconnecting");
    const onSnap = (ev: MessageEvent) => { onConnectionState?.("live"); try { handler(JSON.parse(String(ev.data)) as ProjectionSnapshot); } catch {} };
    const onLive = (ev: MessageEvent) => { onConnectionState?.("live"); try { applyLive(JSON.parse(String(ev.data)) as LiveProjectionUpdate); } catch {} };
    es.addEventListener("open", onOpen); es.addEventListener("error", onError);
    es.addEventListener("projection", onSnap); es.addEventListener("live", onLive);
    return Promise.resolve(() => { es.removeEventListener("open", onOpen); es.removeEventListener("error", onError); es.removeEventListener("projection", onSnap); es.removeEventListener("live", onLive); es.close(); });
  }
  onConnectionState?.("live");
  return Promise.all([
    listen<ProjectionSnapshot>("projection:updated", (e) => { setMediaServerPort(e.payload.mediaPort); handler(e.payload); }),
    listen<LiveProjectionUpdate>("projection:live-updated", (e) => applyLive(e.payload)),
  ]).then(([u1, u2]) => () => { u1(); u2(); });
}

export function onMenuAction(handler: (actionId: string) => void): Promise<UnlistenFn> { return listen<string>("app:menu-action", (e) => handler(e.payload)); }
export function onThumbnailReady(handler: (mediaId: string) => void): Promise<UnlistenFn> { return listen<string>("media:thumbnail-ready", (e) => handler(e.payload)); }
