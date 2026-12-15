import { api, mediaUrl } from "./ipc";
import type { MediaAsset } from "./types";

const THUMB_W = 160;
const THUMB_H = 90;

const attempted = new Set<string>();
let queue: MediaAsset[] = [];
let busy = false;

export function enqueueThumbnails(assets: MediaAsset[], _onUpdated?: unknown): void {
  let added = false;
  for (const a of assets) {
    if (a.kind === "logo" || a.kind === "liveInput" || a.path.startsWith("live://") || !a.fileExists || a.hasThumbnail || attempted.has(a.id)) continue;
    const isAudio = a.kind === "audio" || a.mime.startsWith("audio/");
    if (isAudio) continue;
    if (!queue.some((q) => q.id === a.id)) {
      queue.push(a);
      added = true;
    }
  }
  if (added && !busy) {
    void processQueue();
  }
}

async function processQueue() {
  busy = true;
  while (queue.length > 0) {
    const asset = queue.shift()!;
    if (attempted.has(asset.id)) continue;
    attempted.add(asset.id);
    try {
      const isVideo = asset.kind !== "liveInput" && (asset.kind === "bgVideo" || asset.kind === "clipVideo" || asset.mime.startsWith("video/"));
      const bytes = isVideo ? await captureVideoThumb(asset.id) : await captureImageThumb(asset.id);
      if (bytes && bytes.length > 0) {
        await api.saveMediaThumbnail(asset.id, bytes);
      }
    } catch {
      // Unsupported codec or unreadable image gracefully keeps fallback badge.
    }
  }
  busy = false;
}

function drawCoverToJpeg(
  src: CanvasImageSource,
  srcW: number,
  srcH: number,
  targetW = THUMB_W,
  targetH = THUMB_H,
): Promise<Uint8Array | null> {
  return new Promise((resolve) => {
    const canvas = document.createElement("canvas");
    canvas.width = targetW;
    canvas.height = targetH;
    const ctx = canvas.getContext("2d");
    if (!ctx || srcW <= 0 || srcH <= 0) {
      resolve(null);
      return;
    }
    const scale = Math.max(targetW / srcW, targetH / srcH);
    const dw = srcW * scale;
    const dh = srcH * scale;
    ctx.drawImage(src, (targetW - dw) / 2, (targetH - dh) / 2, dw, dh);
    canvas.toBlob(
      async (blob) => {
        if (!blob) { resolve(null); return; }
        resolve(new Uint8Array(await blob.arrayBuffer()));
      },
      "image/jpeg",
      0.8,
    );
  });
}

function captureImageThumb(assetId: string): Promise<Uint8Array | null> {
  const url = mediaUrl(assetId);
  if (!url) return Promise.resolve(null);
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = "anonymous";
    const timer = setTimeout(() => resolve(null), 3500);
    img.onload = () => {
      clearTimeout(timer);
      void drawCoverToJpeg(img, img.naturalWidth, img.naturalHeight).then(resolve);
    };
    img.onerror = () => { clearTimeout(timer); resolve(null); };
    img.src = url;
  });
}

function measureFrameScore(video: HTMLVideoElement, canvas: HTMLCanvasElement): { luma: number; score: number } {
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) return { luma: 0, score: 0 };
  ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
  const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
  let sum = 0;
  let sumSq = 0;
  const count = data.length / 4;
  for (let i = 0; i < data.length; i += 4) {
    const lum = 0.299 * data[i] + 0.587 * data[i + 1] + 0.114 * data[i + 2];
    sum += lum;
    sumSq += lum * lum;
  }
  const avg = sum / Math.max(1, count);
  const variance = Math.sqrt(Math.max(0, sumSq / Math.max(1, count) - avg * avg));
  const score = avg < 18 ? avg * 0.25 : avg + variance * 0.7;
  return { luma: avg, score };
}

function seekVideo(video: HTMLVideoElement, sec: number): Promise<boolean> {
  return new Promise((resolve) => {
    const timer = setTimeout(() => { cleanup(); resolve(false); }, 1800);
    const onSeeked = () => { cleanup(); resolve(true); };
    const onErr = () => { cleanup(); resolve(false); };
    const cleanup = () => {
      clearTimeout(timer);
      video.removeEventListener("seeked", onSeeked);
      video.removeEventListener("error", onErr);
    };
    video.addEventListener("seeked", onSeeked);
    video.addEventListener("error", onErr);
    video.currentTime = Math.max(0, sec);
  });
}

async function captureVideoThumb(assetId: string): Promise<Uint8Array | null> {
  const url = mediaUrl(assetId);
  if (!url) return null;
  const video = document.createElement("video");
  video.muted = true;
  video.playsInline = true;
  video.preload = "auto";
  video.crossOrigin = "anonymous";

  const ready = await new Promise<boolean>((resolve) => {
    const timer = setTimeout(() => resolve(false), 4500);
    video.onloadeddata = () => { clearTimeout(timer); resolve(true); };
    video.onerror = () => { clearTimeout(timer); resolve(false); };
    video.src = url;
  });
  if (!ready || video.videoWidth <= 0) {
    video.removeAttribute("src");
    video.load();
    return null;
  }

  const dur = Number.isFinite(video.duration) && video.duration > 0 ? video.duration : 6;
  const maxSeek = Math.max(0.1, dur - 0.15);
  const candidates = [1.5, 3.0, 5.5, dur * 0.25, dur * 0.45, 0.4]
    .map((t) => Math.min(maxSeek, Math.max(0, Number(t.toFixed(2)))))
    .filter((t, idx, arr) => arr.indexOf(t) === idx);

  const probeCanvas = document.createElement("canvas");
  probeCanvas.width = 32;
  probeCanvas.height = 18;

  let bestTime = candidates[0] ?? 0;
  let bestScore = -1;

  for (const t of candidates) {
    const ok = await seekVideo(video, t);
    if (!ok) continue;
    const { luma, score } = measureFrameScore(video, probeCanvas);
    if (score > bestScore) {
      bestScore = score;
      bestTime = t;
    }
    if (luma >= 24 && score >= 34) {
      break;
    }
  }

  if (Math.abs(video.currentTime - bestTime) > 0.08) {
    await seekVideo(video, bestTime);
  }
  const bytes = await drawCoverToJpeg(video, video.videoWidth, video.videoHeight);
  video.removeAttribute("src");
  video.load();
  return bytes;
}
