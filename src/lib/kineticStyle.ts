import { parseShaderPreset } from "./shaderCatalog";
import type { ResolvedRenderStyle } from "./style";
import type { SlideTransitionType, TextExitStyle, TransitionSpec } from "./types";

export type StaggerExitMode = "block" | "word" | "line" | "echo";

export interface StaggerExitPlan {
  mode: StaggerExitMode;
  itemDurMs: number;
  stepMs: number;
  totalMs: number;
  enterDelayMs: number;
}

function hexToRgb(hex: string): [number, number, number] | null {
  const clean = hex.replace(/^#/, "").trim();
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return null;
  const n = parseInt(clean, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/** Resolve adaptive aura/glow RGB triplet from the active background preset. */
export function resolveGlowRgb(s: Pick<ResolvedRenderStyle, "bgPreset">): string {
  let base: [number, number, number] = [147, 197, 253];
  const preset = s.bgPreset || "";
  if (preset.startsWith("shader:")) {
    const rgb = hexToRgb(parseShaderPreset(preset).ac);
    if (rgb) base = rgb;
  } else if (preset.includes("gold") || preset.includes("amber")) {
    base = [251, 191, 36];
  } else if (preset.includes("emerald")) {
    base = [52, 211, 153];
  }
  const r = Math.round(base[0] * 0.78 + 255 * 0.22);
  const g = Math.round(base[1] * 0.78 + 255 * 0.22);
  const b = Math.round(base[2] * 0.78 + 255 * 0.22);
  return `${r}, ${g}, ${b}`;
}

export function buildDepthShadows(s: ResolvedRenderStyle): string {
  const layers: string[] = [];
  const glowRgb = resolveGlowRgb(s);
  if (s.renderMode !== "flat") {
    if (s.textFinish === "depth3d" || s.textFinish === "reflectiveGlass") {
      const steps = Math.max(2, Math.min(8, Math.round(s.depth3dPx / 2.2)));
      for (let i = 1; i <= steps; i++) {
        const shade = Math.max(10, 44 - i * 4);
        layers.push(
          `${(i * 1.1).toFixed(1)}px ${(i * 1.3).toFixed(1)}px 0px rgb(${shade}, ${shade + 5}, ${shade + 14})`,
        );
      }
    }
    if (s.textFinish === "glow" || (s.textFinish !== "gradient" && s.glowStrength > 0.12)) {
      const blur = Math.round(14 + s.glowStrength * 28);
      layers.push(`0 0 ${blur}px rgba(${glowRgb}, ${(s.glowStrength * 0.65).toFixed(2)})`);
    }
  }
  const tightOp = Math.min(1, s.shadowStrength * 0.98).toFixed(2);
  const wideOp = Math.min(1, s.shadowStrength * 0.92).toFixed(2);
  layers.push(`0 2px 6px rgba(0, 0, 0, ${tightOp})`);
  layers.push(`0 4px 22px rgba(0, 0, 0, ${wideOp})`);
  if (s.textFinish === "gradient" && s.shadowStrength >= 0.75) {
    layers.push(`0 0 34px rgba(0, 0, 0, ${(s.shadowStrength * 0.78).toFixed(2)})`);
  }
  return layers.join(", ");
}

export function tiltTransformCss(s: ResolvedRenderStyle): string | undefined {
  if (s.renderMode !== "flat" && s.perspectiveTilt > 0.02) {
    return `perspective(950px) rotateX(${(s.perspectiveTilt * 3.2).toFixed(2)}deg)`;
  }
  return undefined;
}

/** Builds luminous gradient background CSS (metallic ivory-gold for warm text, sky-white otherwise). */
export function gradientBackgroundCss(s: Pick<ResolvedRenderStyle, "textColor" | "bgPreset">): string {
  const rgb = hexToRgb(s.textColor);
  if (rgb && rgb[0] >= rgb[2] + 18 && rgb[1] >= 170) {
    return `linear-gradient(180deg, #fffdf7 6%, ${s.textColor} 46%, #d99c30 94%)`;
  }
  return `linear-gradient(176deg, #ffffff 18%, rgba(${resolveGlowRgb(s)}, 0.92) 88%)`;
}

export function strokeCssValue(s: ResolvedRenderStyle): string {
  return s.outlinePx > 0 ? `${s.outlinePx}px ${s.outlineColor}` : "0px transparent";
}

export function mapSongChangeExit(spec: TransitionSpec | null, fallback: TextExitStyle): TextExitStyle {
  if (!spec) return fallback === "cut" ? "softFade" : fallback;
  if (spec.kind === "cut") return "cut";
  if (spec.kind === "blurFade") return "blurOut";
  if (spec.kind === "zoom") return "zoomOut";
  if (spec.kind === "push") return "driftUp";
  return "softFade";
}

export function lineDelayMs(
  idx: number,
  tx: SlideTransitionType,
  enterDelayMs: number,
  lineStaggerMs: number,
): number {
  if (tx === "cut") return 0;
  const step = tx === "staggerLines" ? Math.max(45, lineStaggerMs || 50) : Math.min(320, lineStaggerMs || 0);
  return enterDelayMs + Math.min(640, idx * step);
}

export function countVisibleWords(lines: string[]): number {
  return lines
    .join(" ")
    .replace(/—|--|_/g, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean).length;
}

/** Plan staggered word/line/echo exit and breath gap with rapid-tap compression. */
export function computeStaggeredExitPlan(
  lines: string[],
  prevTx: SlideTransitionType,
  isKinetic: boolean,
  baseOutMs: number,
  rapidTap: boolean,
): StaggerExitPlan {
  if (rapidTap) {
    return { mode: "block", itemDurMs: 180, stepMs: 0, totalMs: 180, enterDelayMs: 0 };
  }
  if (!isKinetic) {
    return {
      mode: "block",
      itemDurMs: baseOutMs,
      stepMs: 0,
      totalMs: baseOutMs,
      enterDelayMs: Math.round(baseOutMs * 0.35),
    };
  }
  if (prevTx === "chorusEcho") {
    const itemDurMs = Math.max(280, Math.round(baseOutMs * 0.85));
    const stepMs = 75;
    const totalMs = itemDurMs + stepMs * 2;
    return { mode: "echo", itemDurMs, stepMs, totalMs, enterDelayMs: totalMs + 85 };
  }
  const wordCount = countVisibleWords(lines);
  const nonEmptyLines = lines.filter((l) => l.trim().length > 0).length;
  if (wordCount > 0 && wordCount <= 6) {
    const itemDurMs = Math.max(280, baseOutMs);
    const stepMs = Math.min(110, Math.max(52, Math.round(baseOutMs * 0.11)));
    const totalMs = itemDurMs + Math.max(0, wordCount - 1) * stepMs;
    const gapMs = baseOutMs >= 600 ? 140 : 95;
    return { mode: "word", itemDurMs, stepMs, totalMs, enterDelayMs: totalMs + gapMs };
  }
  const itemDurMs = Math.max(300, baseOutMs);
  const stepMs = Math.min(160, Math.max(95, Math.round(baseOutMs * 0.18)));
  const totalMs = itemDurMs + Math.max(0, nonEmptyLines - 1) * stepMs;
  const gapMs = baseOutMs >= 600 ? 140 : 95;
  return { mode: "line", itemDurMs, stepMs, totalMs, enterDelayMs: totalMs + gapMs };
}
