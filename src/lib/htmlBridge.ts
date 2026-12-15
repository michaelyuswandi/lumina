import { normalizeHtmlInputUrl, resolveLiveHttpBase } from "./split";
import type { MediaAsset, PresentationItem } from "./types";

export interface HtmlNavState {
  seq: number;
  action: string;
  slideIndex?: number | null;
  xPct?: number | null;
  yPct?: number | null;
  key?: string | null;
  url?: string | null;
  totalSlides: number;
  currentSlide: number;
  activeMediaId?: string | null;
  browserWindow: boolean;
}

export interface HtmlDeckMeta {
  mediaId: string;
  totalSlides: number;
  currentSlide: number;
  title: string;
  canScroll: boolean;
}

export function isHtmlMediaAsset(asset: MediaAsset | null | undefined): boolean {
  return Boolean(asset && asset.kind === "liveInput" && asset.path.startsWith("live://html/"));
}

export function findItemHtmlAsset(
  item: PresentationItem | null | undefined,
  slideIndex: number,
  media: MediaAsset[],
): MediaAsset | null {
  if (!item) return null;
  const slideBg = item.slides[slideIndex]?.backgroundMediaId ?? null;
  const mediaId = slideBg ?? item.backgroundMediaId ?? null;
  if (!mediaId) return null;
  const found = media.find((m) => m.id === mediaId) ?? null;
  return isHtmlMediaAsset(found) ? found : null;
}

export function htmlIframeSrc(
  asset: MediaAsset,
  webPort = 4242,
  overrideUrl?: string | null,
): string {
  if (asset.path.startsWith("live://html/file:")) {
    return `${resolveLiveHttpBase(webPort)}/api/live-html/${asset.id}/`;
  }
  const raw = overrideUrl?.trim() || asset.path.slice("live://html/url:".length);
  return normalizeHtmlInputUrl(raw);
}

export function postHtmlCmd(iframe: HTMLIFrameElement | null, nav: HtmlNavState): void {
  const win = iframe?.contentWindow;
  if (!win) return;
  try {
    win.postMessage(
      {
        type: "sli:cmd",
        action: nav.action,
        slideIndex: nav.slideIndex ?? 0,
        xPct: nav.xPct ?? 0,
        yPct: nav.yPct ?? 0,
        key: nav.key ?? "",
      },
      "*",
    );
  } catch {
    // Cross-origin iframes ignore postMessage silently
  }
}

export function listenHtmlMeta(onMeta: (meta: HtmlDeckMeta) => void): () => void {
  const handler = (ev: MessageEvent) => {
    const d = ev.data as Partial<HtmlDeckMeta> & { type?: string } | null;
    if (!d || d.type !== "sli:meta" || !d.mediaId) return;
    onMeta({
      mediaId: String(d.mediaId),
      totalSlides: Number(d.totalSlides) || 0,
      currentSlide: Number(d.currentSlide) || 0,
      title: String(d.title || ""),
      canScroll: Boolean(d.canScroll),
    });
  };
  window.addEventListener("message", handler);
  return () => window.removeEventListener("message", handler);
}
