import type { AudioDeckState, AudioPlaylist, AudioTrackMeta } from "./audioTypes";
import type { LuxoraConfig, LuxoraCue } from "./luxoraTypes";
import type { ScreenContentMode, ScreenLayout, SliceRegion } from "./layoutTypes";
import type { SlideElement, SlideVideoSettings, TransitionConfig, TransitionSpec } from "./presentationTypes";
import type { RemoteConfig, RemoteSessionInfo, WebServerStatus } from "./remoteTypes";
import type { HtmlNavState } from "./htmlBridge";

export * from "./audioTypes";
export type { HtmlDeckMeta, HtmlNavState } from "./htmlBridge";
export * from "./luxoraTypes";
export type { ScreenContentMode, ScreenLayout, SliceRegion, StageWidget, WidgetKind } from "./layoutTypes";
export * from "./presentationTypes";
export * from "./propTypes";
export type { RemoteConfig, RemoteRole, RemoteSessionInfo, WebServerStatus } from "./remoteTypes";
export type OverrideMode = "live" | "clearText" | "logo" | "blackout";
export type OutputPlacement = "auto" | "windowed" | "fullscreen";
export type ScreenRole = "main" | "singer" | "backstage" | "obs";
export type ScreenTransport = "display" | "web" | "ndi";
export type ObsBgMode = "transparent" | "chromaGreen" | "chromaBlue" | "solidBlack";
export type TextAlignMode = "center" | "lower" | "top";
export type HorizontalAlign = "left" | "center" | "right";
export type BgFitMode = "cover" | "contain";
export type MediaKind = "bgVideo" | "bgImage" | "clipVideo" | "audio" | "logo" | "liveInput";
export type TextRenderMode = "flat" | "kinetic" | "stage3d";
export type SlideTransitionType =
  | "fade" | "blurRise" | "cinemaTracking" | "staggerLines" | "zoomDepth" | "slideUp" | "sweepWipe" | "cut"
  | "letterCascade" | "kineticSplit" | "chorusEcho" | "accentFrame";
export type TextFinishStyle = "solid" | "glow" | "depth3d" | "reflectiveGlass" | "gradient";
export type BlendModeType = "normal" | "screen" | "soft-light";

export interface MediaAsset {
  id: string;
  name: string;
  kind: MediaKind;
  path: string;
  mime: string;
  isFavorite: boolean;
  collections: string[];
  managedCopy: boolean;
  contentHash?: string | null;
  fileExists: boolean;
  hasThumbnail: boolean;
}

export interface SlideTheme {
  fontSizePx: number;
  scrimOpacity: number;
  shadowStrength: number;
  textAlign: TextAlignMode;
  fontFamily: string;
  transitionMs: number;
  safeMarginPct: number;
  bgFit: BgFitMode;
  bgBlurPx: number;
  bgPlaybackRate: number;
}

export interface PresentationTemplate {
  id: string;
  name: string;
  fontFamily: string;
  fontSizePx: number;
  fontWeight: number;
  textColor: string;
  uppercase: boolean;
  lineHeight: number;
  horizontalAlign: HorizontalAlign;
  textAlign: TextAlignMode;
  outlinePx: number;
  outlineColor: string;
  shadowStrength: number;
  scrimOpacity: number;
  safeMarginPct: number;
  lowerThirdBg: boolean;
  backgroundMediaId: string | null;
  backgroundPreset: string;
  renderMode?: TextRenderMode;
  transitionType?: SlideTransitionType;
  textFinish?: TextFinishStyle;
  glowStrength?: number;
  depth3dPx?: number;
  perspectiveTilt?: number;
  particleAmount?: number;
  videoReactive?: boolean;
  blendMode?: BlendModeType;
  transitionMs?: number;
  lineStaggerMs?: number;
}

export interface SongStyleOverride {
  fontFamily?: string | null;
  fontSizePx?: number | null;
  fontWeight?: number | null;
  textColor?: string | null;
  uppercase?: boolean | null;
  lineHeight?: number | null;
  horizontalAlign?: HorizontalAlign | null;
  textAlign?: TextAlignMode | null;
  outlinePx?: number | null;
  outlineColor?: string | null;
  shadowStrength?: number | null;
  scrimOpacity?: number | null;
  lowerThirdBg?: boolean | null;
  renderMode?: TextRenderMode | null;
  transitionType?: SlideTransitionType | null;
  textFinish?: TextFinishStyle | null;
}

export interface Slide {
  id: string;
  label: string;
  lines: string;
  backgroundMediaId: string | null;
  backgroundPreset?: string | null;
  backgroundColor?: string | null;
  scrimOpacity?: number | null;
  styleOverride: SongStyleOverride | null;
  sendToStream?: boolean | null;
  elements?: SlideElement[];
  transitionIn?: TransitionSpec | null;
  transitionOut?: TransitionSpec | null;
  videoSettings?: SlideVideoSettings | null;
  notes?: string;
  durationSec?: number | null;
  disabled?: boolean;
  groupLabel?: string | null;
  groupColor?: string | null;
}

export interface PresentationItem {
  id: string;
  title: string;
  kind: string;
  author: string;
  backgroundPreset: string;
  backgroundMediaId: string | null;
  clipMediaId: string | null;
  audioMediaId?: string | null;
  templateId: string | null;
  styleOverride: SongStyleOverride | null;
  isFavorite: boolean;
  collections: string[];
  slides: Slide[];
  sendToStream?: boolean;
  loopEnabled?: boolean;
  loopIntervalSec?: number;
  transition?: TransitionSpec | null;
}

export interface ScheduleEntry {
  entryId: string;
  itemId: string;
  inlineItem?: PresentationItem | null;
  sectionHeader?: string | null;
  sectionColor?: string | null;
  onLivePropActions?: import("./propTypes").SchedulePropCue[];
}

export interface LiveTarget {
  item: PresentationItem | null;
  slideIndex: number;
  revealStep?: number;
}

export interface VideoTransport {
  playing: boolean;
  looping: boolean;
  muted: boolean;
  volume: number;
  playbackRate: number;
  seekNonce: number;
  seekSeconds: number;
}

export type ImportConflictMode = "skipExisting" | "overwriteExisting";

export interface EwScanReport {
  folderPath: string;
  totalFound: number;
  newCount: number;
  existingCount: number;
  sampleTitles: string[];
}

export interface ImportResult {
  added: number;
  updated: number;
  skipped: number;
  snapshot: ProjectionSnapshot;
}

export interface StorageStats {
  dbPath: string;
  dbSizeBytes: number;
  mediaDir: string;
  mediaSizeBytes: number;
  externalMediaCount: number;
  songCount: number;
  videoClipCount: number;
  mediaCount: number;
  sampleCount: number;
  ephemeralSizeBytes: number;
  ephemeralCount: number;
}

export interface StageControlState {
  alertText: string;
  alertActive: boolean;
  timerRunning: boolean;
  timerDurationSec: number;
  timerTargetEpochMs: number | null;
  timerRemainingSec: number;
}

export interface OutputScreen {
  id: string;
  name: string;
  role: ScreenRole;
  transport: ScreenTransport;
  enabled: boolean;
  displayId: string | null;
  placement: OutputPlacement;
  followOverrides: boolean;
  obsBgMode: ObsBgMode;
  obsLowerThird: boolean;
  obsShowMedia: boolean;
  fontScalePct: number;
  layout?: ScreenLayout | null;
  ndiStreamName?: string | null;
  ndiFps?: number;
  canvasWidth?: number | null;
  canvasHeight?: number | null;
  sliceRegion?: SliceRegion | null;
  packMode?: "none" | "strip3" | "quad4" | null;
  contentMode?: ScreenContentMode | null;
}

export interface NdiSourceInfo { name: string; url: string; }
export interface NdiStatus { available: boolean; runtimePath: string | null; ffmpegAvailable: boolean; activeSenders: number; error: string | null; }
export interface ProjectionSnapshot {
  library: PresentationItem[];
  media: MediaAsset[];
  templates: PresentationTemplate[];
  collections: string[];
  mediaCollections: string[];
  activeTemplateId: string;
  schedule: ScheduleEntry[];
  previewItemId: string | null;
  previewSlideIndex: number;
  live: LiveTarget;
  globalBgMediaId: string | null;
  globalBgPreset?: string | null;
  logoMediaId: string | null;
  theme: SlideTheme;
  videoTransport: VideoTransport;
  audioDeck: AudioDeckState;
  overrideMode: OverrideMode;
  outputOpen: boolean;
  stageOpen: boolean;
  outputPlacement: OutputPlacement;
  selectedDisplayName: string | null;
  selectedStageDisplayName: string | null;
  stagePlacement: OutputPlacement;
  stageControl: StageControlState;
  screens: OutputScreen[];
  webServer: WebServerStatus;
  copyMediaOnImport: boolean;
  autoOpenOutputOnLive: boolean;
  blackoutMutesAudio: boolean;
  audioFadeMs: number;
  dbError?: string | null;
  remoteConfig?: RemoteConfig;
  remoteSessions?: RemoteSessionInfo[];
  actionMacros?: ActionMacro[];
  transitions?: TransitionConfig;
  audioPlaylists?: AudioPlaylist[];
  audioMeta?: Record<string, AudioTrackMeta>;
  props?: import("./propTypes").PropItem[]; activeProps?: import("./propTypes").ActivePropState[];
  luxoraConfig?: LuxoraConfig; luxoraCues?: Record<string, LuxoraCue>;
  customBackgrounds?: CustomBackground[];
  htmlNav?: HtmlNavState;
}

export interface CustomBackground {
  id: string;
  name: string;
  category: string;
  preset: string;
  favorite?: boolean;
  textColor?: string | null;
  scrimOpacity?: number | null;
}

export type MacroStep =
  | { kind: "setOverride"; mode: OverrideMode }
  | { kind: "audio"; action: string; mediaId?: string | null }
  | { kind: "setTemplate"; templateId: string }
  | { kind: "stageTimer"; action: string; durationSec?: number | null }
  | { kind: "stageAlert"; active: boolean; text?: string | null }
  | { kind: "previewSection"; sectionTitle: string; autoLive: boolean }
  | { kind: "setProp"; propId: string; active: boolean }
  | { kind: "clearAllProps"; groupFilter?: string | null }
  | { kind: "luxoraCue"; cue: LuxoraCue }
  | { kind: "video"; action: string }
  | { kind: "goLiveItem"; itemId: string };

export interface ActionMacro { id: string; name: string; color: string; icon: string; steps: MacroStep[]; }

export type LiveProjectionUpdate = Omit<ProjectionSnapshot, "library" | "media" | "templates" | "collections" | "mediaCollections" | "schedule" | "dbError" | "remoteConfig" | "remoteSessions"> & { remoteLocked?: boolean; referencedMedia: MediaAsset[]; };

export type StatePayload = ProjectionSnapshot | LiveProjectionUpdate;

export interface BibleVerse { version: string; book: string; bookOrder: number; chapter: number; verse: number; text: string; }
export interface BibleStatus { totalVerses: number; versions: string[]; }
export interface BibleBookInfo { book: string; bookOrder: number; chapters: number; }
export interface DisplayInfo { id: string; name: string; width: number; height: number; x: number; y: number; scaleFactor: number; isPrimary: boolean; }
export interface BundleExportReport { itemsCount: number; mediaCount: number; ephemeralCount: number; missingMediaCount: number; totalBytes: number; }
export interface BundleImportReport { itemsImported: number; mediaImported: number; ephemeralImported: number; snapshot: ProjectionSnapshot; }
