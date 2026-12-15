import { acquireLiveStream, getCachedLiveStream, releaseLiveStream } from "./split";

export function extractCameraDeviceId(liveUri: string | null | undefined): string | null {
  if (!liveUri || !liveUri.startsWith("live://camera/")) return null;
  const id = liveUri.slice("live://camera/".length).trim();
  return id || null;
}

function toCameraUri(deviceSpec: string): string {
  return deviceSpec.startsWith("live://camera/") ? deviceSpec : `live://camera/${deviceSpec}`;
}

export function acquireCameraStream(deviceSpec: string): Promise<MediaStream | null> {
  return acquireLiveStream(toCameraUri(deviceSpec));
}

export function releaseCameraStream(deviceSpec: string): void {
  releaseLiveStream(toCameraUri(deviceSpec));
}

export function getCachedCameraStream(deviceSpec: string): MediaStream | null {
  return getCachedLiveStream(toCameraUri(deviceSpec));
}
