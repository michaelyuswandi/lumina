import { createDefaultElement } from "./presentationTypes";
import type { Slide, SlideElement } from "./types";

export interface SlideLayoutDef {
  id: string;
  name: string;
  description: string;
  build: (index: number) => Slide;
}

const el = (kind: SlideElement["kind"], z: number, patch: Partial<SlideElement>): SlideElement => ({
  ...createDefaultElement(kind, z),
  ...patch,
});

export const SLIDE_LAYOUTS: SlideLayoutDef[] = [
  {
    id: "blank",
    name: "Blank",
    description: "Empty canvas",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `S${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [],
      notes: "",
    }),
  },
  {
    id: "title-cover",
    name: "Title Cover",
    description: "Centered title, subtitle & accent line",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `Cover ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("text", 1, { xPct: 10, yPct: 30, wPct: 80, hPct: 20, text: "Presentation Title", fontSizePx: 68, fontWeight: 800, align: "center" }),
        el("shape", 2, { shapeKind: "line", xPct: 38, yPct: 52, wPct: 24, hPct: 1, fillColor: "#fbbf24", strokeColor: "#fbbf24", strokeWidthPx: 4 }),
        el("text", 3, { xPct: 16, yPct: 56, wPct: 68, hPct: 14, text: "Subtitle or Presenter", fontSizePx: 28, fontWeight: 500, color: "#cbd5e1", align: "center" }),
      ],
      notes: "",
    }),
  },
  {
    id: "sermon-point",
    name: "Sermon Point",
    description: "Number badge + progressive bullet steps",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `Point ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("shape", 1, { shapeKind: "pill", xPct: 8, yPct: 10, wPct: 11, hPct: 7, fillColor: "rgba(251, 191, 36, 0.22)", strokeColor: "#fbbf24", strokeWidthPx: 2 }),
        el("text", 2, { xPct: 8, yPct: 10, wPct: 11, hPct: 7, text: `POINT ${index}`, fontSizePx: 18, fontWeight: 700, color: "#fde68a", align: "center", paddingPx: 2 }),
        el("text", 3, { xPct: 8, yPct: 20, wPct: 84, hPct: 15, text: "Main Point Heading", fontSizePx: 50, fontWeight: 800, align: "left", paddingPx: 4 }),
        el("text", 4, { xPct: 8, yPct: 40, wPct: 84, hPct: 12, text: "• First supporting insight", fontSizePx: 32, fontWeight: 500, align: "left", motion: { entrance: "riseUp", durationMs: 360, delayMs: 0, revealStep: 1 } }),
        el("text", 5, { xPct: 8, yPct: 54, wPct: 84, hPct: 12, text: "• Second practical takeaway", fontSizePx: 32, fontWeight: 500, align: "left", motion: { entrance: "riseUp", durationMs: 360, delayMs: 0, revealStep: 2 } }),
      ],
      notes: "",
    }),
  },
  {
    id: "scripture-quote",
    name: "Scripture Quote",
    description: "Glass card with editorial serif verse",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `Verse ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("shape", 1, { shapeKind: "rounded", xPct: 10, yPct: 18, wPct: 80, hPct: 64, fillColor: "rgba(15, 23, 42, 0.72)", strokeColor: "rgba(255,255,255,0.16)", strokeWidthPx: 2, backdropBlurPx: 14, boxShadow: "medium" }),
        el("text", 2, { xPct: 14, yPct: 24, wPct: 72, hPct: 42, text: "“Enter scripture or quote text here.”", fontFamily: "serif", fontSizePx: 38, fontWeight: 600, italic: true, align: "center" }),
        el("text", 3, { xPct: 14, yPct: 68, wPct: 72, hPct: 9, text: "Reference", fontSizePx: 24, fontWeight: 700, color: "#fbbf24", align: "right" }),
      ],
      notes: "",
    }),
  },
  {
    id: "two-columns",
    name: "Two Columns",
    description: "Side-by-side comparison cards",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `Cols ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("text", 1, { xPct: 8, yPct: 8, wPct: 84, hPct: 14, text: "Section Heading", fontSizePx: 46, fontWeight: 800, align: "left" }),
        el("shape", 2, { shapeKind: "rounded", xPct: 8, yPct: 26, wPct: 40, hPct: 60, fillColor: "rgba(15, 23, 42, 0.68)", strokeColor: "rgba(255,255,255,0.14)", strokeWidthPx: 1 }),
        el("shape", 3, { shapeKind: "rounded", xPct: 52, yPct: 26, wPct: 40, hPct: 60, fillColor: "rgba(15, 23, 42, 0.68)", strokeColor: "rgba(255,255,255,0.14)", strokeWidthPx: 1 }),
        el("text", 4, { xPct: 11, yPct: 31, wPct: 34, hPct: 48, text: "Left Column\n\nAdd key details here.", fontSizePx: 28, fontWeight: 500, align: "left", verticalAlign: "top" }),
        el("text", 5, { xPct: 55, yPct: 31, wPct: 34, hPct: 48, text: "Right Column\n\nAdd comparison or schedule.", fontSizePx: 28, fontWeight: 500, align: "left", verticalAlign: "top" }),
      ],
      notes: "",
    }),
  },
  {
    id: "media-text",
    name: "Media + Text",
    description: "Left visual frame with right copy",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `Media ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("image", 1, { xPct: 7, yPct: 16, wPct: 42, hPct: 68, fit: "cover", borderRadiusPx: 14, boxShadow: "medium" }),
        el("text", 2, { xPct: 53, yPct: 22, wPct: 40, hPct: 16, text: "Event Highlight", fontSizePx: 44, fontWeight: 800, align: "left" }),
        el("text", 3, { xPct: 53, yPct: 40, wPct: 40, hPct: 38, text: "Share event dates, location, and registration details.", fontSizePx: 28, fontWeight: 500, color: "#cbd5e1", align: "left", verticalAlign: "top" }),
      ],
      notes: "",
    }),
  },
  {
    id: "lower-third",
    name: "Lower Third",
    description: "Broadcast overlay bar at bottom",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `L3 ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("shape", 1, { shapeKind: "rounded", xPct: 6, yPct: 74, wPct: 88, hPct: 18, fillColor: "rgba(10, 14, 24, 0.84)", strokeColor: "rgba(251, 191, 36, 0.45)", strokeWidthPx: 2, backdropBlurPx: 14 }),
        el("text", 2, { xPct: 9, yPct: 75, wPct: 82, hPct: 9, text: "Presenter Name", fontSizePx: 34, fontWeight: 800, align: "left", paddingPx: 4 }),
        el("text", 3, { xPct: 9, yPct: 83, wPct: 82, hPct: 7, text: "Sunday Service", fontSizePx: 22, fontWeight: 500, color: "#fbbf24", align: "left", paddingPx: 4 }),
      ],
      notes: "",
    }),
  },
  {
    id: "countdown-cover",
    name: "Countdown Cover",
    description: "Pre-service timer + QR welcome",
    build: (index) => ({
      id: `s-${Date.now().toString(36)}-${index}`,
      label: `Countdown ${index}`,
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
      elements: [
        el("text", 1, { xPct: 15, yPct: 22, wPct: 70, hPct: 12, text: "SERVICE STARTS IN", fontSizePx: 28, fontWeight: 700, letterSpacingEm: 0.14, color: "#fde68a", align: "center" }),
        el("timer", 2, { xPct: 20, yPct: 35, wPct: 60, hPct: 26, fontSizePx: 112, fontWeight: 800, timerMode: "countdown", timerDurationSec: 300, timerFormat: "mm:ss", timerEndText: "Welcome!" }),
        el("qrCode", 3, { xPct: 79, yPct: 62, wPct: 15, hPct: 27, qrValue: "https://example.org", qrCaption: "Connect Card" }),
      ],
      notes: "",
    }),
  },
];
