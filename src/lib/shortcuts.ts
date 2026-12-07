import { api } from "./ipc";
import { propApi } from "./propApi";
import type { ProjectionSnapshot, StatePayload } from "./types";
import { applyUiScale, stepUiScale } from "./uiTheme";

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

export function handleOperatorKeydown(
  e: KeyboardEvent,
  modalOpen: boolean,
  snapshot: ProjectionSnapshot | null,
  onCloseModal: () => void,
  runAction: (promise: Promise<StatePayload>) => void,
  onGoLive?: () => void,
): void {
  if ((e.metaKey || e.ctrlKey) && !e.altKey) {
    if (e.key === "=" || e.key === "+") { e.preventDefault(); stepUiScale(0.1); return; }
    if (e.key === "-" || e.key === "_") { e.preventDefault(); stepUiScale(-0.1); return; }
    if (e.key === "0") { e.preventDefault(); applyUiScale(1); return; }
  }
  if (modalOpen) {
    if (e.key === "Escape") onCloseModal();
    return;
  }
  const target = e.target as HTMLElement | null;
  if (isEditableTarget(target)) return;

  if (e.key === "ArrowRight" || e.key === "ArrowDown" || e.key === " ") {
    e.preventDefault();
    runAction(api.stepLiveSlide(1));
  } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
    e.preventDefault();
    runAction(api.stepLiveSlide(-1));
  } else if (e.key === "Home" && snapshot?.live.item) {
    e.preventDefault();
    runAction(api.goLive(snapshot.live.item.id, 0));
  } else if (e.key === "End" && snapshot?.live.item) {
    e.preventDefault();
    const last = Math.max(0, snapshot.live.item.slides.length - 1);
    runAction(api.goLive(snapshot.live.item.id, last));
  } else if (e.key === "Enter" && !target?.closest(".ctx-menu")) {
    e.preventDefault();
    if (onGoLive) onGoLive();
    else runAction(api.goLive());
  } else if (e.key === "F1") {
    e.preventDefault();
    runAction(api.setOverrideMode("live"));
  } else if (e.key === "F2") {
    e.preventDefault();
    runAction(api.setOverrideMode("clearText"));
  } else if (e.key === "F3") {
    e.preventDefault();
    runAction(api.setOverrideMode("logo"));
  } else if (e.key === "Escape") {
    e.preventDefault();
    runAction(api.setOverrideMode("blackout"));
  } else if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === "p") {
    e.preventDefault();
    runAction(propApi.clearAllProps());
  } else if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    runAction(api.controlAudio({ triggerFadeOut: true }));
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
