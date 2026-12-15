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
const pendingStreams = new Map<string, Promise<MediaStream | null>>();

export function parseCameraUri(uri: string): { deviceId: string; label: string; width: number; height: number; fps: number; audio: boolean } {
  const rest = uri.startsWith("live://camera/") ? uri.slice("live://camera/".length) : uri;
  const qIdx = rest.indexOf("?");
  const deviceId = (qIdx >= 0 ? rest.slice(0, qIdx) : rest).trim() || "default";
  const params = new URLSearchParams(qIdx >= 0 ? rest.slice(qIdx + 1) : "");
  const label = (params.get("label") ?? "").trim();
  const width = Math.min(3840, Math.max(640, Number(params.get("w")) || 1920));
  const height = Math.min(2160, Math.max(360, Number(params.get("h")) || 1080));
  const fps = Math.min(60, Math.max(15, Number(params.get("fps")) || 30));
  const audio = params.get("audio") === "1";
  return { deviceId, label, width, height, fps, audio };
}

async function resolveCrossWindowDeviceId(md: MediaDevices, deviceId: string, label: string): Promise<string> {
  if (!md.enumerateDevices) return deviceId;
  try {
    const cams = (await md.enumerateDevices()).filter((d) => d.kind === "videoinput");
    if (deviceId !== "default" && cams.some((d) => d.deviceId === deviceId)) return deviceId;
    if (label) {
      const norm = label.toLowerCase();
      const byLabel = cams.find((d) => d.label && d.label.toLowerCase().includes(norm));
      if (byLabel?.deviceId) return byLabel.deviceId;
    }
  } catch {}
  return deviceId;
}

async function openCameraWithFallback(md: MediaDevices, cfg: ReturnType<typeof parseCameraUri>): Promise<MediaStream | null> {
  const resolvedId = await resolveCrossWindowDeviceId(md, cfg.deviceId, cfg.label);
  const attempts: MediaStreamConstraints[] = [];
  if (resolvedId !== "default") {
    attempts.push({
      video: { deviceId: { exact: resolvedId }, width: { ideal: cfg.width }, height: { ideal: cfg.height }, frameRate: { ideal: cfg.fps } },
      audio: cfg.audio,
    });
    attempts.push({
      video: { deviceId: { ideal: resolvedId }, width: { ideal: cfg.width }, height: { ideal: cfg.height } },
      audio: cfg.audio,
    });
  } else {
    attempts.push({
      video: { width: { ideal: cfg.width }, height: { ideal: cfg.height }, frameRate: { ideal: cfg.fps } },
      audio: cfg.audio,
    });
  }
  if (cfg.audio) {
    attempts.push({ video: { width: { ideal: cfg.width }, height: { ideal: cfg.height } }, audio: false });
  }
  attempts.push({ video: true, audio: false });

  for (const constraints of attempts) {
    try {
      const stream = await md.getUserMedia(constraints);
      if (!stream) continue;
      if (cfg.label) {
        const trackLabel = stream.getVideoTracks()[0]?.label ?? "";
        const norm = cfg.label.toLowerCase();
        if (trackLabel && !trackLabel.toLowerCase().includes(norm)) {
          const matchedId = await resolveCrossWindowDeviceId(md, cfg.deviceId, cfg.label);
          if (matchedId !== "default" && matchedId !== resolvedId) {
            try {
              const exactStream = await md.getUserMedia({
                video: { deviceId: { exact: matchedId }, width: { ideal: cfg.width }, height: { ideal: cfg.height } },
                audio: cfg.audio,
              });
              if (exactStream) {
                for (const t of stream.getTracks()) t.stop();
                return exactStream;
              }
            } catch {}
          }
        }
      }
      return stream;
    } catch {}
  }
  return null;
}

export function getCachedLiveStream(uri: string): MediaStream | null {
  const entry = activeStreams.get(uri);
  return entry && entry.stream.active ? entry.stream : null;
}

export function acquireLiveStream(uri: string): Promise<MediaStream | null> {
  const existing = activeStreams.get(uri);
  if (existing && existing.stream.active) { existing.refs += 1; return Promise.resolve(existing.stream); }
  const inflight = pendingStreams.get(uri);
  if (inflight) {
    return inflight.then((s) => {
      if (s) {
        const entry = activeStreams.get(uri);
        if (entry) entry.refs += 1;
      }
      return s;
    });
  }
  const md = typeof navigator !== "undefined" ? navigator.mediaDevices : undefined;
  if (!md) return Promise.resolve(null);
  if (uri === "live://screen" && md.getDisplayMedia) {
    const p = md.getDisplayMedia({ video: { frameRate: 30 }, audio: false })
      .then((s) => { activeStreams.set(uri, { stream: s, refs: 1 }); return s; })
      .catch(() => null)
      .finally(() => { pendingStreams.delete(uri); });
    pendingStreams.set(uri, p);
    return p;
  }
  if (uri.startsWith("live://camera/") && typeof md.getUserMedia === "function") {
    const cfg = parseCameraUri(uri);
    const p = openCameraWithFallback(md, cfg)
      .then((s) => { if (s) activeStreams.set(uri, { stream: s, refs: 1 }); return s; })
      .finally(() => { pendingStreams.delete(uri); });
    pendingStreams.set(uri, p);
    return p;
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

export function isStreamBackedLiveInput(path: string): boolean {
  return (
    path.startsWith("live://stream/")
    || path.startsWith("live://rtmp-listen/")
    || path.startsWith("live://ndi/")
    || path.startsWith("live://window/")
    || path.startsWith("live://display/")
  );
}

export function isPhoneCamUri(path: string | null | undefined): boolean {
  return Boolean(path && path.startsWith("live://phone/"));
}

export function parsePhoneCamUri(uri: string): { slot: string; pin: string } {
  const rest = uri.startsWith("live://phone/") ? uri.slice("live://phone/".length) : uri;
  const qIdx = rest.indexOf("?");
  const slot = (qIdx >= 0 ? rest.slice(0, qIdx) : rest).trim() || "cam1";
  const params = new URLSearchParams(qIdx >= 0 ? rest.slice(qIdx + 1) : "");
  const pin = (params.get("pin") ?? "").trim();
  return { slot, pin };
}

export function liveInputKindLabel(path: string): string {
  if (path.startsWith("live://phone/")) return "PHONE CAM";
  if (path.startsWith("live://camera/")) return "HDMI/CAM";
  if (path === "live://screen") return "SCREEN";
  if (path.startsWith("live://window/")) return "WINDOW";
  if (path.startsWith("live://display/")) return "DISPLAY";
  if (path.startsWith("live://html/")) return "HTML";
  if (path.startsWith("live://rtmp-listen/")) return "RTMP IN";
  if (path.startsWith("live://stream/")) return "STREAM";
  if (path.startsWith("live://ndi/")) return "NDI IN";
  return "LIVE";
}
