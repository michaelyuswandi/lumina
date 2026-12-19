import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { isTauriRuntime } from "./ipc";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "upToDate"
  | "available"
  | "downloading"
  | "installing"
  | "error";

export interface UpdaterSnapshot {
  status: UpdateStatus;
  currentVersion: string;
  availableVersion: string | null;
  releaseNotes: string | null;
  progressPct: number | null;
  message: string | null;
  lastCheckedAt: number | null;
}

let pendingUpdate: Update | null = null;
let state: UpdaterSnapshot = {
  status: "idle",
  currentVersion: "0.1.8",
  availableVersion: null,
  releaseNotes: null,
  progressPct: null,
  message: null,
  lastCheckedAt: null,
};

const listeners = new Set<(s: UpdaterSnapshot) => void>();

function emit(patch: Partial<UpdaterSnapshot>) {
  state = { ...state, ...patch };
  for (const fn of listeners) fn(state);
}

export function subscribeUpdater(fn: (s: UpdaterSnapshot) => void): () => void {
  listeners.add(fn);
  fn(state);
  return () => { listeners.delete(fn); };
}

export async function initUpdaterVersion(): Promise<void> {
  if (!isTauriRuntime) return;
  try {
    const v = await getVersion();
    emit({ currentVersion: v });
  } catch {}
}

export async function checkForUpdates(silent = false): Promise<void> {
  if (!isTauriRuntime) {
    if (!silent) emit({ status: "error", message: "Updater is available in the desktop app only." });
    return;
  }
  if (state.status === "checking" || state.status === "downloading" || state.status === "installing") return;
  if (!silent) emit({ status: "checking", message: null });
  try {
    const cur = await getVersion().catch(() => state.currentVersion);
    const upd = await check();
    if (upd) {
      pendingUpdate = upd;
      emit({
        status: "available",
        currentVersion: cur,
        availableVersion: upd.version,
        releaseNotes: upd.body ?? null,
        progressPct: null,
        message: null,
        lastCheckedAt: Date.now(),
      });
    } else {
      pendingUpdate = null;
      emit({
        status: silent && state.status === "available" ? "available" : "upToDate",
        currentVersion: cur,
        availableVersion: null,
        releaseNotes: null,
        message: silent ? null : "You are running the latest version.",
        lastCheckedAt: Date.now(),
      });
    }
  } catch (err) {
    if (!silent) {
      emit({
        status: "error",
        message: err instanceof Error ? err.message : String(err),
        lastCheckedAt: Date.now(),
      });
    }
  }
}

export async function installPendingUpdate(): Promise<void> {
  if (!pendingUpdate || !isTauriRuntime) return;
  emit({ status: "downloading", progressPct: 0, message: "Backing up database…" });
  try {
    await invoke<string>("auto_backup_before_update").catch(() => "");
    let total = 0;
    let received = 0;
    emit({ message: "Downloading update…" });
    await pendingUpdate.downloadAndInstall((ev) => {
      if (ev.event === "Started") {
        total = ev.data.contentLength ?? 0;
        received = 0;
        emit({ status: "downloading", progressPct: 0, message: "Downloading update…" });
      } else if (ev.event === "Progress") {
        received += ev.data.chunkLength;
        const pct = total > 0 ? Math.min(100, Math.round((received / total) * 100)) : null;
        emit({ status: "downloading", progressPct: pct });
      } else if (ev.event === "Finished") {
        emit({ status: "installing", progressPct: 100, message: "Installing and restarting…" });
      }
    });
    emit({ status: "installing", progressPct: 100, message: "Restarting Lumina…" });
    await relaunch();
  } catch (err) {
    emit({
      status: "error",
      progressPct: null,
      message: err instanceof Error ? err.message : String(err),
    });
  }
}
