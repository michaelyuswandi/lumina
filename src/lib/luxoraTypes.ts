export type LuxoraCueAction =
  | "triggerScene"
  | "releaseToStandby"
  | "setDramaAtmosphere"
  | "controlChaser"
  | "setWaveFx"
  | "loadShowfile";

export interface LuxoraConfig {
  enabled: boolean;
  paused: boolean;
  host: string;
  port: number;
  pin: string;
  token?: string | null;
  autoTriggerItems: boolean;
  autoTriggerMacros: boolean;
  syncDramaTimecode: boolean;
  syncBlackout: boolean;
  pinnedSceneIds?: string[];
}

export interface LuxoraCue {
  action: LuxoraCueAction;
  sceneId?: string | null;
  sceneLabel?: string | null;
  fadeSec?: number | null;
  chaserId?: string | null;
  atmosphere?: string | null;
  waveFx?: string | null;
  bpm?: number | null;
  showFilename?: string | null;
  showName?: string | null;
}

export interface LuxoraSceneSummary {
  id: string;
  code: string;
  name: string;
  category: string;
  accentHex: string;
  fadeInSec: number;
}

export interface LuxoraChaserSummary {
  id: string;
  name: string;
  bpm: number;
}

export interface LuxoraShowfileSummary {
  filename: string;
  name: string;
  sceneCount: number;
}

export interface LuxoraTimelineCueSummary {
  id: string;
  timeSec: number;
  code: string;
  label: string;
  sceneId: string;
  cueNote: string;
  fadeOverrideSec?: number | null;
  dramaAtmosphere?: string | null;
}

export interface LuxoraStatus {
  enabled: boolean;
  paused: boolean;
  connected: boolean;
  authOk: boolean;
  pinRequired: boolean;
  readOnlyMode: boolean;
  bridgeLocked?: boolean;
  lastError?: string | null;
  latencyMs?: number | null;
  activeSceneId?: string | null;
  activeSceneName?: string | null;
  activeCueCode?: string | null;
  nextCueCode?: string | null;
  playheadSec?: number | null;
  timelineName?: string | null;
  timelineSyncSource?: string | null;
  scenes: LuxoraSceneSummary[];
  chasers: LuxoraChaserSummary[];
  showfiles?: LuxoraShowfileSummary[];
  timelineCues?: LuxoraTimelineCueSummary[];
  lastUpdatedMs: number;
}

export interface LuxoraDiscoveredHost {
  host: string;
  port: number;
  latencyMs: number;
  isLocal: boolean;
  remoteEnabled: boolean;
  pinRequired: boolean;
  readOnlyMode: boolean;
  bridgeLocked: boolean;
  timelineName?: string | null;
  activeCueCode?: string | null;
}

export const DEFAULT_LUXORA_CONFIG: LuxoraConfig = {
  enabled: false,
  paused: false,
  host: "",
  port: 7878,
  pin: "",
  token: null,
  autoTriggerItems: true,
  autoTriggerMacros: true,
  syncDramaTimecode: true,
  syncBlackout: false,
  pinnedSceneIds: [],
};
