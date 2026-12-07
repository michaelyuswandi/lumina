import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { mediaUrl, thumbUrl } from "./ipc";
import { drawSlideElementsOnCanvas } from "./ndiElements";
import { resolveItemStyle } from "./style";
import type { PresentationItem, ProjectionSnapshot } from "./types";

const W = 1920;
const H = 1080;

function loadImage(url: string): Promise<HTMLImageElement | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = url;
  });
}

function drawFallbackBg(ctx: CanvasRenderingContext2D, preset: string) {
  const grad = ctx.createRadialGradient(W * 0.65, H * 0.25, 60, W * 0.5, H * 0.5, W * 0.85);
  if (preset.includes("gold")) {
    grad.addColorStop(0, "#78350f");
    grad.addColorStop(1, "#090b10");
  } else if (preset.includes("nebula") || preset.includes("violet")) {
    grad.addColorStop(0, "#4c1d95");
    grad.addColorStop(1, "#070912");
  } else {
    grad.addColorStop(0, "#1e3a8a");
    grad.addColorStop(1, "#070a12");
  }
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, W, H);
}

export async function exportDeckAsPngPack(
  deck: PresentationItem,
  snapshot: ProjectionSnapshot,
): Promise<{ folder: string; count: number } | null> {
  const folder = await open({
    title: "Select Export Folder for 1080p PNG Slides",
    directory: true,
    multiple: false,
  });
  if (!folder || Array.isArray(folder)) return null;

  const canvas = document.createElement("canvas");
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("2D Canvas unavailable");

  const exports: Array<{ name: string; base64Png: string }> = [];
  for (let i = 0; i < deck.slides.length; i++) {
    const sl = deck.slides[i];
    if (sl.disabled) continue;
    const style = resolveItemStyle(deck, snapshot, sl);
    ctx.clearRect(0, 0, W, H);

    if (style.bgAsset) {
      const url = style.bgAsset.kind === "bgVideo" || style.bgAsset.kind === "clipVideo"
        ? thumbUrl(style.bgAsset.id)
        : mediaUrl(style.bgAsset.id);
      const img = url ? await loadImage(url) : null;
      if (img && img.naturalWidth > 0) {
        const sc = style.bgFit === "cover"
          ? Math.max(W / img.naturalWidth, H / img.naturalHeight)
          : Math.min(W / img.naturalWidth, H / img.naturalHeight);
        const dw = img.naturalWidth * sc;
        const dh = img.naturalHeight * sc;
        ctx.fillStyle = "#000";
        ctx.fillRect(0, 0, W, H);
        ctx.drawImage(img, (W - dw) / 2, (H - dh) / 2, dw, dh);
      } else {
        drawFallbackBg(ctx, style.bgPreset);
      }
    } else if (style.bgPreset.startsWith("#")) {
      ctx.fillStyle = style.bgPreset;
      ctx.fillRect(0, 0, W, H);
    } else {
      drawFallbackBg(ctx, style.bgPreset);
    }

    if (style.scrimOpacity > 0) {
      ctx.fillStyle = `rgba(0, 0, 0, ${style.scrimOpacity})`;
      ctx.fillRect(0, 0, W, H);
    }

    await drawSlideElementsOnCanvas(ctx, sl.elements ?? [], 999, loadImage, 0);
    const dataUrl = canvas.toDataURL("image/png");
    const base64Png = dataUrl.split(",")[1] ?? "";
    const num = String(i + 1).padStart(2, "0");
    const safeLabel = (sl.label || `Slide_${num}`).replace(/[^a-zA-Z0-9_-]/g, "_");
    exports.push({ name: `${num}_${safeLabel}.png`, base64Png });
  }

  const count = await invoke<number>("save_exported_slide_images", {
    folderPath: folder,
    slides: exports,
  });
  return { folder, count };
}
