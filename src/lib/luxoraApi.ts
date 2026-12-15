import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { audioApi } from "./audioApi";
import type { AudioTrackMeta } from "./audioTypes";
import type {
  LuxoraConfig,
  LuxoraCue,
  LuxoraDiscoveredHost,
  LuxoraSceneSummary,
  LuxoraStatus,
} from "./luxoraTypes";
import type { PresentationItem, ProjectionSnapshot, StatePayload } from "./types";

const isTauriRuntime =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

let cachedStatus: LuxoraStatus | null = null;
const statusListeners = new Set<(status: LuxoraStatus) => void>();
let eventStarted = false;

function ensureStatusStream() {
  if (eventStarted || !isTauriRuntime) return;
  eventStarted = true;
  void luxoraApi.getStatus().then(pushStatus).catch(() => {});
  void listen<LuxoraStatus>("luxora:status", (e) => pushStatus(e.payload));
}

function pushStatus(st: LuxoraStatus) {
  cachedStatus = st;
  for (const cb of statusListeners) cb(st);
}

export function subscribeLuxoraStatus(cb: (status: LuxoraStatus) => void): () => void {
  ensureStatusStream();
  if (cachedStatus) cb(cachedStatus);
  statusListeners.add(cb);
  return () => statusListeners.delete(cb);
}

const tcStateByMedia = new Map<string, { at: number; playing: boolean }>();

export function emitDramaTimecode(opts: {
  mediaId: string;
  playing: boolean;
  posSec: number;
  durationSec: number;
  filename: string;
  force?: boolean;
}) {
  if (!isTauriRuntime) return;
  const now = performance.now();
  const prev = tcStateByMedia.get(opts.mediaId);
  const stateChanged = !prev || prev.playing !== opts.playing;
  if (!opts.force && !stateChanged && prev && now - prev.at < 140) return;
  tcStateByMedia.set(opts.mediaId, { at: now, playing: opts.playing });
  void invoke<void>("report_media_timecode", {
    mediaId: opts.mediaId,
    playing: opts.playing,
    posSec: opts.posSec,
    durationSec: opts.durationSec,
    filename: opts.filename,
    ensureLanSync: opts.playing && (opts.force || stateChanged),
  }).catch(() => {});
}

export function pushLiveVideoTimecode(
  el: HTMLVideoElement,
  mediaId: string | null | undefined,
  filename: string,
  isLiveMode: boolean,
  force = false,
) {
  if (!mediaId) return;
  emitDramaTimecode({
    mediaId,
    playing: !el.paused && !el.ended && isLiveMode,
    posSec: el.currentTime || 0,
    durationSec: el.duration || 0,
    filename,
    force,
  });
}

export const luxoraApi = {
  getStatus: async () => {
    const st = await invoke<LuxoraStatus>("get_luxora_status");
    pushStatus(st);
    return st;
  },
  discover: () => invoke<LuxoraDiscoveredHost[]>("discover_luxora_servers"),
  updateConfig: (config: LuxoraConfig) =>
    invoke<ProjectionSnapshot>("update_luxora_config", { config }),
  pair: (pin: string) => invoke<ProjectionSnapshot>("pair_luxora", { pin }),
  refreshCatalog: async () => {
    const st = await invoke<LuxoraStatus>("refresh_luxora_catalog");
    pushStatus(st);
    return st;
  },
  triggerCue: (cue: LuxoraCue) => invoke<void>("trigger_luxora_cue", { cue }),
  setCue: (key: string, cue: LuxoraCue | null) =>
    invoke<ProjectionSnapshot>("set_luxora_cue", { key, cue }),
  onStatus: (cb: (status: LuxoraStatus) => void): Promise<UnlistenFn> => {
    if (!isTauriRuntime) return Promise.resolve(() => {});
    return listen<LuxoraStatus>("luxora:status", (e) => {
      pushStatus(e.payload);
      cb(e.payload);
    });
  },
};

export function formatLuxoraCueLabel(
  cue: LuxoraCue | null | undefined,
  scenes: LuxoraSceneSummary[] = [],
): string {
  if (!cue) return "None";
  if (cue.action === "releaseToStandby") return "Standby";
  if (cue.action === "setDramaAtmosphere") return `Atmos: ${cue.atmosphere ?? "normal"}`;
  if (cue.action === "controlChaser") return cue.chaserId ? "Chaser ON" : "Chaser OFF";
  if (cue.action === "setWaveFx") return `Wave: ${cue.waveFx ?? "none"}`;
  if (cue.action === "loadShowfile") return `Show: ${cue.showName || cue.showFilename || "Showfile"}`;
  if (cue.sceneId) {
    const found = scenes.find((s) => s.id === cue.sceneId);
    if (found) return `${found.code ? `${found.code} ` : ""}${found.name}`.trim();
  }
  return cue.sceneLabel || cue.sceneId || "Scene";
}

export function normalizeLuxoraSectionKey(raw: string): string {
  return raw.trim().toLowerCase().replace(/\s+/g, " ");
}

export function canonicalLuxoraSectionGroup(raw: string): string | null {
  const norm = normalizeLuxoraSectionKey(raw);
  if (!norm) return null;
  if (norm.includes("pre-chorus") || norm.includes("pre chorus") || norm.includes("prechorus")) return "pre-chorus";
  const first = norm.split(/[^a-z0-9]+/)[0] ?? "";
  if (first.startsWith("chorus") || first.startsWith("reff") || first.startsWith("refrain") || first === "koor") return "chorus";
  if (first.startsWith("verse") || first.startsWith("bait") || first.startsWith("stanza") || /^v\d+$/.test(first)) return "verse";
  if (first.startsWith("bridge") || first.startsWith("jembatan")) return "bridge";
  if (first.startsWith("intro") || first.startsWith("pembuka")) return "intro";
  if (first.startsWith("outro") || first.startsWith("ending") || first.startsWith("penutup")) return "outro";
  if (first.startsWith("tag") || first.startsWith("coda")) return "tag";
  if (first.startsWith("interlude") || first.startsWith("instrumental") || first.startsWith("musik")) return "instrumental";
  return null;
}

export function resolveSlideSectionKey(itemId: string, label: string, groupLabel?: string | null): { sectionKey: string; displayLabel: string } {
  const canon = canonicalLuxoraSectionGroup(label);
  if (canon) {
    const labels: Record<string, string> = {
      intro: "Intro", verse: "Verse / Bait", "pre-chorus": "Pre-Chorus",
      chorus: "Chorus / Reff", bridge: "Bridge", outro: "Outro / Ending",
      tag: "Tag", instrumental: "Instrumental",
    };
    return { sectionKey: `sec:${itemId}:${canon}`, displayLabel: labels[canon] ?? canon };
  }
  const exact = normalizeLuxoraSectionKey(label) || normalizeLuxoraSectionKey(groupLabel ?? "");
  return { sectionKey: `sec:${itemId}:${exact}`, displayLabel: label.trim() || groupLabel?.trim() || "Section" };
}

export function resolveEffectiveSlideLuxoraCue(
  cues: Record<string, LuxoraCue> | undefined,
  itemId: string,
  slide: { id: string; label: string; groupLabel?: string | null },
): { cue: LuxoraCue | null; source: "slide" | "section" | "default" | null } {
  if (!cues) return { cue: null, source: null };
  const slideCue = cues[`slide:${itemId}:${slide.id}`];
  if (slideCue) return { cue: slideCue, source: "slide" };
  const exact = normalizeLuxoraSectionKey(slide.label);
  if (exact && cues[`sec:${itemId}:${exact}`]) return { cue: cues[`sec:${itemId}:${exact}`], source: "section" };
  const canon = canonicalLuxoraSectionGroup(slide.label);
  if (canon && cues[`sec:${itemId}:${canon}`]) return { cue: cues[`sec:${itemId}:${canon}`], source: "section" };
  const grp = slide.groupLabel ? normalizeLuxoraSectionKey(slide.groupLabel) : "";
  if (grp && cues[`sec:${itemId}:${grp}`]) return { cue: cues[`sec:${itemId}:${grp}`], source: "section" };
  const itemCue = cues[`item:${itemId}`];
  if (itemCue) return { cue: itemCue, source: "default" };
  return { cue: null, source: null };
}

export function resolveVideoDramaSync(
  snapshot: ProjectionSnapshot | null | undefined,
  item: PresentationItem | null | undefined,
  meta: AudioTrackMeta | null | undefined,
): { enabled: boolean; autoArmed: boolean } {
  if (meta?.luxoraSyncOverride !== null && meta?.luxoraSyncOverride !== undefined) {
    return { enabled: Boolean(meta.luxoraSyncOverride), autoArmed: false };
  }
  if (meta?.luxoraTimelineSync) {
    return { enabled: true, autoArmed: false };
  }
  if (snapshot && item) {
    const cues = snapshot.luxoraCues ?? {};
    const hasShowfile =
      cues[`item:${item.id}`]?.action === "loadShowfile" ||
      snapshot.schedule.some(
        (e) => e.itemId === item.id && cues[`sch:${e.entryId}`]?.action === "loadShowfile",
      );
    if (hasShowfile) return { enabled: true, autoArmed: true };
  }
  return { enabled: false, autoArmed: false };
}

export function setVideoDramaSync(
  mediaId: string,
  meta: AudioTrackMeta | undefined,
  enabled: boolean,
): Promise<StatePayload> {
  return audioApi.setAudioTrackMeta(mediaId, {
    ...(meta ?? {}),
    luxoraTimelineSync: enabled,
    luxoraSyncOverride: enabled,
  });
}
