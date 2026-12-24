import { setMediaServerPort } from "./mediaUrls";
import type {
  LiveProjectionUpdate,
  MediaAsset,
  ProjectionSnapshot,
  StatePayload,
} from "./types";

export function isFullSnapshot(payload: StatePayload): payload is ProjectionSnapshot {
  return "library" in payload;
}

function mergeReferencedMedia(
  existing: MediaAsset[],
  referenced: MediaAsset[],
): MediaAsset[] {
  if (referenced.length === 0) return existing;
  let changed = false;
  const byId = new Map<string, MediaAsset>();
  for (const m of existing) byId.set(m.id, m);
  for (const r of referenced) {
    const cur = byId.get(r.id);
    if (!cur || cur.path !== r.path || cur.mime !== r.mime || cur.hasThumbnail !== r.hasThumbnail || cur.fileExists !== r.fileExists) {
      byId.set(r.id, r);
      changed = true;
    }
  }
  return changed ? Array.from(byId.values()) : existing;
}

export function mergeLiveUpdate(
  prev: ProjectionSnapshot,
  patch: LiveProjectionUpdate,
): ProjectionSnapshot {
  const templates =
    patch.activeTemplate && prev.templates.some((t) => t.id === patch.activeTemplate?.id)
      ? prev.templates.map((t) => (t.id === patch.activeTemplate?.id ? patch.activeTemplate : t))
      : prev.templates;
  return {
    ...prev,
    templates,
    activeTemplateId: patch.activeTemplateId,
    previewItemId: patch.previewItemId,
    previewSlideIndex: patch.previewSlideIndex,
    live: patch.live,
    globalBgMediaId: patch.globalBgMediaId,
    logoMediaId: patch.logoMediaId,
    theme: patch.theme,
    videoTransport: patch.videoTransport,
    audioDeck: patch.audioDeck,
    overrideMode: patch.overrideMode,
    textCleared: patch.textCleared ?? prev.textCleared,
    outputOpen: patch.outputOpen,
    stageOpen: patch.stageOpen,
    outputPlacement: patch.outputPlacement,
    selectedDisplayName: patch.selectedDisplayName,
    selectedStageDisplayName: patch.selectedStageDisplayName,
    stagePlacement: patch.stagePlacement,
    stageControl: patch.stageControl,
    screens: patch.screens,
    webServer: patch.webServer,
    copyMediaOnImport: patch.copyMediaOnImport,
    autoOpenOutputOnLive: patch.autoOpenOutputOnLive,
    blackoutMutesAudio: patch.blackoutMutesAudio,
    audioFadeMs: patch.audioFadeMs,
    overrideFadeMs: patch.overrideFadeMs ?? prev.overrideFadeMs,
    clearTextFadeMs: patch.clearTextFadeMs ?? prev.clearTextFadeMs,
    remoteConfig: prev.remoteConfig ? { ...prev.remoteConfig, liveLocked: patch.remoteLocked ?? prev.remoteConfig.liveLocked } : prev.remoteConfig,
    media: mergeReferencedMedia(prev.media, patch.referencedMedia),
    transitions: patch.transitions ?? prev.transitions,
    audioPlaylists: patch.audioPlaylists ?? prev.audioPlaylists,
    audioMeta: patch.audioMeta ?? prev.audioMeta,
    props: patch.props ?? prev.props,
    activeProps: patch.activeProps ?? prev.activeProps,
    htmlNav: patch.htmlNav ?? prev.htmlNav,
  };
}

export function applyStatePayload(
  prev: ProjectionSnapshot | null,
  payload: StatePayload,
): ProjectionSnapshot | null {
  if (isFullSnapshot(payload)) {
    setMediaServerPort(payload.mediaPort);
    return payload;
  }
  if (!prev) return null;
  return mergeLiveUpdate(prev, payload);
}
