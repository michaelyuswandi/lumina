import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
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
  if (preset.includes("gold")) { grad.addColorStop(0, "#78350f"); grad.addColorStop(1, "#090b10"); }
  else if (preset.includes("nebula") || preset.includes("violet")) { grad.addColorStop(0, "#4c1d95"); grad.addColorStop(1, "#070912"); }
  else { grad.addColorStop(0, "#1e3a8a"); grad.addColorStop(1, "#070a12"); }
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, W, H);
}

function base64ToBytes(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function bytesToBase64(bytes: Uint8Array): string {
  let bin = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    bin += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(bin);
}

function buildPdfFromJpegs(pages: Array<{ jpeg: Uint8Array; notes: string }>, includeNotes: boolean): Uint8Array {
  const enc = new TextEncoder();
  const chunks: Uint8Array[] = [];
  const offsets: number[] = [0];
  let byteLen = 0;
  const push = (u: Uint8Array) => { chunks.push(u); byteLen += u.length; };
  const pushStr = (s: string) => push(enc.encode(s));
  const beginObj = (id: number) => { offsets[id] = byteLen; pushStr(`${id} 0 obj\n`); };

  pushStr("%PDF-1.4\n%\xFF\xFF\xFF\xFF\n");
  // 1: Catalog, 2: Pages, 3: Font (Helvetica)
  const pageW = 960, pageH = includeNotes ? 660 : 540, imgH = 540, imgY = includeNotes ? 120 : 0;
  const pageIds: number[] = [];
  let nextId = 4;

  beginObj(3);
  pushStr("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n");

  for (let i = 0; i < pages.length; i++) {
    const pg = pages[i];
    const imgId = nextId++;
    const contId = nextId++;
    const pageId = nextId++;
    pageIds.push(pageId);

    beginObj(imgId);
    pushStr(`<< /Type /XObject /Subtype /Image /Width ${W} /Height ${H} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${pg.jpeg.length} >>\nstream\n`);
    push(pg.jpeg);
    pushStr("\nendstream\nendobj\n");

    let streamTxt = `q ${pageW} 0 0 ${imgH} 0 ${imgY} cm /Im0 Do Q\n`;
    if (includeNotes) {
      streamTxt += `0.07 0.08 0.11 rg 0 0 ${pageW} ${imgY} re f\n`;
      const lines = (pg.notes || `Slide ${i + 1} (No presenter notes)`).replace(/\r\n/g, "\n").split("\n").slice(0, 5);
      streamTxt += "BT /F1 11 Tf 0.88 0.91 0.95 rg ";
      lines.forEach((ln, li) => {
        const esc = ln.slice(0, 125).replace(/\\/g, "\\\\").replace(/\(/g, "\\(").replace(/\)/g, "\\)");
        streamTxt += `1 0 0 1 24 ${imgY - 22 - li * 16} Tm (${esc}) Tj `;
      });
      streamTxt += "ET\n";
    }
    const contBytes = enc.encode(streamTxt);
    beginObj(contId);
    pushStr(`<< /Length ${contBytes.length} >>\nstream\n`);
    push(contBytes);
    pushStr("\nendstream\nendobj\n");

    beginObj(pageId);
    pushStr(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${pageW} ${pageH}] /Resources << /XObject << /Im0 ${imgId} 0 R >> /Font << /F1 3 0 R >> >> /Contents ${contId} 0 R >>\nendobj\n`);
  }

  beginObj(1);
  pushStr("<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
  beginObj(2);
  pushStr(`<< /Type /Pages /Kids [${pageIds.map((id) => `${id} 0 R`).join(" ")}] /Count ${pageIds.length} >>\nendobj\n`);

  const xrefPos = byteLen;
  pushStr(`xref\n0 ${nextId}\n0000000000 65535 f \n`);
  for (let id = 1; id < nextId; id++) {
    pushStr(`${String(offsets[id] ?? 0).padStart(10, "0")} 00000 n \n`);
  }
  pushStr(`trailer\n<< /Size ${nextId} /Root 1 0 R >>\nstartxref\n${xrefPos}\n%%EOF\n`);

  const out = new Uint8Array(byteLen);
  let pos = 0;
  for (const c of chunks) { out.set(c, pos); pos += c.length; }
  return out;
}

export async function exportDeckAsPdf(
  deck: PresentationItem,
  snapshot: ProjectionSnapshot,
  includeNotes = true,
): Promise<{ filePath: string; count: number } | null> {
  const safeTitle = (deck.title || "Presentation").replace(/[^a-zA-Z0-9_-]/g, "_");
  const filePath = await save({
    title: "Export Presentation as PDF",
    defaultPath: `${safeTitle}.pdf`,
    filters: [{ name: "PDF Document", extensions: ["pdf"] }],
  });
  if (!filePath) return null;

  const canvas = document.createElement("canvas");
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("2D Canvas unavailable");

  const pages: Array<{ jpeg: Uint8Array; notes: string }> = [];
  for (const sl of deck.slides) {
    if (sl.disabled) continue;
    const style = resolveItemStyle(deck, snapshot, sl);
    ctx.clearRect(0, 0, W, H);
    if (style.bgAsset) {
      const url = style.bgAsset.kind === "bgVideo" || style.bgAsset.kind === "clipVideo" ? thumbUrl(style.bgAsset.id) : mediaUrl(style.bgAsset.id);
      const img = url ? await loadImage(url) : null;
      if (img && img.naturalWidth > 0) {
        const sc = style.bgFit === "cover" ? Math.max(W / img.naturalWidth, H / img.naturalHeight) : Math.min(W / img.naturalWidth, H / img.naturalHeight);
        const dw = img.naturalWidth * sc, dh = img.naturalHeight * sc;
        ctx.fillStyle = "#000"; ctx.fillRect(0, 0, W, H);
        ctx.drawImage(img, (W - dw) / 2, (H - dh) / 2, dw, dh);
      } else drawFallbackBg(ctx, style.bgPreset);
    } else if (style.bgPreset.startsWith("#")) {
      ctx.fillStyle = style.bgPreset; ctx.fillRect(0, 0, W, H);
    } else {
      drawFallbackBg(ctx, style.bgPreset);
    }
    if (style.scrimOpacity > 0) { ctx.fillStyle = `rgba(0,0,0,${style.scrimOpacity})`; ctx.fillRect(0, 0, W, H); }
    await drawSlideElementsOnCanvas(ctx, sl.elements ?? [], 999, loadImage, 0);
    const jpegB64 = canvas.toDataURL("image/jpeg", 0.9).split(",")[1] ?? "";
    pages.push({ jpeg: base64ToBytes(jpegB64), notes: sl.notes ?? "" });
  }

  const pdfBytes = buildPdfFromJpegs(pages, includeNotes);
  await invoke<string>("save_exported_pdf", { filePath, base64Pdf: bytesToBase64(pdfBytes) });
  return { filePath, count: pages.length };
}
