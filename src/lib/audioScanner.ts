import { computeAutoGainDb } from "./audioGraph";
import { mediaUrl } from "./ipc";
import type { AudioTrackMeta, MediaAsset } from "./types";

const probedIds = new Set<string>();
const probedGainIds = new Set<string>();
let scanning = false;
let scanningGain = false;

export async function scanMissingAudioDurations(
  media: MediaAsset[],
  audioMeta: Record<string, AudioTrackMeta>,
  onDiscovered: (mediaId: string, durationSec: number) => void,
) {
  if (scanning) return;
  const targets = media.filter(
    (m) =>
      (m.kind === "audio" || m.mime.startsWith("audio/")) &&
      m.fileExists &&
      !probedIds.has(m.id) &&
      !(audioMeta[m.id]?.durationSec && audioMeta[m.id]!.durationSec! > 0),
  );
  if (targets.length === 0) return;

  scanning = true;
  try {
    for (const asset of targets) {
      probedIds.add(asset.id);
      const url = mediaUrl(asset.id);
      if (!url) continue;
      const dur = await probeDuration(url);
      if (dur > 0) onDiscovered(asset.id, Number(dur.toFixed(2)));
    }
  } finally {
    scanning = false;
  }
}

export async function scanMissingAudioGain(
  media: MediaAsset[],
  audioMeta: Record<string, AudioTrackMeta>,
  onDiscoveredGain: (mediaId: string, autoGainDb: number) => void,
) {
  if (scanningGain) return;
  const targets = media.filter(
    (m) =>
      (m.kind === "audio" || m.mime.startsWith("audio/")) &&
      m.fileExists &&
      !probedGainIds.has(m.id) &&
      audioMeta[m.id]?.autoGainDb == null,
  );
  if (targets.length === 0) return;

  scanningGain = true;
  try {
    for (const asset of targets) {
      probedGainIds.add(asset.id);
      const url = mediaUrl(asset.id);
      if (!url) continue;
      const db = await computeAutoGainDb(asset.id, url);
      if (db !== null) onDiscoveredGain(asset.id, db);
    }
  } finally {
    scanningGain = false;
  }
}

function probeDuration(url: string): Promise<number> {
  return new Promise((resolve) => {
    const el = document.createElement("audio");
    el.preload = "metadata";
    let done = false;
    const finish = (val: number) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      el.removeAttribute("src");
      el.load();
      resolve(val);
    };
    const timer = setTimeout(() => finish(0), 2500);
    el.onloadedmetadata = () => finish(Number.isFinite(el.duration) ? el.duration : 0);
    el.onerror = () => finish(0);
    el.src = url;
  });
}
