import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type AutoLyricsMode = "off" | "copilot" | "auto";

export interface AutoLyricsConfig {
  enabled: boolean;
  mode: AutoLyricsMode;
  modelId: string;
  language: string;
  deviceId: string;
  channelMode: string;
  gateThreshold: number;
  highpassHz: number;
  preemptiveRatio: number;
  nextThreshold: number;
  jumpThreshold: number;
  cooldownMs: number;
  computeMode: "auto" | "cpu";
  customEnginePath: string;
}

export interface WhisperModelStatus {
  id: string;
  name: string;
  filename: string;
  sizeMb: number;
  recommended: boolean;
  description: string;
  hardwareHint: string;
  installed: boolean;
  fileSizeBytes: number;
}

export interface DownloadProgress {
  targetId: string;
  kind: "model" | "engine" | string;
  downloadedBytes: number;
  totalBytes: number;
  percent: number;
  status: string;
  message: string;
}

export interface AutoLyricsStatus {
  betaLabel: string;
  config: AutoLyricsConfig;
  engineInstalled: boolean;
  enginePath: string | null;
  engineKind: "server" | "cli" | "none" | string;
  engineSource: "local" | "system" | "manual" | "none" | string;
  engineRunning: boolean;
  serverPort: number | null;
  activeModelInstalled: boolean;
  models: WhisperModelStatus[];
  activeDownload: DownloadProgress | null;
  lastError: string | null;
  aiDir: string;
}

export interface TranscribeTestResult {
  rawText: string;
  cleanedText: string;
  latencyMs: number;
  engineKind: string;
}

export interface MatchDecision {
  itemId: string;
  currentSlideIndex: number;
  transcript: string;
  cleanedTranscript: string;
  predictedSlideIndex: number | null;
  confidence: number;
  reason: string;
  shouldAdvance: boolean;
  advanced: boolean;
  latencyMs: number;
}

export interface AutoLyricsRuntimeState {
  listening: boolean;
  testing: boolean;
  mode: AutoLyricsMode;
  vuLevel: number;
  voiceActive: boolean;
  busyInfer: boolean;
  lastTranscript: string;
  lastLatencyMs: number;
  prediction: MatchDecision | null;
  error: string | null;
}

export const autoLyricsApi = {
  getStatus: () => invoke<AutoLyricsStatus>("get_auto_lyrics_status"),
  updateConfig: (config: AutoLyricsConfig) =>
    invoke<AutoLyricsStatus>("update_auto_lyrics_config", { config }),
  downloadModel: (modelId: string) =>
    invoke<AutoLyricsStatus>("download_auto_lyrics_model", { modelId }),
  cancelDownload: () => invoke<void>("cancel_auto_lyrics_download"),
  deleteModel: (modelId: string) =>
    invoke<AutoLyricsStatus>("delete_auto_lyrics_model", { modelId }),
  downloadEngine: () => invoke<AutoLyricsStatus>("download_auto_lyrics_engine"),
  deleteEngine: () => invoke<AutoLyricsStatus>("delete_auto_lyrics_engine"),
  startEngine: () => invoke<AutoLyricsStatus>("start_auto_lyrics_engine"),
  stopEngine: () => invoke<AutoLyricsStatus>("stop_auto_lyrics_engine"),
  transcribeTest: (wavBase64: string, prompt?: string) =>
    invoke<TranscribeTestResult>("auto_lyrics_transcribe_test", { wavBase64, prompt }),
  processAudio: (wavBase64: string) =>
    invoke<MatchDecision>("auto_lyrics_process_audio", { wavBase64 }),
  notifyManualOverride: () => invoke<void>("auto_lyrics_notify_manual_override"),
  onDownloadProgress: (cb: (p: DownloadProgress | null) => void) =>
    listen<DownloadProgress | null>("auto-lyrics:download-progress", (e) => cb(e.payload)),
  onPrediction: (cb: (d: MatchDecision) => void) =>
    listen<MatchDecision>("auto-lyrics:prediction", (e) => cb(e.payload)),
};

export async function listAutoLyricsAudioInputs(): Promise<Array<{ deviceId: string; label: string }>> {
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

// --- Local Web Audio Capture + 16 kHz Mono WAV Ring Buffer ---

const TARGET_SAMPLE_RATE = 16000;
const RING_SECONDS = 2.6;
const RING_CAPACITY = Math.floor(TARGET_SAMPLE_RATE * RING_SECONDS);
const INFER_INTERVAL_MS = 850;

let runtimeState: AutoLyricsRuntimeState = {
  listening: false,
  testing: false,
  mode: "off",
  vuLevel: 0,
  voiceActive: false,
  busyInfer: false,
  lastTranscript: "",
  lastLatencyMs: 0,
  prediction: null,
  error: null,
};

const listeners = new Set<(s: AutoLyricsRuntimeState) => void>();

function emitRuntime() {
  const snap = { ...runtimeState };
  for (const fn of listeners) fn(snap);
}

export function getAutoLyricsRuntime(): AutoLyricsRuntimeState {
  return { ...runtimeState };
}

export function subscribeAutoLyricsRuntime(fn: (s: AutoLyricsRuntimeState) => void): () => void {
  listeners.add(fn);
  fn(getAutoLyricsRuntime());
  return () => listeners.delete(fn);
}

let audioCtx: AudioContext | null = null;
let mediaStream: MediaStream | null = null;
let sourceNode: MediaStreamAudioSourceNode | null = null;
let filterNode: BiquadFilterNode | null = null;
let processorNode: ScriptProcessorNode | null = null;
let silentGain: GainNode | null = null;
let inferTimer: ReturnType<typeof setInterval> | null = null;
let currentCfg: AutoLyricsConfig | null = null;
let voiceDetectedRecently = false;
let lastVoiceMs = 0;
let lastUiVuMs = 0;

const ringBuffer = new Float32Array(RING_CAPACITY);
let ringWritePos = 0;
let ringFilled = 0;

function resetRing() {
  ringBuffer.fill(0);
  ringWritePos = 0;
  ringFilled = 0;
}

function pushResampled(mono: Float32Array, srcRate: number) {
  if (srcRate <= 0 || mono.length === 0) return;
  const ratio = srcRate / TARGET_SAMPLE_RATE;
  const outLen = Math.max(1, Math.floor(mono.length / ratio));
  for (let i = 0; i < outLen; i++) {
    const srcPos = i * ratio;
    const idx = Math.floor(srcPos);
    const frac = srcPos - idx;
    const s0 = mono[idx] ?? 0;
    const s1 = mono[Math.min(idx + 1, mono.length - 1)] ?? s0;
    const sample = s0 + (s1 - s0) * frac;
    ringBuffer[ringWritePos] = sample;
    ringWritePos = (ringWritePos + 1) % RING_CAPACITY;
    if (ringFilled < RING_CAPACITY) ringFilled++;
  }
}

function extractRecentSamples(): Float32Array {
  const count = ringFilled;
  const out = new Float32Array(count);
  if (count === 0) return out;
  const start = (ringWritePos - count + RING_CAPACITY) % RING_CAPACITY;
  const firstPart = Math.min(count, RING_CAPACITY - start);
  out.set(ringBuffer.subarray(start, start + firstPart), 0);
  if (firstPart < count) {
    out.set(ringBuffer.subarray(0, count - firstPart), firstPart);
  }
  return out;
}

function encodeWavBase64(samples: Float32Array, sampleRate: number): string {
  const numSamples = samples.length;
  const dataSize = numSamples * 2;
  const buffer = new ArrayBuffer(44 + dataSize);
  const view = new DataView(buffer);

  const writeStr = (offset: number, s: string) => {
    for (let i = 0; i < s.length; i++) view.setUint8(offset + i, s.charCodeAt(i));
  };

  writeStr(0, "RIFF");
  view.setUint32(4, 36 + dataSize, true);
  writeStr(8, "WAVE");
  writeStr(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, 1, true); // Mono
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  writeStr(36, "data");
  view.setUint32(40, dataSize, true);

  let offset = 44;
  for (let i = 0; i < numSamples; i++) {
    const clamped = Math.max(-1, Math.min(1, samples[i]));
    view.setInt16(offset, clamped < 0 ? clamped * 0x8000 : clamped * 0x7fff, true);
    offset += 2;
  }

  const bytes = new Uint8Array(buffer);
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function selectChannelIndex(channelMode: string): number | null {
  if (channelMode === "ch1") return 0;
  if (channelMode === "ch2") return 1;
  if (channelMode === "ch3") return 2;
  if (channelMode === "ch4") return 3;
  return null;
}

export async function startAutoLyricsCapture(
  cfg: AutoLyricsConfig,
  opts: { testMode?: boolean } = {},
): Promise<boolean> {
  stopAutoLyricsCapture();
  const testMode = Boolean(opts.testMode);
  currentCfg = { ...cfg };

  if (typeof navigator === "undefined" || !navigator.mediaDevices?.getUserMedia) {
    runtimeState = { ...runtimeState, error: "Audio input tidak tersedia di environment ini." };
    emitRuntime();
    return false;
  }

  try {
    await autoLyricsApi.startEngine();
  } catch (e) {
    runtimeState = {
      ...runtimeState,
      listening: false,
      testing: false,
      error: e instanceof Error ? e.message : String(e),
    };
    emitRuntime();
    return false;
  }

  try {
    const audioConstraint: MediaTrackConstraints = {
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
      channelCount: { ideal: 4 },
      ...(cfg.deviceId ? { deviceId: { exact: cfg.deviceId } } : {}),
    };
    mediaStream = await navigator.mediaDevices.getUserMedia({ audio: audioConstraint });
    audioCtx = new AudioContext();
    if (audioCtx.state === "suspended") await audioCtx.resume();

    sourceNode = audioCtx.createMediaStreamSource(mediaStream);
    const chCount = Math.max(1, Math.min(4, sourceNode.channelCount || 2));

    filterNode = audioCtx.createBiquadFilter();
    filterNode.type = "highpass";
    filterNode.frequency.value = Math.max(40, Math.min(300, cfg.highpassHz || 110));
    filterNode.Q.value = 0.707;

    processorNode = audioCtx.createScriptProcessor(4096, chCount, 1);
    silentGain = audioCtx.createGain();
    silentGain.gain.value = 0;

    resetRing();
    voiceDetectedRecently = false;
    lastVoiceMs = 0;

    const pickedCh = selectChannelIndex(cfg.channelMode);
    const srcRate = audioCtx.sampleRate;

    processorNode.onaudioprocess = (ev) => {
      const inp = ev.inputBuffer;
      const len = inp.length;
      const mono = new Float32Array(len);
      if (pickedCh !== null && pickedCh < inp.numberOfChannels) {
        mono.set(inp.getChannelData(pickedCh));
      } else {
        const nCh = inp.numberOfChannels;
        for (let c = 0; c < nCh; c++) {
          const data = inp.getChannelData(c);
          for (let i = 0; i < len; i++) mono[i] += data[i] / nCh;
        }
      }

      let sumSq = 0;
      for (let i = 0; i < len; i++) sumSq += mono[i] * mono[i];
      const rms = Math.sqrt(sumSq / Math.max(1, len));
      const gate = currentCfg?.gateThreshold ?? 0.035;
      const now = performance.now();
      if (rms >= gate) {
        voiceDetectedRecently = true;
        lastVoiceMs = now;
      }

      pushResampled(mono, srcRate);

      if (now - lastUiVuMs >= 50) {
        lastUiVuMs = now;
        runtimeState = {
          ...runtimeState,
          vuLevel: Math.min(1, rms * 3.2),
          voiceActive: now - lastVoiceMs < 900,
        };
        emitRuntime();
      }
    };

    sourceNode.connect(filterNode);
    filterNode.connect(processorNode);
    processorNode.connect(silentGain);
    silentGain.connect(audioCtx.destination);

    runtimeState = {
      ...runtimeState,
      listening: !testMode,
      testing: testMode,
      mode: testMode ? "copilot" : cfg.mode,
      error: null,
      prediction: null,
    };
    emitRuntime();

    inferTimer = setInterval(() => {
      void runInferenceTick(testMode);
    }, INFER_INTERVAL_MS);

    return true;
  } catch (e) {
    stopAutoLyricsCapture();
    runtimeState = {
      ...runtimeState,
      error: e instanceof Error ? e.message : "Gagal membuka mikrofon / input mixer.",
    };
    emitRuntime();
    return false;
  }
}

async function runInferenceTick(testMode: boolean) {
  if (runtimeState.busyInfer) return;
  const now = performance.now();
  // Only run Whisper if voice crossed gate within last 1.6s and we have >= 0.8s audio.
  if (!voiceDetectedRecently || now - lastVoiceMs > 1600 || ringFilled < TARGET_SAMPLE_RATE * 0.8) {
    return;
  }
  const samples = extractRecentSamples();
  const wavBase64 = encodeWavBase64(samples, TARGET_SAMPLE_RATE);

  runtimeState = { ...runtimeState, busyInfer: true };
  emitRuntime();

  try {
    if (testMode) {
      const res = await autoLyricsApi.transcribeTest(wavBase64);
      runtimeState = {
        ...runtimeState,
        busyInfer: false,
        lastTranscript: res.cleanedText || res.rawText || "(hening / tidak terbaca)",
        lastLatencyMs: res.latencyMs,
        error: null,
      };
    } else {
      const decision = await autoLyricsApi.processAudio(wavBase64);
      runtimeState = {
        ...runtimeState,
        busyInfer: false,
        lastTranscript: decision.cleanedTranscript || decision.transcript || runtimeState.lastTranscript,
        lastLatencyMs: decision.latencyMs,
        prediction: decision,
        error: null,
      };
    }
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    // Ignore transient "no live song" messages during service gaps.
    if (msg.includes("Belum ada lagu aktif") || msg.includes("tidak memiliki slide")) {
      runtimeState = { ...runtimeState, busyInfer: false, prediction: null };
    } else {
      runtimeState = { ...runtimeState, busyInfer: false, error: msg };
    }
  }
  emitRuntime();
}

export function updateLiveCaptureConfig(cfg: AutoLyricsConfig) {
  const prev = currentCfg;
  const needsRestart =
    (runtimeState.listening || runtimeState.testing) &&
    prev !== null &&
    (prev.deviceId !== cfg.deviceId || prev.channelMode !== cfg.channelMode);
  const wasTest = runtimeState.testing;
  currentCfg = { ...cfg };
  if (filterNode) {
    filterNode.frequency.value = Math.max(40, Math.min(300, cfg.highpassHz || 110));
  }
  if (needsRestart) {
    void startAutoLyricsCapture(cfg, { testMode: wasTest });
    return;
  }
  if (runtimeState.listening) {
    runtimeState = { ...runtimeState, mode: cfg.mode };
    emitRuntime();
  }
}

export function stopAutoLyricsCapture(stopBackendEngine = false) {
  if (inferTimer) {
    clearInterval(inferTimer);
    inferTimer = null;
  }
  try { processorNode?.disconnect(); } catch {}
  try { filterNode?.disconnect(); } catch {}
  try { sourceNode?.disconnect(); } catch {}
  try { silentGain?.disconnect(); } catch {}
  try { mediaStream?.getTracks().forEach((t) => t.stop()); } catch {}
  try { void audioCtx?.close(); } catch {}
  processorNode = null;
  filterNode = null;
  sourceNode = null;
  silentGain = null;
  mediaStream = null;
  audioCtx = null;
  voiceDetectedRecently = false;
  resetRing();

  runtimeState = {
    ...runtimeState,
    listening: false,
    testing: false,
    mode: "off",
    vuLevel: 0,
    voiceActive: false,
    busyInfer: false,
    prediction: null,
  };
  emitRuntime();

  if (stopBackendEngine) {
    void autoLyricsApi.stopEngine();
  }
}
