/// Low-latency Fragmented MP4 (fMP4) MSE player for live NDI / RTSP / RTMP streams.
/// Streams H.264 (+ optional AAC) from `/api/live-stream-fmp4/<id>` into a `<video>` element
/// with automatic live-edge chasing and buffer trimming.

const MIME_AV = 'video/mp4; codecs="avc1.42E01E, mp4a.40.2"';
const MIME_V = 'video/mp4; codecs="avc1.42E01E"';

export function pickFmp4Mime(hasAudio: boolean): string | null {
  if (typeof window === "undefined" || typeof MediaSource === "undefined") return null;
  if (hasAudio && MediaSource.isTypeSupported(MIME_AV)) return MIME_AV;
  if (MediaSource.isTypeSupported(MIME_V)) return MIME_V;
  return null;
}

export function attachFmp4Stream(
  video: HTMLVideoElement,
  url: string,
  hasAudio: boolean,
  onFallback: () => void,
): () => void {
  const mime = pickFmp4Mime(hasAudio);
  if (!mime) {
    onFallback();
    return () => {};
  }

  let closed = false;
  const abort = new AbortController();
  const ms = new MediaSource();
  const objUrl = URL.createObjectURL(ms);
  const queue: Uint8Array[] = [];
  let sb: SourceBuffer | null = null;
  let receivedAny = false;

  const fail = () => {
    if (closed) return;
    closed = true;
    abort.abort();
    onFallback();
  };

  const pumpQueue = () => {
    if (closed || !sb || sb.updating || queue.length === 0) return;
    const next = queue.shift()!;
    try {
      const buf = new Uint8Array(next.byteLength);
      buf.set(next);
      sb.appendBuffer(buf.buffer);
    } catch {
      fail();
    }
  };

  const chaseLiveEdge = () => {
    if (closed || !sb || sb.updating) return;
    try {
      if (video.buffered.length === 0) return;
      const start = video.buffered.start(0);
      const end = video.buffered.end(video.buffered.length - 1);
      if (end - video.currentTime > 0.65) {
        video.currentTime = Math.max(start, end - 0.12);
      }
      if (video.currentTime - start > 4.0) {
        sb.remove(start, video.currentTime - 1.5);
      }
    } catch {}
  };

  ms.addEventListener("sourceopen", () => {
    if (closed) return;
    try {
      sb = ms.addSourceBuffer(mime);
      sb.mode = "segments";
      sb.addEventListener("updateend", () => {
        chaseLiveEdge();
        pumpQueue();
      });
    } catch {
      fail();
      return;
    }

    const startTimeout = setTimeout(() => {
      if (!receivedAny) fail();
    }, 6000);

    void fetch(url, { signal: abort.signal })
      .then(async (res) => {
        if (!res.ok || !res.body) {
          clearTimeout(startTimeout);
          fail();
          return;
        }
        const reader = res.body.getReader();
        while (!closed) {
          const { done, value } = await reader.read();
          if (done) break;
          if (value && value.byteLength > 0) {
            if (!receivedAny) {
              receivedAny = true;
              clearTimeout(startTimeout);
              void video.play().catch(() => {});
            }
            if (queue.length > 16) queue.splice(0, queue.length - 4);
            queue.push(value);
            pumpQueue();
          }
        }
        clearTimeout(startTimeout);
        if (!receivedAny) fail();
      })
      .catch(() => {
        clearTimeout(startTimeout);
        fail();
      });
  });

  video.src = objUrl;
  return () => {
    closed = true;
    abort.abort();
    video.pause();
    video.removeAttribute("src");
    video.load();
    URL.revokeObjectURL(objUrl);
  };
}
