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
