import {
  createDefaultElement,
  type ElementAnimKind,
  type MotionTransitionKind,
  type Slide,
  type SlideElement,
} from "./types";

export interface AiSlideSpec {
  label?: string;
  layout?: "cover" | "points" | "quote" | "twoCol" | "bigStat";
  title: string;
  subtitle?: string;
  bullets?: string[];
  notes?: string;
  entrance?: ElementAnimKind;
}

function makeEl(
  kind: "text" | "shape",
  id: string,
  rect: { x: number; y: number; w: number; h: number },
  opts: Partial<SlideElement>,
): SlideElement {
  return {
    ...createDefaultElement(kind, opts.zIndex ?? 1),
    id,
    xPct: rect.x,
    yPct: rect.y,
    wPct: rect.w,
    hPct: rect.h,
    ...opts,
  };
}

export function buildRichAiSlides(
  specs: AiSlideSpec[],
  opts: { bgPreset: string; transitionKind: MotionTransitionKind; stepReveal: boolean },
): Slide[] {
  const { bgPreset, transitionKind, stepReveal } = opts;
  return specs.map((sp, sIdx) => {
    const elements: SlideElement[] = [];
    const bullets = (sp.bullets ?? []).map((b) => b.trim()).filter(Boolean);
    const layout = sp.layout ?? (bullets.length === 0 ? "cover" : "points");
    const ent: ElementAnimKind = sp.entrance ?? "riseUp";

    if (layout === "cover") {
      elements.push(makeEl("text", `ai-t-${sIdx}`, { x: 8, y: 30, w: 84, h: 24 }, {
        text: sp.title, fontSizePx: 64, fontWeight: 800, align: "center", zIndex: 2,
        motion: { entrance: ent, durationMs: 460, delayMs: 0, revealStep: 0 },
      }));
      elements.push(makeEl("shape", `ai-ln-${sIdx}`, { x: 38, y: 56, w: 24, h: 1 }, {
        shapeKind: "line", fillColor: "#f59e0b", strokeColor: "#f59e0b", strokeWidthPx: 4, zIndex: 1,
        motion: { entrance: "zoomIn", durationMs: 400, delayMs: 120, revealStep: 0 },
      }));
      if (sp.subtitle) {
        elements.push(makeEl("text", `ai-sub-${sIdx}`, { x: 14, y: 60, w: 72, h: 14 }, {
          text: sp.subtitle, fontSizePx: 28, fontWeight: 500, color: "#fde68a", align: "center", zIndex: 2,
          motion: { entrance: "fadeIn", durationMs: 420, delayMs: 180, revealStep: 0 },
        }));
      }
    } else if (layout === "quote") {
      elements.push(makeEl("shape", `ai-card-${sIdx}`, { x: 8, y: 18, w: 84, h: 64 }, {
        shapeKind: "rounded", fillColor: "rgba(15, 23, 42, 0.62)", strokeColor: "rgba(253, 230, 138, 0.35)", strokeWidthPx: 2, borderRadiusPx: 18, zIndex: 1,
        motion: { entrance: "zoomIn", durationMs: 420, delayMs: 0, revealStep: 0 },
      }));
      elements.push(makeEl("text", `ai-q-${sIdx}`, { x: 13, y: 24, w: 74, h: 40 }, {
        text: `"${sp.title}"`, fontSizePx: 40, fontWeight: 600, align: "center", zIndex: 2,
        motion: { entrance: "blurReveal", durationMs: 480, delayMs: 100, revealStep: 0 },
      }));
      const ref = sp.subtitle || bullets[0] || "";
      if (ref) {
        elements.push(makeEl("text", `ai-ref-${sIdx}`, { x: 16, y: 67, w: 68, h: 10 }, {
          text: ref, fontSizePx: 24, fontWeight: 700, color: "#93c5fd", align: "center", zIndex: 2,
          motion: { entrance: "fadeIn", durationMs: 380, delayMs: 200, revealStep: 0 },
        }));
      }
    } else if (layout === "bigStat") {
      elements.push(makeEl("text", `ai-stat-${sIdx}`, { x: 8, y: 26, w: 84, h: 28 }, {
        text: sp.title, fontSizePx: 72, fontWeight: 800, color: "#fbbf24", align: "center", zIndex: 2,
        motion: { entrance: "zoomIn", durationMs: 460, delayMs: 0, revealStep: 0 },
      }));
      const desc = sp.subtitle || bullets.join(" • ");
      if (desc) {
        elements.push(makeEl("text", `ai-desc-${sIdx}`, { x: 14, y: 56, w: 72, h: 18 }, {
          text: desc, fontSizePx: 30, fontWeight: 500, align: "center", zIndex: 2,
          motion: { entrance: "riseUp", durationMs: 400, delayMs: 140, revealStep: 0 },
        }));
      }
    } else if (layout === "twoCol" && bullets.length >= 2) {
      elements.push(makeEl("text", `ai-t-${sIdx}`, { x: 7, y: 8, w: 86, h: 14 }, {
        text: sp.title, fontSizePx: 44, fontWeight: 700, align: "left", zIndex: 2,
        motion: { entrance: ent, durationMs: 380, delayMs: 0, revealStep: 0 },
      }));
      const mid = Math.ceil(bullets.length / 2);
      [bullets.slice(0, mid), bullets.slice(mid)].forEach((col, cIdx) => {
        const x = cIdx === 0 ? 7 : 52;
        elements.push(makeEl("shape", `ai-colbg-${sIdx}-${cIdx}`, { x, y: 25, w: 41, h: 64 }, {
          shapeKind: "rounded", fillColor: "rgba(15, 23, 42, 0.52)", strokeColor: "rgba(255,255,255,0.16)", strokeWidthPx: 1, borderRadiusPx: 14, zIndex: 1,
          motion: { entrance: "fadeIn", durationMs: 360, delayMs: cIdx * 90, revealStep: stepReveal ? cIdx + 1 : 0 },
        }));
        elements.push(makeEl("text", `ai-coltxt-${sIdx}-${cIdx}`, { x: x + 2, y: 28, w: 37, h: 58 }, {
          text: col.join("\n"), fontSizePx: 26, fontWeight: 500, align: "left", listStyle: "bullet", zIndex: 2,
          motion: { entrance: "riseUp", durationMs: 380, delayMs: cIdx * 90 + 60, revealStep: stepReveal ? cIdx + 1 : 0 },
        }));
      });
    } else {
      elements.push(makeEl("text", `ai-t-${sIdx}`, { x: 7, y: 9, w: 86, h: 15 }, {
        text: sp.title, fontSizePx: 46, fontWeight: 700, align: "left", zIndex: 2,
        motion: { entrance: ent, durationMs: 380, delayMs: 0, revealStep: 0 },
      }));
      elements.push(makeEl("shape", `ai-bar-${sIdx}`, { x: 7, y: 25, w: 18, h: 1 }, {
        shapeKind: "line", fillColor: "#f59e0b", strokeColor: "#f59e0b", strokeWidthPx: 4, zIndex: 1,
        motion: { entrance: "slideRight", durationMs: 360, delayMs: 80, revealStep: 0 },
      }));
      if (stepReveal && bullets.length <= 5) {
        bullets.forEach((b, bIdx) => {
          elements.push(makeEl("text", `ai-b-${sIdx}-${bIdx}`, { x: 8, y: 31 + bIdx * 12, w: 84, h: 11 }, {
            text: `• ${b}`, fontSizePx: 29, fontWeight: 500, align: "left", zIndex: 2 + bIdx,
            motion: { entrance: "slideLeft", durationMs: 360, delayMs: 0, revealStep: bIdx + 1 },
          }));
        });
      } else if (bullets.length > 0) {
        elements.push(makeEl("text", `ai-b-${sIdx}-all`, { x: 8, y: 31, w: 84, h: 58 }, {
          text: bullets.join("\n"), fontSizePx: 28, fontWeight: 500, align: "left", listStyle: "bullet", zIndex: 2,
          motion: { entrance: "fadeIn", durationMs: 380, delayMs: 80, revealStep: stepReveal ? 1 : 0 },
        }));
      }
    }

    return {
      id: `ai-s-${sIdx + 1}`,
      label: sp.label || `S${sIdx + 1}`,
      lines: "",
      backgroundMediaId: null,
      backgroundPreset: bgPreset,
      styleOverride: null,
      elements,
      notes: sp.notes ?? "",
      transitionIn: { kind: transitionKind, durationMs: 420, direction: "left" },
    };
  });
}
