import { fontStack } from "./ipc";
import type {
  BgFitMode,
  BlendModeType,
  HorizontalAlign,
  MediaAsset,
  PresentationItem,
  PresentationTemplate,
  ProjectionSnapshot,
  ScheduleEntry,
  Slide,
  SlideTransitionType,
  SongStyleOverride,
  TextAlignMode,
  TextFinishStyle,
  TextRenderMode,
} from "./types";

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
  const bgId = isPresentation
    ? (slide?.backgroundMediaId ?? (slideHasExplicitNonMediaBg ? null : (item?.backgroundMediaId ?? null)))
    : (slide?.backgroundMediaId ??
       item?.backgroundMediaId ??
       snapshot.globalBgMediaId ??
       tpl.backgroundMediaId ??
       null);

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
  const presBgIsVideo = Boolean(bgAsset && (bgAsset.kind === "bgVideo" || bgAsset.kind === "clipVideo" || bgAsset.mime.startsWith("video/")));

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
    bgPreset: slide?.backgroundColor || slide?.backgroundPreset || (isPresentation ? item?.backgroundPreset : (snapshot.globalBgPreset || item?.backgroundPreset)) || tpl.backgroundPreset || "slate-amber",
    transitionMs: tpl.transitionMs ?? snapshot.theme?.transitionMs ?? 240,
    bgFit: isPresentation ? (presBgIsVideo ? "cover" : "contain") : (snapshot.theme?.bgFit ?? "cover"),
    bgBlurPx: isPresentation ? 0 : (snapshot.theme?.bgBlurPx ?? 0),
    bgPlaybackRate: snapshot.theme?.bgPlaybackRate ?? 1.0,
    renderMode: isPresentation ? "flat" : (slideOv.renderMode ?? songOv.renderMode ?? tpl.renderMode ?? "flat"),
    transitionType: isPresentation ? "cut" : (slideOv.transitionType ?? songOv.transitionType ?? tpl.transitionType ?? "fade"),
    textFinish: isPresentation ? "solid" : (slideOv.textFinish ?? songOv.textFinish ?? tpl.textFinish ?? "solid"),
    glowStrength: tpl.glowStrength ?? 0.35,
    depth3dPx: tpl.depth3dPx ?? 8,
    perspectiveTilt: tpl.perspectiveTilt ?? 0.25,
    particleAmount: isPresentation ? 0 : (tpl.particleAmount ?? 0.45),
    videoReactive: tpl.videoReactive ?? true,
    blendMode: tpl.blendMode ?? "normal",
    lineStaggerMs: isPresentation ? 0 : (tpl.lineStaggerMs ?? 45),
  };
}

const SECTION_LINE_RE =
  /^(\[[^\]]{1,26}\]|(?:verse|bait|chorus|reff|bridge|pre-chorus|pre chorus|tag|intro|outro|ending)(?:\s+\d+)?:?)$/i;

/** Strip section header tags like [Verse 1] or Chorus: so tags never render on screen. */
export function stripSectionTag(raw: string): string {
  const lines = raw.replace(/\r\n/g, "\n").split("\n");
  if (lines.length > 0 && SECTION_LINE_RE.test(lines[0].trim())) {
    lines.shift();
  }
  return lines.join("\n").trim();
}

export function extractTagLabel(line: string): string | null {
  const trimmed = line.trim();
  if (!SECTION_LINE_RE.test(trimmed)) return null;
  const inner = trimmed.replace(/^\[|\]$/g, "").replace(/:$/, "").trim().toLowerCase();
  if (inner.startsWith("verse") || inner.startsWith("bait")) {
    return `V${inner.split(/\s+/)[1] || "1"}`;
  }
  if (inner.startsWith("pre-chorus") || inner.startsWith("pre chorus")) return "PC";
  if (inner.startsWith("chorus") || inner.startsWith("reff")) return "C";
  if (inner.startsWith("bridge")) return "B";
  if (inner.startsWith("tag")) return "T";
  return inner.slice(0, 6).toUpperCase();
}

export function parseRawToSlidesClient(raw: string): Slide[] {
  const blocks = raw.replace(/\r\n/g, "\n").split(/\n\s*\n/).map((b) => b.trim()).filter(Boolean);
  const slides: Slide[] = [];
  let pending: string | null = null;
  for (const block of blocks) {
    const lines = block.split("\n");
    const tag = extractTagLabel(lines[0] ?? "");
    if (tag) {
      const body = lines.slice(1).join("\n").trim();
      if (!body) {
        pending = tag;
        continue;
      }
      const idx = slides.length + 1;
      slides.push({ id: `s-${idx}`, label: tag, lines: body, backgroundMediaId: null, styleOverride: null });
      pending = null;
    } else {
      const idx = slides.length + 1;
      slides.push({
        id: `s-${idx}`,
        label: pending ?? `S${idx}`,
        lines: block,
        backgroundMediaId: null,
        styleOverride: null,
      });
      pending = null;
    }
  }
  return slides.length > 0
    ? slides
    : [{ id: "s-1", label: "S1", lines: "", backgroundMediaId: null, styleOverride: null }];
}

export function autoSplitLyrics(raw: string, linesPerSlide: number): string {
  const blocks = raw.replace(/\r\n/g, "\n").split(/\n\s*\n/);
  const result: string[] = [];
  for (const block of blocks) {
    const lines = block.split("\n").map((l) => l.trim()).filter(Boolean);
    if (lines.length === 0) continue;
    const tag = SECTION_LINE_RE.test(lines[0]) ? lines.shift() ?? null : null;
    if (lines.length === 0) {
      if (tag) result.push(tag);
      continue;
    }
    for (let i = 0; i < lines.length; i += linesPerSlide) {
      const chunk = lines.slice(i, i + linesPerSlide);
      result.push(i === 0 && tag ? `${tag}\n${chunk.join("\n")}` : chunk.join("\n"));
    }
  }
  return result.join("\n\n");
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

export function cleanStyleOverride(o: SongStyleOverride): SongStyleOverride | null {
  return Object.values(o).some((v) => v !== null && v !== undefined) ? o : null;
}

export function mergeSimpleLyricsWithSlideMeta(raw: string, previous: Slide[]): Slide[] {
  return parseRawToSlidesClient(raw).map((s, idx) => ({
    ...s,
    backgroundMediaId: previous[idx]?.backgroundMediaId ?? null,
    styleOverride: previous[idx]?.styleOverride ?? null,
  }));
}

export function slideIndexAtCursor(raw: string, cursorPos: number): { index: number; text: string } {
  const parsed = parseRawToSlidesClient(raw);
  const before = raw.replace(/\r\n/g, "\n").slice(0, Math.max(0, cursorPos));
  const sepMatches = before.match(/\n\s*\n/g);
  const rawIdx = sepMatches ? sepMatches.length : 0;
  const idx = Math.min(parsed.length - 1, rawIdx);
  return { index: idx, text: parsed[idx]?.lines ?? "" };
}
