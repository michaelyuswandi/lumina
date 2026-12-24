import type { HorizontalAlign, TextAlignMode } from "./types";

export type ScreenContentMode = "full" | "lyricsBg" | "mediaOnly" | "bgOnly";
export interface SliceRegion { xPct: number; yPct: number; wPct: number; hPct: number; }

export type WidgetKind =
  | "currentSlide"
  | "nextSlide"
  | "clock"
  | "timer"
  | "alert"
  | "schedule"
  | "status"
  | "notes";

export interface StageWidget {
  id: string;
  kind: WidgetKind;
  label: string;
  visible: boolean;
  xPct: number;
  yPct: number;
  wPct: number;
  hPct: number;
  fontSizePx: number;
  fontWeight: number;
  textColor: string;
  accentColor: string;
  bgColor: string;
  bgOpacity: number;
  borderColor: string;
  borderWidthPx: number;
  borderRadiusPx: number;
  paddingPx: number;
  alignH: HorizontalAlign;
  alignV: TextAlignMode;
  showSectionTag: boolean;
  maxLines: number;
  autoFit?: boolean;
  use24h: boolean;
  showSeconds: boolean;
  showDate: boolean;
  timerWarnSec: number;
  warnColor: string;
  expiredColor: string;
  maxItems: number;
  hideOnBlackout: boolean;
}

export interface ScreenLayout {
  presetId: string;
  bgColor: string;
  safeTopPct: number;
  safeRightPct: number;
  safeBottomPct: number;
  safeLeftPct: number;
  lowerThirdBgOpacity: number;
  lowerThirdRadiusPx: number;
  obsShadowPx: number;
  lowerThirdAutoFit?: boolean;
  lowerThirdMaxHeightPct?: number;
  lowerThirdCompactLines?: boolean;
  lowerThirdCleanSubtitle?: boolean;
  lowerThirdOutlinePx?: number;
  widgets: StageWidget[];
}
