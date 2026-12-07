import { fontStack, mediaUrl, thumbUrl } from "./ipc";
import { qrToSvgPath } from "./qrcode";
import { isPolygonShape, tracePolygonOnCanvas } from "./shapeSvg";
import type { SlideElement } from "./types";

const NDI_W = 1920;
const NDI_H = 1080;

function formatListText(el: SlideElement): string {
  let raw = el.text ?? "";
  if (el.listStyle && el.listStyle !== "none") {
    raw = raw.split("\n").map((l, i) => (!l.trim() ? l : el.listStyle === "numbered" ? `${i + 1}. ${l}` : `• ${l}`)).join("\n");
  }
  if (el.textTransform === "uppercase") raw = raw.toUpperCase();
  else if (el.textTransform === "capitalize") raw = raw.replace(/\b\w/g, (c) => c.toUpperCase());
  return raw;
}

function drawRounded(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  const rr = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + rr, y);
  ctx.arcTo(x + w, y, x + w, y + h, rr);
  ctx.arcTo(x + w, y + h, x, y + h, rr);
  ctx.arcTo(x, y + h, x, y, rr);
  ctx.arcTo(x, y, x + w, y, rr);
  ctx.closePath();
}

function resolveCanvasFill(
  ctx: CanvasRenderingContext2D,
  solid: string,
  gradient: string | null | undefined,
  x: number, y: number, w: number, h: number,
): string | CanvasGradient {
  if (gradient && gradient.startsWith("linear-gradient(")) {
    const stops = gradient.match(/#[0-9a-fA-F]{3,8}|rgba?\([^)]+\)/g);
    if (stops && stops.length >= 2) {
      const g = ctx.createLinearGradient(x, y, x + w, y + h);
      stops.forEach((c, idx) => g.addColorStop(idx / (stops.length - 1), c));
      return g;
    }
  }
  return solid;
}

function applyBoxShadow(ctx: CanvasRenderingContext2D, shadow: SlideElement["boxShadow"]) {
  if (!shadow || shadow === "none") return;
  ctx.shadowColor = shadow === "dramatic" ? "rgba(0,0,0,0.78)" : shadow === "medium" ? "rgba(0,0,0,0.55)" : "rgba(0,0,0,0.35)";
  ctx.shadowBlur = shadow === "dramatic" ? 48 : shadow === "medium" ? 28 : 18;
  ctx.shadowOffsetY = shadow === "dramatic" ? 18 : 10;
}

function formatNdiTimer(el: SlideElement, phaseMs: number): string {
  const mode = el.timerMode ?? "countdown";
  const fmt = el.timerFormat ?? "mm:ss";
  const now = new Date();
  if (mode === "clock") {
    const h24 = now.getHours(), m = String(now.getMinutes()).padStart(2, "0"), s = String(now.getSeconds()).padStart(2, "0");
    if (fmt === "clock12") return `${h24 % 12 || 12}:${m} ${h24 >= 12 ? "PM" : "AM"}`;
    return fmt === "hh:mm:ss" ? `${String(h24).padStart(2, "0")}:${m}:${s}` : `${String(h24).padStart(2, "0")}:${m}`;
  }
  let remSec = el.timerDurationSec ?? 300;
  if (mode === "targetTime" && el.timerTargetHhmm) {
    const [hh, mm] = el.timerTargetHhmm.split(":").map(Number);
    if (!Number.isNaN(hh) && !Number.isNaN(mm)) {
      const t = new Date(now.getTime());
      t.setHours(hh, mm, 0, 0);
      remSec = Math.max(0, Math.floor((t.getTime() - now.getTime()) / 1000));
    }
  } else {
    remSec = Math.max(0, remSec - Math.floor(phaseMs / 1000));
  }
  if (remSec <= 0 && el.timerEndText?.trim()) return el.timerEndText;
  const hrs = Math.floor(remSec / 3600), mins = Math.floor((remSec % 3600) / 60), secs = remSec % 60;
  if (fmt === "hh:mm:ss" || hrs > 0) return `${String(hrs).padStart(2, "0")}:${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

export async function drawSlideElementsOnCanvas(
  ctx: CanvasRenderingContext2D,
  elements: SlideElement[],
  revealStep: number,
  loadImage: (url: string) => Promise<HTMLImageElement | null>,
  phaseMs = 0,
): Promise<void> {
  const visible = [...elements]
    .filter((el) => !el.hidden && (el.motion?.revealStep ?? 0) <= revealStep)
    .sort((a, b) => (a.zIndex ?? 0) - (b.zIndex ?? 0));

  for (const el of visible) {
    const x = (el.xPct / 100) * NDI_W, y = (el.yPct / 100) * NDI_H;
    const w = (el.wPct / 100) * NDI_W, h = (el.hPct / 100) * NDI_H;
    ctx.save();
    ctx.globalAlpha = Math.max(0, Math.min(1, el.opacity ?? 1));
    if (el.rotationDeg) {
      ctx.translate(x + w / 2, y + h / 2);
      ctx.rotate((el.rotationDeg * Math.PI) / 180);
      ctx.translate(-(x + w / 2), -(y + h / 2));
    }

    if (el.kind === "shape") {
      if (el.shapeKind === "line") {
        ctx.fillStyle = el.strokeColor ?? el.fillColor;
        ctx.fillRect(x, y, w, Math.max(3, (el.strokeWidthPx || 4) * 1.5));
      } else {
        applyBoxShadow(ctx, el.boxShadow);
        if (isPolygonShape(el.shapeKind)) tracePolygonOnCanvas(ctx, el.shapeKind, x, y, w, h);
        else {
          const radius = el.shapeKind === "circle" ? Math.min(w, h) / 2 : el.shapeKind === "pill" ? 999 : el.shapeKind === "rect" ? 0 : (el.borderRadiusPx ?? 12) * 1.5;
          drawRounded(ctx, x, y, w, h, radius);
        }
        ctx.fillStyle = resolveCanvasFill(ctx, el.fillColor, el.fillGradient, x, y, w, h);
        ctx.fill();
        ctx.shadowColor = "transparent";
        if (el.strokeColor && el.strokeWidthPx > 0) { ctx.strokeStyle = el.strokeColor; ctx.lineWidth = el.strokeWidthPx * 1.5; ctx.stroke(); }
      }
    } else if ((el.kind === "image" || el.kind === "video") && el.mediaId) {
      const url = el.kind === "video" ? thumbUrl(el.mediaId) : mediaUrl(el.mediaId);
      if (url) {
        const img = await loadImage(url);
        if (img && img.naturalWidth > 0) {
          applyBoxShadow(ctx, el.boxShadow);
          if ((el.borderRadiusPx ?? 0) > 0) { drawRounded(ctx, x, y, w, h, el.borderRadiusPx * 1.5); ctx.clip(); }
          const b = el.imgBrightness ?? 1, c = el.imgContrast ?? 1, s = el.imgSaturate ?? 1, bl = el.imgBlurPx ?? 0;
          if (b !== 1 || c !== 1 || s !== 1 || bl !== 0) ctx.filter = `brightness(${b}) contrast(${c}) saturate(${s}) blur(${Math.round(bl * 1.5)}px)`;
          const scale = el.fit === "cover" ? Math.max(w / img.naturalWidth, h / img.naturalHeight) : Math.min(w / img.naturalWidth, h / img.naturalHeight);
          const dw = img.naturalWidth * scale, dh = img.naturalHeight * scale;
          ctx.drawImage(img, x + (w - dw) / 2, y + (h - dh) / 2, dw, dh);
        }
      }
    } else if (el.kind === "qrCode") {
      applyBoxShadow(ctx, "soft");
      drawRounded(ctx, x, y, w, h, (el.borderRadiusPx ?? 12) * 1.5);
      ctx.fillStyle = el.qrBgColor ?? "#ffffff";
      ctx.fill();
      ctx.shadowColor = "transparent";
      const qr = qrToSvgPath(el.qrValue?.trim() || "https://example.org");
      if (qr) {
        const pad = (el.paddingPx ?? 10) * 1.5, capH = el.qrCaption?.trim() ? 32 : 0;
        const side = Math.max(20, Math.min(w - pad * 2, h - pad * 2 - capH));
        const ox = x + (w - side) / 2, oy = y + (h - capH - side) / 2, sc = side / qr.size;
        ctx.save(); ctx.translate(ox, oy); ctx.scale(sc, sc);
        ctx.fillStyle = el.qrFgColor ?? "#111827"; ctx.fill(new Path2D(qr.path));
        ctx.restore();
        if (el.qrCaption?.trim()) {
          ctx.fillStyle = el.qrFgColor ?? "#111827"; ctx.font = `700 22px ${fontStack("system")}`;
          ctx.textAlign = "center"; ctx.textBaseline = "bottom";
          ctx.fillText(el.qrCaption, x + w / 2, y + h - pad / 2, w - pad);
        }
      }
    } else if (el.kind === "text" || el.kind === "timer") {
      const txt = el.kind === "timer" ? formatNdiTimer(el, phaseMs) : formatListText(el);
      if (txt.trim()) {
        const pad = (el.paddingPx ?? 12) * 1.5;
        if (el.fillGradient || el.bgColor) {
          applyBoxShadow(ctx, el.boxShadow);
          drawRounded(ctx, x, y, w, h, (el.borderRadiusPx ?? 10) * 1.5);
          ctx.fillStyle = resolveCanvasFill(ctx, el.bgColor ?? "rgba(15,23,42,0.72)", el.fillGradient, x, y, w, h);
          ctx.fill();
          ctx.shadowColor = "transparent";
        }
        ctx.beginPath(); ctx.rect(x, y, w, h); ctx.clip();
        const fontPx = Math.round((el.fontSizePx || 44) * 1.5);
        ctx.font = `${el.italic ? "italic " : ""}${el.fontWeight || 600} ${fontPx}px ${fontStack(el.fontFamily)}`;
        if ("letterSpacing" in ctx && el.letterSpacingEm) (ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = `${el.letterSpacingEm}em`;
        ctx.fillStyle = el.color || "#ffffff"; ctx.textAlign = el.align; ctx.textBaseline = "top";
        if (el.textShadowEnabled !== false) { ctx.shadowColor = el.textShadowColor ?? "rgba(0,0,0,0.85)"; ctx.shadowBlur = el.textShadowBlur ?? 12; ctx.shadowOffsetY = 3; }
        const lines = txt.split("\n"), lineH = Math.round(fontPx * (el.lineHeight ?? 1.24)), totalH = lines.length * lineH;
        const t = (phaseMs % 14000) / 14000;
        const scrollYOffset = el.scrollDir === "up" ? (0.55 - t * 1.2) * h : 0;
        const scrollXOffset = el.scrollDir === "left" ? (0.65 - t * 1.5) * w : 0;
        const vBase = el.verticalAlign === "top" ? y + pad : el.verticalAlign === "bottom" ? y + Math.max(pad, h - pad - totalH) : y + Math.max(pad, (h - totalH) / 2);
        let curY = vBase + scrollYOffset;
        const textX = (el.align === "left" ? x + pad : el.align === "right" ? x + w - pad : x + w / 2) + scrollXOffset;
        const maxLineW = Math.max(40, w - pad * 2);
        for (const ln of lines) {
          if (el.textOutlinePx && el.textOutlinePx > 0) { ctx.strokeStyle = el.textOutlineColor ?? "#000000"; ctx.lineWidth = el.textOutlinePx * 1.5; ctx.strokeText(ln, textX, curY, maxLineW); }
          if (el.scrollDir === "left") ctx.fillText(ln, textX, curY);
          else ctx.fillText(ln, textX, curY, maxLineW);
          if (el.underline && ln.trim()) {
            const mw = Math.min(maxLineW, ctx.measureText(ln).width);
            const ux = el.align === "left" ? textX : el.align === "right" ? textX - mw : textX - mw / 2;
            ctx.fillRect(ux, curY + fontPx * 1.04, mw, Math.max(2, Math.round(fontPx * 0.06)));
          }
          curY += lineH;
        }
      }
    }
    ctx.restore();
  }
}
