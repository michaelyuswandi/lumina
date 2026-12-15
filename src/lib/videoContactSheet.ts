import { mediaUrl, thumbUrl } from "./ipc";
import type { MediaAsset } from "./types";

const COLS = 4;
const ROWS = 3;
const CELL_W = 320;
const CELL_H = 180;

function drawBadge(ctx: CanvasRenderingContext2D, idx: number, x: number, y: number) {
  const label = `#${idx + 1}`;
  ctx.fillStyle = "rgba(10, 12, 18, 0.86)";
  ctx.fillRect(x + 6, y + 6, 38, 22);
  ctx.strokeStyle = "#f59e0b";
  ctx.lineWidth = 1.5;
  ctx.strokeRect(x + 6, y + 6, 38, 22);
  ctx.fillStyle = "#fde68a";
  ctx.font = "bold 13px system-ui, sans-serif";
  ctx.fillText(label, x + 13, y + 21);
}

function loadImage(src: string): Promise<HTMLImageElement | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = "anonymous";
    const t = setTimeout(() => resolve(null), 1500);
    img.onload = () => { clearTimeout(t); resolve(img); };
    img.onerror = () => { clearTimeout(t); resolve(null); };
    img.src = src;
  });
}

function captureVideoFrame30(assetId: string): Promise<HTMLCanvasElement | null> {
  return new Promise((resolve) => {
    const video = document.createElement("video");
    video.muted = true;
    video.playsInline = true;
    video.preload = "auto";
    video.crossOrigin = "anonymous";
    let done = false;
    const finish = (c: HTMLCanvasElement | null) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      video.pause();
      video.removeAttribute("src");
      video.load();
      resolve(c);
    };
    const timer = setTimeout(() => finish(null), 2600);
    video.onloadedmetadata = () => {
      const dur = Number.isFinite(video.duration) && video.duration > 0 ? video.duration : 4;
      video.currentTime = Math.min(Math.max(1.2, dur * 0.30), Math.max(0.4, dur - 0.3));
    };
    video.onseeked = () => {
      try {
        const c = document.createElement("canvas");
        c.width = CELL_W;
        c.height = CELL_H;
        const ctx = c.getContext("2d");
        if (!ctx || !video.videoWidth) return finish(null);
        ctx.drawImage(video, 0, 0, CELL_W, CELL_H);
        finish(c);
      } catch {
        finish(null);
      }
    };
    video.onerror = () => finish(null);
    const src = mediaUrl(assetId);
    if (!src) return finish(null);
    video.src = src;
  });
}

export async function buildVideoContactSheet(assets: MediaAsset[]): Promise<string | null> {
  if (assets.length === 0) return null;
  const rows = Math.max(1, Math.min(ROWS, Math.ceil(assets.length / COLS)));
  const canvas = document.createElement("canvas");
  canvas.width = COLS * CELL_W;
  canvas.height = rows * CELL_H;
  const ctx = canvas.getContext("2d");
  if (!ctx) return null;
  ctx.fillStyle = "#0b0f17";
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  for (let i = 0; i < assets.length && i < COLS * ROWS; i++) {
    const a = assets[i];
    const col = i % COLS;
    const row = Math.floor(i / COLS);
    const x = col * CELL_W;
    const y = row * CELL_H;
    const frame = a.fileExists ? await captureVideoFrame30(a.id) : null;
    if (frame) {
      ctx.drawImage(frame, x, y, CELL_W, CELL_H);
    } else if (a.hasThumbnail) {
      const tUrl = thumbUrl(a.id);
      const img = tUrl ? await loadImage(tUrl) : null;
      if (img) ctx.drawImage(img, x, y, CELL_W, CELL_H);
    } else {
      ctx.fillStyle = "#171c28";
      ctx.fillRect(x, y, CELL_W, CELL_H);
      ctx.fillStyle = "#94a3b8";
      ctx.font = "12px system-ui, sans-serif";
      ctx.fillText(a.name.slice(0, 28), x + 12, y + 96);
    }
    drawBadge(ctx, i, x, y);
  }
  return canvas.toDataURL("image/jpeg", 0.78);
}
