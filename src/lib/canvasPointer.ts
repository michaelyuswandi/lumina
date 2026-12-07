import {
  computeResizedRect,
  computeSnappedMove,
  rectsIntersect,
  type RectPct,
  type ResizeHandle,
} from "./canvasGeometry";
import type { SlideElement } from "./types";

export function runMarqueePointer(
  e: PointerEvent,
  stageEl: HTMLElement | null,
  elements: SlideElement[],
  onMarquee: (box: RectPct | null) => void,
  onSelect: (ids: string[]) => void,
) {
  const rect = stageEl?.getBoundingClientRect();
  if (!rect || rect.width <= 0 || rect.height <= 0) return;
  const sx = ((e.clientX - rect.left) / rect.width) * 100;
  const sy = ((e.clientY - rect.top) / rect.height) * 100;
  let moved = false;
  let lastBox: RectPct | null = null;

  const onMove = (ev: PointerEvent) => {
    const cx = Math.max(0, Math.min(100, ((ev.clientX - rect.left) / rect.width) * 100));
    const cy = Math.max(0, Math.min(100, ((ev.clientY - rect.top) / rect.height) * 100));
    if (Math.abs(cx - sx) > 0.8 || Math.abs(cy - sy) > 0.8) moved = true;
    lastBox = {
      xPct: Math.min(sx, cx),
      yPct: Math.min(sy, cy),
      wPct: Math.abs(cx - sx),
      hPct: Math.abs(cy - sy),
    };
    onMarquee(lastBox);
  };
  const onUp = () => {
    if (moved && lastBox) {
      const box = lastBox;
      onSelect(elements.filter((el) => rectsIntersect(box, el)).map((el) => el.id));
    } else {
      onSelect([]);
    }
    onMarquee(null);
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
  };
  window.addEventListener("pointermove", onMove);
  window.addEventListener("pointerup", onUp);
}

export function runMovePointer(
  e: PointerEvent,
  stageEl: HTMLElement | null,
  el: SlideElement,
  activeIds: string[],
  elements: SlideElement[],
  onCommit: () => void,
  onGuides: (gx: number | null, gy: number | null) => void,
  onUpdate: (updater: (els: SlideElement[]) => SlideElement[], recordHistory: boolean) => void,
) {
  const rect = stageEl?.getBoundingClientRect();
  if (!rect || rect.width <= 0 || rect.height <= 0) return;
  onCommit();
  const startX = e.clientX;
  const startY = e.clientY;
  const origins = new Map(
    elements
      .filter((x) => activeIds.includes(x.id))
      .map((x) => [x.id, { xPct: x.xPct, yPct: x.yPct, wPct: x.wPct, hPct: x.hPct }]),
  );
  const others = elements.filter((o) => !activeIds.includes(o.id));
  const leadOrig = origins.get(el.id);
  if (!leadOrig) return;

  const onMove = (ev: PointerEvent) => {
    const dxPct = ((ev.clientX - startX) / rect.width) * 100;
    const dyPct = ((ev.clientY - startY) / rect.height) * 100;
    if (activeIds.length === 1) {
      const res = computeSnappedMove(leadOrig, dxPct, dyPct, others, !(ev.metaKey || ev.ctrlKey));
      onGuides(res.guideX, res.guideY);
      onUpdate((els) => els.map((x) => (x.id === el.id ? { ...x, xPct: res.xPct, yPct: res.yPct } : x)), false);
    } else {
      onGuides(null, null);
      onUpdate(
        (els) =>
          els.map((x) => {
            const o = origins.get(x.id);
            return o ? { ...x, xPct: Math.round((o.xPct + dxPct) * 10) / 10, yPct: Math.round((o.yPct + dyPct) * 10) / 10 } : x;
          }),
        false,
      );
    }
  };
  const onUp = () => {
    onGuides(null, null);
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
  };
  window.addEventListener("pointermove", onMove);
  window.addEventListener("pointerup", onUp);
}

export function runResizePointer(
  e: PointerEvent,
  stageEl: HTMLElement | null,
  el: SlideElement,
  handle: ResizeHandle,
  onCommit: () => void,
  onUpdate: (updater: (els: SlideElement[]) => SlideElement[], recordHistory: boolean) => void,
) {
  const rect = stageEl?.getBoundingClientRect();
  if (!rect || rect.width <= 0 || rect.height <= 0) return;
  onCommit();
  const startX = e.clientX;
  const startY = e.clientY;
  const orig: RectPct = { xPct: el.xPct, yPct: el.yPct, wPct: el.wPct, hPct: el.hPct };

  const onMove = (ev: PointerEvent) => {
    const next = computeResizedRect(
      orig,
      handle,
      ((ev.clientX - startX) / rect.width) * 100,
      ((ev.clientY - startY) / rect.height) * 100,
      ev.shiftKey,
      ev.altKey,
    );
    onUpdate((els) => els.map((x) => (x.id === el.id ? { ...x, ...next } : x)), false);
  };
  const onUp = () => {
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
  };
  window.addEventListener("pointermove", onMove);
  window.addEventListener("pointerup", onUp);
}

export function runRotatePointer(
  _e: PointerEvent,
  stageEl: HTMLElement | null,
  el: SlideElement,
  onCommit: () => void,
  onDeg: (deg: number | null) => void,
  onUpdate: (updater: (els: SlideElement[]) => SlideElement[], recordHistory: boolean) => void,
) {
  const rect = stageEl?.getBoundingClientRect();
  if (!rect) return;
  onCommit();
  const cx = rect.left + ((el.xPct + el.wPct / 2) / 100) * rect.width;
  const cy = rect.top + ((el.yPct + el.hPct / 2) / 100) * rect.height;

  const onMove = (ev: PointerEvent) => {
    let deg = (Math.atan2(ev.clientY - cy, ev.clientX - cx) * 180) / Math.PI + 90;
    if (deg > 180) deg -= 360;
    if (ev.shiftKey) deg = Math.round(deg / 15) * 15;
    const rounded = Math.round(deg);
    onDeg(rounded);
    onUpdate((els) => els.map((x) => (x.id === el.id ? { ...x, rotationDeg: rounded } : x)), false);
  };
  const onUp = () => {
    onDeg(null);
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
  };
  window.addEventListener("pointermove", onMove);
  window.addEventListener("pointerup", onUp);
}
