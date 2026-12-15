import { drawSlideElementsOnCanvas } from "./ndiElements";
import { resolveVisiblePropsForScreen } from "./propRouting";
import { resolvePropTextTokens } from "./propTokens";
import type { OutputScreen, ProjectionSnapshot } from "./types";

export async function drawVisiblePropsOnCanvas(
  ctx: CanvasRenderingContext2D,
  snapshot: ProjectionSnapshot,
  screen: OutputScreen,
  loadImage: (url: string) => Promise<HTMLImageElement | null>,
  phaseMs: number,
): Promise<void> {
  const visibleProps = resolveVisiblePropsForScreen(snapshot, screen);
  if (visibleProps.length === 0) return;
  const nowMs = Date.now();
  for (const vp of visibleProps) {
    if (!vp.prop.elements.length) continue;
    const resolvedEls = vp.prop.elements.map((el) =>
      el.kind === "text" && el.text.includes("{{")
        ? { ...el, text: resolvePropTextTokens(el.text, snapshot, nowMs) }
        : el,
    );
    await drawSlideElementsOnCanvas(ctx, resolvedEls, 999, loadImage, phaseMs);
  }
}

export function propsNeedNdiPump(snapshot: ProjectionSnapshot, screen: OutputScreen): boolean {
  return resolveVisiblePropsForScreen(snapshot, screen).some((vp) =>
    vp.prop.elements.some(
      (el) =>
        el.kind === "timer" ||
        el.kind === "video" ||
        el.kind === "liveInput" ||
        (el.scrollDir && el.scrollDir !== "none") ||
        (el.kind === "text" && (el.text.includes("{{clockSec}}") || el.text.includes("{{stageTimer}}"))),
    ),
  );
}
