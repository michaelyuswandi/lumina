import { fitCanvasLowerThird, formatLowerThirdText, resolveObsTypography } from "./lowerThirdFit";
import type { ResolvedRenderStyle } from "./style";
import type { OutputScreen, PresentationItem } from "./types";
import type { ScreenLayout } from "./types";

const NDI_W = 1920;
const NDI_H = 1080;

function drawRoundedRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  const rr = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + rr, y);
  ctx.arcTo(x + w, y, x + w, y + h, rr);
  ctx.arcTo(x + w, y + h, x, y + h, rr);
  ctx.arcTo(x, y + h, x, y, rr);
  ctx.arcTo(x, y, x + w, y, rr);
  ctx.closePath();
}

export function drawNdiLyricText(
  ctx: CanvasRenderingContext2D,
  screen: OutputScreen,
  layout: ScreenLayout,
  liveItem: PresentationItem | null,
  resolved: ResolvedRenderStyle,
  cleanText: string,
): void {
  const cleanSub = Boolean(screen.obsLowerThird && (layout.lowerThirdCleanSubtitle ?? true));
  const typo = resolveObsTypography(cleanSub, (screen.fontScalePct || 100) / 100, layout.obsShadowPx, resolved, 1080);
  const formatted = screen.obsLowerThird
    ? formatLowerThirdText(cleanText, Boolean(layout.lowerThirdCompactLines))
    : cleanText;
  const text = typo.uppercase ? formatted.toUpperCase() : formatted;
  const padX = Math.round(NDI_W * 0.04);
  const maxW = NDI_W - padX * 2 - 48;
  const barPadY = 20;
  const hasRef = Boolean(liveItem?.title && liveItem.kind === "scripture");
  const maxH = Math.round((NDI_H * (layout.lowerThirdMaxHeightPct ?? 24)) / 100);
  const fit = fitCanvasLowerThird(ctx, text, {
    baseFontPx: typo.baseFontPx,
    minFontPx: 18,
    fontWeight: typo.fontWeight,
    fontCss: typo.fontCss,
    maxWidthPx: maxW,
    maxHeightPx: maxH,
    barPadY,
    hasRef,
    autoFit: Boolean(screen.obsLowerThird && (layout.lowerThirdAutoFit ?? true)),
  });
  const bottomMargin = Math.round((NDI_H * (layout.safeBottomPct || 4)) / 100);
  const drawnH = screen.obsLowerThird ? maxH : fit.totalH;
  const boxY = screen.obsLowerThird ? NDI_H - bottomMargin - drawnH : Math.round((NDI_H - drawnH) / 2);
  const bgOpacity = Math.max(0, Math.min(1, layout.lowerThirdBgOpacity ?? 0));
  const outlinePx = Math.max(0, layout.lowerThirdOutlinePx ?? 4);
  if (screen.obsLowerThird && bgOpacity > 0.01) {
    drawRoundedRect(ctx, padX, boxY, NDI_W - padX * 2, drawnH, Math.round((layout.lowerThirdRadiusPx || 12) * 1.5));
    ctx.fillStyle = `rgba(8, 10, 15, ${bgOpacity})`;
    ctx.fill();
    ctx.strokeStyle = `rgba(255, 255, 255, ${Math.min(0.16, bgOpacity * 0.22)})`;
    ctx.lineWidth = 2;
    ctx.stroke();
  }
  ctx.textAlign = "center";
  ctx.textBaseline = "top";
  ctx.lineJoin = "round";
  ctx.miterLimit = 2;
  ctx.shadowColor = "rgba(0, 0, 0, 0.94)";
  ctx.shadowBlur = Math.max(10, (layout.obsShadowPx || 3) * 5);
  ctx.shadowOffsetY = 3;
  const contentH = fit.refH + fit.lines.length * fit.lineH;
  let cursorY = screen.obsLowerThird ? Math.round(boxY + Math.max(12, (drawnH - contentH) / 2)) : boxY + barPadY;
  if (hasRef && liveItem) {
    ctx.font = `700 ${Math.round(fit.fontPx * 0.48)}px ${typo.fontCss}`;
    if (outlinePx > 0) {
      ctx.lineWidth = Math.max(2, outlinePx * 0.9);
      ctx.strokeStyle = "rgba(0, 0, 0, 0.92)";
      ctx.strokeText(liveItem.title.toUpperCase(), NDI_W / 2, cursorY);
    }
    ctx.fillStyle = "#93c5fd";
    ctx.fillText(liveItem.title.toUpperCase(), NDI_W / 2, cursorY);
    cursorY += fit.refH;
  }
  ctx.font = `${typo.fontWeight} ${fit.fontPx}px ${typo.fontCss}`;
  for (const line of fit.lines) {
    if (outlinePx > 0) {
      ctx.lineWidth = outlinePx * 1.75;
      ctx.strokeStyle = "rgba(0, 0, 0, 0.94)";
      ctx.strokeText(line, NDI_W / 2, cursorY);
    }
    ctx.fillStyle = typo.textColor;
    ctx.fillText(line, NDI_W / 2, cursorY);
    cursorY += fit.lineH;
  }
  ctx.shadowColor = "transparent";
}
