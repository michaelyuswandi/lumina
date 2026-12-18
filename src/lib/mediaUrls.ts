import type { MediaAsset } from "./types";

const isWindows = navigator.userAgent.includes("Windows");
export const isTauriRuntime =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

let mediaHttpPort = 0;
export function setMediaServerPort(port?: number | null): void {
  if (typeof port === "number" && port > 0) mediaHttpPort = port;
}

export function mediaUrl(assetId: string | null | undefined): string | null {
  if (!assetId) return null;
  if (!isTauriRuntime) return `/api/media/${assetId}`;
  if (mediaHttpPort > 0) return `http://localhost:${mediaHttpPort}/asset/${assetId}`;
  return isWindows
    ? `http://media.localhost/asset/${assetId}`
    : `media://localhost/asset/${assetId}`;
}

export function versionedMediaUrl(
  assetId: string | null | undefined,
  asset?: MediaAsset | null,
): string | null {
  const base = mediaUrl(assetId);
  if (!base) return null;
  const ver = asset?.contentHash || asset?.path;
  return ver ? `${base}?v=${encodeURIComponent(ver)}` : base;
}

export function isVideoAsset(asset: MediaAsset | null | undefined): boolean {
  return Boolean(
    asset &&
      asset.kind !== "liveInput" &&
      (asset.kind === "bgVideo" || asset.kind === "clipVideo" || asset.mime.startsWith("video/")),
  );
}

export function isImageAsset(asset: MediaAsset | null | undefined): boolean {
  return Boolean(
    asset &&
      asset.kind !== "liveInput" &&
      !asset.mime.startsWith("video/") &&
      (asset.kind === "bgImage" || asset.kind === "logo" || asset.mime.startsWith("image/")),
  );
}

export function findLogoAsset(
  media: MediaAsset[] | null | undefined,
  logoMediaId: string | null | undefined,
): MediaAsset | null {
  if (!logoMediaId || !media) return null;
  return media.find((m) => m.id === logoMediaId) ?? null;
}

export function thumbUrl(assetId: string | null | undefined): string | null {
  if (!assetId) return null;
  if (!isTauriRuntime) return `/api/thumb/${assetId}`;
  if (mediaHttpPort > 0) return `http://localhost:${mediaHttpPort}/thumb/${assetId}`;
  return isWindows
    ? `http://media.localhost/thumb/${assetId}`
    : `media://localhost/thumb/${assetId}`;
}

export function fontStack(key: string): string {
  switch (key) {
    case "serif":
      return '"Merriweather", "New York", Georgia, "Times New Roman", serif';
    case "classicSerif":
      return '"Cinzel", "Merriweather", "New York", Georgia, serif';
    case "geometric":
      return '"Montserrat", "Avenir Next", "Segoe UI", sans-serif';
    case "condensed":
      return '"DIN Condensed", "Oswald", "Arial Narrow", "Helvetica Neue", sans-serif';
    case "system":
    case "":
      return 'var(--font-display)';
    default:
      return `"${key.replace(/"/g, "")}", var(--font-display)`;
  }
}
