import { autoLyricsApi, type AutoLyricsConfig, type AutoLyricsRuntimeState } from "./autoLyricsTypes";
import { TARGET_SAMPLE_RATE, downmixAndRms, encodeWavBase64, extractRecentSamples, getRingFilled, pushResampled, resetRing, selectChannelIndex } from "./autoLyricsAudio";

export * from "./autoLyricsTypes";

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
      const { mono, rms } = downmixAndRms(ev.inputBuffer, pickedCh);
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
  if (!voiceDetectedRecently || now - lastVoiceMs > 1600 || getRingFilled() < TARGET_SAMPLE_RATE * 0.8) {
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
