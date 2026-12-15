import { fontStack } from "./ipc";
import type {
  BgFitMode, BlendModeType, HorizontalAlign, MediaAsset, PresentationItem, PresentationTemplate,
  ProjectionSnapshot, ScheduleEntry, Slide, SlideTransitionType, SongStyleOverride,
  TextAlignMode, TextExitStyle, TextFinishStyle, TextIdleMotion, TextRenderMode,
} from "./types";
export * from "./lyricFormat";

export function resolveScheduleItem(
  snapshot: Pick<ProjectionSnapshot, "library">,
  entry: ScheduleEntry,
): PresentationItem | null {
  return entry.inlineItem ?? snapshot.library.find((i) => i.id === entry.itemId) ?? null;
}

export function findSnapshotItem(
  snapshot: Pick<ProjectionSnapshot, "library" | "schedule"> | null | undefined,
  itemId: string | null | undefined,
): PresentationItem | null {
  if (!snapshot || !itemId) return null;
  const fromLib = snapshot.library.find((i) => i.id === itemId);
  if (fromLib) return fromLib;
  for (const entry of snapshot.schedule) {
    if (entry.inlineItem?.id === itemId) return entry.inlineItem;
  }
  return null;
}

export interface ResolvedRenderStyle {
  templateName: string;
  fontCss: string;
  fontFamily: string;
  fontSizePx: number;
  fontWeight: number;
  textColor: string;
  uppercase: boolean;
  lineHeight: number;
  horizontalAlign: HorizontalAlign;
  textAlign: TextAlignMode;
  outlinePx: number;
  outlineColor: string;
  shadowStrength: number;
  scrimOpacity: number;
  safeMarginPct: number;
  lowerThirdBg: boolean;
  bgAsset: MediaAsset | null;
  bgPreset: string;
  transitionMs: number;
  bgFit: BgFitMode;
  bgBlurPx: number;
  bgPlaybackRate: number;
  bgTransitionMs: number | null;
  renderMode: TextRenderMode;
  transitionType: SlideTransitionType;
  textFinish: TextFinishStyle;
  glowStrength: number;
  depth3dPx: number;
  perspectiveTilt: number;
  particleAmount: number;
  videoReactive: boolean;
  blendMode: BlendModeType;
  lineStaggerMs: number;
  exitStyle: TextExitStyle;
  exitMs: number;
  idleMotion: TextIdleMotion;
}

const FALLBACK_TEMPLATE: PresentationTemplate = {
  id: "tpl-worship",
  name: "Default Worship",
  fontFamily: "system",
  fontSizePx: 56,
  fontWeight: 700,
  textColor: "#ffffff",
  uppercase: false,
  lineHeight: 1.28,
  horizontalAlign: "center",
  textAlign: "center",
  outlinePx: 0,
  outlineColor: "#000000",
  shadowStrength: 0.85,
  scrimOpacity: 0.42,
  safeMarginPct: 6,
  lowerThirdBg: false,
  backgroundMediaId: null,
  backgroundPreset: "slate-amber",
  renderMode: "flat",
  transitionType: "fade",
  textFinish: "solid",
  glowStrength: 0.35,
  depth3dPx: 8,
  perspectiveTilt: 0.25,
  particleAmount: 0,
  videoReactive: false,
  blendMode: "normal",
  transitionMs: 240,
  lineStaggerMs: 0,
  exitStyle: "softFade",
  exitMs: 320,
  idleMotion: "none",
  bgBlurPx: null,
  bgPlaybackRate: null,
  bgTransitionMs: null,
};

export function resolveItemStyle(
  item: (Pick<PresentationItem, "templateId" | "styleOverride" | "backgroundMediaId" | "backgroundPreset"> & { kind?: string }) | null,
  snapshot: Pick<ProjectionSnapshot, "templates" | "activeTemplateId" | "globalBgMediaId" | "globalBgPreset" | "media" | "theme">,
  slide: Pick<Slide, "backgroundMediaId" | "backgroundPreset" | "backgroundColor" | "scrimOpacity" | "styleOverride"> | null = null,
): ResolvedRenderStyle {
  const tpl =
    (item?.templateId && snapshot.templates.find((t) => t.id === item.templateId)) ||
    snapshot.templates.find((t) => t.id === snapshot.activeTemplateId) ||
    snapshot.templates[0] ||
    FALLBACK_TEMPLATE;

  const isPresentation = item?.kind === "presentation";
  const songOv: SongStyleOverride = item?.styleOverride ?? {};
  const slideOv: SongStyleOverride = slide?.styleOverride ?? {};
  const fontFamily = slideOv.fontFamily ?? songOv.fontFamily ?? tpl.fontFamily;
  const slideHasExplicitNonMediaBg = Boolean(slide?.backgroundColor || slide?.backgroundPreset);
  const itemHasExplicitShaderBg = Boolean(!isPresentation && !item?.backgroundMediaId && item?.backgroundPreset?.startsWith("shader:"));
  const globalHasExplicitPreset = Boolean(!snapshot.globalBgMediaId && snapshot.globalBgPreset);
  const bgId = isPresentation
    ? (slide?.backgroundMediaId ?? (slideHasExplicitNonMediaBg ? null : (item?.backgroundMediaId ?? null)))
    : (slide?.backgroundMediaId ?? (slideHasExplicitNonMediaBg ? null : (item?.backgroundMediaId ?? (itemHasExplicitShaderBg ? null : (snapshot.globalBgMediaId ?? (globalHasExplicitPreset ? null : (tpl.backgroundMediaId ?? null)))))));

  const isInlineAsset = Boolean(bgId && (bgId.startsWith("eph/") || bgId.startsWith("deck/")));
  const isInlineVideo = Boolean(bgId && /\.(mp4|m4v|mov|webm|mkv)$/i.test(bgId));
  const bgAsset: MediaAsset | null = bgId
    ? (snapshot.media.find((m) => m.id === bgId) ??
       (isInlineAsset
         ? {
             id: bgId,
             name: bgId.startsWith("deck/") ? "Deck Media" : "PDF Slide",
             kind: isInlineVideo ? "bgVideo" : "bgImage",
             path: "",
             mime: isInlineVideo ? "video/mp4" : "image/jpeg",
             isFavorite: false,
             collections: [],
             managedCopy: true,
             fileExists: true,
             hasThumbnail: true,
           }
         : null))
    : null;
  const presBgIsVideo = Boolean(bgAsset && bgAsset.kind !== "liveInput" && (bgAsset.kind === "bgVideo" || bgAsset.kind === "clipVideo" || bgAsset.mime.startsWith("video/")));

  return {
    templateName: isPresentation ? "Presentation" : (tpl.name ?? "Default Worship"),
    fontFamily,
    fontCss: fontStack(fontFamily),
    fontSizePx: slideOv.fontSizePx ?? songOv.fontSizePx ?? tpl.fontSizePx ?? 56,
    fontWeight: slideOv.fontWeight ?? songOv.fontWeight ?? tpl.fontWeight ?? 700,
    textColor: slideOv.textColor ?? songOv.textColor ?? tpl.textColor ?? "#ffffff",
    uppercase: slideOv.uppercase ?? songOv.uppercase ?? tpl.uppercase ?? false,
    lineHeight: slideOv.lineHeight ?? songOv.lineHeight ?? tpl.lineHeight ?? 1.28,
    horizontalAlign: slideOv.horizontalAlign ?? songOv.horizontalAlign ?? tpl.horizontalAlign ?? "center",
    textAlign: slideOv.textAlign ?? songOv.textAlign ?? tpl.textAlign ?? "center",
    outlinePx: slideOv.outlinePx ?? songOv.outlinePx ?? tpl.outlinePx ?? 0,
    outlineColor: slideOv.outlineColor ?? songOv.outlineColor ?? tpl.outlineColor ?? "#000000",
    shadowStrength: slideOv.shadowStrength ?? songOv.shadowStrength ?? tpl.shadowStrength ?? 0.85,
    scrimOpacity: isPresentation ? (slide?.scrimOpacity ?? slideOv.scrimOpacity ?? songOv.scrimOpacity ?? 0) : (slide?.scrimOpacity ?? slideOv.scrimOpacity ?? songOv.scrimOpacity ?? tpl.scrimOpacity ?? 0.42),
    safeMarginPct: tpl.safeMarginPct ?? 6,
    lowerThirdBg: slideOv.lowerThirdBg ?? songOv.lowerThirdBg ?? tpl.lowerThirdBg ?? false,
    bgAsset,
    bgPreset: isPresentation
      ? (slide?.backgroundColor || slide?.backgroundPreset || item?.backgroundPreset || tpl.backgroundPreset || "slate-amber")
      : (slide?.backgroundColor || slide?.backgroundPreset || (itemHasExplicitShaderBg ? item?.backgroundPreset : null) || snapshot.globalBgPreset || tpl.backgroundPreset || item?.backgroundPreset || "slate-amber"),
    transitionMs: slideOv.transitionMs ?? songOv.transitionMs ?? tpl.transitionMs ?? snapshot.theme?.transitionMs ?? 240,
    bgFit: isPresentation ? (presBgIsVideo ? "cover" : "contain") : (snapshot.theme?.bgFit ?? "cover"),
    bgBlurPx: isPresentation ? 0 : (slideOv.bgBlurPx ?? songOv.bgBlurPx ?? tpl.bgBlurPx ?? snapshot.theme?.bgBlurPx ?? 0),
    bgPlaybackRate: slideOv.bgPlaybackRate ?? songOv.bgPlaybackRate ?? tpl.bgPlaybackRate ?? snapshot.theme?.bgPlaybackRate ?? 1.0,
    bgTransitionMs: slideOv.bgTransitionMs ?? songOv.bgTransitionMs ?? tpl.bgTransitionMs ?? null,
    renderMode: isPresentation ? "flat" : (slideOv.renderMode ?? songOv.renderMode ?? tpl.renderMode ?? "flat"),
    transitionType: isPresentation ? "cut" : (slideOv.transitionType ?? songOv.transitionType ?? tpl.transitionType ?? "fade"),
    textFinish: isPresentation ? "solid" : (slideOv.textFinish ?? songOv.textFinish ?? tpl.textFinish ?? "solid"),
    glowStrength: slideOv.glowStrength ?? songOv.glowStrength ?? tpl.glowStrength ?? 0.35,
    depth3dPx: slideOv.depth3dPx ?? songOv.depth3dPx ?? tpl.depth3dPx ?? 8,
    perspectiveTilt: slideOv.perspectiveTilt ?? songOv.perspectiveTilt ?? tpl.perspectiveTilt ?? 0.25,
    particleAmount: isPresentation ? 0 : (tpl.particleAmount ?? 0.45),
    videoReactive: tpl.videoReactive ?? true,
    blendMode: slideOv.blendMode ?? songOv.blendMode ?? tpl.blendMode ?? "normal",
    lineStaggerMs: isPresentation ? 0 : (slideOv.lineStaggerMs ?? songOv.lineStaggerMs ?? tpl.lineStaggerMs ?? 45),
    exitStyle: isPresentation ? "cut" : (slideOv.exitStyle ?? songOv.exitStyle ?? tpl.exitStyle ?? "softFade"),
    exitMs: slideOv.exitMs ?? songOv.exitMs ?? tpl.exitMs ?? 320,
    idleMotion: isPresentation ? "none" : (slideOv.idleMotion ?? songOv.idleMotion ?? tpl.idleMotion ?? "none"),
  };
}

export function presetBgStyle(preset: string): string | undefined {
  if (preset.startsWith("grad:#")) {
    const hex = preset.slice(5);
    return `radial-gradient(circle at 65% 25%, ${hex} 0%, #14171f 68%, #07080b 100%)`;
  }
  if (preset.startsWith("#") || preset.startsWith("rgb") || preset.startsWith("linear-gradient") || preset.startsWith("radial-gradient")) {
    return preset;
  }
  return undefined;
}
