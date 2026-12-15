import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import { api, pickMediaFiles, pickPdfFiles } from "./ipc";
import type { ProjectionSnapshot } from "./types";

let workerConfigured = false;

async function loadPdfJs() {
  const pdfjs = await import("pdfjs-dist");
  if (!workerConfigured) {
    pdfjs.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;
    workerConfigured = true;
  }
  return pdfjs;
}

function fileTitle(path: string): string {
  const base = path.split(/[/\\]/).pop() ?? "Presentation";
  return base.replace(/\.pdf$/i, "") || "Presentation";
}

function canvasToJpegBytes(canvas: HTMLCanvasElement): Promise<number[]> {
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => {
        if (!blob) {
          reject(new Error("Failed encoding PDF slide image"));
          return;
        }
        void blob.arrayBuffer().then((buf) => resolve(Array.from(new Uint8Array(buf))), reject);
      },
      "image/jpeg",
      0.9,
    );
  });
}

export async function renderPdfToEphemeralSlides(
  filePath: string,
  onProgress?: (page: number, total: number) => void,
): Promise<{ deckId: string; title: string; slideMediaIds: string[] }> {
  const rawBytes = await api.readPdfBytes(filePath);
  const { getDocument } = await loadPdfJs();
  const pdf = await getDocument({ data: new Uint8Array(rawBytes) }).promise;
  const deckId = await api.beginEphemeralDeck();

  try {
    const slideMediaIds: string[] = [];
    const canvas = document.createElement("canvas");
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Canvas 2D context unavailable");

    for (let pageNum = 1; pageNum <= pdf.numPages; pageNum++) {
      onProgress?.(pageNum, pdf.numPages);
      const page = await pdf.getPage(pageNum);
      const baseVp = page.getViewport({ scale: 1 });
      const fitScale = Math.min(1920 / Math.max(1, baseVp.width), 1080 / Math.max(1, baseVp.height), 2.5);
      const vp = page.getViewport({ scale: Math.max(0.5, fitScale) });

      canvas.width = Math.max(1, Math.round(vp.width));
      canvas.height = Math.max(1, Math.round(vp.height));
      ctx.fillStyle = "#ffffff";
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      await page.render({ canvasContext: ctx, canvas, viewport: vp }).promise;
      page.cleanup();

      const jpeg = await canvasToJpegBytes(canvas);
      const mediaId = await api.saveEphemeralSlide(deckId, pageNum - 1, jpeg);
      slideMediaIds.push(mediaId);
    }

    await pdf.cleanup();
    return { deckId, title: fileTitle(filePath), slideMediaIds };
  } catch (err) {
    await api.cancelEphemeralDeck(deckId).catch(() => {});
    throw err;
  }
}

export async function importPdfToSchedule(
  filePath: string,
  insertIndex: number | null = null,
  onProgress?: (page: number, total: number) => void,
): Promise<ProjectionSnapshot> {
  const rendered = await renderPdfToEphemeralSlides(filePath, onProgress);
  try {
    return await api.commitEphemeralDeck(
      rendered.deckId,
      rendered.title,
      rendered.slideMediaIds,
      insertIndex,
    );
  } catch (err) {
    await api.cancelEphemeralDeck(rendered.deckId).catch(() => {});
    throw err;
  }
}

export async function importPdfsToSchedule(
  paths: string[],
  onStatus?: (msg: string) => void,
): Promise<ProjectionSnapshot | null> {
  let latest: ProjectionSnapshot | null = null;
  for (let i = 0; i < paths.length; i++) {
    const p = paths[i];
    const name = fileTitle(p);
    latest = await importPdfToSchedule(p, null, (pg, tot) => {
      onStatus?.(`Rendering "${name}" (${pg}/${tot})…`);
    });
  }
  return latest;
}

export async function pickAndAddTempToSchedule(
  kind: "pdf" | "video" | "image",
  onStatus?: (msg: string) => void,
): Promise<{ snapshot: ProjectionSnapshot; notice: string } | null> {
  if (kind === "pdf") {
    const paths = await pickPdfFiles();
    if (paths.length === 0) return null;
    const snap = await importPdfsToSchedule(paths, onStatus);
    return snap ? { snapshot: snap, notice: `Added ${paths.length} PDF(s) to Schedule` } : null;
  }
  const paths = await pickMediaFiles(kind === "video" ? "clipVideo" : "bgImage");
  if (paths.length === 0) return null;
  onStatus?.(`Copying ${paths.length} ${kind} file(s) to temp cache…`);
  const snap = await api.addEphemeralMediaToSchedule(paths, kind, null);
  return {
    snapshot: snap,
    notice: `Added ${kind === "video" ? "temp video" : "temp image deck"} to Schedule`,
  };
}
