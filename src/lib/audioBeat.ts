export interface AudioBeatSettings {
  enabled: boolean;
  deviceId: string;
  sensitivity: number;
  smoothing: number;
}

export interface AudioBeatState extends AudioBeatSettings {
  active: boolean;
  error: string | null;
  bass: number;
  energy: number;
}

const STORAGE_KEY = "lumina.audioBeatSettings";
const CHANNEL_NAME = "lumina.audioBeat";

function loadSettings(): AudioBeatSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const p = JSON.parse(raw) as Partial<AudioBeatSettings>;
      return {
        enabled: Boolean(p.enabled),
        deviceId: typeof p.deviceId === "string" ? p.deviceId : "",
        sensitivity: typeof p.sensitivity === "number" ? Math.min(2.5, Math.max(0.4, p.sensitivity)) : 1.2,
        smoothing: typeof p.smoothing === "number" ? Math.min(0.94, Math.max(0.5, p.smoothing)) : 0.78,
      };
    }
  } catch {}
  return { enabled: false, deviceId: "", sensitivity: 1.2, smoothing: 0.78 };
}

function saveSettings(s: AudioBeatSettings) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(s));
  } catch {}
}

let settings: AudioBeatSettings = typeof window !== "undefined" ? loadSettings() : { enabled: false, deviceId: "", sensitivity: 1.2, smoothing: 0.78 };
let active = false;
let error: string | null = null;
let bass = 0;
let energy = 0;

let ctx: AudioContext | null = null;
let analyser: AnalyserNode | null = null;
let stream: MediaStream | null = null;
let source: MediaStreamAudioSourceNode | null = null;
let freqBuf: Uint8Array<ArrayBuffer> | null = null;
let rafId = 0;
let lastBroadcastMs = 0;

const listeners = new Set<(s: AudioBeatState) => void>();
const channel = typeof BroadcastChannel !== "undefined" ? new BroadcastChannel(CHANNEL_NAME) : null;

if (channel) {
  channel.onmessage = (ev: MessageEvent<{ bass?: number; energy?: number; active?: boolean }>) => {
    if (active) return;
    if (typeof ev.data?.bass === "number") bass = ev.data.bass;
    if (typeof ev.data?.energy === "number") energy = ev.data.energy;
  };
}

function emit() {
  const snap = getAudioBeatState();
  for (const fn of listeners) fn(snap);
}

export function getAudioBeatState(): AudioBeatState {
  return { ...settings, active, error, bass, energy };
}

export function getBeatSnapshot(): { bass: number; energy: number } {
  return { bass, energy };
}

export function subscribeAudioBeat(fn: (s: AudioBeatState) => void): () => void {
  listeners.add(fn);
  fn(getAudioBeatState());
  return () => listeners.delete(fn);
}

export async function listAudioInputs(): Promise<Array<{ deviceId: string; label: string }>> {
  if (typeof navigator === "undefined" || !navigator.mediaDevices?.enumerateDevices) return [];
  try {
    const devs = await navigator.mediaDevices.enumerateDevices();
    return devs
      .filter((d) => d.kind === "audioinput")
      .map((d, i) => ({ deviceId: d.deviceId, label: d.label || `Audio Input ${i + 1}` }));
  } catch {
    return [];
  }
}

function tickAudio(now: number) {
  if (!active || !analyser || !freqBuf) {
    rafId = 0;
    return;
  }
  analyser.getByteFrequencyData(freqBuf);
  let lowSum = 0;
  const lowBins = Math.min(8, freqBuf.length);
  for (let i = 0; i < lowBins; i++) lowSum += freqBuf[i];
  const rawLow = (lowSum / Math.max(1, lowBins) / 255) * settings.sensitivity;

  let midSum = 0;
  const midStart = lowBins;
  const midEnd = Math.min(48, freqBuf.length);
  for (let i = midStart; i < midEnd; i++) midSum += freqBuf[i];
  const rawMid = (midSum / Math.max(1, midEnd - midStart) / 255) * settings.sensitivity;

  const targetBass = Math.min(1, Math.max(0, (rawLow - 0.12) * 1.45));
  const targetEnergy = Math.min(1, Math.max(0, (rawMid - 0.08) * 1.3));
  const decay = settings.smoothing;
  bass = targetBass > bass ? bass * 0.25 + targetBass * 0.75 : bass * decay;
  energy = targetEnergy > energy ? energy * 0.3 + targetEnergy * 0.7 : energy * decay;

  if (now - lastBroadcastMs >= 32) {
    lastBroadcastMs = now;
    channel?.postMessage({ bass, energy, active: true });
    if (listeners.size > 0) emit();
  }
  rafId = requestAnimationFrame(tickAudio);
}

export async function startAudioBeat(): Promise<boolean> {
  if (typeof navigator === "undefined" || !navigator.mediaDevices?.getUserMedia) {
    error = "Audio input tidak tersedia di browser/webview ini.";
    emit();
    return false;
  }
  stopAudioBeat(false);
  try {
    error = null;
    const audioConstraint: MediaTrackConstraints = {
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
      ...(settings.deviceId ? { deviceId: { exact: settings.deviceId } } : {}),
    };
    stream = await navigator.mediaDevices.getUserMedia({ audio: audioConstraint });
    ctx = new AudioContext();
    if (ctx.state === "suspended") await ctx.resume();
    analyser = ctx.createAnalyser();
    analyser.fftSize = 256;
    analyser.smoothingTimeConstant = 0.55;
    source = ctx.createMediaStreamSource(stream);
    source.connect(analyser);
    freqBuf = new Uint8Array(new ArrayBuffer(analyser.frequencyBinCount));
    active = true;
    settings = { ...settings, enabled: true };
    saveSettings(settings);
    emit();
    rafId = requestAnimationFrame(tickAudio);
    return true;
  } catch (e) {
    error = e instanceof Error ? e.message : "Gagal membuka mikrofon / audio input.";
    active = false;
    settings = { ...settings, enabled: false };
    saveSettings(settings);
    emit();
    return false;
  }
}

export function stopAudioBeat(persistDisabled = true) {
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
  try { source?.disconnect(); } catch {}
  try { stream?.getTracks().forEach((t) => t.stop()); } catch {}
  try { void ctx?.close(); } catch {}
  source = null;
  analyser = null;
  stream = null;
  ctx = null;
  freqBuf = null;
  active = false;
  bass = 0;
  energy = 0;
  channel?.postMessage({ bass: 0, energy: 0, active: false });
  if (persistDisabled) {
    settings = { ...settings, enabled: false };
    saveSettings(settings);
  }
  emit();
}

export async function updateAudioBeatSettings(patch: Partial<AudioBeatSettings>) {
  const deviceChanged = patch.deviceId !== undefined && patch.deviceId !== settings.deviceId;
  settings = { ...settings, ...patch };
  saveSettings(settings);
  if (patch.enabled === true || (deviceChanged && active)) {
    await startAudioBeat();
  } else if (patch.enabled === false) {
    stopAudioBeat(true);
  } else {
    emit();
  }
}
