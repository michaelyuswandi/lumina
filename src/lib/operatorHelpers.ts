import type { DropPosition, LuminaDragPayload } from "./drag";
import { api, pickExportBundlePath, pickMediaFiles, pickOpenSchedulePath, pickSaveSchedulePath } from "./ipc";
import type { OverrideMode, PresentationItem, ProjectionSnapshot, StatePayload } from "./types";

export const acceptsScheduleDrop = (p: LuminaDragPayload) =>
  !(p.kind === "media" && p.category === "audio") && p.kind !== "bgPreset" && p.kind !== "template";

export function scheduleRowBgLabel(p: LuminaDragPayload, item: PresentationItem): string | null {
  if (item.kind === "video" || item.kind === "presentation" || item.kind === "live") return null;
  if (p.kind === "media") return p.category === "audio" ? "Drop to link Audio ♪" : "Drop to set Song BG";
  if (p.kind === "bgPreset") return "Drop to set Shader BG";
  if (p.kind === "template") return "Drop to apply Template";
  return null;
}

export type ScheduleRowDropTarget =
  | { mode: "insert"; index: number }
  | { mode: "itemBg"; label: string }
  | null;

export function resolveScheduleRowDrop(
  p: LuminaDragPayload,
  item: PresentationItem,
  idx: number,
  pos: DropPosition,
  zone?: HTMLElement,
): ScheduleRowDropTarget {
  const canInsert = acceptsScheduleDrop(p);
  const bgLabel = scheduleRowBgLabel(p, item);
  if (canInsert && zone) {
    const rect = zone.getBoundingClientRect();
    const edge = p.kind === "media" ? Math.min(11, Math.max(8, Math.floor(rect.height * 0.32))) : rect.height;
    if (p.kind === "media" && bgLabel) {
      if (pos.clientY - rect.top <= edge) return { mode: "insert", index: idx };
      if (rect.bottom - pos.clientY <= edge) return { mode: "insert", index: idx + 1 };
    }
  }
  if (bgLabel) return { mode: "itemBg", label: bgLabel };
  return canInsert ? { mode: "insert", index: idx } : null;
}

export async function runImportAllMedia(
  runAction: (p: Promise<StatePayload>, notice?: string) => Promise<void>,
) {
  const paths = await pickMediaFiles("all");
  if (paths.length > 0) await runAction(api.importMediaFiles(paths, null), `Imported ${paths.length} media file(s)`);
}

export async function runSaveSchedule(setNotice: (m: string) => void) {
  const path = await pickSaveSchedulePath();
  if (path) {
    await api.saveScheduleFile(path);
    setNotice("Schedule JSON saved");
  }
}

export async function runExportBundle(setNotice: (m: string) => void) {
  const path = await pickExportBundlePath();
  if (!path) return;
  setNotice("Packaging portable service bundle...");
  const rep = await api.exportServiceBundle(path);
  const mb = (rep.totalBytes / (1024 * 1024)).toFixed(1);
  setNotice(`Bundle exported: ${rep.itemsCount} item(s), ${rep.mediaCount} media (${mb} MB)`);
}

export async function runOpenSchedule(
  setSnapshot: (s: ProjectionSnapshot) => void,
  setNotice: (m: string) => void,
  runAction: (p: Promise<StatePayload>, notice?: string) => Promise<void>,
) {
  const path = await pickOpenSchedulePath();
  if (!path) return;
  if (path.toLowerCase().endsWith(".lumina")) {
    const rep = await api.importServiceBundle(path);
    setSnapshot(rep.snapshot);
    setNotice(`Bundle imported: ${rep.itemsImported} song(s), ${rep.mediaImported} media`);
  } else {
    await runAction(api.loadScheduleFile(path), "Schedule loaded");
  }
}

export function dispatchScheduleDrop(
  payload: LuminaDragPayload,
  idx: number | null,
  scheduleLen: number,
  runAction: (p: Promise<StatePayload>, notice?: string) => Promise<void>,
) {
  if (payload.kind === "item") void runAction(api.addToSchedule(payload.itemId, idx));
  else if (payload.kind === "bible") void runAction(api.projectBibleVerses(payload.verses, "schedule", idx));
  else if (payload.kind === "media") void runAction(api.projectMediaClip(payload.mediaId, "schedule", idx));
  else if (payload.kind === "schedule") {
    const target = idx ?? Math.max(0, scheduleLen - 1);
    void runAction(api.reorderSchedule(payload.entryId, target));
  }
}

export function dispatchOverrideOrToggleLive(
  mode: OverrideMode,
  snapshot: Pick<ProjectionSnapshot, "outputOpen" | "overrideMode"> | null,
  runAction: (p: Promise<StatePayload>, notice?: string) => void | Promise<void>,
): void {
  if (mode === "live" && snapshot?.overrideMode === "live") {
    void runAction(api.toggleOutputWindow(!snapshot.outputOpen, null));
    return;
  }
  void runAction(api.setOverrideMode(mode));
}
