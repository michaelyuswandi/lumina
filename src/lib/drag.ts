import type { BibleVerse } from "./types";

export type LuminaDragPayload =
  | { kind: "item"; itemId: string }
  | { kind: "schedule"; entryId: string; fromIndex: number }
  | { kind: "bible"; verses: BibleVerse[] }
  | { kind: "media"; mediaId: string; category?: "video" | "image" | "audio" }
  | { kind: "bgPreset"; preset: string }
  | { kind: "template"; templateId: string };

export interface DropPosition {
  clientX: number;
  clientY: number;
}

export interface DropZoneHandlers {
  onOver?: (payload: LuminaDragPayload, pos: DropPosition, zone?: HTMLElement) => boolean | void;
  onLeave?: () => void;
  onDrop?: (payload: LuminaDragPayload, pos: DropPosition, zone?: HTMLElement) => void;
}

const zoneMap = new WeakMap<HTMLElement, DropZoneHandlers>();

export function dropZone(node: HTMLElement, handlers: DropZoneHandlers) {
  node.dataset.luminaDrop = "1";
  zoneMap.set(node, handlers);
  return {
    update(next: DropZoneHandlers) {
      zoneMap.set(node, next);
    },
    destroy() {
      zoneMap.delete(node);
      delete node.dataset.luminaDrop;
    },
  };
}

let activeCleanup: (() => void) | null = null;

function createGhost(label: string, x: number, y: number): HTMLDivElement {
  const el = document.createElement("div");
  el.textContent = label;
  Object.assign(el.style, {
    position: "fixed",
    left: `${x}px`,
    top: `${y}px`,
    transform: "translate(12px, 12px)",
    zIndex: "9999",
    pointerEvents: "none",
    padding: "5px 10px",
    borderRadius: "6px",
    background: "#161b26",
    border: "1px solid #60a5fa",
    color: "#f8fafc",
    fontSize: "11.5px",
    fontWeight: "600",
    boxShadow: "0 10px 26px rgba(0, 0, 0, 0.55)",
    whiteSpace: "nowrap",
    maxWidth: "240px",
    overflow: "hidden",
    textOverflow: "ellipsis",
  });
  document.body.appendChild(el);
  return el;
}

function findMatchingZone(
  payload: LuminaDragPayload,
  pos: DropPosition,
): HTMLElement | null {
  let cur = document.elementFromPoint(pos.clientX, pos.clientY) as Element | null;
  while (cur) {
    const zone = cur.closest<HTMLElement>("[data-lumina-drop]");
    if (!zone) break;
    const handlers = zoneMap.get(zone);
    if (handlers?.onOver) {
      const res = handlers.onOver(payload, pos, zone);
      if (res !== false) return zone;
    }
    cur = zone.parentElement;
  }
  return null;
}

function suppressTrailingClick() {
  const blocker = (ev: MouseEvent) => {
    ev.preventDefault();
    ev.stopPropagation();
  };
  window.addEventListener("click", blocker, true);
  setTimeout(() => window.removeEventListener("click", blocker, true), 80);
}

export function beginLuminaDrag(
  e: PointerEvent,
  payload: LuminaDragPayload,
  label = "Item",
): void {
  if (e.button !== 0) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest("button, input, select, textarea, a")) return;

  e.preventDefault();
  activeCleanup?.();

  const startX = e.clientX;
  const startY = e.clientY;
  let curX = startX;
  let curY = startY;
  let started = false;
  let ghost: HTMLDivElement | null = null;
  let activeZone: HTMLElement | null = null;
  let holdTimer: ReturnType<typeof setTimeout> | null = null;

  const setSelectLock = (locked: boolean) => {
    const val = locked ? "none" : "";
    document.body.style.userSelect = val;
    (document.body.style as unknown as Record<string, string>).webkitUserSelect = val;
    if (locked) window.getSelection()?.removeAllRanges();
  };
  setSelectLock(true);

  const updateHover = (pos: DropPosition) => {
    const nextZone = findMatchingZone(payload, pos);
    if (activeZone && activeZone !== nextZone) {
      zoneMap.get(activeZone)?.onLeave?.();
      if (nextZone) zoneMap.get(nextZone)?.onOver?.(payload, pos, nextZone);
    }
    activeZone = nextZone;
  };

  const activateDrag = (x: number, y: number) => {
    if (started) return;
    started = true;
    ghost = createGhost(label, x, y);
    document.body.style.cursor = "grabbing";
    updateHover({ clientX: x, clientY: y });
  };

  holdTimer = setTimeout(() => {
    activateDrag(curX, curY);
  }, 180);

  const leaveActive = () => {
    if (activeZone) {
      zoneMap.get(activeZone)?.onLeave?.();
      activeZone = null;
    }
  };

  const preventNativeDrag = (ev: DragEvent) => {
    ev.preventDefault();
  };

  const cleanup = () => {
    if (holdTimer) {
      clearTimeout(holdTimer);
      holdTimer = null;
    }
    window.removeEventListener("pointermove", onMove, true);
    window.removeEventListener("pointerup", onUp, true);
    window.removeEventListener("pointercancel", onCancel, true);
    window.removeEventListener("dragstart", preventNativeDrag, true);
    window.removeEventListener("keydown", onKey, true);
    ghost?.remove();
    ghost = null;
    document.body.style.cursor = "";
    setSelectLock(false);
    activeCleanup = null;
  };

  const onMove = (ev: PointerEvent) => {
    curX = ev.clientX;
    curY = ev.clientY;
    if (!started) {
      if (Math.hypot(curX - startX, curY - startY) < 5) return;
      if (holdTimer) {
        clearTimeout(holdTimer);
        holdTimer = null;
      }
      activateDrag(curX, curY);
    }
    window.getSelection()?.removeAllRanges();
    if (ghost) {
      ghost.style.left = `${curX}px`;
      ghost.style.top = `${curY}px`;
    }
    updateHover({ clientX: curX, clientY: curY });
  };

  const onUp = (ev: PointerEvent) => {
    const wasDragging = started;
    if (wasDragging) {
      updateHover({ clientX: ev.clientX, clientY: ev.clientY });
    }
    const targetZone = activeZone;
    cleanup();
    if (wasDragging) {
      suppressTrailingClick();
      if (targetZone) {
        zoneMap.get(targetZone)?.onDrop?.(payload, {
          clientX: ev.clientX,
          clientY: ev.clientY,
        }, targetZone);
      }
    }
    leaveActive();
  };

  const onCancel = () => {
    leaveActive();
    cleanup();
  };

  const onKey = (ev: KeyboardEvent) => {
    if (ev.key === "Escape") {
      leaveActive();
      cleanup();
    }
  };

  activeCleanup = onCancel;
  window.addEventListener("pointermove", onMove, true);
  window.addEventListener("pointerup", onUp, true);
  window.addEventListener("pointercancel", onCancel, true);
  window.addEventListener("dragstart", preventNativeDrag, true);
  window.addEventListener("keydown", onKey, true);
}
