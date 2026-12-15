import type { LuminaDragPayload } from "./drag";
import { api, pickExportBundlePath, pickMediaFiles, pickOpenSchedulePath, pickSaveSchedulePath } from "./ipc";
import type { OverrideMode, ProjectionSnapshot, StatePayload } from "./types";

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
