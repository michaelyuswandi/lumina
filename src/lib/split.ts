export function loadStoredNum(key: string, fallback: number, min: number, max: number): number {
  try {
    const raw = localStorage.getItem(key);
    const val = raw ? Number(raw) : Number.NaN;
    if (Number.isFinite(val)) return Math.min(max, Math.max(min, val));
  } catch {}
  return fallback;
}

export function saveStoredNum(key: string, val: number): void {
  try { localStorage.setItem(key, String(Math.round(val))); } catch {}
}

export function loadStoredStr(key: string, fallback: string): string {
  try { return localStorage.getItem(key) ?? fallback; } catch { return fallback; }
}

export function saveStoredStr(key: string, val: string): void {
  try { localStorage.setItem(key, val); } catch {}
}

export type GridSize = "xs" | "s" | "m" | "l";

export function loadGridSize(key: string, fallback: GridSize = "m"): GridSize {
  const raw = loadStoredStr(key, fallback);
  return raw === "xs" || raw === "s" || raw === "m" || raw === "l" ? raw : fallback;
}

export type LibTab = "songs" | "decks" | "bible" | "media" | "backgrounds" | "props" | "templates";
export const LIB_TAB_IDS: readonly LibTab[] = ["songs", "decks", "bible", "media", "backgrounds", "props", "templates"];

export function startSplitDrag(
  axis: "x" | "y",
  startEvent: PointerEvent,
  initial: number,
  min: number,
  max: number,
  direction: 1 | -1,
  onUpdate: (next: number) => void,
  onDone?: (finalVal: number) => void,
): void {
  startEvent.preventDefault();
  startEvent.stopPropagation();
  const startCoord = axis === "x" ? startEvent.clientX : startEvent.clientY;
  let latest = initial;
  document.body.style.cursor = axis === "x" ? "col-resize" : "row-resize";
  document.body.style.userSelect = "none";
  (document.body.style as unknown as Record<string, string>).webkitUserSelect = "none";
  window.getSelection()?.removeAllRanges();

  const onMove = (e: PointerEvent) => {
    const coord = axis === "x" ? e.clientX : e.clientY;
    latest = Math.min(max, Math.max(min, Math.round(initial + (coord - startCoord) * direction)));
    onUpdate(latest);
  };
  const cleanup = () => {
    document.body.style.cursor = "";
    document.body.style.userSelect = "";
    (document.body.style as unknown as Record<string, string>).webkitUserSelect = "";
    window.removeEventListener("pointermove", onMove, true);
    window.removeEventListener("pointerup", onUp, true);
    window.removeEventListener("pointercancel", onUp, true);
  };
  const onUp = () => { cleanup(); onDone?.(latest); };
  window.addEventListener("pointermove", onMove, true);
  window.addEventListener("pointerup", onUp, true);
  window.addEventListener("pointercancel", onUp, true);
}

const activeStreams = new Map<string, { stream: MediaStream; refs: number }>();

export function acquireLiveStream(uri: string): Promise<MediaStream | null> {
  const existing = activeStreams.get(uri);
  if (existing && existing.stream.active) { existing.refs += 1; return Promise.resolve(existing.stream); }
  const md = typeof navigator !== "undefined" ? navigator.mediaDevices : undefined;
  if (!md) return Promise.resolve(null);
  if (uri === "live://screen" && md.getDisplayMedia) {
    return md.getDisplayMedia({ video: { frameRate: 30 }, audio: false })
      .then((s) => { activeStreams.set(uri, { stream: s, refs: 1 }); return s; }).catch(() => null);
  }
  if (uri.startsWith("live://camera/") && md.getUserMedia) {
    const devId = uri.slice("live://camera/".length);
    const video: MediaTrackConstraints = devId && devId !== "default"
      ? { deviceId: { exact: devId }, width: { ideal: 1920 }, height: { ideal: 1080 }, frameRate: { ideal: 30 } }
      : { width: { ideal: 1920 }, height: { ideal: 1080 }, frameRate: { ideal: 30 } };
    return md.getUserMedia({ video, audio: false })
      .then((s) => { activeStreams.set(uri, { stream: s, refs: 1 }); return s; }).catch(() => null);
  }
  return Promise.resolve(null);
}

export function releaseLiveStream(uri: string): void {
  const entry = activeStreams.get(uri);
  if (!entry) return;
  entry.refs -= 1;
  if (entry.refs <= 0) { for (const tr of entry.stream.getTracks()) tr.stop(); activeStreams.delete(uri); }
}

export function normalizeHtmlInputUrl(raw: string): string {
  const s = raw.trim();
  if (!s) return "";
  try {
    const u = new URL(s.includes("://") ? s : `https://${s}`);
    if (u.hostname.endsWith("youtube.com") || u.hostname === "youtu.be") {
      const vid = u.hostname === "youtu.be"
        ? u.pathname.replace(/^\/+/, "").split("/")[0]
        : u.pathname.startsWith("/shorts/")
          ? u.pathname.slice(8).split("/")[0]
          : u.searchParams.get("v") ?? "";
      if (vid) return `${u.protocol}//www.youtube.com/embed/${vid}?autoplay=1&mute=1&controls=0&loop=1&playlist=${vid}`;
    }
    return u.toString();
  } catch { return s; }
}

export function resolveLiveHttpBase(webPort = 4242): string {
  const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  return isTauri ? `http://localhost:${webPort || 4242}` : "";
}

export function liveInputKindLabel(path: string): string {
  if (path.startsWith("live://camera/")) return "HDMI/CAM";
  if (path === "live://screen") return "SCREEN";
  if (path.startsWith("live://html/")) return "HTML";
  if (path.startsWith("live://rtmp-listen/")) return "RTMP IN";
  if (path.startsWith("live://stream/")) return "STREAM";
  if (path.startsWith("live://ndi/")) return "NDI IN";
  return "LIVE";
}
