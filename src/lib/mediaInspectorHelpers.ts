import type {
  AudioChannelMode,
  AudioCueMarker,
  AudioTrackMeta,
  DisplayInfo,
  MediaAlignX,
  MediaAlignY,
  MediaScaleMode,
  OutputScreen,
} from "./types";

export type DragMode = "auto" | "in" | "out" | "fadeIn" | "fadeOut" | "scrub";
export type InspectorTab = "framing" | "trim" | "bookmarks" | "audiomix";

export interface InspectorDraft {
  activeTab: InspectorTab;
  cropEditMode: boolean;
  trimIn: number;
  trimOut: number;
  fadeInMs: number;
  fadeOutMs: number;
  playbackRate: number;
  scaleMode: MediaScaleMode;
  rotateDeg: number;
  flipH: boolean;
  flipV: boolean;
  alignX: MediaAlignX;
  alignY: MediaAlignY;
  cropTop: number;
  cropRight: number;
  cropBottom: number;
  cropLeft: number;
  overlayColor: string;
  overlayOpacity: number;
  markers: AudioCueMarker[];
  channelMode: AudioChannelMode;
  gainL: number;
  gainR: number;
}

export function initInspectorDraft(meta: AudioTrackMeta, mediaKind: "video" | "image" | "audio"): InspectorDraft {
  return {
    activeTab: mediaKind === "audio" ? "trim" : "framing",
    cropEditMode: false,
    trimIn: Math.max(0, meta.trimStartSec ?? 0),
    trimOut: meta.trimEndSec && meta.trimEndSec > 0 ? meta.trimEndSec : (meta.durationSec ?? 0),
    fadeInMs: meta.fadeInMs ?? 0,
    fadeOutMs: meta.fadeOutMs ?? 0,
    playbackRate: meta.playbackRate ?? 1,
    scaleMode: meta.scaleMode ?? "cover",
    rotateDeg: meta.rotateDeg ?? 0,
    flipH: Boolean(meta.flipH),
    flipV: Boolean(meta.flipV),
    alignX: meta.alignX ?? "center",
    alignY: meta.alignY ?? "center",
    cropTop: meta.cropTop ?? 0,
    cropRight: meta.cropRight ?? 0,
    cropBottom: meta.cropBottom ?? 0,
    cropLeft: meta.cropLeft ?? 0,
    overlayColor: meta.overlayColor ?? "#000000",
    overlayOpacity: meta.overlayOpacity ?? 0,
    markers: [...(meta.cueMarkers ?? [])],
    channelMode: meta.channelMode ?? "stereo",
    gainL: meta.gainL ?? 1,
    gainR: meta.gainR ?? 1,
  };
}

export function resetInspectorDraftFramingAndTrim(d: InspectorDraft, duration: number): void {
  d.trimIn = 0;
  d.trimOut = duration > 0 ? Number(duration.toFixed(1)) : 0;
  d.fadeInMs = 0;
  d.fadeOutMs = 0;
  d.playbackRate = 1;
  d.scaleMode = "cover";
  d.rotateDeg = 0;
  d.flipH = false;
  d.flipV = false;
  d.alignX = "center";
  d.alignY = "center";
  d.cropTop = 0;
  d.cropRight = 0;
  d.cropBottom = 0;
  d.cropLeft = 0;
  d.overlayOpacity = 0;
}

export function duplicateMarkerInList(markers: AudioCueMarker[], id: string): AudioCueMarker[] {
  const src = markers.find((m) => m.id === id);
  if (!src) return markers;
  return [
    ...markers,
    { ...src, id: `cue-${Date.now()}`, label: `${src.label} (copy)`, timeSec: Number((src.timeSec + 0.5).toFixed(1)) },
  ];
}

export function resolvePreviewAspect(
  previewScreenId: string,
  screens: OutputScreen[],
  displays: DisplayInfo[],
): string {
  if (previewScreenId === "9:16") return "9 / 16";
  if (previewScreenId === "4:3") return "4 / 3";
  const scr = screens.find((s) => s.id === previewScreenId);
  if (scr?.displayId) {
    const disp = displays.find((d) => d.id === scr.displayId);
    if (disp && disp.width > 0 && disp.height > 0) return `${disp.width} / ${disp.height}`;
  }
  return "16 / 9";
}

export function buildMediaMetaPayload(s: InspectorDraft, duration: number, meta: AudioTrackMeta): AudioTrackMeta {
  const cleanIn = Math.max(0, Number(s.trimIn) || 0);
  const rawOut = Number(s.trimOut) || 0;
  const cleanOut = rawOut > cleanIn + 0.2 && (duration <= 0 || rawOut < duration - 0.05) ? Number(rawOut.toFixed(2)) : null;
  return {
    durationSec: duration > 0 ? Number(duration.toFixed(2)) : (meta.durationSec ?? null),
    trimStartSec: cleanIn > 0.05 ? Number(cleanIn.toFixed(2)) : null,
    trimEndSec: cleanOut,
    fadeInMs: s.fadeInMs > 0 ? Math.min(10000, Math.round(s.fadeInMs)) : null,
    fadeOutMs: s.fadeOutMs > 0 ? Math.min(10000, Math.round(s.fadeOutMs)) : null,
    playbackRate: Math.abs(s.playbackRate - 1) > 0.02 ? Number(s.playbackRate.toFixed(2)) : null,
    scaleMode: s.scaleMode !== "cover" ? s.scaleMode : null,
    rotateDeg: Math.abs(s.rotateDeg) > 0.5 ? s.rotateDeg : null,
    flipH: s.flipH || null,
    flipV: s.flipV || null,
    alignX: s.alignX !== "center" ? s.alignX : null,
    alignY: s.alignY !== "center" ? s.alignY : null,
    cropTop: s.cropTop > 0 ? s.cropTop : null,
    cropRight: s.cropRight > 0 ? s.cropRight : null,
    cropBottom: s.cropBottom > 0 ? s.cropBottom : null,
    cropLeft: s.cropLeft > 0 ? s.cropLeft : null,
    overlayColor: s.overlayOpacity > 0 ? s.overlayColor : null,
    overlayOpacity: s.overlayOpacity > 0 ? Number(s.overlayOpacity.toFixed(2)) : null,
    cueMarkers: s.markers,
    channelMode: s.channelMode,
    gainL: Math.abs(s.gainL - 1) > 0.02 ? s.gainL : null,
    gainR: Math.abs(s.gainR - 1) > 0.02 ? s.gainR : null,
  };
}

export function detectWaveformTarget(
  e: PointerEvent,
  canvas: HTMLCanvasElement | null,
  dragMode: DragMode,
  duration: number,
  trimIn: number,
  trimOut: number,
  fadeInMs: number,
  fadeOutMs: number,
  markers: AudioCueMarker[],
  onSeek: (sec: number) => void,
): Exclude<DragMode, "auto"> {
  if (e.shiftKey) return "out";
  if (dragMode !== "auto") return dragMode;
  if (!canvas || duration <= 0) return "scrub";
  const rect = canvas.getBoundingClientRect();
  const px = e.clientX - rect.left;
  const py = e.clientY - rect.top;
  const w = rect.width;
  const inX = (trimIn / duration) * w;
  const effOut = trimOut > trimIn ? trimOut : duration;
  const outX = (effOut / duration) * w;
  const fiX = inX + (((fadeInMs / 1000) / duration) * w);
  const foX = outX - (((fadeOutMs / 1000) / duration) * w);

  if (py <= 16) {
    for (const mk of markers) {
      const mx = (mk.timeSec / duration) * w;
      if (Math.abs(px - mx) <= 9) {
        onSeek(mk.timeSec);
        return "scrub";
      }
    }
    if (Math.abs(px - fiX) <= 10) return "fadeIn";
    if (Math.abs(px - foX) <= 10) return "fadeOut";
  }
  if (Math.abs(px - inX) <= 10) return "in";
  if (Math.abs(px - outX) <= 10) return "out";
  return "scrub";
}
