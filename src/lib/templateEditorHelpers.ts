import { fontStack } from "./ipc";
import type { ResolvedRenderStyle } from "./style";
import type { HorizontalAlign, PresentationTemplate, ProjectionSnapshot, TextAlignMode } from "./types";

export const SAMPLE_PRESETS = [
  { label: "2 Lines", text: "Besar setia-Mu, Allah Bapaku\nBesar kasih-Mu berlimpah-limpah" },
  { label: "Chorus", text: "Dari pulau dan benua\nTerdengar selalu t'rus" },
  { label: "Long Verse", text: "Tiada berubah kasih setia-Mu\nDari kekal sampai selamanya\nKunyanyikan syukur bagi nama-Mu\nS'gala kemuliaan bagi-Mu" },
];

export const ALIGN_ROWS: TextAlignMode[] = ["top", "center", "lower"];
export const ALIGN_COLS: HorizontalAlign[] = ["left", "center", "right"];
export const CLASSIC_BG_PRESETS = new Set(["slate-amber", "deep-ocean", "charcoal-emerald", "obsidian-gold", "pure-black"]);

export const hLabel = (h: HorizontalAlign) => (h === "left" ? "Left" : h === "right" ? "Right" : "Center");
export const vLabel = (v: TextAlignMode) => (v === "top" ? "Top" : v === "lower" ? "Lower" : "Middle");

export function isTemplateModified(a: PresentationTemplate, b: PresentationTemplate): boolean {
  return (
    a.name !== b.name || a.fontFamily !== b.fontFamily || a.fontSizePx !== b.fontSizePx ||
    a.fontWeight !== b.fontWeight || a.textColor !== b.textColor || a.uppercase !== b.uppercase ||
    a.lineHeight !== b.lineHeight || a.horizontalAlign !== b.horizontalAlign || a.textAlign !== b.textAlign ||
    a.outlinePx !== b.outlinePx || a.outlineColor !== b.outlineColor || a.shadowStrength !== b.shadowStrength ||
    a.scrimOpacity !== b.scrimOpacity || a.safeMarginPct !== b.safeMarginPct || a.lowerThirdBg !== b.lowerThirdBg ||
    (a.backgroundMediaId ?? null) !== (b.backgroundMediaId ?? null) || a.backgroundPreset !== b.backgroundPreset ||
    (a.renderMode ?? "flat") !== (b.renderMode ?? "flat") ||
    (a.transitionType ?? "fade") !== (b.transitionType ?? "fade") ||
    (a.textFinish ?? "solid") !== (b.textFinish ?? "solid") ||
    (a.glowStrength ?? 0.35) !== (b.glowStrength ?? 0.35) || (a.depth3dPx ?? 8) !== (b.depth3dPx ?? 8) ||
    (a.perspectiveTilt ?? 0.25) !== (b.perspectiveTilt ?? 0.25) ||
    (a.particleAmount ?? 0.45) !== (b.particleAmount ?? 0.45) ||
    (a.videoReactive ?? true) !== (b.videoReactive ?? true) || (a.blendMode ?? "normal") !== (b.blendMode ?? "normal") ||
    (a.transitionMs ?? 380) !== (b.transitionMs ?? 380) || (a.lineStaggerMs ?? 45) !== (b.lineStaggerMs ?? 45) ||
    (a.exitStyle ?? "softFade") !== (b.exitStyle ?? "softFade") || (a.exitMs ?? 320) !== (b.exitMs ?? 320) ||
    (a.idleMotion ?? "none") !== (b.idleMotion ?? "none") ||
    (a.bgBlurPx ?? null) !== (b.bgBlurPx ?? null) || (a.bgPlaybackRate ?? null) !== (b.bgPlaybackRate ?? null) ||
    (a.bgTransitionMs ?? null) !== (b.bgTransitionMs ?? null)
  );
}

export function resolveTemplatePreviewStyle(draft: PresentationTemplate, snapshot: ProjectionSnapshot): ResolvedRenderStyle {
  const bgAsset = draft.backgroundMediaId
    ? (snapshot.media.find((m) => m.id === draft.backgroundMediaId) ?? null)
    : null;
  return {
    templateName: draft.name,
    fontFamily: draft.fontFamily,
    fontCss: fontStack(draft.fontFamily),
    fontSizePx: draft.fontSizePx,
    fontWeight: draft.fontWeight,
    textColor: draft.textColor,
    uppercase: draft.uppercase,
    lineHeight: draft.lineHeight,
    horizontalAlign: draft.horizontalAlign,
    textAlign: draft.textAlign,
    outlinePx: draft.outlinePx,
    outlineColor: draft.outlineColor,
    shadowStrength: draft.shadowStrength,
    scrimOpacity: draft.scrimOpacity,
    safeMarginPct: draft.safeMarginPct,
    lowerThirdBg: draft.lowerThirdBg,
    bgAsset,
    bgPreset: draft.backgroundPreset,
    transitionMs: draft.transitionMs ?? snapshot.theme.transitionMs,
    bgFit: snapshot.theme.bgFit ?? "cover",
    bgBlurPx: draft.bgBlurPx ?? snapshot.theme.bgBlurPx ?? 0,
    bgPlaybackRate: draft.bgPlaybackRate ?? snapshot.theme.bgPlaybackRate ?? 1.0,
    bgTransitionMs: draft.bgTransitionMs ?? null,
    renderMode: draft.renderMode ?? "flat",
    transitionType: draft.transitionType ?? "fade",
    textFinish: draft.textFinish ?? "solid",
    glowStrength: draft.glowStrength ?? 0.35,
    depth3dPx: draft.depth3dPx ?? 8,
    perspectiveTilt: draft.perspectiveTilt ?? 0.25,
    particleAmount: draft.particleAmount ?? 0.45,
    videoReactive: draft.videoReactive ?? true,
    blendMode: draft.blendMode ?? "normal",
    lineStaggerMs: draft.lineStaggerMs ?? 45,
    exitStyle: draft.exitStyle ?? "softFade",
    exitMs: draft.exitMs ?? 320,
    idleMotion: draft.idleMotion ?? "none",
  };
}
