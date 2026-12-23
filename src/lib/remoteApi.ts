import pdfWorkerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import type { BibleVerse, OverrideMode, RemoteSessionInfo } from "./types";

export interface RemoteSongSummary {
  id: string;
  title: string;
  author: string;
  kind?: string;
  mediaId?: string;
  slidesCount: number;
}

export class RemoteAuthError extends Error {
  constructor(message = "Sesi berakhir atau dikeluarkan oleh Operator.") {
    super(message);
    this.name = "RemoteAuthError";
  }
}

export async function remoteAuth(pin: string, deviceName: string): Promise<{ token: string; session: RemoteSessionInfo }> {
  const res = await fetch("/api/remote/auth", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ pin, deviceName }),
  });
  const data = (await res.json().catch(() => ({}))) as { token?: string; session?: RemoteSessionInfo; error?: string };
  if (!res.ok || !data.token || !data.session) throw new Error(data.error || `Auth failed (${res.status})`);
  return { token: data.token, session: data.session };
}

export async function remoteCheckSession(token: string): Promise<{ session: RemoteSessionInfo; liveLocked: boolean }> {
  const res = await fetch("/api/remote/me", {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (res.status === 401) throw new RemoteAuthError();
  if (!res.ok) throw new Error(`Session check failed (${res.status})`);
  return (await res.json()) as { session: RemoteSessionInfo; liveLocked: boolean };
}

export async function remoteAction<T = { ok: boolean }>(token: string, payload: Record<string, unknown>): Promise<T> {
  const res = await fetch("/api/remote/action", {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: `Bearer ${token}` },
    body: JSON.stringify(payload),
  });
  if (res.status === 401) throw new RemoteAuthError();
  const data = (await res.json().catch(() => ({}))) as T & { error?: string };
  if (!res.ok) throw new Error(data.error || `Action failed (${res.status})`);
  return data;
}

export async function remoteSearchSongs(
  token: string,
  q: string,
  kind: "songs" | "decks" | "media" | "all" = "songs",
): Promise<RemoteSongSummary[]> {
  const res = await fetch(`/api/remote/search?q=${encodeURIComponent(q)}&kind=${encodeURIComponent(kind)}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (res.status === 401) throw new RemoteAuthError();
  if (!res.ok) throw new Error(`Search failed (${res.status})`);
  return (await res.json()) as RemoteSongSummary[];
}

export async function remoteBibleVersions(token: string): Promise<string[]> {
  const res = await fetch("/api/remote/bible-versions", {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (res.status === 401) throw new RemoteAuthError();
  if (!res.ok) return [];
  return (await res.json()) as string[];
}

export async function remoteSearchBible(token: string, q: string, version = ""): Promise<BibleVerse[]> {
  const res = await fetch(`/api/remote/bible?q=${encodeURIComponent(q)}&version=${encodeURIComponent(version)}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (res.status === 401) throw new RemoteAuthError();
  if (!res.ok) throw new Error(`Bible search failed (${res.status})`);
  return (await res.json()) as BibleVerse[];
}

export function remoteUploadMedia(
  token: string,
  file: File,
  insertIndex: number | null,
  onProgress: (pct: number) => void,
  signal?: AbortSignal,
): Promise<void> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    const onAbort = () => xhr.abort();
    signal?.addEventListener("abort", onAbort, { once: true });
    xhr.open("POST", "/api/remote/upload");
    xhr.setRequestHeader("Authorization", `Bearer ${token}`);
    xhr.setRequestHeader("X-Filename", file.name);
    if (insertIndex !== null) xhr.setRequestHeader("X-Insert-Index", String(insertIndex));
    xhr.upload.onprogress = (ev) => {
      if (ev.lengthComputable) onProgress(Math.round((ev.loaded / ev.total) * 100));
    };
    xhr.onload = () => {
      signal?.removeEventListener("abort", onAbort);
      if (xhr.status === 401) reject(new RemoteAuthError());
      else if (xhr.status >= 200 && xhr.status < 300) resolve();
      else reject(new Error(xhr.responseText || `Upload failed (${xhr.status})`));
    };
    xhr.onabort = () => {
      signal?.removeEventListener("abort", onAbort);
      reject(new Error("Upload dibatalkan."));
    };
    xhr.onerror = () => {
      signal?.removeEventListener("abort", onAbort);
      reject(new Error("Network upload error"));
    };
    xhr.send(file);
  });
}

export async function remoteUploadPdf(
  token: string,
  file: File,
  insertIndex: number | null,
  onStatus: (msg: string) => void,
  signal?: AbortSignal,
): Promise<void> {
  const pdfjs = await import("pdfjs-dist");
  pdfjs.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;
  const buf = await file.arrayBuffer();
  const pdf = await pdfjs.getDocument({ data: new Uint8Array(buf) }).promise;
  const { deckId } = await remoteAction<{ deckId: string }>(token, { type: "beginPdfDeck" });
  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("Canvas unavailable");

  const slideMediaIds: string[] = [];
  for (let p = 1; p <= pdf.numPages; p++) {
    if (signal?.aborted) { await pdf.cleanup(); throw new Error("Upload dibatalkan."); }
    onStatus(`Rendering ${p}/${pdf.numPages}…`);
    const page = await pdf.getPage(p);
    const base = page.getViewport({ scale: 1 });
    const sc = Math.min(1920 / Math.max(1, base.width), 1080 / Math.max(1, base.height), 2.2);
    const vp = page.getViewport({ scale: Math.max(0.5, sc) });
    canvas.width = Math.max(1, Math.round(vp.width));
    canvas.height = Math.max(1, Math.round(vp.height));
    ctx.fillStyle = "#ffffff";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    await page.render({ canvasContext: ctx, canvas, viewport: vp }).promise;
    page.cleanup();
    const blob = await new Promise<Blob | null>((r) => canvas.toBlob(r, "image/jpeg", 0.88));
    if (!blob) throw new Error("Encode failed");
    const up = await fetch("/api/remote/upload", {
      method: "POST",
      headers: { Authorization: `Bearer ${token}`, "X-Deck-Id": deckId, "X-Slide-Index": String(p - 1) },
      body: blob,
      signal,
    });
    if (up.status === 401) throw new RemoteAuthError();
    if (!up.ok) throw new Error("Failed uploading PDF slide");
    const j = (await up.json()) as { mediaId: string };
    slideMediaIds.push(j.mediaId);
  }
  await pdf.cleanup();
  const title = file.name.replace(/\.pdf$/i, "") || "PDF Presentation";
  await remoteAction(token, { type: "commitPdfDeck", deckId, title, slideMediaIds, index: insertIndex });
}

export const OVERRIDE_MODES: Array<{ mode: OverrideMode; label: string }> = [
  { mode: "live", label: "Live" },
  { mode: "clearText", label: "Clear Text" },
  { mode: "logo", label: "Logo" },
  { mode: "blackout", label: "Blackout" },
];
