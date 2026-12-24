import type { ScreenLayout, StageWidget, WidgetKind } from "./layoutTypes";
import type { OutputScreen, ScreenRole } from "./types";

export const WIDGET_CATALOG: Array<{ kind: WidgetKind; label: string; desc: string }> = [
  { kind: "currentSlide", label: "Current Slide", desc: "Lirik / ayat aktif di layar" },
  { kind: "nextSlide", label: "Next Slide", desc: "Preview bait atau slide berikutnya" },
  { kind: "clock", label: "Clock & Date", desc: "Jam digital 12/24 jam + tanggal" },
  { kind: "timer", label: "Countdown Timer", desc: "Timer khotbah dengan warna warning" },
  { kind: "alert", label: "Stage Alert", desc: "Banner pesan operator ke panggung" },
  { kind: "schedule", label: "Rundown Schedule", desc: "Daftar acara / lagu berikutnya" },
  { kind: "status", label: "Live & Media Status", desc: "Mode FOH, BGM aktif & sisa video" },
  { kind: "notes", label: "Stage / Music Notes", desc: "Nada dasar / catatan lagu / crew" },
];

export function createWidget(
  kind: WidgetKind,
  overrides: Partial<StageWidget> = {},
): StageWidget {
  const defaults = WIDGET_CATALOG.find((w) => w.kind === kind);
  return {
    id: overrides.id ?? `${kind}-${Math.random().toString(36).slice(2, 6)}`,
    kind,
    label: overrides.label ?? defaults?.label ?? kind,
    visible: overrides.visible ?? true,
    xPct: overrides.xPct ?? 4,
    yPct: overrides.yPct ?? 4,
    wPct: overrides.wPct ?? 40,
    hPct: overrides.hPct ?? 20,
    fontSizePx: overrides.fontSizePx ?? 32,
    fontWeight: overrides.fontWeight ?? 600,
    textColor: overrides.textColor ?? "#f8fafc",
    accentColor: overrides.accentColor ?? "#93c5fd",
    bgColor: overrides.bgColor ?? "#0e1015",
    bgOpacity: overrides.bgOpacity ?? 0.92,
    borderColor: overrides.borderColor ?? "#232732",
    borderWidthPx: overrides.borderWidthPx ?? 1,
    borderRadiusPx: overrides.borderRadiusPx ?? 8,
    paddingPx: overrides.paddingPx ?? 14,
    alignH: overrides.alignH ?? "left",
    alignV: overrides.alignV ?? "top",
    showSectionTag: overrides.showSectionTag ?? true,
    maxLines: overrides.maxLines ?? 0,
    autoFit: overrides.autoFit ?? (kind === "currentSlide"),
    use24h: overrides.use24h ?? true,
    showSeconds: overrides.showSeconds ?? true,
    showDate: overrides.showDate ?? false,
    timerWarnSec: overrides.timerWarnSec ?? 120,
    warnColor: overrides.warnColor ?? "#fbbf24",
    expiredColor: overrides.expiredColor ?? "#f87171",
    maxItems: overrides.maxItems ?? 6,
    hideOnBlackout: overrides.hideOnBlackout ?? false,
  };
}

export function buildPresetLayout(presetId: string): ScreenLayout {
  if (presetId === "preacher") {
    return {
      presetId: "preacher",
      bgColor: "#000000",
      safeTopPct: 1, safeRightPct: 2, safeBottomPct: 1, safeLeftPct: 2,
      lowerThirdBgOpacity: 0.82, lowerThirdRadiusPx: 10, obsShadowPx: 3,
      widgets: [
        createWidget("clock", { id: "clk", xPct: 2, yPct: 2, wPct: 32, hPct: 10, fontSizePx: 34, fontWeight: 700, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignV: "center" }),
        createWidget("status", { id: "sts", xPct: 36, yPct: 2, wPct: 62, hPct: 10, fontSizePx: 16, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "right", alignV: "center" }),
        createWidget("timer", { id: "tmr", label: "Sermon Timer", xPct: 6, yPct: 14, wPct: 88, hPct: 48, fontSizePx: 132, fontWeight: 700, alignH: "center", alignV: "center", timerWarnSec: 180 }),
        createWidget("currentSlide", { id: "cur", label: "Live Verse / Point", xPct: 2, yPct: 65, wPct: 96, hPct: 32, fontSizePx: 32, autoFit: true, alignV: "center" }),
        createWidget("alert", { id: "alt", xPct: 2, yPct: 2, wPct: 96, hPct: 8, fontSizePx: 20, fontWeight: 700, paddingPx: 6, borderRadiusPx: 6, textColor: "#fff1f2", bgColor: "#991b1b", bgOpacity: 0.96, borderColor: "#f87171", borderWidthPx: 1, alignH: "center", alignV: "center" }),
      ],
    };
  }
  if (presetId === "backstage") {
    return {
      presetId: "backstage",
      bgColor: "#07080b",
      safeTopPct: 1, safeRightPct: 1.5, safeBottomPct: 1, safeLeftPct: 1.5,
      lowerThirdBgOpacity: 0.82, lowerThirdRadiusPx: 10, obsShadowPx: 3,
      widgets: [
        createWidget("status", { id: "sts", xPct: 1.5, yPct: 1.5, wPct: 52, hPct: 6.5, fontSizePx: 15, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignV: "center" }),
        createWidget("timer", { id: "tmr", xPct: 55, yPct: 1.5, wPct: 22, hPct: 6.5, fontSizePx: 22, fontWeight: 700, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "center", alignV: "center" }),
        createWidget("clock", { id: "clk", xPct: 78.5, yPct: 1.5, wPct: 20, hPct: 6.5, fontSizePx: 24, fontWeight: 700, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "right", alignV: "center" }),
        createWidget("currentSlide", { id: "cur", label: "On Stage Now", xPct: 1.5, yPct: 9.5, wPct: 57, hPct: 89, fontSizePx: 42, autoFit: true, borderColor: "#e5484d", alignV: "center" }),
        createWidget("schedule", { id: "sch", label: "Up Next", xPct: 60, yPct: 9.5, wPct: 38.5, hPct: 89, fontSizePx: 18, maxItems: 7 }),
        createWidget("alert", { id: "alt", xPct: 1.5, yPct: 1.5, wPct: 97, hPct: 6.5, fontSizePx: 19, fontWeight: 700, paddingPx: 6, borderRadiusPx: 6, textColor: "#fff1f2", bgColor: "#991b1b", bgOpacity: 0.96, borderColor: "#f87171", borderWidthPx: 1, alignH: "center", alignV: "center" }),
      ],
    };
  }
  if (presetId === "musician") {
    return {
      presetId: "musician",
      bgColor: "#050608",
      safeTopPct: 1, safeRightPct: 1.5, safeBottomPct: 1, safeLeftPct: 1.5,
      lowerThirdBgOpacity: 0.82, lowerThirdRadiusPx: 10, obsShadowPx: 3,
      widgets: [
        createWidget("status", { id: "sts", xPct: 1.5, yPct: 1.5, wPct: 52, hPct: 6.5, fontSizePx: 15, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignV: "center" }),
        createWidget("timer", { id: "tmr", xPct: 55, yPct: 1.5, wPct: 22, hPct: 6.5, fontSizePx: 22, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "center", alignV: "center" }),
        createWidget("clock", { id: "clk", xPct: 78.5, yPct: 1.5, wPct: 20, hPct: 6.5, fontSizePx: 24, fontWeight: 700, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "right", alignV: "center" }),
        createWidget("currentSlide", { id: "cur", xPct: 1.5, yPct: 9.5, wPct: 67, hPct: 58, fontSizePx: 48, fontWeight: 700, autoFit: true, borderColor: "#3b82f6", alignV: "center" }),
        createWidget("notes", { id: "not", label: "Song Key / Notes", xPct: 70, yPct: 9.5, wPct: 28.5, hPct: 58, fontSizePx: 24, textColor: "#fde68a", accentColor: "#f59e0b" }),
        createWidget("nextSlide", { id: "nxt", xPct: 1.5, yPct: 69, wPct: 97, hPct: 29.5, fontSizePx: 28, fontWeight: 500, autoFit: true, textColor: "#cbd5e1", alignV: "center" }),
        createWidget("alert", { id: "alt", xPct: 1.5, yPct: 1.5, wPct: 97, hPct: 6.5, fontSizePx: 19, fontWeight: 700, paddingPx: 6, borderRadiusPx: 6, textColor: "#fff1f2", bgColor: "#991b1b", bgOpacity: 0.96, borderColor: "#f87171", borderWidthPx: 1, alignH: "center", alignV: "center" }),
      ],
    };
  }
  if (presetId === "obs") {
    return {
      presetId: "obs",
      bgColor: "transparent",
      safeTopPct: 3, safeRightPct: 5, safeBottomPct: 3.5, safeLeftPct: 5,
      lowerThirdBgOpacity: 0.0, lowerThirdRadiusPx: 10, obsShadowPx: 3, lowerThirdOutlinePx: 4,
      widgets: [
        createWidget("clock", { id: "clk", visible: false, xPct: 78, yPct: 3, wPct: 19, hPct: 8, fontSizePx: 24, alignH: "right", alignV: "center", bgOpacity: 0.65 }),
        createWidget("timer", { id: "tmr", visible: false, xPct: 3, yPct: 3, wPct: 20, hPct: 8, fontSizePx: 24, alignH: "center", alignV: "center", bgOpacity: 0.65 }),
        createWidget("status", { id: "sts", visible: false, xPct: 25, yPct: 3, wPct: 48, hPct: 8, fontSizePx: 16, alignV: "center", bgOpacity: 0.65 }),
      ],
    };
  }
  if (presetId === "main") {
    return {
      presetId: "main",
      bgColor: "#000000",
      safeTopPct: 0, safeRightPct: 0, safeBottomPct: 0, safeLeftPct: 0,
      lowerThirdBgOpacity: 0.82, lowerThirdRadiusPx: 10, obsShadowPx: 3,
      widgets: [],
    };
  }
  return {
    presetId: "singer",
    bgColor: "#07080b",
    safeTopPct: 1, safeRightPct: 1.5, safeBottomPct: 1, safeLeftPct: 1.5,
    lowerThirdBgOpacity: 0.82, lowerThirdRadiusPx: 10, obsShadowPx: 3,
    widgets: [
      createWidget("status", { id: "sts", xPct: 1.5, yPct: 1.5, wPct: 52, hPct: 6.5, fontSizePx: 15, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignV: "center" }),
      createWidget("timer", { id: "tmr", xPct: 55, yPct: 1.5, wPct: 22, hPct: 6.5, fontSizePx: 22, fontWeight: 700, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "center", alignV: "center" }),
      createWidget("clock", { id: "clk", xPct: 78.5, yPct: 1.5, wPct: 20, hPct: 6.5, fontSizePx: 24, fontWeight: 700, paddingPx: 6, bgOpacity: 0.45, borderWidthPx: 0, alignH: "right", alignV: "center" }),
      createWidget("currentSlide", { id: "cur", xPct: 1.5, yPct: 9.5, wPct: 97, hPct: 58, fontSizePx: 56, fontWeight: 700, autoFit: true, paddingPx: 12, bgOpacity: 0.6, borderColor: "#e5484d", alignH: "center", alignV: "center" }),
      createWidget("nextSlide", { id: "nxt", xPct: 1.5, yPct: 69, wPct: 97, hPct: 29.5, fontSizePx: 30, fontWeight: 500, autoFit: true, paddingPx: 10, bgOpacity: 0.6, textColor: "#cbd5e1", alignH: "center", alignV: "center" }),
      createWidget("alert", { id: "alt", xPct: 1.5, yPct: 1.5, wPct: 97, hPct: 6.5, fontSizePx: 19, fontWeight: 700, paddingPx: 6, borderRadiusPx: 6, textColor: "#fff1f2", bgColor: "#991b1b", bgOpacity: 0.96, borderColor: "#f87171", borderWidthPx: 1, alignH: "center", alignV: "center" }),
      createWidget("notes", { id: "not", visible: false, label: "Song Key / Notes", xPct: 70, yPct: 69, wPct: 28.5, hPct: 29.5, fontSizePx: 22, textColor: "#fde68a", accentColor: "#f59e0b" }),
    ],
  };
}

export function roleDefaultPresetId(role: ScreenRole): string {
  if (role === "main") return "main";
  if (role === "backstage") return "backstage";
  if (role === "obs") return "obs";
  return "singer";
}

export function resolveScreenLayout(screen: OutputScreen): ScreenLayout {
  const base = screen.layout ? cloneLayout(screen.layout) : buildPresetLayout(roleDefaultPresetId(screen.role));
  return {
    ...base,
    lowerThirdAutoFit: base.lowerThirdAutoFit ?? true,
    lowerThirdMaxHeightPct: base.lowerThirdMaxHeightPct ?? 24,
    lowerThirdCompactLines: base.lowerThirdCompactLines ?? false,
    lowerThirdCleanSubtitle: base.lowerThirdCleanSubtitle ?? true,
    lowerThirdOutlinePx: base.lowerThirdOutlinePx ?? 4,
  };
}

export function cloneLayout(layout: ScreenLayout): ScreenLayout {
  return JSON.parse(JSON.stringify(layout)) as ScreenLayout;
}
