import { api, findLogoAsset, isTauriRuntime, isVideoAsset, mediaUrl, versionedMediaUrl } from "./ipc";
import { fitCanvasLowerThird, formatLowerThirdText, resolveObsTypography } from "./lowerThirdFit";
import { drawSlideElementsOnCanvas } from "./ndiElements";
import { drawVisiblePropsOnCanvas, propsNeedNdiPump } from "./ndiProps";
import { resolveVisiblePropsForScreen } from "./propRouting";
import { resolveScreenLayout } from "./stagePresets";
import { resolveItemStyle, stripSectionTag } from "./style";
import { isSlideSentToStream, type OutputScreen, type ProjectionSnapshot } from "./types";

const NDI_W = 1920;
const NDI_H = 1080;

let sharedCanvas: HTMLCanvasElement | null = null;
const lastKeyByScreen = new Map<string, string>();
const slideStartByScreen = new Map<string, { key: string; startedAt: number }>();
const imgCache = new Map<string, HTMLImageElement>();
const videoCache = new Map<string, HTMLVideoElement>();
let latestSnapshot: ProjectionSnapshot | null = null;
let pumpTimer: ReturnType<typeof setInterval> | null = null;
let pumpBusy = false;

function getCanvas(): { canvas: HTMLCanvasElement; ctx: CanvasRenderingContext2D } | null {
  if (typeof document === "undefined") return null;
  if (!sharedCanvas) {
    sharedCanvas = document.createElement("canvas");
    sharedCanvas.width = NDI_W;
    sharedCanvas.height = NDI_H;
  }
  const ctx = sharedCanvas.getContext("2d", { willReadFrequently: true });
  return ctx ? { canvas: sharedCanvas, ctx } : null;
}

function loadImage(url: string): Promise<HTMLImageElement | null> {
  const cached = imgCache.get(url);
  if (cached && cached.complete && cached.naturalWidth > 0) return Promise.resolve(cached);
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => {
      if (imgCache.size > 24) {
        const first = imgCache.keys().next().value;
        if (first) imgCache.delete(first);
      }
      imgCache.set(url, img);
      resolve(img);
    };
    img.onerror = () => resolve(null);
    img.src = url;
  });
}

function getBgVideo(url: string): HTMLVideoElement | null {
  if (typeof document === "undefined") return null;
  let vid = videoCache.get(url);
  if (!vid) {
    if (videoCache.size > 6) {
      const first = videoCache.keys().next().value;
      if (first) { videoCache.get(first)?.pause(); videoCache.delete(first); }
    }
    vid = document.createElement("video");
    vid.crossOrigin = "anonymous";
    vid.muted = true;
    vid.loop = true;
    vid.playsInline = true;
    vid.src = url;
    void vid.play().catch(() => {});
    videoCache.set(url, vid);
  }
  return vid.readyState >= 2 ? vid : null;
}

function drawRoundedRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  const rr = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + rr, y);
  ctx.arcTo(x + w, y, x + w, y + h, rr);
  ctx.arcTo(x + w, y + h, x, y + h, rr);
  ctx.arcTo(x, y + h, x, y, rr);
  ctx.arcTo(x, y, x + w, y, rr);
  ctx.closePath();
}

function drawContain(ctx: CanvasRenderingContext2D, src: HTMLImageElement | HTMLVideoElement, natW: number, natH: number, maxW: number, maxH: number, fillBlack: boolean) {
  if (fillBlack) { ctx.fillStyle = "#000000"; ctx.fillRect(0, 0, NDI_W, NDI_H); }
  if (!natW || !natH) return;
  const scale = Math.min(maxW / natW, maxH / natH);
  const dw = natW * scale, dh = natH * scale;
  ctx.drawImage(src, (NDI_W - dw) / 2, (NDI_H - dh) / 2, dw, dh);
}

function drawPresetBackground(ctx: CanvasRenderingContext2D, preset: string) {
  if (preset.startsWith("#") || preset.startsWith("rgb")) {
    ctx.fillStyle = preset;
    ctx.fillRect(0, 0, NDI_W, NDI_H);
    return;
  }
  if (preset.startsWith("linear-gradient(")) {
    const stops = preset.match(/#[0-9a-fA-F]{3,8}|rgba?\([^)]+\)/g);
    if (stops && stops.length >= 2) {
      const g = ctx.createLinearGradient(0, 0, NDI_W, NDI_H);
      stops.forEach((c, idx) => g.addColorStop(idx / (stops.length - 1), c));
      ctx.fillStyle = g;
      ctx.fillRect(0, 0, NDI_W, NDI_H);
      return;
    }
  }
  const grad = ctx.createRadialGradient(NDI_W * 0.65, NDI_H * 0.25, 60, NDI_W * 0.5, NDI_H * 0.5, NDI_W * 0.85);
  if (preset.includes("gold") || preset.includes("bokeh")) { grad.addColorStop(0, "#78350f"); grad.addColorStop(1, "#090b10"); }
  else if (preset.includes("nebula") || preset.includes("violet")) { grad.addColorStop(0, "#4c1d95"); grad.addColorStop(1, "#070912"); }
  else { grad.addColorStop(0, "#1e3a8a"); grad.addColorStop(1, "#070a12"); }
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, NDI_W, NDI_H);
}

async function renderScreenToNdi(snapshot: ProjectionSnapshot, screen: OutputScreen, phaseMs = 0): Promise<void> {
  const target = getCanvas();
  if (!target) return;
  const { ctx } = target;

  const liveItem = snapshot.live.item;
  const liveSlide = liveItem ? (liveItem.slides[snapshot.live.slideIndex] ?? null) : null;
  const mode = screen.followOverrides ? snapshot.overrideMode : "live";
  const allowStream = screen.role === "main" || isSlideSentToStream(liveItem, liveSlide);
  const allowMedia = allowStream && (screen.role === "main" || screen.obsShowMedia);
  const isVideo = allowMedia && mode === "live" && liveItem?.kind === "video" && Boolean(liveItem.clipMediaId);
  if (isVideo && snapshot.videoTransport.playing) return;

  const resolved = resolveItemStyle(liveItem, snapshot, liveSlide);
  const layout = resolveScreenLayout(screen);
  const cleanText = stripSectionTag(liveSlide?.lines ?? "");
  const bgAsset = resolved.bgAsset;
  const isVideoBg = Boolean(allowMedia && mode === "live" && bgAsset && bgAsset.kind !== "liveInput" && (bgAsset.kind === "bgVideo" || bgAsset.kind === "clipVideo" || bgAsset.mime.startsWith("video/")));
  const isImgSlide = allowMedia && mode === "live" && !isVideoBg && bgAsset?.kind !== "liveInput" && (liveItem?.kind === "image" || liveItem?.kind === "presentation") && Boolean(bgAsset?.id);
  const bgUrl = (isVideoBg || isImgSlide) ? mediaUrl(bgAsset?.id) : null;
  const explicitNonMediaBg = allowMedia && mode === "live" && !bgUrl && Boolean(liveSlide?.backgroundColor || liveSlide?.backgroundPreset || (screen.role === "main" && liveItem?.kind === "presentation"));
  const hasElements = allowStream && mode === "live" && Boolean(liveSlide?.elements?.length);
  const logoAsset = mode === "logo" ? findLogoAsset(snapshot.media, snapshot.logoMediaId) : null;
  const logoIsVideo = isVideoAsset(logoAsset);
  const logoUrl = mode === "logo" ? versionedMediaUrl(snapshot.logoMediaId, logoAsset) : null;

  ctx.clearRect(0, 0, NDI_W, NDI_H);
  if (screen.obsBgMode === "solidBlack" || (screen.role === "main" && mode === "blackout")) {
    ctx.fillStyle = "#000000"; ctx.fillRect(0, 0, NDI_W, NDI_H);
  } else if (screen.obsBgMode === "chromaGreen") {
    ctx.fillStyle = "#00ff00"; ctx.fillRect(0, 0, NDI_W, NDI_H);
  } else if (screen.obsBgMode === "chromaBlue") {
    ctx.fillStyle = "#0000ff"; ctx.fillRect(0, 0, NDI_W, NDI_H);
  }

  if (mode === "blackout" || mode === "clearText") {
    // Clean frame
  } else if (mode === "logo") {
    if (logoUrl && logoIsVideo) {
      const vid = getBgVideo(logoUrl);
      if (vid) drawContain(ctx, vid, vid.videoWidth, vid.videoHeight, NDI_W, NDI_H, true);
    } else if (logoUrl) {
      const img = await loadImage(logoUrl);
      if (img) drawContain(ctx, img, img.naturalWidth, img.naturalHeight, NDI_W * 0.6, NDI_H * 0.6, false);
    } else {
      ctx.fillStyle = "#ffffff"; ctx.font = "700 96px Inter, sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillText("LUMINA", NDI_W / 2, NDI_H / 2);
    }
  } else if (!allowStream && mode === "live") {
    // Room Only
  } else if (bgUrl || explicitNonMediaBg || hasElements) {
    if (isVideoBg && bgUrl) {
      const vid = getBgVideo(bgUrl);
      if (vid) drawContain(ctx, vid, vid.videoWidth, vid.videoHeight, NDI_W, NDI_H, screen.role === "main");
    } else if (isImgSlide && bgUrl) {
      const img = await loadImage(bgUrl);
      if (img) drawContain(ctx, img, img.naturalWidth, img.naturalHeight, NDI_W, NDI_H, screen.role === "main");
    } else if (explicitNonMediaBg) {
      drawPresetBackground(ctx, resolved.bgPreset);
    }
    if ((bgUrl || explicitNonMediaBg) && resolved.scrimOpacity > 0) {
      ctx.fillStyle = `rgba(0, 0, 0, ${resolved.scrimOpacity})`;
      ctx.fillRect(0, 0, NDI_W, NDI_H);
    }
    if (hasElements && liveSlide?.elements) {
      await drawSlideElementsOnCanvas(ctx, liveSlide.elements, snapshot.live.revealStep ?? 0, loadImage, phaseMs);
    }
  } else if (mode === "live" && cleanText) {
    const cleanSub = Boolean(screen.obsLowerThird && (layout.lowerThirdCleanSubtitle ?? true));
    const typo = resolveObsTypography(cleanSub, (screen.fontScalePct || 100) / 100, layout.obsShadowPx, resolved, 1080);
    const formatted = screen.obsLowerThird ? formatLowerThirdText(cleanText, Boolean(layout.lowerThirdCompactLines)) : cleanText;
    const text = typo.uppercase ? formatted.toUpperCase() : formatted;
    const padX = Math.round(NDI_W * 0.06), maxW = NDI_W - padX * 2 - 80, barPadY = 20;
    const hasRef = Boolean(liveItem?.title && liveItem.kind === "scripture");
    const maxH = Math.round((NDI_H * (layout.lowerThirdMaxHeightPct ?? 24)) / 100);
    const fit = fitCanvasLowerThird(ctx, text, {
      baseFontPx: typo.baseFontPx, minFontPx: 18, fontWeight: typo.fontWeight, fontCss: typo.fontCss,
      maxWidthPx: maxW, maxHeightPx: maxH, barPadY, hasRef,
      autoFit: Boolean(screen.obsLowerThird && (layout.lowerThirdAutoFit ?? true)),
    });
    const bottomMargin = Math.round((NDI_H * (layout.safeBottomPct || 4)) / 100);
    const drawnH = screen.obsLowerThird ? maxH : fit.totalH;
    const boxY = screen.obsLowerThird ? NDI_H - bottomMargin - drawnH : Math.round((NDI_H - drawnH) / 2);
    if (screen.obsLowerThird) {
      drawRoundedRect(ctx, padX, boxY, NDI_W - padX * 2, drawnH, Math.round((layout.lowerThirdRadiusPx || 12) * 1.5));
      ctx.fillStyle = `rgba(8, 10, 15, ${layout.lowerThirdBgOpacity ?? 0.82})`;
      ctx.fill();
      ctx.strokeStyle = "rgba(255, 255, 255, 0.16)"; ctx.lineWidth = 2; ctx.stroke();
    }
    ctx.textAlign = "center"; ctx.textBaseline = "top";
    ctx.shadowColor = "rgba(0, 0, 0, 0.94)"; ctx.shadowBlur = Math.max(8, (layout.obsShadowPx || 3) * 5); ctx.shadowOffsetY = 3;
    const contentH = fit.refH + fit.lines.length * fit.lineH;
    let cursorY = screen.obsLowerThird ? Math.round(boxY + Math.max(12, (drawnH - contentH) / 2)) : boxY + barPadY;
    if (hasRef && liveItem) {
      ctx.font = `700 ${Math.round(fit.fontPx * 0.48)}px ${typo.fontCss}`; ctx.fillStyle = "#93c5fd";
      ctx.fillText(liveItem.title.toUpperCase(), NDI_W / 2, cursorY); cursorY += fit.refH;
    }
    ctx.font = `${typo.fontWeight} ${fit.fontPx}px ${typo.fontCss}`; ctx.fillStyle = typo.textColor;
    for (const line of fit.lines) { ctx.fillText(line, NDI_W / 2, cursorY); cursorY += fit.lineH; }
    ctx.shadowColor = "transparent";
  }

  await drawVisiblePropsOnCanvas(ctx, snapshot, screen, loadImage, phaseMs);
  const data = ctx.getImageData(0, 0, NDI_W, NDI_H).data;
  await api.pushNdiFrame(screen.id, NDI_W, NDI_H, new Uint8Array(data.buffer, data.byteOffset, data.byteLength)).catch(() => {});
}

function screenNeedsPump(snapshot: ProjectionSnapshot, screen: OutputScreen): boolean {
  if (propsNeedNdiPump(snapshot, screen)) return true;
  const mode = screen.followOverrides ? snapshot.overrideMode : "live";
  if (mode === "logo") {
    return Boolean((screen.role === "main" || screen.obsShowMedia) && isVideoAsset(findLogoAsset(snapshot.media, snapshot.logoMediaId)));
  }
  if (mode !== "live") return false;
  const liveItem = snapshot.live.item;
  const liveSlide = liveItem ? (liveItem.slides[snapshot.live.slideIndex] ?? null) : null;
  if (screen.role !== "main" && !isSlideSentToStream(liveItem, liveSlide)) return false;
  const hasAnimEl = Boolean(liveSlide?.elements?.some((el) => !el.hidden && (el.kind === "timer" || (el.scrollDir && el.scrollDir !== "none"))));
  const resolved = resolveItemStyle(liveItem, snapshot, liveSlide);
  const bg = resolved.bgAsset;
  const hasVideoBg = Boolean((screen.role === "main" || screen.obsShowMedia) && bg && bg.kind !== "liveInput" && (bg.kind === "bgVideo" || bg.kind === "clipVideo" || bg.mime.startsWith("video/")));
  return hasAnimEl || hasVideoBg;
}

function phaseMsFor(screenId: string, slideKey: string): number {
  const now = Date.now();
  const prev = slideStartByScreen.get(screenId);
  if (!prev || prev.key !== slideKey) {
    slideStartByScreen.set(screenId, { key: slideKey, startedAt: now });
    return 0;
  }
  return now - prev.startedAt;
}

function updatePump(snapshot: ProjectionSnapshot): void {
  const active = snapshot.screens.filter((s) => s.enabled && s.transport === "ndi");
  if (active.filter((s) => screenNeedsPump(snapshot, s)).length === 0) {
    if (pumpTimer) { clearInterval(pumpTimer); pumpTimer = null; }
    return;
  }
  if (!pumpTimer) {
    pumpTimer = setInterval(() => {
      if (pumpBusy || !latestSnapshot) return;
      pumpBusy = true;
      const targets = latestSnapshot.screens.filter((s) => s.enabled && s.transport === "ndi" && screenNeedsPump(latestSnapshot!, s));
      const slideKey = `${latestSnapshot.live.item?.id ?? ""}|${latestSnapshot.live.slideIndex}`;
      void Promise.all(targets.map((s) => renderScreenToNdi(latestSnapshot!, s, phaseMsFor(s.id, slideKey)))).finally(() => { pumpBusy = false; });
    }, 55);
  }
}

export function syncNdiScreens(snapshot: ProjectionSnapshot | null): void {
  if (!isTauriRuntime || !snapshot) return;
  latestSnapshot = snapshot;
  const active = snapshot.screens.filter((s) => s.enabled && s.transport === "ndi");
  const activeIds = new Set(active.map((s) => s.id));
  for (const id of Array.from(lastKeyByScreen.keys())) {
    if (!activeIds.has(id)) { lastKeyByScreen.delete(id); slideStartByScreen.delete(id); }
  }
  updatePump(snapshot);
  for (const scr of active) {
    const liveItem = snapshot.live.item;
    const liveSlide = liveItem ? (liveItem.slides[snapshot.live.slideIndex] ?? null) : null;
    const allowStream = scr.role === "main" || isSlideSentToStream(liveItem, liveSlide);
    const slideKey = `${liveItem?.id ?? ""}|${snapshot.live.slideIndex}`;
    const key = [
      scr.id, scr.role, scr.followOverrides, scr.obsBgMode, scr.obsLowerThird, scr.obsShowMedia,
      scr.fontScalePct, scr.ndiStreamName ?? "", scr.ndiFps ?? 30, allowStream,
      scr.layout?.lowerThirdAutoFit ?? true, scr.layout?.lowerThirdMaxHeightPct ?? 24, scr.layout?.lowerThirdCompactLines ?? false,
      snapshot.overrideMode, snapshot.logoMediaId ?? "", findLogoAsset(snapshot.media, snapshot.logoMediaId)?.path ?? "", snapshot.activeTemplateId,
      liveItem?.id ?? "", liveItem?.kind ?? "", liveItem?.title ?? "", liveItem?.backgroundPreset ?? "",
      snapshot.live.slideIndex, snapshot.live.revealStep ?? 0,
      liveSlide?.lines ?? "", liveSlide?.backgroundMediaId ?? "", liveSlide?.backgroundColor ?? "", liveSlide?.backgroundPreset ?? "", liveSlide?.scrimOpacity ?? "",
      JSON.stringify(liveSlide?.elements ?? []),
      JSON.stringify(resolveVisiblePropsForScreen(snapshot, scr).map((v) => [v.prop.id, v.prop.updatedAtMs])),
      snapshot.videoTransport.playing,
    ].join("|");
    if (lastKeyByScreen.get(scr.id) === key) continue;
    lastKeyByScreen.set(scr.id, key);
    void renderScreenToNdi(snapshot, scr, phaseMsFor(scr.id, slideKey));
  }
}
