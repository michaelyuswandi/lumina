import { api } from "./ipc";
import { dispatchOverrideOrToggleLive } from "./operatorHelpers";
import { propApi } from "./propApi";
import type { ProjectionSnapshot, StatePayload } from "./types";
import { applyUiScale, stepUiScale } from "./uiTheme";

export const isMacPlatform =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
export const MOD_KEY = isMacPlatform ? "⌘" : "Ctrl";
export const SHIFT_KEY = isMacPlatform ? "⇧" : "Shift";
export const fmtMod = (key: string) => (isMacPlatform ? `⌘${key}` : `Ctrl+${key}`);
export const fmtShiftMod = (key: string) => (isMacPlatform ? `⇧⌘${key}` : `Ctrl+Shift+${key}`);

function isEditableTarget(target: HTMLElement | null): boolean {
  if (!target) return false;
  const tag = target.tagName;
  if (tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable) return true;
  if (tag === "INPUT") {
    const type = (target as HTMLInputElement).type;
    return type !== "button" && type !== "submit" && type !== "checkbox";
  }
  return false;
}

export interface OperatorShortcutExtras {
  onOpenSettings?: () => void;
  onOpenSchedule?: () => void;
  onSaveSchedule?: () => void;
  onQuickSearch?: () => void;
}

export function handleOperatorKeydown(
  e: KeyboardEvent,
  modalOpen: boolean,
  snapshot: ProjectionSnapshot | null,
  onCloseModal: () => void,
  runAction: (promise: Promise<StatePayload>) => void,
  onGoLive?: () => void,
  onToggleLibrary?: () => void,
  onSelectLibTab?: (index: number) => void,
  extra?: OperatorShortcutExtras,
): void {
  const target = e.target as HTMLElement | null;
  if ((e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey) {
    if (e.key === "=" || e.key === "+") { e.preventDefault(); stepUiScale(0.1); return; }
    if (e.key === "-" || e.key === "_") { e.preventDefault(); stepUiScale(-0.1); return; }
    if (e.key === "0") { e.preventDefault(); applyUiScale(1); return; }
    if (e.key === "," && !isEditableTarget(target) && extra?.onOpenSettings) { e.preventDefault(); extra.onOpenSettings(); return; }
    if (e.key.toLowerCase() === "k" && extra?.onQuickSearch) { e.preventDefault(); extra.onQuickSearch(); return; }
    if (!modalOpen && e.key.toLowerCase() === "o" && extra?.onOpenSchedule) { e.preventDefault(); extra.onOpenSchedule(); return; }
    if (!modalOpen && e.key.toLowerCase() === "s" && extra?.onSaveSchedule) { e.preventDefault(); extra.onSaveSchedule(); return; }
    if (!modalOpen && e.key.toLowerCase() === "l" && onToggleLibrary) { e.preventDefault(); onToggleLibrary(); return; }
    if (!modalOpen && /^[1-6]$/.test(e.key) && onSelectLibTab) { e.preventDefault(); onSelectLibTab(Number(e.key) - 1); return; }
  }
  if (modalOpen) {
    if (e.key === "Escape") onCloseModal();
    return;
  }
  if (isEditableTarget(target)) return;

  if (e.key === "ArrowRight" || e.key === "ArrowDown" || e.key === " " || e.key === "PageDown") {
    e.preventDefault();
    e.stopPropagation();
    runAction(api.stepLiveSlide(1));
  } else if (e.key === "ArrowLeft" || e.key === "ArrowUp" || e.key === "PageUp") {
    e.preventDefault();
    e.stopPropagation();
    runAction(api.stepLiveSlide(-1));
  } else if (e.key === "Home" && snapshot?.live.item) {
    e.preventDefault();
    e.stopPropagation();
    runAction(api.goLive(snapshot.live.item.id, 0));
  } else if (e.key === "End" && snapshot?.live.item) {
    e.preventDefault();
    e.stopPropagation();
    const last = Math.max(0, snapshot.live.item.slides.length - 1);
    runAction(api.goLive(snapshot.live.item.id, last));
  } else if (e.key === "Enter" && !target?.closest(".ctx-menu")) {
    e.preventDefault();
    e.stopPropagation();
    if (onGoLive) onGoLive();
    else runAction(api.goLive());
  } else if (e.key === "F1") {
    e.preventDefault();
    dispatchOverrideOrToggleLive("live", snapshot, runAction);
  } else if (e.key === "F2") {
    e.preventDefault();
    dispatchOverrideOrToggleLive("clearText", snapshot, runAction);
  } else if (e.key === "F3") {
    e.preventDefault();
    dispatchOverrideOrToggleLive("logo", snapshot, runAction);
  } else if (e.key === "Escape") {
    e.preventDefault();
    runAction(api.setOverrideMode("blackout"));
  } else if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === "p") {
    e.preventDefault();
    runAction(propApi.clearAllProps());
  } else if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    runAction(api.controlAudio({ triggerFadeOut: true }));
  } else if ((e.metaKey || e.ctrlKey) && e.shiftKey && /^Digit[1-9]$/.test(e.code)) {
    const idx = Number(e.code.slice(5)) - 1;
    const mac = snapshot?.actionMacros?.[idx];
    if (mac) {
      e.preventDefault();
      runAction(api.executeActionMacro(mac.id));
    }
  } else if (e.altKey && !e.metaKey && !e.ctrlKey && /^[1-9]$/.test(e.key)) {
    const hk = `Alt+${e.key}`;
    const matched = snapshot?.props?.find((p) => p.hotkey === hk);
    if (matched) {
      e.preventDefault();
      runAction(propApi.toggleProp(matched.id));
    }
  } else if (!e.metaKey && !e.ctrlKey && !e.altKey && e.key.length === 1) {
    const k = e.key.toLowerCase();
    if (k === "v") {
      e.preventDefault();
      runAction(api.jumpLiveSection("V"));
    } else if (k === "p") {
      e.preventDefault();
      runAction(api.jumpLiveSection("PC"));
    } else if (k === "c") {
      e.preventDefault();
      runAction(api.jumpLiveSection("C"));
    } else if (k === "b") {
      e.preventDefault();
      runAction(api.jumpLiveSection("B"));
    } else if (k === "t") {
      e.preventDefault();
      runAction(api.jumpLiveSection("T"));
    } else if (/^[1-9]$/.test(k) && snapshot?.live.item) {
      e.preventDefault();
      runAction(api.goLive(snapshot.live.item.id, Number(k) - 1));
    }
  }
}
