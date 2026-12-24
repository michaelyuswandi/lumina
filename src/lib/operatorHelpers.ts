import type { DropPosition, LuminaDragPayload } from "./drag";
import { api, pickExportBundlePath, pickMediaFiles, pickOpenSchedulePath, pickSaveSchedulePath } from "./ipc";
import type { OverrideMode, PresentationItem, ProjectionSnapshot, StatePayload } from "./types";

export const acceptsScheduleDrop = (p: LuminaDragPayload) =>
  !(p.kind === "media" && p.category === "audio") && p.kind !== "bgPreset" && p.kind !== "template";

export function scheduleRowBgLabel(p: LuminaDragPayload, item: PresentationItem): string | null {
  if (item.kind === "video" || item.kind === "presentation" || item.kind === "live") return null;
  if (p.kind === "media") return p.category === "audio" ? "Drop to link Audio ♪" : "Drop to set Song BG";
  if (p.kind === "bgPreset") return "Drop to set Shader BG";
  if (p.kind === "template") return "Drop to apply Style";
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

export async function runSaveSchedule(
  setNotice: (m: string) => void,
  existingPath?: string | null,
): Promise<string | null> {
  const path = existingPath?.trim() ? existingPath : await pickSaveSchedulePath();
  if (!path) return null;
  await api.saveScheduleFile(path);
  const name = path.split(/[\\/]/).pop() ?? path;
  setNotice(`Schedule saved to ${name}`);
  return path;
}

export async function runSaveScheduleAs(setNotice: (m: string) => void): Promise<string | null> {
  const path = await pickSaveSchedulePath();
  if (!path) return null;
  await api.saveScheduleFile(path);
  const name = path.split(/[\\/]/).pop() ?? path;
  setNotice(`Schedule saved as ${name}`);
  return path;
}

export async function runExportBundle(setNotice: (m: string) => void): Promise<string | null> {
  const path = await pickExportBundlePath();
  if (!path) return null;
  setNotice("Packaging portable service bundle...");
  const rep = await api.exportServiceBundle(path);
  const mb = (rep.totalBytes / (1024 * 1024)).toFixed(1);
  const msg = `Bundle exported: ${rep.itemsCount} item(s), ${rep.mediaCount} media (${mb} MB)`;
  setNotice(msg);
  return msg;
}

export async function runOpenSchedule(
  setSnapshot: (s: ProjectionSnapshot) => void,
  setNotice: (m: string) => void,
  runAction: (p: Promise<StatePayload>, notice?: string) => Promise<void>,
): Promise<string | null> {
  const path = await pickOpenSchedulePath();
  if (!path) return null;
  if (path.toLowerCase().endsWith(".lumina")) {
    const rep = await api.importServiceBundle(path);
    setSnapshot(rep.snapshot);
    setNotice(`Bundle imported: ${rep.itemsImported} song(s), ${rep.mediaImported} media`);
    return null;
  } else {
    await runAction(api.loadScheduleFile(path), "Schedule loaded");
    return path;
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

export function styleApplyNotice(
  item: Pick<PresentationItem, "kind"> | null | undefined,
  fallbackLabel: string,
): string {
  if (item?.kind === "presentation") {
    return "Style linked — Decks bypass motion, scrim & transitions";
  }
  return fallbackLabel;
}

export function dispatchOverrideOrToggleLive(
  mode: OverrideMode,
  snapshot: Pick<ProjectionSnapshot, "outputOpen" | "overrideMode" | "textCleared"> | null,
  runAction: (p: Promise<StatePayload>, notice?: string) => void | Promise<void>,
): void {
  const textCleared = Boolean(snapshot?.textCleared || snapshot?.overrideMode === "clearText");
  if (mode === "live") {
    if (!snapshot?.outputOpen) {
      void runAction(api.toggleOutputWindow(true, null));
      return;
    }
    if (snapshot.overrideMode === "logo" || snapshot.overrideMode === "blackout") {
      void runAction(api.setOverrideMode(textCleared ? "clearText" : "live"));
      return;
    }
    void runAction(api.toggleOutputWindow(false, null));
    return;
  }
  if (mode === "clearText") {
    void runAction(api.setTextCleared(!textCleared));
    return;
  }
  if (mode === "logo") {
    if (snapshot?.overrideMode === "logo") {
      void runAction(api.setOverrideMode(textCleared ? "clearText" : "live"));
    } else {
      void runAction(api.setOverrideMode("logo"));
    }
    return;
  }
  void runAction(api.setOverrideMode(mode));
}
