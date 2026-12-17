import type { ExtendedShapeKind } from "./shapeSvg";
import type { BgFitMode, HorizontalAlign, PresentationItem, Slide } from "./types";

export type MotionTransitionKind =
  | "cut"
  | "fade"
  | "crossfade"
  | "zoom"
  | "push"
  | "wipe"
  | "door"
  | "blurFade"
  | "ripple";

export type TransitionDirection =
  | "left"
  | "right"
  | "up"
  | "down"
  | "topLeft"
  | "topRight"
  | "bottomLeft"
  | "bottomRight";

export type TransitionScope =
  | "lyrics"
  | "scripture"
  | "presentations"
  | "media"
  | "liveInput"
  | "songChange"
  | "background";

export interface TransitionSpec {
  kind: MotionTransitionKind;
  durationMs: number;
  direction: TransitionDirection;
}

export interface TransitionFavorite {
  id: string;
  name: string;
  spec: TransitionSpec;
}

export interface TransitionConfig {
  lyrics: TransitionSpec;
  scripture: TransitionSpec;
  presentations: TransitionSpec;
  media: TransitionSpec;
  liveInput: TransitionSpec;
  songChange?: TransitionSpec;
  songChangeGapMs?: number;
  background?: TransitionSpec;
  favorites: TransitionFavorite[];
}

export type ElementKind = "text" | "shape" | "image" | "video" | "qrCode" | "timer" | "liveInput" | "programPreview";

export type ElementAnimKind =
  | "none"
  | "fadeIn"
  | "riseUp"
  | "slideLeft"
  | "slideRight"
  | "zoomIn"
  | "blurReveal"
  | "typeReveal";

export type ElementEmphasisKind = "none" | "pulse" | "float" | "subtleZoom" | "shimmer";
export type BuildTrigger = "onClick" | "withPrevious" | "afterPrevious";

export interface ElementMotion {
  entrance: ElementAnimKind;
  emphasis?: ElementEmphasisKind;
  exit?: ElementAnimKind;
  durationMs: number;
  delayMs: number;
  revealStep: number;
  trigger?: BuildTrigger;
  buildOrder?: number;
}

export interface SlideElement {
  id: string;
  kind: ElementKind;
  xPct: number;
  yPct: number;
  wPct: number;
  hPct: number;
  rotationDeg: number;
  opacity: number;
  zIndex: number;
  text: string;
  fontFamily: string;
  fontSizePx: number;
  fontWeight: number;
  color: string;
  align: HorizontalAlign;
  bgColor: string | null;
  borderRadiusPx: number;
  paddingPx: number;
  listStyle?: "none" | "bullet" | "numbered" | null;
  scrollDir?: "none" | "up" | "left" | null;
  shapeKind: ExtendedShapeKind;
  fillColor: string;
  strokeColor: string | null;
  strokeWidthPx: number;
  mediaId: string | null;
  fit: BgFitMode;
  motion: ElementMotion;
  name?: string | null;
  locked?: boolean;
  hidden?: boolean;
  verticalAlign?: "top" | "center" | "bottom" | null;
  lineHeight?: number | null;
  letterSpacingEm?: number | null;
  italic?: boolean;
  underline?: boolean;
  textTransform?: "none" | "uppercase" | "capitalize" | null;
  textShadowEnabled?: boolean | null;
  textShadowBlur?: number | null;
  textShadowColor?: string | null;
  textOutlinePx?: number | null;
  textOutlineColor?: string | null;
  backdropBlurPx?: number | null;
  boxShadow?: "none" | "soft" | "medium" | "dramatic" | null;
  fillGradient?: string | null;
  imgBrightness?: number | null;
  imgContrast?: number | null;
  imgSaturate?: number | null;
  imgBlurPx?: number | null;
  qrValue?: string | null;
  qrFgColor?: string | null;
  qrBgColor?: string | null;
  qrCaption?: string | null;
  timerMode?: "countdown" | "targetTime" | "clock" | null;
  timerDurationSec?: number | null;
  timerTargetHhmm?: string | null;
  timerFormat?: "mm:ss" | "hh:mm:ss" | "clock24" | "clock12" | null;
  timerEndText?: string | null;
  videoLoop?: boolean | null;
  videoMuted?: boolean | null;
  videoPlaybackRate?: number | null;
  liveInputMediaId?: string | null;
  liveInputMirror?: boolean | null;
  cropInsetPct?: [number, number, number, number] | null;
  programSourceMode?: "main" | "cleanText" | null;
  strokeDash?: "solid" | "dashed" | "dotted" | null;
  flipX?: boolean;
  flipY?: boolean;
  groupId?: string | null;
}

export interface SlideVideoSettings {
  loopVideo: boolean;
  startSec: number | null;
  endSec: number | null;
  playbackRate: number | null;
  muted: boolean;
}

export function clonePlain<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export function isSlideSentToStream(
  item: Pick<PresentationItem, "sendToStream"> | null | undefined,
  slide: Pick<Slide, "sendToStream"> | null | undefined,
): boolean {
  if (slide && slide.sendToStream !== undefined && slide.sendToStream !== null) {
    return slide.sendToStream;
  }
  return item?.sendToStream ?? true;
}

export function maxRevealStep(slide: Pick<Slide, "elements"> | null | undefined): number {
  if (!slide?.elements?.length) return 0;
  let max = 0;
  for (const el of slide.elements) {
    const step = el.motion?.revealStep ?? 0;
    if (step > max) max = step;
  }
  return max;
}

export function createDefaultElement(kind: ElementKind, zIndex = 1): SlideElement {
  const id = `el-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`;
  if (kind === "shape") {
    return {
      id, kind: "shape", xPct: 12, yPct: 22, wPct: 76, hPct: 56, rotationDeg: 0, opacity: 1, zIndex,
      text: "", fontFamily: "system", fontSizePx: 40, fontWeight: 600, color: "#ffffff", align: "center",
      bgColor: null, borderRadiusPx: 14, paddingPx: 12, listStyle: null, scrollDir: null,
      shapeKind: "rounded", fillColor: "rgba(15, 23, 42, 0.72)", strokeColor: "rgba(255, 255, 255, 0.18)", strokeWidthPx: 2,
      mediaId: null, fit: "contain",
      motion: { entrance: "fadeIn", durationMs: 360, delayMs: 0, revealStep: 0 },
    };
  }
  if (kind === "image" || kind === "video") {
    return {
      id, kind, xPct: 54, yPct: 18, wPct: 38, hPct: 60, rotationDeg: 0, opacity: 1, zIndex,
      text: "", fontFamily: "system", fontSizePx: 40, fontWeight: 600, color: "#ffffff", align: "center",
      bgColor: null, borderRadiusPx: 10, paddingPx: 0, listStyle: null, scrollDir: null,
      shapeKind: "rect", fillColor: "transparent", strokeColor: null, strokeWidthPx: 0,
      mediaId: null, fit: "cover", videoLoop: true, videoMuted: true, videoPlaybackRate: 1,
      motion: { entrance: "zoomIn", durationMs: 420, delayMs: 0, revealStep: 0 },
    };
  }
  if (kind === "qrCode") {
    return {
      id, kind: "qrCode", xPct: 75, yPct: 56, wPct: 18, hPct: 32, rotationDeg: 0, opacity: 1, zIndex,
      text: "", fontFamily: "system", fontSizePx: 20, fontWeight: 700, color: "#111827", align: "center",
      bgColor: "#ffffff", borderRadiusPx: 12, paddingPx: 10, listStyle: null, scrollDir: null,
      shapeKind: "rounded", fillColor: "#ffffff", strokeColor: null, strokeWidthPx: 0,
      mediaId: null, fit: "contain",
      qrValue: "https://example.org", qrFgColor: "#111827", qrBgColor: "#ffffff", qrCaption: "Scan Here",
      motion: { entrance: "zoomIn", durationMs: 380, delayMs: 0, revealStep: 0 },
    };
  }
  if (kind === "timer") {
    return {
      id, kind: "timer", xPct: 24, yPct: 36, wPct: 52, hPct: 24, rotationDeg: 0, opacity: 1, zIndex,
      text: "", fontFamily: "geometric", fontSizePx: 96, fontWeight: 800, color: "#ffffff", align: "center",
      bgColor: null, borderRadiusPx: 12, paddingPx: 12, listStyle: null, scrollDir: null,
      shapeKind: "rounded", fillColor: "transparent", strokeColor: null, strokeWidthPx: 0,
      mediaId: null, fit: "contain",
      timerMode: "countdown", timerDurationSec: 300, timerTargetHhmm: "09:00", timerFormat: "mm:ss", timerEndText: "Starting Soon",
      motion: { entrance: "fadeIn", durationMs: 380, delayMs: 0, revealStep: 0 },
    };
  }
  if (kind === "liveInput") {
    return {
      id, kind: "liveInput", xPct: 64, yPct: 14, wPct: 31, hPct: 56, rotationDeg: 0, opacity: 1, zIndex,
      text: "", fontFamily: "system", fontSizePx: 24, fontWeight: 600, color: "#ffffff", align: "center",
      bgColor: null, borderRadiusPx: 12, paddingPx: 0, listStyle: null, scrollDir: null,
      shapeKind: "rounded", fillColor: "#0b1120", strokeColor: "rgba(255,255,255,0.2)", strokeWidthPx: 2,
      mediaId: null, fit: "cover", liveInputMediaId: null, liveInputMirror: false,
      motion: { entrance: "fadeIn", durationMs: 360, delayMs: 0, revealStep: 0 },
    };
  }
  if (kind === "programPreview") {
    return {
      id, kind: "programPreview", xPct: 4, yPct: 14, wPct: 58, hPct: 58, rotationDeg: 0, opacity: 1, zIndex,
      text: "", fontFamily: "system", fontSizePx: 24, fontWeight: 600, color: "#ffffff", align: "center",
      bgColor: null, borderRadiusPx: 12, paddingPx: 0, listStyle: null, scrollDir: null,
      shapeKind: "rounded", fillColor: "#090d16", strokeColor: "rgba(255,255,255,0.16)", strokeWidthPx: 1.5,
      mediaId: null, fit: "contain", programSourceMode: "main",
      motion: { entrance: "fadeIn", durationMs: 360, delayMs: 0, revealStep: 0 },
    };
  }
  return {
    id, kind: "text", xPct: 10, yPct: 34, wPct: 80, hPct: 28, rotationDeg: 0, opacity: 1, zIndex,
    text: "New Slide Heading", fontFamily: "system", fontSizePx: 52, fontWeight: 700, color: "#ffffff", align: "center",
    bgColor: null, borderRadiusPx: 10, paddingPx: 14, listStyle: "none", scrollDir: "none",
    shapeKind: "rounded", fillColor: "rgba(15, 23, 42, 0.72)", strokeColor: null, strokeWidthPx: 0,
    mediaId: null, fit: "contain",
    motion: { entrance: "riseUp", durationMs: 380, delayMs: 0, revealStep: 0 },
  };
}

export function createBlankSlide(index: number): Slide {
  return {
    id: `s-${Date.now().toString(36)}-${index}`,
    label: `S${index}`,
    lines: "",
    backgroundMediaId: null,
    styleOverride: null,
    sendToStream: null,
    elements: [createDefaultElement("text", 1)],
    transitionIn: null,
    transitionOut: null,
    videoSettings: null,
    notes: "",
  };
}

export function createBlankDeck(title = "New Presentation"): PresentationItem {
  return {
    id: "",
    title,
    kind: "presentation",
    author: "Presentation Deck",
    backgroundPreset: "deep-ocean",
    backgroundMediaId: null,
    clipMediaId: null,
    audioMediaId: null,
    templateId: null,
    styleOverride: null,
    isFavorite: false,
    collections: [],
    slides: [createBlankSlide(1)],
    sendToStream: true,
    loopEnabled: false,
    loopIntervalSec: 8,
    transition: null,
  };
}
