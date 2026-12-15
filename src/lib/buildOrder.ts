import type { BuildTrigger, SlideElement } from "./types";

export interface ComputedBuildItem {
  element: SlideElement;
  effectiveDelayMs: number;
  clickGroup: number;
}

export function sortBuildElements(elements: SlideElement[]): SlideElement[] {
  return [...elements].sort((a, b) => {
    const stepDiff = (a.motion?.revealStep ?? 0) - (b.motion?.revealStep ?? 0);
    if (stepDiff !== 0) return stepDiff;
    const ordDiff = (a.motion?.buildOrder ?? 0) - (b.motion?.buildOrder ?? 0);
    if (ordDiff !== 0) return ordDiff;
    return (a.zIndex ?? 0) - (b.zIndex ?? 0);
  });
}

export function computeEffectiveDelays(elements: SlideElement[]): Map<string, number> {
  const ordered = sortBuildElements(elements);
  const delays = new Map<string, number>();

  let prevStartMs = 0;
  let prevEndMs = 0;
  let prevStep = -1;

  for (const el of ordered) {
    const step = el.motion?.revealStep ?? 0;
    const trig: BuildTrigger = el.motion?.trigger ?? "onClick";
    const ownDelay = el.motion?.delayMs ?? 0;
    const dur = el.motion?.durationMs ?? 380;

    let startMs = ownDelay;
    if (step === prevStep && trig === "withPrevious") {
      startMs = prevStartMs + ownDelay;
    } else if (step === prevStep && trig === "afterPrevious") {
      startMs = prevEndMs + ownDelay;
    }

    delays.set(el.id, startMs);
    prevStartMs = startMs;
    prevEndMs = startMs + dur;
    prevStep = step;
  }

  return delays;
}

export function recomputeBuildOrder(orderedIds: string[], elements: SlideElement[]): SlideElement[] {
  const map = new Map(elements.map((e) => [e.id, e]));
  let curClickStep = 0;
  const updated = new Map<string, SlideElement>();

  orderedIds.forEach((id, idx) => {
    const el = map.get(id);
    if (!el) return;
    const trig: BuildTrigger = el.motion?.trigger ?? "onClick";
    if (idx === 0) {
      curClickStep = el.motion?.revealStep ?? 0;
    } else if (trig === "onClick") {
      curClickStep = Math.max(curClickStep + 1, el.motion?.revealStep ?? 1);
    }
    updated.set(id, {
      ...el,
      motion: {
        ...el.motion,
        buildOrder: idx + 1,
        revealStep: curClickStep,
      },
    });
  });

  return elements.map((e) => updated.get(e.id) ?? e);
}
