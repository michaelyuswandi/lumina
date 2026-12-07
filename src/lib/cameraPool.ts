interface PoolEntry {
  stream: MediaStream | null;
  refs: number;
  pending: Promise<MediaStream | null> | null;
}

const pool = new Map<string, PoolEntry>();

export function extractCameraDeviceId(liveUri: string | null | undefined): string | null {
  if (!liveUri || !liveUri.startsWith("live://camera/")) return null;
  const id = liveUri.slice("live://camera/".length).trim();
  return id || null;
}

export async function acquireCameraStream(deviceId: string): Promise<MediaStream | null> {
  if (typeof navigator === "undefined" || !navigator.mediaDevices?.getUserMedia) return null;
  let entry = pool.get(deviceId);
  if (!entry) {
    entry = { stream: null, refs: 0, pending: null };
    pool.set(deviceId, entry);
  }
  entry.refs += 1;
  if (entry.stream) return entry.stream;
  if (entry.pending) return entry.pending;

  const constraints: MediaStreamConstraints = {
    audio: false,
    video: deviceId === "default" ? true : { deviceId: { ideal: deviceId } },
  };
  entry.pending = navigator.mediaDevices
    .getUserMedia(constraints)
    .then((stream) => {
      entry!.stream = stream;
      entry!.pending = null;
      return stream;
    })
    .catch(() => {
      entry!.pending = null;
      return null;
    });
  return entry.pending;
}

export function releaseCameraStream(deviceId: string): void {
  const entry = pool.get(deviceId);
  if (!entry) return;
  entry.refs = Math.max(0, entry.refs - 1);
  if (entry.refs === 0) {
    if (entry.stream) {
      for (const track of entry.stream.getTracks()) track.stop();
    }
    pool.delete(deviceId);
  }
}

export function getCachedCameraStream(deviceId: string): MediaStream | null {
  return pool.get(deviceId)?.stream ?? null;
}
