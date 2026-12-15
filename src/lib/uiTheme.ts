import { getCurrentWindow } from "@tauri-apps/api/window";
import { isTauriRuntime } from "./ipc";

export type UiThemePref = "dark" | "light" | "system";
export type EffectiveUiTheme = "dark" | "light";

function syncNativeWindowTheme(theme: EffectiveUiTheme): void {
  if (!isTauriRuntime) return;
  void getCurrentWindow().setTheme(theme).catch(() => {});
}

const STORAGE_KEY = "lumina.uiTheme";
let mediaCleanup: (() => void) | null = null;
const listeners = new Set<(effective: EffectiveUiTheme, pref: UiThemePref) => void>();

export function getUiThemePref(): UiThemePref {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw === "light" || raw === "dark" || raw === "system") return raw;
  } catch {}
  return "dark";
}

export function resolveEffectiveTheme(pref: UiThemePref): EffectiveUiTheme {
  if (pref === "light" || pref === "dark") return pref;
  if (typeof window !== "undefined" && window.matchMedia?.("(prefers-color-scheme: light)").matches) {
    return "light";
  }
  return "dark";
}

function notifyListeners(effective: EffectiveUiTheme, pref: UiThemePref) {
  for (const cb of listeners) cb(effective, pref);
}

export function subscribeUiTheme(cb: (effective: EffectiveUiTheme, pref: UiThemePref) => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

export function applyUiTheme(pref: UiThemePref, isOutputScreen = false): void {
  if (typeof document === "undefined") return;
  if (isOutputScreen) {
    document.documentElement.dataset.theme = "dark";
    syncNativeWindowTheme("dark");
    return;
  }
  try {
    localStorage.setItem(STORAGE_KEY, pref);
  } catch {}
  const effective = resolveEffectiveTheme(pref);
  document.documentElement.dataset.theme = effective;
  syncNativeWindowTheme(effective);
  notifyListeners(effective, pref);

  if (mediaCleanup) {
    mediaCleanup();
    mediaCleanup = null;
  }
  if (pref === "system" && typeof window !== "undefined" && window.matchMedia) {
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const onChange = () => {
      const next: EffectiveUiTheme = mq.matches ? "light" : "dark";
      document.documentElement.dataset.theme = next;
      syncNativeWindowTheme(next);
      notifyListeners(next, "system");
    };
    mq.addEventListener("change", onChange);
    mediaCleanup = () => mq.removeEventListener("change", onChange);
  }
}

const SCALE_KEY = "lumina.uiScale";
export const UI_SCALE_OPTIONS = [0.9, 1, 1.1, 1.2, 1.3, 1.4] as const;

export function getUiScale(): number {
  try {
    const raw = Number(localStorage.getItem(SCALE_KEY));
    if (Number.isFinite(raw) && raw >= 0.85 && raw <= 1.5) return Math.round(raw * 100) / 100;
  } catch {}
  return 1;
}

export function applyUiScale(scale: number, isOutputScreen = false): number {
  const clamped = Math.max(0.85, Math.min(1.5, Math.round(scale * 100) / 100));
  if (typeof document === "undefined") return clamped;
  if (isOutputScreen) {
    document.documentElement.style.zoom = "1";
    return 1;
  }
  try {
    localStorage.setItem(SCALE_KEY, String(clamped));
  } catch {}
  document.documentElement.style.zoom = String(clamped);
  return clamped;
}

export function stepUiScale(delta: number): number {
  return applyUiScale(getUiScale() + delta, false);
}

export function initUiTheme(isOutputScreen = false): () => void {
  applyUiTheme(getUiThemePref(), isOutputScreen);
  applyUiScale(getUiScale(), isOutputScreen);
  return () => {
    mediaCleanup?.();
    mediaCleanup = null;
  };
}
