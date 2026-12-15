import { parsePhoneCamUri, resolveLiveHttpBase } from "./split";

export interface PhoneCamCallbacks {
  onStream: (stream: MediaStream | null) => void;
  onStatus?: (status: "waiting" | "connecting" | "live" | "offline") => void;
}

interface SignalMsg {
  viewerId: string;
  kind: string;
  payload: string;
}

let viewerSeq = 1;

export function connectPhoneCam(
  uri: string,
  webPort: number,
  callbacks: PhoneCamCallbacks,
): () => void {
  const { slot } = parsePhoneCamUri(uri);
  const base = resolveLiveHttpBase(webPort);
  const viewerId = `v-${Date.now()}-${viewerSeq++}`;
  let disposed = false;
  let pc: RTCPeerConnection | null = null;
  let pollTimer: ReturnType<typeof setTimeout> | null = null;
  let joined = false;
  let lastOnline = false;

  const post = (path: string, body: Record<string, unknown>) =>
    fetch(`${base}${path}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    }).catch(() => null);

  const resetPeer = () => {
    if (pc) {
      try { pc.close(); } catch {}
      pc = null;
    }
    callbacks.onStream(null);
  };

  const handleOffer = async (sdpJson: string) => {
    resetPeer();
    callbacks.onStatus?.("connecting");
    const peer = new RTCPeerConnection({ iceServers: [] });
    pc = peer;

    peer.ontrack = (ev) => {
      if (disposed) return;
      const stream = ev.streams[0] ?? new MediaStream([ev.track]);
      callbacks.onStream(stream);
      callbacks.onStatus?.("live");
    };

    peer.onicecandidate = (ev) => {
      if (ev.candidate && !disposed) {
        void post("/api/phone-cam/signal", {
          slot, from: "viewer", viewerId, kind: "ice", payload: JSON.stringify(ev.candidate),
        });
      }
    };

    peer.onconnectionstatechange = () => {
      if (disposed) return;
      if (peer.connectionState === "failed" || peer.connectionState === "disconnected") {
        callbacks.onStatus?.("waiting");
        joined = false;
      } else if (peer.connectionState === "connected") {
        callbacks.onStatus?.("live");
      }
    };

    try {
      await peer.setRemoteDescription(new RTCSessionDescription(JSON.parse(sdpJson)));
      const answer = await peer.createAnswer();
      await peer.setLocalDescription(answer);
      await post("/api/phone-cam/signal", {
        slot, from: "viewer", viewerId, kind: "answer", payload: JSON.stringify(answer),
      });
    } catch {
      joined = false;
      callbacks.onStatus?.("waiting");
    }
  };

  const poll = async () => {
    if (disposed) return;
    try {
      const res = await fetch(
        `${base}/api/phone-cam/viewer-poll?slot=${encodeURIComponent(slot)}&viewerId=${encodeURIComponent(viewerId)}`,
        { cache: "no-store" },
      );
      if (res.ok && !disposed) {
        const data = (await res.json()) as { online?: boolean; messages?: SignalMsg[] };
        const online = Boolean(data.online);
        if (online && !joined) {
          joined = true;
          callbacks.onStatus?.("connecting");
          await post("/api/phone-cam/viewer-join", { slot, viewerId });
        } else if (!online && lastOnline) {
          joined = false;
          resetPeer();
          callbacks.onStatus?.("offline");
        } else if (!online && !lastOnline) {
          callbacks.onStatus?.("waiting");
        }
        lastOnline = online;

        for (const msg of data.messages ?? []) {
          if (disposed) break;
          if (msg.kind === "offer") {
            await handleOffer(msg.payload);
          } else if (msg.kind === "ice" && pc) {
            await pc.addIceCandidate(new RTCIceCandidate(JSON.parse(msg.payload))).catch(() => {});
          }
        }
      }
    } catch {}
    if (!disposed) {
      pollTimer = setTimeout(poll, 350);
    }
  };

  callbacks.onStatus?.("waiting");
  void poll();

  return () => {
    disposed = true;
    if (pollTimer) clearTimeout(pollTimer);
    resetPeer();
    void post("/api/phone-cam/viewer-leave", { slot, viewerId });
  };
}
