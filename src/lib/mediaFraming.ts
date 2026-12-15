import type { AudioTrackMeta } from "./audioTypes";
import type { BgFitMode } from "./types";

export interface MediaFramingStyles {
  objectFit: "cover" | "contain" | "fill";
  objectPosition: string;
  transform: string | undefined;
  clipPath: string | undefined;
  overlayBackground: string | undefined;
  overlayOpacity: number;
}

export function computeMediaFraming(
  meta: AudioTrackMeta | null | undefined,
  fallbackFit: BgFitMode = "cover",
  extraScale = 1,
): MediaFramingStyles {
  const objectFit = meta?.scaleMode ?? fallbackFit;
  const ax = meta?.alignX ?? "center";
  const ay = meta?.alignY ?? "center";
  const objectPosition = `${ax} ${ay}`;

  const parts: string[] = [];
  const rot = meta?.rotateDeg ?? 0;
  if (Math.abs(rot) > 0.01) parts.push(`rotate(${rot}deg)`);
  const sx = (meta?.flipH ? -1 : 1) * extraScale;
  const sy = (meta?.flipV ? -1 : 1) * extraScale;
  if (sx !== 1 || sy !== 1) parts.push(`scale(${sx}, ${sy})`);

  const ct = Math.max(0, Math.min(45, meta?.cropTop ?? 0));
  const cr = Math.max(0, Math.min(45, meta?.cropRight ?? 0));
  const cb = Math.max(0, Math.min(45, meta?.cropBottom ?? 0));
  const cl = Math.max(0, Math.min(45, meta?.cropLeft ?? 0));
  const hasCrop = ct > 0 || cr > 0 || cb > 0 || cl > 0;

  const op = Math.max(0, Math.min(0.9, meta?.overlayOpacity ?? 0));
  return {
    objectFit,
    objectPosition,
    transform: parts.length > 0 ? parts.join(" ") : undefined,
    clipPath: hasCrop ? `inset(${ct}% ${cr}% ${cb}% ${cl}%)` : undefined,
    overlayBackground: op > 0 ? (meta?.overlayColor || "#000000") : undefined,
    overlayOpacity: op,
  };
}

export function computeFadeEnvelope(
  currentTime: number,
  trimIn: number,
  trimOut: number,
  fadeInMs: number,
  fadeOutMs: number,
): number {
  let factor = 1;
  if (fadeInMs > 0) {
    const fiSec = fadeInMs / 1000;
    const elapsed = currentTime - trimIn;
    if (elapsed >= 0 && elapsed < fiSec) {
      factor = Math.min(factor, Math.max(0, elapsed / fiSec));
    }
  }
  if (fadeOutMs > 0 && trimOut > trimIn) {
    const foSec = fadeOutMs / 1000;
    const remaining = trimOut - currentTime;
    if (remaining >= 0 && remaining < foSec) {
      factor = Math.min(factor, Math.max(0, remaining / foSec));
    }
  }
  return Math.max(0, Math.min(1, factor));
}
