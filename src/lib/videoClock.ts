import { emit, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "./ipc";

export interface VideoClockPayload {
  source: "output" | "operator";
  mediaId: string;
  currentTime: number;
}

const lastEmitBySource: Record<"output" | "operator", number> = { output: 0, operator: 0 };

export function emitVideoClock(
  source: "output" | "operator",
  mediaId: string | null | undefined,
  currentTime: number,
  throttleMs = 450,
): void {
  if (!isTauriRuntime || !mediaId || !Number.isFinite(currentTime)) return;
  const now = performance.now();
  if (throttleMs > 0 && now - lastEmitBySource[source] < throttleMs) return;
  lastEmitBySource[source] = now;
  void emit<VideoClockPayload>("video:clock", { source, mediaId, currentTime }).catch(() => {});
}

export function listenVideoClock(cb: (payload: VideoClockPayload) => void): () => void {
  if (!isTauriRuntime) return () => {};
  let disposed = false;
  let unlisten: UnlistenFn | undefined;
  void listen<VideoClockPayload>("video:clock", (e) => {
    if (!disposed) cb(e.payload);
  }).then((fn) => {
    if (disposed) fn();
    else unlisten = fn;
  }).catch(() => {});
  return () => {
    disposed = true;
    unlisten?.();
  };
}

export function snapVideoDrift(
  el: HTMLVideoElement | null,
  targetTime: number | null | undefined,
  maxDriftSec = 0.75,
): void {
  if (!el || el.seeking || targetTime === null || targetTime === undefined || !Number.isFinite(targetTime)) return;
  if (el.readyState >= 2 && Math.abs(el.currentTime - targetTime) > maxDriftSec) {
    el.currentTime = targetTime;
  }
}
